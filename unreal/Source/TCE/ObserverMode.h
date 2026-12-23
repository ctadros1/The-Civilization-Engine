#pragma once
#include "CoreMinimal.h"
#include "GameFramework/GameModeBase.h"
#include "GameFramework/Actor.h"
#include "KernelSession.h"
#include "Async/Future.h"
#include "Blueprint/UserWidget.h"
#include "ObserverMode.generated.h"

class UProceduralMeshComponent;
class UInstancedStaticMeshComponent;
class UCameraComponent;
class ADirectionalLight;
class ASkyLight;
class USkyAtmosphereComponent;
class SWidget;
class SWebBrowser;
class UKernelTerrainSurface;
class UPointLightComponent;
class UMaterialInstanceDynamic;
class UTexture2D;
struct FObserverTerrainGrid { TArray<float> X, Y; };
// A stack-local sample of the rendered terrain. Never retain across rebuilds.
struct FObserverGroundQuad {
    double MinX=0.,MinY=0.,MaxX=0.,MaxY=0.;
    double A=0.,B=0.,C=0.,D=0.;
    bool Contains(double X,double Y) const {
        // Interval lookup rounds to float. At a boundary two doubles can
        // round to the same float but still select different terrain tiles.
        return float(X)>MinX && float(X)<MaxX && float(Y)>MinY && float(Y)<MaxY;
    }
    double HeightAt(double X,double Y) const {
        const double U=(X-MinX)/(MaxX-MinX),V=(Y-MinY)/(MaxY-MinY);
        const double Z=U+V<=1.?A+(B-A)*U+(C-A)*V:D+(C-D)*(1.-U)+(B-D)*(1.-V);
        return Z/100.;
    }
};
struct FObserverSolarDay {
    float Latitude=0, Declination=0;
    uint16 Sunrise=360, Sunset=1080;
    FVector TowardSun(double LocalMinute) const;
};
struct FFieldPresentation {
    uint64 Id=0;
    FBox2D Bounds;
    uint8 Stage=0;
    bool Ripe=false, NewGround=false;
    float Progress=0, Sheaves=0, Growth=0, SoilWater=0, WaterHad=-1;
    double ClearedX() const {
        return NewGround?FMath::Lerp(Bounds.Min.X,Bounds.Max.X,double(FMath::Clamp(Progress,0.f,1.f))):Bounds.Max.X;
    }
    // Negative on the wire until the crop has needed water.
    float GrowingWater() const { return WaterHad<0?1.f:FMath::Clamp(WaterHad,0.f,1.f); }
    // Fraction of the worked plot used for a single strip of margin.
    double MarginFraction() const {
        return FMath::Min(.045,.8/FMath::Max(.001,FMath::Max(ClearedX()-Bounds.Min.X,Bounds.GetSize().Y)));
    }
    // World X in metres at the edge of the last cut two-metre planting cell.
    // Weed work also uses Progress. Only a ripe crop can be cut.
    double StandingFromX() const {
        if(Stage==uint8(tce::wire::FieldStage::Reaped)) return Bounds.Max.X;
        if(!Ripe) return Bounds.Min.X;
        const double Length=Bounds.Max.X-Bounds.Min.X;
        const double Cut=2.*FMath::CeilToDouble((Length*FMath::Clamp(Progress,0.f,1.f)-1.)*.5);
        return Bounds.Min.X+FMath::Clamp(Cut,0.,Length);
    }
};
inline constexpr double FieldLiftCm=2.;
enum ECropInstanceData { CropRipeTint, CropRootHeight, CropWaterSupply, CropHeightScale,
    CropSW, CropS, CropSE, CropW, CropE, CropNW, CropN, CropNE, CropMargin, CropCustomDataCount };
