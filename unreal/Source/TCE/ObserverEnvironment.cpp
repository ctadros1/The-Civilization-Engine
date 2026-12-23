#include "ObserverMode.h"
#include "Async/ParallelFor.h"
#include "RiverRibbon.h"
#include "KernelTerrainSurface.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Camera/CameraComponent.h"
#include "ProceduralMeshComponent.h"
#include "Elements/PCGSurfaceSampler.h"
#include "Data/PCGBasePointData.h"
#include "Data/PCGPointArrayData.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "HAL/IConsoleManager.h"
#include "Engine/Texture2D.h"
#include "Engine/StaticMesh.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"

namespace w=tce::wire;

static TAutoConsoleVariable<float> CVarGrassRadius(TEXT("tce.GrassRadius"),80.f,TEXT("Ground-cover radius in metres (20-180)."));
static TAutoConsoleVariable<float> CVarGrassDensity(TEXT("tce.GrassDensity"),.75f,TEXT("Ground-cover candidates per square metre (0-1)."));
static TAutoConsoleVariable<int32> CVarGrassBudget(TEXT("tce.GrassMaxInstances"),20000,TEXT("Ground-cover budget (256-50000), or zero to disable."));
static TAutoConsoleVariable<float> CVarUnderstoryShare(TEXT("tce.UnderstoryShare"),.55f,TEXT("Maximum fern share of ground cover in woodland (0-1); uses the shared ground-cover budget."));
static TAutoConsoleVariable<float> CVarWoodlandRadius(TEXT("tce.WoodlandRadius"),600.f,TEXT("Minimum woodland view radius in metres (150-1000); grows with zoom up to 1000."));
static TAutoConsoleVariable<int32> CVarWoodlandBudget(TEXT("tce.WoodlandMaxInstances"),8000,TEXT("Woodland instance budget (256-16000), or zero to disable."));
static TAutoConsoleVariable<float> CVarBroadleafShare(TEXT("tce.WoodlandBroadleafShare"),.45f,TEXT("Maximum small broadleaf share at woodland edges (0-1); shares the woodland budget."));

float AObserverScene::BroadleafFraction(float Woody) {
    return FMath::Clamp(CVarBroadleafShare.GetValueOnGameThread(),0.f,1.f)*FMath::Lerp(1.f,.35f,Woody);
}

TArray<UInstancedStaticMeshComponent*> AObserverScene::WoodlandPools() const {
    return {TreesA.Get(),TreesB.Get(),BroadleafTrees.Get()};
}

int32 AObserverScene::WoodlandInstanceCount() const {
    int32 Count=0; for(auto* Pool:WoodlandPools()) Count+=Pool->GetInstanceCount();
    return Count;
}

// Cosmetic patchiness in world space; this is not biomass or a resource stock.
float AObserverScene::CoverNoise(const FVector2D& Metres,double Spacing) {
    const FVector2D P=Metres/Spacing;
    const int32 X=FMath::FloorToInt(P.X),Y=FMath::FloorToInt(P.Y);
    auto Value=[](int32 A,int32 B) {
        uint32 H=uint32(A)*73856093u ^ uint32(B)*19349663u;
        H^=H>>16; H*=0x7feb352du; H^=H>>15; H*=0x846ca68bu; H^=H>>16;
        return float(H&65535)/65535.f;
    };
    const float U=FMath::SmoothStep(0.f,1.f,float(P.X-X));
    const float V=FMath::SmoothStep(0.f,1.f,float(P.Y-Y));
    return FMath::Lerp(FMath::Lerp(Value(X,Y),Value(X+1,Y),U),
        FMath::Lerp(Value(X,Y+1),Value(X+1,Y+1),U),V);
}

static float CoverScale(float Patch,float Variation) {
    return FMath::Lerp(.75f,2.6f,Patch)*FMath::Lerp(.85f,1.15f,Variation);
}

void AObserverScene::UpdateWeather(const w::Clock* Clock) {
    if(!Clock || !Clock->weather()) return;
    // The kernel owns snow and the calendar. No accumulation, melt or crop simulation here.
    SnowLine=FMath::IsFinite(Clock->weather()->snow_line_m())?Clock->weather()->snow_line_m()*100:1e10f;
    ValleySnowMm=Clock->weather()->snow_mm();
    SoilSaturation=Clock->weather()->soil();
    FuelMoisture=Clock->weather()->fuel_moisture();
    PrecipitationMm=Clock->weather()->precip_mm();
    MeanTemperature=Clock->weather()->mean_c();
    // Map north is -Y; the kernel reports the direction the wind comes from.
    const float From=FMath::DegreesToRadians(Clock->weather()->wind_from_deg());
    const float SpeedMs=FMath::Max(0.f,Clock->weather()->wind_ms());
    const FLinearColor Wind(-FMath::Sin(From)*SpeedMs,FMath::Cos(From)*SpeedMs,0,0);
    HairWind=FVector(Wind.R,Wind.G,0.);
    const uint8 Month=Clock->month();
    Dormancy=(Month==12 || Month<=2)?1.f:(Month==11 || Month==3)?.55f:Month==10?.25f:0.f;
    for(const FName Name:{FName("Ground"),FName("Soil"),FName("DaubMaterial"),FName("GrassMaterial"),FName("UnderstoryMaterial"),FName("CropMaterial"),FName("ThatchMaterial"),FName("TileMaterial"),FName("Water")}) {
        auto& Material=WeatherMaterials.FindOrAdd(Name);
        if(!Material) {
            const FString Path=Name==TEXT("Ground")?TEXT("/Game/Terrain/Ground.Ground"):
                Name==TEXT("Soil")?TEXT("/Game/Terrain/FieldSoil.FieldSoil"):
                Name==TEXT("DaubMaterial")?TEXT("/Game/Terrain/DaubMaterial.DaubMaterial"):
                Name==TEXT("GrassMaterial")?TEXT("/Game/Vegetation/GrassMaterial.GrassMaterial"):
                Name==TEXT("UnderstoryMaterial")?TEXT("/Game/Vegetation/UnderstoryMaterial.UnderstoryMaterial"):
                FString::Printf(TEXT("/Game/Kit/%s.%s"),*Name.ToString(),*Name.ToString());
            Material=UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr,*Path),this);
        }
        if(Material) { Material->SetScalarParameterValue(TEXT("SnowLine"),SnowLine); Material->SetScalarParameterValue(TEXT("Dormancy"),Dormancy); }
    }
    Terrain->SetMaterial(0,WeatherMaterials.FindRef(TEXT("Ground")));
    if(auto* Daub=WeatherMaterials.FindRef(TEXT("DaubMaterial")).Get()) {
        Daub->SetScalarParameterValue(TEXT("SoilSaturation"),SoilSaturation);
        Daub->SetScalarParameterValue(TEXT("PrecipitationMm"),PrecipitationMm);
        Daub->SetScalarParameterValue(TEXT("MeanTemperature"),MeanTemperature);
        Daub->SetVectorParameterValue(TEXT("Wind"),Wind);
        Walls->SetMaterial(0,Daub);
        FlushWalls->SetMaterial(0,Daub);
        EarthReturns->SetMaterial(0,Daub);
        Gables->SetMaterial(0,Daub);
    }
    if(auto* GroundMaterial=WeatherMaterials.FindRef(TEXT("Ground")).Get()) {
        GroundMaterial->SetScalarParameterValue(TEXT("ValleySnowMm"),ValleySnowMm);
        GroundMaterial->SetScalarParameterValue(TEXT("SoilSaturation"),SoilSaturation);
        GroundMaterial->SetScalarParameterValue(TEXT("PrecipitationMm"),PrecipitationMm);
        GroundMaterial->SetScalarParameterValue(TEXT("MeanTemperature"),MeanTemperature);
        GroundMaterial->SetScalarParameterValue(TEXT("GroundPatchBlend"),
            FParse::Param(FCommandLine::Get(),TEXT("TCERegularGroundTiling"))?0.f:1.f);
        GroundMaterial->SetScalarParameterValue(TEXT("FreshGroundEnabled"),
            FParse::Param(FCommandLine::Get(),TEXT("TCEDryGroundOnly"))?0.f:1.f);
    }
    for(auto& Tile:TerrainTiles) Tile->SetMaterial(0,WeatherMaterials.FindRef(TEXT("Ground")));
    if(auto* Soil=WeatherMaterials.FindRef(TEXT("Soil")).Get()) {
        Soil->SetScalarParameterValue(TEXT("ValleySnowMm"),ValleySnowMm);
        Soil->SetScalarParameterValue(TEXT("GroundPatchBlend"),
            FParse::Param(FCommandLine::Get(),TEXT("TCERegularGroundTiling"))?0.f:1.f);
        FieldSurfaces->SetMaterial(0,Soil);
    }
    Grass->SetMaterial(0,WeatherMaterials.FindRef(TEXT("GrassMaterial")));
    for(auto& Cover:Understory) Cover->SetMaterial(0,WeatherMaterials.FindRef(TEXT("UnderstoryMaterial")));
    ThatchingGrass->SetMaterial(0,WeatherMaterials.FindRef(TEXT("GrassMaterial")));
    // Share one dynamic material per source surface across mature trees, young stems and fallen wood.
    auto WoodPools=WoodlandPools(); WoodPools.Append({FallenWood.Get(),StandingStems.Get(),LeafyStems.Get()});
    for(auto* Trees:WoodPools) {
        UStaticMesh* Mesh=Trees->GetStaticMesh();
        if(!Mesh) continue;
        for(int32 Slot=0;Slot<Mesh->GetStaticMaterials().Num();++Slot) {
            auto* Source=Mesh->GetMaterial(Slot);
            if(!Source) continue;
            auto& Material=WeatherMaterials.FindOrAdd(Source->GetFName());
            if(!Material) Material=UMaterialInstanceDynamic::Create(Source,this);
            Material->SetScalarParameterValue(TEXT("SnowLine"),SnowLine);
            Material->SetScalarParameterValue(TEXT("Dormancy"),Dormancy);
            Material->SetVectorParameterValue(TEXT("TreeWind"),Wind);
            Trees->SetMaterial(Slot,Material);
        }
    }
    for(const FName Name:{FName("GrassMaterial"),FName("UnderstoryMaterial")}) if(auto* Cover=WeatherMaterials.FindRef(Name).Get()) {
        // Map north is -Y; the kernel reports where wind comes from.
        const float Direction=FMath::DegreesToRadians(Clock->weather()->wind_from_deg());
        GroundCoverWindMs=Clock->weather()->wind_ms();
        const float Bend=FMath::Clamp(GroundCoverWindMs*1.4f,0.f,12.f);
        Cover->SetVectorParameterValue(TEXT("Wind"),FLinearColor(-FMath::Sin(Direction)*Bend,FMath::Cos(Direction)*Bend,0,0));
        Cover->SetScalarParameterValue(TEXT("SoilSaturation"),SoilSaturation);
    }
    if(auto* CropMaterial=WeatherMaterials.FindRef(TEXT("CropMaterial")).Get()) {
        CropMaterial->SetVectorParameterValue(TEXT("CropWind"),Wind);
        CropMaterial->SetScalarParameterValue(TEXT("CropTransmission"),.65f);
        for(auto* Crop:{Crops.Get(),CropSeedlings.Get(),CropLeafy.Get()}) Crop->SetMaterial(0,CropMaterial);
    }
    if(auto* WaterMaterial=WeatherMaterials.FindRef(TEXT("Water")).Get()) {
        WaterMaterial->SetVectorParameterValue(TEXT("Wind"),Wind);
        WaterMaterial->SetScalarParameterValue(TEXT("CurrentDetail"),FParse::Param(FCommandLine::Get(),TEXT("TCEWindOnlyWater"))?0.f:1.f);
        float NormalRefraction=0;
        if(FParse::Value(FCommandLine::Get(),TEXT("TCENormalRefraction="),NormalRefraction) && FMath::IsFinite(NormalRefraction))
            WaterMaterial->SetScalarParameterValue(TEXT("NormalRefraction"),FMath::Clamp(NormalRefraction,1.f,1.25f));
        for(int32 Slot=0;Slot<FMath::Max(1,Water->GetNumSections());++Slot)
            Water->SetMaterial(Slot,WaterMaterial);
    }
    auto* Thatch=WeatherMaterials.FindRef(TEXT("ThatchMaterial")).Get();
    if(Thatch) Thatch->SetScalarParameterValue(TEXT("FuelMoisture"),FuelMoisture);
    for(auto* Pool:{Roofs.Get(),RoofPanels.Get(),RoofWedges.Get(),ThatchCrowns.Get(),ThatchFolds.Get(),ThatchCourses.Get(),CutawayWedges.Get()}) Pool->SetMaterial(0,Thatch);
    TileRoofs->SetMaterial(0,WeatherMaterials.FindRef(TEXT("TileMaterial")));
}

