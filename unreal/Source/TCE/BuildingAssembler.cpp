#include "ObserverMode.h"
#include "ProfilingDebugging/CsvProfiler.h"
#include "FrameConstructionOrder.h"
#include "ThatchEave.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/PointLightComponent.h"
#include "ProceduralMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"

namespace w=tce::wire;

void AObserverScene::ShowRoof(int32 Id,bool Visible) {
    if(Id==INDEX_NONE) return;
    const auto& Roof=RoofFootprints[Id];
    TSet<UInstancedStaticMeshComponent*> Changed;
    bool Exact=true;
    for(int32 I=Roof.First;I<Roof.End;++I) {
        const auto& Member=RoofMembers[I];
        FTransform Pose=Member.Built;
        if(!Visible) Pose.SetScale3D(FVector::ZeroVector);
        Exact &= Member.Pool->UpdateInstanceTransform(Member.Slot,Pose,false,false,true);
        Changed.Add(Member.Pool);
        if(ProbeCutaway) Exact &= Member.Pool->PerInstanceSMData[Member.Slot].Transform==Pose.ToMatrixWithScale();
    }
    for(auto* Pool:Changed) Pool->MarkRenderInstancesDirty();
    if(ProbeCutaway) UE_LOG(LogTemp,Display,TEXT("TCE_CUTAWAY_%s building=%llu members=%d visible=%d"),
        Exact?TEXT("OK"):TEXT("FAILED"),Roof.Building,Roof.End-Roof.First,int32(Visible));
}

void AObserverScene::ReleaseDepartingRoof() {
    ShowRoof(DepartingRoof,true);
    DepartingRoof=INDEX_NONE;
}

// Open the covering on the last approach to a projecting eave.
// Interior fittings and room membership still follow the wall polygon.
void AObserverScene::SetApproachRoof(int32 Index) {
    if(Index==ApproachRoof) return;
    ShowRoof(ApproachRoof,true);
    ApproachRoof=Index;
    ShowRoof(Index,false);
}

void AObserverScene::SetOpenRoof(int32 Index) {
    if(Index==OpenRoof) return;
    if(Index!=INDEX_NONE && Index==DepartingRoof) ReleaseDepartingRoof();
    ShowRoof(OpenRoof,true);
    OpenRoof=Index;
    InteriorDirty=true;
    if(Index==ApproachRoof) ApproachRoof=INDEX_NONE;
    else ShowRoof(OpenRoof,false);
}
void AObserverScene::UpdateCutaway() {
    // Close inspection follows a resident. The plot includes a yard, so
    // test the actual wall polygon instead of hiding the nearest roof.
    const double Elapsed=FPlatformTime::Seconds()-DemoStarted;
    int32 Preview=INDEX_NONE;
    if(const auto* R=YardWalk(FollowId); R && !R->Move.Walk.Outbound && FollowId && Zoom<=1800. && !ProbeCutaway) {
        const auto& W=R->Move.Walk;
        const auto* Site=SiteViews.Find(W.Building);
        const auto* Entry=Entrances.Find(W.Building);
        const double ToDoor=R->DoorDistance-R->Along();
        if(Site && Site->Roofed && Entry && RoofMembers.IsValidIndex(Entry->EaveMember) &&
           Site->Roof!=OpenRoof && Site->Roof!=DepartingRoof && ToDoor>=-.15 &&
           ToDoor<=Entry->EntryClearance()+(RoofMembers[Entry->EaveMember].Pool==Roofs?ReturnSpan:0.))
            Preview=Site->Roof;
    }
    SetApproachRoof(Preview);
    if(InspectedSite && (EntranceId || FollowId || !SiteViews.Contains(InspectedSite)))
        InspectedSite=RelatedSite=0;
    if((!FollowId && !InspectedSite) || Zoom>1800 || (ProbeCutaway && Elapsed>1 && Elapsed<2)) {
        ReleaseDepartingRoof();
        SetOpenRoof(INDEX_NONE);
        return;
    }
    if(InspectedSite) {
        const auto& Site=SiteViews.FindChecked(InspectedSite);
        // Leave all work visible until the kernel reports a usable roof.
        SetOpenRoof(Site.Roofed?Site.Roof:INDEX_NONE);
        return;
    }
    const FVector2D P=FVector2D(Focus)/100.;
    auto Contains=[&](const FRoofFootprint& Roof) {
        if(!Roof.Bounds.IsInside(P)) return false;
        bool Inside=false;
        const auto& Points=Roof.Outline;
        for(int32 I=0,J=Points.Num()-1;I<Points.Num();J=I++) {
            const FVector2D A=Points[I],B=Points[J];
            if((A.Y>P.Y)!=(B.Y>P.Y) && P.X<A.X+(B.X-A.X)*(P.Y-A.Y)/(B.Y-A.Y)) Inside=!Inside;
        }
        return Inside;
    };
    if(OpenRoof!=INDEX_NONE && Contains(RoofFootprints[OpenRoof])) return;
    SetOpenRoof(RoofFootprints.IndexOfByPredicate(Contains));
}

// Replace only a completed cone during a close crossing. Keep the original
// slot hidden until the final sector, so the observer never changes a
// paid part, worker contact or the construction progress counters.
void AObserverScene::UpdateRoofSection() {
    const auto* Walk=YardWalk(FollowId);
    const auto* Door=Walk?Entrances.Find(Walk->Move.Walk.Building):nullptr;
    int32 Source=INDEX_NONE,Count=0;
    const bool Leaving=Walk && Walk->Move.Walk.Outbound;
    const int32 Hidden=Leaving?DepartingRoof:ApproachRoof;
    if(Walk && Door && Zoom<=1800. && RoofFootprints.IsValidIndex(Hidden) &&
       RoofFootprints[Hidden].Building==Walk->Move.Walk.Building &&
       RoofMembers.IsValidIndex(Door->EaveMember) && RoofMembers[Door->EaveMember].Pool==Roofs) {
        // On the way home uncover the doorway first. Allow for forward
        // lean, head and the final bounded step before the roof edge.
        const double Clear=Walk->DoorDistance-Walk->FromStance()-
            (Leaving?Door->ExitClearance():Door->EntryClearance());
        Count=FMath::Clamp(FMath::FloorToInt(Clear*16./(Leaving?SectionSpan:ReturnSpan)),0,15);
        if(Count) Source=Door->EaveMember;
    }
    if(Count==CutawayCount && Source==CutawaySource) return;
    if(Source!=CutawaySource) {
        CutawayWedges->ClearInstances();
        CutawayCount=0;
        CutawaySource=Source;
    }
    if(!Count) return;
    const auto& Skin=RoofMembers[Source];
    // Wedge UVs run clockwise from the start ray. Alternate around the
    // far side so the last wedge coincides with the centre of the door.
    const double Out=FMath::RadiansToDegrees(FMath::Atan2(Door->Door.Y-Door->Centre.Y,Door->Door.X-Door->Centre.X));
    const int32 Offset=Skin.Slot*Roofs->NumCustomDataFloats;
    const float* ThatchData=Roofs->PerInstanceSMCustomData.GetData()+Offset;
    while(CutawayCount>Count) CutawayWedges->RemoveInstance(--CutawayCount);
    while(CutawayCount<Count) {
        const int32 I=CutawayCount++;
        const int32 Side=I%2?(I+1)/2:-I/2;
        const double Angle=Out+180.+11.25+Side*22.5;
        FTransform Pose=Skin.Built;
        Pose.SetRotation(FRotator(0.,Angle,0.).Quaternion());
        const int32 Slot=CutawayWedges->AddInstance(Pose);
        const float Data[]={ThatchData[0],ThatchData[1],ThatchData[2],float(-Angle/360.),ThatchData[4],ThatchData[5]};
        CutawayWedges->SetCustomData(Slot,MakeArrayView(Data),false);
    }
    CutawayWedges->MarkRenderInstancesDirty();
}

void AObserverScene::ResetBuildings() {
    CutawayWedges->ClearInstances(); CutawayCount=0; CutawaySource=INDEX_NONE;
    OpenPlots.Reset(); SiteViews.Reset(); InspectedSite=RelatedSite=0; SiteNoticeUntil=0;
    EntranceId=0; Entrances.Reset(); EntranceNoticeUntil=0;
    WallBases.Reset(); DoorAprons.Reset(); YardDirty=true;
    WorkSites.Reset(); WorkContacts.Reset(); RepairPairs.Reset(); WorkSiteRev=MAX_uint64;
    HouseholdAreas.Reset(); HomeAreas.Reset();
    CrowdPoseValid=false; ContactsDirty=true;
    ApproachRoof=DepartingRoof=OpenRoof=INDEX_NONE; RoofMembers.Reset(); RoofFootprints.Reset();
    FittedHearth=INDEX_NONE;
    InteriorHearth->ClearAllMeshSections();
    InteriorFloor->ClearAllMeshSections(); InteriorDirty=false;
    DigSites.Reset(); Sockets.Reset(); VisibleSockets.Reset(); DigTarget=DigWorker=0;
    FoundationSoil->ClearAllMeshSections(); DigDirty=DigTerrainDirty=true;
    PostSlots.Reset();
    LastPostKeys.Reset();
    PostOrder.Reset();
    for(auto* Pool:{Posts.Get(),Walls.Get(),Roofs.Get(),ThatchCrowns.Get(),Beams.Get(),Wattle.Get(),Floors.Get(),Hearths.Get(),Scaffolds.Get(),RoofWedges.Get(),
        RoofPanels.Get(),Gables.Get(),Decks.Get(),RectFloors.Get(),Ladders.Get(),StoneWalls.Get(),BrickWalls.Get(),TileRoofs.Get(),Footings.Get(),StoneGables.Get(),BrickGables.Get(),ThatchFolds.Get(),FlushWalls.Get(),EarthReturns.Get(),ThatchCourses.Get()}) Pool->ClearInstances();
    HearthPresentations.Reset(); BuildingPlots.Reset(); RoutePlots.Reset(); BuildingGroundSamples.Reset();
}