struct FHearthPresentation {
    uint64 Household=0, Building=0;
    FVector Hearth, Opening;
    float Direction=0, Loss=0;
    int32 Slot=INDEX_NONE;
    bool Grounded=false;
};
// Presentation of the last PersonInfo. A wrapper says nothing about
// ownership of a particular vessel or container technology.
enum class ELoadShape : uint8 { Wrapped, Water, Wood, Thatch, Count };
struct FResidentLoad {
    float Kg=0.f;
    float WaterL=0.f;
    int32 Good=INDEX_NONE;
    ELoadShape Shape=ELoadShape::Wrapped;
    // Adult metres. Both hands stay on the sides at half the span.
    float Span() const {
        return Kg>.01f?FMath::Clamp(FMath::Pow(Kg,.333f)*.12f,.13f,.42f):0.f;
    }
    FVector Envelope(float Width) const {
        if(Shape==ELoadShape::Thatch) return FVector(Width*.79,Width,FMath::Clamp(Width*2.2,.43,.79));
        if(Shape!=ELoadShape::Water || Width<=0.) return FVector(Width,Width,.3);
        // The closed hide encloses 389 L at unit scale. Limit depth
        // against the chest and height at rest.
        const double Section=WaterL/(389.*Width);
        const double Height=FMath::Clamp(FMath::Sqrt(1.12*Section),.18,.41);
        return FVector(FMath::Clamp(Section/Height,.065,.36),Width,Height);
    }
    bool operator==(const FResidentLoad&) const = default;
};
struct FWalker {
    uint64 Id = 0, Trip = 0;
    uint32 Rev = 0;
    FVector2D Pos;
    uint64 Household = 0;
    float Age = 20;
    bool Asleep = false;
    uint8 Action = 0;
    bool Male=false;
    // The gesture clock freezes with the world and caps fast-forward.
    // Vary the intervals by resident without drawing from simulation RNG.
    float LidClosure(double Phase) const {
        if(Asleep || Action==uint8(tce::wire::PersonAction::Sleeping)) return 1.f;
        const uint32 Key=uint32(Id ^ (Id>>32))*2654435761u;
        const double Period=3.12+double(Key&255)*.009;
        const double T=FMath::Fmod(Phase+Period*((Key>>8)&65535)/65536.,Period);
        return float(FMath::SmoothStep(0.,.085,T)*(1.-FMath::SmoothStep(.11,.236,T)));
    }
    float ClothDye() const {
        return float(uint32(Id*2654435761ULL)>>24)/255.f;
    }
    float Stubble() const {
        const uint32 Key=uint32(Id ^ (Id>>32))*3266489917u;
        return Male?FMath::SmoothStep(17.f,26.f,Age)*(.28f+.72f*float(Key&255)/255.f):0.f;
    }
    // Stable presentation only. No random draw or dependence on crowd slot.
    // One compiled path keeps the age blend identical across the
    // detailed and lightweight pools and their channel readback.
    FORCENOINLINE FVector3f HairAndEyes() const {
        const uint32 Key=uint32(Id ^ (Id>>32))*2246822519u;
        const float Pigment=float((Key>>16)&255)/255.f;
        const float Start=36.f+float(Key&255)*(20.f/255.f);
        const float Grey=FMath::SmoothStep(Start,Start+30.f,Age);
        return FVector3f(Pigment,Grey,Asleep || Action==uint8(tce::wire::PersonAction::Sleeping)?1.f:0.f);
    }
    // Independent of hair pigment. A second resident can share a hair
    // colour without inheriting the same cheekbones and mouth.
    float FaceKey() const {
        const uint32 Key=uint32(Id ^ (Id>>32))*1597334677u;
        return float(Key>>24)/255.f;
    }
    // Centre vertex of the stationary upper lip in resident_shape.hlsl.
    // At z=-5.90 the jaw weight is .58534 and the bridge weight is one.
    static double UpperLipX(float Pigment) {
        return 11.06413-.3336444*FMath::Frac(Pigment*23.37f+.11f)-.69*FMath::Frac(Pigment*11.73f+.31f);
    }
    FVector HeadProportions() const {
        const uint32 Key=uint32(Id ^ (Id>>32))*3266489917u;
        // Keep the original top and maximum extent used by the eave check.
        return FVector(1.-.06*((Key>>8)&255)/255.,1.-.12*((Key>>24)&255)/255.,1.);
    }
    int64 BlockUntilMinute = 0;
    uint64 WorkBuilding = 0;
    uint64 WorkField = 0;
    tce::wire::FarmOperation Operation = tce::wire::FarmOperation::Unknown;
    float FlintKg = 0.f;
    // Distance between the two kernel positions, before any room or stance offsets.
    double SiteDistanceM = -1.;
    bool AwayFromSite() const { return SiteDistanceM>.1; }
    int32 CoreSlot = INDEX_NONE, SupportHand = INDEX_NONE;
    double FarmDrop() const {
        using Op=tce::wire::FarmOperation;
        if(Operation==Op::Prepare || Operation==Op::Tend) return 56.;
        return Operation==Op::Reap?18.:0.;
    }
    int32 HomeArea = INDEX_NONE, HomeSlot = INDEX_NONE;
    // Only the observer owns this short transition at a shared home position.
    double RiseStart=-1, Rise=1;
    int32 RiseRig=INDEX_NONE;
    int32 SimpleHead=INDEX_NONE;
    int32 WalkLeg=INDEX_NONE;
    int32 WalkLoad=INDEX_NONE;
    ELoadShape WalkShape=ELoadShape::Wrapped;
    double ApproachDrop=0.;
    bool RouteFeet=false;
};
struct FWalkPath { TArray<float> XY, Minutes; TArray<double> Metres; double Depart = 0; uint32 Rev = 0; };
// A walk shorter than the kernel's clock quantum can first appear at
// its last vertex. Keep only the currently observed step and its source.
struct FShortWalk {
    uint64 Resident=0, Building=0;
    FVector2D From, To, Door, StartOffset;
    double Seen=0, Duration=0, Minute=0;
    bool Ready=false, Outbound=false;
    uint64 Partner=0;
    double Lead=0;
    FResidentLoad Load{-1.f};
    double ShoulderRoom=0.;
    double StartYaw=0., TurnDegrees=0., TurnShare=0.;
    // First rendered frame at the full bearing, shared by passing partners.
    double Departure=-1.;
    // Door trips have a little time left before the next snapshot.
    // Bound a hitch, then catch up without skipping the whole eave.
    double SampleTime=-1.;
    double Elapsed(double Now) const {
        return ((SampleTime>=0.?SampleTime:Now)-Seen)/Duration;
    }
    void BeginTurn();
    void SampleDeparture(double Now) {
        SampleTime=FMath::Min(Now,(SampleTime<0.?Seen:SampleTime)+Duration*.03);
        if(!Ready || TurnShare<=0. || Departure>=0.) return;
        const double Time=Elapsed(Now);
        // Keep at least half the interval for travel after a long stall.
        if(Time>=TurnShare) Departure=FMath::Min(.5,Time);
    }
    bool InTurn(double Now) const {
        return TurnShare>0. && TurnDegrees!=0. &&
            (Departure<0. || Elapsed(Now)<=Departure);
    }
    int32 TurnSteps() const { return 1+FMath::CeilToInt(FMath::Abs(TurnDegrees)/60.); }
    double TurnPhase(double Now) const {
        return TurnShare>0.?FMath::Clamp(Elapsed(Now)/TurnShare,0.,1.):1.;
    }
    double TurnYaw(double Phase) const {
        return StartYaw+TurnDegrees*FMath::SmoothStep(0.,1.,Phase);
    }
    // Local detours use metres in XY and cumulative distance in Z.
    TArray<FVector> Route{};
    double Length() const {
        return Route.IsEmpty()?FVector2D::Distance(From-StartOffset,To):Route.Last().Z;
    }
    FVector2D Point(double T) const;
    FVector2D Tangent(double T) const;
    int32 StepCount(double Size) const {
        return FMath::Max(2,FMath::CeilToInt(Length()/(.38*Size)));
    }
    double Progress(double Now) const {
        // A passing pair shares a departure clock so its separation curve survives the turn.
        const double Time=Elapsed(Now);
        if(Time>=1.) return 1.;
        const double Start=Departure>=0.?Departure:TurnShare;
        const double T=FMath::Max(0.,(Time-Start)/(1.-Start));
        return T+Lead*FMath::Sin(UE_PI*T);
    }
};
struct FObservedTrail { FVector2D A, B; float Wear=0; };
struct FWaterReach { TArray<FVector2D> Points, BankOffsets; float Width=0, Stage=-1, Velocity=-1; };

// UMG owns viewport placement and teardown; Slate supplies the native controls and CEF surface.
UCLASS()
class UObserverHud : public UUserWidget {
    GENERATED_BODY()
public:
    TSharedPtr<SWidget> Content;
protected:
    virtual TSharedRef<SWidget> RebuildWidget() override;
};