bool AObserverScene::CheckWoodlandWeather() const {
    int32 Slots=0,RootSamples=0;
    FLinearColor ExpectedWind=FLinearColor::Black;
    const auto* WaterMaterial=WeatherMaterials.FindRef(TEXT("Water")).Get();
    bool Matches=WaterMaterial && WaterMaterial->GetVectorParameterValue(TEXT("Wind"),ExpectedWind);
    auto WoodPools=WoodlandPools(); WoodPools.Append({StandingStems.Get(),FallenWood.Get(),LeafyStems.Get()});
    for(auto* Trees:WoodPools) for(int32 Slot=0;Slot<Trees->GetNumMaterials();++Slot) {
        const auto* Material=Cast<UMaterialInstanceDynamic>(Trees->GetMaterial(Slot));
        float BoundLine=0;
        Matches &= Material && Material->GetScalarParameterValue(TEXT("SnowLine"),BoundLine) && BoundLine==SnowLine;
        FLinearColor BoundWind=FLinearColor::Black;
        Matches &= Material && Material->GetVectorParameterValue(TEXT("TreeWind"),BoundWind)
            && BoundWind.Equals(ExpectedWind,.001f);
        ++Slots;
    }
    for(auto* Trees:WoodlandPools()) {
        Matches &= Trees->bEvaluateWorldPositionOffset && Trees->GetWorldPositionOffsetDisableDistance()==14000;
        for(int32 I=0;I<Trees->GetInstanceCount();I+=FMath::Max(1,Trees->GetInstanceCount()/32)) {
            FTransform Transform;
            Matches &= Trees->GetInstanceTransform(I,Transform,true) && Trees->PerInstanceSMCustomData.IsValidIndex(I*2+1);
            if(!Matches) break;
            Matches &= FMath::Abs(Trees->PerInstanceSMCustomData[I*2]-Transform.GetLocation().Z)<.01
                && FMath::Abs(Trees->PerInstanceSMCustomData[I*2+1]-Trees->GetStaticMesh()->GetBoundingBox().Max.Z*Transform.GetScale3D().Z)<.01;
            ++RootSamples;
        }
    }
    Matches &= !FallenWood->bEvaluateWorldPositionOffset && !StandingStems->bEvaluateWorldPositionOffset && !LeafyStems->bEvaluateWorldPositionOffset;
    const auto* Leaves=WeatherMaterials.FindRef(TEXT("BroadleafLeaves")).Get();
    float BoundDormancy=-1;
    Matches &= Leaves && Leaves->GetScalarParameterValue(TEXT("Dormancy"),BoundDormancy) && BoundDormancy==Dormancy;
    UE_LOG(LogTemp,Display,TEXT("TCE_BROADLEAF_WEATHER_%s count=%d dormancy=%.3f"),Matches?TEXT("OK"):TEXT("FAILED"),BroadleafTrees->GetInstanceCount(),BoundDormancy);
    UE_LOG(LogTemp,Display,TEXT("TCE_TREE_WIND_%s x_ms=%.4f y_ms=%.4f roots=%d"),
        Matches?TEXT("OK"):TEXT("FAILED"),ExpectedWind.R,ExpectedWind.G,RootSamples);
    UE_LOG(LogTemp,Display,TEXT("TCE_TREE_WEATHER_%s slots=%d snow_line_cm=%.1f"),Matches&&Slots?TEXT("OK"):TEXT("FAILED"),Slots,SnowLine);
    return Matches && Slots>0;
}

bool AObserverScene::CheckRoofWeather() const {
    const auto* Material=WeatherMaterials.FindRef(TEXT("ThatchMaterial")).Get();
    float Moisture=0,Line=0;
    bool Matches=Material && Material->GetScalarParameterValue(TEXT("FuelMoisture"),Moisture)
        && Material->GetScalarParameterValue(TEXT("SnowLine"),Line)
        && Moisture==FuelMoisture && Line==SnowLine;
    UInstancedStaticMeshComponent* const Pools[]={Roofs.Get(),RoofPanels.Get(),RoofWedges.Get(),ThatchCrowns.Get(),ThatchFolds.Get(),ThatchCourses.Get(),CutawayWedges.Get()};
    for(auto* Pool:Pools) Matches &= Pool->GetMaterial(0)==Material;
    UE_LOG(LogTemp,Display,TEXT("TCE_ROOF_WEATHER_%s fuel_moisture=%.4f snow_line_cm=%.1f pools=%d"),
        Matches?TEXT("OK"):TEXT("FAILED"),Moisture,Line,int32(UE_ARRAY_COUNT(Pools)));
    return Matches;
}

// Share one small set of contact points across all standing grain. Read
// the already fitted rig, including local turns and hands, never the
// kernel's common plot centre. No collision bodies or instance rebuilds.
void AObserverScene::UpdateCropContacts(bool Inspect) {
    auto* Material=WeatherMaterials.FindRef(TEXT("CropMaterial")).Get();
    if(!Material) return;
    static const FName Names[]={TEXT("CropContact0"),TEXT("CropContact1"),TEXT("CropContact2"),TEXT("CropContact3"),
        TEXT("CropContact4"),TEXT("CropContact5"),TEXT("CropContact6"),TEXT("CropContact7")};
    constexpr int32 Limit=UE_ARRAY_COUNT(Names);
    FLinearColor Points[Limit];
    int32 Count=0,Bodies=0;
    bool Followed=false;
    const FVector Eye=Camera->GetComponentLocation();
    const auto& Rig=RigHistory;
    if(!DisableCropContacts && Crops->GetInstanceCount() && FMath::Abs(Eye.Z-Focus.Z)<2500.) {
        TArray<TPair<double,int32>,TInlineAllocator<128>> Candidates;
        for(int32 I=0;I<Rig.Owners.Num();++I) {
            const FVector Hip=Rig.Tunics[I].GetLocation();
            if(FVector::DistSquared(Eye,Hip)>FMath::Square(2500.)) continue;
            const FVector2D At=FVector2D(Hip)*.01;
            if(!PlantedPlots.ContainsByPredicate([&](const FFieldPresentation& Plot) {
                return Plot.Growth>=.70f && Plot.Bounds.IsInside(At) && At.X>=Plot.StandingFromX();
            })) continue;
            Candidates.Emplace(Rig.Owners[I]==FollowId?-1.:FVector::DistSquared2D(Hip,Focus),I);
        }
        Candidates.Sort([](const auto& A,const auto& B){return A.Key==B.Key?A.Value<B.Value:A.Key<B.Key;});
        auto Add=[&](FVector At,double Radius) {
            Points[Count++]=FLinearColor(float(At.X),float(At.Y),float(Radius),0);
        };
        // Reserve room for the nearest hands. Prefer whole bodies over
        // individual fingers when many people are in the same stand.
        Bodies=FMath::Min(6,Candidates.Num());
        for(int32 J=0;J<Bodies;++J) {
            const int32 I=Candidates[J].Value;
            const auto& Torso=Rig.Tunics[I];
            Followed|=Rig.Owners[I]==FollowId;
            Add(Torso.TransformPosition(FVector(0,0,24)),64.*Torso.GetScale3D().Z);
        }
        for(int32 J=0;J<Bodies && Count+1<Limit;++J) {
            const int32 I=Candidates[J].Value;
            for(const auto* Hand:{&Rig.Left[I],&Rig.Right[I]})
                Add(Hand->GetLocation(),38.*Hand->GetScale3D().Z);
        }
    }
    for(int32 I=0;I<FMath::Max(ActiveCropContacts,Count);++I)
        Material->SetVectorParameterValue(Names[I],I<Count?Points[I]:FLinearColor::Transparent);
    ActiveCropContacts=Count;
    if(!Inspect) return;
    auto* Cut=CropStubble->GetMaterial(0);
    bool Valid=Cut && Cut!=Material && Crops->GetMaterial(0)==Material;
    for(int32 I=0;I<Limit;++I) {
        FLinearColor Actual,Stubble;
        Valid &= Material->GetVectorParameterValue(Names[I],Actual) &&
            Actual.Equals(I<Count?Points[I]:FLinearColor::Transparent,.01f) &&
            Cut && Cut->GetVectorParameterValue(Names[I],Stubble) && Stubble.B==0.f;
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_CROP_PARTING_%s enabled=%d bodies=%d hands=%d followed=%d"),
        Valid?TEXT("OK"):TEXT("FAILED"),int32(!DisableCropContacts),Bodies,Count-Bodies,int32(Followed));
}

bool AObserverScene::CheckCropWind() const {
    const auto* Crop=WeatherMaterials.FindRef(TEXT("CropMaterial")).Get();
    const auto* WaterMaterial=WeatherMaterials.FindRef(TEXT("Water")).Get();
    FLinearColor Wind=FLinearColor::Black,WaterWind=FLinearColor::Black,CutWind=FLinearColor::Black;
    bool Matches=Crop && Crop->GetVectorParameterValue(TEXT("CropWind"),Wind) &&
        WaterMaterial && WaterMaterial->GetVectorParameterValue(TEXT("Wind"),WaterWind) &&
        Wind.Equals(WaterWind,.001f) && FMath::Abs(FVector2D(Wind.R,Wind.G).Size()-GroundCoverWindMs)<.001;
    int32 Sampled=0;
    for(auto* Pool:{Crops.Get(),CropLeafy.Get(),CropSeedlings.Get()}) {
        Matches &= Pool->GetMaterial(0)==Crop && Pool->GetWorldPositionOffsetDisableDistance()==5200;
        const int32 Count=Pool->GetInstanceCount();
        for(int32 I=0;I<Count;I+=FMath::Max(1,Count/32)) {
            FTransform Transform;
            const int32 Slot=CropCustomDataCount*I+CropRootHeight;
            Matches &= Pool->GetInstanceTransform(I,Transform,true) && Pool->PerInstanceSMCustomData.IsValidIndex(Slot) &&
                FMath::Abs(Pool->PerInstanceSMCustomData[Slot]-Transform.GetLocation().Z)<.01;
            ++Sampled;
        }
    }
    auto* Cut=CropStubble->GetMaterial(0);
    float LeafLight=0,StemLight=0;
    Matches &= Crop && Crop->GetScalarParameterValue(TEXT("CropTransmission"),LeafLight) &&
        Cut && Cut->GetScalarParameterValue(TEXT("CropTransmission"),StemLight) &&
        FMath::IsNearlyEqual(LeafLight,.65f) && FMath::IsNearlyEqual(StemLight,.12f);
    UE_LOG(LogTemp,Display,TEXT("TCE_CROP_LIGHT leaves=%.3f cut=%.3f"),LeafLight,StemLight);
    Matches &= Cut && Cut!=Crop && Cut->GetVectorParameterValue(TEXT("CropWind"),CutWind) &&
        CutWind.R==0 && CutWind.G==0;
    UE_LOG(LogTemp,Display,TEXT("TCE_CROP_WIND_%s x_ms=%.4f y_ms=%.4f root_samples=%d cut_patches=%d"),
        Matches?TEXT("OK"):TEXT("FAILED"),Wind.R,Wind.G,Sampled,CropStubble->GetInstanceCount());
    return Matches;
}

bool AObserverScene::CheckGroundWeather() const {
    const auto* Material=WeatherMaterials.FindRef(TEXT("Ground")).Get();
    const auto* Field=WeatherMaterials.FindRef(TEXT("Soil")).Get();
    const auto HasSnowInputs=[this](const UMaterialInstanceDynamic* Surface) {
        float Line=0, Water=0;
        return Surface && Surface->GetScalarParameterValue(TEXT("SnowLine"),Line)
            && Surface->GetScalarParameterValue(TEXT("ValleySnowMm"),Water)
            && Line==SnowLine && Water==ValleySnowMm && Water>=0 && FMath::IsFinite(Water);
    };
    const bool SnowMatches=HasSnowInputs(Material) && HasSnowInputs(Field)
        && FieldSurfaces->GetMaterial(0)==Field;
    UE_LOG(LogTemp,Display,TEXT("TCE_SNOW_SURFACE_%s line_cm=%.1f valley_mm=%.3f field_triangles=%d"),
        SnowMatches?TEXT("OK"):TEXT("FAILED"),SnowLine,ValleySnowMm,FieldGroundTriangles);
    float Soil=0, Rain=0, Temperature=0, PatchBlend=0, FreshGround=0;
    bool Matches=SnowMatches && Material && Material->GetScalarParameterValue(TEXT("SoilSaturation"),Soil)
        && Material->GetScalarParameterValue(TEXT("PrecipitationMm"),Rain)
        && Material->GetScalarParameterValue(TEXT("MeanTemperature"),Temperature)
        && Material->GetScalarParameterValue(TEXT("GroundPatchBlend"),PatchBlend)
        && PatchBlend==(FParse::Param(FCommandLine::Get(),TEXT("TCERegularGroundTiling"))?0.f:1.f)
        && Material->GetScalarParameterValue(TEXT("FreshGroundEnabled"),FreshGround)
        && FreshGround==(FParse::Param(FCommandLine::Get(),TEXT("TCEDryGroundOnly"))?0.f:1.f)
        && Soil==SoilSaturation && Rain==PrecipitationMm && Temperature==MeanTemperature
        && Terrain->GetMaterial(0)==Material;
    for(const auto& Tile:TerrainTiles) Matches &= Tile->GetMaterial(0)==Material;
    UE_LOG(LogTemp,Display,TEXT("TCE_GROUND_WEATHER_%s soil=%.4f precip_mm=%.3f mean_c=%.3f tiles=%d"),
        Matches?TEXT("OK"):TEXT("FAILED"),Soil,Rain,Temperature,TerrainTiles.Num());
    UE_LOG(LogTemp,Display,TEXT("TCE_GROUND_PATCHES enabled=%.0f"),PatchBlend);
    UE_LOG(LogTemp,Display,TEXT("TCE_FRESH_GROUND enabled=%.0f"),FreshGround);
    const auto* Daub=WeatherMaterials.FindRef(TEXT("DaubMaterial")).Get();
    const auto* WaterMaterial=WeatherMaterials.FindRef(TEXT("Water")).Get();
    float Line=0;
    FLinearColor Wind,ExpectedWind;
    bool Bound=Daub && Daub->GetScalarParameterValue(TEXT("SoilSaturation"),Soil)
        && Daub->GetScalarParameterValue(TEXT("PrecipitationMm"),Rain)
        && Daub->GetScalarParameterValue(TEXT("MeanTemperature"),Temperature)
        && Daub->GetScalarParameterValue(TEXT("SnowLine"),Line)
        && Soil==SoilSaturation && Rain==PrecipitationMm && Temperature==MeanTemperature && Line==SnowLine
        && Daub->GetVectorParameterValue(TEXT("Wind"),Wind) && WaterMaterial
        && WaterMaterial->GetVectorParameterValue(TEXT("Wind"),ExpectedWind)
        && Wind.R==ExpectedWind.R && Wind.G==ExpectedWind.G;
    for(auto* Pool:{Walls.Get(),Gables.Get(),FlushWalls.Get(),EarthReturns.Get()})
        Bound &= Pool->GetMaterial(0)==Daub && Pool->NumCustomDataFloats==2
            && Pool->PerInstanceSMCustomData.Num()==2*Pool->GetInstanceCount();
    for(auto* Pool:{StoneWalls.Get(),StoneGables.Get(),BrickWalls.Get(),BrickGables.Get(),Floors.Get()})
        Bound &= Pool->GetMaterial(0)!=Daub;
    UE_LOG(LogTemp,Display,TEXT("TCE_DAUB_WEATHER_%s panels=%d gables=%d soil=%.4f precip_mm=%.3f mean_c=%.3f"),
        Bound?TEXT("OK"):TEXT("FAILED"),Walls->GetInstanceCount()+FlushWalls->GetInstanceCount()+EarthReturns->GetInstanceCount(),Gables->GetInstanceCount(),Soil,Rain,Temperature);
    return Matches && Bound;
}

