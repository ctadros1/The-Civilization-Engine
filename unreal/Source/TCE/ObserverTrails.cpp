#include "ObserverMode.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Engine/Texture2D.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "ProceduralMeshComponent.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"

namespace {
constexpr int32 TrailSide=2048;
constexpr double TrailIndexCellM=64., TrailTrunkClearanceM=.75;
constexpr double TrailReachM=3.;
constexpr double TrailPixelM=.5, TrailExtentM=TrailSide*TrailPixelM;

// Clip before tessellating long segments: work is bounded by the local cache extent.
bool ClipTrail(FVector2D& A,FVector2D& B,const FBox2D& Box) {
    const FVector2D D=B-A;
    double Lo=0,Hi=1;
    for(int32 Axis=0;Axis<2;++Axis) {
        if(FMath::Abs(D[Axis])<1e-10) {
            if(A[Axis]<Box.Min[Axis] || A[Axis]>Box.Max[Axis]) return false;
        } else {
            double T0=(Box.Min[Axis]-A[Axis])/D[Axis],T1=(Box.Max[Axis]-A[Axis])/D[Axis];
            if(T0>T1) Swap(T0,T1);
            Lo=FMath::Max(Lo,T0); Hi=FMath::Min(Hi,T1);
            if(Lo>Hi) return false;
        }
    }
    B=A+D*Hi; A+=D*Lo;
    return true;
}

double TrailDistance(const FVector2D& P,const FVector2D& A,const FVector2D& B) {
    const FVector2D D=B-A;
    const double T=FMath::Clamp(FVector2D::DotProduct(P-A,D)/FMath::Max(D.SizeSquared(),1e-12),0.,1.);
    return FVector2D::Distance(P,A+D*T);
}

// Match the web observer's width/opacity priors; neither is an engineered-road dimension.
double TrailOpacity(double Distance,float Wear) {
    const double HalfWidth=(1.2+1.3*Wear)*.5;
    return (1.-FMath::SmoothStep(HalfWidth*.65,HalfWidth+.25,Distance))*(.45+.45*Wear);
}
}

void AObserverScene::ReadTrails(const tce::wire::Paths* Paths) {
    if(Paths->rev()!=PathsRev) return;
    TrailSegments.Reset(); TrailCells.Reset();
    WornTiles.Reset();
    WearTileSide=WearColumns=0;
    const uint32 Side=Paths->tile_cells();
    if(Paths->worn() && Side && Side<=1024 && MapWidth>0 && MapHeight>0 &&
       Paths->tiles_x()==(uint32(MapWidth)+Side-1)/Side &&
       !FParse::Param(FCommandLine::Get(),TEXT("TCENoFootWear"))) {
        WearTileSide=int32(Side);
        WearColumns=int32(Paths->tiles_x());
        for(const auto* Tile:*Paths->worn()) {
            if(Tile->index()/Paths->tiles_x()>=(uint32(MapHeight)+Side-1)/Side ||
               !Tile->wear() || Tile->wear()->size()!=Side*Side) continue;
            // The FlatBuffer belongs to the reply, not the observer.
            WornTiles.Add(Tile->index()).Append(Tile->wear()->data(),int32(Side*Side));
        }
    }
    if(Paths->trails()) for(const auto* Trail:*Paths->trails()) {
        if(!Trail->points() || !FMath::IsFinite(Trail->wear())) continue;
        for(uint32 I=1;I<Trail->points()->size();++I) {
            const auto* Start=Trail->points()->Get(I-1); const auto* End=Trail->points()->Get(I);
            const FVector2D A(Start->x(),Start->y()),B(End->x(),End->y());
            if(!A.ContainsNaN() && !B.ContainsNaN() && FVector2D::DistSquared(A,B)>1e-8)
                TrailSegments.Add({A,B,FMath::Clamp(Trail->wear(),0.f,1.f)});
        }
    }
    // Index the authoritative segments independently of the camera texture. Canopies may
    // overhang a trail, but decorative trunks should not block its visible corridor.
    for(int32 Index=0;Index<TrailSegments.Num();++Index) {
        const auto& Segment=TrailSegments[Index];
        const int32 Steps=FMath::Max(1,FMath::CeilToInt(FVector2D::Distance(Segment.A,Segment.B)/TrailIndexCellM));
        for(int32 Step=0;Step<Steps;++Step) {
            const FVector2D A=FMath::Lerp(Segment.A,Segment.B,double(Step)/Steps);
            const FVector2D B=FMath::Lerp(Segment.A,Segment.B,double(Step+1)/Steps);
            const int32 MinX=FMath::FloorToInt((FMath::Min(A.X,B.X)-TrailReachM)/TrailIndexCellM),MaxX=FMath::FloorToInt((FMath::Max(A.X,B.X)+TrailReachM)/TrailIndexCellM);
            const int32 MinY=FMath::FloorToInt((FMath::Min(A.Y,B.Y)-TrailReachM)/TrailIndexCellM),MaxY=FMath::FloorToInt((FMath::Max(A.Y,B.Y)+TrailReachM)/TrailIndexCellM);
            for(int32 Y=MinY;Y<=MaxY;++Y) for(int32 X=MinX;X<=MaxX;++X)
                TrailCells.FindOrAdd(FIntPoint(X,Y)).AddUnique(Index);
        }
    }
    PresentedPathsRev=Paths->rev(); TrailsDirty=true;
}

