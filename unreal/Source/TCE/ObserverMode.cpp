#include "ObserverMode.h"
#include "Async/Async.h"
#include "ProfilingDebugging/CsvProfiler.h"
#include "TerrainSampling.h"
#include "IWebBrowserWindow.h"
#include "ProceduralMeshComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Camera/CameraComponent.h"
#include "Engine/DirectionalLight.h"
#include "Components/DirectionalLightComponent.h"
#include "Engine/SkyLight.h"
#include "Components/SkyLightComponent.h"
#include "Components/SkyAtmosphereComponent.h"
#include "Engine/World.h"
#include "Engine/GameViewportClient.h"
#include "GameFramework/PlayerController.h"
#include "GameFramework/DefaultPawn.h"
#include "Engine/Engine.h"
#include "SWebBrowser.h"
#include "Widgets/Layout/SBox.h"
#include "Widgets/Layout/SBorder.h"
#include "Styling/CoreStyle.h"
#include "Widgets/SOverlay.h"
#include "timed_path.hpp"
#include "Widgets/Input/SButton.h"
#include "Widgets/Text/STextBlock.h"
#include "Widgets/SBoxPanel.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"
#include "Widgets/SNullWidget.h"
#include "UnrealClient.h"
#include "Engine/TextureCube.h"
#include "Misc/Paths.h"
#include "KernelTerrainSurface.h"
#include "HAL/PlatformMemory.h"
#include "HAL/PlatformMisc.h"
#include "RenderTimer.h"
#include "DynamicRHI.h"

namespace w = tce::wire;
namespace cw = commons_wire;
TSharedRef<SWidget> UObserverHud::RebuildWidget() { if(Content.IsValid()) return Content.ToSharedRef(); return SNullWidget::NullWidget; }
AObserverMode::AObserverMode() { DefaultPawnClass = nullptr; }
FVector FObserverSolarDay::TowardSun(double LocalMinute) const {
    // Local solar noon is 720 minutes. Map east is +X and map north is -Y.
    const double H=FMath::DegreesToRadians((LocalMinute-720.)*.25);
    const double Lat=FMath::DegreesToRadians(double(Latitude)),Decl=FMath::DegreesToRadians(double(Declination));
    const double NoonPlane=FMath::Cos(Decl)*FMath::Cos(H);
    return FVector(-FMath::Cos(Decl)*FMath::Sin(H),
        FMath::Sin(Lat)*NoonPlane-FMath::Cos(Lat)*FMath::Sin(Decl),
        FMath::Cos(Lat)*NoonPlane+FMath::Sin(Lat)*FMath::Sin(Decl));
}
void AObserverMode::StartPlay() { Super::StartPlay(); GetWorld()->SpawnActor<AObserverScene>(); }