// Compare the rendered root plane with the soil at nine points inside
// each patch. Run only on request, outside the timed frame interval.
bool AObserverScene::CheckCropContact() const {
    int32 Patches=0, Tilted=0, Samples=0;
    int32 Borders=0,InsideCount=0,StubbleCount=0;
    double MarginError=0.;
    double Sum=0., Flat=0., Peak=0., Centre=0., Near=0., NearPeak=0., Plane=0.;
    int32 Interior=0;
    bool Valid=true;
    for(auto* Pool:{Crops.Get(),CropLeafy.Get(),CropSeedlings.Get(),CropStubble.Get()}) {
        const auto& Data=Pool->PerInstanceSMCustomData;
        const int32 Count=Pool->GetInstanceCount();
        if(Pool->NumCustomDataFloats!=CropCustomDataCount || Data.Num()!=Count*CropCustomDataCount) return false;
        for(int32 I=0;I<Count;++I) {
            FTransform T;
            if(!Pool->GetInstanceTransform(I,T,true) || T.ContainsNaN()) return false;
            const double Base=T.GetLocation().Z;
            Valid &= FMath::Abs(Data[I*CropCustomDataCount+CropHeightScale]-T.GetScale3D().Z)<.0001 &&
                FMath::Abs(Data[I*CropCustomDataCount+CropRootHeight]-Base)<.01 && T.GetUnitAxis(EAxis::Z).Z>0.;
            // Reconstruct distance in metres from the actual root and the
            // live plot. This also catches stale margin data after swap removal.
            const FVector2D Root=FVector2D(T.GetLocation())*.01;
            const auto* Plot=PlantedPlots.FindByPredicate([&](const auto& F){return F.Bounds.IsInside(Root);});
            if(!Plot) return false;
            const FVector2D End(Plot->ClearedX(),Plot->Bounds.Max.Y);
            const FVector2D Size=End-Plot->Bounds.Min;
            const FVector2D Gap=FVector2D::Min(Root-Plot->Bounds.Min,End-Root);
            const double MarginWidth=FMath::Min(.2025,3.6/Size.GetMax());
            const double D=FMath::Clamp((Gap/Size).GetMin()/MarginWidth,0.,1.);
            const bool Cut=Pool==CropStubble.Get();
            const double Expected=Cut?0.:1.-D*D*(3.-2.*D);
            const float Actual=Data[I*CropCustomDataCount+CropMargin];
            Valid &= FMath::IsFinite(Actual) && Gap.GetMin()>=0. && Cut==(Root.X<Plot->StandingFromX());
            MarginError=FMath::Max(MarginError,FMath::Abs(Actual-Expected));
            if(Cut) ++StubbleCount;
            else if(Actual>.001f) ++Borders;
            else ++InsideCount;
            ++Patches;
            Tilted+=T.GetUnitAxis(EAxis::Z).SizeSquared2D()>1.e-8;
            // Also test the shader's full-strength interpolation between
            // stored samples, independent of the camera and distance fade.
            const float* H=Data.GetData()+I*CropCustomDataCount+CropSW;
            for(int32 U=-2;U<=2;++U) for(int32 V=-2;V<=2;++V) {
                const double X=U*.47, Y=V*.47;
                const FVector Q=T.TransformPosition(FVector(X*50.,Y*50.,0.));
                const double SoilZ=DisplayedGround(Q.X*.01,Q.Y*.01)*100.+FieldLiftCm;
                const double Middle=FMath::Lerp(0.,double(H[X<0?3:4]),FMath::Abs(X));
                const int32 Row=Y<0?1:6;
                const double Outside=FMath::Lerp(double(H[Row]),double(H[Row+(X<0?-1:1)]),FMath::Abs(X));
                const double Corrected=Q.Z+FMath::Lerp(Middle,Outside,FMath::Abs(Y));
                const double Error=FMath::Abs(Corrected-SoilZ);
                Valid &= FMath::IsFinite(Error);
                Plane+=FMath::Abs(Q.Z-SoilZ);
                Near+=Error;
                NearPeak=FMath::Max(NearPeak,Error);
                ++Interior;
            }
            for(int32 U=-1;U<=1;++U) for(int32 V=-1;V<=1;++V) {
                const FVector P=T.TransformPosition(FVector(U*47.,V*47.,0.));
                const double Soil=DisplayedGround(P.X*.01,P.Y*.01)*100.+FieldLiftCm;
                const double Error=FMath::Abs(P.Z-Soil);
                if(!U && !V) Centre=FMath::Max(Centre,Error);
                Peak=FMath::Max(Peak,Error);
                Sum+=Error;
                Flat+=FMath::Abs(Base-Soil);
                ++Samples;
            }
        }
    }
    Valid &= Samples>0 && Centre<.05 && Sum<=Flat+.001*Samples;
    const int32 N=FMath::Max(1,Samples);
    const double Local=Near/FMath::Max(1,Interior);
    Valid &= Local<=Plane/FMath::Max(1,Interior)+.005;
    Valid &= MarginError<.001;
    UE_LOG(LogTemp,Display,TEXT("TCE_CROP_MARGIN_%s border=%d inside=%d cut=%d error=%.6f"),
        Valid?TEXT("OK"):TEXT("FAILED"),Borders,InsideCount,StubbleCount,MarginError);
    UE_LOG(LogTemp,Display,TEXT("TCE_CROP_RELIEF samples=%d mean_cm=%.4f peak_cm=%.4f plane_cm=%.4f"),Interior,Local,NearPeak,Plane/FMath::Max(1,Interior));
    UE_LOG(LogTemp,Display,TEXT("TCE_CROP_CONTACT_%s patches=%d tilted=%d samples=%d centre_cm=%.4f flat_cm=%.4f fitted_cm=%.4f peak_cm=%.4f"),
        Valid?TEXT("OK"):TEXT("FAILED"),Patches,Tilted,Samples,Centre,Flat/N,Sum/N,Peak);
    return Valid;
}

bool AObserverScene::CheckCropWater() const {
    bool Matches=true;
    TSet<uint64> Reported;
    int32 Samples=0;
    for(auto* Pool:{CropSeedlings.Get(),CropLeafy.Get(),Crops.Get(),CropStubble.Get()}) {
        const bool Cut=Pool==CropStubble.Get();
        const float ReferenceM=Pool==CropSeedlings.Get()?.24f:Pool==CropLeafy.Get()?.82f:1.f;
        const int32 Count=Pool->GetInstanceCount();
        for(int32 Index=0;Index<Count;Index+=FMath::Max(1,Count/32)) {
            FTransform T;
            const int32 Slot=Index*CropCustomDataCount+CropWaterSupply;
            if(!Pool->GetInstanceTransform(Index,T,true) || !Pool->PerInstanceSMCustomData.IsValidIndex(Slot)) {Matches=false;continue;}
            const FVector2D Centre=FVector2D(T.GetLocation())/100.;
            const auto* Field=FieldPresentations.FindByPredicate([&](const auto& F){return F.Bounds.IsInside(Centre);});
            if(!Field) {Matches=false;continue;}
            // Check the quantized boundary independently against the original centre rule.
            const double Fraction=(Centre.X-Field->Bounds.Min.X)/Field->Bounds.GetSize().X;
            const bool ExpectedCut=Field->Stage==uint8(w::FieldStage::Reaped) ||
                (Field->Ripe && Fraction<Field->Progress);
            Matches &= Cut==ExpectedCut && Cut==(Centre.X<Field->StandingFromX());
            const float Bound=Pool->PerInstanceSMCustomData[Slot];
            const float ZScale=T.GetScale3D().Z;
            const float Supply=Cut || Field->WaterHad<0?1.f:Field->WaterHad;
            const float ExpectedM=(.05f+Field->Growth)*(1.f-.18f*(1.f-Supply));
            Matches &= FMath::Abs(Bound-Supply)<.00001f &&
                (Cut?FMath::IsNearlyEqual(ZScale,1.f):FMath::Abs(ZScale*ReferenceM-ExpectedM)<.0001f);
            if(!Cut && !Reported.Contains(Field->Id)) {
                UE_LOG(LogTemp,Display,TEXT("TCE_CROP_SUPPLY field=%llu growth=%.6f water_had=%.6f material_supply=%.6f nominal_height_m=%.5f"),
                    Field->Id,Field->Growth,Field->WaterHad,Bound,ZScale*ReferenceM);
                Reported.Add(Field->Id);
            }
            ++Samples;
        }
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_CROP_WATER_%s samples=%d standing_fields=%d"),Matches?TEXT("OK"):TEXT("FAILED"),Samples,Reported.Num());
    return Matches;
}

// Carry the accepted grass and fern footprints into their terrain material.
// Anchor texels to the world, even when a different patch of terrain is in view.
void AObserverScene::BuildCoverMask(const TArray<TArray<FTransform>>& Plants,const TArray<FBox>& Bounds,double Radius,
                                    const TArray<FBox2D>& NearbyPlots) {
    auto& GroundMID=WeatherMaterials.FindOrAdd(TEXT("Ground"));
    if(!GroundMID) GroundMID=UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Terrain/Ground.Ground")),this);
    if(!GroundMID) { UE_LOG(LogTemp,Error,TEXT("TCE_COVER_MASK_FAILED material")); return; }
    int32 Roots=0;
    for(const auto& Batch:Plants) Roots+=Batch.Num();
    if(!Roots || FParse::Param(FCommandLine::Get(),TEXT("TCENoCoverMask"))) {
        GroundMID->SetScalarParameterValue(TEXT("CoverMaskReady"),0.f);
        CoverPixels.Reset(); CoverMask=nullptr;
        return;
    }
    const int32 Side=Align(FMath::CeilToInt((2.*Radius+6.)/CoverPixelM),64);
    const FVector2D Centre(FMath::FloorToDouble(Focus.X/(100.*CoverPixelM)),FMath::FloorToDouble(Focus.Y/(100.*CoverPixelM)));
    const FVector2D Origin=(Centre-FVector2D(Side/2,Side/2))*CoverPixelM;
    // No worker touches an actor or a component. Partition by output rows
    // because several overlapping plots and roots can stamp the same byte.
    constexpr int32 Rows=32;
    const int32 Bands=Side/Rows;
    struct FStamp {
        FVector2D Root,Axis;
        double InvR2,InvOuter2;
        int32 MinX,MaxX,MinY,MaxY;
    };
    struct FRowBand {
        TArray<int32> Plots,Stamps;
    };
    TArray<FRowBand> Bins;
    Bins.SetNum(Bands);
    const double Span=CoverMarginM/CoverPixelM;
    for(int32 I=0;I<NearbyPlots.Num();++I) {
        const auto& Plot=NearbyPlots[I];
        const int32 First=FMath::Max(0,FMath::FloorToInt((Plot.Min.Y-Origin.Y)/CoverPixelM-Span));
        const int32 Last=FMath::Min(Side-1,FMath::CeilToInt((Plot.Max.Y-Origin.Y)/CoverPixelM+Span));
        if(First<=Last) for(int32 B=First/Rows;B<=Last/Rows;++B) Bins[B].Plots.Add(I);
    }
    TArray<FStamp> Stamps;
    Stamps.Reserve(Roots);
    for(int32 P=0;P<Plants.Num();++P) {
        const FVector Half=Bounds[P].GetExtent();
        const double WidthM=FMath::Min(Half.X,Half.Y)*.01;
        for(const auto& Plant:Plants[P]) {
            const FVector2D Root=(FVector2D(Plant.GetLocation())*.01-Origin)/CoverPixelM;
            const double R=FMath::Clamp(WidthM*Plant.GetScale3D().X,.36,1.1)/CoverPixelM;
            // Keep the soft skirt on grass and the smaller fern imprint.
            const double Outer=P==0?R+.68/CoverPixelM:R;
            const int32 MinY=FMath::Max(0,FMath::FloorToInt(Root.Y-Outer));
            const int32 MaxY=FMath::Min(Side-1,FMath::FloorToInt(Root.Y+Outer));
            const int32 I=Stamps.Add(FStamp{Root,FVector2D(Plant.GetRotation().GetAxisX()),1./(R*R),1./(Outer*Outer),
                FMath::Max(0,FMath::FloorToInt32(Root.X-Outer)),FMath::Min(Side-1,FMath::FloorToInt32(Root.X+Outer)),MinY,MaxY});
            if(MinY<=MaxY) for(int32 B=MinY/Rows;B<=MaxY/Rows;++B) Bins[B].Stamps.Add(I);
        }
    }
    auto Paint=[&](uint8* Out,int32 First,int32 Last,const FRowBand* Bin) {
        const int32 Plots=Bin?Bin->Plots.Num():NearbyPlots.Num();
        for(int32 I=0;I<Plots;++I) {
            const FBox2D& Plot=NearbyPlots[Bin?Bin->Plots[I]:I];
            const FVector2D Lo=(Plot.Min-Origin)/CoverPixelM,Hi=(Plot.Max-Origin)/CoverPixelM;
            const int32 Left=FMath::Max(0,FMath::FloorToInt(Lo.X-Span));
            const int32 Right=FMath::Min(Side-1,FMath::CeilToInt(Hi.X+Span));
            const int32 Start=FMath::Max(First,FMath::FloorToInt(Lo.Y-Span));
            const int32 End=FMath::Min(Last,FMath::CeilToInt(Hi.Y+Span));
            for(int32 Y=Start;Y<=End;++Y) {
                const double DY=Y+.5-FMath::Clamp(Y+.5,Lo.Y,Hi.Y);
                for(int32 X=Left;X<=Right;++X) {
                    const double DX=X+.5-FMath::Clamp(X+.5,Lo.X,Hi.X);
                    const double Gap=FMath::Sqrt(DX*DX+DY*DY);
                    if(Gap>=Span) continue;
                    uint8& Sample=Out[4*(Y*Side+X)+1];
                    Sample=FMath::Max(Sample,uint8(FMath::RoundToInt(255.*(1.-Gap/Span))));
                }
            }
        }
        const int32 Count=Bin?Bin->Stamps.Num():Stamps.Num();
        for(int32 I=0;I<Count;++I) {
            const auto& S=Stamps[Bin?Bin->Stamps[I]:I];
            const int32 Start=FMath::Max(First,S.MinY),End=FMath::Min(Last,S.MaxY);
            for(int32 Y=Start;Y<=End;++Y) for(int32 X=S.MinX;X<=S.MaxX;++X) {
                const FVector2D Delta=FVector2D(X+.5,Y+.5)-S.Root;
                const double D2=Delta.SizeSquared()+.65*FMath::Square(S.Axis^Delta);
                const double Weight=FMath::Max(0.,1.-D2*S.InvR2);
                const double Skirt=FMath::Max(0.,1.-D2*S.InvOuter2);
                uint8& Pixel=Out[4*(Y*Side+X)];
                Pixel=FMath::Max(Pixel,uint8(FMath::RoundToInt(255.*FMath::Max(Weight*Weight,.35*Skirt*Skirt))));
            }
        }
    };
    TArray<uint8> Pixels;
    Pixels.Init(0,4*Side*Side);
    ParallelFor(Bands,[&](int32 B) {
        Paint(Pixels.GetData(),B*Rows,(B+1)*Rows-1,&Bins[B]);
    });
    if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateFoliageExclusions"))) {
        TArray<uint8> Reference;
        Reference.Init(0,Pixels.Num());
        Paint(Reference.GetData(),0,Side-1,nullptr);
        UE_LOG(LogTemp,Display,TEXT("TCE_COVER_ROWS bands=%d roots=%d plots=%d bytes=%d matches=%d"),
            Bands,Roots,NearbyPlots.Num(),Pixels.Num(),int32(Reference==Pixels));
    }
    UploadCover(MoveTemp(Pixels),Side,Origin,Radius);
}