UCLASS()
class AObserverScene : public AActor {
    GENERATED_BODY()
public:
    AObserverScene();
    virtual void BeginPlay() override;
    virtual void Tick(float Delta) override;
    virtual void EndPlay(const EEndPlayReason::Type Reason) override;
private:
    void ReadSnapshot();
    struct FBuildingReply {
        TArray<uint8> Bytes;
        const tce::wire::Buildings* Data=nullptr;
    };
    struct FCheckedReply {
        TArray<uint8> Bytes;
        uint64 Correlation=0;
        uint32 Epoch=0;
        int32 Offset=INDEX_NONE;
        double VerifyMs=0;
    };
    uint64 BuildingCorrelation=0;
    TFuture<FCheckedReply> CheckingReply;
    static FCheckedReply CheckResponse(TArray<uint8>&& Owned);
    void PollReplies(FBuildingReply& Latest);
    void ApplyResponse(TArray<uint8>& Bytes,const tce::wire::Response* R,uint64 Correlation,FBuildingReply* LatestBuildings);
    void ReadReply(TArray<uint8>& Bytes,FBuildingReply* Latest=nullptr);
    void QueryTerrain();
    void QueryBuildings();
    void QueryRaster(tce::wire::RasterLayer Layer);
    void BuildTerrain(const tce::wire::RasterTile* Tile);
    void BuildBuildings(const tce::wire::Buildings* Buildings);
    void BuildFoliage();
    void BuildWoodland();
    void QueryWildStocks();
    void ReadWildStocks(const tce::wire::WildStocks* Stocks);
    void BuildWildStocks();
    static float CoverNoise(const FVector2D& Metres,double Spacing);
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> FallenWood;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> StandingStems;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> LeafyStems;
    static float BroadleafFraction(float Woody);
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> ThatchingGrass;
    TArray<float> PoleDensity, DeadwoodDensity, ThatchDensity;
    FIntPoint StockOrigin{}, StockSize{};
    float StockSideM=0;
    int64 StockQuarter=-1, StockMinute=-1;
    FVector2D StockQueryFocus=FVector2D::ZeroVector;
    bool SupportsWildStocks=false, StockDirty=true, SupportsActions=false;
    int32 CropInstanceCount() const;
    void BuildWater();
    // Index of the first bank vertex of each wet section. Depth is from the
    // wire, and the unadjusted level is restored as sections leave the view.
    struct FChannelSample { int32 Vertex; float DepthCm, LevelCm; };
    struct FChannelBatch {
        TArray<FChannelSample> Samples;
        FBox2D Centres=FBox2D(ForceInit);
        bool Fitted=false;
    };
    TArray<FChannelBatch> ChannelBatches;
    FVector2D ChannelFocus=FVector2D::ZeroVector;
    bool ChannelFitDirty=true;
    double ChannelFitRadius=0;
    double ChannelViewRadius() const {
        // Leave the close 96 m survey unchanged. Zoomed out, include
        // the shallows beside the visible field surfaces.
        return Zoom>=24000.f?540.:Zoom>=12000.f?360.:96.;
    }
    void FitChannels();
    void BuildRiverbedMask();
    void RefreshBankMask();
    bool CheckBankMask() const;
    UPROPERTY() TObjectPtr<UTexture2D> BankMask;
    FVector2D BankOrigin=FVector2D::ZeroVector;
    bool BankDirty=true;
    void ReadTrails(const tce::wire::Paths* Paths);
    void ReadEarthworks(const tce::wire::Earthworks* Works);
    struct FPlotGrade {
        FBox2D Rect;
        float Level, Run, Done;
        uint64 Building;
        bool operator==(const FPlotGrade& Other) const {
            return Rect==Other.Rect && Level==Other.Level && Run==Other.Run &&
                Done==Other.Done && Building==Other.Building;
        }
    };
    TArray<FPlotGrade> PlotGrades, NearGrades;
    bool GradesDirty=false;
    void RefreshGrades();
    float FoundationGround(float X,float Y) const;
    void RefineGradeAxes(FObserverTerrainGrid& Grid,const FBox2D& Box) const;
    void BuildEarthworkMask();
    bool CheckEarthworks() const;
    UPROPERTY() TObjectPtr<UTexture2D> EarthworkMask;
    TArray<uint8> EarthworkPixels, SoilDisturbance;
    FVector2D EarthworkOrigin=FVector2D::ZeroVector;
    uint64 PresentedEarthworksRev=MAX_uint64;
    bool EarthworkMaskDirty=true;
    void BuildTrailMask();
    bool TrailOverlaps(const FBox2D& Bounds) const;
    double TrailPressure(const FVector2D& Root) const;
    bool TrailAtTreeRoot(const FVector2D& Point) const;
    bool CheckTrails() const;
    void FocusTrail();
    void MoveTrailCacheProbe();
    int32 TrailProbePhase=0;
    FVector TrailProbeOrigin=FVector::ZeroVector;
    uint64 TrailProbeFollow=0;
    TArray<FObservedTrail> TrailSegments;
    TMap<FIntPoint,TArray<int32>> TrailCells;
    TArray<uint8> TrailPixels;
    // Keep monthly wear at the survey resolution. The narrow trail mask
    // remains the sole source of trail geometry and exclusions.
    TMap<uint32,TArray<uint8>> WornTiles;
    int32 WearTileSide=0, WearColumns=0;
    uint8 SurveyByte(int32 X,int32 Y) const;
    double SurveyWear(FVector2D Metres) const;
    UPROPERTY() TObjectPtr<UTexture2D> WearMask;
    TArray<uint8> WearPixels;
    FIntPoint WearStart=FIntPoint::ZeroValue;
    int32 WearSide=0;
    FVector2D TrailOrigin=FVector2D::ZeroVector;
    UPROPERTY() TObjectPtr<UTexture2D> TrailMask;
    uint64 PathsRev=MAX_uint64, PresentedPathsRev=MAX_uint64, TrailMaskRev=MAX_uint64;
    bool TrailsDirty=false;
    void BuildFields();
    // A placement cache only. Source rows always come from the kernel.
    TArray<FFieldPresentation> PlantedPlots;
    TArray<int32> HeadedPlot;
    FVector2D PlantedFocus=FVector2D::ZeroVector;
    int32 ApplyHarvest();
    void CheckHarvest(double CropMs,double SurfaceMs,int32 Moved) const;
    TOptional<uint64> HarvestField;
    void BuildFieldGround();
    double DisplayedGround(double X,double Y,FVector* FaceNormal=nullptr,FObserverGroundQuad* Quad=nullptr) const;
    void ReadEnvironment(const tce::wire::Response* Reply);
    void UpdateWeather(const tce::wire::Clock* Clock);
    bool CheckWoodlandWeather() const;
    bool CheckGroundWeather() const;
    bool CheckCropWind() const;
    void UpdateCropContacts(bool Inspect);
    bool DisableCropContacts=false;
    int32 ActiveCropContacts=0;
    bool CheckCropWater() const;
    bool CheckCropContact() const;
    bool CheckRoofWeather() const;
    bool CheckGroundCover() const;
    bool CheckPlantContact() const;
    bool CheckCrowdContact(bool TraceCollision=true) const;
    bool CheckCrowdLoads() const;
    bool CheckCrowdActions() const;
    bool CheckRigSelection() const;
    void SampleCrowdSweep(bool Finish);
    bool MoveCrowdLodProbe();
    void CheckCrowdLodStep();
    FVector2D WalkerPosition(const FWalker& Person,double RenderMinute) const;
    TOptional<FVector> RouteLook(const FWalker& Person,double RenderMinute) const;
    void ObserveShortWalks();
    const FShortWalk* ShortWalk(const FWalker& Person) const;
    void SampleCrossings();
    TMap<uint64,FShortWalk> ShortWalks;
    TMap<uint64,uint64> PendingWalkLoads;
    double WalkNow=0, PriorMinute=-1;
    bool ProbeCrossings=false;
    bool StallAtDoor=false;
    struct FFootTrace {
        FVector Anchor=FVector::ZeroVector;
        int32 Contacts=0, Held=0;
        int32 Plant=INDEX_NONE, MissedSwing=0;
        double Slip=0, Lift=0;
        bool Planted=false;
    };
    struct FPassingRig {
        TArray<FBox> Parts;
        int32 Bundle=INDEX_NONE;
    };
    bool ReadPassingRig(const FWalker& Person,const FTransform& Frame,FPassingRig& Rig) const;
    struct FCrossing {
        FPassingRig PreviousRig[2];
        double ArmGap=MAX_dbl, LoadGap=MAX_dbl;
        int32 ArmSweeps=0, LoadSweeps=0;
        FFootTrace Feet[2];
        double FootError=0;
        double TurnError=0., TurnDisplacement=0., LastYaw=0., TurnJump=0., TurnSweep=0.;
        int32 TurnSamples=0, TurnSupport[2]={};
        FTransform PreviousHead=FTransform::Identity;
        int32 MotionChecks=0, MotionChanges=0;
        double MinTwist=0, MaxTwist=0, PeakGaze=0, ShoulderError=0;
        int32 Opposed=0, Reversed=0;
        int32 EyeLeadSamples=0, EyeRestSamples=0;
        double EyeLead=0., EyeRest=0.;
        int32 SillSamples=0, ClearSamples=0;
        double SillDip=0., ClearDip=0.;
        bool EyeReversed=false;
        double PeakBend[2]={}, HemError=0;
        FVector2D Previous, PreviousDelta;
        double PeakStep=0, Miss=MAX_dbl, Gap=MAX_dbl, PassingDepth=0;
        double MinClearance=MAX_dbl, UprightGap=MAX_dbl, MaxDrop=0, PeakBoneError=0;
        int32 RimSamples=0;
        int32 Samples=0, PairSamples=0;
        double WaitingGap=MAX_dbl, WaitingTravel=0., WaitingPeak=0.;
        FVector2D WaitingPrevious=FVector2D::ZeroVector;
        int32 WaitingSamples=0;
        int32 Loaded=0, Unknown=0;
        double PalmError=0.;
        bool Done=false;
    };
    TMap<uint64,FCrossing> CrossingSamples;
    // The kernel locates work at a site centre. These offsets only articulate
    // occupants within that site, never a path, trip or household block.
    struct FWorkSite {
        FVector2D Centre;
        TArray<uint32> Posts;
        int32 Panel=INDEX_NONE, Board=INDEX_NONE, Wall=INDEX_NONE;
        int32 NextSector=INDEX_NONE; // Installed wedge on the other side of this cut.
        int32 ObservedSectors=0;
        bool SharedBoard() const { return NextSector!=INDEX_NONE || !RimOut.IsZero(); }
        double ReachZ=0, Inset=0;
        FVector RimOut=FVector::ZeroVector; // Local work bearing on a complete cone, in world axes.
        int32 Excavation=INDEX_NONE;
    };
    struct FWorkContact {
        FVector2D Root;
        FVector2D Axis;
        uint32 Post=0;
        int32 Hand=INDEX_NONE;
        int32 Board=INDEX_NONE;
        double DeckZ=0, ReachZ=0;
        double Pitch=0, Sweep=0;
        int32 Wall=INDEX_NONE;
        double PressZ=0;
        int32 Excavation=INDEX_NONE;
        // Signed number of full reed repeats from the platform. Zero for
        // all other jobs. Heights and sector dimensions are in rig space.
        int32 Bay=0;
        uint64 GroundBuilding=0;
        double FootRise[2]={};
        double HipDrop() const;
        FVector SectorScale=FVector::ZeroVector;
    };
    TMap<uint64,FWorkSite> WorkSites;
    uint64 ObservedRoof=0;
    TMap<uint64,FWorkContact> WorkContacts;
    // Occupancy follows people and permanent sites, never transient instance indices.
    struct FBayPair { uint64 Near=0, Far=0; };
    TMap<uint64,FBayPair> RepairPairs;
    uint64 WorkSiteRev=MAX_uint64;
    bool ContactsDirty=true;
    bool OwnsDemoProfile=false;
    void ResolveWorkContacts();
    bool FitGroundRepair(const FWalker& Person,const FWorkSite& Site,int32 Bay,TMultiMap<uint64,FVector2D>& Taken);
    void ResolveFieldPlaces();
    struct FHarvestPlace {
        FVector2D Source, Offset;
        uint64 Trip=0;
        uint32 Revision=0;
    };
    TMap<uint64,FHarvestPlace> HarvestPlaces;
    struct FOpenPlot { FVector2D Centre; FBox2D Bounds; };
    struct FPlotPlace { FVector2D Centre, Offset; uint64 Trip; bool Inbound; };
    TMultiMap<uint64,FOpenPlot> OpenPlots;
    TMap<uint64,FPlotPlace> PlotPlaces;
    void ResolvePlotPlaces();
    int32 PlotPairs=0, PlotArrivals=0, PlotDepartures=0;
    double PlotGap=MAX_dbl;
    void ResolveHarvestPlaces();
    void SampleHarvestSpacing(bool Report);
    int32 HarvestSamples=0, HarvestTravelling=0, HarvestWorkers=0;
    double HarvestGap=MAX_dbl, HaulGap=MAX_dbl;
    bool ProbeHarvest=false;
    struct FFieldPlace {
        uint64 Plot;
        int32 Slot;
        FVector2D Root;
        float Yaw;
    };
    TMap<uint64,FFieldPlace> FieldPlaces;
    // Presentation between a witnessed trip endpoint and a work position.
    // Time is in bounded work-clock minutes, including during pause.
    struct FLocalArrival {
        FShortWalk Walk;
        double Turn=0.,Finish=0.,End=0.;
        double Weight(double Now) const {return FMath::SmoothStep(Finish,End,Now);}
    };
    TMap<uint64,FLocalArrival> FieldArrivals;
    struct FYardWalk {
        FLocalArrival Move;
        FVector2D Out;
        double DeckZ=0., DoorDistance=0., Arc=0.;
        double Minute=0., Started=0.;
        FWorkContact Stance;
        double ClockStart=0.;
        double FromStance() const { return Move.Walk.Outbound?Move.Walk.Length()-Along():Along(); }
        static constexpr double Release=.88;
        double Begin() const { return Move.Walk.Seen-Release; }
        double Along() const { return Move.Walk.Progress(Minute)*Move.Walk.Length(); }
        double CameraTurn(double Now,double Bearing) const;
        double DeckWeight(const FVector2D& At) const;
    };
    TMap<uint64,FYardWalk> YardWalks;
    void ResolveReturns();
    void ResolveApproaches();
    struct FHomeArea;
    bool PlanYardWalk(const FWalker& Person,const FHomeArea& Home,FVector2D Place,
                      const FWorkContact& Stance,double SupportZ,bool Outbound);
    TMap<uint64,uint64> IndoorBuilders;
    bool HasIndoorBuilders=false;
    const FYardWalk* YardWalk(uint64 Id) const;
    struct FReturnTrace {
        uint64 Id=0, Building=0;
        FVector Last=FVector::ZeroVector;
        uint64 GroundSite=0;
        int32 GroundSamples=0, Bay=0;
        FVector Wrists[2]={};
        int32 Releasing=0, Eave=0;
        uint64 PartialSite=0;
        int32 OpenLane=0, Wedges=0;
        int32 WorkViews=0, Screened=0, Missed=0;
        double Steep=0., PitchStep=0., LastPitch=0., Handoff=0.;
        int32 Sections=0, PreviousCover=16, PeakCover=0, CoverStep=0, CoverErrors=0;
        double WristStep=0., ReachChange=0.;
        int32 Board=0, Outside=0, Door=0, Inside=0, Finished=0;
        double Peak=0., Distance=0., MaxGap=0.;
        int32 Views=0, RoofRisks=0, TreeRisks=0, Blocked=0, Foliage=0;
        double EyeStep=0., StemGap=MAX_dbl, Detour=0.;
        bool Failed=false;
    } ReturnTrace;
    void SampleReturn();
    struct FApproachTrace {
        uint64 Id=0, Building=0;
        FVector Last=FVector::ZeroVector;
        int32 Ready=0, Inside=0, Door=0, Outside=0, Presses=0, Crew=0;
        double Peak=0., Distance=0., Gap=MAX_dbl, Sole=0., Contact=0.;
        int32 Views=0, Hidden=0, Restored=0, Blocked=0, Trunks=0, Neighbours=0, Missed=0, Wall=0, Opening=0;
        int32 Sections=0, SectionPeak=0, SectionStep=0, LastSection=0, SectionErrors=0;
        double PitchStep=0., EyeStep=0., Steep=0., LastPitch=0., FrameY=0., Handoff=MAX_dbl;
        FVector Face=FVector::ZeroVector;
        bool Failed=false;
    } ApproachTrace;
    void SampleApproach();
    struct FWaitingPlace {
        FLocalArrival Move;
        double Minute=0.;
        uint64 Trip=0,Building=0;
        FVector2D Door;
        float Yaw=0;
    };
    TMap<uint64,FWaitingPlace> WaitingPlaces;
    void MakeRoomOutside(const FShortWalk& Walk,uint64 Trip);
    TSet<uint64> LastWalkers;
    double LastCrowdMinute=-1.;
    struct FArrivalSample {
        FVector Previous;
        double Travel=0.,Peak=0.,Gap=0.,Error=0.,Lift[2]={};
        double Clearance=MAX_dbl;
        int32 Frames=0,Walking=0,Lowering=0;
    };
    TMap<uint64,FArrivalSample> ArrivalSamples;
    void SampleFieldArrivals();
    void SampleRoofStroke();
    void SampleFarmReach();
    struct FFarmTrace {
        uint64 Id=0;
        uint64 Field=0;
        tce::wire::FarmOperation Operation=tce::wire::FarmOperation::Unknown;
        int32 Touches[2]={},Releases[2]={};
        double Gap=MAX_dbl;
        int32 AtField=0,AtHome=0;
        int32 Samples=0;
        bool Broken=false;
        FVector Start[2],Previous[2];
        double Low[2]={},High[2]={},Error=0.,Peak=0.;
    } FarmTrace;
    bool ProbeStroke=false, ProbeWallStroke=false;
    uint64 GroundRepairSite=0;
    struct FStrokeTrace {
        uint64 Builder=0, Building=0;
        int32 Samples=0, Presses=0, Releases=0;
        double MinY=MAX_dbl, MaxY=-MAX_dbl, MaxError=0;
        FVector PreviousPalm=FVector::ZeroVector;
        FVector2D FirstRoot=FVector2D::ZeroVector;
        double MaxDrift=0.,MaxSole=0.;
        int32 Curled=0, Opened=0;
        double PeakBend=0., BendError=0.;
        double PeakStep=0;
    };
    FStrokeTrace StrokeTrace;
    struct FCrewTrace {
        uint64 Building=0;
        FStrokeTrace Near, Far;
        FVector2D RetainedRoot=FVector2D::ZeroVector;
        double MinSpacing=MAX_dbl, MaxDrift=0., MinArmClearance=MAX_dbl;
        int32 Together=0, Remaining=0;
        bool Failed=false, Construction=false;
    } CrewTrace;
    void SampleRoofPair();
    void MeasureStroke(const FWalker& Person,const FWorkContact& Work,FStrokeTrace& Trace) const;
    struct FWallTrace : FStrokeTrace {
        double Last=0, Seconds=0;
        int32 Returns=0, Interruptions=0;
        bool Lifted=false;
    };
    FWallTrace WallTrace;
    bool CheckWallHands(const FWorkContact& Work,FStrokeTrace& Trace) const;
    void SampleWallStroke();
    // A presentation offset at a household's shared coordinate, in metres.
    // The segment runs along the body. Upright occupants use a single point.
    struct FHomePlace {
        FVector2D Root, Axis;
        double HalfLength=0;
    };
    struct FHomeArea {
        uint64 Building=0, Household=0;
        FVector2D Centre, Out;
        double Radius=0;
        TArray<FHomePlace,TInlineAllocator<12>> Places;
        TArray<FVector,TInlineAllocator<2>> Obstacles;
        TArray<FHomePlace,TInlineAllocator<10>> Occupied;
        int32 Primary=0, Upright=0;
        bool Prepared=false;
        void AddSleepingPlaces();
    };
    struct FResidentPlace { uint64 Building; FVector2D Root; bool Sleeping, InRow; double RiseStart; };
    struct FRiseSample {
        uint64 Building=0;
        FVector2D Root=FVector2D::ZeroVector;
        int32 Samples=0;
        double LastHeight=0, PeakStep=0, PeakDrift=0;
        double JointGap=0, MaxElbowLift=-MAX_dbl, MinWrist=MAX_dbl, MaxArm=0;
        int32 RigSamples=0;
        bool SawLow=false, SawMiddle=false;
    };
    TMap<uint64,FRiseSample> RiseSamples;
    bool ProbeRise=false;
    void SampleRises();
    TMap<uint64,FResidentPlace> PreviousPlaces;
    int32 HomeUnplaced=0, HomeSleepUnplaced=0, HomeRetained=0;
    TArray<FHomeArea> HomeAreas;
    TMultiMap<uint64,int32> HouseholdAreas;
    void ResolveHomePlaces();
    void FollowCrowd(double RenderMinute);
    void WatchBuilder(double RenderMinute,bool FrameWork=true);
    // Camera state only. The selected resident and cutaway still use Focus.
    struct FViewObstacle {
        FVector2D Centre, Along, Half;
        bool Round, Tree;
        double Trunk=0.;
        double Limit(FVector2D Origin,FVector2D Out,double Length,double Pad) const;
    };
    void GatherStems(FVector2D Start,double Radius,TArray<FViewObstacle>& Out) const;
    void PlanYardView(const FYardWalk& Return);
    void FitYardView(const FYardWalk& Return);
    struct FFollowView {
        uint64 Id=0, Inside=0, Departed=0;
        FVector Target=FVector::ZeroVector, Aim=FVector::ZeroVector, Shift=FVector::ZeroVector;
        double Zoom=0, Yaw=0, Close=0, FromClose=0, GoalClose=0, Start=0, Span=0;
        double PeakTarget=0, PeakEye=0;
        int32 Moves=0, Samples=0, Held=0;
        double Lift=0, FromLift=0, InteriorPitch=0, FromPitch=0;
        double ReturnStart=-1., ReturnYaw=0., LastTurn=0., PitchTime=0.;
        FVector2D BoardAxis=FVector2D::ZeroVector;
        TArray<FViewObstacle> Nearby;
        TArray<double> Reach;
    } FollowView;
    bool ProbeFollow=false, ProbeRouteFeet=false;
    void SampleRouteFeet(bool Inspect);
    struct FRouteFoot {
        FVector Anchor=FVector::ZeroVector;
        bool Held=false;
        double Lift=0.;
        int32 Plants=0;
        double Push=0.,Strike=0.;
        int32 Rolls=0;
        bool ToeOff=false,Airborne=false;
    };
    struct FRouteTrace {
        FRouteFoot Feet[2];
        uint64 Person=0, Trip=0;
        uint32 Rev=0;
        double Slip=0.,Support=0.,Penetration=0.,Travel=0.,EdgeDepth=0.;
        FVector2D Previous=FVector2D::ZeroVector;
        int32 Samples=0,Holds=0;
        int32 Sheaves=0;
        double SheafGrip=0.,SheafKg=0.,SheafHeight=0.;
        double PadNear=MAX_dbl,PadFar=0.,OriginalFar=0.,CurlSpread=0.;
        double ArmError=0.,BendMin[2]={90.,90.},BendMax[2]={-90.,-90.};
        double LeanMin=90.,LeanMax=-90.,BankMin=90.,BankMax=-90.,LoadTilt=0.;
    } RouteTrace;
    uint64 PendingWorkView=0, ManualOrbitId=0;
    double BuilderMessageUntil=0;
    void ResetBuildings();
    // Copied from a single Buildings reply. Only permanent ids survive a rebuild.
    struct FSiteView {
        FVector2D Centre;
        uint64 Firm=0;
        FString Program, FirmName, Condition;
        float Area=0, Span=0;
        uint32 Places=0;
        int32 Roof=INDEX_NONE;
        uint8 Stage=0;
        bool Roofed=false;
    };
    TMap<uint64,FSiteView> SiteViews;
    uint64 InspectedSite=0, RelatedSite=0;
    double SiteNoticeUntil=0;
    void InspectSite(uint64 Requested=0);
    void RefreshSiteLink();
    FString SiteSummary() const;
    void CheckSiteView() const;
    struct FFirmSample {
        uint64 Id=0, Revision=0, Pending=0;
        double Requested=-1., Sampled=-1., Next=0., Deadline=0.;
        int32 Hands=0, Tools=0, Replies=0;
        bool Open=false, Failed=false;
        FString Equipment;
    } FirmSample;
    uint64 FirmsRev=0;
    TArray<FString> GoodNames;
    int32 FlintGood=INDEX_NONE;
    void UpdateFirmSample(double Now);
    void ReadFirmSample(uint64 Correlation,const tce::wire::FirmInfo* Info);
    FString FirmSummary() const;
    struct FCraftTrace {
        uint64 Id=0;
        int32 Samples=0;
        double Low=MAX_dbl,High=-MAX_dbl,Gap=0.,Error=0.,Nearest=MAX_dbl;
        int32 Cores=0;
        double SupportError=0.,MinTip=MAX_dbl,MaxTip=-MAX_dbl,PeakWrist=0.,Closest=MAX_dbl,Mass=0.,Grip=0.;
    } CraftTrace;
    void SampleCraft();
    float SiteZoomLimit() const;
    struct FEntrance {
        FVector2D Door;
        double Heading;
        bool Round;
        FVector2D Centre, Along, Extent;
        double Base;
        int32 EaveMember=INDEX_NONE;
        double Left=MAX_dbl, Right=MAX_dbl;
        double ExitClearance() const { return (Extent.X-FVector2D::Distance(Door,Centre))*.01+.56; }
        double EntryClearance() const { return ExitClearance()+.10; }
        bool ThroughDoor(FVector2D Target,FVector2D Ray) const;
    };
    TMap<uint64,FEntrance> Entrances;
    uint64 EntranceId=0;
    bool ThresholdView=false;
    double ThresholdTurn=0,ThresholdPitch=0;
    void ToggleThreshold();
    double EntranceTurn=0, EntranceDistance=550, EntranceNoticeUntil=0;
    bool EntranceDirty=true;
    double EntranceSetback=0;
    double AvailableSetback(const FEntrance& Entrance,FVector2D Out) const;
    void ToggleEntrance(uint64 Requested=0);
    void PlaceObserver(bool Inspect);
    bool FramePortrait(bool Inspect,int32 CaptureIndex);
    bool PortraitView=false;
    uint64 PortraitTarget=0;
    double PortraitYaw=0.,PortraitOrbit=28.,PortraitDistance=151.,PortraitTime=0.,PortraitCarry=0.;
    double PortraitAvoid=0.,PortraitClearTime=-1.;
    FVector PortraitClearEye=FVector::ZeroVector,PortraitClearAim=FVector::ZeroVector;
    int32 PassingSamples=0,PassingErrors=0,PassingReturns=0;
    double PassingPeak=0.;
    uint64 BendTrip=0;
    int32 BendSamples=0, BendPeers=0, BendTouches=0, BendOpposed=0;
    double BendGap=MAX_dbl, BendOpposedGap=MAX_dbl;
    double BendMinute=0.,BendYaw=0.,BendStep=0.,BendArc=0.,BendLead=0.,BendDrift=0.;
    int32 MealTouches=0, MealReleases=0;
    FVector BitePosture=FVector::ZeroVector,RestPosture=FVector::ZeroVector;
    static constexpr int32 PortraitStride=16, HandStride=9;
    // Dye then current and previous offsets. The sleeve uses three of six.
    static constexpr int32 ClothChannels=6, ClothStride=1+2*ClothChannels;
    float BiteThumb=1.f, RestThumb=0.f;
    double MealError=0., MealLipError=0., MealWristInset=MAX_dbl;
    int32 MealWristSamples=0;
    float BiteOpen=1.f, RestOpen=0.f, MealLook=0.f;
    float BiteGaze=0.f, ReturnGaze=0.f;
    float BiteConvergence=0.f, ReturnConvergence=0.f;
    int32 MealReturns=0;
    bool AwaitingReturn=false;
    float ObserverFov=90.f;
    bool ChooseInitialOrbit=false;
    void MeasureEntrance(const FEntrance& Entrance) const;
    struct FRoofMember {
        UInstancedStaticMeshComponent* Pool;
        int32 Slot;
        FTransform Built;
    };
    struct FRoofFootprint {
        FBox2D Bounds{ForceInit};
        TArray<FVector2D> Outline;
        int32 First=0, End=0;
        uint64 Building=0;
        double WallTop=0;
    };
    TArray<FRoofMember> RoofMembers;
    TArray<FRoofFootprint> RoofFootprints;
    int32 OpenRoof=INDEX_NONE, DepartingRoof=INDEX_NONE, ApproachRoof=INDEX_NONE;
    void ShowRoof(int32 Index,bool Visible);
    void ReleaseDepartingRoof();
    void SetApproachRoof(int32 Index);
    bool ReadInstalledPanel(int32 Index,FTransform& Panel) const;
    bool ReadSharedEdge(const FWorkSite& Site,const FTransform& Leading) const;
    bool ProbeCutaway=false;
    UPROPERTY() TObjectPtr<UProceduralMeshComponent> InteriorFloor;
    bool InteriorDirty=false;
    void FitInteriorFloor();
    UPROPERTY() TObjectPtr<UProceduralMeshComponent> InteriorHearth;
    void FitHearth(uint64 Building);
    void RestoreHearth();
    int32 FittedHearth=INDEX_NONE;
    FTransform HearthProxy;
    FVector BedCentre=FVector::ZeroVector;
    bool ProbeHearth=false;
    int32 LitHearths=0;
    TArray<FTransform> LastCoal, LastOpenings;
    void SetOpenRoof(int32 Index);
    void UpdateCutaway();
    void DrawCrowd(double RenderMinute);
    double GestureMinute=0, GestureUpdate=0, BuildingMinute=0, FaceSeconds=0.;
    // Only the bounded, articulated rigs submit motion vectors.
    struct FDeformPose {
        float Dye, Cloth[ClothChannels];
        FVector4f CurlDelta;
        FVector3f Sleeve[2];
        FVector4f Motion;
        float Lid;
    };
    struct FRigHistory {
        TArray<FDeformPose> Deforms, Spare;
        TArray<uint64> Owners;
        TArray<FTransform> Sleeves, Neck, LeftFoot, RightFoot, Left, Right, Upper, Lower, Tunics, Faces, Strands;
        TArray<int32,TInlineAllocator<128>> RouteSlots;
    } RigHistory;
    // Only the detailed walkers on live outdoor paths participate.
    struct FPassingLook {
        int32 Peer=INDEX_NONE;
        double Weight=0.;
        FVector2D Iris=FVector2D::ZeroVector;
    };
    FPassingLook PassingLook(int32 Slot) const;
    bool CrowdPoseValid=false;
    double CrowdPoseMinute=0;
    FVector2D CrowdPoseFocus=FVector2D::ZeroVector;
    uint64 CrowdPoseFollow=0, CrowdPoseBuilds=0, CrowdPoseReuses=0;
    int32 CrowdPoseSolves=0;
    void RefreshCarriedGoods();
    void QueryCarry(uint64 Resident);
    void DrawHearthLight(bool Night);
    void UpdateTerrainTiles(const TArray<float>& Previous, bool Force);
    bool TerrainCollisionReady() const;
    void TickTerrainProbe(float Delta);
    void TickSessionProbe();
    void TickBuildingProbe(float Delta);
    void PickPerson();
    void SelectPersonInPanels(uint64 Id);
    float Ground(float X, float Y) const;
    void NewWorld();
    void Clock(bool Pause, float Rate);
    UInstancedStaticMeshComponent* Pool(const TCHAR* Name, const TCHAR* Mesh);
    TArray<UInstancedStaticMeshComponent*> GroundCoverPools() const;
    FKernelSession Session;
    TArray<uint8> SnapshotBytes, ReplyBytes;
    TArray<float> Heights;
    TArray<uint8> PackedElevation;
    float PackedScale=0, PackedOffset=0;
    int32 PackedHits=0,Decodes=0;
    TArray<FWalker> People;
    TMap<uint64, FWalkPath> Trips;
    int32 LargestTripQuery=0, TripQueries=0, TripSendFailures=0;
    UPROPERTY() TObjectPtr<UProceduralMeshComponent> Terrain;
    UPROPERTY() TArray<TObjectPtr<UProceduralMeshComponent>> TerrainTiles;
    TArray<int32> TerrainSteps;
    TArray<FObserverTerrainGrid> TerrainGrids;
    TArray<bool> TerrainCollision;
    FVector TerrainLodFocus = FVector(MAX_flt,MAX_flt,0);
    double LastTerrainBuildMs = 0;
    int32 LastChangedTiles = 0;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Citizens;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Posts;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Walls;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> FlushWalls;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> EarthReturns;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Roofs;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> ThatchCrowns;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Heads;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Clothing;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Tunics;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> ResidentFaces;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> LooseHair;
    FVector HairWind=FVector::ZeroVector;
    static constexpr int32 HairWindStart=11, HairStride=HairWindStart+3;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> UpperLimbs;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> LowerLimbs;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Necks;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> LeftFeet;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> RightFeet;
    bool ReadFoot(int32 Rig,int32 Side,FTransform& Out) const;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> LeftHands;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> RightHands;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Toolstones;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Limbs;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Loads;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> WaterLoads;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> WoodLoads;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> ReedLoads;
    UInstancedStaticMeshComponent* LoadPool(ELoadShape Shape) const {
        if(Shape==ELoadShape::Water) return WaterLoads.Get();
        if(Shape==ELoadShape::Wood) return WoodLoads.Get();
        if(Shape==ELoadShape::Thatch) return ReedLoads.Get();
        return Loads.Get();
    }
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Beams;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Wattle;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Floors;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Hearths;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Scaffolds;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> RoofWedges;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> CutawayWedges;
    void UpdateRoofSection();
    int32 CutawayCount=0;
    int32 CutawaySource=INDEX_NONE;
    static constexpr double SectionSpan=1.65;
    // Keep the whole roof until the last 110 cm before the lip.
    static constexpr double ReturnSpan=.44;
    int32 CheckSections(const FEntrance& Door,const FRoofMember& Rim) const;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> RoofPanels;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> ThatchCourses;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> ThatchFolds;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Gables;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Decks;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> RectFloors;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Ladders;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> StoneWalls;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> BrickWalls;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> TileRoofs;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Footings;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> StoneGables;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> BrickGables;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Embers;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> WindowGlows;
    UPROPERTY() TArray<TObjectPtr<UPointLightComponent>> HearthLights;
    TArray<FHearthPresentation> HearthPresentations;
    TMap<uint64,float> HouseholdFuel;
    TMap<uint64,FResidentLoad> Carried;
    TArray<ELoadShape> GoodShapes;
    TMap<uint64,FVector> LastPositions;
    TMap<uint64,float> LastFacing;
    double LastCarryQuery = 0;
    int32 CarryQueryCursor = 0;
    UPROPERTY() TObjectPtr<UCameraComponent> Camera;
    UPROPERTY() TObjectPtr<ADirectionalLight> Sun;
    UPROPERTY() TObjectPtr<ASkyLight> DaySky;
    UPROPERTY() TObjectPtr<USkyAtmosphereComponent> Atmosphere;
    TOptional<FObserverSolarDay> SolarDay;
    bool AtmosphericLighting=false;
    UPROPERTY() TObjectPtr<UObserverHud> Hud;
    UPROPERTY() TObjectPtr<UKernelTerrainSurface> Surface;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Grass;
    UPROPERTY() TArray<TObjectPtr<UInstancedStaticMeshComponent>> Understory;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> TreesA;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> TreesB;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> BroadleafTrees;
    TArray<UInstancedStaticMeshComponent*> WoodlandPools() const;
    int32 WoodlandInstanceCount() const;
    UPROPERTY() TObjectPtr<UProceduralMeshComponent> FieldSurfaces;
    // XY and dimensions are kernel centimetres. No wire pointers survive a reply.
    struct FPostSocket {
        FIntPoint XY;
        int32 Width,Length,Depth;
        float Dug;
        bool Filled;
        bool operator==(const FPostSocket&) const = default;
    };
    struct FDigSite {
        uint64 Id;
        FVector2D Centre;
        int32 First,End;
        uint8 Stage;
    };
    TArray<FPostSocket> Sockets,VisibleSockets;
    int32 DetailedSockets=0;
    TArray<FDigSite> DigSites;
    UPROPERTY() TObjectPtr<UProceduralMeshComponent> FoundationSoil;
    uint64 DigTarget=0,DigWorker=0;
    double DigLow=MAX_dbl,DigHigh=-MAX_dbl;
    int32 DigSamples=0;
    struct FDigStroke {
        int32 Presses=0,Releases=0,Cycles=0,Missing=0;
        FVector LastEye=FVector::ZeroVector;
        double EyeStep=0;
        bool Released=false;
        double WorstJoint=0,MinGap=MAX_dbl,MaxBrace=0,MaxTravel=0;
        FVector Previous=FVector::ZeroVector;
    } DigStroke;
    double SoilSurface(int32 Socket,FVector2D XY) const;
    double FingerGap(int32 Socket,const FTransform& Hand,int32 Side,const FFieldPresentation* Field=nullptr) const;
    double FieldFingerGap(uint64 FieldId,const FTransform& Hand,int32 Side) const;
    void SampleExcavation();
    FVector2D DigFocus=FVector2D::ZeroVector;
    bool DigDirty=true,DigTerrainDirty=true;
    float DigSnow=MAX_flt,DigWet=-1;
    void FitFoundationSoil();
    void CheckFoundationSoil() const;
    void FocusDigSite(int32 Stage);
    // Keep detailed plant cells local. At settlement distance let the
    // fitted soil and canopy material carry fields beyond the stalks.
    double FieldViewRadius() const {
        return Zoom>=24000.f?540.:Zoom>=12000.f?360.:180.;
    }
    double FieldGroundRadius=180.;
    bool FieldGroundDirty=true;
    int32 FieldGroundTriangles=0;
    FVector2D FieldGroundFocus=FVector2D::ZeroVector;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Crops;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> CropSeedlings;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> CropLeafy;
    UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> CropStubble;
    UPROPERTY() TMap<FName,TObjectPtr<UMaterialInstanceDynamic>> WeatherMaterials;
    TArray<FFieldPresentation> FieldPresentations;
    TMap<uint64,int32> FieldById;
    float SnowLine=MAX_flt, ValleySnowMm=0, Dormancy=0;
    float SoilSaturation=0, PrecipitationMm=0, MeanTemperature=0;
    float FuelMoisture=0;
    float GroundCoverWindMs=0;
    UPROPERTY() TObjectPtr<UProceduralMeshComponent> Water;
    UPROPERTY() TObjectPtr<UTexture2D> RiverbedMask;
    TArray<uint8> WaterClasses;
    TArray<uint8> Woodland;
    TArray<uint32> LakeIds;
    TMap<uint32,float> LakeLevels;
    TArray<FWaterReach> RiverReaches;
    int64 HydroDay = -1;
    TArray<FBox2D> BuildingPlots, FieldPlots, EarthworkPlots;
    // Index plots including their approach margin for passing walkers.
    TMap<FIntPoint,TArray<int32>> RoutePlots;
    static FIntPoint RouteTile(FVector2D P) {
        return FIntPoint(FMath::FloorToInt(P.X/16.),FMath::FloorToInt(P.Y/16.));
    }
    FVector2D PassingOffset(const FWalkPath& Path,double SampleMinute,FVector2D At) const;
    TArray<FVector3f> BuildingGroundSamples; // metres at the last assembly, including fallen parts
    // Renderer-local slots. A part id is unique within a building only.
    TMap<TTuple<uint64,uint32>,int32> PostSlots;
    TArray<TTuple<uint64,uint32>> LastPostKeys;
    TArray<int32> PostOrder;
    FVector FoliageFocus = FVector(MAX_flt,MAX_flt,0);
    float FoliageZoom = 0;
    float SeaLevel = 0;
    bool FoliageDirty = true, PlotFoliageDirty = false;
    TArray<FBox2D> CoverPlots;
    float LastCoverDensity=0, LastUnderstoryShare=0;
    int32 LastCoverBudget=0;
    // Include potential roots rejected by clearing, even beyond the instance budget.
    TArray<FVector2D> WoodlandRoots;
    FBox2D CoverWindow=FBox2D(ForceInit);
    void BuildCoverMask(const TArray<TArray<FTransform>>& Plants,const TArray<FBox>& Bounds,double Radius,
                        const TArray<FBox2D>& NearbyPlots);
    UPROPERTY() TObjectPtr<UTexture2D> CoverMask;
    // Metres. B follows surviving ground-level wall panels, A the
    // corresponding door aperture. Wear is sampled separately in the shader.
    struct FYardSpan {
        FVector2D A, B;
        double HalfDepth;
        bool operator==(const FYardSpan&) const = default;
    };
    TArray<FYardSpan> WallBases, DoorAprons;
    double CoverRadiusM=0.;
    bool YardDirty=true;
    void RefreshYards();
    void UploadCover(TArray<uint8>&& Pixels,int32 Side,FVector2D Origin,double Radius);
    void StampYards(TArray<uint8>& Pixels,int32 Side,FVector2D Origin) const;
    TArray<uint8> CoverPixels;
    FVector2D CoverOrigin=FVector2D::ZeroVector;
    static constexpr double CoverPixelM=.25;
    static constexpr double CoverMarginM=4.8;
    bool FieldClearingAffectsFoliage(const TArray<FBox2D>& Previous) const;
    uint64 FieldRev = MAX_uint64;
    TOptional<uint64> PresentedFieldRev;
    TSharedPtr<SWidget> Panels;
    TSharedPtr<SWidget> Toolbar;
    TSharedPtr<SWebBrowser> Browser;
    double PanelStartupDeadline=0;
    bool RetriedPanelStartup=false;
    FString Preset, WorldId, Caption;
    uint64 BuildingRev = MAX_uint64, GroundRev = MAX_uint64;
    bool BuildingQueryPending = true;
    double BuildingWaitStart=0;
    uint64 RequestedRevision=MAX_uint64;
    int32 PairedFrames=0, UnpairedFrames=0;
    int32 SiteReplies=0,SiteAssemblies=0,SiteSkipped=0,SiteWaitTimeouts=0,SiteOvertaken=0;
    uint64 FollowId = 0;
    uint64 SelectedId = 0;
    double Minute = 0, Received = 0;
    float Speed = 1, BaseSpeed = 1, Cell = 1, MapCell = 1, Yaw = 0, Zoom = 16000;
    int32 Width = 0, Height = 0, MapWidth = 0, MapHeight = 0;
    int32 RasterWidth = 0, RasterHeight = 0;
    uint8 RasterLevel = 0;
    uint32 CurrentEpoch = 0;
    FVector Focus = FVector::ZeroVector;
    bool Paused = true, Still = true, ShowPanels = true;
    bool SmokeRequested = false;
    int32 SmokePhase=0, SmokePeople=0;
    uint32 SmokeEpoch=0;
    double SmokeStarted=0, SmokeSavedMinute=0;
    FString SmokeWorld;
    bool FocusedWorld = false;
    bool DemoAdvanceRequested = false;
    bool DemoCaptureRequested = false;
    double DemoStarted = 0;
    int64 DemoTarget = 0;
    TArray<double> FrameTimes;
    TArray<double> GameThreadTimes, RenderThreadTimes, GPUFrameTimes;
    double DemoNextFrame=0;
    int32 DemoFrameIndex=0;
    struct FCrowdSweep {
        struct FPose {
            FTransform Shirt, Face, Hand;
            int32 Slot;
            float Cloth[ClothChannels];
            float Sleeve[2][3];
        };
        int32 ClothChanges=0;
        TMap<uint64,FPose> Previous;
        FVector2D Origin=FVector2D::ZeroVector;
        double Travel=0., StartMinute=0., Furthest=0.;
        int32 Samples=0, Checks=0, Entered=0, Moved=0, Shifted=0, Bad=0;
        int32 Simple=-1, Changes=0, Delta=0, Rebuilt=0;
        bool Enabled=false, Sampling=false;
    } CrowdSweep;
    int32 CrowdLodPhase=0;
    bool CrowdLodValid=true;
    FVector CrowdLodOrigin=FVector::ZeroVector;
    uint64 CrowdLodFollow=0;
    TArray<uint8> ProbeBaseline, ProbeEdited;
    TArray<double> ProbeFrames, ProbePatchTimes;
    TArray<FTransform> ProbeRoofTransforms,ProbeFoldTransforms;
    TArray<FVector2D> ProbeInfill; // Elevation and shared foundation in cm before the test fill.
    FTransform ProbeCrown;
    int32 ProbePhase=0, ProbeEdits=0, ProbeX=0, ProbeY=0;
    float ProbeBefore=0, ProbeAfter=0;
    double ProbeStarted=0, ProbeNextEdit=0;
};

UCLASS()
class AObserverMode : public AGameModeBase {
    GENERATED_BODY()
public:
    AObserverMode();
    virtual void StartPlay() override;
};