UInstancedStaticMeshComponent* AObserverScene::Pool(const TCHAR* Name, const TCHAR* Mesh) {
    auto* Result = CreateDefaultSubobject<UInstancedStaticMeshComponent>(Name);
    Result->SetupAttachment(RootComponent);
    Result->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, Mesh));
    Result->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    Result->SetMobility(EComponentMobility::Movable);
    Result->SetNumCustomDataFloats(1);
    Result->SetCanEverAffectNavigation(false);
    return Result;
}
TArray<UInstancedStaticMeshComponent*> AObserverScene::GroundCoverPools() const {
    TArray<UInstancedStaticMeshComponent*> Result{Grass.Get()};
    for(const auto& Component:Understory) Result.Add(Component.Get());
    return Result;
}
AObserverScene::AObserverScene() {
    PrimaryActorTick.bCanEverTick = true;
    RootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));
    Terrain = CreateDefaultSubobject<UProceduralMeshComponent>(TEXT("RuntimeTerrain"));
    Terrain->SetupAttachment(RootComponent); Terrain->bUseAsyncCooking = true;
    Terrain->SetCastShadow(false);
    Grass=Pool(TEXT("GroundCover"),TEXT("/Game/Vegetation/GrassPatch.GrassPatch"));
    Grass->SetCastShadow(false);
    for(int32 I=0;I<4;++I) {
        const FString Name=FString::Printf(TEXT("Fern%c"),'A'+I);
        Understory.Add(Pool(*Name,*FString::Printf(TEXT("/Game/Vegetation/%s.%s"),*Name,*Name)));
        Understory.Last()->SetEvaluateWorldPositionOffset(true);
        Understory.Last()->SetWorldPositionOffsetDisableDistance(6500);
        Understory.Last()->SetCullDistances(6500,7000);
    }
    ThatchingGrass=Pool(TEXT("ThatchingGrass"),TEXT("/Game/Vegetation/ThatchingTuft.ThatchingTuft"));
    ThatchingGrass->SetCastShadow(false);
    TreesA=Pool(TEXT("WoodlandA"),TEXT("/Game/Vegetation/FirA.FirA"));
    TreesB=Pool(TEXT("WoodlandB"),TEXT("/Game/Vegetation/FirB.FirB"));
    BroadleafTrees=Pool(TEXT("WoodlandBroadleaf"),TEXT("/Game/Vegetation/BroadleafA.BroadleafA"));
    FallenWood=Pool(TEXT("GatherableDeadwood"),TEXT("/Game/Vegetation/FallenLimb.FallenLimb"));
    LeafyStems=Pool(TEXT("LeafyPoles"),TEXT("/Game/Vegetation/BroadleafA.BroadleafA"));
    StandingStems=Pool(TEXT("BuildingPoles"),TEXT("/Game/Vegetation/StandingStem.StandingStem"));
    for(auto* Trees:WoodlandPools()) {
        Trees->SetNumCustomDataFloats(2); // Root elevation and scaled height, in centimetres.
        Trees->SetEvaluateWorldPositionOffset(true);
        Trees->SetWorldPositionOffsetDisableDistance(14000);
    }
    // Gatherable wood shares surfaces, but must not sway as a complete living tree.
    FallenWood->SetEvaluateWorldPositionOffset(false);
    StandingStems->SetEvaluateWorldPositionOffset(false);
    LeafyStems->SetEvaluateWorldPositionOffset(false);
    FieldSurfaces=CreateDefaultSubobject<UProceduralMeshComponent>(TEXT("Fields"));
    FieldSurfaces->SetupAttachment(RootComponent);
    FieldSurfaces->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    FieldSurfaces->SetCanEverAffectNavigation(false);
    FieldSurfaces->SetCastShadow(false);
    FoundationSoil=CreateDefaultSubobject<UProceduralMeshComponent>(TEXT("FoundationSoil"));
    FoundationSoil->SetupAttachment(RootComponent);
    FoundationSoil->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    FoundationSoil->SetCanEverAffectNavigation(false);
    FoundationSoil->SetCastShadow(false);
    FoundationSoil->SetMaterial(0,LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/HearthFinish.HearthFinish")));
    InteriorFloor=CreateDefaultSubobject<UProceduralMeshComponent>(TEXT("InteriorFloor"));
    InteriorFloor->SetupAttachment(RootComponent);
    InteriorFloor->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    InteriorFloor->SetCanEverAffectNavigation(false);
    InteriorFloor->SetCastShadow(false);
    InteriorFloor->SetMaterial(0,LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/PackedEarth.PackedEarth")));
    InteriorHearth=CreateDefaultSubobject<UProceduralMeshComponent>(TEXT("InteriorHearth"));
    InteriorHearth->SetupAttachment(RootComponent);
    InteriorHearth->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    InteriorHearth->SetCanEverAffectNavigation(false);
    InteriorHearth->SetMaterial(0,LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/HearthFinish.HearthFinish")));
    Crops=Pool(TEXT("Crops"),TEXT("/Game/Kit/CropClump.CropClump"));
    Crops->SetRemoveSwap();
    CropSeedlings=Pool(TEXT("CropSeedlings"),TEXT("/Game/Kit/CropSeedlings.CropSeedlings"));
    CropLeafy=Pool(TEXT("CropLeafy"),TEXT("/Game/Kit/CropLeafy.CropLeafy"));
    CropStubble=Pool(TEXT("CropStubble"),TEXT("/Game/Kit/CropStubble.CropStubble"));
    for(auto* Crop:{Crops.Get(),CropSeedlings.Get(),CropLeafy.Get(),CropStubble.Get()}) {
        Crop->SetCastShadow(false); Crop->SetCullDistances(18000,24000);
        Crop->SetNumCustomDataFloats(CropCustomDataCount);
        Crop->SetEvaluateWorldPositionOffset(true); // Cut stems follow soil too, with zero wind.
        Crop->SetWorldPositionOffsetDisableDistance(5200);
        Crop->SetMaterial(0,LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/CropMaterial.CropMaterial")));
    }
    Water=CreateDefaultSubobject<UProceduralMeshComponent>(TEXT("WaterSurface"));
    Water->SetupAttachment(RootComponent); Water->SetCastShadow(false);
    Citizens = Pool(TEXT("Citizens"), TEXT("/Game/Kit/CrowdBody.CrowdBody"));
    Citizens->SetCastShadow(false);
    Heads=Pool(TEXT("Heads"),TEXT("/Game/Kit/CrowdHead.CrowdHead")); Heads->SetCastShadow(false);
    Citizens->SetNumCustomDataFloats(1); // Same dye as the tunic
    Heads->SetNumCustomDataFloats(2); // Pigment and greying
    // Only near residents receive fitted garments and facial geometry.
    Tunics=Pool(TEXT("Tunics"),TEXT("/Game/Kit/WorkTunic.WorkTunic"));
    ResidentFaces=Pool(TEXT("ResidentFaces"),TEXT("/Game/Kit/ResidentHead.ResidentHead"));
    ResidentFaces->SetNumCustomDataFloats(PortraitStride);
    LooseHair=Pool(TEXT("LooseHair"),TEXT("/Game/Kit/LooseHair.LooseHair"));
    LooseHair->SetNumCustomDataFloats(HairStride);
    LooseHair->SetEvaluateWorldPositionOffset(true);
    LooseHair->SetCastShadow(false);
    LooseHair->SetCullDistances(800,900);
    Clothing=Pool(TEXT("Clothing"),TEXT("/Game/Kit/WorkSleeve.WorkSleeve"));
    Clothing->SetNumCustomDataFloats(ClothStride);
    Clothing->SetEvaluateWorldPositionOffset(true);
    Tunics->SetNumCustomDataFloats(ClothStride);
    Tunics->SetEvaluateWorldPositionOffset(true);
    UpperLimbs=Pool(TEXT("UpperLimbs"),TEXT("/Game/Kit/UpperLimb.UpperLimb"));
    LowerLimbs=Pool(TEXT("LowerLimbs"),TEXT("/Game/Kit/LowerLimb.LowerLimb"));
    Necks=Pool(TEXT("Necks"),TEXT("/Game/Kit/ResidentNeck.ResidentNeck"));
    ResidentFaces->SetEvaluateWorldPositionOffset(true);
    for(auto* Skin:{UpperLimbs.Get(),LowerLimbs.Get(),Necks.Get()}) Skin->SetEvaluateWorldPositionOffset(false);
    LeftFeet=Pool(TEXT("LeftFeet"),TEXT("/Game/Kit/LeftFoot.LeftFoot"));
    RightFeet=Pool(TEXT("RightFeet"),TEXT("/Game/Kit/RightFoot.RightFoot"));
    LeftHands=Pool(TEXT("LeftHands"),TEXT("/Game/Kit/LeftHand.LeftHand"));
    RightHands=Pool(TEXT("RightHands"),TEXT("/Game/Kit/RightHand.RightHand"));
    auto* HandMaterial=LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/HandMaterial.HandMaterial"));
    for(auto* Hands:{LeftHands.Get(),RightHands.Get()}) {
        Hands->SetNumCustomDataFloats(HandStride);
        Hands->SetEvaluateWorldPositionOffset(true);
        if(HandMaterial) Hands->SetMaterial(0,HandMaterial);
    }
    Toolstones=Pool(TEXT("Toolstones"),TEXT("/Game/Kit/Toolstone.Toolstone"));
    Limbs=Pool(TEXT("Limbs"),TEXT("/Game/Kit/CrowdLimb.CrowdLimb")); Limbs->SetCastShadow(false);
    Limbs->SetNumCustomDataFloats(2); // Pigment and sleeve dye (-1 for a leg)
    // Simple crowd pools only remove from the tail. UE keeps the
    // backing storage for swap removal when the view shrinks.
    Heads->SetRemoveSwap();
    Limbs->SetRemoveSwap();
    Loads=Pool(TEXT("CarriedGoods"),TEXT("/Game/Kit/WrappedLoad.WrappedLoad"));
    WaterLoads=Pool(TEXT("CarriedWater"),TEXT("/Game/Kit/WaterSkin.WaterSkin"));
    ReedLoads=Pool(TEXT("CarriedThatch"),TEXT("/Game/Kit/ReedBundle.ReedBundle"));
    WoodLoads=Pool(TEXT("CarriedWood"),TEXT("/Game/Kit/SplitWood.SplitWood"));
    Posts = Pool(TEXT("Timber"), TEXT("/Game/Kit/TimberPost.TimberPost"));
    Walls = Pool(TEXT("EarthWalls"), TEXT("/Game/Kit/DaubPanel.DaubPanel"));
    Roofs = Pool(TEXT("Thatch"), TEXT("/Game/Kit/ThatchCone.ThatchCone"));
    ThatchCrowns=Pool(TEXT("ThatchCrowns"),TEXT("/Game/Kit/ThatchCrown.ThatchCrown"));
    Beams=Pool(TEXT("RoofTimbers"),TEXT("/Game/Kit/TimberBeam.TimberBeam"));
    Wattle=Pool(TEXT("WovenPanels"),TEXT("/Game/Kit/WattlePanel.WattlePanel"));
    Floors=Pool(TEXT("EarthFloors"),TEXT("/Game/Kit/EarthFloor.EarthFloor"));
    Hearths=Pool(TEXT("Hearths"),TEXT("/Game/Kit/HearthBowl.HearthBowl"));
    Scaffolds=Pool(TEXT("TemporaryScaffolds"),TEXT("/Game/Kit/TimberBeam.TimberBeam"));
    RoofWedges=Pool(TEXT("RoofWork"),TEXT("/Game/Kit/ThatchWedge.ThatchWedge"));
    CutawayWedges=Pool(TEXT("Cutaway"),TEXT("/Game/Kit/ThatchWedge.ThatchWedge"));
    CutawayWedges->SetNumCustomDataFloats(6);
    RoofPanels=Pool(TEXT("PitchedThatch"),TEXT("/Game/Kit/ThatchPanel.ThatchPanel"));
    ThatchCourses=Pool(TEXT("ThatchCourses"),TEXT("/Game/Kit/ThatchCourse.ThatchCourse"));
    ThatchFolds=Pool(TEXT("ThatchFolds"),TEXT("/Game/Kit/ThatchFold.ThatchFold"));
    for(auto* Roof:{Roofs.Get(),RoofWedges.Get(),RoofPanels.Get(),ThatchCourses.Get(),ThatchCrowns.Get(),ThatchFolds.Get()}) Roof->SetNumCustomDataFloats(6);
    Gables=Pool(TEXT("Gables"),TEXT("/Game/Kit/FlushGable.FlushGable"));
    FlushWalls=Pool(TEXT("FlushWalls"),TEXT("/Game/Kit/FlushInfill.FlushInfill"));
    EarthReturns=Pool(TEXT("EarthReturns"),TEXT("/Game/Kit/EarthReturn.EarthReturn"));
    for(auto* Panel:{Walls.Get(),Gables.Get(),FlushWalls.Get(),EarthReturns.Get()}) Panel->SetNumCustomDataFloats(2);
    Decks=Pool(TEXT("Boards"),TEXT("/Game/Kit/Plank.Plank"));
    RectFloors=Pool(TEXT("RectFloors"),TEXT("/Game/Kit/Plank.Plank"));
    Ladders=Pool(TEXT("Ladders"),TEXT("/Game/Kit/Ladder.Ladder"));
    StoneWalls=Pool(TEXT("StoneWalls"),TEXT("/Game/Kit/DaubPanel.DaubPanel"));
    BrickWalls=Pool(TEXT("BrickWalls"),TEXT("/Game/Kit/DaubPanel.DaubPanel"));
    TileRoofs=Pool(TEXT("TileRoofs"),TEXT("/Game/Kit/Plank.Plank"));
    Footings=Pool(TEXT("Footings"),TEXT("/Game/Kit/DaubPanel.DaubPanel"));
    StoneGables=Pool(TEXT("StoneGables"),TEXT("/Game/Kit/GablePanel.GablePanel"));
    BrickGables=Pool(TEXT("BrickGables"),TEXT("/Game/Kit/GablePanel.GablePanel"));
    RectFloors->SetMaterial(0,LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/Soil.Soil")));
    for(auto* P:{StoneWalls.Get(),Footings.Get(),StoneGables.Get()}) P->SetMaterial(0,LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/StoneMaterial.StoneMaterial")));
    for(auto* P:{BrickWalls.Get(),BrickGables.Get()}) P->SetMaterial(0,LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/BrickMaterial.BrickMaterial")));
    TileRoofs->SetMaterial(0,LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/TileMaterial.TileMaterial")));
    Embers=Pool(TEXT("Embers"),TEXT("/Engine/BasicShapes/Sphere.Sphere"));
    WindowGlows=Pool(TEXT("LitOpenings"),TEXT("/Engine/BasicShapes/Cube.Cube"));
    auto* Glow=LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Kit/HearthGlow.HearthGlow"));
    Embers->SetMaterial(0,Glow);
    WindowGlows->SetMaterial(0,Glow);
    InteriorHearth->SetMaterial(1,Glow);
    Terrain->SetMaterial(0,LoadObject<UMaterialInterface>(nullptr,TEXT("/Game/Terrain/Ground.Ground")));
    Camera = CreateDefaultSubobject<UCameraComponent>(TEXT("ObserverCamera"));
    Camera->SetupAttachment(RootComponent);
}
void AObserverScene::BeginPlay() {
    Super::BeginPlay();
    ObserverFov=Camera->FieldOfView;
    ProbeHearth=FParse::Param(FCommandLine::Get(),TEXT("TCEProbeHearth"));
    ProbeRouteFeet=FParse::Param(FCommandLine::Get(),TEXT("TCEProbeRouteFeet"));
    CrowdSweep.Enabled=FParse::Param(FCommandLine::Get(),TEXT("TCECrowdSweep"));
    ProbeFollow=FParse::Param(FCommandLine::Get(),TEXT("TCEProbeFollow"));
    ProbeWallStroke=FParse::Param(FCommandLine::Get(),TEXT("TCEValidateWallStroke"));
    FParse::Value(FCommandLine::Get(),TEXT("TCEFarmReach="),FarmTrace.Id);
    DisableCropContacts=FParse::Param(FCommandLine::Get(),TEXT("TCENoCropParting"));
    CrewTrace.Construction=FParse::Value(FCommandLine::Get(),TEXT("TCERoofPair="),CrewTrace.Building);
    if(!CrewTrace.Construction) FParse::Value(FCommandLine::Get(),TEXT("TCERepairPair="),CrewTrace.Building);
    FParse::Value(FCommandLine::Get(),TEXT("TCEReturnHome="),ReturnTrace.Id);
    FParse::Value(FCommandLine::Get(),TEXT("TCEGroundReturn="),ReturnTrace.GroundSite);
    FParse::Value(FCommandLine::Get(),TEXT("TCEPartialReturn="),ReturnTrace.PartialSite);
    FParse::Value(FCommandLine::Get(),TEXT("TCEApproachPerson="),ApproachTrace.Id);
    FParse::Value(FCommandLine::Get(),TEXT("TCEApproachSite="),ApproachTrace.Building);
    FParse::Value(FCommandLine::Get(),TEXT("TCEGroundRepair="),GroundRepairSite);
    ProbeStroke=GroundRepairSite || FParse::Param(FCommandLine::Get(),TEXT("TCEValidateRoofStroke"));
    if(FParse::Param(FCommandLine::Get(),TEXT("TCELocalMaterials"))) {
        auto Assign=[](const TCHAR* Name,std::initializer_list<UInstancedStaticMeshComponent*> Pools) {
            const FString Path=FString::Printf(TEXT("/Game/LocalAssets/%s.%s"),Name,Name);
            if(auto* Material=LoadObject<UMaterialInterface>(nullptr,*Path)) {for(auto* Pool:Pools) Pool->SetMaterial(0,Material);UE_LOG(LogTemp,Display,TEXT("TCE_LOCAL_MATERIAL %s"),Name);}
            else UE_LOG(LogTemp,Warning,TEXT("Optional local material unavailable: %s"),Name);
        };
        Assign(TEXT("TimberMaterial"),{Posts,Beams,Decks,Ladders,Scaffolds});
        Assign(TEXT("StoneMaterial"),{StoneWalls,StoneGables,Footings});
        Assign(TEXT("BrickMaterial"),{BrickWalls,BrickGables});
    }
    Surface=NewObject<UKernelTerrainSurface>(this);
    // Opt-in while matched day/night captures validate the physical lighting rig.
    AtmosphericLighting=FParse::Param(FCommandLine::Get(),TEXT("TCEAtmosphericLighting"));
    // Frequently moving parts need their raster shadows, but updating mesh
    // distance fields for every ankle and sleeve can stall the render thread.
    const bool CrowdFields=FParse::Param(FCommandLine::Get(),TEXT("TCECrowdDistanceFields"));
    for(auto* Pool:{Citizens.Get(),Heads.Get(),Limbs.Get(),Loads.Get(),WaterLoads.Get(),WoodLoads.Get(),ReedLoads.Get(),Clothing.Get(),Necks.Get(),LeftFeet.Get(),RightFeet.Get(),
                    UpperLimbs.Get(),LowerLimbs.Get(),Tunics.Get(),ResidentFaces.Get(),LooseHair.Get(),LeftHands.Get(),RightHands.Get(),Toolstones.Get()}) {
        Pool->SetAffectDistanceFieldLighting(CrowdFields);
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_CROWD_FIELDS enabled=%d near_shadows=%d"),
        CrowdFields,UpperLimbs->CastShadow && LowerLimbs->CastShadow && Tunics->CastShadow && ResidentFaces->CastShadow);
    Sun = GetWorld()->SpawnActor<ADirectionalLight>();
    Sun->SetMobility(EComponentMobility::Movable);
    Cast<UDirectionalLightComponent>(Sun->GetLightComponent())->SetAtmosphereSunLight(true);
    Cast<UDirectionalLightComponent>(Sun->GetLightComponent())->SetForwardShadingPriority(1);
    DaySky = GetWorld()->SpawnActor<ASkyLight>();
    auto* Sky = DaySky.Get();
    Sky->GetLightComponent()->SetMobility(EComponentMobility::Movable);
    if(AtmosphericLighting) {
        Sky->GetLightComponent()->SetIntensity(1.f);
        Sky->GetLightComponent()->SourceType=SLS_CapturedScene;
        Sky->GetLightComponent()->CubemapResolution=128;
        Sky->GetLightComponent()->SetRealTimeCaptureEnabled(true);
    } else {
        Sky->GetLightComponent()->SetIntensity(1.8f);
        Sky->GetLightComponent()->SourceType=SLS_SpecifiedCubemap;
        Sky->GetLightComponent()->SetCubemap(LoadObject<UTextureCube>(nullptr,TEXT("/Game/Kit/Ambient.Ambient")));
        Sky->GetLightComponent()->SetLightColor(FLinearColor(.35f,.45f,.65f));
    }
    auto* Moon=GetWorld()->SpawnActor<ADirectionalLight>();
    Moon->SetMobility(EComponentMobility::Movable); Moon->SetActorRotation(FRotator(-35,-120,0));
    Moon->GetLightComponent()->SetIntensity(.15f);
    Moon->GetLightComponent()->SetLightColor(FLinearColor(.46f,.58f,1));
    Moon->GetLightComponent()->SetCastShadows(false);
    auto* MoonLight=Cast<UDirectionalLightComponent>(Moon->GetLightComponent());
    MoonLight->SetAtmosphereSunLightIndex(1);
    MoonLight->SetAtmosphereSunLight(true);
    // The fixed blue fill can scatter, but it has no astronomical position.
    if(!AtmosphericLighting) MoonLight->SetAtmosphereSunDiskColorScale(FLinearColor::Black);
    if(AtmosphericLighting) {
        auto& Exposure=Camera->PostProcessSettings;
        Exposure.bOverride_AutoExposureMethod=true; Exposure.AutoExposureMethod=AEM_Histogram;
        Exposure.bOverride_AutoExposureMinBrightness=true; Exposure.AutoExposureMinBrightness=-4.f;
        Exposure.bOverride_AutoExposureMaxBrightness=true; Exposure.AutoExposureMaxBrightness=15.5f;
        Exposure.bOverride_AutoExposureSpeedUp=true; Exposure.AutoExposureSpeedUp=3.f;
        Exposure.bOverride_AutoExposureSpeedDown=true; Exposure.AutoExposureSpeedDown=2.f;
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_LIGHTING mode=%s sky_resolution=%d"),AtmosphericLighting?TEXT("atmospheric"):TEXT("legacy"),Sky->GetLightComponent()->CubemapResolution);
    auto* AtmosphereActor = GetWorld()->SpawnActor<ASkyAtmosphere>();
    Atmosphere = AtmosphereActor->GetComponent();
    UE_LOG(LogTemp,Display,TEXT("TCE_ATMOSPHERE registered=%d visible=%d render_state=%d realtime_sky=%d"),
        Atmosphere->IsRegistered(),Atmosphere->IsVisible(),Atmosphere->IsRenderStateCreated(),Sky->GetLightComponent()->IsRealTimeCaptureEnabled());
    auto* PC = GetWorld()->GetFirstPlayerController();
    PC->SetViewTarget(this); PC->bShowMouseCursor = true;
    FInputModeGameAndUI Input; Input.SetHideCursorDuringCapture(false); PC->SetInputMode(Input);
    if (!Session.Start()) Caption = Session.Error;
    else {
        const bool TestBlank=FParse::Param(FCommandLine::Get(),TEXT("TCEBlankPanelStart"));
        PanelStartupDeadline=FPlatformTime::Seconds()+7.;
        RetriedPanelStartup=false;
        Panels = SNew(SOverlay) + SOverlay::Slot().HAlign(HAlign_Right).Padding(0,100,16,16)
            [ SNew(SBox).WidthOverride(500)[ SAssignNew(Browser,SWebBrowser).InitialURL(TestBlank?FString(TEXT("about:blank")):Session.PanelUrl).ShowControls(false).SupportsTransparency(true)
                .OnLoadCompleted_Lambda([this] {
                    if(!Browser.IsValid()) return;
                    // The document can finish before the inspector's module.
                    // A mounted app owns its own connection and error handling.
                    Browser->ExecuteJavascript(TEXT(
                        "(()=>{let n=0;function ready(){if(window.__TCE__?.state)"
                        "console.log('TCE_PANEL_MOUNTED');else if(++n<60)setTimeout(ready,100);}"
                        "ready();})();"));
                    if(SelectedId) SelectPersonInPanels(SelectedId);
                    Browser->ExecuteJavascript(TEXT("window.addEventListener('tce:focus',e=>console.log('TCE_FOCUS:'+e.detail.x+','+e.detail.y));setTimeout(()=>console.log('TCE_PANEL_STATE:'+JSON.stringify(window.__TCE__?{connection:window.__TCE__.state().connection,people:window.__TCE__.state().people}:null)),8000);"));
                })
                .OnConsoleMessage_Lambda([this](const FString& Message,const FString&,int32,EWebBrowserConsoleLogSeverity Severity) {
                    if(Message==TEXT("TCE_PANEL_MOUNTED")) {
                        PanelStartupDeadline=0;
                        UE_LOG(LogTemp,Display,TEXT("TCE_PANEL_READY retried=%d"),int32(RetriedPanelStartup));
                        return;
                    }
                    if(Severity==EWebBrowserConsoleLogSeverity::Error) UE_LOG(LogTemp,Error,TEXT("TCE_PANEL_ERROR %s"),*Message);
                    if(Message.StartsWith(TEXT("TCE_PANEL_STATE:"))) UE_LOG(LogTemp,Display,TEXT("%s"),*Message);
                    if(Message.StartsWith(TEXT("TCE_PANEL_PERSON "))) UE_LOG(LogTemp,Display,TEXT("%s"),*Message);
                    if(!Message.StartsWith(TEXT("TCE_FOCUS:"))) return;
                    FString X,Y;
                    if(Message.Mid(10).Split(TEXT(","),&X,&Y)) {
                        double MX=FCString::Atod(*X), MY=FCString::Atod(*Y);
                        if(FMath::IsFinite(MX) && FMath::IsFinite(MY) && MX>=0 && MY>=0 && MX<=MapWidth*MapCell && MY<=MapHeight*MapCell) {
                            InspectedSite=RelatedSite=EntranceId=FollowId=0; Focus=FVector(MX*100,MY*100,0);
                        }
                    }
                })
            ] ];
        Caption = TEXT("N: new valley | Tab: panels | Space: pause | 1/2/3: speed | Ctrl+S: save | L: load | F: follow | WASD: pan | wheel: zoom");
    }
    TSharedRef<SHorizontalBox> Bar=SNew(SHorizontalBox);
    auto Button=[&](const TCHAR* Label,TFunction<void()> Action) {
        Bar->AddSlot().AutoWidth().Padding(4)[ SNew(SButton).Text(FText::FromString(Label)).OnClicked_Lambda([Action]() {Action(); return FReply::Handled();}) ];
    };
    Button(TEXT("New valley"),[this]{NewWorld();});
    Button(TEXT("Pause / Resume"),[this]{Clock(!Paused,Speed/BaseSpeed);});
    Button(TEXT("Real time"),[this]{Clock(false,1.f/BaseSpeed);});
    Button(TEXT("0.1x"),[this]{Clock(false,.1f);});
    Button(TEXT("0.25x"),[this]{Clock(false,.25f);});
    Button(TEXT("1x"),[this]{Clock(false,1);}); Button(TEXT("10x"),[this]{Clock(false,10);}); Button(TEXT("600x"),[this]{Clock(false,600);});
    Button(TEXT("Follow resident"),[this]{FollowId=SelectedId?SelectedId:(People.Num()?People[0].Id:0);SelectPersonInPanels(FollowId);Zoom=6500;});
    Button(TEXT("Watch builder (B)"),[this]{ WatchBuilder(Minute); });
    Button(TEXT("Entrance (V)"),[this]{ ToggleEntrance(); });
    Button(TEXT("Inspect (R)"),[this]{ InspectSite(); });
    Button(TEXT("Save"),[this]{flatbuffers::FlatBufferBuilder B; auto V=w::CreateSaveWorldDirect(B,"Unreal observer save"); B.Finish(w::CreateCommand(B,w::CommandBody::SaveWorld,V.Union())); Session.Send(B);});
    Button(TEXT("Load latest"),[this]{flatbuffers::FlatBufferBuilder B; auto V=w::CreateListSaves(B); B.Finish(w::CreateQuery(B,w::QueryBody::ListSaves,V.Union())); Session.Send(B,true);});
    Button(TEXT("Quit"),[this]{GetWorld()->GetFirstPlayerController()->ConsoleCommand(TEXT("quit"));});
    Toolbar=SNew(SVerticalBox)
        +SVerticalBox::Slot().AutoHeight()[Bar]
        +SVerticalBox::Slot().AutoHeight().Padding(8)[SNew(STextBlock).Text_Lambda([this]{
            const TCHAR* Status=FPlatformTime::Seconds()<BuilderMessageUntil?TEXT("No one is building right now."):*Caption;
            FString Source,Summary;
            if(InspectedSite) {
                Summary=SiteSummary();
                if(const FString Activity=FirmSummary();!Activity.IsEmpty()) Summary+=TEXT("\n")+Activity;
                Status=*Summary;
            } else if(FPlatformTime::Seconds()<SiteNoticeUntil)
                Status=TEXT("No building nearby. Move closer to a site.");
            if(EntranceId) {
                Source=FString::Printf(TEXT(" | Entrance %llu"),EntranceId);
                Status=ThresholdView?TEXT("Q/E turn | wheel tilt | I step outside | V overhead"):
                    TEXT("Q/E turn | wheel distance | I look inside | V overhead");
            } else if(FPlatformTime::Seconds()<EntranceNoticeUntil) Status=TEXT("No standing entrance nearby. Move closer to a building.");
            if(FollowId) {
                if(const FWalker* P=People.FindByPredicate([this](const FWalker& W){ return W.Id==FollowId; })) {
                    Source=FString::Printf(TEXT(" | Resident %llu | %s"),P->Id,
                        P->BlockUntilMinute?TEXT("Household schedule"):TEXT("Individual activity"));
                    if(PortraitView) Status=TEXT("Q/E orbit | wheel distance | P return | Tab panels");
                    else Source+=TEXT(" | P close-up");
                    if(P->WorkBuilding) Source+=FString::Printf(TEXT(" | Site %llu"),P->WorkBuilding);
                    if(P->AwayFromSite()) Source+=FString::Printf(TEXT(" (%.1f m away)"),P->SiteDistanceM);
                }
            }
            return FText::FromString(FString::Printf(TEXT("The Civilization Engine | %d people | %02d:%02d | %s %gx%s\n%s"),People.Num(),int32(Minute/60)%24,int32(Minute)%60,Paused?TEXT("Paused"):TEXT("Running"),Speed/BaseSpeed,*Source,Status));
        })];
    TSharedRef<SOverlay> Overlay=SNew(SOverlay);
    if(Panels.IsValid()) Overlay->AddSlot()[Panels.ToSharedRef()];
    Overlay->AddSlot().VAlign(VAlign_Top)[SNew(SBorder)
        .BorderImage(FCoreStyle::Get().GetBrush(TEXT("WhiteBrush")))
        .BorderBackgroundColor(FLinearColor(.015f,.02f,.025f,.9f)).Padding(0)[Toolbar.ToSharedRef()]];
    Hud=CreateWidget<UObserverHud>(PC);
    Hud->Content=Overlay; Hud->AddToViewport();
}
void AObserverScene::EndPlay(const EEndPlayReason::Type Reason) {
    if(CheckingReply.IsValid()) CheckingReply.Wait();
    if(Hud) { Hud->RemoveFromParent(); Hud->Content.Reset(); Hud=nullptr; }
    Toolbar.Reset();
    Browser.Reset(); Panels.Reset(); Session.Stop(); Super::EndPlay(Reason);
}
void AObserverScene::NewWorld() {
    if (Preset.IsEmpty()) return;
    flatbuffers::FlatBufferBuilder B; FTCHARToUTF8 P(*Preset);
    int32 Seed=12,Band=32;
    FParse::Value(FCommandLine::Get(),TEXT("TCESeed="),Seed);
    FParse::Value(FCommandLine::Get(),TEXT("TCEBand="),Band);
    auto Body = w::CreateNewWorldDirect(B, FMath::Max(0,Seed), P.Get(), 512, "Living valley", FMath::Clamp(Band,1,125));
    B.Finish(w::CreateCommand(B,w::CommandBody::NewWorld,Body.Union())); Session.Send(B);
}
void AObserverScene::Clock(bool Pause,float Rate) {
    flatbuffers::FlatBufferBuilder B; auto Body=w::CreateSetClock(B,Pause,FMath::Max(1.f,Rate*BaseSpeed));
    B.Finish(w::CreateCommand(B,w::CommandBody::SetClock,Body.Union())); Session.Send(B);
}
void AObserverScene::QueryBuildings() {
    flatbuffers::FlatBufferBuilder Builder;
    auto Body=w::CreateGetBuildings(Builder);
    Builder.Finish(w::CreateQuery(Builder,w::QueryBody::GetBuildings,Body.Union()));
    BuildingQueryPending=Session.Send(Builder,true);
    if(BuildingQueryPending) BuildingCorrelation=Session.LastCorrelation();
    if(!BuildingQueryPending) BuildingRev=MAX_uint64; // Retry with the next kernel frame.
}
void AObserverScene::QueryTerrain() {
    QueryRaster(w::RasterLayer::Elevation);
}
void AObserverScene::QueryRaster(w::RasterLayer Layer) {
    flatbuffers::FlatBufferBuilder B;
    auto Body=w::CreateGetRaster(B,Layer,RasterLevel,0,0,RasterWidth,RasterHeight);
    B.Finish(w::CreateQuery(B,w::QueryBody::GetRaster,Body.Union())); Session.Send(B,true);
}
void AObserverScene::ReadSnapshot() {
    CSV_SCOPED_TIMING_STAT_GLOBAL(TCESnapshot);
    double WaitingSince=BuildingWaitStart;
    BuildingWaitStart=0;
    cw::Frame F; auto* S=ReadKernelFrame<w::Snapshot>(SnapshotBytes,F); if(!S) return;
    Session.Epoch=F.header.meta.epoch;
    if(S->last_error() && S->last_error()->size()) Caption=UTF8_TO_TCHAR(S->last_error()->c_str());
    if(!S->world()) return;
    auto* World=S->world();
    FString Id=UTF8_TO_TCHAR(World->world_id()->c_str());
    if(CurrentEpoch!=Session.Epoch || Id!=WorldId) {
        CurrentEpoch=Session.Epoch; WorldId=Id; MapWidth=World->width(); MapHeight=World->height(); MapCell=World->cell_size_m();
        RasterLevel=0; RasterWidth=MapWidth; RasterHeight=MapHeight;
        while(int64(RasterWidth)*RasterHeight>1024*1024) {++RasterLevel;RasterWidth=(RasterWidth+1)/2;RasterHeight=(RasterHeight+1)/2;}
        SeaLevel=World->sea_level_m(); WaterClasses.Reset(); Woodland.Reset(); LakeIds.Reset(); LakeLevels.Reset(); RiverReaches.Reset(); HydroDay=-1;
        RiverbedMask=nullptr; BankMask=nullptr; BankDirty=true;
        if(auto* GroundMaterial=WeatherMaterials.FindRef(TEXT("Ground")).Get()) GroundMaterial->SetScalarParameterValue(TEXT("RiverMaskReady"),0);
        for(auto* Trees:WoodlandPools()) Trees->ClearInstances();
        SupportsWildStocks=F.header.meta.schema.minor>=113;
        SupportsActions=F.header.meta.schema.minor>=115;
        StockQuarter=-1; StockMinute=-1; StockSideM=0; StockDirty=true;
        ThatchDensity.Reset(); ThatchingGrass->ClearInstances();
        PoleDensity.Reset(); DeadwoodDensity.Reset(); FallenWood->ClearInstances(); StandingStems->ClearInstances(); LeafyStems->ClearInstances();
        for(auto* Cover:GroundCoverPools()) Cover->ClearInstances();
        FieldSurfaces->ClearAllMeshSections(); FieldGroundTriangles=0; FieldGroundDirty=true;
        for(auto* Crop:{Crops.Get(),CropSeedlings.Get(),CropLeafy.Get(),CropStubble.Get()}) Crop->ClearInstances();
        PlantedPlots.Reset(); HeadedPlot.Reset(); HarvestField.Reset(); FieldPresentations.Reset(); FieldById.Reset(); PresentedFieldRev.Reset(); Water->ClearAllMeshSections();
        ChannelBatches.Reset();
        BuildingPlots.Reset(); RoutePlots.Reset(); FieldPlots.Reset(); EarthworkPlots.Reset(); FoliageDirty=true; FieldRev=MAX_uint64;
        WoodlandRoots.Reset(); CoverPlots.Reset(); PlotFoliageDirty=false; CoverWindow=FBox2D(ForceInit);
        CoverMask=nullptr; CoverPixels.Reset();
        EarthworkMask=nullptr; EarthworkPixels.Reset(); SoilDisturbance.Reset();
        PresentedEarthworksRev=MAX_uint64; EarthworkMaskDirty=true;
        CarryQueryCursor=0; LastCarryQuery=0;
        PathsRev=MAX_uint64; PresentedPathsRev=MAX_uint64; TrailMaskRev=MAX_uint64;
        TrailSegments.Reset(); TrailCells.Reset(); TrailPixels.Reset(); TrailMask=nullptr; TrailsDirty=false;
        WornTiles.Reset(); WearPixels.Reset(); WearMask=nullptr;
        WearTileSide=WearColumns=WearSide=0;
        if(auto* GroundMaterial=WeatherMaterials.FindRef(TEXT("Ground")).Get()) {
            GroundMaterial->SetScalarParameterValue(TEXT("TrailMaskReady"),0);
            GroundMaterial->SetScalarParameterValue(TEXT("BankReady"),0);
            GroundMaterial->SetScalarParameterValue(TEXT("CoverMaskReady"),0);
            GroundMaterial->SetScalarParameterValue(TEXT("EarthworkMaskReady"),0);
        }
        PackedElevation.Reset(); PackedHits=Decodes=0;
        Heights.Reset(); People.Reset(); Trips.Reset(); Carried.Reset(); HouseholdFuel.Reset(); LastPositions.Reset(); LastFacing.Reset(); SelectedId=0; Terrain->ClearAllMeshSections();
        LargestTripQuery=TripQueries=TripSendFailures=0;
        PreviousPlaces.Reset();
        FieldPlaces.Reset(); HarvestPlaces.Reset(); PlotPlaces.Reset();
        HarvestSamples=HarvestTravelling=HarvestWorkers=0;
        HarvestGap=HaulGap=MAX_dbl;
        ProbeHarvest=FParse::Param(FCommandLine::Get(),TEXT("TCEHarvestSpacing"));
        FieldArrivals.Reset(); YardWalks.Reset(); IndoorBuilders.Reset(); WaitingPlaces.Reset(); LastWalkers.Reset(); ArrivalSamples.Reset(); LastCrowdMinute=-1.;
        RigHistory.Owners.Reset();
        RigHistory.Deforms.Reset();
        HairWind=FVector::ZeroVector;
        ShortWalks.Reset(); PendingWalkLoads.Reset(); CrossingSamples.Reset(); PriorMinute=-1;
        ProbeCrossings=FParse::Param(FCommandLine::Get(),TEXT("TCEProbeCrossings"));
#if !UE_BUILD_SHIPPING
        StallAtDoor=ProbeCrossings && FParse::Param(FCommandLine::Get(),TEXT("TCEStallAtDoor"));
#endif
        RiseSamples.Reset();
        ProbeRise=FParse::Param(FCommandLine::Get(),TEXT("TCEProbeRise"));
        for(auto& Tile:TerrainTiles) Tile->DestroyComponent();
        TerrainTiles.Reset(); TerrainGrids.Reset(); TerrainSteps.Reset(); TerrainCollision.Reset();
        NearGrades.Reset(); PlotGrades.Reset(); GradesDirty=false;
        ResetBuildings();
        FirmSample={}; FirmsRev=0; CraftTrace={};
        BuildingRev=MAX_uint64; GroundRev=MAX_uint64; FollowId=0;
        PortraitView=false; PortraitTarget=0;
        WaitingSince=0;
        PairedFrames=UnpairedFrames=0;
        BuildingCorrelation=0;
        SiteReplies=SiteAssemblies=SiteSkipped=SiteWaitTimeouts=SiteOvertaken=0;
        StrokeTrace={}; WallTrace={}; FollowView={}; ManualOrbitId=0;
        GestureUpdate=0;
        FaceSeconds=0.;
        FocusedWorld=false; BuilderMessageUntil=0;
        Focus=FVector(MapWidth*MapCell*50,MapHeight*MapCell*50,0); QueryTerrain();
        for(auto Layer:{w::RasterLayer::Water,w::RasterLayer::LakeId,w::RasterLayer::Woodland}) QueryRaster(Layer);
    }
    // Replies and snapshots travel separately. A revision change used to
    // draw people at site centres for one frame between two identical walls.
    // Present the last coherent frame while the matching geometry is in
    // flight. Coalesce newer snapshots without restarting the deadline.
    const uint64 Wanted=S->buildings_rev();
    if(WaitingSince || (BuildingRev!=MAX_uint64 && WorkSiteRev==BuildingRev && Wanted!=BuildingRev)) {
        const double Now=FPlatformTime::Seconds();
        if(Wanted==WorkSiteRev) {
            BuildingRev=Wanted;
            ++PairedFrames;
        } else if(WorkSiteRev==BuildingRev && (!WaitingSince || Now-WaitingSince<.1)) {
            if(!WaitingSince || RequestedRevision!=Wanted) {
                RequestedRevision=Wanted;
                QueryBuildings();
            }
            if(BuildingQueryPending) {
                BuildingWaitStart=WaitingSince?WaitingSince:Now;
                return;
            }
        } else {
            ++UnpairedFrames;
            if(WaitingSince && Now-WaitingSince>=.1) {
                ++SiteWaitTimeouts;
                if(DemoTarget) UE_LOG(LogTemp,Display,TEXT("TCE_SITE_TIMEOUT live=%d ms=%.2f pending=%d"),
                    int32(DemoStarted>0),1000.*(Now-WaitingSince),int32(BuildingQueryPending));
            }
            else ++SiteOvertaken;
            // Do not repeat an in-flight request. On timeout the existing
            // revision guards suppress all contacts until the reply arrives.
            if(RequestedRevision==Wanted && BuildingQueryPending) BuildingRev=Wanted;
        }
    }
    FirmsRev=S->firms_rev();
    if(S->clock()) {
        auto* C=S->clock(); Minute=C->minute(); Paused=C->paused(); Speed=C->speed();
        if(const auto* SunTrack=C->sun()) SolarDay=FObserverSolarDay{SunTrack->latitude_deg(),SunTrack->declination_deg(),SunTrack->sunrise_minute(),SunTrack->sunset_minute()};
        else SolarDay.Reset();
        Still=Paused || C->mode()==w::ClockMode::Accelerated; Received=FPlatformTime::Seconds();
        UpdateWeather(C);
        const int64 Day=FMath::FloorToInt64(Minute/1440);
        if(HydroDay!=Day) {
            HydroDay=Day;
            flatbuffers::FlatBufferBuilder B; auto Body=w::CreateGetHydrography(B,0);
            B.Finish(w::CreateQuery(B,w::QueryBody::GetHydrography,Body.Union())); Session.Send(B,true);
        }
    }
    CrowdPoseValid=false;
    ContactsDirty=true;
    People.Reset();
    std::vector<uint64> Needed;
    if(S->people()) for(auto* P:*S->people()) {
        if(!P->pos()) continue;
        const bool Working=P->action()==w::PersonAction::Farming && !P->asleep() && !P->trip() &&
            !P->block_until_minute() && P->work_field() && P->farm_operation()>w::FarmOperation::Unknown &&
            P->farm_operation()<=w::FarmOperation::Manure;
        People.Add({P->id(),P->trip(),P->trip_rev(),FVector2D(P->pos()->x(),P->pos()->y()),P->household(),
                    P->age_years(),P->asleep(),uint8(P->action()),P->sex()==w::Sex::Male,
                    P->block_until_minute(),P->work_building(),Working?P->work_field():0,Working?P->farm_operation():w::FarmOperation::Unknown});
        if(FlintGood!=INDEX_NONE && P->work_material()==FlintGood && P->action()==w::PersonAction::Making &&
           !P->asleep() && !P->trip() && !P->block_until_minute() && FMath::IsFinite(P->work_material_kg()))
            People.Last().FlintKg=FMath::Max(0.f,P->work_material_kg());
        if(Working && FParse::Param(FCommandLine::Get(),TEXT("TCEValidateCrowdActions")) && !DemoStarted)
            UE_LOG(LogTemp,Display,TEXT("TCE_FARM_STEP id=%llu field=%llu task=%s"),P->id(),P->work_field(),
                UTF8_TO_TCHAR(w::EnumNameFarmOperation(P->farm_operation())));
        if(P->trip() && (!Trips.Contains(P->trip()) || Trips[P->trip()].Rev!=P->trip_rev())) Needed.push_back(P->trip());
    }
    if(!FocusedWorld && People.Num()) {
        Focus=FVector(People[0].Pos.X*100,People[0].Pos.Y*100,0);
        FocusedWorld=true; ChooseInitialOrbit=true;
    }
    ObserveShortWalks();
    TSet<uint64> Active; for(const auto& P:People) if(P.Trip) Active.Add(P.Trip);
    for(auto It=Trips.CreateIterator();It;++It) if(!Active.Contains(It.Key())) It.RemoveCurrent();
    for(auto It=ShortWalks.CreateIterator();It;++It) if(!Active.Contains(It.Key())) It.RemoveCurrent();
    // civ-sim frames/people.rs rejects the entire request over this limit.
    // A frozen load may get only one snapshot. Submit every page here.
    constexpr size_t TripsPerQuery=256;
    for(size_t Start=0;Start<Needed.size();Start+=TripsPerQuery) {
        const size_t Count=FMath::Min(TripsPerQuery,Needed.size()-Start);
        flatbuffers::FlatBufferBuilder B;
        auto Body=w::CreateGetTrips(B,B.CreateVector(Needed.data()+Start,Count));
        B.Finish(w::CreateQuery(B,w::QueryBody::GetTrips,Body.Union()));
        LargestTripQuery=FMath::Max(LargestTripQuery,int32(Count));
        ++TripQueries;
        if(!Session.Send(B,true)) ++TripSendFailures;
    }
    if(BuildingRev!=S->buildings_rev()) {
        BuildingRev=S->buildings_rev();
        QueryBuildings();
    }
    if(GroundRev!=S->earthworks_rev()) {
        GroundRev=S->earthworks_rev(); if(Heights.Num()) QueryTerrain();
        flatbuffers::FlatBufferBuilder B; auto Body=w::CreateGetEarthworks(B);
        B.Finish(w::CreateQuery(B,w::QueryBody::GetEarthworks,Body.Union())); Session.Send(B,true);
    }
    if(PathsRev!=S->paths_rev()) {
        PathsRev=S->paths_rev(); flatbuffers::FlatBufferBuilder B; auto Body=w::CreateGetPaths(B);
        B.Finish(w::CreateQuery(B,w::QueryBody::GetPaths,Body.Union())); Session.Send(B,true);
    }
    if(FieldRev!=S->fields_rev()) {
        FieldRev=S->fields_rev(); flatbuffers::FlatBufferBuilder B; auto Body=w::CreateGetFields(B);
        B.Finish(w::CreateQuery(B,w::QueryBody::GetFields,Body.Union())); Session.Send(B,true);
    }
    if(S->task()) Caption=FString::Printf(TEXT("%s: %s %.0f%%"),UTF8_TO_TCHAR(S->task()->name()->c_str()),UTF8_TO_TCHAR(S->task()->stage()->c_str()),S->task()->fraction()*100);
    else if(!S->last_error() || !S->last_error()->size()) Caption=TEXT("WASD: move | wheel: zoom | F: follow | Tab: panels | Ctrl+S: save");
}
void AObserverScene::ReadReply(TArray<uint8>& Bytes,FBuildingReply* LatestBuildings) {
    cw::Frame F;
    if(cw::decode(Bytes.GetData(),Bytes.Num(),F)!=cw::Error::None) return;
    if(F.header.meta.kind==cw::FrameKind::Welcome) {
        auto* W=ReadKernelFrame<w::Welcome>(Bytes,F);
        GoodNames.Reset(); GoodShapes.Reset();
        FlintGood=INDEX_NONE;
        if(W && W->goods()) for(const auto* Good:*W->goods()) {
            if(Good->id() && Good->id()->str()=="core:good/toolstone") FlintGood=GoodNames.Num();
            const auto Id=Good->id()?Good->id()->str():std::string();
            GoodShapes.Add(Id=="core:good/firewood" || Id=="core:good/timber" ?
                ELoadShape::Wood:Id=="core:good/thatch"?ELoadShape::Thatch:ELoadShape::Wrapped);
            GoodNames.Add(Good->name()?UTF8_TO_TCHAR(Good->name()->c_str()):TEXT(""));
        }
        if(W && W->speed_1x()>0) BaseSpeed=W->speed_1x();
        if(W && W->presets()) for(auto* P:*W->presets()) if(P->is_default()) Preset=UTF8_TO_TCHAR(P->id()->c_str());
        return;
    }
    if(F.header.meta.kind==cw::FrameKind::Error) {
        if(F.header.meta.epoch==Session.Epoch && FirmSample.Pending && F.header.meta.correlation==FirmSample.Pending) {
            ReadFirmSample(F.header.meta.correlation,nullptr);
            return;
        }
        auto* E=ReadKernelFrame<w::ErrorInfo>(Bytes,F); if(E && E->message()) Caption=UTF8_TO_TCHAR(E->message()->c_str()); return;
    }
    if(F.header.meta.kind!=cw::FrameKind::Response || F.header.meta.epoch!=Session.Epoch) return;
    auto* R=ReadKernelFrame<w::Response>(Bytes,F); if(!R) return;
    ApplyResponse(Bytes,R,F.header.meta.correlation,LatestBuildings);
}

void AObserverScene::ApplyResponse(TArray<uint8>& Bytes,const w::Response* R,uint64 Correlation,FBuildingReply* LatestBuildings) {
    if(auto* Info=R->body_as_FirmInfo()) { ReadFirmSample(Correlation,Info); return; }
    ReadEnvironment(R);
    if(auto* Paths=R->body_as_Paths()) ReadTrails(Paths);
    if(auto* Works=R->body_as_Earthworks()) ReadEarthworks(Works);
    if(auto* Tile=R->body_as_RasterTile()) BuildTerrain(Tile);
    if(auto* Buildings=R->body_as_Buildings()) {
        ++SiteReplies;
        if(LatestBuildings) {
            // Each verified response is the full world, in delivery order.
            // Keep its storage alive until the end of this poll batch.
            if(LatestBuildings->Data) ++SiteSkipped;
            Swap(Bytes,LatestBuildings->Bytes);
            LatestBuildings->Data=Buildings;
        } else {
            BuildBuildings(Buildings);
            ++SiteAssemblies;
        }
        return;
    }
    if(auto* Person=R->body_as_PersonInfo()) {
        const int32 Good=Person->carry_good();
        const float Litres=Person->carry_water_l();
        // A mixed load has one visible envelope. Show its heavier part.
        const auto Shape=Litres>Person->carry_kg()?ELoadShape::Water:
            GoodShapes.IsValidIndex(Good)?GoodShapes[Good]:ELoadShape::Wrapped;
        const FResidentLoad Cargo{Person->carry_kg()+Litres,Litres,Good,Shape};
        // The kernel already places these sub-minute trips at the last
        // vertex. A late reply at the previous endpoint belongs to a
        // different leg, even when both belong to the same resident.
        if(const auto* Trip=PendingWalkLoads.Find(Person->id()); Trip && Person->pos()) {
            if(auto* Walk=ShortWalks.Find(*Trip); Walk && Walk->Resident==Person->id() &&
                Walk->To.Equals(FVector2D(Person->pos()->x(),Person->pos()->y()),.01))
                if(Walk->Load!=Cargo) {
                    Walk->Load=Cargo;
                    CrowdPoseValid=false;
                }
        }
        auto& Previous=Carried.FindOrAdd(Person->id());
        if(Previous!=Cargo && (Previous.Kg>.01f || Cargo.Kg>.01f)) CrowdPoseValid=false;
        Previous=Cargo;
        HouseholdFuel.Add(Person->household(),Person->household_fuel_days());
    }
    if(auto* Paths=R->body_as_Trips()) if(Paths->trips()) for(auto* Path:*Paths->trips()) {
        if(!Path->points() || !Path->minutes() || !Path->points()->size() || Path->points()->size()!=Path->minutes()->size()) continue;
        if(const auto* Known=Trips.Find(Path->id()); Known && Known->Rev>Path->rev()) continue;
        FWalkPath P; P.Depart=Path->depart_minute(); P.Rev=Path->rev();
        for(auto* Point:*Path->points()) { P.XY.Add(Point->x()); P.XY.Add(Point->y()); }
        for(float Time:*Path->minutes()) P.Minutes.Add(Time);
        // Cache cumulative distance once per received route, in step with its clock.
        P.Metres.Reserve(P.Minutes.Num());
        P.Metres.Add(0.);
        for(int32 I=2;I<P.XY.Num();I+=2) {
            const FVector2D Delta(double(P.XY[I])-P.XY[I-2],double(P.XY[I+1])-P.XY[I-1]);
            P.Metres.Add(P.Metres.Last()+Delta.Size());
        }
        if(ProbeFollow && FollowId && People.ContainsByPredicate([&](const FWalker& W){
            return W.Id==FollowId && W.Trip==Path->id();
        })) {
            UE_LOG(LogTemp,Display,TEXT("TCE_FOLLOW_ROUTE id=%llu trip=%llu rev=%u depart=%.3f points=%d duration=%.4f start=%.2f,%.2f end=%.2f,%.2f"),
                FollowId,uint64(Path->id()),unsigned(P.Rev),double(P.Depart),P.Minutes.Num(),P.Minutes.Last(),
                P.XY[0],P.XY[1],P.XY.Last(1),P.XY.Last());
        }
        if(auto* Walk=ShortWalks.Find(Path->id())) {
            const bool Match=!P.Rev && P.Minutes.Num()==2 && P.Minutes[0]==0 &&
                P.Minutes[1]>0 && P.Minutes[1]<1. && P.Depart+1.==Walk->Minute &&
                FVector2D(P.XY[0],P.XY[1]).Equals(Walk->From-Walk->StartOffset,.10) &&
                FVector2D(P.XY[2],P.XY[3]).Equals(Walk->To,.01);
            if(!Match || (!Walk->Ready && FPlatformTime::Seconds()-Walk->Seen>.12)) ShortWalks.Remove(Path->id());
            else {
                Walk->From=FVector2D(P.XY[0],P.XY[1])+Walk->StartOffset;
                if(!Walk->Ready) {
                    Walk->BeginTurn();
                    if(Walk->Outbound) MakeRoomOutside(*Walk,Path->id());
                }
                Walk->Ready=true;
                if(auto* Other=ShortWalks.Find(Walk->Partner); Other && Other->Ready && Other->Partner==Path->id()) {
                    Walk->Lead=Walk->Outbound?.25:-.25;
                    Other->Lead=-Walk->Lead;
                    Walk->BeginTurn();
                    Other->BeginTurn();
                    Walk->TurnShare=Other->TurnShare=FMath::Max(Walk->TurnShare,Other->TurnShare);
                }
            }
        }
        Trips.Add(Path->id(),MoveTemp(P));
        if(!OpenPlots.IsEmpty()) ContactsDirty=true;
        CrowdPoseValid=false;
    }
    if(auto* Saves=R->body_as_SaveList()) {
        bool Found=false;
        if(Saves->saves()) for(auto* Save:*Saves->saves()) if(Save->compatible() && Save->file()) {
            flatbuffers::FlatBufferBuilder B; auto Body=w::CreateLoadWorldDirect(B,Save->file()->c_str());
            B.Finish(w::CreateCommand(B,w::CommandBody::LoadWorld,Body.Union())); Session.Send(B); Found=true; break;
        }
        if(!Found) {
            Caption=TEXT("No compatible saved worlds are available.");
            if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoLoad"))) {
                UE_LOG(LogTemp,Error,TEXT("TCE_DEMO_LOAD_FAILED no compatible save"));
                FPlatformMisc::RequestExitWithStatus(false,1);
            }
        }
    }
}
float AObserverScene::Ground(float X,float Y) const {
    return SampleTerrainHeight(Heights,Width,Height,Cell,X,Y);
}
void AObserverScene::BuildTerrain(const w::RasterTile* Tile) {
    if(Tile->layer()!=w::RasterLayer::Elevation || !Tile->data()) return;
    int32 W=Tile->width(), H=Tile->height();
    if(W<2 || H<2 || W>4096 || H>4096) return;
    int32 Stride=Tile->format()==w::RasterFormat::F32 ? 4 : Tile->format()==w::RasterFormat::U16 ? 2 : 1;
    if(Tile->data()->size()!=uint64(W)*H*Stride) return;
    const float Spacing=MapCell*float(1<<Tile->level());
    const bool SameSize=Width==W && Height==H && Cell==Spacing && Heights.Num()==W*H;
    auto CheckPlacedHeights=[this]() {
        // Building geometry depends on terrain as well as the construction revision. Check
        // against the *placed* height so a series of small earthworks can accumulate.
        if(!BuildingQueryPending && BuildingGroundSamples.ContainsByPredicate([this](const FVector3f& Sample) {
            return FMath::Abs(FoundationGround(Sample.X,Sample.Y)-Sample.Z)>.001f;
        })) QueryBuildings();
    };
    // Live world elevation is U16. Compare the complete encoded surface
    // before allocating and expanding a million floats for a repeated reply.
    const bool Reuse=!FParse::Param(FCommandLine::Get(),TEXT("TCEFullFieldRefresh"));
    const int32 N=Stride*W*H;
    if(Reuse && Stride==2) {
        if(SameSize && PackedElevation.Num()==N && PackedScale==Tile->scale() && PackedOffset==Tile->offset() &&
           FMemory::Memcmp(PackedElevation.GetData(),Tile->data()->data(),N)==0) {
            CheckPlacedHeights();
            ++PackedHits;
            LastChangedTiles=0;
            UE_LOG(LogTemp,Display,TEXT("TCE_TERRAIN_REUSED samples=%d packed=1"),Heights.Num());
            return;
        }
        PackedElevation.SetNumUninitialized(N);
        FMemory::Memcpy(PackedElevation.GetData(),Tile->data()->data(),N);
        PackedScale=Tile->scale();
        PackedOffset=Tile->offset();
    } else PackedElevation.Reset();
    ++Decodes;
    TArray<float> Previous=MoveTemp(Heights);
    Width=W; Height=H; Cell=Spacing; Heights.SetNum(W*H);
    for(int32 I=0;I<W*H;++I) {
        float V=0; const uint8* P=Tile->data()->data()+I*Stride;
        if(Stride==4) FMemory::Memcpy(&V,P,4); else if(Stride==2) V=P[0]+256*P[1]; else V=P[0];
        Heights[I]=V*Tile->scale()+Tile->offset();
    }
    CheckPlacedHeights();
    // Building progress on a platform also advances earthworks_rev. Only reuse
    // the surface for bit-identical samples. The camera has its own LOD path.
    if(SameSize && Reuse &&
        FMemory::Memcmp(Previous.GetData(),Heights.GetData(),Heights.Num()*sizeof(float))==0) {
        LastChangedTiles=0;
        UE_LOG(LogTemp,Display,TEXT("TCE_TERRAIN_REUSED samples=%d"),Heights.Num());
        return;
    }
    UpdateTerrainTiles(Previous,!SameSize);
    Surface->Initialize(Heights,Width,Height,Cell); FoliageDirty=true;
    PlantedPlots.Reset();
    FieldGroundDirty=true;
    bool WetChanged=!SameSize;
    if(!WetChanged && WaterClasses.Num()==Heights.Num()) for(int32 I=0;I<Heights.Num();++I)
        if(WaterClasses[I] && FMath::Abs(Previous[I]-Heights[I])>.005f) {WetChanged=true;break;}
    if(WetChanged) BuildWater();
}

void AObserverScene::UpdateTerrainTiles(const TArray<float>& Previous,bool Force) {
    RefreshGrades();
    const double Started=FPlatformTime::Seconds(); LastChangedTiles=0;
    const int32 W=Width,H=Height;
    int32 Section=0;
    for(int32 Y0=0;Y0<H-1;Y0+=64) for(int32 X0=0;X0<W-1;X0+=64) {
        const int32 X1=FMath::Min(X0+64,W-1),Y1=FMath::Min(Y0+64,H-1);
        FBox2D Box(FVector2D(X0==0?0:(X0+.5)*Cell,Y0==0?0:(Y0+.5)*Cell),
                   FVector2D(X1==W-1?W*Cell:(X1+.5)*Cell,Y1==H-1?H*Cell:(Y1+.5)*Cell));
        const double Distance=FVector2D::Distance(Box.GetCenter(),FVector2D(Focus.X/100,Focus.Y/100));
        const int32 Step=Distance<500?1:Distance<1500?2:4;
        const bool Collision=Box.ComputeSquaredDistanceToPoint(FVector2D(Focus.X/100,Focus.Y/100))<10000;
        while(TerrainTiles.Num()<=Section) {
            auto* Mesh=NewObject<UProceduralMeshComponent>(this);
            Mesh->SetupAttachment(RootComponent); Mesh->bUseAsyncCooking=true; Mesh->SetCastShadow(false);
            Mesh->ComponentTags.Add(TEXT("TCE_Terrain")); Mesh->RegisterComponent();
            TerrainTiles.Add(Mesh); TerrainGrids.AddDefaulted(); TerrainSteps.Add(0); TerrainCollision.Add(false);
        }
        bool Changed=Force || TerrainSteps[Section]!=Step || TerrainCollision[Section]!=Collision;
        if(!Changed && Previous.Num()==Heights.Num()) for(int32 Y=FMath::Max(0,Y0-1);Y<=FMath::Min(H-1,Y1+1) && !Changed;++Y)
            for(int32 X=FMath::Max(0,X0-1);X<=FMath::Min(W-1,X1+1);++X)
                if(FMath::Abs(Previous[Y*W+X]-Heights[Y*W+X])>.005f) {Changed=true;break;}
        if(!Changed) { ++Section; continue; }
        ++LastChangedTiles;
        // Interior vertices are samples, not cell corners. Add clamped border
        // vertices so the rendered surface still covers the full kernel map.
        auto Axis=[&](int32 First,int32 Last,int32 Count) {
            TArray<float> Points;
            if(First==0) Points.Add(0);
            for(int32 I=First;I<Last;I+=Step) Points.Add((I+.5f)*Cell);
            Points.Add((Last+.5f)*Cell);
            if(Last==Count-1) Points.Add(Count*Cell);
            return Points;
        };
        auto& Grid=TerrainGrids[Section];
        Grid.X=Axis(X0,X1,W); Grid.Y=Axis(Y0,Y1,H);
        RefineGradeAxes(Grid,Box);
        const auto& XS=Grid.X; const auto& YS=Grid.Y;
        const int32 NX=XS.Num(),NY=YS.Num();
        const bool Fitted=NearGrades.ContainsByPredicate([&](const FPlotGrade& G){return Box.Intersect(G.Rect.ExpandBy(2.*Cell));});
        TArray<FVector> V,N; TArray<int32> Indices; TArray<FVector2D> UV; TArray<FLinearColor> Colors; TArray<FProcMeshTangent> Tangents;
        for(int32 Y=0;Y<NY;++Y) for(int32 X=0;X<NX;++X) {
            const float PX=XS[X],PY=YS[Y];
            const int32 GX=FMath::Clamp(FMath::FloorToInt(PX/Cell),0,W-1),GY=FMath::Clamp(FMath::FloorToInt(PY/Cell),0,H-1);
            const auto Sample=[this,Fitted](float A,float B){return Fitted?FoundationGround(A,B):Ground(A,B);};
            V.Add(FVector(PX*100,PY*100,Sample(PX,PY)*100));
            const float Span=Fitted?.5f:Cell;
            const float DX=Sample(PX+Span,PY)-Sample(PX-Span,PY);
            const float DY=Sample(PX,PY+Span)-Sample(PX,PY-Span);
            N.Add(FVector(-DX,-DY,2*Span).GetSafeNormal()); UV.Add(FVector2D(PX/Cell*.1,PY/Cell*.1));
            // Baseline habitat selects ground litter; field surfaces overlay actual clearing.
            Colors.Add(FLinearColor(Woodland.Num()==Heights.Num()?Woodland[GY*W+GX]/255.f:0.f,0,0));
        }
        for(int32 Y=0;Y<NY-1;++Y) for(int32 X=0;X<NX-1;++X) { int32 A=Y*NX+X; Indices.Append({A,A+NX,A+1,A+1,A+NX,A+NX+1}); }
        // Vertical skirts cover the small height differences at neighboring CPU LOD edges.
        auto Skirt=[&](int32 A,int32 B) {
            int32 Start=V.Num();
            const FVector NA=N[A],NB=N[B]; const FVector2D UA=UV[A],UB=UV[B]; const FLinearColor CA=Colors[A],CB=Colors[B];
            V.Add(V[A]-FVector(0,0,Cell*Step*100)); V.Add(V[B]-FVector(0,0,Cell*Step*100));
            N.Add(NA); N.Add(NB); UV.Add(UA); UV.Add(UB); Colors.Add(CA); Colors.Add(CB);
            Indices.Append({A,Start,B,B,Start,Start+1});
        };
        for(int32 X=0;X<NX-1;++X) {Skirt(X,X+1);Skirt((NY-1)*NX+X,(NY-1)*NX+X+1);}
        for(int32 Y=0;Y<NY-1;++Y) {Skirt(Y*NX,(Y+1)*NX);Skirt(Y*NX+NX-1,(Y+1)*NX+NX-1);}
        auto* Mesh=TerrainTiles[Section].Get();
        Mesh->SetCollisionEnabled(Collision?ECollisionEnabled::QueryOnly:ECollisionEnabled::NoCollision);
        Mesh->SetCollisionResponseToAllChannels(ECR_Block);
        Mesh->CreateMeshSection_LinearColor(0,V,Indices,N,UV,Colors,Tangents,Collision);
        Mesh->SetMaterial(0,Terrain->GetMaterial(0));
        TerrainSteps[Section]=Step; TerrainCollision[Section]=Collision; ++Section;
    }
    LastTerrainBuildMs=(FPlatformTime::Seconds()-Started)*1000; TerrainLodFocus=Focus;
    FoliageDirty |= LastChangedTiles>0;
    if(LastChangedTiles>0) {CrowdPoseValid=false; ContactsDirty=true;}
    if(LastChangedTiles>0) PlantedPlots.Reset();
    FieldGroundDirty |= LastChangedTiles>0;
    DigTerrainDirty |= LastChangedTiles>0;
    ChannelFitDirty |= LastChangedTiles>0;
    InteriorDirty |= OpenRoof!=INDEX_NONE && LastChangedTiles>0;
    if(LastChangedTiles) UE_LOG(LogTemp,Display,TEXT("TCE_TERRAIN_UPDATE tiles=%d changed=%d ms=%.3f"),Section,LastChangedTiles,LastTerrainBuildMs);
}
// The worker owns one complete wire packet. No session, scene, or Unreal
// objects here. An offset survives moving the verified storage through a future.
AObserverScene::FCheckedReply AObserverScene::CheckResponse(TArray<uint8>&& Owned) {
    FCheckedReply Result;
    Result.Bytes=MoveTemp(Owned);
    cw::Frame Frame;
    const double Start=FPlatformTime::Seconds();
    if(const auto* R=ReadKernelFrame<w::Response>(Result.Bytes,Frame);
        R && Frame.header.meta.kind==cw::FrameKind::Response) {
        Result.Epoch=Frame.header.meta.epoch;
        Result.Correlation=Frame.header.meta.correlation;
        Result.Offset=int32(reinterpret_cast<const uint8*>(R)-Result.Bytes.GetData());
    }
    Result.VerifyMs=1000.*(FPlatformTime::Seconds()-Start);
    return Result;
}

void AObserverScene::PollReplies(FBuildingReply& Latest) {
    int32 Taken=0;
    // Preserve FIFO delivery and the per-tick cap. Keep drawing while a
    // packet is in flight. Snapshot processing may have switched worlds.
    if(CheckingReply.IsValid()) {
        if(!CheckingReply.IsReady()) return;
        FCheckedReply Ready=CheckingReply.Consume();
        ++Taken;
        if(Ready.Offset==INDEX_NONE) {
            UE_LOG(LogTemp,Warning,TEXT("TCE_SITE_VERIFY rejected invalid response"));
        } else if(Ready.Epoch==Session.Epoch) {
            const auto* R=reinterpret_cast<const w::Response*>(Ready.Bytes.GetData()+Ready.Offset);
            if(DemoTarget) UE_LOG(LogTemp,Display,TEXT("TCE_SITE_VERIFY bytes=%d epoch=%u correlation=%llu buildings=%d ms=%.3f"),
                Ready.Bytes.Num(),Ready.Epoch,Ready.Correlation,int32(R->body_as_Buildings()!=nullptr),Ready.VerifyMs);
            ApplyResponse(Ready.Bytes,R,Ready.Correlation,&Latest);
        }
    }
    for(;Taken<64 && Session.Poll(ReplyBytes);++Taken) {
        // Only schedule large refreshes. A header is a scheduling hint,
        // never authority to consume the payload. Keep bootstrap and
        // coalescing within a batch on their existing synchronous path.
        cw::FrameHeader Header;
        if(!Latest.Data && SiteAssemblies && BuildingCorrelation && ReplyBytes.Num()>=1024*1024 &&
            cw::decode_header(ReplyBytes.GetData(),ReplyBytes.Num(),Header)==cw::Error::None &&
            Header.meta.kind==cw::FrameKind::Response && Header.meta.epoch==Session.Epoch &&
            Header.meta.correlation==BuildingCorrelation) {
            CheckingReply=Async(EAsyncExecution::ThreadPool,[Owned=MoveTemp(ReplyBytes)]() mutable {
                return CheckResponse(MoveTemp(Owned));
            });
            break;
        }
        ReadReply(ReplyBytes,&Latest);
    }
}

void AObserverScene::Tick(float Delta) {
    CSV_SCOPED_TIMING_STAT_GLOBAL(TCEObserver);
    Super::Tick(Delta);
    if(PanelStartupDeadline && ShowPanels && Browser.IsValid() && FPlatformTime::Seconds()>=PanelStartupDeadline) {
        // Recover a blank startup just once. Never reload a mounted inspector
        // or resend a simulation command. OnLoadCompleted restores the pick.
        if(!RetriedPanelStartup) {
            RetriedPanelStartup=true;
            PanelStartupDeadline=FPlatformTime::Seconds()+10.;
            UE_LOG(LogTemp,Warning,TEXT("TCE_PANEL_RETRY no startup acknowledgement"));
            Browser->LoadURL(Session.PanelUrl);
        } else {
            PanelStartupDeadline=0;
            UE_LOG(LogTemp,Error,TEXT("TCE_PANEL_ERROR inspector did not start after retry"));
        }
    }
    const bool Trace=FParse::Param(FCommandLine::Get(),TEXT("TCEProbeTrace"));
    if(Trace) UE_LOG(LogTemp,Display,TEXT("TCE_TRACE tick start"));
    FBuildingReply Latest;
    {
        CSV_SCOPED_TIMING_STAT_GLOBAL(TCEReplies);
        PollReplies(Latest);
    }
    if(Latest.Data) {
        BuildBuildings(Latest.Data);
        ++SiteAssemblies;
    }
    if(Trace) UE_LOG(LogTemp,Display,TEXT("TCE_TRACE polled"));
    if(Session.Snapshot(SnapshotBytes) || BuildingWaitStart) ReadSnapshot();
    if(ContactsDirty) {
        CSV_SCOPED_TIMING_STAT_GLOBAL(TCEContacts);
        ResolveWorkContacts();
        ResolvePlotPlaces();
    }
    if(Trace) UE_LOG(LogTemp,Display,TEXT("TCE_TRACE snapshot read"));
    if(FParse::Param(FCommandLine::Get(),TEXT("TCESpike"))) TickTerrainProbe(Delta);
    if(FParse::Param(FCommandLine::Get(),TEXT("TCESmoke"))) TickSessionProbe();
    if(FParse::Param(FCommandLine::Get(),TEXT("TCEM3"))) TickBuildingProbe(Delta);
    if(Trace) UE_LOG(LogTemp,Display,TEXT("TCE_TRACE probe done"));
    bool CheckSunThisFrame=false;
    int32 PortraitFrame=INDEX_NONE;
    if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemo"))) {
        if(!SmokeRequested && !Preset.IsEmpty()) {
            SmokeRequested=true;
            if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoLoad"))) {
                flatbuffers::FlatBufferBuilder B; auto Body=w::CreateListSaves(B);
                B.Finish(w::CreateQuery(B,w::QueryBody::ListSaves,Body.Union())); Session.Send(B,true);
                UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_SOURCE saved_world"));
            } else NewWorld();
        }
        if(Heights.Num() && People.Num() && !DemoAdvanceRequested) {
            DemoAdvanceRequested=true;
            int32 Days=90,Hour=21;
            FParse::Value(FCommandLine::Get(),TEXT("TCEDemoDays="),Days);
            FParse::Value(FCommandLine::Get(),TEXT("TCEDemoHour="),Hour);
            Days=FMath::Clamp(Days,1,365);Hour=FMath::Clamp(Hour,0,23);
            DemoTarget=(int64(Minute)/1440+Days)*1440+Hour*60;
            FParse::Value(FCommandLine::Get(),TEXT("TCEDemoUntil="),DemoTarget);
            if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoSnapshot"))) {
                DemoTarget=int64(Minute); Clock(true,1);
            } else {
                // A saved Max clock can only publish at midnight. Request detailed
                // speed before crossing midnight to observe the next day's hour.
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoDetailedAdvance"))) Clock(true,1);
                flatbuffers::FlatBufferBuilder B; auto Body=w::CreateRunUntil(B,DemoTarget);
                B.Finish(w::CreateCommand(B,w::CommandBody::RunUntil,Body.Union())); Session.Send(B);
            }
        }
        // RunUntil can finish a frame before the field reply. Choose a crop at the
        // paused snapshot's revision, otherwise the focused harvest may already be over.
        const bool FieldsReady=!FParse::Param(FCommandLine::Get(),TEXT("TCEDemoFields")) ||
            (PresentedFieldRev.IsSet() && PresentedFieldRev.GetValue()==FieldRev);
        if(DemoTarget && Minute>=DemoTarget && (Paused || DemoStarted>0) && ((!BuildingQueryPending && FieldsReady) || DemoStarted>0)) {
            if(DemoStarted==0) {
                UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_START target=%lld minute=%.0f"),DemoTarget,Minute);
                DemoStarted=FPlatformTime::Seconds(); FollowId=People.Num()?People[0].Id:0; Zoom=3500;
                FParse::Value(FCommandLine::Get(),TEXT("TCEDemoPerson="),FollowId);
                PortraitView=FParse::Param(FCommandLine::Get(),TEXT("TCECloseFace"));
                // A workshop cutaway keeps its site camera. The inspector
                // should describe the traced maker, even with fixed XY.
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEInspectSite")))
                    FParse::Value(FCommandLine::Get(),TEXT("TCECraftTrace="),CraftTrace.Id);
                SelectPersonInPanels(CraftTrace.Id?CraftTrace.Id:FollowId);
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoOverview")) && BuildingPlots.Num()) {
                    // A close construction view needs a real plot, not the empty midpoint of dispersed homes.
                    FVector2D Centre=BuildingPlots[0].GetCenter();
                    FollowId=0;Focus=FVector(Centre.X*100,Centre.Y*100,0);
                }
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoFields"))) {
                    FString Desired=TEXT("Any"); FParse::Value(FCommandLine::Get(),TEXT("TCEDemoCropStage="),Desired);
                    bool Found=false;
                    const bool Harvest=FParse::Param(FCommandLine::Get(),TEXT("TCEHarvest"));
                    for(const auto& Field:FieldPresentations) {
                        if(Harvest && (Field.Stage!=uint8(w::FieldStage::Sown) || !Field.Ripe ||
                            Field.Progress<=0 || Field.StandingFromX()>=Field.Bounds.Max.X)) continue;
                        const bool Sown=Field.Stage==uint8(w::FieldStage::Sown);
                        const bool Cut=Field.Stage==uint8(w::FieldStage::Reaped) || (Sown && Field.Ripe && Field.Progress*Field.Bounds.GetSize().X>1.);
                        if(!Sown && !Cut) continue;
                        if(Desired==TEXT("seedlings") && (!Sown || Field.Growth>=.25f)) continue;
                        if(Desired==TEXT("leafy") && (!Sown || Field.Growth<.25f || Field.Growth>=.70f)) continue;
                        if(Desired==TEXT("headed") && (!Sown || Field.Growth<.70f)) continue;
                        if(Desired==TEXT("stubble") && !Cut) continue;
                        FVector2D Centre=Field.Bounds.GetCenter();
                        if(Desired==TEXT("stubble") && Sown) Centre.X=FMath::Lerp(Field.Bounds.Min.X,Field.Bounds.Max.X,double(Field.Progress)*.5);
                        if(Harvest) {
                            HarvestField=Field.Id;
                            Centre.X=Field.StandingFromX();
                        }
                        FollowId=0;Focus=FVector(Centre.X*100,Centre.Y*100,0);Zoom=4500;Found=true;
                        UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_CROP_FOCUS id=%llu stage=%d growth=%.3f ripe=%d work=%.3f field_rev=%llu snapshot_rev=%llu"),Field.Id,Field.Stage,Field.Growth,Field.Ripe,Field.Progress,PresentedFieldRev.GetValue(),FieldRev);
                        break;
                    }
                    if(!Found) UE_LOG(LogTemp,Warning,TEXT("TCE_DEMO_CROP_FOCUS_MISSING requested=%s"),*Desired);
                }
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoRiver"))) {
                    double Best=MAX_dbl; bool Found=false;
                    FVector BestPoint=Focus; float Current=0,ChannelWidth=0;
                    for(const auto& River:RiverReaches) {
                        if(River.Stage<=0 || !FMath::IsFinite(River.Velocity) || River.Velocity<=0) continue;
                        for(const auto& Point:River.Points) {
                            // Inspect the channel interior, not a clipped map outlet.
                            if(Point.X<64 || Point.Y<64 || Point.X>MapWidth*MapCell-64 || Point.Y>MapHeight*MapCell-64) continue;
                            const FVector WorldPoint(Point.X*100,Point.Y*100,0);
                            const double Distance=FVector::DistSquared2D(WorldPoint,Focus);
                            if(Distance<Best) {Best=Distance;BestPoint=WorldPoint;Current=River.Velocity;ChannelWidth=River.Width;Found=true;}
                        }
                    }
                    if(Found) {
                        FollowId=0;Focus=BestPoint;Zoom=1400;
                        UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_RIVER_FOCUS x=%.3f y=%.3f width_m=%.3f current_m_s=%.4f wind_only=%d"),
                            Focus.X/100,Focus.Y/100,ChannelWidth,Current,FParse::Param(FCommandLine::Get(),TEXT("TCEWindOnlyWater")));
                    } else UE_LOG(LogTemp,Warning,TEXT("TCE_DEMO_RIVER_FOCUS_MISSING"));
                }
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoWoodland"))) {
                    double Best=MAX_dbl; FVector BestPoint=Focus;
                    for(int32 I=0;I<Woodland.Num();++I) {
                        if(Woodland[I]<192 || !WaterClasses.IsValidIndex(I) || WaterClasses[I]!=0) continue;
                        const FVector2D P((I%Width+.5)*Cell,(I/Width+.5)*Cell);
                        bool Cleared=false;
                        for(const FBox2D& Plot:FieldPlots) if(Plot.IsInside(P)) {Cleared=true;break;}
                        for(const FBox2D& Plot:BuildingPlots) if(Plot.ExpandBy(2).IsInside(P)) {Cleared=true;break;}
                        if(Cleared) continue;
                        const FVector Point(P.X*100,P.Y*100,0);
                        const double Distance=FVector::DistSquared2D(Point,Focus);
                        if(Distance<Best) {Best=Distance;BestPoint=Point;}
                    }
                    FollowId=0;Focus=BestPoint;Zoom=6500;
                }
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoGroundCover"))) {
                    double Best=MAX_dbl; FVector BestPoint=Focus;
                    for(int32 I=0;I<Grass->GetInstanceCount();++I) {
                        FTransform Transform; Grass->GetInstanceTransform(I,Transform);
                        const double Distance=FVector::DistSquared2D(Transform.GetLocation(),Focus);
                        if(Distance<Best) {Best=Distance;BestPoint=Transform.GetLocation();}
                    }
                    FollowId=0;Focus=BestPoint;Zoom=900;
                }
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoTrails"))) FocusTrail();
                FParse::Value(FCommandLine::Get(),TEXT("TCEDemoZoom="),Zoom);
                Yaw=0;
                ChooseInitialOrbit=!FParse::Value(FCommandLine::Get(),TEXT("TCEDemoYaw="),Yaw);
                float FocusX=0,FocusY=0;
                if(FParse::Value(FCommandLine::Get(),TEXT("TCEDemoFocusX="),FocusX) && FParse::Value(FCommandLine::Get(),TEXT("TCEDemoFocusY="),FocusY)) {
                    FollowId=0; Focus=FVector(FocusX*100,FocusY*100,0);
                }
                int32 DigStage=0;
                if(FParse::Value(FCommandLine::Get(),TEXT("TCEDigStage="),DigStage)) FocusDigSite(DigStage);
                ProbeCutaway=FParse::Param(FCommandLine::Get(),TEXT("TCEValidateCutaway"));
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEInspectSite"))) {
                    InspectSite();
                    if(RelatedSite && FParse::Param(FCommandLine::Get(),TEXT("TCERelatedSite"))) InspectSite(RelatedSite);
                    FParse::Value(FCommandLine::Get(),TEXT("TCESiteZoom="),Zoom);
                }
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEWatchBuilder"))) WatchBuilder(Minute,ChooseInitialOrbit);
                uint64 DoorTarget=0;
                if(FParse::Value(FCommandLine::Get(),TEXT("TCEDemoEntrance="),DoorTarget) && DoorTarget) {
                    ToggleEntrance(DoorTarget);
                    if(FParse::Param(FCommandLine::Get(),TEXT("TCEThreshold"))) ToggleThreshold();
                }
                Zoom=FMath::Clamp(Zoom,SiteZoomLimit(),150000.f);
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoRun"))) {
                    float Rate=1;
                    FParse::Value(FCommandLine::Get(),TEXT("TCEDemoRate="),Rate);
                    Rate=FMath::IsFinite(Rate)?FMath::Clamp(Rate,.1f,600.f):1.f;
                    if(FParse::Param(FCommandLine::Get(),TEXT("TCERealTime"))) Rate=1.f/BaseSpeed;
                    Clock(false,Rate);
                    UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_RATE requested=%g base_simulated_seconds_per_second=%.3f"),Rate,BaseSpeed);
                }
            }
            double Elapsed=FPlatformTime::Seconds()-DemoStarted;
            float CaptureSeconds=10;
            FParse::Value(FCommandLine::Get(),TEXT("TCEDemoCaptureSeconds="),CaptureSeconds);
            CaptureSeconds=FMath::IsFinite(CaptureSeconds)?FMath::Clamp(CaptureSeconds,5.f,180.f):10.f;
            float CaptureStart=5;
            FParse::Value(FCommandLine::Get(),TEXT("TCEDemoCaptureStart="),CaptureStart);
            CaptureStart=FMath::IsFinite(CaptureStart)?FMath::Clamp(CaptureStart,5.f,180.f):5.f;
            const double CaptureEnd=CaptureStart+CaptureSeconds;
            if(CrowdSweep.Enabled && !DemoCaptureRequested && Elapsed>=CaptureStart) {
                if(!CrowdSweep.Sampling) {
                    CrowdSweep.Sampling=true;
                    CrowdSweep.Origin=FVector2D(Focus);
                    CrowdSweep.StartMinute=Minute;
                }
                const double Phase=FMath::Clamp((Elapsed-CaptureStart)/CaptureSeconds,0.,1.);
                CrowdSweep.Travel=30.*(1.-FMath::Cos(2.*UE_PI*Phase));
                Focus.X=CrowdSweep.Origin.X+100.*CrowdSweep.Travel;
            }
            FString FrameFolder;
            if(Elapsed>CaptureStart && Elapsed<CaptureEnd && Elapsed>=DemoNextFrame && FParse::Value(FCommandLine::Get(),TEXT("TCEDemoFrames="),FrameFolder)) {
                PortraitFrame=DemoFrameIndex;
                UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_CAPTURE frame=%d elapsed=%.3f kernel_minute=%.3f speed=%.3f"),DemoFrameIndex,Elapsed,Minute,Speed);
                FScreenshotRequest::RequestScreenshot(FPaths::Combine(FrameFolder,FString::Printf(TEXT("frame%04d.jpg"),DemoFrameIndex++)),true,false);
                DemoNextFrame=Elapsed+1.0/30;
            }
            if(Elapsed>CaptureStart && !DemoCaptureRequested) {
#if CSV_PROFILER
                if(FrameTimes.IsEmpty()) {
                    FString Folder;
                    if(FParse::Value(FCommandLine::Get(),TEXT("TCEProfileFolder="),Folder) && !Folder.IsEmpty() &&
                       !FCsvProfiler::IsCapturing()) {
                        FCsvProfiler::Get()->BeginCapture(-1,Folder,TEXT("TCEFrames"));
                        OwnsDemoProfile=true;
                    }
                }
#endif
                FrameTimes.Add(Delta*1000.0);
                GameThreadTimes.Add(FPlatformTime::ToMilliseconds(GGameThreadTime));
                RenderThreadTimes.Add(FPlatformTime::ToMilliseconds(GRenderThreadTime));
                const uint32 GPUCycles=RHIGetGPUFrameCycles();
                if(GPUCycles) GPUFrameTimes.Add(FPlatformTime::ToMilliseconds(GPUCycles));
            }
            if(Elapsed>CaptureEnd && !DemoCaptureRequested) {
#if CSV_PROFILER
                if(OwnsDemoProfile) {
                    FCsvProfiler::Get()->EndCapture();
                    OwnsDemoProfile=false;
                }
#endif
                DemoCaptureRequested=true;
                int32 Walking=0,ReadyPaths=0;
                for(const auto& Person:People) if(Person.Trip) {
                    ++Walking;
                    const auto* Path=Trips.Find(Person.Trip);
                    if(Path && Path->Rev==Person.Rev && Path->Minutes.Num()>0 &&
                        Path->XY.Num()==2*Path->Minutes.Num()) ++ReadyPaths;
                }
                UE_LOG(LogTemp,Display,TEXT("TCE_TRIP_PATHS active=%d ready=%d queries=%d largest=%d failed=%d"),
                    Walking,ReadyPaths,TripQueries,LargestTripQuery,TripSendFailures);
                FrameTimes.Sort();
                double Sum=0; for(double V:FrameTimes) Sum+=V;
                UE_LOG(LogTemp,Display,TEXT("TCE_CROWD_POSES builds=%llu reused=%llu solves=%d people=%d"),CrowdPoseBuilds,CrowdPoseReuses,CrowdPoseSolves,People.Num());
                if(FrameTimes.Num()) UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_FRAME_MS mean=%.3f p99=%.3f samples=%d people=%d"),Sum/FrameTimes.Num(),FrameTimes[FMath::Min(FrameTimes.Num()-1,int32(FrameTimes.Num()*.99))],FrameTimes.Num(),People.Num());
                auto Timing=[](const TCHAR* Lane,TArray<double>& Values) {
                    if(Values.IsEmpty()) {UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_TIMING lane=%s unavailable"),Lane);return;}
                    Values.Sort();double Total=0;for(double Value:Values) Total+=Value;
                    UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_TIMING lane=%s mean_ms=%.3f p99_ms=%.3f samples=%d"),Lane,Total/Values.Num(),Values[FMath::Min(Values.Num()-1,int32(Values.Num()*.99))],Values.Num());
                };
                Timing(TEXT("game_thread"),GameThreadTimes);Timing(TEXT("render_thread"),RenderThreadTimes);Timing(TEXT("gpu"),GPUFrameTimes);
                UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_PRESENTATION posts=%d wall_panels=%d roofs=%d roof_work=%d scaffolds=%d carried_loads=%d lit_hearths=%d follow=%llu"),Posts->GetInstanceCount(),
                    Walls->GetInstanceCount()+FlushWalls->GetInstanceCount()+EarthReturns->GetInstanceCount(),Roofs->GetInstanceCount(),RoofWedges->GetInstanceCount(),Scaffolds->GetInstanceCount(),Loads->GetInstanceCount()+WaterLoads->GetInstanceCount()+WoodLoads->GetInstanceCount()+ReedLoads->GetInstanceCount(),LitHearths,FollowId);
                UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_ENVIRONMENT fields=%d soil_triangles=%d crops=%d snow_line_cm=%.1f dormancy=%.2f minute=%.0f"),FieldPresentations.Num(),FieldGroundTriangles,CropInstanceCount(),SnowLine,Dormancy,Minute);
                UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_CROPS seedlings=%d leafy=%d headed=%d stubble=%d"),CropSeedlings->GetInstanceCount(),CropLeafy->GetInstanceCount(),Crops->GetInstanceCount(),CropStubble->GetInstanceCount());
                UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_GRASS instances=%d wind_ms=%.2f"),Grass->GetInstanceCount(),GroundCoverWindMs);
                int32 UnderstoryCount=0; for(const auto& Cover:Understory) UnderstoryCount+=Cover->GetInstanceCount();
                UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_UNDERSTORY instances=%d pools=%d"),UnderstoryCount,Understory.Num());
                UE_LOG(LogTemp,Display,TEXT("TCE_DEMO_SCENE people=%d buildings=%d trees=%d resident_mib=%.1f terrain=%dx%d"),People.Num(),BuildingPlots.Num(),WoodlandInstanceCount(),double(FPlatformMemory::GetStats().UsedPhysical)/(1024*1024),Width,Height);
                CheckWoodlandWeather();
                CheckFoundationSoil();
                CheckGroundWeather();
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateTrails"))) CheckTrails();
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateEarthworks"))) CheckEarthworks();
                CheckSunThisFrame=true;
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEDemoFields"))) {CheckCropWind();CheckCropWater();CheckCropContact();}
                CheckRoofWeather();
                CheckGroundCover();
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateCrowdLoads"))) CheckCrowdLoads();
                if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateFoliageExclusions"))) CheckPlantContact();
                FString ImageName=TEXT("FirstLight.png"); FParse::Value(FCommandLine::Get(),TEXT("TCEDemoImage="),ImageName);
                FScreenshotRequest::RequestScreenshot(FPaths::GetCleanFilename(ImageName),true,false);
                flatbuffers::FlatBufferBuilder B; auto Body=w::CreateSaveWorldDirect(B,"First light at night");
                B.Finish(w::CreateCommand(B,w::CommandBody::SaveWorld,Body.Union())); Session.Send(B);
            }
            if(Elapsed>CaptureEnd+5 && FParse::Param(FCommandLine::Get(),TEXT("TCEDemoExit"))) GetWorld()->GetFirstPlayerController()->ConsoleCommand(TEXT("quit"));
        }
    }
    auto* PC=GetWorld()->GetFirstPlayerController(); if(!PC) return;
    if(PC->WasInputKeyJustPressed(EKeys::N)) NewWorld();
    if(PC->WasInputKeyJustPressed(EKeys::SpaceBar)) Clock(!Paused,Speed/BaseSpeed);
    if(PC->WasInputKeyJustPressed(EKeys::Zero)) Clock(false,.25f);
    if(PC->WasInputKeyJustPressed(EKeys::Nine)) Clock(false,.1f);
    if(PC->WasInputKeyJustPressed(EKeys::One)) Clock(false,1);
    if(PC->WasInputKeyJustPressed(EKeys::Two)) Clock(false,10);
    if(PC->WasInputKeyJustPressed(EKeys::Three)) Clock(false,600);
    if(PC->WasInputKeyJustPressed(EKeys::Tab) && Panels.IsValid()) { ShowPanels=!ShowPanels; Panels->SetVisibility(ShowPanels?EVisibility::SelfHitTestInvisible:EVisibility::Collapsed); }
    if(PC->WasInputKeyJustPressed(EKeys::F)) {FollowId=FollowId?0:(SelectedId?SelectedId:(People.Num()?People[0].Id:0));SelectPersonInPanels(FollowId);}
    if(PC->WasInputKeyJustPressed(EKeys::B)) WatchBuilder(Minute);
    if(PC->WasInputKeyJustPressed(EKeys::V)) ToggleEntrance();
    if(PC->WasInputKeyJustPressed(EKeys::R)) InspectSite();
    if(PC->WasInputKeyJustPressed(EKeys::G) && RelatedSite) InspectSite(RelatedSite);
    if(PC->WasInputKeyJustPressed(EKeys::I)) ToggleThreshold();
    if(PC->WasInputKeyJustPressed(EKeys::LeftMouseButton)) PickPerson();
    if(PC->WasInputKeyJustPressed(EKeys::S) && PC->IsInputKeyDown(EKeys::LeftControl)) {
        flatbuffers::FlatBufferBuilder B; auto Body=w::CreateSaveWorldDirect(B,"Unreal observer save"); B.Finish(w::CreateCommand(B,w::CommandBody::SaveWorld,Body.Union())); Session.Send(B);
    }
    if(PC->WasInputKeyJustPressed(EKeys::L)) { flatbuffers::FlatBufferBuilder B; auto Body=w::CreateListSaves(B); B.Finish(w::CreateQuery(B,w::QueryBody::ListSaves,Body.Union())); Session.Send(B,true); }
    if(ManualOrbitId!=FollowId) ManualOrbitId=0;
    const double Wheel=PC->GetInputAnalogKeyState(EKeys::MouseWheelAxis);
    const double Turn=(PC->IsInputKeyDown(EKeys::E)-PC->IsInputKeyDown(EKeys::Q))*Delta*60;
    if(PC->WasInputKeyJustPressed(EKeys::P)) {
        if(!FollowId && SelectedId) { FollowId=SelectedId; Zoom=650.f; }
        PortraitView=FollowId && !PortraitView;
        PortraitTarget=0;
    }
    if(!FollowId) { PortraitView=false; PortraitTarget=0; }
    if(EntranceId && (FollowId || !Entrances.Contains(EntranceId))) EntranceId=0;
    if(PortraitView) {
        PortraitOrbit=FMath::UnwindDegrees(PortraitOrbit+Turn);
        PortraitDistance=FMath::Clamp(PortraitDistance*(1.-Wheel*.15),115.,450.);
    } else if(EntranceId) {
        if(ThresholdView) {
            ThresholdTurn=FMath::Clamp(ThresholdTurn+Turn,-120.,120.);
            ThresholdPitch=FMath::Clamp(ThresholdPitch+Wheel*5.,-60.,70.);
        } else {
            EntranceDirty|=Wheel!=0. || Turn!=0.;
            EntranceDistance=FMath::Clamp(EntranceDistance*(1.-Wheel*.15),120.,1400.);
            EntranceTurn=FMath::Clamp(EntranceTurn+Turn,-80.,80.);
        }
        const auto& Entry=Entrances.FindChecked(EntranceId);
        Focus=FVector(Entry.Door,0.);
    } else {
        Zoom=FMath::Clamp(Zoom-Wheel*Zoom*.15,SiteZoomLimit(),300000.f);
        if(!FollowId) {
            Focus.X+=(PC->IsInputKeyDown(EKeys::W)-PC->IsInputKeyDown(EKeys::S))*Delta*Zoom;
            Focus.Y+=(PC->IsInputKeyDown(EKeys::D)-PC->IsInputKeyDown(EKeys::A))*Delta*Zoom;
            if(!Heights.IsEmpty() && (PC->IsInputKeyDown(EKeys::W) || PC->IsInputKeyDown(EKeys::S) ||
                                      PC->IsInputKeyDown(EKeys::D) || PC->IsInputKeyDown(EKeys::A))) {
                InspectedSite=RelatedSite=0;
                Focus.X=FMath::Clamp(Focus.X,1200.,FMath::Max(1200.,Width*Cell*100.-1200.));
                Focus.Y=FMath::Clamp(Focus.Y,1200.,FMath::Max(1200.,Height*Cell*100.-1200.));
            }
        }
        if(Turn!=0.) { ChooseInitialOrbit=false; ManualOrbitId=FollowId; }
        if(Turn!=0. || Wheel!=0.) PendingWorkView=0;
        Yaw+=Turn;
    }
    const double Now=FPlatformTime::Seconds();
    const double T=engine_bridge::estimate_minute(Minute,Still,Speed,Received*1000,Now*1000);
    WalkNow=Now;
    // Follow camera, rig and probes must sample one shared departure time.
    for(auto& Pair:ShortWalks) Pair.Value.SampleDeparture(Now);
    // Snapshots carry integer minutes. Repeated receipts used to rewind
    // a gesture even though the task hadn't changed. Smooth only the pose
    // phase. Trips, action changes and building progress still use kernel time.
    const double PreviousGesture=GestureMinute;
    if(GestureUpdate==0 || Still || !FMath::IsFinite(Speed) || FMath::Abs(T-GestureMinute)>3.) {
        GestureMinute=T;
    } else {
        const double Step=FMath::Clamp(Now-GestureUpdate,0.,.1)*Speed/60.;
        // Stay within one minute of the estimate, and stop on stalled input.
        const double Correction=FMath::Clamp((T-GestureMinute)*.25,-.2,.2);
        GestureMinute=FMath::Max(GestureMinute,FMath::Min(T+1.,GestureMinute+Step*(1.+Correction)));
    }
    // A stroke represents repeated labour. Fast-forward can advance a whole
    // stage, but should never turn a worker's arms into a blur. Discard excess
    // phase on a hitch. Paused or stalled input must not create extra strokes.
    if(GestureUpdate==0) BuildingMinute=T;
    else if(!Paused && FMath::IsFinite(Speed) && Speed>0.) {
        const double Elapsed=FMath::Clamp(Now-GestureUpdate,0.,.05);
        BuildingMinute+=FMath::Clamp(GestureMinute-PreviousGesture,0.,Elapsed*1.6);
        if(GestureMinute>PreviousGesture) FaceSeconds+=Elapsed;
    }
    // A waiting resident can cover a metre in under half a work minute.
    // Recover a hitch in small steps, using one clock for hip and feet.
    if(!Paused) for(auto& Pair:WaitingPlaces)
        Pair.Value.Minute=FMath::Min(BuildingMinute,Pair.Value.Minute+.035);
    // A walk must keep pace with the current activity. Unlike a repeating
    // work stroke, recover missed time after a hitch. Bound each root step.
    if(!Paused) for(auto& Pair:YardWalks) {
        auto& R=Pair.Value;
        const double Target=R.ClockStart+FMath::Max(0.,GestureMinute-R.Started);
        const double Limit=R.Minute<R.Move.Walk.Seen || R.Minute>=R.Move.Finish?.08:.12;
        R.Minute=FMath::Clamp(Target,R.Minute,R.Minute+Limit);
    }
    GestureUpdate=Now;
    FollowCrowd(T);
    UpdateCutaway();
    UpdateFirmSample(Now);
    MoveTrailCacheProbe();
    const bool CrowdLodStep=MoveCrowdLodProbe();
    Focus.Z=Ground(Focus.X/100,Focus.Y/100)*100;
    if(const auto* Return=YardWalk(FollowId)) {
        Focus.Z=FMath::Lerp(Focus.Z,Return->DeckZ+100.,1.-FMath::SmoothStep(0.,1.6,Return->FromStance()));
    } else if(const auto* Work=WorkContacts.Find(FollowId)) {
        if(Work->Board!=INDEX_NONE) Focus.Z=Work->DeckZ+100.;
        else if(Work->Bay) Focus.Z=DisplayedGround(Work->Root.X,Work->Root.Y)*100.+100.;
        else if(Work->Excavation!=INDEX_NONE)
            Focus.Z=DisplayedGround(Work->Root.X,Work->Root.Y)*100.+40.;
        else if(Work->Wall!=INDEX_NONE)
            Focus.Z=DisplayedGround(Work->Root.X,Work->Root.Y)*100.+FMath::Clamp(Work->PressZ+20.,56.,115.);
    }
    if(Heights.Num() && (GradesDirty || FVector::DistSquared2D(Focus,TerrainLodFocus)>FMath::Square(5000.))) {
        CSV_SCOPED_TIMING_STAT_GLOBAL(TCETerrainLod);
        TArray<float> Unchanged; UpdateTerrainTiles(Unchanged,false);
    }
    // Terrain detail and camera focus must be settled before deriving this frame's roots.
    if(Heights.Num()) FitFoundationSoil();
    if(InteriorDirty) FitInteriorFloor();
    DrawCrowd(T); RefreshCarriedGoods();
    if(ProbeRouteFeet && DemoStarted>0.) SampleRouteFeet(CheckSunThisFrame);
    if(ProbeHarvest && DemoStarted>0) SampleHarvestSpacing(CheckSunThisFrame);
    if(CraftTrace.Id) SampleCraft();
    if(ProbeCrossings && DemoStarted>0) SampleCrossings();
    if(ProbeRise && DemoStarted>0) SampleRises();
    if(ProbeWallStroke && DemoStarted>0) SampleWallStroke();
    if(FarmTrace.Id && DemoStarted>0) SampleFarmReach();
    if(FarmTrace.Id && DemoStarted>0 && !FieldArrivals.IsEmpty()) SampleFieldArrivals();
    if(ProbeStroke && DemoStarted>0) SampleRoofStroke();
    if(CrewTrace.Building && DemoStarted>0) SampleRoofPair();
    if(ReturnTrace.Id && DemoStarted>0) SampleReturn();
    if(ApproachTrace.Id && DemoStarted>0) SampleApproach();
    if(CheckSunThisFrame) {
        UE_LOG(LogTemp,Display,TEXT("TCE_HEIGHT_CACHE hits=%d decoded=%d bytes=%d"),
            PackedHits,Decodes,PackedElevation.Num());
        UE_LOG(LogTemp,Display,TEXT("TCE_SITE_REPLIES received=%d assembled=%d skipped=%d timed_out=%d overtaken=%d"),
            SiteReplies,SiteAssemblies,SiteSkipped,SiteWaitTimeouts,SiteOvertaken);
        UE_LOG(LogTemp,Display,TEXT("TCE_SITE_SYNC paired=%d expired=%d matching=%d"),
            PairedFrames,UnpairedFrames,int32(WorkSiteRev==BuildingRev));
        if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateCrowdContact"))) CheckCrowdContact();
        if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateCrowdActions"))) CheckCrowdActions();
        if(FParse::Param(FCommandLine::Get(),TEXT("TCEInspectSite"))) CheckSiteView();
    }
    if(CrowdLodStep) CheckCrowdLodStep();
    if(CrowdSweep.Sampling) SampleCrowdSweep(CheckSunThisFrame);
    if(Heights.Num()) {
        CSV_SCOPED_TIMING_STAT_GLOBAL(TCEGroundMasks);
        FitChannels();
        RefreshBankMask();
        BuildTrailMask();
        BuildEarthworkMask();
    }
    if(Heights.Num() && SupportsWildStocks) QueryWildStocks();
    if(Heights.Num() && (FoliageDirty || PlotFoliageDirty || FVector::DistSquared2D(Focus,FoliageFocus)>FMath::Square(3000.0) ||
        FMath::Abs(Zoom-FoliageZoom)>FMath::Max(100.f,FoliageZoom*.15f))) {
        CSV_SCOPED_TIMING_STAT_GLOBAL(TCEFoliage);
        BuildFoliage();
    }
    RefreshYards();
    if(Heights.Num() && (FieldGroundDirty || FieldGroundRadius!=FieldViewRadius() ||
        FVector2D::DistSquared(FVector2D(Focus)/100,FieldGroundFocus)>900)) {
        const double Start=FPlatformTime::Seconds();
        CSV_SCOPED_TIMING_STAT_GLOBAL(TCEFieldView);
        const int32 Moved=ApplyHarvest();
        if(Moved<0) BuildFields();
        const double Planted=FPlatformTime::Seconds();
        BuildFieldGround();
        if(HarvestField.IsSet()) CheckHarvest(1000.*(Planted-Start),1000.*(FPlatformTime::Seconds()-Planted),Moved);
    }
    if(StockDirty && Heights.Num() && WaterClasses.Num()==Heights.Num() && Woodland.Num()==Heights.Num()) BuildWildStocks();
    if(Panels.IsValid()) Panels->SetVisibility(ShowPanels?EVisibility::SelfHitTestInvisible:EVisibility::Collapsed);
    PlaceObserver(CheckSunThisFrame);
    if(PortraitView && FollowId) FramePortrait(CheckSunThisFrame,PortraitFrame);
    UpdateCropContacts(CheckSunThisFrame);
    if(DigWorker && DemoStarted>0) {
        const FVector Eye=Camera->GetComponentLocation();
        if(DigSamples) DigStroke.EyeStep=FMath::Max(DigStroke.EyeStep,FVector::Distance(Eye,DigStroke.LastEye));
        DigStroke.LastEye=Eye;
        SampleExcavation();
    }
    if(CheckSunThisFrame) CheckBankMask();
    double LocalMinute=FMath::Fmod(T,1440.);
    if(LocalMinute<0) LocalMinute+=1440;
    // Explicit assembly diagnostic only: expose surfaces without advancing its frozen fixture.
    if(FParse::Param(FCommandLine::Get(),TEXT("TCEM3")) && FParse::Param(FCommandLine::Get(),TEXT("TCEM3Daylight"))) LocalMinute=13*60;
    const bool Night=SolarDay.IsSet()?(LocalMinute<SolarDay->Sunrise || LocalMinute>=SolarDay->Sunset):(LocalMinute<360 || LocalMinute>=1080);
    DrawHearthLight(Night);
    if(ProbeHearth && CheckSunThisFrame && OpenRoof!=INDEX_NONE) {
        const uint64 Building=RoofFootprints[OpenRoof].Building;
        const auto* H=HearthPresentations.FindByPredicate([Building](const FHearthPresentation& Item){
            return Item.Building==Building;
        });
        const bool Lit=InteriorHearth->IsMeshSectionVisible(1);
        const auto* Coals=InteriorHearth->GetProcMeshSection(1);
        bool Obstructed=false;
        if(H) for(int32 I=0;I<WindowGlows->GetInstanceCount();++I) {
            FTransform Panel;
            if(WindowGlows->GetInstanceTransform(I,Panel) && FVector::Dist(Panel.GetLocation(),H->Opening)<25.)
                Obstructed=true;
        }
        const bool Fuel=H && HouseholdFuel.FindRef(H->Household)>0;
        const bool Match=H && FittedHearth!=INDEX_NONE && FittedHearth==H->Slot &&
            !Obstructed && Coals && Coals->ProcIndexBuffer.Num()>0 && InteriorHearth->GetMaterial(1) &&
            InteriorHearth->GetNumSections()==2 && InteriorFloor->GetNumSections()==1 &&
            InteriorFloor->GetMaterial(0) && Lit==(Fuel && Night);
        UE_LOG(LogTemp,Display,TEXT("TCE_HEARTH_VIEW_%s building=%llu night=%d fuel=%d lit=%d"),
            Match?TEXT("OK"):TEXT("FAILED"),Building,int32(Night),int32(Fuel),int32(Lit));
    }
    const double Hour=LocalMinute/60;
    const FRotator LegacyRotation(-(Hour-6)*15,35,0);
    const FVector TowardSun=SolarDay.IsSet()?SolarDay->TowardSun(LocalMinute):-LegacyRotation.Vector();
    const float Daylight=FMath::Max(0.f,float(TowardSun.Z));
    // Keep scanned albedo out of the daytime highlight shoulder, preserving night visibility.
    Camera->PostProcessSettings.bOverride_AutoExposureBias=true;
    Camera->PostProcessSettings.AutoExposureBias=AtmosphericLighting?0.f:FMath::Lerp(1.f,0.f,Daylight);
    // Recover texture under eaves and in woven shadows at human scale.
    // Only compress the dark base layer. Keep fine contrast, sunlit surfaces,
    // the experimental sky, distant views and night exposure independent.
    const float NearView=1.f-FMath::SmoothStep(600.f,1800.f,Zoom);
    // At grazing angles a whole yard can sit in the shadow of one roof.
    // Keep local contrast compression until the sun is nearly down.
    const float Adapt=AtmosphericLighting || EntranceId?0.f:
        NearView*FMath::SmoothStep(.015f,.12f,Daylight);
    auto& Settings=Camera->PostProcessSettings;
    Settings.bOverride_LocalExposureShadowContrastScale=Adapt>0.f;
    Settings.LocalExposureShadowContrastScale=1.f-.36f*Adapt;
    if(CheckSunThisFrame) UE_LOG(LogTemp,Display,TEXT("TCE_CLOSE_EXPOSURE zoom=%.1f daylight=%.4f shadow=%.4f enabled=%d"),
        Zoom,Daylight,Settings.LocalExposureShadowContrastScale,int32(Adapt>0.f));
    // A small exposure adjustment for the shaded threshold, without a new light.
    if(EntranceId && ThresholdView && !AtmosphericLighting) Camera->PostProcessSettings.AutoExposureBias+=1.2f;
    if(AtmosphericLighting) {
        // Exposure rates use real seconds; sunset follows the kernel clock. Keep
        // adaptation responsive during playback without accelerating a paused camera.
        const float Playback=Paused || BaseSpeed<=0.f?1.f:Speed/BaseSpeed;
        const float Adaptation=FMath::Clamp(Playback,1.f,10.f);
        auto& Exposure=Camera->PostProcessSettings;
        Exposure.AutoExposureSpeedUp=FMath::Min(20.f,3.f*Adaptation);
        Exposure.AutoExposureSpeedDown=2.f*Adaptation;
        if(CheckSunThisFrame) UE_LOG(LogTemp,Display,TEXT("TCE_EXPOSURE playback=%.3f up=%.3f down=%.3f paused=%d"),
            Playback,Exposure.AutoExposureSpeedUp,Exposure.AutoExposureSpeedDown,Paused);
    }
    if(Sun) {
        Sun->SetActorRotation((-TowardSun).Rotation());
        if(AtmosphericLighting) {
            Sun->GetLightComponent()->SetIntensity(120000.f*FMath::SmoothStep(0.f,.07f,Daylight));
        } else {
            // The native atmosphere already attenuates grazing rays. Keep light
            // available to scatter through civil twilight. Direct illumination
            // of the ground follows the actual direction of the sun.
            const float Up=float(TowardSun.Z);
            const float Twilight=FMath::SmoothStep(-.105f,.075f,Up);
            const float LowSun=1.f-FMath::SmoothStep(0.f,.45f,Daylight);
            // Only daily precipitation is known. Redistribute daylight between
            // the solar beam and the same diffuse cubemap, with no rain timer.
            const float Cover=PrecipitationMm/(PrecipitationMm+3.f);
            const float Scatter=Cover*FMath::SmoothStep(0.f,.32f,Daylight);
            const float Clear=5.f*Twilight*FMath::Lerp(Daylight,.58f,LowSun);
            const float Beam=FMath::Square(1.f-.88f*Cover);
            auto* Solar=CastChecked<UDirectionalLightComponent>(Sun->GetLightComponent());
            // Shift part of the high sun into diffuse light. Preserve
            // the grazing sun and the calibrated twilight exposure.
            const float OpenSky=FMath::SmoothStep(.14f,.55f,Daylight)*(1.f-Cover);
            Solar->SetIntensity(Clear*Beam*(1.f-.065f*OpenSky));
            Solar->SetLightSourceAngle(.5357f+5.f*Cover*Cover);
            Solar->SetAtmosphereSunDiskColorScale(FLinearColor::White*FMath::Square(Beam));
            auto* Fill=DaySky->GetLightComponent();
            // The fixed sky cube otherwise gives a clear noon the same
            // diffuse light as midnight. Lift open shade with the solar
            // elevation and hand it over to scattered light under cloud.
            const auto ClearSky=FMath::Lerp(FLinearColor(.35f,.45f,.65f),FLinearColor(.45f,.55f,.76f),OpenSky);
            Fill->SetIntensity(1.8f+.80f*OpenSky+2.f*Scatter);
            Fill->SetLightColor(FMath::Lerp(ClearSky,FLinearColor(.54f,.59f,.68f),Scatter));
            // Keep the sky luminous as the solar beam weakens. Preserve
            // the clear twilight range and let the fill return to night blue.
            const float Gain=(1.f+7.f*LowSun*Twilight)/FMath::Max(.12f,Beam);
            Atmosphere->SetSkyLuminanceFactor(FLinearColor(Gain,Gain,Gain));
            Atmosphere->SetMieScatteringScale(.003996f*(1.f+6.f*Cover));
            if(CheckSunThisFrame) UE_LOG(LogTemp,Display,TEXT("TCE_SKY up=%.5f precipitation_mm=%.3f direct=%.4f gain=%.3f mie=%.6f angle=%.4f fill=%.4f"),
                Up,PrecipitationMm,Solar->Intensity,Gain,Atmosphere->MieScatteringScale,Solar->LightSourceAngle,Fill->Intensity);
        }
        if(CheckSunThisFrame && SolarDay.IsSet()) {
            const FVector Drawn=-Sun->GetActorForwardVector();
            // Away from a rounded crossing, the light must be above the horizon during the agents' day.
            const bool AtHorizon=FMath::Abs(LocalMinute-SolarDay->Sunrise)<1. || FMath::Abs(LocalMinute-SolarDay->Sunset)<1.;
            const bool Above=Drawn.Z>0.;
            const bool Valid=FVector::Dist(Drawn,TowardSun)<.0001 && (AtHorizon || Above!=Night);
            UE_LOG(LogTemp,Display,TEXT("TCE_SOLAR_%s minute=%.3f sunrise=%u sunset=%u latitude=%.4f declination=%.4f east=%.5f south=%.5f up=%.5f elevation_deg=%.3f"),
                Valid?TEXT("OK"):TEXT("FAILED"),LocalMinute,SolarDay->Sunrise,SolarDay->Sunset,
                SolarDay->Latitude,SolarDay->Declination,Drawn.X,Drawn.Y,Drawn.Z,FMath::RadiansToDegrees(FMath::Asin(FMath::Clamp(Drawn.Z,-1.,1.))));
        }
    }
}