// A wall can fail, rise or be mended while the exclusion plots and grass
// stay unchanged. Keep both plant channels and the original cache origin.
void AObserverScene::RefreshYards() {
    if(!YardDirty || !CoverMask) return;
    TArray<uint8> Pixels=CoverPixels;
    for(int32 I=2;I<Pixels.Num();I+=4) Pixels[I]=Pixels[I+1]=0;
    UploadCover(MoveTemp(Pixels),CoverMask->GetSizeX(),CoverOrigin,CoverRadiusM);
}

void AObserverScene::StampYards(TArray<uint8>& Pixels,int32 Side,FVector2D Origin) const {
    if(FParse::Param(FCommandLine::Get(),TEXT("TCENoYards"))) return;
    const FBox2D Window(Origin,Origin+FVector2D(Side,Side)*CoverPixelM);
    auto Paint=[&](const FYardSpan& Span,bool Door) {
        const FVector2D Delta=Span.B-Span.A;
        const double Length=Delta.Size();
        if(Length<.001) return;
        const double Reach=Door?1.42:1.12+Span.HalfDepth;
        FBox2D Bounds(ForceInit);
        Bounds+=Span.A; Bounds+=Span.B;
        Bounds=Bounds.ExpandBy(Reach);
        if(!Bounds.Intersect(Window)) return;
        const FVector2D Low=(Bounds.Min-Origin)/CoverPixelM,High=(Bounds.Max-Origin)/CoverPixelM;
        const FVector2D Axis=Delta/Length;
        const int32 X0=FMath::Max(0,FMath::FloorToInt(Low.X)),Y0=FMath::Max(0,FMath::FloorToInt(Low.Y));
        const int32 X1=FMath::Min(Side-1,FMath::FloorToInt(High.X)),Y1=FMath::Min(Side-1,FMath::FloorToInt(High.Y));
        for(int32 Y=Y0;Y<=Y1;++Y) for(int32 X=X0;X<=X1;++X) {
            const FVector2D D=Origin+FVector2D(X+.5,Y+.5)*CoverPixelM-Span.A;
            const double Along=D|Axis;
            double Value;
            if(Door) {
                // Wider where people can fan out. The survey supplies all wear.
                const double T=FMath::Clamp(Along/Length,0.,1.);
                Value=FMath::SmoothStep(-.32,.08,Along)*(1.-FMath::SmoothStep(.22,1.,T))*
                    (1.-FMath::SmoothStep(.19,.73+.68*T,FMath::Abs(D^Axis)));
            } else {
                const double Distance=(D-Axis*FMath::Clamp(Along,0.,Length)).Size();
                Value=1.-FMath::Clamp((Distance-Span.HalfDepth)/1.12,0.,1.);
            }
            uint8& Byte=Pixels[4*(Y*Side+X)+(Door?3:2)];
            Byte=FMath::Max(Byte,uint8(FMath::RoundToInt(Value*255.)));
        }
    };
    for(const auto& Wall:WallBases) Paint(Wall,false);
    for(const auto& Door:DoorAprons) Paint(Door,true);
}

void AObserverScene::UploadCover(TArray<uint8>&& Pixels,int32 Side,FVector2D Origin,double Radius) {
    auto* GroundMID=WeatherMaterials.FindRef(TEXT("Ground")).Get();
    if(!GroundMID) return;
    StampYards(Pixels,Side,Origin);
    YardDirty=false;
    if(CoverMask && Origin==CoverOrigin && Pixels==CoverPixels && Radius==CoverRadiusM) return;
    CoverRadiusM=Radius;
    auto* Texture=UTexture2D::CreateTransient(Side,Side,PF_R8G8B8A8,NAME_None,
        TConstArrayView64<uint8>(Pixels.GetData(),Pixels.Num()));
    if(!Texture) {
        GroundMID->SetScalarParameterValue(TEXT("CoverMaskReady"),0.f);
        CoverMask=nullptr; CoverPixels.Reset();
        UE_LOG(LogTemp,Error,TEXT("TCE_COVER_MASK_FAILED allocation")); return;
    }
    Texture->SRGB=false; Texture->NeverStream=true; Texture->Filter=TF_Bilinear;
    Texture->AddressX=TA_Clamp; Texture->AddressY=TA_Clamp; Texture->UpdateResource();
    CoverMask=Texture; CoverPixels=MoveTemp(Pixels); CoverOrigin=Origin;
    GroundMID->SetTextureParameterValue(TEXT("CoverMask"),Texture);
    GroundMID->SetVectorParameterValue(TEXT("CoverRegion"),FLinearColor(Origin.X*100,Origin.Y*100,Side*CoverPixelM*100,0));
    GroundMID->SetScalarParameterValue(TEXT("CoverRadius"),Radius*100);
    GroundMID->SetScalarParameterValue(TEXT("VergeDetail"),
        FParse::Param(FCommandLine::Get(),TEXT("TCENoVerge"))?0.f:1.f);
    GroundMID->SetScalarParameterValue(TEXT("CoverMaskReady"),1.f);
}

