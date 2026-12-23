// Field surfaces share the triangles drawn at the active terrain LOD.
#include "ObserverMode.h"
#include "Algo/BinarySearch.h"
#include "ProceduralMeshComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"

namespace {
constexpr int32 MaxTriangles=40000;
using FPolygon=TArray<FVector2D,TInlineAllocator<6>>;

int32 Interval(const TArray<float>& Axis,double P) {
    return FMath::Clamp(Algo::UpperBound(Axis,float(P))-1,0,Axis.Num()-2);
}

struct FGroundCell {
    FVector A,B,C,D;
    FGroundCell(const FProcMeshSection& Mesh,int32 Width,int32 X,int32 Y)
        : A(Mesh.ProcVertexBuffer[Y*Width+X].Position), B(Mesh.ProcVertexBuffer[Y*Width+X+1].Position),
          C(Mesh.ProcVertexBuffer[(Y+1)*Width+X].Position), D(Mesh.ProcVertexBuffer[(Y+1)*Width+X+1].Position) {}
    FVector FaceNormal(bool First) const {
        const FVector& Origin=First?A:D;
        return FVector::CrossProduct(B-Origin,C-Origin).GetSafeNormal()*(First?1.:-1.);
    }
    FVector Point(FVector2D UV,bool First) const {
        return First?A+(B-A)*UV.X+(C-A)*UV.Y:D+(C-D)*(1-UV.X)+(B-D)*(1-UV.Y);
    }
};

// Split a convex polygon at the terrain's own diagonal.
FPolygon ClipFace(const FPolygon& Rect,bool First) {
    FPolygon Result;
    FVector2D Previous=Rect.Last();
    const double Sign=First?1.:-1.;
    double PrevDistance=(1.-Previous.X-Previous.Y)*Sign;
    for(const FVector2D Current:Rect) {
        const double Distance=(1.-Current.X-Current.Y)*Sign;
        if((Distance<0 && PrevDistance>0) || (Distance>0 && PrevDistance<0))
            Result.Add(FMath::Lerp(Previous,Current,PrevDistance/(PrevDistance-Distance)));
        if(Distance>=0) Result.Add(Current);
        Previous=Current;
        PrevDistance=Distance;
    }
    return Result;
}
}

double AObserverScene::DisplayedGround(double X,double Y,FVector* FaceNormal,FObserverGroundQuad* Quad) const {
    if(FaceNormal) *FaceNormal=FVector::UpVector;
    if(TerrainGrids.IsEmpty()) return Ground(X,Y);
    const int32 Cols=FMath::DivideAndRoundUp(Width-1,64),Rows=FMath::DivideAndRoundUp(Height-1,64);
    const int32 TX=FMath::Clamp(FMath::FloorToInt((X/Cell-.5)/64),0,Cols-1);
    const int32 TY=FMath::Clamp(FMath::FloorToInt((Y/Cell-.5)/64),0,Rows-1);
    const int32 Tile=TY*Cols+TX;
    if(!TerrainGrids.IsValidIndex(Tile)) return Ground(X,Y);
    const auto& Grid=TerrainGrids[Tile];
    const auto* Mesh=TerrainTiles[Tile]->GetProcMeshSection(0);
    if(!Mesh || Grid.X.Num()<2 || Grid.Y.Num()<2) return Ground(X,Y);
    const int32 IX=Interval(Grid.X,X),IY=Interval(Grid.Y,Y);
    const FVector2D UV(FMath::Clamp((X-Grid.X[IX])/(Grid.X[IX+1]-Grid.X[IX]),0.,1.),
                       FMath::Clamp((Y-Grid.Y[IY])/(Grid.Y[IY+1]-Grid.Y[IY]),0.,1.));
    const FGroundCell Faces(*Mesh,Grid.X.Num(),IX,IY);
    const bool First=UV.X+UV.Y<=1.;
    if(Quad) *Quad={Grid.X[IX],Grid.Y[IY],Grid.X[IX+1],Grid.Y[IY+1],
                    Faces.A.Z,Faces.B.Z,Faces.C.Z,Faces.D.Z};
    if(FaceNormal) *FaceNormal=Faces.FaceNormal(First);
    return Faces.Point(UV,First).Z/100.;
}

