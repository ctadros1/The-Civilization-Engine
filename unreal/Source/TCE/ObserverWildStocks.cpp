// Camera-local representations of harvested resources. The kernel reports the
// mass in each patch. Individual stems and fallen limbs are stable visual samples.
#include "ObserverMode.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"

namespace w=tce::wire;

void AObserverScene::QueryWildStocks() {
    const FVector2D Centre(FMath::Clamp(Focus.X/100,0.,double(MapWidth)*MapCell),
                           FMath::Clamp(Focus.Y/100,0.,double(MapHeight)*MapCell));
    const int64 Quarter=FMath::FloorToInt64(Minute/15);
    if(Quarter==StockQuarter && FVector2D::DistSquared(Centre,StockQueryFocus)<FMath::Square(32.)) return;
    flatbuffers::FlatBufferBuilder Builder;
    const auto Ids=Builder.CreateVectorOfStrings(std::vector<std::string>{"poles","deadwood","reeds"});
    const w::Vec2 Point(Centre.X,Centre.Y);
    auto Body=w::CreateGetWildStocks(Builder,&Point,128,Ids);
    Builder.Finish(w::CreateQuery(Builder,w::QueryBody::GetWildStocks,Body.Union()));
    Session.Send(Builder,true);
    StockQuarter=Quarter; StockQueryFocus=Centre;
}

void AObserverScene::ReadWildStocks(const w::WildStocks* Stocks) {
    const int64 Count=int64(Stocks->width())*Stocks->height();
    if(!Stocks->layers() || Stocks->minute()<StockMinute || Count<=0 || Count>1024*1024 ||
       !FMath::IsFinite(Stocks->patch_side_m()) || Stocks->patch_side_m()<=0) return;
    TArray<float> Poles,Deadwood,Thatch;
    for(auto* Layer:*Stocks->layers()) {
        if(!Layer->resource_id() || !Layer->kg_per_ha() || Layer->kg_per_ha()->size()!=Count) return;
        const auto Id=Layer->resource_id()->string_view();
        if(Id=="reeds") Thatch.Append(Layer->kg_per_ha()->data(),Count);
        if(Id=="poles") Poles.Append(Layer->kg_per_ha()->data(),Count);
        if(Id=="deadwood") Deadwood.Append(Layer->kg_per_ha()->data(),Count);
    }
    const FIntPoint Origin(Stocks->x0(),Stocks->y0()),Size(Stocks->width(),Stocks->height());
    StockDirty |= Origin!=StockOrigin || Size!=StockSize || StockSideM!=Stocks->patch_side_m()
        || Poles!=PoleDensity || Deadwood!=DeadwoodDensity || Thatch!=ThatchDensity;
    StockOrigin=Origin; StockSize=Size; StockSideM=Stocks->patch_side_m(); StockMinute=Stocks->minute();
    ThatchDensity=MoveTemp(Thatch); PoleDensity=MoveTemp(Poles); DeadwoodDensity=MoveTemp(Deadwood);
}