void AObserverScene::BuildFoliage() {
    if(!Surface || !Heights.Num() || WaterClasses.Num()!=Heights.Num()) return;
    const double Started=FPlatformTime::Seconds();
    const float CoverRadius=FMath::Clamp(CVarGrassRadius.GetValueOnGameThread(),20.f,180.f);
    const int32 RequestedBudget=CVarGrassBudget.GetValueOnGameThread();
    const int32 Budget=RequestedBudget<=0?0:FMath::Clamp(RequestedBudget,256,50000);
    // Bound candidate allocation as well as accepted instances, including the grid's edge ring.
    const float Density=FMath::Min(FMath::Clamp(CVarGrassDensity.GetValueOnGameThread(),0.f,1.f),
        FMath::Square(FMath::Max(0.f,FMath::FloorToFloat(FMath::Sqrt(float(Budget)))-2)/(2*CoverRadius)));
    const double RadiusCm=CoverRadius*100;
    const FBox Bounds(FVector(FMath::Max(0.,Focus.X-RadiusCm),FMath::Max(0.,Focus.Y-RadiusCm),Surface->GetBounds().Min.Z),
        FVector(FMath::Min(Surface->GetBounds().Max.X,Focus.X+RadiusCm),FMath::Min(Surface->GetBounds().Max.Y,Focus.Y+RadiusCm),Surface->GetBounds().Max.Z));
    PCGSurfaceSampler::FSurfaceSamplerParams Params;
    // Sample roots, not the spread of a whole tuft. Reserving the full blade
    // width here pins every plant to the middle third of a regular PCG cell.
    // The expanded mesh bounds below still govern all land-use exclusions.
    Params.PointsPerSquaredMeter=Density; Params.PointExtents=FVector(6,6,20); Params.Looseness=1.f;
    const auto CoverPools=GroundCoverPools();
    TArray<TArray<FTransform>> CoverTransforms; TArray<TArray<float>> CoverVariation;
    CoverTransforms.SetNum(CoverPools.Num()); CoverVariation.SetNum(CoverPools.Num());
    TArray<FBox> CoverBounds;
    // A root can be anywhere in the cover circle. Include every plot any rotated,
    // maximally scaled patch could reach, including wind and the minimum root margin.
    double Reach=CoverMarginM+2*CoverPixelM;
    for(int32 Pool=0;Pool<CoverPools.Num();++Pool) {
        const UStaticMesh* Mesh=CoverPools[Pool]->GetStaticMesh();
        const FBox Box=Mesh?Mesh->GetBoundingBox():FBox(FVector::ZeroVector,FVector::ZeroVector);
        CoverBounds.Add(Box);
        const double MaxScale=Pool==0?CoverScale(1,1):1.3*1.62;
        Reach=FMath::Max(Reach,(Box.GetCenter().Size()+Box.GetExtent().Size())*MaxScale/100+.12);
    }
    const float UnderstoryShare=FMath::Clamp(CVarUnderstoryShare.GetValueOnGameThread(),0.f,1.f);
    const FVector2D CoverCentre(Focus.X/100,Focus.Y/100),Extent(CoverRadius+Reach,CoverRadius+Reach);
    const FBox2D Query(CoverCentre-Extent,CoverCentre+Extent);
    TArray<FBox2D> NearbyPlots;
    for(const auto& Plot:BuildingPlots) if(Plot.Intersect(Query)) NearbyPlots.Add(Plot);
    for(const auto& Plot:FieldPlots) if(Plot.Intersect(Query)) NearbyPlots.Add(Plot);
    for(const auto& Plot:EarthworkPlots) if(Plot.Intersect(Query)) NearbyPlots.Add(Plot);
    // Plot edits outside the padded cover window can still remove distant trees.
    // Preserve the near instances and mask only when every local input matches.
    const bool Reuse=PlotFoliageDirty && !FoliageDirty && CoverWindow.bIsValid &&
        !FParse::Param(FCommandLine::Get(),TEXT("TCEFullFieldRefresh")) &&
        Focus.X==FoliageFocus.X && Focus.Y==FoliageFocus.Y && Zoom==FoliageZoom &&
        Query.Min==CoverWindow.Min && Query.Max==CoverWindow.Max && NearbyPlots==CoverPlots &&
        Budget==LastCoverBudget && Density==LastCoverDensity && UnderstoryShare==LastUnderstoryShare;
    PlotFoliageDirty=false;
    if(Reuse) {
        BuildWoodland();
        int32 Retained=0;
        for(const auto* Pool:CoverPools) Retained+=Pool->GetInstanceCount();
        UE_LOG(LogTemp,Display,TEXT("TCE_COVER_REUSE plants=%d plots=%d ms=%.3f"),
            Retained,NearbyPlots.Num(),(FPlatformTime::Seconds()-Started)*1000.);
        return;
    }
    CoverWindow=Query; CoverPlots=NearbyPlots;
    LastCoverBudget=Budget; LastCoverDensity=Density; LastUnderstoryShare=UnderstoryShare;
    for(auto* Pool:CoverPools) Pool->ClearInstances();
    auto* Points=Density>0?PCGSurfaceSampler::SampleSurface(nullptr,Params,Surface,nullptr,Bounds,UPCGPointArrayData::StaticClass()):nullptr;
    // Each root consults one local bin. Expand before indexing, so even
    // a plant at a bin corner sees the entire margin and wind envelope.
    constexpr double BinM=12.;
    const FVector2D BinOrigin=CoverCentre-FVector2D(CoverRadius,CoverRadius);
    const int32 Bins=1+FMath::FloorToInt(2.*CoverRadius/BinM);
    auto Bin=[Bins](double Delta){return FMath::Clamp(FMath::FloorToInt(Delta/BinM),0,Bins-1);};
    TArray<TArray<int32>> PlotBins;
    PlotBins.SetNum(Bins*Bins);
    for(int32 I=0;I<NearbyPlots.Num();++I) {
        const FBox2D Area=NearbyPlots[I].ExpandBy(Reach);
        const int32 MinCol=Bin(Area.Min.X-BinOrigin.X),MaxCol=Bin(Area.Max.X-BinOrigin.X);
        const int32 MinRow=Bin(Area.Min.Y-BinOrigin.Y),MaxRow=Bin(Area.Max.Y-BinOrigin.Y);
        for(int32 Row=MinRow;Row<=MaxRow;++Row) for(int32 Col=MinCol;Col<=MaxCol;++Col)
            PlotBins[Row*Bins+Col].Add(I);
    }
    const bool ValidateExclusions=FParse::Param(FCommandLine::Get(),TEXT("TCEValidateFoliageExclusions"));
    int32 TestedExclusions=0,MismatchedExclusions=0;
    const bool ShowVerge=!FParse::Param(FCommandLine::Get(),TEXT("TCENoVerge"));
    const bool Sheltered=!FParse::Param(FCommandLine::Get(),TEXT("TCENoWoodlandFloor"));
    int32 Count=0,Tapered=0,Verge=0,HollowRoots=0,ExtraRoots=0,Fitted=0;
    double Lowest=MAX_dbl,Highest=-MAX_dbl;
    if(Points) {
      const auto Transforms=Points->GetConstTransformValueRange();
      for(int32 I=0;I<Points->GetNumPoints() && Count<Budget;++I) {
        FVector P=Transforms[I].GetLocation(); FVector2D Metres(P.X/100,P.Y/100);
        if(FVector::DistSquared2D(P,Focus)>RadiusCm*RadiusCm) continue;
        int32 X=FMath::Clamp(int32(Metres.X/Cell),0,Width-1),Y=FMath::Clamp(int32(Metres.Y/Cell),0,Height-1);
        if(WaterClasses[Y*Width+X]!=0) continue;
        FVector Normal(-(Ground(Metres.X+1,Metres.Y)-Ground(Metres.X-1,Metres.Y)),
            -(Ground(Metres.X,Metres.Y+1)-Ground(Metres.X,Metres.Y-1)),2);
        Normal.Normalize(); if(Normal.Z<.65f) continue;
        uint32 Hash=uint32(FMath::FloorToInt(P.X))*73856093u ^ uint32(FMath::FloorToInt(P.Y))*19349663u;
        Hash^=Hash>>16; Hash*=0x7feb352du; Hash^=Hash>>15; Hash*=0x846ca68bu; Hash^=Hash>>16;
        const float Woody=Woodland.IsValidIndex(Y*Width+X)?Woodland[Y*Width+X]/255.f:0.f;
        const float Patch=FMath::SmoothStep(.25f,.75f,.7f*CoverNoise(Metres,7.)+.3f*CoverNoise(Metres,23.));
        const FVector2D Offset=Metres-BinOrigin;
        const auto& LocalPlots=PlotBins[Bin(Offset.Y)*Bins+Bin(Offset.X)];
        const float BaseChance=FMath::Lerp(.2f,1.f,Patch)*(1.f-.6f*Woody);
        // Positive relief here means a shallow hollow. Use kernel heights
        // and stable world coordinates, never camera LOD or today's rain.
        // Slope limits the effect on steep banks. The material handles
        // seasonal colour, snow and the reported regional soil water.
        float Shelter=0.f,Relief=0.f;
        if(Sheltered && Woody>.25f) {
            const float U=Metres.X,V=Metres.Y;
            const float Surround=(Ground(U-Cell,V)+Ground(U+Cell,V)+Ground(U,V-Cell)+Ground(U,V+Cell))*.25f;
            Relief=(Surround-Ground(U,V))/Cell;
            const float Hollow=FMath::SmoothStep(-.045f,.055f,Relief);
            const float Gentle=FMath::SmoothStep(.74f,.98f,float(Normal.Z));
            const float Clump=FMath::SmoothStep(.26f,.66f,.55f*Patch+.45f*CoverNoise(Metres,3.6));
            Shelter=FMath::SmoothStep(.25f,.76f,Woody)*Gentle*(.18f+.82f*Clump)*(.4f+.6f*Hollow);
        }
        const float Chance=BaseChance+(1.f-BaseChance)*Shelter;
        const float Draw=float((Hash>>16)&255)/255;
        const bool Fringe=Draw>Chance;
        // Reuse skipped roots in gaps beside cleared plots. Keep the same
        // candidate ceiling and the full grass bounds for every exclusion.
        if(Fringe && (!ShowVerge || LocalPlots.IsEmpty())) continue;
        const float Variation=float((Hash>>24)&255)/255;
        // Baseline habitat chooses presentation, not a new resource or species stock.
        // Use different hash bits from patch rejection so sparse woodland stays mixed.
        const bool Fern=!Fringe && Woody>.25f && float(Hash&65535)/65536.f<UnderstoryShare*FMath::SmoothStep(.25f,.8f,Woody);
        const int32 Pool=Fern && Understory.Num()?1+int32((Hash>>8)%uint32(Understory.Num())):0;
        if(!CoverPools[Pool]->GetStaticMesh()) continue;
        const float Scale=Pool==0?CoverScale(Patch+(1.f-Patch)*Shelter,Variation):
            FMath::Lerp(.8f,1.3f,Variation)*(1.f+.62f*Shelter);
        P.Z=DisplayedGround(Metres.X,Metres.Y,&Normal)*100;
        const FQuat Rotation=FQuat::FindBetweenNormals(FVector::UpVector,Normal)*FQuat(FVector::UpVector,FMath::DegreesToRadians(float(Hash%360)));
        const FTransform Transform(Rotation,P,FVector(Scale,Scale,Scale*(Pool==0?1.f-.25f*Woody:1.f)));
        // Account for the full rotated patch and the material's maximum 12 cm wind bend.
        // Retain the existing minimum clearance around roots as well.
        auto WindBounds=[&](const FTransform& At) {
            const FBox Rendered=CoverBounds[Pool].TransformBy(At).ExpandBy(12.);
            return FBox2D(FVector2D(Rendered.Min.X/100,Rendered.Min.Y/100),FVector2D(Rendered.Max.X/100,Rendered.Max.Y/100));
        };
        const FBox2D Footprint=WindBounds(Transform);
        double Gap2=CoverMarginM*CoverMarginM;
        bool Excluded=false;
        for(int32 PlotId:LocalPlots) {
            const auto& Plot=NearbyPlots[PlotId];
            if(Plot.ExpandBy(1.2).IsInside(Metres)) {Excluded=true;break;}
            Gap2=FMath::Min(Gap2,Plot.ComputeSquaredDistanceToPoint(Metres));
        }
        if(ValidateExclusions) {
            // Check root clearance and distance before sizing. The in-engine
            // probe independently checks all final wind envelopes.
            double Reference2=CoverMarginM*CoverMarginM;
            auto Intersects=[&](const TArray<FBox2D>& Plots) {
                for(const auto& Plot:Plots) {
                    if(Plot.ExpandBy(1.2).IsInside(Metres)) return true;
                    Reference2=FMath::Min(Reference2,FVector2D::DistSquared(Metres,Plot.GetClosestPointTo(Metres)));
                }
                return false;
            };
            const bool Blocked=Intersects(BuildingPlots) || Intersects(FieldPlots) || Intersects(EarthworkPlots);
            MismatchedExclusions += Excluded!=Blocked || (!Blocked && !FMath::IsNearlyEqual(Gap2,Reference2,1.e-8));
            ++TestedExclusions;
        }
        if(Excluded) continue;
        // Break up the rim of a clearance into clumps and sheltered gaps.
        // This changes the chance of recovering skipped roots only.
        const double Fine=Gap2<CoverMarginM*CoverMarginM?CoverNoise(Metres,1.8):0.;
        if(Fringe) {
            const double Gap=FMath::Sqrt(Gap2);
            const double Clump=FMath::SmoothStep(.16,.63,.76*Fine+.24*Patch);
            const double Weight=(1.-FMath::SmoothStep(2.9,CoverMarginM,Gap))*(.24+.76*Clump);
            if(Draw>Chance+(1.f-Chance)*Weight) continue;
        }
        // Size the patch first. A small stand can fit a gap where uncut
        // grass would intrude. Keep roots, treads and wind clearance fixed.
        FTransform Plant=Transform;
        bool Shortened=false;
        if(Gap2<CoverMarginM*CoverMarginM) {
            const double Spread=FMath::Lerp(CoverMarginM,2.4,Fine);
            const double Growth=FMath::SmoothStep(1.2,Spread,FMath::Sqrt(Gap2));
            if(Growth<1.) {
                const double Across=.64+.36*Growth;
                Plant.SetScale3D(Transform.GetScale3D()*FVector(Across,Across,.24+.76*Growth));
                Shortened=true;
            }
        }
        // The survey smooths the broader approach. Never stack its
        // compression on top of a stronger surveyed tread.
        const double Pressure=FMath::Max(TrailPressure(Metres),.68*SurveyWear(Metres));
        if(Pressure>0.) {
            FVector Size=Plant.GetScale3D();
            Size.Z*=1.-.82*Pressure;
            Plant.SetScale3D(Size);
        }
        auto Obstructed=[&](const FBox2D& Box) {
            for(int32 Index:LocalPlots) if(NearbyPlots[Index].Intersect(Box)) return true;
            return TrailOverlaps(Box);
        };
        const bool Fit=ShowVerge && Pool==0 && Shortened;
        const bool Blocked=Obstructed(Footprint);
        const bool Resized=Shortened || Pressure>0.;
        const FBox2D FinalBounds=Resized?WindBounds(Plant):Footprint;
        const bool FinalBlocked=Resized?Obstructed(FinalBounds):Blocked;
        if(ValidateExclusions) {
            auto FullScan=[&](const FBox2D& Box) {
                for(const auto* Set:{&BuildingPlots,&FieldPlots,&EarthworkPlots})
                    for(const auto& Plot:*Set) if(Plot.Intersect(Box)) return true;
                return TrailOverlaps(Box);
            };
            MismatchedExclusions+=Blocked!=FullScan(Footprint) || (Resized && FinalBlocked!=FullScan(FinalBounds));
        }
        if((Blocked && !Fit) || FinalBlocked) continue;
        Fitted+=Blocked;
        Tapered+=Shortened;
        Verge+=Fringe;
        if(Shelter>0.f && !Fringe && Draw>BaseChance) {
            ++ExtraRoots;
            HollowRoots+=Relief>0.f;
            Lowest=FMath::Min(Lowest,double(Relief));
            Highest=FMath::Max(Highest,double(Relief));
        }
        CoverTransforms[Pool].Add(Plant);
        CoverVariation[Pool].Add(Variation);
        ++Count;
      }
    }
    for(int32 Pool=0;Pool<CoverPools.Num();++Pool) {
        CoverPools[Pool]->AddInstances(CoverTransforms[Pool],false,false);
        for(int32 I=0;I<CoverVariation[Pool].Num();++I) CoverPools[Pool]->SetCustomDataValue(I,0,CoverVariation[Pool][I],false);
        CoverPools[Pool]->MarkRenderStateDirty();
    }
    BuildCoverMask(CoverTransforms,CoverBounds,CoverRadius,NearbyPlots);
    UE_LOG(LogTemp,Display,TEXT("TCE_WOODLAND_FLOOR enabled=%d recovered=%d hollows=%d relief_min=%.5f relief_max=%.5f"),
        int32(Sheltered),ExtraRoots,HollowRoots,ExtraRoots?Lowest:0.,ExtraRoots?Highest:0.);
    UE_LOG(LogTemp,Display,TEXT("TCE_VERGE enabled=%d added=%d total=%d candidates=%d budget=%d"),
        int32(ShowVerge),Verge,Count,Points?Points->GetNumPoints():0,Budget);
    UE_LOG(LogTemp,Display,TEXT("TCE_COVER_MARGIN tapered=%d accepted=%d fitted=%d"),Tapered,Count,Fitted);
    UE_LOG(LogTemp,Display,TEXT("TCE_UNDERSTORY instances=%d ground_cover=%d share=%.3f budget=%d"),Count-Grass->GetInstanceCount(),Count,UnderstoryShare,Budget);
    UE_LOG(LogTemp,Display,TEXT("TCE_GRASS_REBUILD ms=%.3f nearby_plots=%d total_plots=%d"),
        (FPlatformTime::Seconds()-Started)*1000,NearbyPlots.Num(),BuildingPlots.Num()+FieldPlots.Num()+EarthworkPlots.Num());
    if(ValidateExclusions) UE_LOG(LogTemp,Display,TEXT("TCE_GRASS_EXCLUSION_CHECK tested=%d mismatches=%d"),TestedExclusions,MismatchedExclusions);
    BuildWoodland();
    UE_LOG(LogTemp,Display,TEXT("TCE_PCG_SURFACE points=%d foliage=%d ms=%.3f radius_m=%.1f density=%.3f budget=%d"),Points?Points->GetNumPoints():0,Count,(FPlatformTime::Seconds()-Started)*1000,CoverRadius,Density,Budget);
}