void AObserverScene::FitInteriorFloor() {
    InteriorDirty=false;
    RestoreHearth();
    InteriorFloor->ClearAllMeshSections();
    if(OpenRoof==INDEX_NONE) return;
    const auto& Roof=RoofFootprints[OpenRoof];
    const bool CheckFloor=ProbeCutaway || FParse::Param(FCommandLine::Get(),TEXT("TCEInspectSite"));
    TArray<FVector> Vertices,Normals;
    TArray<FVector2D> UVs,Room,Limits,Threshold;
    // Measure the whole wall line, not each paid floor bay. A shared edge
    // between two strips of beaten earth must have the same material on both.
    const auto* Entry=Entrances.Find(Roof.Building);
    auto LocalXY=[&](FVector2D World) {
        if(!Entry) return FVector2D::ZeroVector;
        const FVector2D D=World-Entry->Centre;
        return FVector2D(D|Entry->Along,D^Entry->Along);
    };
    FVector2D Half=FVector2D::ZeroVector;
    for(const auto& Point:Roof.Outline) Half=FVector2D::Max(Half,LocalXY(Point*100.).GetAbs());
    if(Entry && Entry->Round) Half.Y=-Half.X;
    const FVector2D Out=Entry?FVector2D(FRotator(0,Entry->Heading,0).Vector()):FVector2D::ZeroVector;
    TArray<int32> Indices;
    double Expected=0,Drawn=0,MaxError=0;
    // Clip in metres before projecting onto the two faces of each terrain cell.
    auto Clip=[](const FPolygon& Input,int32 Axis,double Boundary,double Side) {
        FPolygon Output;
        if(Input.IsEmpty()) return Output;
        FVector2D A=Input.Last();
        double DA=(A[Axis]-Boundary)*Side;
        for(FVector2D B:Input) {
            const double DB=(B[Axis]-Boundary)*Side;
            if(DA*DB<0) Output.Add(FMath::Lerp(A,B,DA/(DA-DB)));
            if(DB>=0) Output.Add(B);
            A=B; DA=DB;
        }
        return Output;
    };
    for(int32 I=Roof.First;I<Roof.End;++I) {
        const auto& Member=RoofMembers[I];
        const bool Round=Member.Pool==Floors;
        if(!Round && Member.Pool!=RectFloors) continue;
        FPolygon Rim;
        FBox2D Bounds(ForceInit);
        auto Add=[&](double X,double Y) {
            Rim.Add(FVector2D(Member.Built.TransformPosition(FVector(X,Y,0)))/100.);
            Bounds+=Rim.Last();
        };
        if(Round) {
            for(int32 J=0;J<48;++J) Add(50*FMath::Cos(J*PI/24),-50*FMath::Sin(J*PI/24));
        } else {
            Add(-50,-50); Add(-50,50); Add(50,50); Add(50,-50);
        }
        for(int32 J=1;J+1<Rim.Num();++J)
            Expected+=.5*FMath::Abs(FVector2D::CrossProduct(Rim[J]-Rim[0],Rim[J+1]-Rim[0]));
        for(int32 Tile=0;Tile<TerrainGrids.Num();++Tile) {
            const auto& Grid=TerrainGrids[Tile];
            if(Grid.X.Num()<2 || Grid.Y.Num()<2 || Grid.X.Last()<=Bounds.Min.X || Grid.X[0]>=Bounds.Max.X ||
               Grid.Y.Last()<=Bounds.Min.Y || Grid.Y[0]>=Bounds.Max.Y) continue;
            const auto* Mesh=TerrainTiles[Tile]->GetProcMeshSection(0);
            if(!Mesh) continue;
            const int32 XEnd=Interval(Grid.X,Bounds.Max.X),YEnd=Interval(Grid.Y,Bounds.Max.Y);
            for(int32 Y=Interval(Grid.Y,Bounds.Min.Y);Y<=YEnd;++Y) for(int32 X=Interval(Grid.X,Bounds.Min.X);X<=XEnd;++X) {
                auto Cut=Clip(Clip(Rim,0,Grid.X[X],1),0,Grid.X[X+1],-1);
                Cut=Clip(Clip(Cut,1,Grid.Y[Y],1),1,Grid.Y[Y+1],-1);
                if(Cut.Num()<3) continue;
                const FVector2D Start(Grid.X[X],Grid.Y[Y]),Span(Grid.X[X+1]-Grid.X[X],Grid.Y[Y+1]-Grid.Y[Y]);
                for(auto& P:Cut) P=(P-Start)/Span;
                const FGroundCell Faces(*Mesh,Grid.X.Num(),X,Y);
                for(bool First:{true,false}) {
                    const auto Polygon=ClipFace(Cut,First);
                    if(Polygon.Num()<3) continue;
                    const int32 Base=Vertices.Num();
                    for(const auto& P:Polygon) {
                        const FVector V=Faces.Point(P,First)+FVector(0,0,FieldLiftCm);
                        Vertices.Add(V); Normals.Add(Faces.FaceNormal(First));
                        const FVector Local=Member.Built.InverseTransformPosition(V);
                        UVs.Emplace(.5+Local.X/100.,.5+Local.Y/100.);
                        Room.Add(LocalXY(FVector2D(V)));
                        Limits.Add(Half);
                        const FVector2D D=Entry?Entry->Door-FVector2D(V):FVector2D::ZeroVector;
                        Threshold.Emplace(D|Out,D^Out);
                        if(CheckFloor) MaxError=FMath::Max(MaxError,FMath::Abs(V.Z-FieldLiftCm-100*DisplayedGround(V.X/100,V.Y/100)));
                    }
                    for(int32 J=1;J+1<Polygon.Num();++J) {
                        const double Area=.5*Span.X*Span.Y*FMath::Abs(FVector2D::CrossProduct(Polygon[J]-Polygon[0],Polygon[J+1]-Polygon[0]));
                        if(Area<1.e-9) continue;
                        Indices.Append({Base,Base+J,Base+J+1}); Drawn+=Area;
                    }
                }
            }
        }
    }
    if(!Indices.IsEmpty()) InteriorFloor->CreateMeshSection(0,Vertices,Indices,Normals,UVs,Room,Limits,Threshold,
        TArray<FColor>(),TArray<FProcMeshTangent>(),false);
    if(Drawn>0 && FMath::Abs(Expected-Drawn)<.001) FitHearth(Roof.Building);
    if(CheckFloor && Expected>0) {
        const auto* Section=InteriorFloor->GetProcMeshSection(0);
        bool Fits=Section && Section->ProcIndexBuffer.Num()==Indices.Num() && FMath::Abs(Expected-Drawn)<.001 && MaxError<.1;
        Fits &= Entry && Half.X>0 && Half.Y!=0 && Section && Section->ProcVertexBuffer.Num()==Vertices.Num();
        for(int32 I=0;Fits && I<Vertices.Num();++I) {
            const auto& Vertex=Section->ProcVertexBuffer[I];
            const FVector2D Position(Vertex.Position);
            const bool Inside=Entry->Round?Vertex.UV1.Size()<=Half.X+2.:
                FMath::Abs(Vertex.UV1.X)<=Half.X+2. && FMath::Abs(Vertex.UV1.Y)<=Half.Y+2.;
            auto WorldOffset=[](FVector2D XY,FVector2D Axis) {
                return Axis*XY.X+FVector2D(Axis.Y,-Axis.X)*XY.Y;
            };
            Fits=Vertex.UV2.Equals(Half,.01) && Inside &&
                WorldOffset(Vertex.UV1,Entry->Along).Equals(Position-Entry->Centre,.1) &&
                WorldOffset(Vertex.UV3,Out).Equals(Entry->Door-Position,.1);
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_INTERIOR_FLOOR_%s building=%llu area_m2=%.4f expected_m2=%.4f triangles=%d error_cm=%.4f"),
            Fits?TEXT("OK"):TEXT("FAILED"),Roof.Building,Drawn,Expected,Indices.Num()/3,MaxError);
    }
}

