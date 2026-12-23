#include "ObserverMode.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Engine/Texture2D.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "ProceduralMeshComponent.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"

namespace {
constexpr int32 MaskSide=1024;
constexpr double PixelM=.5, ExtentM=MaskSide*PixelM;

// An optical mixing weight, not a height correction. Five centimetres
// of moved earth per square metre gives half the saturated response.
uint8 Disturbance(double CubicM,double AreaM2,double Done,bool Platform) {
    // civ-land/earth.rs stores a platform's total cut, but pits and heaps
    // report the volume already moved. Do not discount the latter twice.
    const double Depth=CubicM*(Platform?FMath::Clamp(Done,0.,1.):1.)/AreaM2;
    return uint8(FMath::Max(1,FMath::RoundToInt(255.*Depth/(Depth+.05))));
}
}

// Platforms, pits and spoil heaps already change the kernel's terrain. Their worked
// footprints also cease to carry decorative plants. Planned or empty works clear nothing.
void AObserverScene::ReadEarthworks(const tce::wire::Earthworks* Works) {
    if(Works->rev()!=GroundRev) return;
    TArray<FBox2D> Plots;
    TArray<uint8> Disturbed;
    TArray<FPlotGrade> Grades;
    int32 Planned=0;
    if(Works->works()) for(const auto* Work:*Works->works()) {
        // Banks, ditches and enclosure sectors have separate line geometry, not this rectangle.
        if(Work->kind()>2) continue;
        const FVector2D Min(Work->x(),Work->y()),Size(Work->w(),Work->h());
        if(Min.ContainsNaN() || Size.ContainsNaN() || Size.X<=0 || Size.Y<=0 ||
            !FMath::IsFinite(Work->done()) || !FMath::IsFinite(Work->cut_m3())) continue;
        if(Work->done()<=0 || Work->cut_m3()<=0) { ++Planned; continue; }
        Plots.Emplace(Min,Min+Size);
        Disturbed.Add(Disturbance(Work->cut_m3(),Size.X*Size.Y,Work->done(),Work->kind()==0));
        if(Work->kind()==0 && FMath::IsFinite(Work->level_m()) &&
           FMath::IsFinite(Work->side_run()) && Work->side_run()>0)
            Grades.Add({Plots.Last(),Work->level_m(),Work->side_run(),FMath::Min(Work->done(),1.f),Work->building()});
    }
    if(Grades!=PlotGrades) { PlotGrades=MoveTemp(Grades); GradesDirty=true; }
    if(Disturbed!=SoilDisturbance) {
        SoilDisturbance=MoveTemp(Disturbed);
        EarthworkMaskDirty=true;
    }
    if(Plots!=EarthworkPlots) {
        EarthworkPlots=MoveTemp(Plots);
        PlotFoliageDirty=true; StockDirty=true; EarthworkMaskDirty=true;
    }
    PresentedEarthworksRev=Works->rev();
    UE_LOG(LogTemp,Display,TEXT("TCE_EARTHWORK_CLEARING rev=%llu worked=%d planned=%d"),
        GroundRev,EarthworkPlots.Num(),Planned);
}

// The raster already contains the cell-mean earth movement. Fit the remaining
// difference to the design level locally, never add the excavated volume again.
float AObserverScene::FoundationGround(float X,float Y) const {
    const float Bed=Ground(X,Y);
    const FVector2D P(X,Y);
    double SurfaceZ=Bed;
    for(const auto& Grade:NearGrades) {
        const double D2=Grade.Rect.ComputeSquaredDistanceToPoint(P);
        const double Rise=Grade.Level-Bed;
        if(D2>=FMath::Square(Rise*Grade.Run)) continue;
        const double Limit=FMath::Sqrt(D2)/Grade.Run;
        SurfaceZ+=Grade.Done*(Rise-FMath::Clamp(Rise,-Limit,Limit));
    }
    return float(SurfaceZ);
}