void AObserverScene::BuildWoodland() {
    WoodlandRoots.Reset();
    const bool ValidateExclusions=FParse::Param(FCommandLine::Get(),TEXT("TCEValidateFoliageExclusions"));
    // Stable world-space candidates: moving the camera cannot reshuffle the forest.
    // These illustrate baseline habitat, not individually simulated timber stocks.
    const auto TreePools=WoodlandPools();
    for(auto* Pool:TreePools) Pool->ClearInstances();
    const double TreesStarted=FPlatformTime::Seconds();
    constexpr double Spacing=10.;
    const double Radius=FMath::Clamp(FMath::Max(double(CVarWoodlandRadius.GetValueOnGameThread()),Zoom*.012),150.,1000.);
    const int32 RequestedTrees=CVarWoodlandBudget.GetValueOnGameThread();
    const int32 TreeBudget=RequestedTrees<=0?0:FMath::Clamp(RequestedTrees,256,16000);
    struct FCandidate { FVector2D Point; uint32 Hash; double Distance; };
    TArray<FCandidate> Candidates;
    // The 10 m grid and 1000 m radius bound traversal to at most 202 x 202 cells.
    int32 Visited=0;
    int32 TreeDecisions=0,TreeMismatches=0;
    if(TreeBudget && Woodland.Num()==Heights.Num()) {
        const FVector2D Centre(Focus.X/100,Focus.Y/100);
        const int32 MinX=FMath::Max(0,FMath::FloorToInt((Centre.X-Radius)/Spacing));
        const int32 MinY=FMath::Max(0,FMath::FloorToInt((Centre.Y-Radius)/Spacing));
        const int32 MaxX=FMath::Min(FMath::FloorToInt(Width*Cell/Spacing),FMath::CeilToInt((Centre.X+Radius)/Spacing));
        const int32 MaxY=FMath::Min(FMath::FloorToInt(Height*Cell/Spacing),FMath::CeilToInt((Centre.Y+Radius)/Spacing));
        // A jittered candidate always stays in its 10 m row. Group plot bounds in
        // eight-row bands, including the existing building clearance before binning.
        constexpr int32 RowsPerBand=8;
        TArray<TArray<FBox2D>> PlotBands;
        PlotBands.SetNum(FMath::DivideAndRoundUp(FMath::Max(0,MaxY-MinY),RowsPerBand));
        const FBox2D Window(FVector2D(MinX*Spacing,MinY*Spacing),FVector2D(MaxX*Spacing,MaxY*Spacing));
        auto IndexPlot=[&](const FBox2D& Box) {
            if(PlotBands.IsEmpty() || !Window.Intersect(Box)) return;
            const int32 FirstRow=FMath::Clamp(FMath::FloorToInt(Box.Min.Y/Spacing),MinY,MaxY-1);
            const int32 LastRow=FMath::Clamp(FMath::FloorToInt(Box.Max.Y/Spacing),MinY,MaxY-1);
            for(int32 Band=(FirstRow-MinY)/RowsPerBand;Band<=(LastRow-MinY)/RowsPerBand;++Band)
                PlotBands[Band].Add(Box);
        };
        for(const FBox2D& Plot:BuildingPlots) IndexPlot(Plot.ExpandBy(2));
        for(const FBox2D& Plot:FieldPlots) IndexPlot(Plot);
        for(const FBox2D& Plot:EarthworkPlots) IndexPlot(Plot);
        for(int32 Y=MinY;Y<MaxY;++Y) for(int32 X=MinX;X<MaxX;++X) {
            ++Visited;
            uint32 Hash=uint32(X)*73856093u ^ uint32(Y)*19349663u;
            Hash^=Hash>>16; Hash*=0x7feb352du; Hash^=Hash>>15; Hash*=0x846ca68bu; Hash^=Hash>>16;
            FVector2D P((X+.15+.7*double(Hash&255)/255)*Spacing,(Y+.15+.7*double((Hash>>8)&255)/255)*Spacing);
            const double Distance=FVector2D::DistSquared(P,Centre);
            if(Distance>Radius*Radius) continue;
            const int32 CellX=FMath::Clamp(int32(P.X/Cell),0,Width-1),CellY=FMath::Clamp(int32(P.Y/Cell),0,Height-1);
            const int32 Index=CellY*Width+CellX;
            if(WaterClasses[Index]!=0 || ((Hash>>16)&255)>=Woodland[Index]*.85f) continue;
            WoodlandRoots.Add(P);
            const bool Excluded=PlotBands[(Y-MinY)/RowsPerBand].ContainsByPredicate(
                [&](const FBox2D& Box) { return Box.IsInside(P); });
            if(ValidateExclusions) {
                const bool Reference=BuildingPlots.ContainsByPredicate([&](const FBox2D& Box) {return Box.ExpandBy(2).IsInside(P);})
                    || FieldPlots.ContainsByPredicate([&](const FBox2D& Box) {return Box.IsInside(P);})
                    || EarthworkPlots.ContainsByPredicate([&](const FBox2D& Box) {return Box.IsInside(P);});
                ++TreeDecisions;
                if(Reference!=Excluded) ++TreeMismatches;
            }
            if(Excluded || TrailAtTreeRoot(P)) continue;
            Candidates.Add({P,Hash,Distance});
        }
    }
    // Keep the closest candidates if a dense habitat exceeds the budget, avoiding a
    // north-to-south truncation strip. Their transforms remain world-space stable.
    Candidates.Sort([](const FCandidate& A,const FCandidate& B) {
        if(A.Distance!=B.Distance) return A.Distance<B.Distance;
        if(A.Point.X!=B.Point.X) return A.Point.X<B.Point.X;
        return A.Point.Y<B.Point.Y;
    });
    // The raster is often binary. Sample two rings in metres around an
    // already accepted root so a stand can taper on its wooded side.
    auto Exposure=[&](const FVector2D& P) {
        float Open=0;
        for(double RadiusM:{10.,24.}) {
            constexpr double D=.7071067811865475;
            static const FVector2D Directions[]={{1,0},{-1,0},{0,1},{0,-1},
                {D,D},{D,-D},{-D,D},{-D,-D}};
            for(const auto& Direction:Directions) {
                const FVector2D Q=(P+Direction*RadiusM)/Cell;
                const int32 X=FMath::Clamp(FMath::FloorToInt(Q.X),0,Width-1);
                const int32 Y=FMath::Clamp(FMath::FloorToInt(Q.Y),0,Height-1);
                Open+=1.f-Woodland[Y*Width+X]/255.f;
            }
        }
        // Break up the edge along its length. Interior stands retain
        // their previous height range wherever all samples are wooded.
        const float Patch=CoverNoise(P,32.);
        return FMath::SmoothStep(.04f,.52f,Open/16.f)*(.35f+.65f*Patch);
    };
    int32 EdgeTrees=0,ShortTrees=0;
    TArray<FTransform> TreeTransforms[3];
    const float BroadleafShare=FMath::Clamp(CVarBroadleafShare.GetValueOnGameThread(),0.f,1.f);
    for(int32 I=0;I<FMath::Min(TreeBudget,Candidates.Num());++I) {
        const auto& Candidate=Candidates[I]; const auto& P=Candidate.Point; const uint32 Hash=Candidate.Hash;
        const float Edge=Exposure(P);
        const float Scale=(.8f+.4f*float((Hash>>24)&255)/255)*FMath::Lerp(1.f,.42f,Edge);
        EdgeTrees+=Edge>0;
        ShortTrees+=Scale<.8f;
        const int32 X=FMath::Clamp(int32(P.X/Cell),0,Width-1),Y=FMath::Clamp(int32(P.Y/Cell),0,Height-1);
        const float Woody=(1.f-Edge)*Woodland[Y*Width+X]/255.f;
        // A smaller tree form in the existing habitat palette, more common in open
        // woodland. This neither creates a species stock nor claims an individual age.
        const bool Leafy=BroadleafTrees->GetStaticMesh() && float((Hash>>8)&255)/255 < BroadleafFraction(Woody);
        const int32 Pool=Leafy?2:1-int32(Hash&1);
        TreeTransforms[Pool].Add(FTransform(FRotator(0,Hash%360,0),FVector(P.X*100,P.Y*100,DisplayedGround(P.X,P.Y)*100),FVector(Scale)));
    }
    for(int32 I=0;I<TreePools.Num();++I) TreePools[I]->AddInstances(TreeTransforms[I],false,false,false);
    for(auto* Trees:TreePools) {
        const float TreeHeight=Trees->GetStaticMesh()->GetBoundingBox().Max.Z;
        for(int32 I=0;I<Trees->GetInstanceCount();++I) {
            FTransform Transform; Trees->GetInstanceTransform(I,Transform,true);
            Trees->SetCustomDataValue(I,0,Transform.GetLocation().Z,false);
            Trees->SetCustomDataValue(I,1,TreeHeight*Transform.GetScale3D().Z,false);
        }
        Trees->MarkRenderStateDirty();
    }
    // Cull distance is measured from the camera, while residency is centred on the
    // ground focus. Include its camera offset so zooming out cannot erase the forest.
    const int32 CullCm=FMath::CeilToInt(Radius*100+Zoom*1.3+4000);
    for(auto* Trees:TreePools) Trees->SetCullDistances(CullCm-3000,CullCm);
    if(ValidateExclusions) {
        int32 Errors=0;
        for(int32 K=0;K<TreePools.Num();++K) {
            auto* Trees=TreePools[K];
            Errors+=Trees->GetInstanceCount()!=TreeTransforms[K].Num();
            for(int32 I=0;I<TreeTransforms[K].Num();++I) {
                FTransform Pose;
                if(!Trees->GetInstanceTransform(I,Pose) ||
                    !Pose.GetScale3D().Equals(TreeTransforms[K][I].GetScale3D(),.0001)) ++Errors;
            }
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_CANOPY_EDGE total=%d exposed=%d short=%d errors=%d"),
            WoodlandInstanceCount(),EdgeTrees,ShortTrees,Errors);
    }
    const double TreePlacementMs=(FPlatformTime::Seconds()-TreesStarted)*1000.;
    if(ValidateExclusions)
        UE_LOG(LogTemp,Display,TEXT("TCE_TREE_EXCLUSION_CHECK tested=%d mismatches=%d"),TreeDecisions,TreeMismatches);
    FoliageFocus=Focus; FoliageZoom=Zoom; FoliageDirty=false; StockDirty=true;
    if(FParse::Param(FCommandLine::Get(),TEXT("TCEFullFieldRefresh"))) FieldGroundDirty=true;
    UE_LOG(LogTemp,Display,TEXT("TCE_WOODLAND trees=%d habitat_cells=%d radius_m=%.1f candidates=%d visited=%d budget=%d ms=%.3f placement_ms=%.3f"),WoodlandInstanceCount(),Woodland.Num(),Radius,Candidates.Num(),Visited,TreeBudget,(FPlatformTime::Seconds()-TreesStarted)*1000,TreePlacementMs);
    FVector First=FVector::ZeroVector;
    if(BroadleafTrees->GetInstanceCount()) { FTransform Pose; BroadleafTrees->GetInstanceTransform(0,Pose,true); First=Pose.GetLocation()/100.; }
    UE_LOG(LogTemp,Display,TEXT("TCE_BROADLEAF count=%d total=%d share=%.3f first_m=%.2f,%.2f"),BroadleafTrees->GetInstanceCount(),WoodlandInstanceCount(),BroadleafShare,First.X,First.Y);
}