void AObserverScene::BuildBuildings(const w::Buildings* Data) {
    CSV_SCOPED_TIMING_STAT_GLOBAL(TCEBuildings);
    Entrances.Reset();
    EntranceDirty=true;
    // A new paid wedge doesn't move an occupied platform. Carry the actual
    // neighbouring panels across the batch rebuild, never their pool slots.
    struct FOccupiedCut { FTransform Left, Right; };
    TMap<uint64,FOccupiedCut> OccupiedCuts;
    if(!RepairPairs.IsEmpty()) for(const auto& P:People) {
        if(!P.WorkBuilding || P.Age<16.f || P.Trip || P.Asleep || P.BlockUntilMinute ||
           P.Action!=uint8(w::PersonAction::Building) || P.AwayFromSite()) continue;
        const auto* Pair=RepairPairs.Find(P.WorkBuilding);
        if(!Pair || (Pair->Near!=P.Id && Pair->Far!=P.Id)) continue;
        const auto* Site=WorkSites.Find(P.WorkBuilding);
        if(!Site || Site->NextSector==INDEX_NONE || FVector2D::DistSquared(P.Pos,Site->Centre)>.01) continue;
        OccupiedCuts.Add(P.WorkBuilding,FOccupiedCut{RoofMembers[Site->Panel].Built,RoofMembers[Site->NextSector].Built});
    }
    WorkSites.Reset(); WorkSiteRev=Data->rev();
    HouseholdAreas.Reset(); HomeAreas.Reset();
    CrowdPoseValid=false; ContactsDirty=true;
    const double Started=FPlatformTime::Seconds();
    // A section refers to the old slot and its surface coordinates.
    if(CutawayCount) {
        CutawayWedges->ClearInstances(); CutawayCount=0; CutawaySource=INDEX_NONE;
    }
    // Restore before comparing or reassigning slots on a new kernel reply.
    RestoreHearth();
    SetApproachRoof(INDEX_NONE);
    ReleaseDepartingRoof();
    SetOpenRoof(INDEX_NONE);
    RoofMembers.Reset(); RoofFootprints.Reset();
    OpenPlots.Reset(); SiteViews.Reset();
    BuildingQueryPending=false;
    // Assemble into mesh batches, then mutate only changed transforms. No actor per building/part.
    struct FBatch { TArray<FTransform> Transforms; TArray<float> Surface; };
    TMap<UInstancedStaticMeshComponent*,FBatch> Batches;
    TArray<TTuple<uint64,uint32>> PostKeys;
    PostKeys.Reserve(Posts->GetInstanceCount());
    for(auto* Pool:{Posts.Get(),Walls.Get(),Roofs.Get(),ThatchCrowns.Get(),Beams.Get(),Wattle.Get(),Floors.Get(),Hearths.Get(),Scaffolds.Get(),RoofWedges.Get(),
        RoofPanels.Get(),Gables.Get(),Decks.Get(),RectFloors.Get(),Ladders.Get(),StoneWalls.Get(),BrickWalls.Get(),TileRoofs.Get(),Footings.Get(),StoneGables.Get(),BrickGables.Get(),ThatchFolds.Get(),FlushWalls.Get(),EarthReturns.Get(),ThatchCourses.Get()}) Batches.Add(Pool);
    const auto& ThatchFoldsBatch=Batches.FindChecked(ThatchFolds.Get());
    bool RoofMember=false;
    float FoundationCm=0;
    auto Emit=[&](UInstancedStaticMeshComponent* Pool,FVector Pos,FVector Scale,FRotator Rot,float Loss=0.f,int32 Course=0) {
        auto& Batch=Batches.FindChecked(Pool);
        if(Pool==Wattle && Loss<1.f) {
            // Keep rod gauges near their authored size across bays and narrow window strips.
            const int32 Across=FMath::Clamp(FMath::RoundToInt(Scale.X),1,8);
            const int32 High=FMath::Clamp(FMath::RoundToInt(Scale.Z),1,8);
            const FVector Tile(Scale.X/Across,Scale.Y,Scale.Z/High);
            for(int32 X=0;X<Across;++X) for(int32 Z=0;Z<High;++Z) {
                const FVector Offset((2*X+1-Across)*Tile.X*50,0,(2*Z+1-High)*Tile.Z*50);
                Batch.Transforms.Emplace(Rot,Pos+Rot.RotateVector(Offset),Tile);
                Batch.Surface.Add(Loss);
            }
            return;
        }
        Batch.Transforms.Add(FTransform(Rot,Pos,Scale)); Batch.Surface.Add(Loss);
        if(Pool==Walls || Pool==Gables || Pool==FlushWalls || Pool==EarthReturns) Batch.Surface.Add(FoundationCm);
        if(RoofMember) RoofMembers.Add({Pool,Batch.Transforms.Num()-1,Batch.Transforms.Last()});
        if(Pool==Roofs || Pool==RoofWedges) {
            // Give the shader a continuous azimuth across the sixteen wedges.
            Batch.Surface.Add(float(PI*Scale.X/.54));
            Batch.Surface.Add(float(FMath::Sqrt(Scale.X*Scale.X*.25+Scale.Z*Scale.Z)/.54));
            // Imported U increases clockwise in Unreal XY.
            Batch.Surface.Add(float(-Rot.Yaw/360.));
            Batch.Surface.Add(1.f);
            Batch.Surface.Add(0.f);
        } else if(Pool==ThatchCrowns) {
            Batch.Surface.Add(FMath::Max(1,FMath::RoundToInt(PI*Scale.X/.54)));
            Batch.Surface.Add(float(Scale.Z/.54));
            Batch.Surface.Add(0.f);
            Batch.Surface.Add(2.f);
            Batch.Surface.Add(0.f);
        } else if(Pool==RoofPanels || Pool==ThatchCourses || Pool==ThatchFolds) {
            // Panel V follows the grammar's local X slope; U spans the ridge (local Y).
            Batch.Surface.Add(float(Scale.Y/.54));
            Batch.Surface.Add(float(Scale.X*(Course?6.:1.)/.54));
            // Continue the same physical texture across bay boundaries, including opposite slopes.
            const FVector AlongRidge=Rot.RotateVector(FVector(0,1,0));
            const double Start=(FVector::DotProduct(Pos,AlongRidge)-Scale.Y*50)/54;
            Batch.Surface.Add(float(Start-FMath::FloorToDouble(Start)));
            Batch.Surface.Add(Pool==ThatchFolds?3.f:float(-Scale.Z/.54));
            Batch.Surface.Add(float(Course));
        }
    };
    const TArray<FBox2D> PreviousPlots=MoveTemp(BuildingPlots);
    const TArray<FYardSpan> OldWalls=MoveTemp(WallBases),OldDoors=MoveTemp(DoorAprons);
    WallBases.Reserve(OldWalls.Num()); DoorAprons.Reserve(OldDoors.Num());
    BuildingPlots.Reset(); HearthPresentations.Reset();
    BuildingGroundSamples.Reset();
    auto GroundAtPlacement=[this](float X,float Y) {
        const float Z=FoundationGround(X,Y);
        BuildingGroundSamples.Emplace(X,Y,Z);
        return Z*100.f;
    };
    int32 PartCount=0,FailedCount=0,WindowCount=0,Enclosed=0,PartialDaub=0;
    int32 Platforms=0,PlatformPoles=0,PlatformBoards=0;
    const bool Verify=FParse::Param(FCommandLine::Get(),TEXT("TCEValidateBuildingBatches"));
    TSet<uint64> AssignedSites;
    if(Verify) for(const auto& P:People) if(P.WorkBuilding) AssignedSites.Add(P.WorkBuilding);
    struct FConeCheck {
        int32 Skin;
        double Radius, Rise, Apex, Pitch, WallRadius, Ground, Eave;
        float Wear;
    };
    TArray<FConeCheck> ConeChecks;
    struct FRoundAccess {
        int32 Board, Wedge;
        int32 Whole;
        FVector Bearing;
        FVector Centre, Entry;
        double Radius, Height;
        bool Shifted;
    };
    TArray<FRoundAccess> AccessChecks;
    bool WindowFit=true;
    double MaxWindowError=0;
    int32 FittedWindows=0,GrowingWindows=0,SeatedGables=0;
    bool RoofAreasMatch=true;
    bool Grounded=true;
    uint64 Observed=0;
    // Scratch storage belongs to this reply. Reuse it across the settlement.
    TMap<uint32,const w::GroupInfo*> Groups;
    TMap<uint32,const w::BuildingPart*> Windows;
    TMap<FIntVector,const w::BuildingPart*> Coated;
    TArray<const w::BuildingPart*> WallOrder;
    TMap<uint32,int32> WallOrdinals;
    TMap<uint32,FIntPoint> ThatchBays;
    TArray<FFrameConstructionMember> Members;
    TArray<int32> FrameOrdinals;
    TArray<const w::BuildingPart*> Uprights;
    Sockets.Reset(); DigSites.Reset(); DigDirty=true;
    const bool FullFrameOrder=FParse::Param(FCommandLine::Get(),TEXT("TCEFullFrameOrder"));
    int32 DirectFrames=0,DirectPosts=0,FrameChecks=0;
    bool FrameOrderMatches=true;
    FParse::Value(FCommandLine::Get(),TEXT("TCEObserveBuilding="),Observed);
    ObservedRoof=Observed;
    if(Data->buildings()) for(auto* Building:*Data->buildings()) {
        if(!Building->centre()) continue;
        const bool Ruin=Building->state()==w::BuildingState::Ruin;
        auto& View=SiteViews.Add(Building->id());
        View.Centre=FVector2D(Building->centre()->x(),Building->centre()->y())*100.;
        View.Span=Building->size()?FMath::Max(Building->size()->x(),Building->size()->y()):Building->radius_m()*2;
        View.Area=Building->floor_m2();
        View.Firm=Building->firm();
        View.Places=Building->work_places();
        View.Stage=Building->stage();
        View.Roofed=Building->roofed();
        if(Building->program()) View.Program=UTF8_TO_TCHAR(Building->program()->c_str());
        if(View.Firm && Building->firm_name()) View.FirmName=UTF8_TO_TCHAR(Building->firm_name()->c_str());
        if(Building->status()) View.Condition=UTF8_TO_TCHAR(Building->status()->c_str());
        if(Building->upkeep() && Building->upkeep()->size())
            View.Condition+=FString(TEXT(" | "))+UTF8_TO_TCHAR(Building->upkeep()->c_str());
        if(Building->plot_min() && Building->plot_size()) BuildingPlots.Add(FBox2D(FVector2D(Building->plot_min()->x(),Building->plot_min()->y()),FVector2D(Building->plot_min()->x()+Building->plot_size()->x(),Building->plot_min()->y()+Building->plot_size()->y())));
        const auto* Parts=Building->parts();
        if(!Parts) { Caption=TEXT("This client needs kernel wire 1.108 or later for building condition."); continue; }
        Groups.Reset();
        if(Building->groups()) for(auto* G:*Building->groups()) Groups.Add(G->id(),G);
        if(Observed && Observed==Building->id()) {
            UE_LOG(LogTemp,Display,TEXT("TCE_BUILDING_STATE id=%llu stage=%u state=%d progress=%.6f"),Observed,uint32(Building->stage()),int32(Building->state()),Building->progress());
            for(const auto& Pair:Groups) UE_LOG(LogTemp,Display,TEXT("TCE_COMPONENT id=%llu group=%u loss=%.6f repaired=%lld state=%d repair_group=%u"),Observed,Pair.Key,Pair.Value->loss(),Pair.Value->repaired_minute(),int32(Pair.Value->state()),Building->repair_group());
        }
        ThatchBays.Reset(); Windows.Reset(); Coated.Reset(); WallOrder.Reset(); WallOrdinals.Reset();
        const int32 FirstBase=WallBases.Num();
        const bool Round=Building->grammar() && Building->grammar()->string_view()=="hut";
        const float Base=GroundAtPlacement(Building->centre()->x(),Building->centre()->y());
        FoundationCm=Base;
        // Only the common ground plane. Do not infer a resident's storey.
        FHomeArea* Home=nullptr;
        const auto* Perimeter=Building->outline();
        if(!Ruin && Building->household() && Building->purpose() && Building->purpose()->string_view()=="dwelling" &&
           Building->storeys()<=1 && Building->door() && Building->stage()>0 && Perimeter && Perimeter->size()>=3) {
            Home=&HomeAreas.AddDefaulted_GetRef();
            Home->Building=Building->id();
            Home->Household=Building->household();
            Home->Centre=FVector2D(Building->centre()->x(),Building->centre()->y());
            HouseholdAreas.Add(Home->Household,HomeAreas.Num()-1);
            // Inscribed disc around the reported centre. A spoke towards the
            // door stays unoccupied. Allow for shoulders and the wall thickness.
            Home->Radius=MAX_dbl;
            bool Inside=false;
            for(uint32 I=0,J=Perimeter->size()-1;I<Perimeter->size();J=I++) {
                const FVector2D A=FVector2D(Perimeter->Get(I)->x(),Perimeter->Get(I)->y())-Home->Centre;
                const FVector2D B=FVector2D(Perimeter->Get(J)->x(),Perimeter->Get(J)->y())-Home->Centre;
                if((A.Y>0)!=(B.Y>0) && A.X>A.Y*(B.X-A.X)/(B.Y-A.Y)) Inside=!Inside;
                const FVector2D Edge=B-A;
                const double T=FMath::Clamp(-(A|Edge)/FMath::Max(Edge.SizeSquared(),1.e-10),0.,1.);
                Home->Radius=FMath::Min(Home->Radius,(A+T*Edge).Size());
            }
            // A standing adult needs shoulder room beyond the wall and
            // post line even after turning away from the entrance.
            const double Ring=FMath::Min(1.92,Home->Radius-(Round?.60:.48));
            Home->Out=(FVector2D(Building->door()->x(),Building->door()->y())-Home->Centre).GetSafeNormal();
            if(Inside && Ring>=.92) {
                const int32 Count=FMath::FloorToInt(UE_PI/FMath::Asin(.45/Ring));
                if(!Home->Out.IsNearlyZero()) for(int32 I=1;I<Count;++I) {
                    const FVector2D Out=Home->Out.GetRotated(360.*I/Count);
                    Home->Places.Add(FHomePlace{Home->Centre+Out*Ring,-Out});
                }
            } else {
                Home->Out=FVector2D::ZeroVector;
            }
        }
        if(!Ruin && Building->door() && Building->stage()>0) {
            const FVector2D Centre(Building->centre()->x()*100.,Building->centre()->y()*100.);
            const FVector2D Along(FMath::Cos(Building->angle()),FMath::Sin(Building->angle()));
            FVector2D Extent(Building->roof_radius_m()*100.,Building->roof_radius_m()*100.);
            if(!Round && Building->size()) {
                Extent=FVector2D(Building->size()->x(),Building->size()->y())*50.;
                if(Building->roof_outline()) for(const auto* Corner:*Building->roof_outline()) {
                    const FVector2D Delta=FVector2D(Corner->x(),Corner->y())*100.-Centre;
                    Extent.X=FMath::Max(Extent.X,FMath::Abs(Delta|Along));
                    Extent.Y=FMath::Max(Extent.Y,FMath::Abs(Delta^Along));
                }
            }
            Entrances.Add(Building->id(),FEntrance{
                FVector2D(Building->door()->x(),Building->door()->y())*100.,
                FMath::RadiansToDegrees(double(Building->door_dir())),Round,Centre,Along,Extent,Base});
        }
        int32 Totals[5]{},Seen[5]{}; float Eaves=0,RafterRadius=0;
        // Frame labour is per sloping square metre. End bays include extra
        // overhang, so counting equal parts would charge them too little.
        double RoofArea=0,AppliedArea=0,RenderedArea=0;
        bool MeasureRoof=!Round && !Ruin && Building->stage()==3 && Building->ridge() && Building->ridge()->size()==2;
        const w::BuildingPart* ActiveRoof=nullptr;
        int32 ActivePanel=INDEX_NONE;
        int32 LastWedge=INDEX_NONE, SectorMember=INDEX_NONE, PreviousSector=INDEX_NONE, NextSector=INDEX_NONE;
        int32 HeldSector=INDEX_NONE;
        FVector RoofFront=FVector::ZeroVector;
        FVector RidgeAxis=FVector::ZeroVector;
        if(MeasureRoof) {
            const auto* A=Building->ridge()->Get(0);
            const auto* B=Building->ridge()->Get(1);
            RidgeAxis=FVector(B->x()-A->x(),B->y()-A->y(),0).GetSafeNormal();
            MeasureRoof=!RidgeAxis.IsNearlyZero();
        }
        const float Progress=FMath::Clamp(Building->progress(),0.f,1.f);
        const int32 FirstPart=PartCount;
        const int32 FirstSocket=Sockets.Num();
        const bool Digging=!Ruin && Building->stage()<=1;
        auto CollectSocket=[&](const w::BuildingPart* P) {
            if(P->stage()!=0 || !P->at() || !P->size()) return;
            const auto* D=P->size();
            if(D->x()>0 && D->y()>0 && D->z()>0)
                Sockets.Add(FPostSocket{{P->at()->x(),P->at()->y()},D->x(),D->y(),D->z(),1.f,false});
        };
        // A paid prefix consisting only of level uprights in increasing id order
        // needs no sort. Inspect the actual members on every reply. No grammar
        // name, count, design revision or previous frame can establish this.
        int32 PaidPosts=INDEX_NONE;
        if(!FullFrameOrder && Building->stage()==1 && !Ruin && !Building->repair_group() &&
           Progress<1.f && Observed!=Building->id()) {
            Uprights.Reset();
            bool Simple=true;
            int64 Foot=0;
            for(const auto* P:*Parts) {
                const auto Stage=P->stage();
                if(Stage>1) continue;
                const auto Kind=P->kind();
                if(Kind==0) { CollectSocket(P); continue; }
                if(Kind==20 || !P->at() || !P->size()) continue;
                if(Stage!=1) { Simple=false; break; }
                ++Totals[1];
                if(Kind==2) continue; // Every rafter follows all uprights.
                if(Kind!=1 && Kind!=15) { Simple=false; break; }
                const int64 BaseTwice=2*int64(P->at()->z())-P->size()->z();
                if(!Uprights.IsEmpty() && (BaseTwice!=Foot || P->id()<=Uprights.Last()->id())) {
                    Simple=false; break;
                }
                Foot=BaseTwice;
                Uprights.Add(P);
            }
            const int32 Paid=FMath::FloorToInt(Totals[1]*Progress);
            if(Simple && !Uprights.IsEmpty() && Paid<=Uprights.Num()) PaidPosts=Paid;
            else { Totals[1]=0; Sockets.SetNum(FirstSocket,EAllowShrinking::No); }
        }
        auto PanelAreaCm2=[](const w::BuildingPart* P){return double(P->size()->x())*P->size()->y();};
        if(PaidPosts==INDEX_NONE) for(auto* Part:*Parts) {
            if(Digging && Part->kind()==0) { CollectSocket(Part); continue; }
            if(Part->kind()==20) { Windows.Add(Part->id(),Part); continue; }
            if(!Part->at() || !Part->size() || Part->kind()==0) continue;
            if(Part->stage()==2 && Building->stage()==2) WallOrder.Add(Part);
            if(Part->stage()<5) ++Totals[Part->stage()];
            if(MeasureRoof && Part->stage()==3) {
                const auto* Group=Groups.FindRef(Part->condition_group());
                MeasureRoof=(Part->kind()==5 || Part->kind()==18) && PanelAreaCm2(Part)>0 &&
                    (!Group || Group->state()!=w::GroupState::Failed);
                RoofArea+=PanelAreaCm2(Part);
            }
            if(Part->kind()==1 && Part->at() && Part->size()) Eaves=FMath::Max(Eaves,float(Part->at()->z()+Part->size()->z()/2));
            if(Part->kind()==2 && Part->size()) RafterRadius=FMath::Max(RafterRadius,.5f*FMath::Max(Part->size()->y(),Part->size()->z()));
        }
        const uint32 RepairGroup=Building->repair_group();
        const float RepairProgress=FMath::Clamp(Building->repair_progress(),0.f,1.f);
        const float Renewed=FMath::Clamp(Building->repair_share(),0.f,1.f)*RepairProgress;
        MeasureRoof &= RoofArea>0;
        const double PaidArea=RoofArea*Progress;
        // Stage work is authoritative. Within a storey, weave the backing
        // before coating it. Keep grammar order within each operation.
        WallOrder.StableSort([Round](const w::BuildingPart& A,const w::BuildingPart& B) {
            if(!Round && (A.id()>>24)!=(B.id()>>24)) return (A.id()>>24)<(B.id()>>24);
            return A.kind()==3 && B.kind()!=3;
        });
        for(int32 I=0;I<WallOrder.Num();++I) WallOrdinals.Add(WallOrder[I]->id(),I);
        auto WallCentre=[](const w::BuildingPart* P) { return FIntVector(P->at()->x(),P->at()->y(),P->at()->z()); };
        if(!Ruin && Building->stage()>=2) for(auto* P:*Parts) {
            if(P->kind()!=4 || P->stage()!=2 || !P->at() || !P->size()) continue;
            if(Building->stage()>2 || WallOrdinals.FindChecked(P->id())<FMath::FloorToInt(Totals[2]*Progress))
                Coated.Add(WallCentre(P),P);
        }
        FrameOrdinals.Reset();
        if(Building->stage()==1 && Progress<1.f && (PaidPosts==INDEX_NONE || Verify)) {
            Members.Reset();
            for(auto* Part:*Parts) if(Part->stage()==1 && Part->kind()!=0 && Part->kind()!=20 && Part->at() && Part->size()) {
                Members.Add({Part->id(),Part->kind(),FrameMemberBaseCm(Part->kind(),Part->at()->z(),
                    Part->size()->x(),Part->size()->z(),Part->tilt()/100.),Members.Num()});
            }
            OrderFrameMembers(Members);
            FrameOrdinals.SetNumUninitialized(Members.Num());
            for(int32 I=0;I<Members.Num();++I) FrameOrdinals[Members[I].SourceOrdinal]=I;
        }
        if(PaidPosts!=INDEX_NONE) {
            ++DirectFrames;
            DirectPosts+=PaidPosts;
            if(Verify) {
                // Read back against the general support ordering, including
                // original emission order. Check zero-paid frames as well.
                int32 Source=0,Installed=0;
                const int32 Expected=FMath::FloorToInt(FrameOrdinals.Num()*Progress);
                for(const auto* P:*Parts) {
                    if(P->kind()==0 || P->kind()==20 || !P->at() || !P->size()) continue;
                    if(P->stage()==0) FrameOrderMatches=false;
                    if(P->stage()!=1 || FrameOrdinals[Source++]>=Expected) continue;
                    FrameOrderMatches &= Installed<PaidPosts && Uprights[Installed]==P;
                    ++Installed;
                }
                FrameOrderMatches &= Installed==PaidPosts && Totals[1]==FrameOrdinals.Num();
                ++FrameChecks;
                FrameOrdinals.Reset();
            }
        }
        const int32 FirstRoofMember=RoofMembers.Num();
        FVector RepairCentre=FVector::ZeroVector; int32 RepairParts=0;
        const int32 ToVisit=PaidPosts==INDEX_NONE?int32(Parts->size()):PaidPosts;
        for(int32 Visit=0;Visit<ToVisit;++Visit) {
            const auto* Part=PaidPosts==INDEX_NONE?Parts->Get(Visit):Uprights[Visit];
            if(!Part->at() || !Part->size() || Part->stage()>=5 || Part->kind()==0 || Part->kind()==20) continue;
            const int32 Kind=Part->kind(),SourceOrdinal=Seen[Part->stage()]++;
            int32 Ordinal=Part->stage()==1 && !FrameOrdinals.IsEmpty()?FrameOrdinals[SourceOrdinal]:SourceOrdinal;
            if(Part->stage()==2 && Building->stage()==2) Ordinal=WallOrdinals.FindChecked(Part->id());
            const bool Current=Part->stage()==Building->stage(),Done=Part->stage()<Building->stage();
            bool Visible=Done || (Current && Ordinal<FMath::FloorToInt(Totals[Part->stage()]*Progress));
            double Covered=1.;
            if(MeasureRoof && Current) {
                const double Size=PanelAreaCm2(Part);
                Covered=FMath::Clamp((PaidArea-AppliedArea)/Size,0.,1.);
                if(!ActiveRoof && Covered<1.) ActiveRoof=Part;
                AppliedArea+=Size;
                Visible=Covered>0.;
            }
            const float Coat=Current && Kind==4?FMath::Clamp(Totals[2]*Progress-Ordinal,0.f,1.f):0.f;
            const bool RoundCover=Kind==5 && Round;
            if(!Visible && !RoundCover && Coat<=0) continue;
            const auto* Group=Groups.FindRef(Part->condition_group());
            const bool Fallen=(Group && Group->state()==w::GroupState::Failed) || (Ruin && Kind!=0 && Kind!=6 && Kind!=16);
            const bool Mending=RepairGroup!=0 && Part->condition_group()==RepairGroup && !Ruin;
            // Renewed surfaces become visible as paid work advances. Failed members keep
            // their debris presentation until the kernel restores their structural state.
            const float Loss=Group?FMath::Clamp(Group->loss()-(Mending?Renewed:0.f),0.f,1.f):0;
            FVector Position(Part->at()->x(),Part->at()->y(),Base+Part->at()->z());
            FVector Scale(Part->size()->x()/100.f,Part->size()->y()/100.f,Part->size()->z()/100.f);
            FRotator Rotation(Part->tilt()/100.f,Part->angle()*360.f/65536.f,0);
            if(Covered<1.) {
                // A strip from eave to ridge advances from the same gable
                // on both slopes, even though their local Y axes oppose.
                const FVector Y=Rotation.RotateVector(FVector::YAxisVector);
                const FVector Along=(Y|RidgeAxis)<0.?-Y:Y;
                const double Length=Scale.Y*100.;
                Position-=Along*(.5*(1.-Covered)*Length);
                Scale.Y*=Covered;
                RoofFront=Position+Along*(.5*Covered*Length);
                RoofFront.Z=0.;
            }
            if(Mending && Visible) { RepairCentre+=Position; ++RepairParts; }
            if(Kind==3 && !Fallen) {
                // A failed member still has its own debris. Never suppress a
                // different condition group, orientation, envelope or opening.
                const auto* Skin=Coated.FindRef(WallCentre(Part));
                if(Skin && Skin->condition_group()==Part->condition_group() &&
                   Skin->angle()==Part->angle() && Skin->tilt()==Part->tilt() &&
                   Skin->size()->x()==Part->size()->x() && Skin->size()->z()==Part->size()->z() &&
                   Skin->size()->y()>Part->size()->y() &&
                   (Round || (Skin->id()&0xffff00ffu)==(Part->id()&0xffff00ffu))) {
                    ++Enclosed;
                    continue;
                }
            }
            if(!Visible && Fallen) continue;
            // Exchange only ground-level beaten earth for its terrain-fitted
            // surface while the roof is open. Leave raised decks in place.
            RoofMember=!Fallen && (Kind==2 || Kind==5 || (Kind==6 && Part->at()->z()==0) || Kind==12 || Kind==13 ||
                Kind==18 || Kind==21 || Kind==22 || (Kind==17 && (Part->id()>>24)==3));
            if(RoundCover) {
                Rotation.Pitch=0;
                // The saved cone follows rafter centrelines. Fit its visible covering
                // outside their radius, with 6 cm clearance for skin thickness/rounding.
                // This is cladding fit only; grammar dimensions, costs and loads stay exact.
                const double Radius=FMath::Max(1.,Part->size()->x()*.5),RoofHeight=FMath::Max(1.,double(Part->size()->z()));
                const double Slope=FMath::Atan2(RoofHeight,Radius),Clearance=RafterRadius+6;
                const double Raise=Clearance/FMath::Cos(Slope),Out=Clearance/FMath::Sin(Slope);
                Scale.X+=2*Out/100; Scale.Y+=2*Out/100; Scale.Z+=Raise/100; Position.Z+=Raise/2;
                if(Observed==Building->id() && !Fallen && Beams->GetStaticMesh()) {
                    // Conservative transformed mesh bounds must stay inside the outer skin.
                    const FBox Bounds=Beams->GetStaticMesh()->GetBoundingBox();
                    double MaxOutside=-MAX_dbl; int32 Checked=0;
                    for(const auto* Timber:*Parts) if(Timber->kind()==2 && Timber->at() && Timber->size()) {
                        const FTransform Fit(FRotator(Timber->tilt()/100.f,Timber->angle()*360.f/65536.f,0),
                            FVector(Timber->at()->x(),Timber->at()->y(),Base+Timber->at()->z()),
                            FVector(Timber->size()->x()/100.f,Timber->size()->y()/100.f,Timber->size()->z()/100.f));
                        for(int32 Corner=0;Corner<8;++Corner) {
                            const FVector P=Fit.TransformPosition(FVector(Corner&1?Bounds.Max.X:Bounds.Min.X,Corner&2?Bounds.Max.Y:Bounds.Min.Y,Corner&4?Bounds.Max.Z:Bounds.Min.Z))-Position;
                            MaxOutside=FMath::Max(MaxOutside,(P.Size2D()+(P.Z+Scale.Z*50)*(Scale.X*.5/Scale.Z)-Scale.X*50)*FMath::Sin(Slope));
                        }
                        ++Checked;
                    }
                    UE_LOG(LogTemp,Display,TEXT("TCE_ROOF_FIT id=%llu rafters=%d max_outside_cm=%.4f clearance_cm=%.2f"),Building->id(),Checked,MaxOutside,Clearance);
                }
                // Keep a reference to the installed skin over the approach.
                // A partial cone can still have open sky at the entrance.
                auto RecordEave=[&](bool Whole) {
                    if(!Home || Fallen) return;
                    const int32 Index=RoofMembers.Num()-1;
                    const auto& Built=RoofMembers[Index].Built;
                    const FVector2D Mid(Built.GetRotation().RotateVector(FRotator(0,-11.25,0).Vector()));
                    const double Margin=FMath::Atan2(24.,Scale.X*50.);
                    if(Whole || (Mid|Home->Out)>=FMath::Cos(FMath::DegreesToRadians(11.25)+Margin))
                        Entrances.FindChecked(Home->Building).EaveMember=Index;
                };
                if(Fallen && Visible) {
                    // Persistent cosmetic debris derives from the saved failed component, never physics.
                    Scale.Z=.08; Position.Z=Base+8; Emit(Roofs,Position,Scale,Rotation,1); ++FailedCount;
                } else if(Done) {
                    Emit(Roofs,Position,Scale,Rotation,Loss);
                    RecordEave(true);
                    if(Mending) SectorMember=RoofMembers.Num()-1;
                    // Fold the top of the paid covering over the rafter junction.
                    // Keep the same pitch even when radius and rise vary independently.
                    const double Diameter=FMath::Min(Scale.X*.23,12.*Clearance/100.);
                    const FVector Seat=Position+FVector(0,0,Scale.Z*50);
                    Emit(ThatchCrowns,Seat,FVector(Diameter,Diameter,Diameter*RoofHeight/Radius),
                         FRotator(0,FMath::RadiansToDegrees(double(Building->door_dir())),0),Loss);
                    if(Verify) ConeChecks.Add({Batches.FindChecked(Roofs.Get()).Transforms.Num()-1,
                        Radius,RoofHeight,Base+Part->at()->z()+RoofHeight*.5,Part->tilt()*.01,
                        Building->radius_m()*100.,Base,Eaves,Loss});
                }
                else if(Current) for(int32 Wedge=0;Wedge<FMath::FloorToInt(Progress*16);++Wedge) {
                    FRotator Turn=Rotation; Turn.Yaw+=Wedge*22.5f; Emit(RoofWedges,Position,Scale,Turn,Loss);
                    RecordEave(false);
                    LastWedge=Batches.FindChecked(RoofWedges.Get()).Transforms.Num()-1;
                    PreviousSector=Wedge>0?SectorMember:INDEX_NONE;
                    SectorMember=RoofMembers.Num()-1;
                    if(Wedge>0) if(const auto* Cut=OccupiedCuts.Find(Building->id()))
                        if(Cut->Left.Equals(RoofMembers[PreviousSector].Built,.0001) &&
                           Cut->Right.Equals(RoofMembers[SectorMember].Built,.0001)) HeldSector=SectorMember;
                }
                continue;
            }
            UInstancedStaticMeshComponent* Target=nullptr;
            const bool Gable=Kind==13 || (Kind==17 && (Part->id()>>24)==3);
            switch(Kind) {
                case 1: case 15: Target=Posts; Rotation.Pitch=0; break;
                case 3: Target=Wattle; break;
                case 4: Target=Walls; break;
                case 5: Target=RoofPanels; break;
                case 6: Target=Round?Floors.Get():RectFloors.Get(); if(Scale.Z<=0) Scale.Z=Round?1:.02; break;
                case 7: Target=Hearths; break;
                case 11: Target=Decks; break;
                case 13: Target=Gables; break;
                case 14: Target=Ladders; break;
                case 16: Target=Footings; break;
                case 17: {
                    const FString Material=Part->material_id()?UTF8_TO_TCHAR(Part->material_id()->c_str()):TEXT("");
                    if(Material.Contains(TEXT("stone"))) Target=Gable?StoneGables.Get():StoneWalls.Get();
                    else if(Material.Contains(TEXT("brick"))) Target=Gable?BrickGables.Get():BrickWalls.Get();
                    else Target=Gable?Gables.Get():Walls.Get();
                    break;
                }
                case 18: Target=TileRoofs; break;
                case 19: Target=Decks; break;
                default: Target=Beams; break;
            }
            if(Fallen) {
                const uint32 Seed=uint32(Building->id())*1664525u+Part->id()*1013904223u;
                Rotation=FRotator(0,Seed%360,0);
                if(Kind==1 || Kind==15) { Swap(Scale.X,Scale.Z); Target=Beams; }
                Scale.Z=FMath::Min(Scale.Z,.14);
                Position.Z=GroundAtPlacement(Position.X/100,Position.Y/100)+Scale.Z*50+float(Seed%13);
                Emit(Target,Position,Scale,Rotation,1); ++FailedCount; continue;
            }
            if((Target==RoofPanels || Target==TileRoofs) && Target->GetStaticMesh()) {
                // Frame expansion puts the covering on the same axis as its
                // rafters. Seat the inner face above them, preserving plan span.
                const double Half=Scale.Z*FMath::Abs(Target->GetStaticMesh()->GetBoundingBox().Min.Z);
                const double Cos=FMath::Cos(FMath::DegreesToRadians(Rotation.Pitch));
                Position.Z+=(RafterRadius+Half)/FMath::Max(.1,Cos);
            }
            if(!Round && Target==Walls) Target=FlushWalls;
            if(Kind==13 && !Coated.IsEmpty()) {
                // The frame reports the triangular centroid and the panel centre
                // separately, rounded to cm. Join only installed, coplanar daub
                // within that tolerance. Keep the supplied apex fixed.
                const double Foot=Position.Z-Scale.Z*100./3.;
                const double Apex=Foot+Scale.Z*100.;
                for(const auto& Entry:Coated) {
                    const auto* Panel=Entry.Value;
                    if(Panel->angle()!=Part->angle() || Panel->size()->y()!=Part->size()->y()) continue;
                    const auto* Support=Groups.FindRef(Panel->condition_group());
                    if(Support && Support->state()==w::GroupState::Failed) continue;
                    const FVector Local=Rotation.UnrotateVector(FVector(
                        Panel->at()->x()-Part->at()->x(),Panel->at()->y()-Part->at()->y(),0));
                    if(FMath::Abs(Local.Y)>1.5 ||
                       FMath::Abs(Local.X)+Panel->size()->x()*.5>Part->size()->x()*.5+1.5) continue;
                    const double Seat=Base+Panel->at()->z()+Panel->size()->z()*.5;
                    if(FMath::Abs(Seat-Foot)>1.5 || Seat>=Apex) continue;
                    Scale.Z=(Apex-Seat)*.01;
                    Position.Z=Seat+Scale.Z*100./3.;
                    if(Verify) {
                        WindowFit &= FMath::Abs(Position.Z-Scale.Z*100./3.-Seat)<.001 &&
                                     FMath::Abs(Position.Z+Scale.Z*200./3.-Apex)<.001;
                        ++SeatedGables;
                    }
                    break;
                }
            }
            const auto* Opening=Windows.IsEmpty()?nullptr:Windows.FindRef((Part->id()&0xffff00ffu)|(20u<<8));
            if((Kind==3 || Kind==4 || Kind==17) && !Gable) {
                // The same paid, upright wall that survives the group and
                // cladding filters above. Skip lintels and elevated floors.
                if(!Ruin && FMath::Abs(Position.Z-Scale.Z*50.-Base)<=1. && Scale.X>0.) {
                    const FVector2D Mid=FVector2D(Position)*.01;
                    const FVector2D End=FVector2D(Rotation.Vector())*(Scale.X*.5);
                    WallBases.Add({Mid-End,Mid+End,Scale.Y*.5});
                }
                const bool Cut=Opening && Opening->size();
                const double W=Cut?FMath::Clamp(Opening->size()->x()/100.,0.,Scale.X):0.;
                const double H=Cut?FMath::Clamp(Opening->size()->z()/100.,0.,Scale.Z):0.;
                const double Side=(Scale.X-W)/2,Cap=(Scale.Z-H)/2;
                double Top=Scale.Z;
                if(!Visible) {
                    // Spend the partial member's share by net area. The coat
                    // climbs faster alongside a window and never fills it.
                    const double Area=Coat*(Scale.X*Scale.Z-W*H),Lower=Scale.X*Cap;
                    if(Area<=Lower) Top=Area/Scale.X;
                    else if(Area<Lower+2*Side*H) Top=Cap+(Area-Lower)/(2*Side);
                    else Top=Cap+H+(Area-Lower-2*Side*H)/Scale.X;
                    if(Verify) UE_LOG(LogTemp,Display,
                        TEXT("TCE_ACTIVE_COAT building=%llu part=%u width_cm=%.2f top_cm=%.2f base_cm=%.2f opening=%d"),
                        Building->id(),Part->id(),Scale.X*100.,Top*100.,Position.Z-Scale.Z*50.-Base,Cut?1:0);
                    ++PartialDaub;
                }
                auto Strip=[&](double X,double Width,double Bottom,double End) {
                    const double Height=FMath::Min(Top,End)-Bottom;
                    if(Height<=0 || Width<=0) return;
                    const FVector Local(X*100,0,(2*Bottom+Height-Scale.Z)*50);
                    Emit(Target,Position+Rotation.RotateVector(Local),FVector(Width,Scale.Y,Height),Rotation,Loss);
                    // Only the rising coat provides a working face. Keep both
                    // hands on one flat strip, clear of jamb returns and voids.
                    if(!Visible && Kind==4 && Target==FlushWalls && !RepairGroup && !Ruin &&
                       Width>=.6 && Height>=.38 && End>=Top) {
                        auto& Site=WorkSites.FindOrAdd(Building->id());
                        Site.Centre=FVector2D(Building->centre()->x(),Building->centre()->y());
                        const auto& Flats=Batches.FindChecked(Target).Transforms;
                        if(Site.Wall==INDEX_NONE || Width>Flats[Site.Wall].GetScale3D().X)
                            Site.Wall=Flats.Num()-1;
                    }
                };
                if(Cut && Target==FlushWalls && W>0 && H>0 && Cap>0 && Side>0) {
                    // Remove the return from the flat strip before rolling the
                    // coating around its cut face. No new wood or extra area.
                    const double Depth=Scale.Y;
                    const double Edge=FMath::Min3(Depth,Side,Cap);
                    const double Sill=Cap,Head=Cap+H;
                    const int32 FirstFlat=Batches.FindChecked(FlushWalls.Get()).Transforms.Num();
                    const int32 FirstEdge=Batches.FindChecked(EarthReturns.Get()).Transforms.Num();
                    auto Lip=[&](double X,double Z,double Run,double Width,double Angle) {
                        if(Run<=0 || Width<=0) return;
                        const FVector Offset(X*100,0,(Z-.5*Scale.Z)*100);
                        const FRotator Facing(Angle,Rotation.Yaw,0);
                        Emit(EarthReturns,Position+Rotation.RotateVector(Offset),FVector(Run,Depth,Width),Facing,Loss);
                    };
                    const double Up=FMath::Clamp(Top-Sill,0.,H);
                    for(double Sign:{-1.,1.}) {
                        // Keep the corners solid above and below each jamb.
                        Strip(Sign*(W+Side+Edge)*.5,Side-Edge,0,Scale.Z);
                        const double Inner=Sign*(W+Edge)*.5;
                        Strip(Inner,Edge,0,Sill);
                        Strip(Inner,Edge,Head,Scale.Z);
                        Lip(Inner,Sill+.5*Up,Up,Edge,Sign*90.);
                    }
                    Strip(0,W,0,Sill-Edge);
                    const double Lower=FMath::Clamp(Top-Sill+Edge,0.,Edge);
                    Lip(0,Sill-Edge+.5*Lower,W,Lower,0.);
                    const double Upper=FMath::Clamp(Top-Head,0.,Edge);
                    Lip(0,Head+.5*Upper,W,Upper,180.);
                    Strip(0,W,Head+Edge,Scale.Z);
                    if(Verify) {
                        // Measure in panel coordinates. The actual instance
                        // matrices and surface data are checked after upload.
                        double Drawn=0;
                        auto Check=[&](UInstancedStaticMeshComponent* Pool,int32 From) {
                            const auto& Pieces=Batches.FindChecked(Pool).Transforms;
                            for(int32 I=From;I<Pieces.Num();++I) {
                                const auto& Piece=Pieces[I];
                                const FVector C=Rotation.UnrotateVector(Piece.GetLocation()-Position)*.01;
                                const FQuat Relative=Rotation.Quaternion().Inverse()*Piece.GetRotation();
                                const FVector R=Piece.GetScale3D()*.5;
                                const FVector Half=Relative.GetAxisX().GetAbs()*R.X+
                                    Relative.GetAxisY().GetAbs()*R.Y+Relative.GetAxisZ().GetAbs()*R.Z;
                                const double Mid=C.Z+Scale.Z*.5;
                                const bool Clear=FMath::Abs(C.X)-Half.X>=W*.5-1.e-5 ||
                                    Mid+Half.Z<=Sill+1.e-5 || Mid-Half.Z>=Head-1.e-5;
                                WindowFit &= Clear && FMath::Abs(C.X)+Half.X<=Scale.X*.5+1.e-5 &&
                                    Mid-Half.Z>=-1.e-5 && Mid+Half.Z<=Top+1.e-5 &&
                                    FMath::Abs(C.Y)+FMath::Abs(Half.Y-Depth*.5)<1.e-5;
                                Drawn+=4*Half.X*Half.Z;
                            }
                        };
                        Check(FlushWalls,FirstFlat);
                        Check(EarthReturns,FirstEdge);
                        const double Expected=(Scale.X*Scale.Z-W*H)*(Visible?1.:Coat);
                        MaxWindowError=FMath::Max(MaxWindowError,FMath::Abs(Expected-Drawn)*10000.);
                        WindowFit &= Opening->at() && Opening->angle()==Part->angle() &&
                            WallCentre(Opening)==WallCentre(Part) && Opening->size()->y()==Part->size()->y() &&
                            FMath::Abs(W*100-Opening->size()->x())<.01 && FMath::Abs(H*100-Opening->size()->z())<.01;
                        ++FittedWindows;
                        if(!Visible) ++GrowingWindows;
                    }
                    ++WindowCount;
                } else if(Cut) {
                    for(double Sign:{-1.,1.}) Strip(Sign*(W+Side)/2,Side,0,Scale.Z);
                    Strip(0,W,0,Cap); Strip(0,W,Cap+H,Scale.Z);
                    ++WindowCount;
                } else Strip(0,Scale.X,0,Scale.Z);
            } else if(Kind==19) {
                // A flight's envelope is fitted with level treads, along its authoritative slope.
                const int32 Steps=FMath::Max(1,FMath::CeilToInt(Scale.X*100*FMath::Sin(FMath::DegreesToRadians(Rotation.Pitch))/18));
                for(int32 I=0;I<Steps;++I) {
                    FVector Offset=Rotation.RotateVector(FVector(((I+.5)/Steps-.5)*Scale.X*100,0,0));
                    Emit(Decks,Position+Offset,FVector(Scale.X/Steps,Scale.Y,.06),FRotator(0,Rotation.Yaw,0),Loss);
                }
            } else if(Target==RoofPanels && Covered<1.) {
                // Only the working mat is subdivided. A lower lift can lead
                // the next one by up to one bundle. Solve for the leading
                // edge whose six clipped lengths spend exactly the paid area.
                constexpr int32 Courses=6;
                const FVector Slope=Rotation.RotateVector(FVector::XAxisVector);
                const FVector Y=Rotation.RotateVector(FVector::YAxisVector);
                const FVector Along=(Y|RidgeAxis)<0.?-Y:Y;
                const FVector Start=Position-Along*(Scale.Y*50.)-Slope*(Scale.X*50.);
                const double MatWidth=Part->size()->y(), Run=Part->size()->x();
                const double Step=FMath::Min(38.,MatWidth*.145);
                double Low=0.,High=MatWidth+(Courses-1)*Step;
                for(int32 Iter=0;Iter<40;++Iter) {
                    const double Front=(Low+High)*.5;
                    double Sum=0;
                    for(int32 Row=0;Row<Courses;++Row)
                        Sum+=FMath::Clamp(Front-Row*Step,0.,MatWidth);
                    if(Sum<MatWidth*Courses*Covered) Low=Front;
                    else High=Front;
                }
                double Eave=0,Ridge=0,Area=0,Previous=MatWidth;
                int32 Laid=0;
                auto& Pair=ThatchBays.FindOrAdd(Part->id()>>8,FIntPoint(INDEX_NONE,INDEX_NONE));
                bool Valid=true;
                for(int32 Row=0;Row<Courses;++Row) {
                    const double Length=FMath::Clamp(High-Row*Step,0.,MatWidth);
                    if(Length<1.e-6) break;
                    const FVector BaseEdge=Start+Slope*(Run*Row/Courses);
                    const FVector CentreRow=BaseEdge+Along*(Length*.5)+Slope*(Run*.5/Courses);
                    // Reserve the irregular fringe for the exposed eave.
                    auto* MatPool=Row==0?Target:ThatchCourses.Get();
                    Emit(MatPool,CentreRow,FVector(Run/(100.*Courses),Length*.01,Scale.Z),Rotation,Loss,Row+1);
                    ++Laid;
                    if(Row==0) {
                        Eave=Length;
                        RoofFront=Start+Along*Length;
                        RoofFront.Z=0.;
                        if(Length>=24.) ActivePanel=RoofMembers.Num()-1;
                    }
                    if(Row==Courses-1 && (Part->id()&255u)<2) {
                        Ridge=Length;
                        Pair[Part->id()&1u]=RoofMembers.Num()-1;
                    }
                    if(Verify) {
                        const auto& MatBatch=Batches.FindChecked(MatPool);
                        const auto& T=MatBatch.Transforms.Last();
                        const double Installed=T.GetScale3D().Y*100.;
                        const FVector Corner=T.TransformPosition(FVector(-50,(Y|Along)>0.?-50.:50.,0));
                        Valid &= Corner.Equals(BaseEdge,.001) && Installed<=Previous+.001 &&
                            FMath::Abs(T.GetScale3D().X*100.-Run/Courses)<.001 &&
                            MatBatch.Surface.Last()==float(Row+1);
                        Previous=Installed;
                        Area+=T.GetScale3D().X*100.*Installed;
                    }
                }
                if(Verify) {
                    RenderedArea+=Area;
                    Valid &= Laid>0 && FMath::Abs(Area-MatWidth*Run*Covered)<.01;
                    RoofAreasMatch &= Valid;
                    UE_LOG(LogTemp,Display,TEXT("TCE_THATCH_COURSES_%s id=%llu part=%u laid=%d width_cm=%.3f eave_cm=%.3f ridge_cm=%.3f area_m2=%.5f"),
                        Valid?TEXT("OK"):TEXT("FAILED"),Building->id(),Part->id(),Laid,MatWidth,Eave,Ridge,Area*.0001);
                }
            } else {
                if(Target==Posts) {
                    PostKeys.Emplace(Building->id(),Part->id());
                    if(Round && Home) {
                        // Measure both sides at the doorway plane. The circular
                        // cutaway polygon itself has no gap for the entrance.
                        auto& Door=Entrances.FindChecked(Home->Building);
                        const FVector2D D=FVector2D(Position)-Door.Door;
                        const double Radius=50.*FMath::Max(Scale.X,Scale.Y);
                        if(FMath::Abs(D|Home->Out)<Radius+2.) {
                            const double Across=D^Home->Out;
                            double& Side=Across<0.?Door.Left:Door.Right;
                            Side=FMath::Min(Side,FMath::Abs(Across)-Radius);
                        }
                    }
                    // Only a standing post at this precise socket closes it.
                    const FIntPoint FootXY(Part->at()->x(),Part->at()->y());
                    for(int32 Hole=FirstSocket;Hole<Sockets.Num();++Hole) {
                        if(Sockets[Hole].XY==FootXY) { Sockets[Hole].Filled=true; break; }
                    }
                    if(!Ruin && (Building->stage()==1 || Building->stage()==2) &&
                       Position.Z-Scale.Z*50<Base+55 && Position.Z+Scale.Z*50>Base+145) {
                        auto& Site=WorkSites.FindOrAdd(Building->id());
                        Site.Centre=FVector2D(Building->centre()->x(),Building->centre()->y());
                        Site.Posts.Add(Part->id());
                    }
                }
                Emit(Target,Position,Scale,Rotation,Loss);
                if(Target==RoofPanels && (Part->id()&255u)<2) {
                    auto& Pair=ThatchBays.FindOrAdd(Part->id()>>8,FIntPoint(INDEX_NONE,INDEX_NONE));
                    Pair[Part->id()&1u]=RoofMembers.Num()-1;
                }
                if(Part==ActiveRoof && RoofMember && Scale.Y>=.24)
                    ActivePanel=RoofMembers.Num()-1;
                if(MeasureRoof && Current && Verify) {
                    const auto& Drawn=Batches.FindChecked(Target).Transforms.Last();
                    const FVector D=Drawn.GetScale3D();
                    RenderedArea+=D.X*D.Y*10000.;
                    const FVector Full(Part->at()->x(),Part->at()->y(),0);
                    const FVector Y=Rotation.RotateVector(FVector::YAxisVector);
                    const FVector Along=(Y|RidgeAxis)<0.?-Y:Y;
                    const FVector Start=Full-Along*(Part->size()->y()*.5);
                    const FVector Actual=Drawn.GetLocation()-Along*(D.Y*50.);
                    RoofAreasMatch &= FVector::DistSquared2D(Start,Actual)<.01 &&
                        FMath::Abs(D.X*100.-Part->size()->x())<.01;
                }
            }
            ++PartCount;
            if(Home && (Kind==7 || Target==Posts)) {
                const double Reach=.45+.5*FMath::Max(Scale.X,Scale.Y);
                Home->Places.RemoveAll([&](const FHomePlace& Place) {
                    return FVector2D::DistSquared(Place.Root,FVector2D(Position)/100.)<Reach*Reach;
                });
                if(FVector2D::Distance(Home->Centre,FVector2D(Position)/100.)<Home->Radius+Reach)
                    Home->Obstacles.Emplace(Position.X/100.,Position.Y/100.,Reach);
            }
            if(Kind==7 && !Ruin && Building->door()) {
                FHearthPresentation Light; Light.Household=Building->household(); Light.Hearth=Position+FVector(0,0,25);
                Light.Building=Building->id();
                Light.Slot=Batches.FindChecked(Hearths.Get()).Transforms.Num()-1;
                Light.Grounded=Part->at()->z()==0;
                Light.Loss=Loss;
                Light.Opening=FVector(Building->door()->x()*100,Building->door()->y()*100,Base+Eaves*.4f);
                Light.Direction=FMath::RadiansToDegrees(Building->door_dir()); HearthPresentations.Add(Light);
            }
        }
        // A claim may precede the first dig by days. Only recognise empty
        // dwelling plots while the actual part batches are still empty.
        if(!Ruin && Building->stage()==0 && Progress==0 && PartCount==FirstPart &&
           Building->household() && Building->purpose() && Building->purpose()->string_view()=="dwelling" &&
           Building->plot_min() && Building->plot_size())
            OpenPlots.Add(Building->household(),FOpenPlot{View.Centre*.01,BuildingPlots.Last()});
        if(Sockets.Num()>FirstSocket) {
            // Labour is aggregate. Represent the paid share in design order.
            const float Work=(Sockets.Num()-FirstSocket)*(Building->stage()==0?Progress:1.f);
            for(int32 Hole=FirstSocket;Hole<Sockets.Num();++Hole) {
                auto& Socket=Sockets[Hole];
                if(!Socket.Filled) Socket.Dug=FMath::Clamp(Work-(Hole-FirstSocket),0.f,1.f);
                if(Socket.Dug>0.f && Socket.Dug<1.f && Building->stage()==0) {
                    auto& Site=WorkSites.FindOrAdd(Building->id());
                    Site.Centre=FVector2D(Building->centre()->x(),Building->centre()->y());
                    Site.Excavation=Hole;
                }
            }
            DigSites.Add(FDigSite{Building->id(),FVector2D(Building->centre()->x(),Building->centre()->y())*100.,
                FirstSocket,Sockets.Num(),Building->stage()});
        }
        // Frame part IDs carry a bay byte and a slope index. A fold is
        // the returned ends of the two paid strips, never another part.
        // Keep the partial front and omit the fold when either side falls.
        if(!ThatchBays.IsEmpty()) {
            // Index both pools through RoofMembers. Emitting a fold may grow
            // that array, so copy the two transforms before appending.
            auto MatWear=[&](int32 Index) {
                const auto& Member=RoofMembers[Index];
                return Batches.FindChecked(Member.Pool).Surface[Member.Slot*Member.Pool->NumCustomDataFloats];
            };
            const int32 FirstFold=ThatchFoldsBatch.Transforms.Num();
            double FoldLength=0;
            RoofMember=true;
            for(const auto& Entry:ThatchBays) {
                const auto& Pair=Entry.Value;
                if(Pair[0]==INDEX_NONE || Pair[1]==INDEX_NONE) continue;
                const FTransform A=RoofMembers[Pair[0]].Built;
                const FTransform B=RoofMembers[Pair[1]].Built;
                const FVector Axis=A.GetUnitAxis(EAxis::Y);
                const FVector Slope=A.GetUnitAxis(EAxis::X);
                const FVector TipA=A.TransformPosition(FVector(50,0,0));
                const FVector TipB=B.TransformPosition(FVector(50,0,0));
                const double Shift=(TipB-TipA)|Axis;
                const double HalfA=A.GetScale3D().Y*50., HalfB=B.GetScale3D().Y*50.;
                const double Start=FMath::Max(-HalfA,Shift-HalfB);
                const double End=FMath::Min(HalfA,Shift+HalfB);
                if(End<=Start || Slope.Z<.01 || Slope.Size2D()<.01) continue;
                const FVector Pivot=(TipA+TipB)*.5+Axis*((Start+End-Shift)*.5);
                const double Half=FMath::Min(A.GetScale3D().Z,B.GetScale3D().Z)*.5;
                // In cross section each top plane is z=(half-|x|sin p)/cos p.
                const FVector Fit(3.5*Half/Slope.Z,(End-Start)*.01,Half/Slope.Size2D());
                const float Wear=FMath::Max(MatWear(Pair[0]),MatWear(Pair[1]));
                Emit(ThatchFolds,Pivot,Fit,FRotator(0,A.Rotator().Yaw,0),Wear);
                FoldLength+=End-Start;
                if(Verify) {
                    const FTransform& Fold=ThatchFoldsBatch.Transforms.Last();
                    RoofAreasMatch &= (TipB-TipA-Axis*Shift).Size()<2.5 &&
                        (Axis|B.GetUnitAxis(EAxis::Y))<-.9999 &&
                        (Fold.TransformPosition(FVector(0,-50,0))-TipA-Axis*Start).Size()<1.5 &&
                        (Fold.TransformPosition(FVector(0,50,0))-TipA-Axis*End).Size()<1.5;
                }
            }
            if(Verify) UE_LOG(LogTemp,Display,TEXT("TCE_THATCH_FOLD id=%llu bays=%d folds=%d length_cm=%.3f"),
                Building->id(),ThatchBays.Num(),ThatchFoldsBatch.Transforms.Num()-FirstFold,FoldLength);
        }
        if(WallBases.Num()>FirstBase) {
            if(const auto* Entry=Entrances.Find(Building->id())) {
                const FVector2D Start=Entry->Door*.01;
                const FVector2D Out(FRotator(0.,Entry->Heading,0.).Vector());
                DoorAprons.Add({Start,Start+Out*2.4,0.});
            }
        }
        if(Home) Home->Primary=Home->Upright=Home->Places.Num();
        if(Verify && MeasureRoof) {
            const bool Matches=FMath::Abs(RenderedArea-PaidArea)<.1 && RoofAreasMatch;
            RoofAreasMatch &= Matches;
            UE_LOG(LogTemp,Display,TEXT("TCE_ROOF_WORK_%s id=%llu stage_fraction=%.6f area_m2=%.5f total_m2=%.5f active=%u partial=%d"),
                Matches?TEXT("OK"):TEXT("FAILED"),Building->id(),Progress,RenderedArea*.0001,RoofArea*.0001,
                ActiveRoof?ActiveRoof->id():0,int32(!RoofFront.IsZero()));
        }
        RoofMember=false;
        if(RoofMembers.Num()>FirstRoofMember && Building->outline() && Building->outline()->size()>=3) {
            auto& Roof=RoofFootprints.AddDefaulted_GetRef();
            View.Roof=RoofFootprints.Num()-1;
            Roof.First=FirstRoofMember; Roof.End=RoofMembers.Num(); Roof.Building=Building->id();
            Roof.WallTop=Base+Eaves;
            for(const auto* Point:*Building->outline()) {
                Roof.Outline.Emplace(Point->x(),Point->y());
                Roof.Bounds+=Roof.Outline.Last();
            }
        }
        const bool MendCone=RepairParts && LastWedge==INDEX_NONE && SectorMember!=INDEX_NONE &&
            Building->outline() && Building->outline()->size() && Eaves>0;
        int32 RepairBoard=INDEX_NONE;
        if(!Ruin && (MendCone || Building->stage()==2 || Building->stage()==3) && Building->outline() && Eaves>0) {
            // One temporary staging bay, positioned by the work sequence. It has
            // no effect on paid parts, the household's stores or walking routes.
            const auto* Outline=Building->outline();
            const FVector Centre(Building->centre()->x()*100,Building->centre()->y()*100,0);
            const w::BuildingPart* Work=nullptr;
            if(!WallOrder.IsEmpty()) {
                Work=WallOrder[FMath::Min(WallOrder.Num()-1,FMath::FloorToInt(Progress*WallOrder.Num()))];
            } else if(MeasureRoof) {
                Work=ActiveRoof;
            } else {
                int32 Next=FMath::FloorToInt(Progress*Totals[3]);
                for(auto* Part:*Parts) if(Part->stage()==3 && Part->at() && Part->size() &&
                    Part->kind()!=0 && Part->kind()!=20 && Next--==0) {Work=Part;break;}
            }
            FVector Foot=FVector::ZeroVector,Along=FVector::ZeroVector,Out=FVector::ZeroVector;
            double Best=MAX_dbl;
            // Fit the boards to the low edge of the installed strip. Its
            // overhang and height need not coincide with the nearest wall.
            double EaveZ=0,Inset=12.;
            if(ActivePanel!=INDEX_NONE) {
                const auto& Panel=RoofMembers[ActivePanel].Built;
                Along=Panel.GetRotation().GetAxisY();
                if((Along|RidgeAxis)<0.) Along=-Along;
                Out=-Panel.GetRotation().GetAxisX().GetSafeNormal2D();
                const double StripWidth=Panel.GetScale3D().Y*100.;
                const FVector Edge=Panel.TransformPosition(FVector(-50,0,0))+Along*(StripWidth*.5-Inset);
                EaveZ=Edge.Z;
                Foot=FVector(Edge.X,Edge.Y,0)+Out*58.;
                if(Building->door()) {
                    const FVector Door(Building->door()->x()*100,Building->door()->y()*100,0);
                    // Keep the full board out of the entry lane. Work farther
                    // back on this course only if there is installed cover.
                    const double Offset=(Foot-Door)|Along;
                    if(FMath::Abs((Foot-Door)|Out)<155. && FMath::Abs(Offset)<145.) {
                        const double Shift=145.+Offset;
                        if(Inset+Shift<=StripWidth-12.) {
                            Foot-=Along*Shift;
                            Inset+=Shift;
                        } else ActivePanel=INDEX_NONE;
                    }
                }
                if(ActivePanel!=INDEX_NONE) Best=0.;
            }
            // Recheck door clearance and reach even on a retained seam.
            if(!MendCone && HeldSector!=INDEX_NONE) {
                SectorMember=HeldSector;
                PreviousSector=HeldSector-1;
                LastWedge=RoofMembers[HeldSector].Slot;
            }
            // On an empty platform prefer the last installed seam.
            // Keep the outer cut for a single wedge or a blocked seam.
            if(LastWedge!=INDEX_NONE || MendCone) {
                const auto& Skin=RoofMembers[SectorMember];
                const auto& Sector=Skin.Built;
                const double Radius=Sector.GetScale3D().X*50.;
                EaveZ=Sector.GetLocation().Z-Sector.GetScale3D().Z*50.;
                const FVector Entry=FRotator(0,FMath::RadiansToDegrees(double(Building->door_dir())),0).Vector();
                Out=Sector.GetRotation().GetAxisX();
                if(MendCone) {
                    // The kernel identifies the whole covering. Choose a stable work
                    // position opposite the door. Every sector repeats the
                    // same reed ends, so both hands still meet the cooked rim.
                    const double Turn=FMath::RadiansToDegrees(FMath::Atan2((Out^-Entry).Z,Out|-Entry));
                    Out=Out.RotateAngleAxis(22.5*FMath::RoundToDouble(Turn/22.5),FVector::UpVector);
                    RepairBoard=Batches.FindChecked(Decks).Transforms.Num();
                }
                // Reserve a straight 1.3 m passage. A 1.5 m board extends
                // 75 cm each way, and its inside edge is 28.5 cm from the lip.
                const double Limit=FMath::Asin(FMath::Min(1.,140./(Radius+28.5)));
                const double Offset=FMath::Atan2((Entry^Out).Z,Entry|Out);
                const bool Shifted=FMath::Abs(Offset)<Limit;
                if(!Shifted && PreviousSector!=INDEX_NONE && !MendCone) {
                    // Both members were emitted in this covering's paid prefix.
                    // The newer wedge extends 22.5 degrees back to the older cut.
                    const FVector Seam=RoofMembers[PreviousSector].Built.GetRotation().GetAxisX();
                    if(FMath::Abs(FMath::Atan2((Entry^Seam).Z,Entry|Seam))>=Limit) {
                        NextSector=SectorMember;
                        SectorMember=PreviousSector;
                        Out=Seam;
                    }
                }
                // A diverted platform can face empty space beyond the cut.
                // Leave the worker at the reported site unless both hands fit.
                if(Shifted || Radius<125. || !FMath::IsNearlyEqual(Sector.GetScale3D().X,Sector.GetScale3D().Y,.0001))
                    SectorMember=INDEX_NONE;
                if(Shifted) Out=Entry.RotateAngleAxis(FMath::RadiansToDegrees(Offset>0.?Limit:-Limit),FVector::UpVector);
                Along=FVector(-Out.Y,Out.X,0);
                Foot=Centre+Out*(Radius+58.);
                Best=0.;
                if(Verify) AccessChecks.Add({Batches.FindChecked(Decks).Transforms.Num(),
                    NextSector==INDEX_NONE?LastWedge:RoofMembers[PreviousSector].Slot,
                    MendCone?Skin.Slot:INDEX_NONE,Out,Centre,Entry,Radius,EaveZ,Shifted});
            }
            if(Work && Best==MAX_dbl) for(uint32 I=0;I<Outline->size();++I) {
                const auto* A=Outline->Get(I);
                const auto* B=Outline->Get((I+1)%Outline->size());
                const FVector Start(A->x()*100,A->y()*100,0),End(B->x()*100,B->y()*100,0);
                const FVector Axis=(End-Start).GetSafeNormal();
                const double Length=FVector::Distance(Start,End);
                if(Length<1 || (!Round && Length<150)) continue;
                const FVector Goal=RoofFront.IsZero()?FVector(Work->at()->x(),Work->at()->y(),0):RoofFront;
                const double T=Round?Length*.5:FMath::Clamp((Goal-Start)|Axis,75.,Length-75.);
                const FVector Edge=Start+Axis*T;
                if(Building->door()) {
                    const FVector Door(Building->door()->x()*100,Building->door()->y()*100,0);
                    if(FVector::DistSquared(Edge,Door)<FMath::Square(145.)) continue;
                }
                const double Distance=FVector::DistSquared(Edge,Goal);
                if(Distance>=Best) continue;
                Best=Distance;
                Along=Axis;
                Out=FVector(-Axis.Y,Axis.X,0);
                if(((Edge-Centre)|Out)<0) Out=-Out;
                Foot=Edge+Out*54;
            }
            if(Best<MAX_dbl) {
                FVector Feet[4];
                // Caps support 5 cm boards centred 7 cm higher. Put the
                // eave 122 cm above the worker's soles where grade permits.
                const bool AtEave=ActivePanel!=INDEX_NONE || LastWedge!=INDEX_NONE || MendCone;
                double Top=AtEave?EaveZ-131.5:Base+FMath::Max(80.f,Eaves-110.f);
                for(int32 I=0;I<4;++I) {
                    Feet[I]=Foot+Along*((I&1)?62.:-62.)+Out*((I&2)?23.:-23.);
                    Feet[I].Z=GroundAtPlacement(Feet[I].X/100.,Feet[I].Y/100.)-5.;
                    Top=FMath::Max(Top,Feet[I].Z+(AtEave?22.:50.));
                }
                auto Pole=[&](FVector A,FVector B,double Gauge) {
                    const FVector Span=B-A;
                    Emit(Scaffolds,(A+B)*.5,FVector(Span.Size()/100.,Gauge,Gauge),Span.Rotation());
                    ++PlatformPoles;
                };
                FVector Caps[4];
                for(int32 I=0;I<4;++I) {
                    Caps[I]=FVector(Feet[I].X,Feet[I].Y,Top);
                    Pole(Feet[I],Caps[I],.085);
                    Grounded &= Feet[I].Z<Top && FMath::IsFinite(Feet[I].Z);
                }
                for(int32 I=0;I<2;++I) Pole(Caps[I]-Out*9,Caps[I+2]+Out*9,.09);
                Pole(Feet[2]+FVector(0,0,FMath::Min(19.,(Top-Feet[2].Z)*.25)),Caps[3]-FVector(0,0,9),.065);
                const double ReachZ=EaveZ-Top-9.5;
                if(Verify && ActivePanel!=INDEX_NONE) UE_LOG(LogTemp,Display,
                    TEXT("TCE_ROOF_ACCESS id=%llu panel=%d edge_cm=%.1f reach_cm=%.1f inset_cm=%.1f"),
                    Building->id(),ActivePanel,EaveZ-Base,ReachZ,Inset);
                const bool WorkSector=SectorMember!=INDEX_NONE && ReachZ>=ThatchEave::LowestReachCm;
                if(Verify && (LastWedge!=INDEX_NONE || MendCone) && AssignedSites.Contains(Building->id()))
                    UE_LOG(LogTemp,Display,TEXT("TCE_ROUND_WORK building=%llu board=%d reach_cm=%.2f aligned=%d reachable=%d shared_cut=%d"),
                    Building->id(),Batches.FindChecked(Decks).Transforms.Num(),ReachZ,SectorMember!=INDEX_NONE,WorkSector,
                    WorkSector && NextSector!=INDEX_NONE);
                if((ActivePanel!=INDEX_NONE && ReachZ>=91.) || WorkSector) {
                    auto& Site=WorkSites.FindOrAdd(Building->id());
                    Site.Centre=FVector2D(Centre)/100.;
                    Site.Panel=WorkSector?SectorMember:ActivePanel;
                    Site.RimOut=MendCone?Out:FVector::ZeroVector;
                    Site.NextSector=WorkSector?NextSector:INDEX_NONE;
                    if(Observed==Building->id() && Site.NextSector!=INDEX_NONE)
                        Site.ObservedSectors=FMath::FloorToInt(Progress*16);
                    Site.ReachZ=ReachZ;
                    Site.Inset=Inset;
                    Site.Board=Batches.FindChecked(Decks).Transforms.Num();
                }
                for(double Side:{-1.,1.}) {
                    Emit(Decks,Foot+Out*(15.*Side)+FVector(0,0,Top+7),FVector(1.5,.29,.05),Along.Rotation());
                    ++PlatformBoards;
                }
                ++Platforms;
            }
        }
        if(RepairParts && Building->outline() && Building->outline()->size()) {
            if(RepairBoard==INDEX_NONE) {
                RepairCentre/=RepairParts;
                // Other component groups retain their smaller repair platform.
                FVector Foot=FVector::ZeroVector; double Best=MAX_dbl;
                for(const auto* Point:*Building->outline()) {
                    FVector Candidate(Point->x()*100,Point->y()*100,Base);
                    const double Distance=FVector::DistSquared2D(Candidate,RepairCentre);
                    if(Distance<Best) {Best=Distance;Foot=Candidate;}
                }
                const FVector Centre(Building->centre()->x()*100,Building->centre()->y()*100,Base);
                const FVector Out=(Foot-Centre).GetSafeNormal2D(); Foot+=Out*65;
                const FVector Along(-Out.Y,Out.X,0);
                const float WorkHeight=FMath::Clamp(float(RepairCentre.Z-Base-60),80.f,FMath::Max(100.f,Eaves));
                for(float Side:{-1.f,1.f}) Emit(Scaffolds,Foot+Along*(Side*60)+FVector(0,0,WorkHeight/2),FVector(WorkHeight/100,.075,.075),FRotator(90,0,0));
                Emit(Scaffolds,Foot+FVector(0,0,WorkHeight),FVector(1.4,.5,.08),FRotator(0,Along.Rotation().Yaw,0));
            }
            const auto* RepairCondition=Groups.FindRef(RepairGroup);
            const float Before=RepairCondition?RepairCondition->loss():0;
            UE_LOG(LogTemp,Display,TEXT("TCE_BUILDING_REPAIR id=%llu group=%u progress=%.6f share=%.6f loss_before=%.6f loss_presented=%.6f parts=%d scaffolds=%d boards=%d board=%d"),Building->id(),RepairGroup,RepairProgress,Building->repair_share(),Before,FMath::Max(0.f,Before-Renewed),RepairParts,
                RepairBoard==INDEX_NONE?3:7,RepairBoard==INDEX_NONE?0:2,RepairBoard);
        }
    }
    if(InspectedSite) RefreshSiteLink();
    int32 Changed=0,Instances=0;
    // Roof progress and component wear do not change the ground excluded from vegetation.
    if(BuildingPlots!=PreviousPlots) {
        PlotFoliageDirty=true;
        RoutePlots.Reset();
        for(int32 I=0;I<BuildingPlots.Num();++I) {
            const auto Approach=BuildingPlots[I].ExpandBy(3.);
            const auto Lo=RouteTile(Approach.Min),Hi=RouteTile(Approach.Max);
            for(int32 Y=Lo.Y;Y<=Hi.Y;++Y) for(int32 X=Lo.X;X<=Hi.X;++X)
                RoutePlots.FindOrAdd(FIntPoint(X,Y)).Add(I);
        }
    }
    YardDirty |= OldWalls!=WallBases || OldDoors!=DoorAprons;
    WindowFit &= MaxWindowError<.1;
    if(Verify) UE_LOG(LogTemp,Display,TEXT("TCE_WINDOW_%s coated=%d growing=%d returns=%d max_area_error_cm2=%.5f seated_gables=%d"),
        WindowFit?TEXT("OK"):TEXT("FAILED"),FittedWindows,GrowingWindows,
        Batches.FindChecked(EarthReturns.Get()).Transforms.Num(),MaxWindowError,SeatedGables);
    if(DirectFrames || Verify) UE_LOG(LogTemp,Display,
        TEXT("TCE_FRAME_PREFIX frames=%d posts=%d checked=%d matches=%d"),
        DirectFrames,DirectPosts,FrameChecks,int32(FrameOrderMatches));
    bool BatchesMatch=FrameOrderMatches && WindowFit && Grounded && RoofAreasMatch && PlatformPoles==Platforms*7 && PlatformBoards==Platforms*2;
    if(Verify) UE_LOG(LogTemp,Display,TEXT("TCE_WORK_PLATFORMS bays=%d poles=%d boards=%d"),
                     Platforms,PlatformPoles,PlatformBoards);
    // A new post in an early house must not move every later house in the buffer.
    // Reserve surviving slots first, then fill holes and append in emission order.
    // Fallen posts use the debris pool. A repair can put them back into any free slot.
    auto& Timber=Batches.FindChecked(Posts.Get());
    const int32 PostCount=PostKeys.Num();
    check(PostCount==Timber.Transforms.Num() && Timber.Surface.Num()==PostCount);
    int32 Kept=PostCount;
    if(LastPostKeys!=PostKeys) {
        Kept=0;
        PostOrder.Init(INDEX_NONE,PostCount);
        TBitArray<> Taken(false,PostCount);
        for(int32 I=0;I<PostCount;++I) {
            const int32* Old=PostSlots.Find(PostKeys[I]);
            if(Old && *Old<PostCount && !Taken[*Old]) {
                PostOrder[I]=*Old;
                Taken[*Old]=true;
                ++Kept;
            }
        }
        // Growth alone leaves every old entry in place. A removal needs compaction.
        if(Kept!=PostSlots.Num()) PostSlots.Reset();
        const bool Reindex=PostSlots.IsEmpty();
        PostSlots.Reserve(PostCount);
        int32 FreeSlot=0;
        for(int32 I=0;I<PostCount;++I) {
            if(PostOrder[I]==INDEX_NONE) {
                while(Taken[FreeSlot]) ++FreeSlot;
                PostOrder[I]=FreeSlot++;
            } else if(!Reindex) continue;
            PostSlots.Add(PostKeys[I],PostOrder[I]);
        }
        LastPostKeys=MoveTemp(PostKeys);
    }
    FBatch Ordered;
    Ordered.Transforms.SetNumUninitialized(PostCount);
    Ordered.Surface.SetNumUninitialized(PostCount);
    for(int32 I=0;I<PostCount;++I) {
        const int32 Slot=PostOrder[I];
        Ordered.Transforms[Slot]=Timber.Transforms[I];
        Ordered.Surface[Slot]=Timber.Surface[I];
    }
    if(Verify) {
        BatchesMatch &= PostSlots.Num()==PostCount;
        for(int32 I=0;I<PostCount;++I) {
            const int32 Slot=PostSlots.FindChecked(LastPostKeys[I]);
            BatchesMatch &= Ordered.Transforms[Slot].ToMatrixWithScale()==Timber.Transforms[I].ToMatrixWithScale()
                && Ordered.Surface[Slot]==Timber.Surface[I];
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_POST_SLOTS count=%d kept=%d"),PostCount,Kept);
    }
    Timber=MoveTemp(Ordered);
    int32 DirtyPools=0,SurfaceWrites=0,Added=0,Removed=0;
    for(auto& Pair:Batches) {
        auto* Pool=Pair.Key;
        const auto& Batch=Pair.Value;
        const int32 Before=Pool->GetInstanceCount(),Count=Batch.Transforms.Num();
        const int32 Stride=Pool->NumCustomDataFloats;
        check(Batch.Surface.Num()==Count*Stride);
        Instances+=Count;
        bool Dirty=Before!=Count;
        // Indices address places in this mesh batch. Keep the common prefix, even when
        // a building adds a part in the middle: compare and update its shifted suffix.
        if(Count<Before) {
            if(Count==0) Pool->ClearInstances();
            else {
                TArray<int32> Tail;
                Tail.Reserve(Before-Count);
                for(int32 I=Before-1;I>=Count;--I) Tail.Add(I);
                Pool->RemoveInstances(Tail,true);
            }
            Removed+=Before-Count;
        } else if(Count>Before) {
            if(Before==0) Pool->AddInstances(Batch.Transforms,false,false,false);
            else {
                TArray<FTransform> Tail(Batch.Transforms.GetData()+Before,Count-Before);
                Pool->AddInstances(Tail,false,false,false);
            }
            Added+=Count-Before;
        }
        for(int32 I=0;I<FMath::Min(Before,Count);++I) {
            // Unreal stores a local matrix. Comparing that representation also preserves
            // the sign and orientation of flattened debris and near-zero thickness parts.
            if(Pool->PerInstanceSMData[I].Transform!=Batch.Transforms[I].ToMatrixWithScale()) {
                Pool->UpdateInstanceTransform(I,Batch.Transforms[I],false,false,true);
                ++Changed;
                Dirty=true;
            }
        }
        if(Count && FMemory::Memcmp(Pool->PerInstanceSMCustomData.GetData(),Batch.Surface.GetData(),Batch.Surface.Num()*sizeof(float))) {
            const TConstArrayView<float> SurfaceValues(Batch.Surface);
            for(int32 I=0;I<Count;++I) {
                const auto Values=SurfaceValues.Slice(I*Stride,Stride);
                if(FMemory::Memcmp(&Pool->PerInstanceSMCustomData[I*Stride],Values.GetData(),Stride*sizeof(float))) {
                    Pool->SetCustomData(I,Values,false);
                    ++SurfaceWrites;
                    Dirty=true;
                }
            }
        }
        if(Dirty) {
            // UE 5.8 tracks per-instance changes. Keep the existing scene proxy.
            Pool->MarkRenderInstancesDirty();
            ++DirtyPools;
        }
        if(Verify) {
            const bool SizeMatches=Pool->GetInstanceCount()==Count && Pool->PerInstanceSMCustomData.Num()==Batch.Surface.Num();
            BatchesMatch &= SizeMatches;
            if(SizeMatches) {
                if(Count) BatchesMatch &= FMemory::Memcmp(Pool->PerInstanceSMCustomData.GetData(),Batch.Surface.GetData(),Batch.Surface.Num()*sizeof(float))==0;
                for(int32 I=0;I<Count;++I) BatchesMatch &= Pool->PerInstanceSMData[I].Transform==Batch.Transforms[I].ToMatrixWithScale();
            }
        }
    }
    if(Verify) {
        bool Access=true;
        int32 Shifted=0,Low=0;
        double MaxGapError=0;
        for(const auto& C:AccessChecks) {
            FTransform Inner,Outer,Sector;
            if(!Decks->GetInstanceTransform(C.Board,Inner) || !Decks->GetInstanceTransform(C.Board+1,Outer) ||
               !(C.Whole!=INDEX_NONE?Roofs->GetInstanceTransform(C.Whole,Sector):
                 RoofWedges->GetInstanceTransform(C.Wedge,Sector))) { Access=false; break; }
            if(C.Whole!=INDEX_NONE) {
                const FVector Local=Sector.GetRotation().UnrotateVector(C.Bearing);
                const double Phase=FMath::Atan2(Local.Y,Local.X)/(ThatchEave::Segments*ThatchEave::Step);
                Access &= FMath::Abs(Phase-FMath::RoundToDouble(Phase))<.0001 &&
                    FMath::Abs(Sector.GetScale3D().X*50.-C.Radius)<.1 && (C.Entry|C.Bearing)<-.97;
                Sector.SetRotation(C.Bearing.Rotation().Quaternion());
            }
            const FVector Radial=(Inner.GetLocation()-C.Centre).GetSafeNormal2D();
            const double Reach=C.Height-Inner.GetLocation().Z-2.5;
            Low+=Reach<91.;
            Shifted+=C.Shifted;
            Access &= Reach<=122.1 && (C.Shifted || (Radial|Sector.GetRotation().GetAxisX())>.99999);
            for(const FTransform* Board:{&Inner,&Outer}) {
                const FVector Offset=Board->GetLocation()-C.Centre;
                const double Gap=Board==&Inner?43.:73.;
                MaxGapError=FMath::Max(MaxGapError,FMath::Abs(Offset.Size2D()-C.Radius-Gap));
                Access &= FMath::Abs(Board->GetRotation().GetAxisX()|Radial)<.0001;
                // In front of the door even the nearest corner must clear the lane.
                if((Offset|C.Entry)>0.) {
                    const double Extent=75.*FMath::Abs(Radial|C.Entry)+14.5*FMath::Abs((Radial^C.Entry).Z);
                    Access &= FMath::Abs((Offset^C.Entry).Z)-Extent>=64.9;
                }
            }
        }
        Access &= MaxGapError<.1;
        BatchesMatch &= Access;
        UE_LOG(LogTemp,Display,TEXT("TCE_ROUND_ACCESS_%s bays=%d diverted=%d low=%d max_error_cm=%.4f"),
            Access?TEXT("OK"):TEXT("FAILED"),AccessChecks.Num(),Shifted,Low,MaxGapError);
        // Read actual retained instances. Undo the normal offset before comparing
        // the roof at the wall line with the top of the saved posts.
        bool Fits=ThatchCrowns->GetInstanceCount()==ConeChecks.Num() && ThatchCrowns->GetStaticMesh();
        // Test the delivered material inputs against the drawn profile.
        // A sector samples the circumference of the entire roof.
        auto ScaleFits=[](const UInstancedStaticMeshComponent* Pool,int32 I,const FTransform& T) {
            const int32 Stride=Pool->NumCustomDataFloats,Start=I*Stride;
            if(Stride!=6 || !Pool->PerInstanceSMCustomData.IsValidIndex(Start+5)) return false;
            const float* Data=Pool->PerInstanceSMCustomData.GetData()+Start;
            const FVector S=T.GetScale3D();
            const double R=Data[1]*54./(2.*PI),L=Data[2]*54.;
            return Data[4]==1.f && Data[5]==0.f && L>=R && R>0.
                && FMath::Abs(R-S.X*50.)<.01
                && FMath::Abs(L-FVector2D(S.X*50.,S.Z*100.).Size())<.01;
        };
        // The same world azimuth must sample the same bundle on a wedge
        // and on the completed skin, even at the last wrap.
        for(int32 I=0;Fits && I<RoofWedges->GetInstanceCount();++I) {
            FTransform Wedge;
            const int32 Offset=I*RoofWedges->NumCustomDataFloats+3;
            Fits=RoofWedges->GetInstanceTransform(I,Wedge) && RoofWedges->PerInstanceSMCustomData.IsValidIndex(Offset);
            if(Fits) {
                const double Turns=Wedge.Rotator().Yaw/360.+RoofWedges->PerInstanceSMCustomData[Offset];
                Fits=FMath::Abs(Turns-FMath::RoundToDouble(Turns))<.00001 && ScaleFits(RoofWedges.Get(),I,Wedge);
            }
        }
        double MaxPitchError=0,MaxWallError=0;
        TSet<FIntPoint> Profiles;
        TSet<int32> Pitches,WallHeights;
        for(int32 I=0;Fits && I<ConeChecks.Num();++I) {
            const auto& C=ConeChecks[I];
            FTransform Skin,Cap;
            if(!Roofs->GetInstanceTransform(C.Skin,Skin) || !ThatchCrowns->GetInstanceTransform(I,Cap)) {
                Fits=false; break;
            }
            const FVector S=Skin.GetScale3D(),K=Cap.GetScale3D();
            const FVector Tip=Skin.TransformPosition(FVector(0,0,50));
            const double Grade=2.*S.Z/S.X;
            const double PitchDeg=FMath::RadiansToDegrees(FMath::Atan(Grade));
            const double DrawnWall=Tip.Z-(S.Z*100.-C.Rise)-C.WallRadius*Grade;
            MaxPitchError=FMath::Max(MaxPitchError,FMath::Abs(PitchDeg-C.Pitch));
            MaxWallError=FMath::Max(MaxWallError,FMath::Abs(DrawnWall-C.Ground-C.Eave));
            const int32 WearIndex=I*ThatchCrowns->NumCustomDataFloats;
            Fits &= ScaleFits(Roofs.Get(),C.Skin,Skin) && Tip.Equals(Cap.GetLocation(),.02) && K.X>0 && FMath::Abs(K.Z/K.X-Grade)<.0001
                && FMath::Abs((Tip.Z-C.Apex)-(S.X*50.-C.Radius)*Grade)<.02
                && ThatchCrowns->PerInstanceSMCustomData.IsValidIndex(WearIndex)
                && ThatchCrowns->PerInstanceSMCustomData[WearIndex]==C.Wear;
            Profiles.Add(FIntPoint(FMath::RoundToInt(C.Radius),FMath::RoundToInt(C.Rise)));
            Pitches.Add(FMath::RoundToInt(C.Pitch*100));
            WallHeights.Add(FMath::RoundToInt(C.Eave));
        }
        Fits &= MaxPitchError<.15 && MaxWallError<2.;
        BatchesMatch &= Fits;
        UE_LOG(LogTemp,Display,TEXT("TCE_CONES_%s whole=%d profiles=%d pitches=%d eaves=%d max_pitch_deg=%.4f max_wall_cm=%.3f wedges=%d"),
            Fits?TEXT("OK"):TEXT("FAILED"),ConeChecks.Num(),Profiles.Num(),Pitches.Num(),WallHeights.Num(),MaxPitchError,MaxWallError,RoofWedges->GetInstanceCount());
    }
    if(Verify) UE_LOG(LogTemp,Display,TEXT("TCE_WATTLE tiles=%d enclosed=%d coating=%d"),Wattle->GetInstanceCount(),Enclosed,PartialDaub);
    if(Verify) UE_LOG(LogTemp,Display,TEXT("TCE_BUILDING_BATCH_%s instances=%d pools=%d"),BatchesMatch?TEXT("OK"):TEXT("FAILED"),Instances,Batches.Num());
    Changed+=Added+Removed;
    UE_LOG(LogTemp,Display,TEXT("TCE_BUILDING_PARTS rendered=%d instances=%d failed=%d openings=%d changed=%d buildings=%d ms=%.3f dirty_pools=%d surface_writes=%d added=%d removed=%d"),PartCount,Instances,FailedCount,WindowCount,Changed,Data->buildings()?Data->buildings()->size():0,(FPlatformTime::Seconds()-Started)*1000,DirtyPools,SurfaceWrites,Added,Removed);
}

void AObserverScene::DrawHearthLight(bool Night) {
    if(HearthLights.Num()==0) for(int32 I=0;I<8;++I) {
        auto* Light=NewObject<UPointLightComponent>(this);
        Light->SetupAttachment(RootComponent); Light->SetMobility(EComponentMobility::Movable);
        Light->SetCastShadows(false); Light->SetIntensity(180); Light->SetAttenuationRadius(600);
        Light->SetLightColor(FLinearColor(1,.34f,.07f)); Light->RegisterComponent(); HearthLights.Add(Light);
    }
    TArray<FTransform> Coal,Openings;
    LitHearths=0;
    bool LitBed=false;
    int32 Active=0;
    // Reserve one of the existing eight lights only for a supplied bed in view.
    const auto* Selected=FittedHearth==INDEX_NONE?nullptr:HearthPresentations.FindByPredicate(
        [this](const FHearthPresentation& H){ return H.Slot==FittedHearth; });
    if(Selected && Night && HouseholdFuel.FindRef(Selected->Household)>0) {
        HearthLights[0]->SetWorldLocation(BedCentre+FVector(0,0,28));
        HearthLights[0]->SetVisibility(true);
        Active=1;
        LitBed=true;
    }
    if(FittedHearth!=INDEX_NONE && InteriorHearth->IsMeshSectionVisible(1)!=LitBed)
        InteriorHearth->SetMeshSectionVisible(1,LitBed);
    for(const FHearthPresentation& Hearth:HearthPresentations) {
        if(!Night || HouseholdFuel.FindRef(Hearth.Household)<=0) continue;
        ++LitHearths;
        if(&Hearth==Selected) continue;
        Coal.Add(FTransform(FRotator::ZeroRotator,Hearth.Hearth,FVector(.25,.25,.08)));
        // Keep luminous cards out of nearby doorways and entrance views.
        if(FVector::DistSquared2D(Hearth.Opening,Focus)>FMath::Square(1800.)) {
            const FRotator Facing(0,Hearth.Direction,0);
            Openings.Add(FTransform(FRotator(0,Hearth.Direction-90,0),Hearth.Opening-Facing.Vector()*10,FVector(.55,.015,.7)));
        }
        if(Active<HearthLights.Num() && FVector::DistSquared2D(Hearth.Hearth,Focus)<FMath::Square(15000.)) {
            HearthLights[Active]->SetWorldLocation(Hearth.Hearth); HearthLights[Active++]->SetVisibility(true);
        }
    }
    for(int32 I=Active;I<HearthLights.Num();++I) HearthLights[I]->SetVisibility(false);
    auto Update=[](UInstancedStaticMeshComponent* Pool,TArray<FTransform>& Values,TArray<FTransform>& Previous) {
        if(Pool->GetInstanceCount()!=Values.Num()) {
            Pool->ClearInstances();
            if(!Values.IsEmpty()) Pool->AddInstances(Values,false,false,false);
        } else {
            int32 I=0;
            while(I<Values.Num() && Previous.IsValidIndex(I) && Previous[I].Equals(Values[I])) ++I;
            if(I==Values.Num()) return;
            Pool->BatchUpdateInstancesTransforms(0,Values,false,true,true);
        }
        Previous=MoveTemp(Values);
    };
    Update(Embers,Coal,LastCoal);
    Update(WindowGlows,Openings,LastOpenings);
}