void AObserverScene::BuildFieldGround() {
    FieldGroundDirty=false;
    FieldGroundFocus=FVector2D(Focus)/100;
    FieldGroundRadius=FieldViewRadius();
    const FVector2D Extent(FieldGroundRadius);
    const FBox2D Window(FieldGroundFocus-Extent,FieldGroundFocus+Extent);
    const FBox2D Local(FieldGroundFocus-FVector2D(180),FieldGroundFocus+FVector2D(180));
    const bool Validate=FParse::Param(FCommandLine::Get(),TEXT("TCEValidateFoliageExclusions"));
    const double Started=FPlatformTime::Seconds();
    TArray<FVector> Vertices,Normals;
    TArray<int32> Indices;
    TArray<FVector2D> UVs,CropState,Harvest,PlotCoordinates;
    double ExpectedArea=0,ActualArea=0,ContactErrorCm=0;
    float MinWater=MAX_flt,MaxWater=-MAX_flt;
    int32 VisibleFields=0;
    bool Capped=false;
    TArray<const FFieldPresentation*> Nearby;
    for(const auto& Field:FieldPresentations)
        if(Field.Bounds.Intersect(Window)) Nearby.Add(&Field);
    // If the surface budget runs out, spend it on the nearest fields first.
    if(FieldGroundRadius>180.) Nearby.StableSort([this](const FFieldPresentation& A,const FFieldPresentation& B) {
        return A.Bounds.ComputeSquaredDistanceToPoint(FieldGroundFocus)<B.Bounds.ComputeSquaredDistanceToPoint(FieldGroundFocus);
    });
    double OuterArea=0;
    for(const auto* Candidate:Nearby) {
        const auto& Field=*Candidate;
        const FVector2D Low=FVector2D::Max(Field.Bounds.Min,Window.Min);
        const FVector2D Cleared(Field.ClearedX(),Field.Bounds.Max.Y);
        const FVector2D High=FVector2D::Min(Cleared,Window.Max);
        if(Low.X>=High.X || Low.Y>=High.Y) continue;
        ++VisibleFields;
        const double StandingFrom=Field.StandingFromX();
        // Normalize against worked bounds, never the moving camera or tile.
        const FVector2D WorkedSize=Cleared-Field.Bounds.Min;
        const double MaxMargin=Field.MarginFraction();
        const double Area=(High.X-Low.X)*(High.Y-Low.Y);
        ExpectedArea+=Area;
        if(Validate) {
            const FVector2D Inside=FVector2D::Max(FVector2D(0.),
                FVector2D::Min(High,Local.Max)-FVector2D::Max(Low,Local.Min));
            OuterArea+=Area-Inside.X*Inside.Y;
        }
        MinWater=FMath::Min(MinWater,Field.SoilWater); MaxWater=FMath::Max(MaxWater,Field.SoilWater);
        for(int32 Tile=0;Tile<TerrainGrids.Num() && !Capped;++Tile) {
            const auto& Grid=TerrainGrids[Tile];
            if(Grid.X.IsEmpty() || Grid.Y.IsEmpty() || Grid.X.Last()<=Low.X || Grid.X[0]>=High.X ||
               Grid.Y.Last()<=Low.Y || Grid.Y[0]>=High.Y) continue;
            const auto* Mesh=TerrainTiles[Tile]->GetProcMeshSection(0);
            if(!Mesh) continue;
            const int32 XEnd=Interval(Grid.X,High.X),YEnd=Interval(Grid.Y,High.Y);
            for(int32 Y=Interval(Grid.Y,Low.Y);Y<=YEnd && !Capped;++Y) for(int32 X=Interval(Grid.X,Low.X);X<=XEnd && !Capped;++X) {
                const double X0=Grid.X[X],Y0=Grid.Y[Y],DX=Grid.X[X+1]-X0,DY=Grid.Y[Y+1]-Y0;
                const double U0=FMath::Max(0.,(Low.X-X0)/DX),U1=FMath::Min(1.,(High.X-X0)/DX);
                const double V0=FMath::Max(0.,(Low.Y-Y0)/DY),V1=FMath::Min(1.,(High.Y-Y0)/DY);
                if(U0>=U1 || V0>=V1) continue;
                const FPolygon Rect{{U0,V0},{U0,V1},{U1,V1},{U1,V0}};
                const FGroundCell CellFaces(*Mesh,Grid.X.Num(),X,Y);
                for(bool First:{true,false}) {
                    const FPolygon Polygon=ClipFace(Rect,First);
                    if(Polygon.Num()<3) continue;
                    if(Indices.Num()/3+Polygon.Num()-2>MaxTriangles) { Capped=true; break; }
                    const FVector& Origin=First?CellFaces.A:CellFaces.D;
                    const FVector Normal=CellFaces.FaceNormal(First);
                    const int32 Start=Vertices.Num();
                    for(const FVector2D UV:Polygon) {
                        const FVector Point=CellFaces.Point(UV,First)+FVector(0,0,FieldLiftCm);
                        Vertices.Add(Point); Normals.Add(Normal); UVs.Add(FVector2D(Field.SoilWater,Field.Stage));
                        CropState.Add(FVector2D(Field.Growth,Field.GrowingWater()));
                        Harvest.Add(FVector2D(Point.X*.01-StandingFrom,MaxMargin));
                        PlotCoordinates.Add((FVector2D(Point)*.01-Field.Bounds.Min)/WorkedSize);
                        if(Validate) {
                            const double Offset=FVector::DotProduct(Point-Origin,Normal)/Normal.Z;
                            ContactErrorCm=FMath::Max(ContactErrorCm,FMath::Abs(Offset-FieldLiftCm));
                        }
                    }
                    for(int32 I=1;I+1<Polygon.Num();++I) {
                        Indices.Append({Start,Start+I,Start+I+1});
                        if(Validate) ActualArea+=FMath::Abs(FVector2D::CrossProduct(Polygon[I]-Polygon[0],Polygon[I+1]-Polygon[0]))*DX*DY*.5;
                    }
                }
            }
        }
        if(Capped) break;
    }
    FieldGroundTriangles=Indices.Num()/3;
    if(!Indices.IsEmpty()) FieldSurfaces->CreateMeshSection(0,Vertices,Indices,Normals,UVs,CropState,Harvest,
        PlotCoordinates,TArray<FColor>(),TArray<FProcMeshTangent>(),false);
    else FieldSurfaces->ClearAllMeshSections();
    if(Validate && VisibleFields) {
        UE_LOG(LogTemp,Display,TEXT("TCE_FIELD_WINDOW radius_m=%.0f outer_m2=%.3f clusters=%d"),
            FieldGroundRadius,OuterArea,CropInstanceCount());
        const auto* Drawn=FieldSurfaces->GetProcMeshSection(0);
        bool WaterMatches=Drawn && Drawn->ProcVertexBuffer.Num()==UVs.Num();
        bool StageMatches=WaterMatches;
        bool CoverMatches=WaterMatches;
        bool PlotMatches=WaterMatches;
        int32 StageVertices[4]={};
        for(int32 I=0;WaterMatches && I<UVs.Num();++I) {
            WaterMatches=FMath::IsNearlyEqual(double(Drawn->ProcVertexBuffer[I].UV0.X),UVs[I].X,0.00001);
            const double Stage=Drawn->ProcVertexBuffer[I].UV0.Y;
            StageMatches &= Stage==UVs[I].Y && Stage>=0 && Stage<4;
            CoverMatches &= Drawn->ProcVertexBuffer[I].UV1.Equals(CropState[I],.00001) &&
                Drawn->ProcVertexBuffer[I].UV2.Equals(Harvest[I],.001);
            const FVector2D Plot=Drawn->ProcVertexBuffer[I].UV3;
            PlotMatches &= Plot.Equals(PlotCoordinates[I],.00001) &&
                Plot.GetMin()>=-.00001 && Plot.GetMax()<=1.00001;
            if(StageMatches) ++StageVertices[int32(Stage)];
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_FIELD_STAGE_%s fallow=%d prepared=%d sown=%d reaped=%d"),
            StageMatches && WaterMatches?TEXT("OK"):TEXT("FAILED"),
            StageVertices[0],StageVertices[1],StageVertices[2],StageVertices[3]);
        UE_LOG(LogTemp,Display,TEXT("TCE_FIELD_COVER_%s vertices=%d"),
            CoverMatches && WaterMatches?TEXT("OK"):TEXT("FAILED"),UVs.Num());
        UE_LOG(LogTemp,Display,TEXT("TCE_FIELD_MARGIN_%s vertices=%d"),
            PlotMatches?TEXT("OK"):TEXT("FAILED"),PlotCoordinates.Num());
        const bool Fits=!Capped && FMath::Abs(ActualArea-ExpectedArea)<FMath::Max(.01,ExpectedArea*1e-7) && ContactErrorCm<.01;
        UE_LOG(LogTemp,Display,TEXT("TCE_FIELD_WATER_%s vertices=%d min=%.4f max=%.4f"),WaterMatches?TEXT("OK"):TEXT("FAILED"),UVs.Num(),MinWater,MaxWater);
        UE_LOG(LogTemp,Display,TEXT("TCE_FIELD_CONTACT_%s fields=%d triangles=%d area_m2=%.3f expected_m2=%.3f lift_cm=%.1f max_error_cm=%.5f capped=%d ms=%.3f"),
            Fits?TEXT("OK"):TEXT("FAILED"),VisibleFields,FieldGroundTriangles,ActualArea,ExpectedArea,FieldLiftCm,ContactErrorCm,Capped,1000.*(FPlatformTime::Seconds()-Started));
    }
}