// A data texture keeps riverbed selection independent of terrain mesh LOD. The
// conservative kernel river cells choose appearance; this does not infer sediment stocks.
void AObserverScene::BuildRiverbedMask() {
    if(RasterWidth<2 || RasterHeight<2 || WaterClasses.Num()!=int64(RasterWidth)*RasterHeight) return;
    TArray<uint8> Pixels; Pixels.SetNumUninitialized(WaterClasses.Num());
    int32 RiverCells=0;
    for(int32 I=0;I<Pixels.Num();++I) {Pixels[I]=WaterClasses[I]==1?255:0;RiverCells+=Pixels[I]!=0;}
    RiverbedMask=UTexture2D::CreateTransient(RasterWidth,RasterHeight,PF_G8,NAME_None,
        TConstArrayView64<uint8>(Pixels.GetData(),Pixels.Num()));
    if(!RiverbedMask) {UE_LOG(LogTemp,Error,TEXT("TCE_RIVERBED_MASK_FAILED allocation"));return;}
    RiverbedMask->SRGB=false; RiverbedMask->NeverStream=true;
    RiverbedMask->Filter=TF_Bilinear; RiverbedMask->AddressX=TA_Clamp; RiverbedMask->AddressY=TA_Clamp;
    RiverbedMask->UpdateResource();
    auto& Material=WeatherMaterials.FindOrAdd(TEXT("Ground"));
    if(!Material) Material=UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Terrain/Ground.Ground")),this);
    if(Material) {
        const float SampleCm=MapCell*float(1<<RasterLevel)*100;
        Material->SetTextureParameterValue(TEXT("RiverMask"),RiverbedMask);
        Material->SetVectorParameterValue(TEXT("RiverMapSize"),FLinearColor(RasterWidth*SampleCm,RasterHeight*SampleCm,0,0));
        Material->SetScalarParameterValue(TEXT("RiverMaskReady"),1);
        Material->SetScalarParameterValue(TEXT("ValleySnowMm"),ValleySnowMm);
        Material->SetScalarParameterValue(TEXT("SnowLine"),SnowLine);
        Material->SetScalarParameterValue(TEXT("Dormancy"),Dormancy);
        Material->SetScalarParameterValue(TEXT("SoilSaturation"),SoilSaturation);
        Material->SetScalarParameterValue(TEXT("PrecipitationMm"),PrecipitationMm);
        Material->SetScalarParameterValue(TEXT("MeanTemperature"),MeanTemperature);
        Terrain->SetMaterial(0,Material);
        for(auto& Tile:TerrainTiles) Tile->SetMaterial(0,Material);
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_RIVERBED_MASK size=%dx%d river_cells=%d bytes=%d"),RasterWidth,RasterHeight,RiverCells,Pixels.Num());
}

// Test the actual resident window, which can lag behind the camera by 30 metres.
// A newly uncovered root can displace a tree elsewhere in the sorted budget.
bool AObserverScene::FieldClearingAffectsFoliage(const TArray<FBox2D>& Previous) const {
    if(!CoverWindow.bIsValid || Previous.Num()!=FieldPlots.Num()) return true;
    for(int32 I=0;I<FieldPlots.Num();++I) {
        const FBox2D& Old=Previous[I];
        const FBox2D& Now=FieldPlots[I];
        if(Old==Now) continue;
        if(Old.Intersect(CoverWindow) || Now.Intersect(CoverWindow)) return true;
        for(const FVector2D& P:WoodlandRoots)
            if(Old.IsInside(P)!=Now.IsInside(P)) return true;
    }
    return false;
}

void AObserverScene::ReadEnvironment(const w::Response* Reply) {
    if(auto* Stocks=Reply->body_as_WildStocks()) ReadWildStocks(Stocks);
    if(auto* Tile=Reply->body_as_RasterTile()) {
        if(Tile->width()!=uint32(RasterWidth) || Tile->height()!=uint32(RasterHeight) || Tile->level()!=RasterLevel || !Tile->data()) return;
        if(Tile->layer()==w::RasterLayer::Water && Tile->format()==w::RasterFormat::U8 && Tile->data()->size()==uint64(RasterWidth)*RasterHeight) {
            WaterClasses.SetNum(RasterWidth*RasterHeight); FMemory::Memcpy(WaterClasses.GetData(),Tile->data()->data(),WaterClasses.Num());
            BuildRiverbedMask(); FoliageDirty=true; BuildWater();
        }
        if(Tile->layer()==w::RasterLayer::Woodland && Tile->format()==w::RasterFormat::U8 && Tile->data()->size()==uint64(RasterWidth)*RasterHeight) {
            Woodland.SetNum(RasterWidth*RasterHeight); FMemory::Memcpy(Woodland.GetData(),Tile->data()->data(),Woodland.Num());
            FoliageDirty=true;
            // This baseline raster arrives once per world; refresh the material weights.
            if(Woodland.Num()==Heights.Num()) {TArray<float> Previous;UpdateTerrainTiles(Previous,true);}
        }
        if(Tile->layer()==w::RasterLayer::LakeId && Tile->data()->size()==uint64(RasterWidth)*RasterHeight*4) {
            LakeIds.SetNum(RasterWidth*RasterHeight); FMemory::Memcpy(LakeIds.GetData(),Tile->data()->data(),LakeIds.Num()*4); BuildWater();
        }
    }
    if(auto* Hydro=Reply->body_as_Hydrography()) {
        auto Previous=MoveTemp(RiverReaches);
        if(Hydro->reaches()) for(auto* Reach:*Hydro->reaches()) {
            FWaterReach River; River.Width=Reach->width_m(); River.Stage=Reach->stage_m(); River.Velocity=Reach->velocity_m_s();
            if(Reach->points()) for(auto* Point:*Reach->points()) River.Points.Add(FVector2D(Point->x(),Point->y()));
            if(Reach->bank_offsets()) for(auto* Offset:*Reach->bank_offsets()) River.BankOffsets.Add(FVector2D(Offset->x(),Offset->y()));
            const int32 I=RiverReaches.Num();
            BankDirty |= !Previous.IsValidIndex(I) || (Previous[I].Stage>0)!=(River.Stage>0) ||
                Previous[I].Points!=River.Points || Previous[I].BankOffsets!=River.BankOffsets;
            RiverReaches.Add(MoveTemp(River));
        }
        BankDirty |= Previous.Num()!=RiverReaches.Num();
        if(Hydro->lakes()) for(auto* Lake:*Hydro->lakes()) LakeLevels.Add(Lake->id(),Lake->level_m());
        BuildWater();
    }
    if(auto* Fields=Reply->body_as_Fields()) {
        PresentedFieldRev=Fields->rev();
        ContactsDirty=true;
        CrowdPoseValid=false;
        const TArray<FBox2D> PreviousPlots=MoveTemp(FieldPlots);
        const TArray<FFieldPresentation> PreviousFields=MoveTemp(FieldPresentations);
        FieldPlots.Reset(); FieldPresentations.Reset(); FieldById.Reset();
        if(Fields->fields()) for(auto* Field:*Fields->fields()) {
            if(!Field->min() || !Field->size()) continue;
            FVector2D Min(Field->min()->x(),Field->min()->y()),Size(Field->size()->x(),Field->size()->y());
            // Clearance follows the kernel's preparation work; claiming a field does not clear it.
            const float Cleared=Field->new_ground()?FMath::Clamp(Field->progress(),0.f,1.f):1.f;
            if(Cleared>0) FieldPlots.Add(FBox2D(Min,Min+FVector2D(Size.X*Cleared,Size.Y)));
            FieldById.Add(Field->id(),FieldPresentations.Num());
            FieldPresentations.Add({Field->id(),FBox2D(Min,Min+Size),uint8(Field->stage()),Field->ripe(),Field->new_ground(),Field->progress(),Field->sheaves_kg(),Field->growth(),Field->soil_water(),Field->water_had()});
        }
        const bool FullScan=FParse::Param(FCommandLine::Get(),TEXT("TCEFullFieldRefresh"));
        const bool ClearingChanged=FieldPlots!=PreviousPlots;
        if(ClearingChanged) {
            StockDirty=true;
            if(FullScan) FoliageDirty=true;
            else if(!FoliageDirty && FieldClearingAffectsFoliage(PreviousPlots)) PlotFoliageDirty=true;
        }
        // Changes outside the stalk window can still affect the visible canopy.
        const FVector2D Centre=FVector2D(Focus)/100;
        const FBox2D View(Centre-FVector2D(FieldViewRadius()),Centre+FVector2D(FieldViewRadius()));
        const FBox2D OldView(FieldGroundFocus-FVector2D(FieldGroundRadius),FieldGroundFocus+FVector2D(FieldGroundRadius));
        bool Redraw=FullScan || PreviousFields.Num()!=FieldPresentations.Num();
        for(int32 I=0;!Redraw && I<FieldPresentations.Num();++I) {
            const auto& Old=PreviousFields[I];
            const auto& Now=FieldPresentations[I];
            if(!Old.Bounds.Intersect(OldView) && !Now.Bounds.Intersect(OldView) &&
               !Old.Bounds.Intersect(View) && !Now.Bounds.Intersect(View)) continue;
            Redraw=Old.Id!=Now.Id || Old.Bounds!=Now.Bounds || Old.ClearedX()!=Now.ClearedX() ||
                Old.Stage!=Now.Stage || Old.Growth!=Now.Growth || Old.GrowingWater()!=Now.GrowingWater() ||
                Old.StandingFromX()!=Now.StandingFromX() || Old.SoilWater!=Now.SoilWater;
        }
        FieldGroundDirty |= Redraw;
        if(ClearingChanged || !Redraw)
            UE_LOG(LogTemp,Display,TEXT("TCE_FIELD_REFRESH clearing=%d mesh=%d foliage=%d roots=%d"),ClearingChanged,Redraw,FoliageDirty || PlotFoliageDirty,WoodlandRoots.Num());
    }
}

int32 AObserverScene::CropInstanceCount() const {
    return Crops->GetInstanceCount()+CropSeedlings->GetInstanceCount()+CropLeafy->GetInstanceCount()+CropStubble->GetInstanceCount();
}

// Inspect every planted root in the focused plot. Derive the cut directly
// from work at the original cell centre, independently of the mesh boundary.
void AObserverScene::CheckHarvest(double CropMs,double SurfaceMs,int32 Moved) const {
    const auto* Field=FieldPresentations.FindByPredicate([&](const auto& F){return F.Id==HarvestField.GetValue();});
    if(!Field || (Field->Stage!=uint8(w::FieldStage::Sown) && Field->Stage!=uint8(w::FieldStage::Reaped))) return;
    const auto& Plot=Field->Bounds;
    const bool Done=Field->Stage==uint8(w::FieldStage::Reaped);
    int32 Standing=0,Cut=0,Errors=0,Expected=0;
    TSet<FIntPoint> Seen;
    for(double X=Plot.Min.X+1;X<Plot.Max.X;X+=2)
        for(double Y=Plot.Min.Y+1;Y<Plot.Max.Y;Y+=2) ++Expected;
    for(auto* Pool:{Crops.Get(),CropStubble.Get()}) {
        for(int32 I=0;I<Pool->GetInstanceCount();++I) {
            FTransform T;
            if(!Pool->GetInstanceTransform(I,T,true)) {++Errors;continue;}
            const FVector2D P=FVector2D(T.GetLocation())/100.;
            if(!Plot.IsInside(P)) continue;
            const FIntPoint Site(FMath::FloorToInt((P.X-Plot.Min.X)/2.),FMath::FloorToInt((P.Y-Plot.Min.Y)/2.));
            const bool Stubble=Pool==CropStubble.Get();
            const bool Worked=Done || (Field->Ripe && (2*Site.X+1)/Plot.GetSize().X<Field->Progress);
            Errors+=Seen.Contains(Site) || Stubble!=Worked;
            Seen.Add(Site);
            if(Stubble) ++Cut; else ++Standing;
        }
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_HARVEST field=%llu rev=%llu minute=%.1f done=%d ripe=%d work=%.5f standing=%d cut=%d expected=%d errors=%d moved=%d crop_ms=%.3f surface_ms=%.3f"),
        Field->Id,PresentedFieldRev.GetValue(),Minute,Done,Field->Ripe,Field->Progress,Standing,Cut,Expected,Errors,Moved,CropMs,SurfaceMs);
}

static FBox2D PlantingWindow(const FFieldPresentation& Field,const FVector2D& Centre) {
    if(Field.Stage!=uint8(w::FieldStage::Sown) && Field.Stage!=uint8(w::FieldStage::Reaped))
        return FBox2D(ForceInit);
    const FBox2D& Plot=Field.Bounds;
    const FVector2D Low=FVector2D::Max(Plot.Min,Centre-FVector2D(180.));
    const FVector2D High=FVector2D::Min(FVector2D(Field.ClearedX(),Plot.Max.Y),Centre+FVector2D(180.));
    const FVector2D First=Plot.Min+FVector2D(
        FMath::CeilToDouble((Low.X-Plot.Min.X)/2)*2,
        FMath::CeilToDouble((Low.Y-Plot.Min.Y)/2)*2);
    if(First.X+1>=High.X || First.Y+1>=High.Y) return FBox2D(ForceInit);
    return FBox2D(First,High);
}

// Only living stalks and cut stems share the same fitted planting sites.
// Rebuild on a different planting window, terrain, growth or water supply.
int32 AObserverScene::ApplyHarvest() {
    if(PlantedPlots.IsEmpty() || PlantedFocus!=FVector2D(Focus)/100. ||
        HeadedPlot.Num()!=Crops->GetInstanceCount() || !Crops->SupportsRemoveSwap() ||
        FParse::Param(FCommandLine::Get(),TEXT("TCEFullFieldRefresh"))) return -1;
    TArray<const FFieldPresentation*> Next;
    bool Changed=false;
    for(const auto& Field:FieldPresentations) {
        if(!PlantingWindow(Field,PlantedFocus).bIsValid) continue;
        if(!PlantedPlots.IsValidIndex(Next.Num())) return -1;
        const auto& Old=PlantedPlots[Next.Num()];
        if(Old.Id!=Field.Id || Old.Bounds!=Field.Bounds || Old.ClearedX()!=Field.ClearedX()) return -1;
        const bool Finished=Field.Stage==uint8(w::FieldStage::Reaped);
        if(!Finished && (Old.Stage!=Field.Stage || Old.Growth!=Field.Growth ||
            Old.GrowingWater()!=Field.GrowingWater())) return -1;
        if(Old.StandingFromX()!=Field.StandingFromX()) {
            if(Old.Stage!=uint8(w::FieldStage::Sown) || Old.Growth<.70f ||
                (!Finished && !Field.Ripe) || Old.StandingFromX()>Field.StandingFromX()) return -1;
            Changed=true;
        }
        Next.Add(&Field);
    }
    if(!Changed || Next.Num()!=PlantedPlots.Num()) return -1;

    // Descending removal keeps all unvisited indices valid. Match the
    // component's swap with our plot indices, including across fields.
    const auto& Data=Crops->PerInstanceSMCustomData;
    if(Data.Num()!=HeadedPlot.Num()*CropCustomDataCount) return -1;
    int32 Moved=0;
    for(int32 I=HeadedPlot.Num()-1;I>=0;--I) {
        const int32 Plot=HeadedPlot[I];
        const double Front=Next[Plot]->StandingFromX();
        if(Front==PlantedPlots[Plot].StandingFromX()) continue;
        FTransform Pose;
        if(!Crops->GetInstanceTransform(I,Pose)) return -1;
        if(Pose.GetLocation().X>=Front*100.) continue;
        // Retain orientation, stagger, root and local terrain corrections.
        FVector Scale=Pose.GetScale3D();
        Scale.Z=1.;
        Pose.SetScale3D(Scale);
        float Values[CropCustomDataCount];
        FMemory::Memcpy(Values,Data.GetData()+I*CropCustomDataCount,sizeof(Values));
        Values[CropRipeTint]=Values[CropWaterSupply]=Values[CropHeightScale]=1.f;
        Values[CropMargin]=0.f;
        const int32 Index=CropStubble->AddInstance(Pose);
        if(Index==INDEX_NONE || !CropStubble->SetCustomData(Index,MakeArrayView(Values),false) ||
           !Crops->RemoveInstance(I)) return -1;
        HeadedPlot.RemoveAtSwap(I,EAllowShrinking::No);
        ++Moved;
    }
    for(int32 I=0;I<Next.Num();++I) PlantedPlots[I]=*Next[I];
    if(Moved) {
        Crops->MarkRenderStateDirty();
        CropStubble->MarkRenderStateDirty();
    }
    return Moved;
}

void AObserverScene::BuildFields() {
    PlantedFocus=FVector2D(Focus)/100.;
    PlantedPlots.Reset();
    HeadedPlot.Reset();
    // Preserve insertion order within each pool. HeadedPlot indexes the
    // headed transforms and follows RemoveAtSwap during a partial cut.
    struct FPlantBatch {
        TArray<FTransform> Patches;
        TArray<float> Channels;
    };
    UInstancedStaticMeshComponent* Pools[]={Crops.Get(),CropSeedlings.Get(),CropLeafy.Get(),CropStubble.Get()};
    enum { Headed, Seedlings, Leafy, Stubble, PoolCount };
    static_assert(UE_ARRAY_COUNT(Pools)==PoolCount);
    // Consecutive slope, pivot and residual samples often share a terrain
    // quad. Resolve each miss on the actual mesh, including graded plots.
    FObserverGroundQuad Quad;
    const bool Check=FParse::Param(FCommandLine::Get(),TEXT("TCEDemoFields"));
    int32 Reused=0,Checked=0,Errors=0;
    auto Sample=[&](double X,double Y) {
        if(!Quad.Contains(X,Y)) return DisplayedGround(X,Y,nullptr,&Quad);
        ++Reused;
        const double Z=Quad.HeightAt(X,Y);
        if(Check) {
            ++Checked;
            if(!FMath::IsFinite(Z) || !FMath::IsNearlyEqual(Z,DisplayedGround(X,Y),1.e-9)) ++Errors;
        }
        return Z;
    };
    FPlantBatch Batches[PoolCount];
    int32 Total=0;
    for(auto* Pool:Pools) Pool->ClearInstances();
    if(!Heights.Num()) return;
    for(const auto& Field:FieldPresentations) {
      const FBox2D& Plot=Field.Bounds;
      const FBox2D Window=PlantingWindow(Field,PlantedFocus);
      if(!Window.bIsValid) continue;
      const double StartX=Window.Min.X,StartY=Window.Min.Y,MaxX=Window.Max.X,MaxY=Window.Max.Y;
      const int32 OwnerIndex=PlantedPlots.Add(Field);
      const double StandingFrom=Field.StandingFromX();
      for(double X=StartX;X+1<MaxX && Total<20000;X+=2) for(double Y=StartY;Y+1<MaxY && Total<20000;Y+=2) {
        // Tending progress is not harvest. Quantize the actual reap work at cell centres.
        const bool Reaped=X+1<StandingFrom;
        const float Growth=FMath::Clamp(Field.Growth,0.f,1.f);
        // Presentation thresholds only; no additional phenology or crop yield is simulated.
        const int32 PoolIndex=Reaped?Stubble:Growth<.25f?Seedlings:Growth<.70f?Leafy:Headed;
        auto& Batch=Batches[PoolIndex];
        const float NaturalHeight=Growth<.25f?.24f:Growth<.70f?.82f:1.f;
        // Seasonal demand met is distinct from today's water in the root zone.
        // The bounded height response is visual. Harvest quantities stay in the kernel.
        const float Supply=Reaped?1.f:Field.GrowingWater();
        const float HeightScale=Reaped?1.f:(.05f+Growth)*FMath::Lerp(.82f,1.f,Supply)/NaturalHeight;
        // Two-metre steps once toggled just the low bit pair, repeating a checkerboard.
        // Rotate whole square planting cells, stable through growth, cutting and camera moves.
        const uint32 Col=uint32(FMath::RoundToInt((X-Plot.Min.X)*.5));
        const uint32 Row=uint32(FMath::RoundToInt((Y-Plot.Min.Y)*.5));
        uint32 Seed=uint32(Field.Id)^uint32(Field.Id>>32)^(Col*73856093u)^(Row*19349663u);
        Seed^=Seed>>16; Seed*=0x7feb352du; Seed^=Seed>>15; Seed*=0x846ca68bu; Seed^=Seed>>16;
        // Stagger along the cut front, never across it. Adjacent patches
        // share an edge. Ease the shift to zero at the real field ends.
        const double Span=Plot.Max.Y-Plot.Min.Y;
        const double Shift=.79*(2.*CoverNoise(FVector2D(X+1,Plot.Min.Y),3.1)-1.);
        auto Edge=[&](double At) {
            const double Inset=FMath::Min(At-Plot.Min.Y,Plot.Max.Y-At);
            return At+Shift*FMath::SmoothStep(0.,FMath::Min(6.,Span*.5),Inset);
        };
        const double A=Edge(Y), B=Edge(Y+2), CY=(A+B)*.5;
        const double DX=(Sample(X+2,CY)-Sample(X,CY))*.5;
        const double DY=(Sample(X+1,B)-Sample(X+1,A))/(B-A);
        const FQuat Fit=FQuat::FindBetweenNormals(FVector::UpVector,FVector(-DX,-DY,1.).GetSafeNormal());
        const FQuat Orientation=Fit*FRotator(0,(Seed%4)*90,0).Quaternion();
        const float RootZ=Sample(X+1,CY)*100+FieldLiftCm;
        const FVector Scale=(Seed&1)?FVector(B-A,2,HeightScale):FVector(2,B-A,HeightScale);
        const FTransform Patch(Orientation,FVector((X+1)*100,CY*100,RootZ),Scale);
        Batch.Patches.Add(Patch);
        ++Total;
        if(PoolIndex==Headed) HeadedPlot.Add(OwnerIndex);
        const int32 First=Batch.Channels.AddZeroed(CropCustomDataCount);
        float* Values=Batch.Channels.GetData()+First;
        Values[CropRipeTint]=Reaped?1.f:FMath::Clamp((Growth-.70f)/.30f,0.f,1.f);
        Values[CropRootHeight]=RootZ;
        Values[CropWaterSupply]=Supply;
        Values[CropHeightScale]=HeightScale;
        if(!Reaped) {
            // The clipped camera window and the moving harvest front are
            // never plot edges. Use the same coordinates as the soil mesh.
            const FVector2D Size(Field.ClearedX()-Plot.Min.X,Span);
            const FVector2D UV=(FVector2D(X+1,CY)-Plot.Min)/Size;
            const double EdgeFraction=FMath::Min(UV.GetMin(),1.-UV.GetMax());
            Values[CropMargin]=float(1.-FMath::SmoothStep(0.,4.5*Field.MarginFraction(),EdgeFraction));
        }
        // Store the residual in the mesh's own axes. Wind and crop stage
        // can change without moving a planting site. The pivot is exact.
        int32 Channel=CropSW;
        for(int32 V=-1;V<=1;++V) for(int32 U=-1;U<=1;++U) {
            if(!U && !V) continue;
            const FVector P=Patch.TransformPosition(FVector(U*50.,V*50.,0.));
            const double Offset=Sample(P.X*.01,P.Y*.01)*100.+FieldLiftCm-P.Z;
            Values[Channel++]=float(FMath::Clamp(Offset,-18.,18.));
        }
      }
    }
    for(int32 I=0;I<PoolCount;++I) {
        auto* Pool=Pools[I];
        const auto& Batch=Batches[I];
        const int32 Count=Batch.Patches.Num();
        if(!Count) continue;
        Pool->AddInstances(Batch.Patches,false,false,false);
        const bool Uploaded=Pool->GetInstanceCount()==Count &&
            Pool->SetCustomData(0,Count-1,Batch.Channels,false);
        ensureMsgf(Uploaded,TEXT("Could not submit crop pool %d (%d patches)"),I,Count);
        Pool->MarkRenderStateDirty();
    }
    FieldSurfaces->SetMaterial(0,WeatherMaterials.Contains(TEXT("Soil"))?WeatherMaterials.FindRef(TEXT("Soil")).Get():LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Terrain/FieldSoil.FieldSoil")));
    UE_LOG(LogTemp,Display,TEXT("TCE_CROP_QUADS samples=%d reused=%d checked=%d errors=%d"),
        Total*13,Reused,Checked,Errors);
    UE_LOG(LogTemp,Display,TEXT("TCE_FIELDS fields=%d crop_clusters=%d seedlings=%d leafy=%d headed=%d stubble=%d"),FieldPresentations.Num(),CropInstanceCount(),CropSeedlings->GetInstanceCount(),CropLeafy->GetInstanceCount(),Crops->GetInstanceCount(),CropStubble->GetInstanceCount());
}

void AObserverScene::BuildWater() {
    if(!Heights.Num() || WaterClasses.Num()!=Heights.Num() || LakeIds.Num()!=Heights.Num()) return;
    TArray<FVector> Vertices,Normals; TArray<int32> Indices; TArray<FVector2D> UV,FlowUV;
    Water->ClearAllMeshSections();
    ChannelBatches.Reset();
    int32 TotalVertices=0,TotalTriangles=0;
    FChannelBatch Batch;
    auto* Material=WeatherMaterials.Contains(TEXT("Water"))?WeatherMaterials.FindRef(TEXT("Water")).Get():
        LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/Water.Water"));
    auto Flush=[&]() {
        if(Vertices.IsEmpty()) return;
        const int32 Slot=ChannelBatches.Add(MoveTemp(Batch));
        Batch=FChannelBatch{};
        const TArray<FVector2D> UnusedUV;
        Water->CreateMeshSection_LinearColor(Slot,Vertices,Indices,Normals,UV,FlowUV,UnusedUV,UnusedUV,{},{},false);
        Water->SetMaterial(Slot,Material);
        TotalVertices+=Vertices.Num();
        TotalTriangles+=Indices.Num()/3;
        Vertices.Reset(); Indices.Reset(); Normals.Reset(); UV.Reset(); FlowUV.Reset();
    };
    int32 MovingVertices=0; double MaximumCurrent=0;
    for(int32 Y=0;Y<Height;++Y) for(int32 X=0;X<Width;++X) {
        const int32 Index=Y*Width+X;
        if(WaterClasses[Index]==0 || WaterClasses[Index]==1) continue;
        float Level=WaterClasses[Index]==3?SeaLevel:Heights[Index]+.06f;
        if(WaterClasses[Index]==2) { const float* Lake=LakeLevels.Find(LakeIds[Index]); if(!Lake) continue; Level=*Lake; }
        int32 Base=Vertices.Num();
        for(FIntPoint Corner:{FIntPoint(0,0),FIntPoint(0,1),FIntPoint(1,0),FIntPoint(1,1)}) {
            float PX=(X+Corner.X)*Cell,PY=(Y+Corner.Y)*Cell;
            float Z=WaterClasses[Index]==1?Ground(PX,PY)+.06f:Level;
            Vertices.Add(FVector(PX*100,PY*100,Z*100)); Normals.Add(FVector::UpVector); UV.Add(FVector2D(PX*.05f,PY*.05f));
            FlowUV.Add(FVector2D::ZeroVector); // No channel current is reported for lakes or sea.
        }
        Indices.Append({Base,Base+1,Base+2,Base+2,Base+1,Base+3});
    }
    // Keep still water out of updates. Group whole reaches so that
    // no join or flow sample is split across two vertex buffers.
    Flush();
    constexpr int32 TargetVertices=16384;
    // One strip per reach shares bank vertices at bends. Geometry follows the
    // authoritative centreline and width; it never carves or floods the ground.
    for(const FWaterReach& River:RiverReaches) {
        if(River.Stage==0) continue;
        const float Depth=FMath::IsFinite(River.Stage) && River.Stage>=0?River.Stage:.08f;
        const auto Sections=River.Points.Num()==River.BankOffsets.Num()?
            SuppliedRiverSections(River.Points,River.BankOffsets):RiverSections(River.Points,River.Width);
        if(Sections.Num()<2) continue;
        if(Vertices.Num()+2*Sections.Num()>TargetVertices) Flush();
        const auto Flow=RiverCurrentVectors(Sections,River.Velocity);
        const int32 First=Vertices.Num();
        for(int32 I=0;I<Sections.Num();++I) {
            const auto& Section=Sections[I];
            const float Z=(Ground(Section.Centre.X,Section.Centre.Y)+Depth)*100;
            if(River.Stage>0) {
                Batch.Samples.Add({Vertices.Num(),Depth*100,Z});
                Batch.Centres+=Section.Centre;
            }
            for(double Sign:{-1.,1.}) {
                const FVector2D Edge=Section.Centre+Section.HalfSpan*Sign;
                Vertices.Add(FVector(Edge.X*100,Edge.Y*100,Z));
                Normals.Add(FVector::UpVector); UV.Add(Edge*.05);
                FlowUV.Add(Flow[I]);
                if(!Flow[I].IsNearlyZero()) ++MovingVertices;
                MaximumCurrent=FMath::Max(MaximumCurrent,Flow[I].Size());
            }
        }
        for(int32 I=0;I<Sections.Num()-1;++I) {
            const int32 Base=First+2*I;
            Indices.Append({Base,Base+1,Base+2,Base+2,Base+1,Base+3});
        }
    }
    Flush();
    if(!TotalVertices) Water->SetMaterial(0,Material);
    ChannelFitDirty=true;
    UE_LOG(LogTemp,Display,TEXT("TCE_WATER_MESH reaches=%d vertices=%d triangles=%d moving_vertices=%d maximum_current_m_s=%.4f batches=%d"),RiverReaches.Num(),TotalVertices,TotalTriangles,MovingVertices,MaximumCurrent,ChannelBatches.Num());
}