uint8 AObserverScene::SurveyByte(int32 X,int32 Y) const {
    if(!WearTileSide || X<0 || Y<0 || X>=MapWidth || Y>=MapHeight) return 0;
    const auto* Tile=WornTiles.Find(uint32((Y/WearTileSide)*WearColumns+X/WearTileSide));
    return Tile?(*Tile)[(Y%WearTileSide)*WearTileSide+X%WearTileSide]:0;
}

// The material filters between cell centres. Use the same weights for
// the grass and ferns, independently of terrain LOD and window origin.
double AObserverScene::SurveyWear(FVector2D Metres) const {
    if(WornTiles.IsEmpty() || MapCell<=0.) return 0.;
    const FVector2D P=Metres/MapCell-FVector2D(.5,.5);
    const int32 X=FMath::FloorToInt(P.X),Y=FMath::FloorToInt(P.Y);
    const double A=FMath::Lerp(double(SurveyByte(X,Y)),double(SurveyByte(X+1,Y)),P.X-X);
    const double B=FMath::Lerp(double(SurveyByte(X,Y+1)),double(SurveyByte(X+1,Y+1)),P.X-X);
    return FMath::Lerp(A,B,P.Y-Y)/255.;
}

void AObserverScene::BuildTrailMask() {
    if(PresentedPathsRev==MAX_uint64) return;
    const FVector2D Centre=FVector2D(Focus)/100.;
    // World-aligned half-metre texels stay fixed while the cache moves in 128 m steps.
    const FVector2D Origin(FMath::FloorToDouble((Centre.X-TrailExtentM*.5)/128.)*128.,
        FMath::FloorToDouble((Centre.Y-TrailExtentM*.5)/128.)*128.);
    if(!TrailsDirty && TrailMask && Origin==TrailOrigin) return;
    const double Started=FPlatformTime::Seconds();
    TArray<uint8> Pixels; Pixels.Init(0,TrailSide*TrailSide);
    const FBox2D Bounds(Origin,Origin+FVector2D(TrailExtentM,TrailExtentM));
    int32 VisibleSegments=0;
    for(const auto& Segment:TrailSegments) {
        FVector2D A=Segment.A,B=Segment.B;
        if(!ClipTrail(A,B,Bounds.ExpandBy(2.))) continue;
        ++VisibleSegments;
        // Short capsule spans avoid filling an enormous diagonal segment's bounding box.
        const int32 Steps=FMath::Max(1,FMath::CeilToInt(FVector2D::Distance(A,B)/8.));
        const double Radius=(1.2+1.3*Segment.Wear)*.5+.25;
        for(int32 Step=0;Step<Steps;++Step) {
            const FVector2D Start=FMath::Lerp(A,B,double(Step)/Steps),End=FMath::Lerp(A,B,double(Step+1)/Steps);
            const int32 MinX=FMath::Clamp(FMath::FloorToInt((FMath::Min(Start.X,End.X)-Radius-Origin.X)/TrailPixelM),0,TrailSide-1);
            const int32 MaxX=FMath::Clamp(FMath::FloorToInt((FMath::Max(Start.X,End.X)+Radius-Origin.X)/TrailPixelM),0,TrailSide-1);
            const int32 MinY=FMath::Clamp(FMath::FloorToInt((FMath::Min(Start.Y,End.Y)-Radius-Origin.Y)/TrailPixelM),0,TrailSide-1);
            const int32 MaxY=FMath::Clamp(FMath::FloorToInt((FMath::Max(Start.Y,End.Y)+Radius-Origin.Y)/TrailPixelM),0,TrailSide-1);
            for(int32 Y=MinY;Y<=MaxY;++Y) for(int32 X=MinX;X<=MaxX;++X) {
                const FVector2D P=Origin+FVector2D((X+.5)*TrailPixelM,(Y+.5)*TrailPixelM);
                const uint8 Alpha=uint8(FMath::RoundToInt(255*TrailOpacity(TrailDistance(P,Start,End),Segment.Wear)));
                Pixels[Y*TrailSide+X]=FMath::Max(Pixels[Y*TrailSide+X],Alpha);
            }
        }
    }
    if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateTrails")) && TrailMaskRev==PresentedPathsRev && TrailPixels.Num()==Pixels.Num()) {
        const int32 DX=FMath::RoundToInt((Origin.X-TrailOrigin.X)/TrailPixelM),DY=FMath::RoundToInt((Origin.Y-TrailOrigin.Y)/TrailPixelM);
        int32 Overlap=0,Differences=0;
        for(int32 Y=FMath::Max(0,-DY);Y<FMath::Min(TrailSide,TrailSide-DY);++Y)
            for(int32 X=FMath::Max(0,-DX);X<FMath::Min(TrailSide,TrailSide-DX);++X) {
                ++Overlap;
                Differences+=FMath::Abs(int32(Pixels[Y*TrailSide+X])-int32(TrailPixels[(Y+DY)*TrailSide+X+DX]))>1;
            }
        UE_LOG(LogTemp,Display,TEXT("TCE_TRAIL_CACHE_%s overlap=%d differences=%d"),Differences?TEXT("FAILED"):TEXT("OK"),Overlap,Differences);
    }
    auto* Texture=UTexture2D::CreateTransient(TrailSide,TrailSide,PF_G8,NAME_None,
        TConstArrayView64<uint8>(Pixels.GetData(),Pixels.Num()));
    if(!Texture) { UE_LOG(LogTemp,Error,TEXT("TCE_TRAIL_MASK_FAILED allocation")); return; }
    Texture->SRGB=false; Texture->NeverStream=true; Texture->Filter=TF_Bilinear;
    Texture->AddressX=TA_Clamp; Texture->AddressY=TA_Clamp; Texture->UpdateResource();
    auto& Material=WeatherMaterials.FindOrAdd(TEXT("Ground"));
    if(!Material) Material=UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Terrain/Ground.Ground")),this);
    if(!Material) { UE_LOG(LogTemp,Error,TEXT("TCE_TRAIL_MASK_FAILED material")); return; }
    // A one-cell apron supplies the bilinear neighbours on both sides.
    // A 1 km window over an 8 m grid needs only 130 x 130 additional bytes.
    if(MapCell<=0. || TrailExtentM/MapCell>2048.) {
        UE_LOG(LogTemp,Error,TEXT("TCE_TRAIL_MASK_FAILED wear spacing")); return;
    }
    const FIntPoint StartCell(FMath::FloorToInt(Origin.X/MapCell)-1,FMath::FloorToInt(Origin.Y/MapCell)-1);
    const int32 Span=FMath::CeilToInt(TrailExtentM/MapCell)+2;
    TArray<uint8> Samples;
    Samples.SetNumUninitialized(Span*Span);
    int32 Worn=0,Changed=0,Common=0;
    const bool Check=FParse::Param(FCommandLine::Get(),TEXT("TCEValidateTrails")) &&
        TrailMaskRev==PresentedPathsRev && WearSide==Span;
    for(int32 Y=0;Y<Span;++Y) for(int32 X=0;X<Span;++X) {
        const FIntPoint CellXY=StartCell+FIntPoint(X,Y);
        const uint8 Value=SurveyByte(CellXY.X,CellXY.Y);
        Samples[Y*Span+X]=Value;
        Worn+=Value!=0;
        if(Check) {
            const FIntPoint Old=CellXY-WearStart;
            if(Old.X>=0 && Old.X<Span && Old.Y>=0 && Old.Y<Span) {
                ++Common;
                Changed+=Value!=WearPixels[Old.Y*Span+Old.X];
            }
        }
    }
    auto* Survey=UTexture2D::CreateTransient(Span,Span,PF_G8,NAME_None,
        TConstArrayView64<uint8>(Samples.GetData(),Samples.Num()));
    if(!Survey) { UE_LOG(LogTemp,Error,TEXT("TCE_TRAIL_MASK_FAILED wear allocation")); return; }
    Survey->SRGB=false; Survey->NeverStream=true; Survey->Filter=TF_Bilinear;
    Survey->AddressX=TA_Clamp; Survey->AddressY=TA_Clamp; Survey->UpdateResource();
    WearMask=Survey; WearSide=Span; WearStart=StartCell; WearPixels=MoveTemp(Samples);
    Material->SetTextureParameterValue(TEXT("WalkWear"),WearMask);
    Material->SetVectorParameterValue(TEXT("WearRegion"),
        FLinearColor(StartCell.X*MapCell*100.,StartCell.Y*MapCell*100.,Span*MapCell*100.,0.));
    UE_LOG(LogTemp,Display,TEXT("TCE_WEAR_WINDOW rev=%llu tiles=%d cells=%d worn=%d overlap=%d changed=%d"),
        PresentedPathsRev,WornTiles.Num(),WearPixels.Num(),Worn,Common,Changed);
    TrailMask=Texture; TrailPixels=MoveTemp(Pixels); TrailOrigin=Origin; TrailMaskRev=PresentedPathsRev; TrailsDirty=false;
    Material->SetTextureParameterValue(TEXT("TrailMask"),TrailMask);
    Material->SetVectorParameterValue(TEXT("TrailOrigin"),FLinearColor(Origin.X*100,Origin.Y*100,0,0));
    Material->SetScalarParameterValue(TEXT("TrailExtent"),TrailExtentM*100);
    Material->SetScalarParameterValue(TEXT("TrailMaskReady"),1);
    Terrain->SetMaterial(0,Material);
    for(const auto& Tile:TerrainTiles) Tile->SetMaterial(0,Material);
    FoliageDirty=true;
    UE_LOG(LogTemp,Display,TEXT("TCE_TRAIL_MASK rev=%llu segments=%d visible=%d bytes=%d origin_m=%.1f,%.1f extent_m=%.1f ms=%.3f"),
        PresentedPathsRev,TrailSegments.Num(),VisibleSegments,TrailPixels.Num(),Origin.X,Origin.Y,TrailExtentM,(FPlatformTime::Seconds()-Started)*1000);
}