void AObserverScene::RefreshGrades() {
    GradesDirty=false;
    TArray<FPlotGrade> Next;
    const FVector2D View=FVector2D(Focus)/100.;
    auto Distance=[&](const FPlotGrade& G){return G.Rect.ComputeSquaredDistanceToPoint(View);};
    for(const auto& G:PlotGrades) if(Distance(G)<=10000.) Next.Add(G);
    // A dense settlement must not form an unbounded Cartesian product of edges.
    if(Next.Num()>32) {
        Next.StableSort([&](const auto& A,const auto& B){return Distance(A)<Distance(B);});
        Next.SetNum(32);
    }
    if(Next==NearGrades) return;
    auto Invalidate=[this](const TArray<FPlotGrade>& Grades) {
        for(int32 I=0;I<TerrainGrids.Num();++I) {
            const auto& Grid=TerrainGrids[I];
            if(Grid.X.IsEmpty() || Grid.Y.IsEmpty()) continue;
            const FBox2D Box(FVector2D(Grid.X[0],Grid.Y[0]),FVector2D(Grid.X.Last(),Grid.Y.Last()));
            for(const auto& G:Grades) if(Box.Intersect(G.Rect.ExpandBy(2.*Cell))) {
                TerrainSteps[I]=0;
                break;
            }
        }
    };
    Invalidate(NearGrades);
    Invalidate(Next);
    NearGrades=MoveTemp(Next);
    if(!BuildingQueryPending && BuildingGroundSamples.ContainsByPredicate([this](const FVector3f& P) {
        return FMath::Abs(FoundationGround(P.X,P.Y)-P.Z)>.001f;
    })) QueryBuildings();
}

void AObserverScene::RefineGradeAxes(FObserverTerrainGrid& Grid,const FBox2D& Box) const {
    auto Add=[](TArray<float>& Axis,double Min,double Max,double Low,double High) {
        for(double P:{Min-1.,Min,Max,Max+1.}) if(P>Low+.001 && P<High-.001) Axis.Add(float(P));
    };
    const int32 NX=Grid.X.Num(),NY=Grid.Y.Num();
    for(const auto& G:NearGrades) if(Box.Intersect(G.Rect.ExpandBy(2.*Cell))) {
        Add(Grid.X,G.Rect.Min.X,G.Rect.Max.X,Box.Min.X,Box.Max.X);
        Add(Grid.Y,G.Rect.Min.Y,G.Rect.Max.Y,Box.Min.Y,Box.Max.Y);
    }
    auto Finish=[](TArray<float>& Axis) {
        Axis.Sort();
        int32 N=1;
        for(int32 I=1;I<Axis.Num();++I) if(Axis[I]-Axis[N-1]>.0005f) Axis[N++]=Axis[I];
        Axis.SetNum(N);
    };
    if(Grid.X.Num()!=NX) Finish(Grid.X);
    if(Grid.Y.Num()!=NY) Finish(Grid.Y);
}