void AObserverScene::BuildWildStocks() {
    const double Started=FPlatformTime::Seconds();
    StockDirty=false;
    constexpr double Radius=72.,Spacing=4.;
    const FVector2D Centre(Focus.X/100,Focus.Y/100);
    // Include the widest alternative crown in the plot prefilter.
    const UStaticMesh* LeafMesh=LeafyStems->GetStaticMesh();
    const double Padding=LeafMesh?FMath::Max(4.,LeafMesh->GetBounds().SphereRadius*.02):4.;
    const FBox2D Window(Centre-FVector2D(Radius+Padding),Centre+FVector2D(Radius+Padding));
    TArray<FBox2D> Plots;
    for(const auto& Plot:FieldPlots) if(Plot.Intersect(Window)) Plots.Add(Plot);
    for(const auto& Plot:BuildingPlots) if(Plot.Intersect(Window)) Plots.Add(Plot);
    for(const auto& Plot:EarthworkPlots) if(Plot.Intersect(Window)) Plots.Add(Plot);
    const int32 MinX=FMath::Max(0,FMath::FloorToInt((Centre.X-Radius)/Spacing));
    const int32 MinY=FMath::Max(0,FMath::FloorToInt((Centre.Y-Radius)/Spacing));
    const int32 MaxX=FMath::Min(FMath::CeilToInt(Width*Cell/Spacing),FMath::CeilToInt((Centre.X+Radius)/Spacing));
    const int32 MaxY=FMath::Min(FMath::CeilToInt(Height*Cell/Spacing),FMath::CeilToInt((Centre.Y+Radius)/Spacing));
    LeafyStems->ClearInstances();
    const FBox LeafBounds=LeafMesh?LeafMesh->GetBoundingBox():FBox(ForceInit);
    TArray<FTransform> LeafTransforms;
    auto Place=[&](UInstancedStaticMeshComponent* Pool,const TArray<float>& Densities,uint32 Salt,float SampleKg) {
        const bool TallGrass=Pool==ThatchingGrass.Get();
        const bool Poles=Pool==StandingStems.Get();
        Pool->ClearInstances();
        if(Densities.IsEmpty() || StockSideM<=0 || !Pool->GetStaticMesh()) return;
        const FBox MeshBox=Pool->GetStaticMesh()->GetBoundingBox();
        TArray<FTransform> Transforms;
        TArray<float> Shades;
        auto FitsHabitat=[&](const FBox2D& Foot) {
            if(Plots.ContainsByPredicate([&](const FBox2D& Plot){return Plot.Intersect(Foot);})) return false;
            const int32 X0=FMath::FloorToInt(Foot.Min.X/Cell),X1=FMath::FloorToInt(Foot.Max.X/Cell);
            const int32 Y0=FMath::FloorToInt(Foot.Min.Y/Cell),Y1=FMath::FloorToInt(Foot.Max.Y/Cell);
            if(X0<0 || Y0<0 || X1>=Width || Y1>=Height) return false;
            bool HabitatFits=true;
            for(int32 CY=Y0;CY<=Y1 && HabitatFits;++CY) for(int32 CX=X0;CX<=X1;++CX)
                if(WaterClasses[CY*Width+CX] || (!TallGrass && !Woodland[CY*Width+CX])) {HabitatFits=false;break;}
            return HabitatFits;
        };
        int32 OnTrail=0;
        for(int32 Y=MinY;Y<MaxY;++Y) for(int32 X=MinX;X<MaxX;++X) {
            FRandomStream Random(int32(uint32(X)*73856093u ^ uint32(Y)*19349663u ^ Salt));
            const double PX=(X+Random.FRand())*Spacing;
            const double PY=(Y+Random.FRand())*Spacing;
            const FVector2D Point(PX,PY);
            if(FVector2D::DistSquared(Point,Centre)>Radius*Radius) continue;
            const FIntPoint Patch(FMath::FloorToInt(PX/StockSideM)-StockOrigin.X,FMath::FloorToInt(PY/StockSideM)-StockOrigin.Y);
            if(Patch.X<0 || Patch.Y<0 || Patch.X>=StockSize.X || Patch.Y>=StockSize.Y) continue;
            // A sparse display sample of the available mass. A lighter patch retains
            // a subset of the same positions, including after a camera move or reload.
            const float Density=Densities[Patch.Y*StockSize.X+Patch.X];
            if(Random.FRand()>=FMath::Clamp(Density*float(Spacing*Spacing)/(10000.f*SampleKg),0.f,1.f)) continue;
            // One sample, several rooted shoots. Keep all shoots in the sampled
            // stock cell and draw the same subset when biomass declines.
            const float Vigour=TallGrass?FMath::SmoothStep(.18f,.82f,CoverNoise(Point,9.)):0.f;
            const int32 Shoots=TallGrass?3+FMath::RoundToInt(5*Vigour):1;
            const float Phase=TallGrass?Random.FRand()*2*PI:0.f;
            for(int32 I=0;I<Shoots;++I) {
                const float Scale=Random.FRandRange(.58f,1.12f),Yaw=Random.FRandRange(0.f,360.f);
                const double Distance=I?FMath::Sqrt(double(I))*Random.FRandRange(.39f,.57f):0.;
                const double Angle=Phase+I*2.39996323;
                const double RX=PX+Distance*FMath::Cos(Angle),RY=PY+Distance*FMath::Sin(Angle);
                if(I && (FMath::FloorToInt(RX/StockSideM)!=Patch.X+StockOrigin.X ||
                         FMath::FloorToInt(RY/StockSideM)!=Patch.Y+StockOrigin.Y ||
                         FVector2D::DistSquared(FVector2D(RX,RY),Centre)>Radius*Radius)) continue;
                FVector Normal;
                const double RootZ=DisplayedGround(RX,RY,&Normal)*100.;
                const FQuat TerrainRotation=Pool==FallenWood.Get()?FQuat::FindBetweenNormals(FVector::UpVector,Normal.GetSafeNormal()):FQuat::Identity;
                const double WidthScale=.68+.62*Scale;
                const double HeightScale=.92+.58*Vigour+.54*Scale-.24*Distance;
                const FTransform Pose(TerrainRotation*FQuat(FVector::UpVector,FMath::DegreesToRadians(Yaw)),
                                      FVector(RX*100,RY*100,RootZ),TallGrass?FVector(WidthScale,WidthScale,HeightScale):FVector(Scale));
                const FBox Box=MeshBox.TransformBy(Pose).ExpandBy(TallGrass?12.:0.);
                const FBox2D Foot(FVector2D(Box.Min)/100,FVector2D(Box.Max)/100);
                if(!FitsHabitat(Foot)) continue;
                // Stocks are patch totals. Keep illustrative stems, branches
                // and wind-blown shoots off the surveyed tread.
                if(TrailOverlaps(Foot)) { ++OnTrail; continue; }
                // The original stem owns eligibility. A broadleaf can replace
                // that one sample only if its full crown also fits. Never move
                // the root or roll again when the household cuts poles.
                if(Poles && LeafMesh) {
                    const int32 Index=FMath::FloorToInt(RY/Cell)*Width+FMath::FloorToInt(RX/Cell);
                    const float Woody=Woodland[Index]/255.f;
                    const float Edge=CoverNoise(Point,13.);
                    if(Random.FRand()<BroadleafFraction(Woody)*FMath::Lerp(1.65f,.35f,Edge)) {
                        const double Spread=.30+.48*Scale+.14*(1.-Edge);
                        const double Stature=.22+.59*Scale;
                        FTransform Sapling=Pose;
                        Sapling.SetScale3D(FVector(Spread,Spread,Stature));
                        const FBox Crown=LeafBounds.TransformBy(Sapling);
                        const FBox2D Area(FVector2D(Crown.Min)/100.,FVector2D(Crown.Max)/100.);
                        if(FitsHabitat(Area) && !TrailOverlaps(Area)) { LeafTransforms.Add(Sapling); continue; }
                    }
                }
                Transforms.Add(Pose);
                if(TallGrass) Shades.Add(.72f*(1-Vigour)+.28f*(1.12f-Scale));
            }
        }
        Pool->AddInstances(Transforms,false,false,false);
        if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateTrails")))
            UE_LOG(LogTemp,Display,TEXT("TCE_STOCK_CLEARANCE pool=%s on_trail=%d retained=%d"),
                *Pool->GetName(),OnTrail,Transforms.Num()+(Poles?LeafTransforms.Num():0));
        for(int32 I=0;I<Shades.Num();++I) Pool->SetCustomDataValue(I,0,Shades[I],false);
        if(!Shades.IsEmpty()) Pool->MarkRenderStateDirty();
    };
    Place(StandingStems,PoleDensity,0x1b873593u,12.f);
    LeafyStems->AddInstances(LeafTransforms,false,false,false);
    Place(FallenWood,DeadwoodDensity,0x85ebca6bu,16.f);
    // The kernel combines reeds and tall grass into a single thatching resource.
    // The whole clump shares one six-kilogram display sample.
    Place(ThatchingGrass,ThatchDensity,0xd322758bu,6.f);
    // Pair the focus patch's reported mass with counts for the whole view window.
    if(StockSideM>0) {
        const FIntPoint Patch(FMath::FloorToInt(Centre.X/StockSideM),FMath::FloorToInt(Centre.Y/StockSideM));
        const FIntPoint Local=Patch-StockOrigin;
        if(Local.X>=0 && Local.Y>=0 && Local.X<StockSize.X && Local.Y<StockSize.Y) {
            const int32 Index=Local.Y*StockSize.X+Local.X;
            UE_LOG(LogTemp,Display,TEXT("TCE_WILD_STOCKS minute=%lld patch=%d,%d patch_m=%.1f poles_kg_ha=%.3f deadwood_kg_ha=%.3f reeds_kg_ha=%.3f stems=%d limbs=%d tussocks=%d build_ms=%.3f"),
                StockMinute,Patch.X,Patch.Y,StockSideM,PoleDensity.IsValidIndex(Index)?PoleDensity[Index]:0.f,
                DeadwoodDensity.IsValidIndex(Index)?DeadwoodDensity[Index]:0.f,ThatchDensity.IsValidIndex(Index)?ThatchDensity[Index]:0.f,StandingStems->GetInstanceCount()+LeafyStems->GetInstanceCount(),
                FallenWood->GetInstanceCount(),ThatchingGrass->GetInstanceCount(),1000.*(FPlatformTime::Seconds()-Started));
        }
    }
}