bool AObserverScene::TrailAtTreeRoot(const FVector2D& Point) const {
    const auto* Candidates=TrailCells.Find(FIntPoint(FMath::FloorToInt(Point.X/TrailIndexCellM),FMath::FloorToInt(Point.Y/TrailIndexCellM)));
    if(Candidates) for(int32 Index:*Candidates) {
        const auto& Segment=TrailSegments[Index];
        if(TrailDistance(Point,Segment.A,Segment.B)<(1.2+1.3*Segment.Wear)*.5+.25+TrailTrunkClearanceM) return true;
    }
    return false;
}

// Keep the bare tread from TrailOverlaps. Outside it the strongest
// surveyed wear wins, independent of how the polyline is subdivided.
double AObserverScene::TrailPressure(const FVector2D& Root) const {
    double Pressure=0.;
    const FIntPoint CellId(FMath::FloorToInt(Root.X/TrailIndexCellM),FMath::FloorToInt(Root.Y/TrailIndexCellM));
    if(const auto* Nearby=TrailCells.Find(CellId)) for(int32 Index:*Nearby) {
        const auto& S=TrailSegments[Index];
        const double D=TrailDistance(Root,S.A,S.B);
        const double Tread=.85+.65*S.Wear;
        Pressure=FMath::Max(Pressure,S.Wear*(1.-FMath::SmoothStep(Tread,TrailReachM,D)));
    }
    return Pressure;
}