// Bounded presentation cache: real worked rectangles supply coverage, not a second
// terrain surface. World-aligned texels prevent camera movement from moving the soil.
void AObserverScene::BuildEarthworkMask() {
    if(PresentedEarthworksRev==MAX_uint64) return;
    const FVector2D Centre=FVector2D(Focus)/100.;
    const FVector2D Origin(FMath::FloorToDouble((Centre.X-ExtentM*.5)/64.)*64.,
        FMath::FloorToDouble((Centre.Y-ExtentM*.5)/64.)*64.);
    if(!EarthworkMaskDirty && EarthworkMask && Origin==EarthworkOrigin) return;
    const double Started=FPlatformTime::Seconds();
    TArray<uint8> Pixels; Pixels.Init(0,2*MaskSide*MaskSide);
    const FBox2D Window(Origin,Origin+FVector2D(ExtentM,ExtentM));
    int32 Visible=0;
    for(int32 I=0;I<EarthworkPlots.Num();++I) {
        const auto& Plot=EarthworkPlots[I];
        if(!Plot.Intersect(Window)) continue;
        ++Visible;
        const int32 MinX=FMath::Clamp(FMath::FloorToInt((Plot.Min.X-Origin.X)/PixelM),0,MaskSide-1);
        const int32 MaxX=FMath::Clamp(FMath::FloorToInt((Plot.Max.X-Origin.X)/PixelM),0,MaskSide-1);
        const int32 MinY=FMath::Clamp(FMath::FloorToInt((Plot.Min.Y-Origin.Y)/PixelM),0,MaskSide-1);
        const int32 MaxY=FMath::Clamp(FMath::FloorToInt((Plot.Max.Y-Origin.Y)/PixelM),0,MaskSide-1);
        for(int32 Y=MinY;Y<=MaxY;++Y) for(int32 X=MinX;X<=MaxX;++X) {
            const FVector2D P=Origin+FVector2D(X*PixelM,Y*PixelM);
            const double W=FMath::Max(0.,FMath::Min(P.X+PixelM,Plot.Max.X)-FMath::Max(P.X,Plot.Min.X));
            const double H=FMath::Max(0.,FMath::Min(P.Y+PixelM,Plot.Max.Y)-FMath::Max(P.Y,Plot.Min.Y));
            const int32 Index=2*(Y*MaskSide+X);
            const double Share=W*H/(PixelM*PixelM);
            Pixels[Index]=FMath::Max(Pixels[Index],uint8(FMath::RoundToInt(255*Share)));
            Pixels[Index+1]=FMath::Max(Pixels[Index+1],uint8(FMath::RoundToInt(SoilDisturbance[I]*Share)));
        }
    }
    // Excavation outside the visible window can advance without changing
    // either channel here. Keep the existing GPU resource in that case.
    if(EarthworkMask && Origin==EarthworkOrigin && Pixels==EarthworkPixels) {
        EarthworkMaskDirty=false;
        return;
    }
    if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateEarthworks")) && !EarthworkMaskDirty && EarthworkPixels.Num()==Pixels.Num()) {
        const int32 DX=FMath::RoundToInt((Origin.X-EarthworkOrigin.X)/PixelM),DY=FMath::RoundToInt((Origin.Y-EarthworkOrigin.Y)/PixelM);
        int32 Overlap=0,Differences=0;
        for(int32 Y=FMath::Max(0,-DY);Y<FMath::Min(MaskSide,MaskSide-DY);++Y)
            for(int32 X=FMath::Max(0,-DX);X<FMath::Min(MaskSide,MaskSide-DX);++X) {
                ++Overlap;
                const int32 New=2*(Y*MaskSide+X),Old=2*((Y+DY)*MaskSide+X+DX);
                Differences+=Pixels[New]!=EarthworkPixels[Old] || Pixels[New+1]!=EarthworkPixels[Old+1];
            }
        UE_LOG(LogTemp,Display,TEXT("TCE_EARTHWORK_CACHE_%s overlap=%d differences=%d"),Differences?TEXT("FAILED"):TEXT("OK"),Overlap,Differences);
    }
    auto* Texture=UTexture2D::CreateTransient(MaskSide,MaskSide,PF_R8G8,NAME_None,
        TConstArrayView64<uint8>(Pixels.GetData(),Pixels.Num()));
    if(!Texture) { UE_LOG(LogTemp,Error,TEXT("TCE_EARTHWORK_MASK_FAILED allocation")); return; }
    Texture->SRGB=false; Texture->NeverStream=true; Texture->Filter=TF_Bilinear;
    Texture->AddressX=TA_Clamp; Texture->AddressY=TA_Clamp; Texture->UpdateResource();
    auto& Material=WeatherMaterials.FindOrAdd(TEXT("Ground"));
    if(!Material) Material=UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Terrain/Ground.Ground")),this);
    if(!Material) { UE_LOG(LogTemp,Error,TEXT("TCE_EARTHWORK_MASK_FAILED material")); return; }
    EarthworkMask=Texture; EarthworkPixels=MoveTemp(Pixels); EarthworkOrigin=Origin; EarthworkMaskDirty=false;
    Material->SetTextureParameterValue(TEXT("EarthworkMask"),EarthworkMask);
    Material->SetVectorParameterValue(TEXT("EarthworkOrigin"),FLinearColor(Origin.X*100,Origin.Y*100,0,0));
    Material->SetScalarParameterValue(TEXT("EarthworkExtent"),ExtentM*100);
    Material->SetScalarParameterValue(TEXT("EarthworkMaskReady"),1);
    Material->SetScalarParameterValue(TEXT("WorkedSurfaceDetail"),
        FParse::Param(FCommandLine::Get(),TEXT("TCEUniformWorkedSoil"))?0.f:1.f);
    Terrain->SetMaterial(0,Material);
    for(const auto& Tile:TerrainTiles) Tile->SetMaterial(0,Material);
    UE_LOG(LogTemp,Display,TEXT("TCE_EARTHWORK_MASK works=%d visible=%d bytes=%d ms=%.3f"),
        EarthworkPlots.Num(),Visible,EarthworkPixels.Num(),(FPlatformTime::Seconds()-Started)*1000);
}