bool AObserverScene::TrailOverlaps(const FBox2D& Bounds) const {
    if(TrailPixels.Num()!=TrailSide*TrailSide || !Bounds.Intersect(FBox2D(TrailOrigin,TrailOrigin+FVector2D(TrailExtentM,TrailExtentM)))) return false;
    const int32 MinX=FMath::Clamp(FMath::FloorToInt((Bounds.Min.X-TrailOrigin.X)/TrailPixelM),0,TrailSide-1);
    const int32 MaxX=FMath::Clamp(FMath::FloorToInt((Bounds.Max.X-TrailOrigin.X)/TrailPixelM),0,TrailSide-1);
    const int32 MinY=FMath::Clamp(FMath::FloorToInt((Bounds.Min.Y-TrailOrigin.Y)/TrailPixelM),0,TrailSide-1);
    const int32 MaxY=FMath::Clamp(FMath::FloorToInt((Bounds.Max.Y-TrailOrigin.Y)/TrailPixelM),0,TrailSide-1);
    for(int32 Y=MinY;Y<=MaxY;++Y) for(int32 X=MinX;X<=MaxX;++X) if(TrailPixels[Y*TrailSide+X]>32) return true;
    return false;
}

bool AObserverScene::CheckTrails() const {
    const auto* Material=WeatherMaterials.FindRef(TEXT("Ground")).Get();
    UTexture* BoundTexture=nullptr; float Ready=0,Extent=0; FLinearColor Origin;
    bool Valid=Material && Material->GetTextureParameterValue(TEXT("TrailMask"),BoundTexture) && BoundTexture==TrailMask
        && Material->GetScalarParameterValue(TEXT("TrailMaskReady"),Ready) && Ready==1
        && Material->GetScalarParameterValue(TEXT("TrailExtent"),Extent) && Extent==TrailExtentM*100
        && Material->GetVectorParameterValue(TEXT("TrailOrigin"),Origin)
        && FMath::Abs(Origin.R-TrailOrigin.X*100)<.01 && FMath::Abs(Origin.G-TrailOrigin.Y*100)<.01
        && PresentedPathsRev==PathsRev && TrailMaskRev==PresentedPathsRev && !TrailsDirty && TrailPixels.Num()==TrailSide*TrailSide;
    FLinearColor Region;
    Valid &= WearMask && WearSide>0 && WearPixels.Num()==WearSide*WearSide &&
        WearMask->GetSizeX()==WearSide && WearMask->GetSizeY()==WearSide &&
        WearMask->GetPixelFormat()==PF_G8 && !WearMask->SRGB && WearMask->Filter==TF_Bilinear &&
        Material && Material->GetTextureParameterValue(TEXT("WalkWear"),BoundTexture) && BoundTexture==WearMask &&
        Material->GetVectorParameterValue(TEXT("WearRegion"),Region) &&
        FMath::Abs(Region.R-WearStart.X*MapCell*100.)<.1 && FMath::Abs(Region.G-WearStart.Y*MapCell*100.)<.1 &&
        FMath::Abs(Region.B-WearSide*MapCell*100.)<.1;
    for(const auto& Tile:TerrainTiles) Valid &= Tile->GetMaterial(0)==Material;
    int32 Centres=0,Missing=0,ClearanceFailures=0,TreeFailures=0,StockFailures=0,Stocks=0;
    if(Valid) {
        // Sample every source segment's midpoint, independently of clipped capsule spans.
        const FBox2D Interior(TrailOrigin+FVector2D(32,32),TrailOrigin+FVector2D(TrailExtentM-32,TrailExtentM-32));
        for(const auto& Segment:TrailSegments) {
            const FVector2D Mid=(Segment.A+Segment.B)*.5;
            if(!Interior.IsInside(Mid)) continue;
            const int32 X=FMath::FloorToInt((Mid.X-TrailOrigin.X)/TrailPixelM),Y=FMath::FloorToInt((Mid.Y-TrailOrigin.Y)/TrailPixelM);
            ++Centres; Missing += TrailPixels[Y*TrailSide+X]<32;
        }
        for(auto* Pool:GroundCoverPools()) for(int32 I=0;I<Pool->GetInstanceCount();++I) {
            FTransform Transform; Pool->GetInstanceTransform(I,Transform,true);
            const FBox Box=Pool->GetStaticMesh()->GetBoundingBox().TransformBy(Transform).ExpandBy(12.);
            ClearanceFailures += TrailOverlaps(FBox2D(FVector2D(Box.Min)/100.,FVector2D(Box.Max)/100.));
        }
        for(auto* Pool:{StandingStems.Get(),LeafyStems.Get(),FallenWood.Get(),ThatchingGrass.Get()}) {
            for(int32 I=0;I<Pool->GetInstanceCount();++I) {
                FTransform Pose;
                if(!Pool->GetStaticMesh() || !Pool->GetInstanceTransform(I,Pose,true)) {Valid=false;break;}
                const double Sweep=Pool==ThatchingGrass.Get()?12.:0.;
                const FBox Box=Pool->GetStaticMesh()->GetBoundingBox().TransformBy(Pose).ExpandBy(Sweep);
                StockFailures+=TrailOverlaps(FBox2D(FVector2D(Box.Min)/100.,FVector2D(Box.Max)/100.));
                ++Stocks;
            }
        }
    }
    // Independent full scan: catches omissions in the sparse placement index, including
    // trees beyond the texture cache. No arbitrary subsampling of accepted tree roots.
    for(auto* Trees:WoodlandPools()) for(int32 I=0;I<Trees->GetInstanceCount();++I) {
        FTransform Transform; Trees->GetInstanceTransform(I,Transform,true);
        const FVector2D Point=FVector2D(Transform.GetLocation())/100.;
        for(const auto& Segment:TrailSegments) if(TrailDistance(Point,Segment.A,Segment.B)<(1.2+1.3*Segment.Wear)*.5+.25+TrailTrunkClearanceM) {
            ++TreeFailures; break;
        }
    }
    Valid &= Centres>0 && Missing==0 && ClearanceFailures==0 && TreeFailures==0 && StockFailures==0;
    UE_LOG(LogTemp,Display,TEXT("TCE_TRAILS_%s rev=%llu segments=%d centres=%d missing=%d grass_overlap=%d tree_overlap=%d index_cells=%d stocks=%d stock_overlap=%d"),
        Valid?TEXT("OK"):TEXT("FAILED"),PresentedPathsRev,TrailSegments.Num(),Centres,Missing,ClearanceFailures,TreeFailures,TrailCells.Num(),Stocks,StockFailures);
    return Valid;
}

// Capture an existing surveyed segment in open ground; never add a demonstration path.
void AObserverScene::FocusTrail() {
    double Best=MAX_dbl; FVector2D BestPoint=FVector2D::ZeroVector; float Wear=0;
    for(const auto& Segment:TrailSegments) {
        const FVector2D Mid=(Segment.A+Segment.B)*.5;
        const int32 X=FMath::FloorToInt(Mid.X/Cell),Y=FMath::FloorToInt(Mid.Y/Cell);
        if(X<0 || Y<0 || X>=Width || Y>=Height || !WaterClasses.IsValidIndex(Y*Width+X) || WaterClasses[Y*Width+X]!=0) continue;
        bool Covered=false;
        for(const auto& Plot:BuildingPlots) if(Plot.ExpandBy(5).IsInside(Mid)) {Covered=true;break;}
        for(const auto& Plot:FieldPlots) if(Plot.ExpandBy(5).IsInside(Mid)) {Covered=true;break;}
        if(Covered) continue;
        const double Distance=FVector2D::DistSquared(Mid,FVector2D(Focus)/100.);
        if(Distance<Best) {Best=Distance;BestPoint=Mid;Wear=Segment.Wear;}
    }
    if(Best==MAX_dbl) { UE_LOG(LogTemp,Warning,TEXT("TCE_DEMO_TRAIL_FOCUS_MISSING")); return; }
    FollowId=0; Focus=FVector(BestPoint.X*100,BestPoint.Y*100,0);
    UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_TRAIL_FOCUS x_m=%.3f y_m=%.3f wear=%.4f"),BestPoint.X,BestPoint.Y,Wear);
}

void AObserverScene::MoveTrailCacheProbe() {
    if(!FParse::Param(FCommandLine::Get(),TEXT("TCEValidateTrailCache")) || DemoStarted<=0 ||
        TrailProbePhase>=3 || FPlatformTime::Seconds()-DemoStarted<1.+TrailProbePhase) return;
    if(TrailProbePhase==0) {TrailProbeOrigin=Focus; TrailProbeFollow=FollowId; FollowId=0;}
    Focus=TrailProbeOrigin;
    if(TrailProbePhase==0) Focus.X+=Focus.X<MapWidth*MapCell*50.?25600.:-25600.;
    if(TrailProbePhase==1) Focus.Y+=Focus.Y<MapHeight*MapCell*50.?25600.:-25600.;
    if(TrailProbePhase==2) FollowId=TrailProbeFollow;
    ++TrailProbePhase;
}