bool AObserverScene::CheckEarthworks() const {
    const auto* Material=WeatherMaterials.FindRef(TEXT("Ground")).Get();
    UTexture* Bound=nullptr; float Ready=0,Extent=0,Detail=0; FLinearColor Origin;
    bool Valid=Material && Material->GetTextureParameterValue(TEXT("EarthworkMask"),Bound) && Bound==EarthworkMask
        && Material->GetScalarParameterValue(TEXT("EarthworkMaskReady"),Ready) && Ready==1
        && Material->GetScalarParameterValue(TEXT("EarthworkExtent"),Extent) && Extent==ExtentM*100
        && Material->GetVectorParameterValue(TEXT("EarthworkOrigin"),Origin)
        && FMath::Abs(Origin.R-EarthworkOrigin.X*100)<.01 && FMath::Abs(Origin.G-EarthworkOrigin.Y*100)<.01
        && EarthworkMask && EarthworkMask->GetPixelFormat()==PF_R8G8 && !EarthworkMask->SRGB
        && Material->GetScalarParameterValue(TEXT("WorkedSurfaceDetail"),Detail)
        && Detail==(FParse::Param(FCommandLine::Get(),TEXT("TCEUniformWorkedSoil"))?0.f:1.f)
        && SoilDisturbance.Num()==EarthworkPlots.Num()
        && PresentedEarthworksRev==GroundRev && !EarthworkMaskDirty && EarthworkPixels.Num()==2*MaskSide*MaskSide;
    for(const auto& Tile:TerrainTiles) Valid &= Tile->GetMaterial(0)==Material;
    int32 Centres=0,Missing=0,GrassOverlap=0,TreeOverlap=0,SampledPixels=0,WrongPixels=0;
    const FBox2D Interior(EarthworkOrigin+FVector2D(16,16),EarthworkOrigin+FVector2D(ExtentM-16,ExtentM-16));
    if(Valid) for(const auto& Plot:EarthworkPlots) {
        const FVector2D Mid=Plot.GetCenter();
        if(!Interior.IsInside(Mid)) continue;
        ++Centres;
        const int32 X=FMath::FloorToInt((Mid.X-EarthworkOrigin.X)/PixelM),Y=FMath::FloorToInt((Mid.Y-EarthworkOrigin.Y)/PixelM);
        Missing += EarthworkPixels[2*(Y*MaskSide+X)]==0;
    }
    // Independent sparse oracle checks both uncovered ground and fully covered texels;
    // a white or shifted texture must fail even if each worked centre appears painted.
    int32 Mixed=0,MinMix=255,MaxMix=0;
    if(Valid) for(int32 Y=0;Y<MaskSide;Y+=13) for(int32 X=0;X<MaskSide;X+=13) {
        const FVector2D P=EarthworkOrigin+FVector2D((X+.5)*PixelM,(Y+.5)*PixelM);
        const FBox2D Pixel(P-FVector2D(PixelM*.5,PixelM*.5),P+FVector2D(PixelM*.5,PixelM*.5));
        bool Touches=false,Inside=false;
        int32 Expected=0;
        for(int32 I=0;I<EarthworkPlots.Num();++I) {
            const auto& Plot=EarthworkPlots[I];
            if(!Plot.Intersect(Pixel)) continue;
            const FVector2D Span=Plot.Max.ComponentMin(Pixel.Max)-Plot.Min.ComponentMax(Pixel.Min);
            Expected=FMath::Max(Expected,FMath::RoundToInt(SoilDisturbance[I]*Span.X*Span.Y/(PixelM*PixelM)));
            Touches|=Plot.Intersect(Pixel);
            Inside|=Plot.IsInside(Pixel.Min) && Plot.IsInside(Pixel.Max);
        }
        const int32 Value=EarthworkPixels[2*(Y*MaskSide+X)],Mix=EarthworkPixels[2*(Y*MaskSide+X)+1];
        WrongPixels+=(!Touches && Value!=0) || (Inside && Value!=255) || Mix>Value || Mix!=Expected;
        if(Inside) { ++Mixed; MinMix=FMath::Min(MinMix,Mix); MaxMix=FMath::Max(MaxMix,Mix); }
        ++SampledPixels;
    }
    for(auto* Pool:GroundCoverPools()) for(int32 I=0;I<Pool->GetInstanceCount();++I) {
        FTransform Transform; Pool->GetInstanceTransform(I,Transform,true);
        const FBox Bounds=Pool->GetStaticMesh()->GetBoundingBox().TransformBy(Transform).ExpandBy(12.);
        const FBox2D Foot(FVector2D(Bounds.Min)/100.,FVector2D(Bounds.Max)/100.);
        GrassOverlap+=EarthworkPlots.ContainsByPredicate([&](const FBox2D& Plot) {return Plot.Intersect(Foot);});
    }
    for(auto* Pool:WoodlandPools()) for(int32 I=0;I<Pool->GetInstanceCount();++I) {
        FTransform Transform; Pool->GetInstanceTransform(I,Transform,true);
        const FVector2D Root=FVector2D(Transform.GetLocation())/100.;
        TreeOverlap+=EarthworkPlots.ContainsByPredicate([&](const FBox2D& Plot) {return Plot.IsInside(Root);});
    }
    Valid &= Centres>0 && Missing==0 && GrassOverlap==0 && TreeOverlap==0 && WrongPixels==0;
    Valid &= Disturbance(1.,10.,.5,true)==128 && Disturbance(1.,10.,.5,false)==170 &&
        Disturbance(1.,10.,.25,true)==85;
    UE_LOG(LogTemp,Display,TEXT("TCE_WORKED_SOIL detail=%.0f interior=%d mix=%d:%d bytes=%d"),
        Detail,Mixed,Mixed?MinMix:0,MaxMix,EarthworkPixels.Num());
    UE_LOG(LogTemp,Display,TEXT("TCE_EARTHWORKS_%s rev=%llu worked=%d centres=%d missing=%d grass_overlap=%d tree_overlap=%d pixels=%d wrong_pixels=%d"),
        Valid?TEXT("OK"):TEXT("FAILED"),PresentedEarthworksRev,EarthworkPlots.Num(),Centres,Missing,GrassOverlap,TreeOverlap,SampledPixels,WrongPixels);
    return Valid;
}
