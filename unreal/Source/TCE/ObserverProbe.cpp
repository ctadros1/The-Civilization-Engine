#include "ObserverMode.h"
#include "SheafGrip.h"
#include "KernelTerrainSurface.h"
#include "RiverRibbon.h"
#include "FrameConstructionOrder.h"
#include "ThatchEave.h"
#include "ProceduralMeshComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Misc/CommandLine.h"
#include "Misc/FileHelper.h"
#include "Misc/Parse.h"
#include "HAL/PlatformMisc.h"
#include "HAL/IConsoleManager.h"
#include "Misc/Paths.h"
#include "Engine/World.h"
#include "Engine/Texture2D.h"
#include "Engine/StaticMesh.h"
#include "HAL/PlatformProcess.h"
#include "GameFramework/PlayerController.h"
#include "UnrealClient.h"
#include "Materials/MaterialInstanceDynamic.h"

void AObserverScene::SampleCraft() {
    auto& Trace=CraftTrace;
    const auto* Site=SiteViews.Find(InspectedSite);
    if(!Site || !Site->Roofed || !Site->Places || WorkSiteRev!=BuildingRev) return;
    const auto* P=People.FindByPredicate([&](const FWalker& Person){ return Person.Id==Trace.Id; });
    if(!P || P->Asleep || P->Trip || P->BlockUntilMinute || P->Action!=uint8(tce::wire::PersonAction::Making) ||
       !P->Pos.Equals(Site->Centre/100.,.05) || Carried.FindRef(P->Id).Kg>.01f ||
       !RigHistory.Owners.IsValidIndex(P->RiseRig) || RigHistory.Owners[P->RiseRig]!=P->Id) return;
    const double Size=FMath::Clamp(P->Age/16.f,.45f,1.f);
    FTransform Tunic;
    if(!Tunics->GetInstanceTransform(P->RiseRig,Tunic,true) || Tunic.ContainsNaN()) { Trace.Error=MAX_dbl; return; }
    FVector Hands[2];
    FTransform Grip[2];
    for(int32 Side=0;Side<2;++Side) {
        const int32 Arm=4*P->RiseRig+2*Side+1;
        FTransform Upper,Lower,Palm;
        if(!UpperLimbs->GetInstanceTransform(Arm,Upper,true) || !LowerLimbs->GetInstanceTransform(Arm,Lower,true) ||
           !(Side?RightHands:LeftHands)->GetInstanceTransform(P->RiseRig,Palm,true) ||
           Upper.ContainsNaN() || Lower.ContainsNaN() || Palm.ContainsNaN()) { Trace.Error=MAX_dbl; return; }
        // The shoulder pivot must be inside the tunic's 41.4–47 cm
        // band (minimum radii 11.4 and 21.6 cm in garment space).
        const FVector Pivot=Tunic.InverseTransformPosition(Upper.TransformPosition(FVector(0,0,-50)));
        if(Pivot.Z<41.4 || Pivot.Z>47. || FMath::Square(Pivot.X/11.4)+FMath::Square(Pivot.Y/21.6)>=1.)
            Trace.Error=MAX_dbl;
        if(P->CoreSlot!=INDEX_NONE && Side!=P->SupportHand) {
            const double Cosine=FVector::DotProduct(Lower.GetRotation().GetAxisZ(),Palm.GetRotation().GetAxisZ());
            Trace.PeakWrist=FMath::Max(Trace.PeakWrist,FMath::RadiansToDegrees(FMath::Acos(FMath::Clamp(Cosine,-1.,1.))));
        }
        const auto* Hand=Side?RightHands.Get():LeftHands.Get();
        if(!Hand->GetMaterial(0) || Hand->GetMaterial(0)->GetName()!=TEXT("HandMaterial") ||
           !Hand->PerInstanceSMCustomData.IsValidIndex(HandStride*P->RiseRig+1) ||
           Hand->PerInstanceSMCustomData[HandStride*P->RiseRig+1]!=0.f) { Trace.Error=MAX_dbl; return; }
        const float Bend=Hand->PerInstanceSMCustomData[HandStride*P->RiseRig];
        if(Side==P->SupportHand) {
            if(Bend<.72f || Bend>1.f) Trace.Error=MAX_dbl;
            Trace.Grip=Bend;
        } else if(Bend!=0.f) Trace.Error=MAX_dbl;
        Grip[Side]=Palm;
        Hands[Side]=Palm.GetLocation();
        Trace.Gap=FMath::Max3(Trace.Gap,FVector::Distance(Upper.TransformPosition(FVector(0,0,50)),
            Lower.TransformPosition(FVector(0,0,-50))),FVector::Distance(Hands[Side],Lower.TransformPosition(FVector(0,0,50))));
        Trace.Error=FMath::Max3(Trace.Error,FMath::Abs(Upper.GetScale3D().Z*100./Size-32.),
            FMath::Abs(Lower.GetScale3D().Z*100./Size-32.));
    }
    if(P->CoreSlot!=INDEX_NONE) {
        const int32 Support=P->SupportHand;
        FTransform Core;
        if((Support!=0 && Support!=1) || !Toolstones->GetStaticMesh() ||
           !Toolstones->GetInstanceTransform(P->CoreSlot,Core,true) || Core.ContainsNaN()) {
            Trace.Error=MAX_dbl;
            return;
        }
        const auto Bounds=Toolstones->GetStaticMesh()->GetBoundingBox();
        const double Scale=Core.GetScale3D().Z/Size;
        const double MaterialKg=.30*Scale*Scale*Scale;
        if(FMath::Abs(MaterialKg-FMath::Min(.30,double(P->FlintKg)))>.0001) Trace.Error=MAX_dbl;
        Trace.Mass=MaterialKg;
        const FVector Bottom=Core.TransformPosition(FVector(0.,0.,Bounds.Min.Z));
        const FVector Top=Core.TransformPosition(FVector(0.,0.,Bounds.Max.Z));
        const FVector Pad=Grip[Support].TransformPosition(FVector(2.,0.,0.));
        const FVector Tip=Grip[1-Support].TransformPosition(FVector(1.8,Support?1.08:-1.08,11.2));
        Trace.Closest=FMath::Min(Trace.Closest,FVector::Distance(Tip,Top)/Size);
        const double Distance=FVector::DotProduct(Tip-Top,Core.GetRotation().GetAxisZ())/Size;
        Trace.SupportError=FMath::Max(Trace.SupportError,FVector::Distance(Pad,Bottom)/Size);
        Trace.MinTip=FMath::Min(Trace.MinTip,Distance);
        Trace.MaxTip=FMath::Max(Trace.MaxTip,Distance);
        ++Trace.Cores;
    }
    const double WristZ=(FMath::Max(Hands[0].Z,Hands[1].Z)-DisplayedGround(P->Pos.X,P->Pos.Y)*100.)/Size;
    Trace.High=FMath::Max(Trace.High,WristZ);
    Trace.Low=FMath::Min(Trace.Low,WristZ);
    Trace.Nearest=FMath::Min(Trace.Nearest,FVector::Distance(Hands[0],Hands[1])/Size);
    ++Trace.Samples;
}

void AObserverScene::CheckSiteView() const {
    const auto* Site=SiteViews.Find(InspectedSite);
    if(!Site) { UE_LOG(LogTemp,Error,TEXT("TCE_INSPECT_FAILED missing site")); return; }
    const auto* Other=SiteViews.Find(RelatedSite);
    bool Exact=!FollowId && !EntranceId && FVector2D(Focus).Equals(Site->Centre,.01) &&
        (!RelatedSite || (Other && Site->Firm && Other->Firm==Site->Firm && InspectedSite!=RelatedSite)) &&
        (Site->Roofed?(Site->Roof!=INDEX_NONE && OpenRoof==Site->Roof):OpenRoof==INDEX_NONE);
    int32 Hidden=0;
    for(const auto& Roof:RoofFootprints) {
        const bool Hide=Site->Roofed && Roof.Building==InspectedSite;
        for(int32 I=Roof.First;I<Roof.End;++I) {
            const auto& Member=RoofMembers[I];
            FTransform Expected=Member.Built;
            if(Hide) { Expected.SetScale3D(FVector::ZeroVector); ++Hidden; }
            Exact &= Member.Pool->PerInstanceSMData.IsValidIndex(Member.Slot) &&
                Member.Pool->PerInstanceSMData[Member.Slot].Transform==Expected.ToMatrixWithScale();
        }
    }
    Exact &= (Hidden>0)==Site->Roofed;
    if(Site->Firm) {
        const auto& S=FirmSample;
        const bool Valid=S.Id==Site->Firm && S.Revision==FirmsRev && S.Replies>0 && !S.Failed &&
            (!Paused || S.Sampled==Minute) && WorkSiteRev==BuildingRev;
        UE_LOG(LogTemp,Display,TEXT("TCE_FIRM_%s site=%llu firm=%llu hands=%d equipment=%d open=%d replies=%d %s"),
            Valid?TEXT("OK"):TEXT("PENDING"),InspectedSite,S.Id,S.Hands,S.Tools,int32(S.Open),S.Replies,*FirmSummary());
    }
    if(CraftTrace.Id) {
        const auto& C=CraftTrace;
        const bool Valid=C.Samples>12 && C.High-C.Low>20. && C.Error<.1 && C.Gap<.1 && C.Nearest>15.;
        if(C.Cores) {
            const bool Fitted=C.Cores==C.Samples && C.SupportError<.1 && C.MinTip>=-.1 && C.MinTip<.2 && C.MaxTip>15. &&
                C.PeakWrist<40. && C.Closest<.2;
            UE_LOG(LogTemp,Display,TEXT("TCE_CORE_%s person=%llu samples=%d pad_cm=%.4f near_cm=%.4f far_cm=%.2f closest_cm=%.4f wrist_deg=%.2f kg=%.3f grip=%.3f"),
                Fitted?TEXT("OK"):TEXT("FAILED"),C.Id,C.Cores,C.SupportError,C.MinTip,C.MaxTip,C.Closest,C.PeakWrist,C.Mass,C.Grip);
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_CRAFT_%s person=%llu site=%llu samples=%d excursion_cm=%.2f gap_cm=%.4f length_error_cm=%.4f nearest_cm=%.2f"),
            Valid?TEXT("OK"):TEXT("FAILED"),C.Id,InspectedSite,C.Samples,C.Samples?C.High-C.Low:0.,C.Gap,C.Error,C.Nearest);
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_INSPECT_%s id=%llu firm=%llu related=%llu stage=%u places=%u roofed=%d hidden=%d area=%.2f %s"),
        Exact?TEXT("OK"):TEXT("FAILED"),InspectedSite,Site->Firm,RelatedSite,uint32(Site->Stage),Site->Places,
        int32(Site->Roofed),Hidden,Site->Area,*SiteSummary());
}

// Check the emitted transforms against physics as well as the mesh-height sampler.
// Collision is cooked only around TerrainLodFocus; distant crowns have no physics mesh.
bool AObserverScene::CheckPlantContact() const {
    bool Valid=true;
    auto Pools=GroundCoverPools();
    Pools.Append(WoodlandPools());
    Pools.Append({StandingStems.Get(),LeafyStems.Get(),FallenWood.Get(),ThatchingGrass.Get()});
    for(auto* Pool:Pools) {
        TArray<FVector> Near;
        double OldGap=0,RootError=0,PhysicsError=0;
        int32 Corrected=0;
        for(int32 I=0;I<Pool->GetInstanceCount();++I) {
            FTransform Pose;
            if(!Pool->GetInstanceTransform(I,Pose,true)) {Valid=false; continue;}
            const FVector Root=Pose.GetLocation();
            const double X=Root.X/100,Y=Root.Y/100;
            const double Gap=FMath::Abs(Root.Z-Ground(X,Y)*100);
            OldGap=FMath::Max(OldGap,Gap);
            Corrected+=Gap>3.;
            RootError=FMath::Max(RootError,FMath::Abs(Root.Z-DisplayedGround(X,Y)*100));
            if(FVector::DistSquared2D(Root,TerrainLodFocus)<FMath::Square(6000.)) Near.Add(Root);
        }
        const int32 Traces=FMath::Min(24,Near.Num());
        bool Hits=true;
        for(int32 N=0;N<Traces;++N) {
            const FVector Root=Near[N*Near.Num()/Traces];
            FHitResult Hit;
            const FVector Vertical(0,0,1000.);
            if(!GetWorld()->LineTraceSingleByChannel(Hit,Root+Vertical,Root-Vertical,ECC_Visibility) ||
                !Hit.GetComponent() || !Hit.GetComponent()->ComponentHasTag(TEXT("TCE_Terrain"))) { Hits=false; continue; }
            PhysicsError=FMath::Max(PhysicsError,FMath::Abs(Hit.ImpactPoint.Z-Root.Z));
        }
        const bool Fits=RootError<.15 && Hits && PhysicsError<.5;
        UE_LOG(LogTemp,Display,TEXT("TCE_PLANT_CONTACT_%s pool=%s count=%d corrected_gt3cm=%d max_correction_cm=%.3f mesh_error_cm=%.3f traces=%d collision_error_cm=%.3f"),
            Fits?TEXT("OK"):TEXT("FAILED"),*Pool->GetName(),Pool->GetInstanceCount(),Corrected,OldGap,RootError,Traces,PhysicsError);
        Valid &= Fits;
    }
    // Check the transforms the renderer retained against the kernel patch beneath each root.
    const UStaticMesh* Tuft=ThatchingGrass->GetStaticMesh();
    bool ThatchValid=Tuft && ThatchingGrass->GetMaterial(0)==Grass->GetMaterial(0);
    int32 InFocusPatch=0;
    double HighestCm=0,LowestCm=MAX_dbl;
    for(int32 I=0;ThatchValid && I<ThatchingGrass->GetInstanceCount();++I) {
        FTransform Pose;
        if(!ThatchingGrass->GetInstanceTransform(I,Pose,true) || StockSideM<=0) { ThatchValid=false; break; }
        const FVector2D Root=FVector2D(Pose.GetLocation())/100.;
        const FIntPoint Patch(FMath::FloorToInt(Root.X/StockSideM),FMath::FloorToInt(Root.Y/StockSideM));
        const FIntPoint Local=Patch-StockOrigin;
        if(Local.X<0 || Local.Y<0 || Local.X>=StockSize.X || Local.Y>=StockSize.Y) { ThatchValid=false; break; }
        const int32 Index=Local.Y*StockSize.X+Local.X;
        ThatchValid=ThatchDensity.IsValidIndex(Index) && ThatchDensity[Index]>0;
        const double HeightCm=Tuft->GetBoundingBox().GetSize().Z*Pose.GetScale3D().Z;
        HighestCm=FMath::Max(HighestCm,HeightCm);
        LowestCm=FMath::Min(LowestCm,HeightCm);
        ThatchValid &= HeightCm>80 && HeightCm<225 && ThatchingGrass->PerInstanceSMCustomData.IsValidIndex(I)
            && ThatchingGrass->PerInstanceSMCustomData[I]>=0 && ThatchingGrass->PerInstanceSMCustomData[I]<=1;
        InFocusPatch+=Patch.X==FMath::FloorToInt(Focus.X/(100.*StockSideM)) && Patch.Y==FMath::FloorToInt(Focus.Y/(100.*StockSideM));
        const FBox Bounds=Tuft->GetBoundingBox().TransformBy(Pose).ExpandBy(12.);
        const FBox2D Foot(FVector2D(Bounds.Min)/100.,FVector2D(Bounds.Max)/100.);
        for(const auto& Plot:FieldPlots) ThatchValid &= !Plot.Intersect(Foot);
        for(const auto& Plot:BuildingPlots) ThatchValid &= !Plot.Intersect(Foot);
        for(const auto& Plot:EarthworkPlots) ThatchValid &= !Plot.Intersect(Foot);
        for(int32 Y=FMath::FloorToInt(Foot.Min.Y/Cell);Y<=FMath::FloorToInt(Foot.Max.Y/Cell);++Y)
            for(int32 X=FMath::FloorToInt(Foot.Min.X/Cell);X<=FMath::FloorToInt(Foot.Max.X/Cell);++X)
                ThatchValid &= X>=0 && X<Width && Y>=0 && Y<Height && WaterClasses[Y*Width+X]==0;
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_THATCHING_HABITAT_%s visible=%d in_focus_patch=%d min_cm=%.1f max_cm=%.1f"),ThatchValid?TEXT("OK"):TEXT("FAILED"),
           ThatchingGrass->GetInstanceCount(),InFocusPatch,HighestCm>0?LowestCm:0,HighestCm);
    Valid &= ThatchValid;
    // Check both retained pools independently of the stock placement code.
    // One root per four-metre sampling cell, irrespective of its silhouette.
    TSet<FIntPoint> Samples;
    uint32 Signature=0;
    bool Fits=LeafyStems->GetStaticMesh() && LeafyStems->GetStaticMesh()==BroadleafTrees->GetStaticMesh();
    for(int32 Slot=0;Slot<LeafyStems->GetNumMaterials();++Slot)
        Fits &= LeafyStems->GetMaterial(Slot)==BroadleafTrees->GetMaterial(Slot);
    for(auto* Pool:{StandingStems.Get(),LeafyStems.Get()}) for(int32 I=0;I<Pool->GetInstanceCount();++I) {
        FTransform T;
        if(!Pool->GetInstanceTransform(I,T,true) || !Pool->GetStaticMesh() || StockSideM<=0) return false;
        const FVector2D P=FVector2D(T.GetLocation())*.01;
        const FIntPoint Patch(FMath::FloorToInt(P.X/StockSideM),FMath::FloorToInt(P.Y/StockSideM));
        const FIntPoint Local=Patch-StockOrigin;
        const int32 Id=Local.Y*StockSize.X+Local.X;
        Fits &= Local.X>=0 && Local.Y>=0 && Local.X<StockSize.X && Local.Y<StockSize.Y &&
                PoleDensity.IsValidIndex(Id) && PoleDensity[Id]>0;
        const FIntPoint Sample(FMath::FloorToInt(P.X/4.),FMath::FloorToInt(P.Y/4.));
        Fits &= !Samples.Contains(Sample);
        Samples.Add(Sample);
        Signature^=HashCombineFast(GetTypeHash(FMath::RoundToInt(P.X*100.)),GetTypeHash(FMath::RoundToInt(P.Y*100.)));
        const FBox Crown=Pool->GetStaticMesh()->GetBoundingBox().TransformBy(T);
        const FBox2D Area(FVector2D(Crown.Min)*.01,FVector2D(Crown.Max)*.01);
        Fits &= !TrailOverlaps(Area);
        for(const auto& Plot:FieldPlots) Fits &= !Plot.Intersect(Area);
        for(const auto& Plot:BuildingPlots) Fits &= !Plot.Intersect(Area);
        for(const auto& Plot:EarthworkPlots) Fits &= !Plot.Intersect(Area);
        for(int32 Y=FMath::FloorToInt(Area.Min.Y/Cell);Y<=FMath::FloorToInt(Area.Max.Y/Cell);++Y)
            for(int32 X=FMath::FloorToInt(Area.Min.X/Cell);X<=FMath::FloorToInt(Area.Max.X/Cell);++X)
                Fits &= X>=0 && X<Width && Y>=0 && Y<Height && Woodland[Y*Width+X] && !WaterClasses[Y*Width+X];
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_POLE_HABITAT_%s total=%d leafy=%d roots=%08x"),
           Fits?TEXT("OK"):TEXT("FAILED"),Samples.Num(),LeafyStems->GetInstanceCount(),Signature);
    return Valid && Fits;
}

namespace {
// Undo trunk pitch to recover the local ground normal. The rise has
// no translation along the ground, even on a sloping site.
FVector RisingRoot(const FTransform& Body,const FWalker& P) {
    const bool Seated=tce::wire::PersonAction(P.Action)==tce::wire::PersonAction::Resting;
    const double Push=FMath::SmoothStep(.04,.54,P.Rise);
    const double Straight=FMath::SmoothStep(.47,1.,P.Rise);
    const double Height=Seated?22.-2.*Push:22.+11.*Push+50.*Straight;
    const double Angle=FMath::DegreesToRadians(Seated?90.*(1.-Push):90.-42.*Push-48.*Straight);
    const FVector Hip(0,0,Height);
    const FVector Offset=FQuat(FVector::RightVector,-Angle).RotateVector(Hip)+FVector(0,0,27);
    return Body.GetLocation()-Body.GetRotation().RotateVector(Offset*FMath::Clamp(P.Age/16.f,.45f,1.f));
}
}

// Project actual mesh bounds into a shared frame aligned with the door.
// Keep sleeves separate from bare arms and hands. Rig indices are assigned
// at emission, so a change to crowd order between samples is harmless.
bool AObserverScene::ReadPassingRig(const FWalker& Person,const FTransform& Frame,FPassingRig& Rig) const {
    auto Read=[&](UInstancedStaticMeshComponent* Pool,int32 Index) {
        FTransform Pose;
        if(!Pool || !Pool->GetStaticMesh() || !Pool->GetInstanceTransform(Index,Pose,true) || Pose.ContainsNaN())
            return false;
        Rig.Parts.Add(Pool->GetStaticMesh()->GetBoundingBox().TransformBy(Pose*Frame));
        return true;
    };
    const int32 Id=Person.RiseRig;
    for(int32 Side=0;Side<2;++Side) {
        const int32 Arm=4*Id+2*Side;
        if(!Read(UpperLimbs,Arm+1) || !Read(LowerLimbs,Arm+1)) return false;
        // The upper sleeve and turned cuff now share one instance.
        // Sweep both halves of its bounds to retain the ten-part check.
        FTransform Sleeve;
        if(!Clothing->GetStaticMesh() || !Clothing->GetInstanceTransform(2*Id+Side,Sleeve,true) ||
           Sleeve.ContainsNaN()) return false;
        FBox Cap=Clothing->GetStaticMesh()->GetBoundingBox(),Cuff=Cap;
        Cap.Min.Z=Cuff.Max.Z=-18.7;
        Rig.Parts.Add(Cap.TransformBy(Sleeve*Frame));
        Rig.Parts.Add(Cuff.TransformBy(Sleeve*Frame));
        if(!Read(Side?RightHands.Get():LeftHands.Get(),Id)) return false;
    }
    if(Person.WalkLoad!=INDEX_NONE) {
        Rig.Bundle=Rig.Parts.Num();
        if(!Read(LoadPool(Person.WalkShape),Person.WalkLoad)) return false;
    }
    return true;
}

namespace {
// A separating axis may change during a pass. For each subinterval
// bound the gap by its smaller endpoint on each axis. A positive
// result certifies separation of linearly swept boxes. A negative
// result is a potential conflict, not a triangle penetration depth.
double SweptGap(const FBox& A0,const FBox& A1,const FBox& B0,const FBox& B1) {
    const FVector AB=B0.Min-A0.Max,BA=A0.Min-B0.Max;
    const FVector EndAB=B1.Min-A1.Max,EndBA=A1.Min-B1.Max;
    double Least=MAX_dbl;
    FVector PrevAB=AB,PrevBA=BA;
    for(int32 K=1;K<=16;++K) {
        const FVector NextAB=FMath::Lerp(AB,EndAB,K/16.);
        const FVector NextBA=FMath::Lerp(BA,EndBA,K/16.);
        const double Bound=FMath::Max(PrevAB.ComponentMin(NextAB).GetMax(),PrevBA.ComponentMin(NextBA).GetMax());
        Least=FMath::Min(Least,Bound);
        PrevAB=NextAB;
        PrevBA=NextBA;
    }
    return Least;
}
}

// Read back the body, not the requested position. Intersect consecutive
// samples with the plane of the real opening, even at low capture rates.
void AObserverScene::SampleCrossings() {
    const auto* Entry=Entrances.Find(EntranceId);
    if(!Entry) return;
    const FVector2D Door=Entry->Door*.01;
    const FVector2D Out=FVector2D(FRotator(0,Entry->Heading,0).Vector());
    for(int32 I=0;I<People.Num();++I) {
        const auto& Person=People[I];
        const auto* Walk=ShortWalk(Person);
        if(!Walk || !Walk->Ready || Walk->Building!=EntranceId) continue;
        auto& Trace=CrossingSamples.FindOrAdd(Person.Trip);
        if(Trace.Done) continue;
        const auto* Path=Trips.Find(Person.Trip);
        FTransform Body;
        if(!Path || Path->Rev!=Person.Rev || Path->Minutes.Num()!=2 ||
           !Citizens->GetInstanceTransform(I,Body,true) || Body.ContainsNaN()) {
            UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing route or body"));
            return;
        }
        // A ducking resident leans forward. Measure travel at the hips,
        // and separately read the moving head and knee from the rig.
        FTransform Garment,Head;
        if(Person.RiseRig==INDEX_NONE || !Tunics->GetInstanceTransform(Person.RiseRig,Garment,true) ||
            !ResidentFaces->GetInstanceTransform(Person.RiseRig,Head,true) || !ResidentFaces->GetStaticMesh() ||
            Garment.ContainsNaN() || Head.ContainsNaN()) {
            UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing detailed rig"));
            return;
        }
        if(Trace.Samples) {
            FTransform History;
            if(!ResidentFaces->GetInstancePrevTransform(Person.RiseRig,History,true) ||
               History.ContainsNaN() || !History.Equals(Trace.PreviousHead,.01)) {
                UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing or stale head motion trip=%llu pose=%d slot=%d"),Person.Trip,Trace.Samples,Person.RiseRig);
                return;
            }
            ++Trace.MotionChecks;
            if(!History.Equals(Head,.01)) ++Trace.MotionChanges;
        }
        Trace.PreviousHead=Head;
        const FVector2D At=FVector2D(Garment.GetLocation())*.01;
#if !UE_BUILD_SHIPPING
        if(StallAtDoor && Walk->Outbound && !Walk->Partner && ((At-Door)|Out)>-.68 && ((At-Door)|Out)<-.30) {
            StallAtDoor=false;
            UE_LOG(LogTemp,Display,TEXT("TCE_DOOR_STALL trip=%llu delay_ms=80"),Person.Trip);
            FPlatformProcess::Sleep(.080f);
        }
#endif
        for(const auto& Pair:WaitingPlaces) if(Pair.Value.Trip==Person.Trip) {
            const auto* Other=People.FindByPredicate([&](const auto& P){return P.Id==Pair.Key;});
            FTransform Hip;
            if(!Other || Other->RiseRig==INDEX_NONE || !Tunics->GetInstanceTransform(Other->RiseRig,Hip,true)) {
                UE_LOG(LogTemp,Error,TEXT("TCE_WAIT_FAILED missing waiting hip"));
                return;
            }
            const FVector2D Here=FVector2D(Hip.GetLocation())*.01;
            const double Step=FVector2D::Distance(Trace.WaitingSamples?Trace.WaitingPrevious:Other->Pos,Here);
            Trace.WaitingPrevious=Here;
            Trace.WaitingPeak=FMath::Max(Trace.WaitingPeak,Step);
            Trace.WaitingTravel+=Step;
            Trace.WaitingGap=FMath::Min(Trace.WaitingGap,FVector2D::Distance(Here,At));
            ++Trace.WaitingSamples;
        }
        const double Scale=FMath::Clamp(Person.Age/16.f,.45f,1.f);
        const double Phase=Walk->TurnPhase(WalkNow);
        const bool Turning=Walk->InTurn(WalkNow);
        if(Turning) {
            const auto& Eyes=ResidentFaces->PerInstanceSMCustomData;
            const int32 Iris=Person.RiseRig*PortraitStride+5;
            if(!Eyes.IsValidIndex(Iris) || !FMath::IsFinite(Eyes[Iris])) {
                UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing turn gaze"));
                return;
            }
            const double SignedLead=Eyes[Iris]*(Walk->TurnDegrees<0.?-1.:1.);
            Trace.EyeReversed |= SignedLead<-.001;
            if(Phase<.45) {
                ++Trace.EyeLeadSamples;
                Trace.EyeLead=FMath::Max(Trace.EyeLead,SignedLead);
            } else if(Phase>=.86) {
                ++Trace.EyeRestSamples;
                Trace.EyeRest=FMath::Max(Trace.EyeRest,FMath::Abs(SignedLead));
            }
            const double YawNow=Garment.Rotator().Yaw;
            const double Delta=FMath::FindDeltaAngleDegrees(Trace.TurnSamples?Trace.LastYaw:Walk->StartYaw,YawNow);
            Trace.TurnJump=FMath::Max(Trace.TurnJump,FMath::Abs(Delta));
            Trace.TurnSweep+=Delta;
            Trace.LastYaw=YawNow;
            Trace.TurnError=FMath::Max(Trace.TurnError,FMath::Abs(FMath::FindDeltaAngleDegrees(
                Walk->TurnYaw(Phase),YawNow)));
            Trace.TurnDisplacement=FMath::Max(Trace.TurnDisplacement,100.*FVector2D::Distance(At,Walk->From));
            ++Trace.TurnSamples;
        } else {
            const auto& Eyes=ResidentFaces->PerInstanceSMCustomData;
            const int32 Vertical=Person.RiseRig*PortraitStride+6;
            if(!Eyes.IsValidIndex(Vertical) || !FMath::IsFinite(Eyes[Vertical])) {
                UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing sill gaze"));
                return;
            }
            const double ToPlane=(Door-At)|(Walk->Outbound?Out:-Out);
            if(ToPlane>.4 && ToPlane<2.8) {
                ++Trace.SillSamples;
                Trace.SillDip=FMath::Max(Trace.SillDip,-double(Eyes[Vertical]));
            } else if(ToPlane<-.25) {
                ++Trace.ClearSamples;
                Trace.ClearDip=FMath::Max(Trace.ClearDip,FMath::Abs(double(Eyes[Vertical])));
            }
        }
        const double Feet=DisplayedGround(At.X,At.Y)*100.;
        const FBox Skull=ResidentFaces->GetStaticMesh()->GetBoundingBox();
        const double Top=Skull.TransformBy(Head).Max.Z;
        const double Upright=Feet+(83.+68.+Skull.Max.Z)*Scale;
        Trace.MaxDrop=FMath::Max(Trace.MaxDrop,Upright-Top);
        double SupportError=MAX_dbl;
        FVector Shoulders[2],Ankles[2];
        for(int32 Side=0;Side<2;++Side) {
            const int32 Index=Person.RiseRig*4+Side*2;
            FTransform Thigh,Shin;
            if(!UpperLimbs->GetInstanceTransform(Index,Thigh,true) || !LowerLimbs->GetInstanceTransform(Index,Shin,true)) {
                UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing leg"));
                return;
            }
            const int32 Channel=ClothStride*Person.RiseRig+Side+1;
            const FVector Axis=Garment.GetRotation().UnrotateVector(Thigh.GetUnitAxis(EAxis::Z));
            const double Bend=FMath::Atan2(Axis.X,-Axis.Z);
            const auto& Cloth=Tunics->PerInstanceSMCustomData;
            if(Tunics->NumCustomDataFloats!=ClothStride || !Cloth.IsValidIndex(Channel) || !FMath::IsFinite(Cloth[Channel]))
                Trace.HemError=MAX_dbl;
            else {
                Trace.HemError=FMath::Max(Trace.HemError,FMath::Abs(Bend-Cloth[Channel]));
                Trace.PeakBend[Side]=FMath::Max(Trace.PeakBend[Side],double(Cloth[Channel]));
            }
            for(const auto& Bone:{Thigh,Shin}) Trace.PeakBoneError=FMath::Max(Trace.PeakBoneError,
                FMath::Abs(Bone.GetScale3D().Z*100./Scale-39.5));
            FTransform Arm;
            if(!UpperLimbs->GetInstanceTransform(Index+1,Arm,true) || Arm.ContainsNaN()) {
                UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing arm"));
                return;
            }
            Shoulders[Side]=Arm.TransformPosition(FVector(0,0,-50));
            Ankles[Side]=Shin.TransformPosition(FVector(0,0,50));
            // Loaded and empty walkers must share the same seam on the shirt.
            const FVector Socket=Garment.TransformPosition(FVector(0,Side?19.5:-19.5,47.));
            Trace.ShoulderError=FMath::Max(Trace.ShoulderError,FVector::Distance(Socket,Shoulders[Side]));
            // Detect contact from the rendered sole. A low recording rate can
            // miss a whole swing. Do not compare two different support steps.
            FTransform Shoe;
            if(!ReadFoot(Person.RiseRig,Side,Shoe)) {
                UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing foot"));
                return;
            }
            const FVector Sole=Shoe.TransformPosition(FVector(0,0,-5));
            const double Gap=Sole.Z-DisplayedGround(Sole.X*.01,Sole.Y*.01)*100.;
            SupportError=FMath::Min(SupportError,FMath::Abs(Gap));
            Trace.FootError=FMath::Max(Trace.FootError,-Gap);
            auto& Foot=Trace.Feet[Side];
            Foot.Lift=FMath::Max(Foot.Lift,Gap);
            if(FMath::Abs(Gap)<.15) {
                const int32 Steps=Walk->StepCount(Scale);
                const double Travel=Walk->Progress(WalkNow)*Steps;
                int32 Plant=Travel<.25?0:Travel>Steps-.25?Steps:
                    FMath::Clamp(2*FMath::RoundToInt((Travel-Side)*.5)+Side,0,Steps);
                if(Turning) {
                    // Count only lifts of this foot, including ones hidden by a slow capture.
                    const int32 Count=Walk->TurnSteps();
                    const int32 First=Side==(Walk->TurnDegrees>0.?1:0)?0:1;
                    const int32 Completed=FMath::RoundToInt(Phase*Count);
                    Plant=(Completed+1-First)/2-(Count+1-First)/2;
                    ++Trace.TurnSupport[Side];
                }
                if(!Foot.Planted || Foot.Plant!=Plant) {
                    if(Foot.Planted) ++Foot.MissedSwing;
                    Foot.Plant=Plant;
                    Foot.Anchor=Sole;
                    ++Foot.Contacts;
                } else {
                    ++Foot.Held;
                    Foot.Slip=FMath::Max(Foot.Slip,FVector::Dist2D(Foot.Anchor,Sole));
                }
                Foot.Planted=true;
            } else Foot.Planted=false;
        }
        Trace.FootError=FMath::Max(Trace.FootError,SupportError);
        // Compare the actual arm and ankle endpoints along the route.
        // During the in-place turn, measure shoulder opposition and
        // gaze relative to the rotating stance. Preserve the route
        // tangent as the reference for every travelling sample.
        const FVector TravelAxis=Turning?FRotator(0,Walk->TurnYaw(Phase),0).Vector():
            FVector(Walk->Tangent(Walk->Progress(WalkNow)),0.);
        const FVector Across=Shoulders[1]-Shoulders[0];
        const double LeadFoot=((Ankles[1]-Ankles[0])|TravelAxis)/Scale;
        const double LeadArm=(Across|TravelAxis)/Scale;
        if(FMath::Abs(LeadFoot)>5. && FMath::Abs(LeadArm)>.25) {
            if(LeadFoot*LeadArm<0.) ++Trace.Opposed;
            else ++Trace.Reversed;
        }
        const double Twist=FMath::RadiansToDegrees(FMath::Asin(FMath::Clamp(-(Across.GetSafeNormal()|TravelAxis),-1.,1.)));
        Trace.MinTwist=FMath::Min(Trace.MinTwist,Twist);
        Trace.MaxTwist=FMath::Max(Trace.MaxTwist,Twist);
        const double Look=FMath::FindDeltaAngleDegrees(TravelAxis.Rotation().Yaw,Head.Rotator().Yaw);
        Trace.PeakGaze=FMath::Max(Trace.PeakGaze,FMath::Abs(Look));
        if(RoofMembers.IsValidIndex(Entry->EaveMember)) {
            const auto& Cover=RoofMembers[Entry->EaveMember];
            FTransform Built;
            if(!Cover.Pool->GetInstanceTransform(Cover.Slot,Built,true) || Built.ContainsNaN()) {
                UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing covering"));
                return;
            }
            const double Radius=Built.GetScale3D().X*50.;
            const double Edge=FVector::Dist2D(Head.GetLocation(),Built.GetLocation())-Radius;
            if(Radius>0. && Edge>=-.03*Radius-19. && Edge<=19.) {
                const double Bottom=ThatchEave::SoffitZ(Built);
                Trace.MinClearance=FMath::Min(Trace.MinClearance,Bottom-Top);
                Trace.UprightGap=FMath::Min(Trace.UprightGap,Bottom-Upright);
                ++Trace.RimSamples;
            }
        }
        if(Walk->Lead>0.) {
            const int32 Other=People.IndexOfByPredicate([&](const FWalker& P){return P.Trip==Walk->Partner;});
            FTransform Partner;
            if(Other==INDEX_NONE || People[Other].RiseRig==INDEX_NONE ||
               !Tunics->GetInstanceTransform(People[Other].RiseRig,Partner,true) || Partner.ContainsNaN()) {
                UE_LOG(LogTemp,Error,TEXT("TCE_PASS_FAILED missing partner"));
                return;
            }
            FPassingRig Current[2];
            const FTransform Frame=FTransform(FRotator(0,Entry->Heading,0).Quaternion(),FVector(Entry->Door,0.)).Inverse();
            if(!ReadPassingRig(Person,Frame,Current[0]) || !ReadPassingRig(People[Other],Frame,Current[1])) {
                UE_LOG(LogTemp,Error,TEXT("TCE_PASS_FAILED missing limb or load"));
                return;
            }
            for(int32 A=0;A<Current[0].Parts.Num();++A) for(int32 B=0;B<Current[1].Parts.Num();++B) {
                const auto& NowA=Current[0].Parts[A];
                const auto& NowB=Current[1].Parts[B];
                const auto& OldA=Trace.PreviousRig[0].Parts;
                const auto& OldB=Trace.PreviousRig[1].Parts;
                const double Bound=SweptGap(OldA.IsValidIndex(A)?OldA[A]:NowA,NowA,OldB.IsValidIndex(B)?OldB[B]:NowB,NowB);
                if(A==Current[0].Bundle || B==Current[1].Bundle) {
                    Trace.LoadGap=FMath::Min(Trace.LoadGap,Bound);
                    ++Trace.LoadSweeps;
                } else {
                    Trace.ArmGap=FMath::Min(Trace.ArmGap,Bound);
                    ++Trace.ArmSweeps;
                }
            }
            for(int32 R=0;R<2;++R) Trace.PreviousRig[R]=MoveTemp(Current[R]);
            // Measure swept separation between frames as well as at each sample.
            const FVector2D Delta=At-FVector2D(Partner.GetLocation())*.01;
            if(!Trace.PairSamples) Trace.PreviousDelta=Delta;
            const FVector2D Move=Delta-Trace.PreviousDelta;
            const double U=FMath::Clamp(-(Trace.PreviousDelta|Move)/FMath::Max(1.e-10,Move.SizeSquared()),0.,1.);
            const double Gap=(Trace.PreviousDelta+Move*U).Size();
            if(Gap<Trace.Gap) {
                Trace.Gap=Gap;
                Trace.PassingDepth=((At-Delta*.5)-Door)|Out;
            }
            Trace.PreviousDelta=Delta;
            ++Trace.PairSamples;
        }
        if(Walk->Load.Kg<0) ++Trace.Unknown;
        if(Person.WalkLoad!=INDEX_NONE) {
            FTransform Bundle;
            auto* Pool=LoadPool(Person.WalkShape);
            if(Person.WalkShape!=Walk->Load.Shape || !Pool->GetStaticMesh() ||
                !Pool->GetInstanceTransform(Person.WalkLoad,Bundle,true) || Bundle.ContainsNaN() ||
                FVector::Dist2D(Bundle.GetLocation(),Garment.GetLocation())>50.) {
                UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing or misplaced bundle"));
                return;
            }
            if(Person.WalkShape==ELoadShape::Water) {
                const auto& Data=Pool->PerInstanceSMCustomData;
                const FVector Dims=Bundle.GetScale3D()/Scale;
                const double Litres=Walk->Load.WaterL;
                const double Shown=389.*Dims.X*Dims.Y*Dims.Z;
                const double Expected=FMath::Clamp(Litres,389.*.065*Dims.Y*.18,389.*.36*Dims.Y*.41);
                if(Pool->NumCustomDataFloats!=1 || !Data.IsValidIndex(Person.WalkLoad) ||
                   Data[Person.WalkLoad]!=Litres || Litres<=0. || FMath::Abs(Shown-Expected)>.005) {
                    UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED water load trip=%llu litres=%.3f shown=%.3f"),
                        Person.Trip,Litres,Shown);
                    return;
                }
                if(!Trace.Loaded)
                    UE_LOG(LogTemp,Display,TEXT("TCE_HIDE_OK trip=%llu litres=%.3f shown=%.3f cm=%.2f,%.2f,%.2f"),
                        Person.Trip,Litres,Shown,100.*Dims.X,100.*Dims.Y,100.*Dims.Z);
            }
            for(int32 Side=0;Side<2;++Side) {
                FTransform Palm;
                const auto* Hand=Side?RightHands.Get():LeftHands.Get();
                if(!Hand->GetInstanceTransform(Person.RiseRig,Palm,true) || Palm.ContainsNaN()) {
                    UE_LOG(LogTemp,Error,TEXT("TCE_CROSSING_FAILED missing carrying hand"));
                    return;
                }
                const FVector Pad=Palm.TransformPosition(FVector(2.,0.,0.));
                const FVector Grip=Bundle.TransformPosition(FVector(0.,Side?50.:-50.,0.));
                Trace.PalmError=FMath::Max(Trace.PalmError,FVector::Distance(Pad,Grip));
            }
            ++Trace.Loaded;
        }
        if(!Trace.Samples) Trace.Previous=Walk->From;
        const double A=(Trace.Previous-Door)|Out,B=(At-Door)|Out;
        if(A*B<=0. && FMath::Abs(A-B)>1.e-6) {
            const FVector2D Hit=FMath::Lerp(Trace.Previous,At,A/(A-B));
            Trace.Miss=FMath::Min(Trace.Miss,FVector2D::Distance(Hit,Door));
        }
        Trace.PeakStep=FMath::Max(Trace.PeakStep,FVector2D::Distance(Trace.Previous,At));
        Trace.Previous=At;
        ++Trace.Samples;
        if(Walk->Progress(WalkNow)<1.) continue;
        Trace.Done=true;
        const FVector2D End(Path->XY[2],Path->XY[3]);
        const double Error=FVector2D::Distance(At,End);
        if(!Walk->Outbound && !Walk->StartOffset.IsNearlyZero()) {
            const FVector2D Start(Path->XY[0],Path->XY[1]);
            const bool FitsStart=Start.Equals(Walk->From-Walk->StartOffset,.01) &&
                Walk->Point(0.).Equals(Walk->From,.005) && Trace.Miss<.01 && Error<.01;
            UE_LOG(LogTemp,Display,TEXT("TCE_WAIT_RETURN_%s building=%llu trip=%llu offset_cm=%.2f"),
                FitsStart?TEXT("OK"):TEXT("FAILED"),EntranceId,Person.Trip,Walk->StartOffset.Size()*100.);
        }
        if(Trace.WaitingSamples) {
            const bool Clear=Trace.WaitingSamples>5 && Trace.WaitingGap>.78 &&
                Trace.WaitingPeak<.16 && FMath::Abs(Trace.WaitingTravel-1.05)<.015;
            UE_LOG(LogTemp,Display,TEXT("TCE_WAIT_%s building=%llu trip=%llu samples=%d gap_cm=%.2f travel_cm=%.2f peak_cm=%.2f"),
                Clear?TEXT("OK"):TEXT("FAILED"),EntranceId,Person.Trip,Trace.WaitingSamples,Trace.WaitingGap*100.,
                Trace.WaitingTravel*100.,Trace.WaitingPeak*100.);
        }
        const auto& L=Trace.Feet[0];
        const auto& R=Trace.Feet[1];
        UE_LOG(LogTemp,Display,TEXT("TCE_THRESHOLD_GAZE building=%llu trip=%llu early=%d late=%d dip_cm=%.4f rest_cm=%.4f"),
            EntranceId,Person.Trip,Trace.SillSamples,Trace.ClearSamples,Trace.SillDip,Trace.ClearDip);
        UE_LOG(LogTemp,Display,TEXT("TCE_WALK_LOAD building=%llu resident=%llu trip=%llu outbound=%d kg=%.2f rendered=%d samples=%d unknown=%d"),
            EntranceId,Person.Id,Person.Trip,int32(Walk->Outbound),Walk->Load.Kg,Trace.Loaded,Trace.Samples,Trace.Unknown);
        const UStaticMesh* Mesh=LoadPool(Walk->Load.Shape)->GetStaticMesh();
        UE_LOG(LogTemp,Display,TEXT("TCE_CARGO trip=%llu good=%d water_l=%.2f mesh=%s palm_cm=%.4f"),
            Person.Trip,Walk->Load.Good,Walk->Load.WaterL,
            Trace.Loaded && Mesh?*Mesh->GetName():TEXT("none"),Trace.PalmError);
        UE_LOG(LogTemp,Display,TEXT("TCE_FOOTFALL building=%llu trip=%llu samples=%d contacts=%d,%d held=%d,%d lift_cm=%.2f,%.2f slip_cm=%.3f error_cm=%.3f missed_swings=%d"),
            EntranceId,Person.Trip,Trace.Samples,L.Contacts,R.Contacts,L.Held,R.Held,L.Lift,R.Lift,
            FMath::Max(L.Slip,R.Slip),Trace.FootError,L.MissedSwing+R.MissedSwing);
        UE_LOG(LogTemp,Display,TEXT("TCE_HEM_%s building=%llu trip=%llu peak_rad=%.3f,%.3f error_rad=%.6f"),
            Trace.HemError<.001?TEXT("OK"):TEXT("FAILED"),EntranceId,Person.Trip,
            Trace.PeakBend[0],Trace.PeakBend[1],Trace.HemError);
        if(Walk->TurnShare>0. && Walk->TurnDegrees!=0.) {
            UE_LOG(LogTemp,Display,TEXT("TCE_TURN_EYES building=%llu trip=%llu early=%d late=%d lead_cm=%.4f rest_cm=%.4f reversed=%d"),
                EntranceId,Person.Trip,Trace.EyeLeadSamples,Trace.EyeRestSamples,
                Trace.EyeLead,Trace.EyeRest,int32(Trace.EyeReversed));
            const bool Aligned=Trace.TurnError<.1 && Trace.TurnDisplacement<.5;
            UE_LOG(LogTemp,Display,TEXT("TCE_TURN_%s building=%llu trip=%llu angle_deg=%.2f samples=%d support=%d,%d sweep_deg=%.2f jump_deg=%.2f error_deg=%.3f root_cm=%.3f"),
                Aligned?TEXT("OK"):TEXT("FAILED"),EntranceId,Person.Trip,Walk->TurnDegrees,Trace.TurnSamples,
                Trace.TurnSupport[0],Trace.TurnSupport[1],Trace.TurnSweep,Trace.TurnJump,Trace.TurnError,Trace.TurnDisplacement);
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_RIG_HISTORY building=%llu trip=%llu checked=%d moving=%d"),
            EntranceId,Person.Trip,Trace.MotionChecks,Trace.MotionChanges);
        const bool Balanced=!Trace.Reversed && Trace.ShoulderError<.1 && Trace.PeakGaze<24.1 &&
            Trace.MinTwist>=-8.01 && Trace.MaxTwist<=8.01;
        UE_LOG(LogTemp,Display,TEXT("TCE_BALANCE_%s building=%llu trip=%llu opposed=%d reversed=%d twist_deg=%.2f,%.2f gaze_deg=%.2f socket_cm=%.3f"),
            Balanced?TEXT("OK"):TEXT("FAILED"),EntranceId,Person.Trip,Trace.Opposed,Trace.Reversed,
            Trace.MinTwist,Trace.MaxTwist,Trace.PeakGaze,Trace.ShoulderError);
        const bool Covered=RoofMembers.IsValidIndex(Entry->EaveMember);
        const bool Fits=Trace.PeakBoneError<.1 && (Covered?Trace.RimSamples>0 && Trace.MinClearance>0.:Trace.MaxDrop<3.);
        UE_LOG(LogTemp,Display,TEXT("TCE_HEADROOM_%s building=%llu trip=%llu covered=%d samples=%d upright_cm=%.2f clear_cm=%.2f drop_cm=%.2f bone_error_cm=%.3f"),
            Fits?TEXT("OK"):TEXT("FAILED"),EntranceId,Person.Trip,Covered,Trace.RimSamples,
            Trace.RimSamples?Trace.UprightGap:0.,Trace.RimSamples?Trace.MinClearance:0.,Trace.MaxDrop,Trace.PeakBoneError);
        if(Trace.PairSamples) {
            UE_LOG(LogTemp,Display,TEXT("TCE_PASS_BOUNDS trip=%llu arms=%d loads=%d arm_cm=%.2f load_cm=%.2f"),
                Person.Trip,Trace.ArmSweeps,Trace.LoadSweeps,Trace.ArmGap,Trace.LoadSweeps?Trace.LoadGap:0.);
            const bool Clear=Trace.PairSamples>=5 && Trace.Gap>=.58 && Trace.PassingDepth>.5 &&
                Trace.ArmSweeps==100*Trace.PairSamples && Trace.ArmGap>0. && Trace.LoadGap>0.;
            UE_LOG(LogTemp,Display,TEXT("TCE_PASS_%s building=%llu trip=%llu partner=%llu samples=%d gap_cm=%.2f outside_cm=%.2f"),
                Clear?TEXT("OK"):TEXT("FAILED"),EntranceId,Person.Trip,Walk->Partner,Trace.PairSamples,
                Trace.Gap*100.,Trace.PassingDepth*100.);
        }
        const bool Pass=Trace.Samples>=5 && Trace.Miss<.3 && Trace.PeakStep<2. &&
            Error<.01 && Person.Pos.Equals(End,.01) && Person.Rev==0 && !Still;
        UE_LOG(LogTemp,Display,TEXT("TCE_CROSSING_%s building=%llu id=%llu trip=%llu outbound=%d samples=%d opening_cm=%.2f peak_cm=%.2f end_cm=%.3f"),
            Pass?TEXT("OK"):TEXT("FAILED"),EntranceId,Person.Id,Person.Trip,Walk->Outbound,Trace.Samples,
            Trace.Miss*100.,Trace.PeakStep*100.,Error*100.);
    }
}

// Sample the rendered pelvis throughout an actual change of activity in
// the watched home. Never infer a completed rise from a single end pose.
void AObserverScene::SampleRises() {
    for(int32 I=0;I<People.Num();++I) {
        const auto& P=People[I];
        if(P.HomeArea==INDEX_NONE || HomeAreas[P.HomeArea].Building!=EntranceId) {
            RiseSamples.Remove(P.Id);
            continue;
        }
        if(P.Asleep) { RiseSamples.Remove(P.Id); continue; }
        auto* Active=RiseSamples.Find(P.Id);
        if(P.Rise==1. && !Active) continue;
        FTransform Body;
        if(!Citizens->GetInstanceTransform(I,Body,true) || Body.ContainsNaN()) {
            UE_LOG(LogTemp,Error,TEXT("TCE_RISE_FAILED invalid body"));
            return;
        }
        const auto& Home=HomeAreas[P.HomeArea];
        const FVector2D Root=Home.Places[P.HomeSlot].Root;
        const double Scale=FMath::Clamp(P.Age/16.f,.45f,1.f);
        const FVector Hip=Body.GetLocation()-Body.GetRotation().GetAxisZ()*(27.*Scale);
        const double HipCm=(Hip.Z-DisplayedGround(Root.X,Root.Y)*100.)/Scale;
        const double Vertical=Body.GetRotation().GetAxisZ().Z;
        if(!Active) {
            Active=&RiseSamples.Add(P.Id);
            Active->Building=Home.Building;
            Active->Root=Root;
            Active->SawLow=HipCm<26. && FMath::Abs(Vertical)<.25;
        } else Active->PeakStep=FMath::Max(Active->PeakStep,FMath::Abs(HipCm-Active->LastHeight));
        ++Active->Samples;
        Active->LastHeight=HipCm;
        Active->PeakDrift=FMath::Max(Active->PeakDrift,FVector2D::Distance(FVector2D(Hip),Active->Root*100.));
        Active->SawMiddle |= Vertical>.3 && Vertical<.9;
        if(P.RiseRig!=INDEX_NONE) {
            ++Active->RigSamples;
            for(int32 Side=0;Side<2;++Side) {
                const int32 Arm=4*P.RiseRig+2*Side+1;
                FTransform Upper,Lower,Palm;
                if(!UpperLimbs->GetInstanceTransform(Arm,Upper,true) ||
                   !LowerLimbs->GetInstanceTransform(Arm,Lower,true) ||
                   !(Side?RightHands:LeftHands)->GetInstanceTransform(P.RiseRig,Palm,true)) {
                    UE_LOG(LogTemp,Error,TEXT("TCE_RISE_FAILED missing arm"));
                    return;
                }
                const FVector Shoulder=Upper.TransformPosition(FVector(0,0,-50));
                const FVector Elbow=Upper.TransformPosition(FVector(0,0,50));
                const FVector Wrist=Lower.TransformPosition(FVector(0,0,50));
                Active->JointGap=FMath::Max(Active->JointGap,FMath::Max(
                    FVector::Distance(Elbow,Lower.TransformPosition(FVector(0,0,-50))),
                    FVector::Distance(Wrist,Palm.GetLocation()))/Scale);
                Active->MaxElbowLift=FMath::Max(Active->MaxElbowLift,(Elbow.Z-Shoulder.Z)/Scale);
                Active->MaxArm=FMath::Max(Active->MaxArm,FMath::Max(Upper.GetScale3D().Z,Lower.GetScale3D().Z)*100./Scale);
                Active->MinWrist=FMath::Min(Active->MinWrist,(Wrist.Z-DisplayedGround(Wrist.X/100.,Wrist.Y/100.)*100.)/Scale);
            }
        }
        if(P.Rise<1.) continue;
        const bool Seated=tce::wire::PersonAction(P.Action)==tce::wire::PersonAction::Resting;
        const bool Valid=Active->Building==Home.Building && Active->SawLow && Active->SawMiddle &&
            Active->RigSamples>=6 && Active->JointGap<.1 && Active->MaxElbowLift<5. &&
            Active->MaxArm<37. && Active->MinWrist>0. &&
            Active->Samples>=6 && Active->PeakDrift<4. && Active->PeakStep<24. &&
            FMath::Abs(HipCm-(Seated?20.:83.))<.2 && Vertical>.99;
        UE_LOG(LogTemp,Display,TEXT("TCE_RISE_%s building=%llu id=%llu samples=%d seated=%d drift_cm=%.3f peak_step_cm=%.3f"),
            Valid?TEXT("OK"):TEXT("FAILED"),Home.Building,P.Id,Active->Samples,Seated,Active->PeakDrift,Active->PeakStep);
        UE_LOG(LogTemp,Display,TEXT("TCE_RISE_ARMS id=%llu samples=%d gap_cm=%.3f lift_cm=%.3f wrist_cm=%.3f longest_cm=%.3f"),
            P.Id,Active->RigSamples,Active->JointGap,Active->MaxElbowLift,Active->MinWrist,Active->MaxArm);
        RiseSamples.Remove(P.Id);
    }
}

// Infer the root from each retained body transform, independent of the draw-loop cache.
bool AObserverScene::CheckCrowdContact(bool TraceCollision) const {
    bool Valid=Citizens->GetInstanceCount()==People.Num() && !People.IsEmpty();
    double MeshError=0,PreviousError=0,CollisionError=0;
    int32 Corrected=0,Traces=0;
    for(int32 I=0;Valid && I<People.Num();++I) {
        FTransform Pose;
        if(!Citizens->GetInstanceTransform(I,Pose,true)) {Valid=false;break;}
        const auto Action=tce::wire::PersonAction(People[I].Action);
        const bool Sleeping=People[I].Asleep || Action==tce::wire::PersonAction::Sleeping;
        const auto* Stance=WorkContacts.Find(People[I].Id);
        const auto* Arrival=FieldArrivals.Find(People[I].Id);
        const auto* Return=YardWalk(People[I].Id);
        // An idle neighbour stepping aside has a local arrival clock but
        // no kernel trip. Its legs use the same terrain fit as a traveller.
        const auto* Wait=WaitingPlaces.Find(People[I].Id);
        const bool Yielding=Wait && Wait->Minute<Wait->Move.End;
        const bool Approaching=Return || Yielding || (Arrival && BuildingMinute<Arrival->End);
        const double Drop=(Approaching || People[I].RouteFeet)?People[I].ApproachDrop:Stance?Stance->HipDrop():People[I].FarmDrop();
        const double HipHeight=Sleeping?22.:Action==tce::wire::PersonAction::Resting?20.:83.-Drop;
        const FVector Up=Sleeping?-Pose.GetRotation().GetAxisX():FVector::UpVector;
        const float Size=FMath::Clamp(People[I].Age/16.f,.45f,1.f);
        FVector Root=People[I].Rise<1.?RisingRoot(Pose,People[I]):
            Pose.GetLocation()-(Pose.GetRotation().GetAxisZ()*27+Up*HipHeight)*Size;
        // A bending walker no longer has a fixed hip height. Read the
        // supporting ankle on either rig. At least one sole stays planted.
        // During the final blend the ankles settle into the idle pose.
        // Recover the root from the hip then, as for a field arrival.
        const auto* Walk=Yielding && Wait->Minute<=Wait->Move.Finish?
            &Wait->Move.Walk:ShortWalk(People[I]);
        if(People[I].RouteFeet) {
            // Verify the fitted hip independently of the contact triangle.
            const double Floor=DisplayedGround(Root.X*.01,Root.Y*.01)*100.;
            MeshError=FMath::Max(MeshError,FMath::Abs(Root.Z-Floor));
            Valid &= People[I].RiseRig!=INDEX_NONE;
        }
        if(((Walk && Walk->Ready) || People[I].RouteFeet) && People[I].RiseRig!=INDEX_NONE) {
            // Staggered feet can be on different terrain triangles. Test the
            // actual supporting sole at its contact point, including on slopes.
            double Best=MAX_dbl;
            for(int32 Side=0;Side<2;++Side) {
                FTransform Shoe;
                if(!ReadFoot(People[I].RiseRig,Side,Shoe)) {Valid=false;break;}
                const FVector Sole=Shoe.TransformPosition(FVector(0,0,-5));
                const double Gap=Sole.Z-DisplayedGround(Sole.X*.01,Sole.Y*.01)*100.;
                Valid &= Gap>-.15;
                if(Gap<Best) { Best=Gap; Root=Sole; }
            }
        } else if(!Approaching && People[I].WalkLeg!=INDEX_NONE) {
            auto* Legs=People[I].RiseRig==INDEX_NONE?Limbs.Get():LowerLimbs.Get();
            FTransform Left,Right;
            if(!Legs->GetInstanceTransform(People[I].WalkLeg,Left,true) ||
               !Legs->GetInstanceTransform(People[I].WalkLeg+2,Right,true) ||
               Left.ContainsNaN() || Right.ContainsNaN()) {Valid=false;break;}
            Root.Z=FMath::Min(Left.TransformPosition(FVector(0,0,50)).Z,
                              Right.TransformPosition(FVector(0,0,50)).Z)-5.*Size;
        }
        const double X=Root.X/100.,Y=Root.Y/100.;
        const double TerrainZ=DisplayedGround(X,Y)*100.;
        double Support=TerrainZ;
        if(Return && Return->FromStance()<1.6)
            Support=FMath::Lerp(TerrainZ,Return->DeckZ,Return->DeckWeight(FVector2D(X,Y)));
        if(const auto* Contact=WorkContacts.Find(People[I].Id); !Return && Contact && Contact->Board!=INDEX_NONE) {
            FTransform Board;
            if(!Decks->GetInstanceTransform(Contact->Board,Board,true)) {Valid=false;break;}
            const FVector Local=Board.InverseTransformPosition(Root);
            Support=Board.TransformPosition(FVector(0,0,50)).Z;
            Valid &= Support>TerrainZ && FMath::Abs(Local.X)<50 && FMath::Abs(Local.Y)<50;
        }
        const double MeshDelta=FMath::Abs(Root.Z-Support);
        const double PreviousDelta=FMath::Abs(TerrainZ-Ground(X,Y)*100.);
        if(MeshDelta>=.15 && MeshDelta>MeshError)
            UE_LOG(LogTemp,Error,TEXT("TCE_SUPPORT_MISMATCH id=%llu cm=%.4f trip=%llu action=%d rig=%d walk=%d yield=%d approach=%d"),
                People[I].Id,MeshDelta,People[I].Trip,int32(Action),People[I].RiseRig,Walk!=nullptr,Yielding,Approaching);
        MeshError=FMath::Max(MeshError,MeshDelta);
        PreviousError=FMath::Max(PreviousError,PreviousDelta);
        Corrected+=PreviousDelta>3.;
        if(TraceCollision && Traces<24 && FVector::DistSquared2D(Root,TerrainLodFocus)<FMath::Square(6000.)) {
            FHitResult Hit;
            if(!GetWorld()->LineTraceSingleByChannel(Hit,Root+FVector(0,0,1000),Root-FVector(0,0,1000),ECC_Visibility)
               || !Hit.GetComponent() || !Hit.GetComponent()->ComponentHasTag(TEXT("TCE_Terrain"))) {Valid=false;break;}
            CollisionError=FMath::Max(CollisionError,FMath::Abs(Hit.ImpactPoint.Z-TerrainZ));
            ++Traces;
        }
    }
    Valid &= MeshError<.15 && CollisionError<.5;
    UE_LOG(LogTemp,Display,TEXT("TCE_CROWD_CONTACT_%s people=%d corrected_gt3cm=%d old_gap_cm=%.3f mesh_error_cm=%.3f traces=%d collision_error_cm=%.3f"),
        Valid?TEXT("OK"):TEXT("FAILED"),People.Num(),Corrected,PreviousError,MeshError,Traces,CollisionError);
    return Valid;
}

namespace {
// Locate the measured palm on the emitted sector independently of the rig's
// requested arc distance. Intersect its radial line with the enclosing chord.
struct FSectorTouch {
    double Gap,Arc,End,Height,Alignment;
    FSectorTouch(const FTransform& Panel,const FTransform& Hand,bool Far) {
        const FVector Scale=Panel.GetScale3D();
        const FVector P=Panel.InverseTransformPosition(Hand.TransformPosition(FVector(2,0,0)))*Scale;
        const FVector Out=P.GetSafeNormal2D();
        const double Angle=FMath::Atan2(-P.Y,P.X);
        const int32 First=Far?-ThatchEave::Segments:0;
        const int32 I=FMath::Clamp(FMath::FloorToInt(Angle/ThatchEave::Step),First,First+ThatchEave::Segments-1);
        const FVector A=ThatchEave::Corner(I,Scale),B=ThatchEave::Corner(I+1,Scale);
        const double Denominator=(Out^(B-A)).Z;
        const double T=FMath::IsNearlyZero(Denominator)?0.:(A^Out).Z/Denominator;
        const FVector Edge=FMath::Lerp(A,B,FMath::Clamp(T,0.,1.));
        Gap=P.Size2D()-Edge.Size2D();
        Arc=Angle*50.*Scale.X;
        const double FromSeam=Far?-Arc:Arc;
        End=FMath::Min(FromSeam,ThatchEave::Segments*ThatchEave::Step*50.*Scale.X-FromSeam);
        Height=P.Z-Edge.Z;
        Alignment=FVector::Dist(Panel.GetRotation().RotateVector(-Out),Hand.GetRotation().GetAxisX());
    }
};
}

// Measure against the uploaded flat, in cm. A palm across an opening or
// on the outer face must fail even if the animation travels the full distance.
bool AObserverScene::CheckWallHands(const FWorkContact& Work,FStrokeTrace& Trace) const {
    FTransform Wall;
    if(!FlushWalls->GetInstanceTransform(Work.Wall,Wall,true)) return false;
    const FVector Half=Wall.GetScale3D()*50.;
    const FVector Axis(Work.Axis,0.);
    double Brace=0.;
    for(int32 Side=0;Side<2;++Side) {
        FTransform Hand,Upper,Lower;
        const int32 Arm=4*Work.Hand+2*Side+1;
        if(!(Side?RightHands:LeftHands)->GetInstanceTransform(Work.Hand,Hand,true) ||
           !UpperLimbs->GetInstanceTransform(Arm,Upper,true) ||
           !LowerLimbs->GetInstanceTransform(Arm,Lower,true)) return false;
        auto Check=[&](double Error){Trace.MaxError=FMath::Max(Trace.MaxError,Error);};
        Check(FMath::Abs(Upper.GetScale3D().Z*100.-31.));
        Check(FMath::Abs(Lower.GetScale3D().Z*100.-31.));
        Check(FVector::Dist(Upper.TransformPosition(FVector(0,0,50)),Lower.TransformPosition(FVector(0,0,-50))));
        Check(FVector::Dist(Lower.TransformPosition(FVector(0,0,50)),Hand.GetLocation()));
        FTransform Garment,Thigh,Shin,Foot;
        const int32 Channel=ClothStride*Work.Hand+Side+1;
        const auto& Cloth=Tunics->PerInstanceSMCustomData;
        if(!Tunics->GetInstanceTransform(Work.Hand,Garment,true) ||
           !UpperLimbs->GetInstanceTransform(Arm-1,Thigh,true) ||
           !LowerLimbs->GetInstanceTransform(Arm-1,Shin,true) ||
           !ReadFoot(Work.Hand,Side,Foot) ||
           Tunics->NumCustomDataFloats!=ClothStride || !Cloth.IsValidIndex(Channel) || !FMath::IsFinite(Cloth[Channel])) return false;
        const FVector Leg=Garment.GetRotation().UnrotateVector(Thigh.GetUnitAxis(EAxis::Z));
        Check(39.5*FMath::Abs(FMath::Atan2(Leg.X,-Leg.Z)-Cloth[Channel]));
        Check(FMath::Abs(Thigh.GetScale3D().Z*100.-39.5));
        Check(FMath::Abs(Shin.GetScale3D().Z*100.-39.5));
        Check(FVector::Dist(Thigh.TransformPosition(FVector(0,0,50)),Shin.TransformPosition(FVector(0,0,-50))));
        Check(FVector::Dist(Shin.TransformPosition(FVector(0,0,50)),Foot.TransformPosition(FVector(-6,0,0))));
        if(Work.PressZ<55.) {
            const FVector Knee=Shin.TransformPosition(FVector(0,0,-50));
            const FVector Ankle=Shin.TransformPosition(FVector(0,0,50));
            const FVector Toe=Foot.TransformPosition(FVector(12.25,Side?-3.72:3.72,-4));
            const double ToeZ=Foot.GetUnitAxis(EAxis::X).Z;
            const auto FloorAt=[this](FVector Pos){return DisplayedGround(Pos.X*.01,Pos.Y*.01)*100.;};
            Check(FMath::Abs(Knee.Z-5.8-FloorAt(Knee))-1.5);
            Check(FMath::Abs(Toe.Z-FloorAt(Toe))-1.5);
            Check(35.-((Knee-Ankle)|Axis));
            Check((ToeZ+.75)*100.);
            Check(12.+Half.Y+((Knee-Wall.GetLocation())|Axis));
        }
        const FVector Delta=Hand.TransformPosition(FVector(2,0,0))-Wall.GetLocation();
        const FVector Local=Wall.GetRotation().UnrotateVector(Delta);
        const double Gap=-(Delta|Axis)-Half.Y;
        Check(FVector::Dist(Hand.GetRotation().GetAxisX(),Axis)*100.);
        Check((1.-FMath::Abs(Wall.GetRotation().GetAxisY()|Axis))*100.);
        Check(FMath::Abs(Local.X)+7.-Half.X);
        Check(Local.Z+12.-Half.Z);
        Check(7.-Local.Z-Half.Z);
        if(!Side) {
            Check(FMath::Abs(Gap));
            Brace=Local.Z;
            continue;
        }
        Check(-Gap);
        Check(Gap-8.);
        const FVector Palm(Gap,Local.X,Local.Z-Brace);
        if(Trace.Samples) Trace.PeakStep=FMath::Max(Trace.PeakStep,FVector::Dist(Palm,Trace.PreviousPalm));
        Trace.PreviousPalm=Palm;
        if(Gap<.1) {
            ++Trace.Presses;
            Trace.MinY=FMath::Min(Trace.MinY,Palm.Z);
            Trace.MaxY=FMath::Max(Trace.MaxY,Palm.Z);
        }
        if(Gap>6.) ++Trace.Releases;
    }
    ++Trace.Samples;
    return Trace.MaxError<.15;
}

// Measure the rendered rig of a coworker of the selected farmer. Ignore
// other fields, missing detailed limbs and interrupted or unfinished trips.
void AObserverScene::SampleFieldArrivals() {
    for(int32 I=0;I<People.Num();++I) {
        const auto& P=People[I];
        if(P.WorkField!=FarmTrace.Field || P.RiseRig==INDEX_NONE) continue;
        const auto* A=FieldArrivals.Find(P.Id);
        if(!A) continue;
        auto& S=ArrivalSamples.FindOrAdd(P.Id);
        if(S.Frames<0) continue;
        const double Size=FMath::Clamp(P.Age/16.f,.45f,1.f);
        FTransform Body;
        if(!Citizens->GetInstanceTransform(I,Body,true) || Body.ContainsNaN()) {S.Error=MAX_dbl; continue;}
        const FVector Hip=Body.GetLocation()-Body.GetRotation().GetAxisZ()*(27.*Size);
        for(int32 J=0;J<People.Num();++J) {
            const auto& Other=People[J];
            if(I==J || Other.WorkField!=P.WorkField || !FieldPlaces.Contains(Other.Id)) continue;
            FTransform Neighbour;
            if(!Citizens->GetInstanceTransform(J,Neighbour,true) || Neighbour.ContainsNaN()) {
                S.Error=MAX_dbl;
                continue;
            }
            const double OtherSize=FMath::Clamp(Other.Age/16.f,.45f,1.f);
            const FVector At=Neighbour.GetLocation()-Neighbour.GetRotation().GetAxisZ()*(27.*OtherSize);
            S.Clearance=FMath::Min(S.Clearance,FVector::Dist2D(Hip,At));
        }
        const double Distance=FVector::Dist2D(Hip,S.Frames?S.Previous:FVector(A->Walk.From*100.,0.));
        S.Travel+=Distance;
        S.Peak=FMath::Max(S.Peak,Distance);
        S.Previous=Hip;
        ++S.Frames;
        const double T=A->Walk.Progress(BuildingMinute);
        if(T>0. && T<1.) ++S.Walking;
        if(BuildingMinute>A->Finish && BuildingMinute<A->End) ++S.Lowering;
        double Best=MAX_dbl;
        for(int32 Side=0;Side<2;++Side) {
            FTransform Shoe;
            if(!ReadFoot(P.RiseRig,Side,Shoe)) {S.Error=MAX_dbl; continue;}
            if(BuildingMinute<=A->Finish) {
                const FVector Sole=Shoe.TransformPosition(FVector(0,0,-5));
                const double Gap=Sole.Z-100.*DisplayedGround(Sole.X*.01,Sole.Y*.01);
                Best=FMath::Min(Best,Gap);
                S.Lift[Side]=FMath::Max(S.Lift[Side],Gap);
            }
            for(int32 Arm=0;Arm<2;++Arm) {
                FTransform Upper,Lower;
                const int32 Bone=P.RiseRig*4+Side*2+Arm;
                if(!UpperLimbs->GetInstanceTransform(Bone,Upper,true) ||
                   !LowerLimbs->GetInstanceTransform(Bone,Lower,true) ||
                   Upper.ContainsNaN() || Lower.ContainsNaN()) {S.Error=MAX_dbl; continue;}
                const double Length=(Arm?32.:39.5)*Size;
                S.Error=FMath::Max(S.Error,FMath::Abs(Upper.GetScale3D().Z*100.-Length));
                S.Error=FMath::Max(S.Error,FMath::Abs(Lower.GetScale3D().Z*100.-Length));
                S.Error=FMath::Max(S.Error,FVector::Dist(Upper.TransformPosition(FVector(0,0,50)),
                    Lower.TransformPosition(FVector(0,0,-50))));
            }
        }
        if(BuildingMinute<=A->Finish) S.Gap=FMath::Max(S.Gap,FMath::Abs(Best));
        if(BuildingMinute<A->End) continue;
        const double Miss=FVector2D::Distance(FVector2D(Hip),A->Walk.To*100.);
        const bool Pass=S.Frames>=20 && S.Walking>=8 && S.Lowering>=3 && S.Travel>100. &&
            S.Peak<32. && S.Gap<.15 && S.Error<.15 && Miss<.1 && S.Lift[0]>4. && S.Lift[1]>4. &&
            S.Clearance>159. && S.Clearance<MAX_dbl &&
            Body.GetRotation().GetAxisZ().Z<.9 && !P.Trip && !P.Asleep;
        UE_LOG(LogTemp,Display,TEXT("TCE_FIELD_ARRIVAL_%s id=%llu field=%llu frames=%d walk=%d settle=%d travel_cm=%.2f peak_cm=%.2f sole_cm=%.3f joint_cm=%.3f miss_cm=%.3f lift_cm=%.1f,%.1f clearance_cm=%.2f"),
            Pass?TEXT("OK"):TEXT("FAILED"),P.Id,P.WorkField,S.Frames,S.Walking,S.Lowering,
            S.Travel,S.Peak,S.Gap,S.Error,Miss,S.Lift[0],S.Lift[1],S.Clearance==MAX_dbl?0.:S.Clearance);
        S.Frames=-1;
    }
}

// Read the articulated resident back from the instance pools. All distances
// are in adult centimetres so short workers use the same anatomical limits.
void AObserverScene::SampleFarmReach() {
    const auto* Farmer=People.FindByPredicate([&](const auto& P){return P.Id==FarmTrace.Id;});
    if(!Farmer || Farmer->Asleep || Farmer->Rise<1. || Farmer->RiseRig==INDEX_NONE ||
       Farmer->Action!=uint8(tce::wire::PersonAction::Farming)) {
        if(FarmTrace.Samples) FarmTrace.Broken=true;
        return;
    }
    const int32 Slot=Farmer->RiseRig;
    const double Size=FMath::Clamp(Farmer->Age/16.f,.45f,1.f);
    auto& T=FarmTrace;
    if(!T.Samples) {
        T.Field=Farmer->WorkField;
        T.Operation=Farmer->Operation;
    }
    if(T.Field!=Farmer->WorkField || T.Operation!=Farmer->Operation) T.Broken=true;
    const int32* FieldIndex=FieldById.Find(T.Field);
    const auto* Place=FieldPlaces.Find(Farmer->Id);
    const bool AtPlot=FieldIndex && Place && Place->Plot==T.Field &&
        FieldPresentations[*FieldIndex].Bounds.IsInside(Place->Root) &&
        PresentedFieldRev.IsSet() && PresentedFieldRev.GetValue()==FieldRev;
    if(AtPlot) ++T.AtField;
    if(Farmer->Operation==tce::wire::FarmOperation::Thresh &&
       HomeAreas.IsValidIndex(Farmer->HomeArea) && WorkSiteRev==BuildingRev) {
        const auto& Home=HomeAreas[Farmer->HomeArea];
        if(Home.Household==Farmer->Household && Home.Places.IsValidIndex(Farmer->HomeSlot) &&
           FVector2D::Distance(Home.Centre,Farmer->Pos)<=.1) ++T.AtHome;
    }
    for(int32 Side=0;Side<2;++Side) {
        FTransform Upper,Lower,Hand;
        const int32 Index=Slot*4+Side*2+1;
        if(!UpperLimbs->GetInstanceTransform(Index,Upper,true) ||
            !LowerLimbs->GetInstanceTransform(Index,Lower,true) ||
            !(Side?RightHands:LeftHands)->GetInstanceTransform(Slot,Hand,true) ||
            Upper.ContainsNaN() || Lower.ContainsNaN() || Hand.ContainsNaN()) {
            T.Broken=true;
            return;
        }
        auto Check=[&](double Cm){ T.Error=FMath::Max(T.Error,FMath::Abs(Cm)/Size); };
        Check(Upper.GetScale3D().Z*100.-32.*Size);
        Check(Lower.GetScale3D().Z*100.-32.*Size);
        Check(FVector::Dist(Upper.TransformPosition(FVector(0,0,50)),Lower.TransformPosition(FVector(0,0,-50))));
        Check(FVector::Dist(Lower.TransformPosition(FVector(0,0,50)),Hand.GetLocation()));
        const FVector Palm=Hand.GetLocation();
        if(AtPlot && (T.Operation==tce::wire::FarmOperation::Prepare || T.Operation==tce::wire::FarmOperation::Tend)) {
            const double Gap=FieldFingerGap(T.Field,Hand,Side)/Size;
            T.Gap=FMath::Min(T.Gap,Gap);
            if(FMath::Abs(Gap)<.20) ++T.Touches[Side];
            if(Gap>8.) ++T.Releases[Side];
        }
        if(T.Samples) T.Peak=FMath::Max(T.Peak,FVector::Dist(T.Previous[Side],Palm)/Size);
        else T.Start[Side]=Palm;
        T.Previous[Side]=Palm;
        const double HandDelta=(Palm.Z-T.Start[Side].Z)/Size;
        T.Low[Side]=FMath::Min(T.Low[Side],HandDelta);
        T.High[Side]=FMath::Max(T.High[Side],HandDelta);
    }
    ++T.Samples;
}

void AObserverScene::SampleWallStroke() {
    const auto* Work=WorkContacts.Find(FollowId);
    if(!Work || Work->Wall==INDEX_NONE || Work->Hand==INDEX_NONE) {
        if(WallTrace.Samples && WallTrace.Builder==FollowId) ++WallTrace.Interruptions;
        return;
    }
    const auto* Person=People.FindByPredicate([this](const FWalker& P){return P.Id==FollowId;});
    if(!Person) return;
    if(WallTrace.Builder!=FollowId || WallTrace.Building!=Person->WorkBuilding) {
        WallTrace={};
        WallTrace.Builder=FollowId;
        WallTrace.Building=Person->WorkBuilding;
    }
    if(!CheckWallHands(*Work,WallTrace)) WallTrace.MaxError=MAX_dbl;
    // Count complete returns from the rendered palm, independent of the clock
    // used by the pose solver. Hysteresis excludes jitter along the surface.
    if(WallTrace.Last>0.) WallTrace.Seconds+=WalkNow-WallTrace.Last;
    WallTrace.Last=WalkNow;
    if(WallTrace.PreviousPalm.X>6.) WallTrace.Lifted=true;
    if(WallTrace.Lifted && WallTrace.PreviousPalm.X<.1) {
        ++WallTrace.Returns;
        WallTrace.Lifted=false;
    }
}

// Diagnostic only. Read back the actual moving instances throughout a live
// stroke, independently of the pose solver and the kernel update interval.
void AObserverScene::SampleRoofStroke() {
    const auto* Work=WorkContacts.Find(FollowId);
    if(!Work || Work->Hand==INDEX_NONE || !Work->Sweep ||
       (GroundRepairSite?!Work->Bay:Work->Board==INDEX_NONE)) return;
    const auto* Person=People.FindByPredicate([this](const FWalker& P){return P.Id==FollowId;});
    if(!Person) return;
    const auto* Site=WorkSites.Find(Person->WorkBuilding);
    if(!Site || !RoofMembers.IsValidIndex(Site->Panel)) return;
    MeasureStroke(*Person,*Work,StrokeTrace);
}

// Test the rendered soles against the displayed surface. Infer contact
// from clearance alone, independently of the gait's scheduled stance.
void AObserverScene::SampleRouteFeet(bool Inspect) {
    auto& Trace=RouteTrace;
    const auto* P=People.FindByPredicate([this](const FWalker& W){return W.Id==FollowId;});
    if(P && P->RiseRig!=INDEX_NONE && RouteLook(*P,CrowdPoseMinute).IsSet()) {
        if(P->Trip!=Trace.Trip || P->Id!=Trace.Person || P->Rev!=Trace.Rev) {
            Trace=FRouteTrace{};
            Trace.Person=P->Id;
            Trace.Trip=P->Trip;
            Trace.Rev=P->Rev;
        }
        const auto Root=WalkerPosition(*P,CrowdPoseMinute)*100.;
        if(P->RouteFeet && P->WalkShape==ELoadShape::Thatch) {
            const auto Cargo=Carried.FindRef(P->Id);
            FTransform Sheaf;
            const UStaticMesh* Mesh=ReedLoads->GetStaticMesh();
            if(!Mesh || Mesh->GetName()!=TEXT("ReedBundle") || Cargo.Shape!=P->WalkShape ||
               !ReedLoads->GetInstanceTransform(P->WalkLoad,Sheaf,true) || Sheaf.ContainsNaN()) {
                UE_LOG(LogTemp,Error,TEXT("TCE_ROUTE_SHEAF_MISSING"));
                return;
            }
            for(int32 Side=0;Side<2;++Side) {
                FTransform Palm;
                const auto* Hand=Side?RightHands.Get():LeftHands.Get();
                if(!Hand->GetInstanceTransform(P->RiseRig,Palm,true) || Palm.ContainsNaN()) {
                    UE_LOG(LogTemp,Error,TEXT("TCE_ROUTE_SHEAF_MISSING hand=%d"),Side);
                    return;
                }
                const FVector Pad=Palm.TransformPosition(FVector(2.,0.,0.));
                const FVector Grip=Sheaf.TransformPosition(FVector(0.,Side?50.:-50.,0.));
                Trace.SheafGrip=FMath::Max(Trace.SheafGrip,FVector::Distance(Pad,Grip));
                // Measure the rendered elbow relative to the straight
                // shoulder-to-wrist line in the load's moving frame.
                FTransform Upper,Lower;
                const int32 Bone=P->RiseRig*4+Side*2+1;
                if(!UpperLimbs->GetInstanceTransform(Bone,Upper,true) ||
                   !LowerLimbs->GetInstanceTransform(Bone,Lower,true) ||
                   Upper.ContainsNaN() || Lower.ContainsNaN()) {
                    UE_LOG(LogTemp,Error,TEXT("TCE_ROUTE_SHEAF_MISSING arm=%d"),Side);
                    return;
                }
                const FVector End(0,0,50);
                const FVector Shoulder=Upper.TransformPosition(-End);
                const FVector Elbow=Upper.TransformPosition(End);
                const FVector Wrist=Lower.TransformPosition(End);
                const double Stature=FMath::Clamp(P->Age/16.f,.45f,1.f);
                const int32 First=HandStride*P->RiseRig;
                const auto& Data=Hand->PerInstanceSMCustomData;
                if(!Data.IsValidIndex(First+8)) {
                    UE_LOG(LogTemp,Error,TEXT("TCE_ROUTE_SHEAF_MISSING fingers=%d"),Side);
                    return;
                }
                const double SheafWidth=Sheaf.GetScale3D().Y*100./Stature;
                double MinCurl=1.,MaxCurl=0.;
                for(int32 K=0;K<4;++K) {
                    const double Curl=Data[First]+Data[First+5+K];
                    if(!FMath::IsFinite(Curl) || Curl<0. || Curl>1.) {
                        UE_LOG(LogTemp,Error,TEXT("TCE_ROUTE_SHEAF_MISSING curl=%d"),K);
                        return;
                    }
                    const double Gap=SheafGrip::Clearance(K,Curl,SheafWidth);
                    Trace.PadNear=FMath::Min(Trace.PadNear,Gap);
                    Trace.PadFar=FMath::Max(Trace.PadFar,Gap);
                    Trace.OriginalFar=FMath::Max(Trace.OriginalFar,SheafGrip::Clearance(K,Data[First],SheafWidth));
                    MinCurl=FMath::Min(MinCurl,Curl);
                    MaxCurl=FMath::Max(MaxCurl,Curl);
                }
                Trace.CurlSpread=FMath::Max(Trace.CurlSpread,MaxCurl-MinCurl);
                const double Out=(Elbow-(Shoulder+Wrist)*.5)|Sheaf.GetUnitAxis(EAxis::Y);
                const double Bend=Out*(Side?1.:-1.)/Stature;
                Trace.BendMin[Side]=FMath::Min(Trace.BendMin[Side],Bend);
                Trace.BendMax[Side]=FMath::Max(Trace.BendMax[Side],Bend);
                Trace.ArmError=FMath::Max(Trace.ArmError,FVector::Dist(Elbow,Lower.TransformPosition(-End)));
                Trace.ArmError=FMath::Max(Trace.ArmError,FVector::Dist(Wrist,Palm.GetLocation()));
                for(const auto& Segment:{Upper,Lower}) {
                    Trace.ArmError=FMath::Max(Trace.ArmError,FMath::Abs(100.*Segment.GetScale3D().Z-32.*Stature));
                }
            }
            FTransform Shirt;
            if(!Tunics->GetInstanceTransform(P->RiseRig,Shirt,true) || Shirt.ContainsNaN()) {
                UE_LOG(LogTemp,Error,TEXT("TCE_ROUTE_SHEAF_MISSING torso"));
                return;
            }
            const FVector Up=Shirt.GetUnitAxis(EAxis::Z);
            const double Lean=FMath::RadiansToDegrees(FMath::Atan2(-(Up|Sheaf.GetUnitAxis(EAxis::X)),Up.Z));
            const double Bank=FMath::RadiansToDegrees(FMath::Atan2(Up|Sheaf.GetUnitAxis(EAxis::Y).GetSafeNormal2D(),Up.Z));
            Trace.LeanMin=FMath::Min(Trace.LeanMin,Lean);
            Trace.LeanMax=FMath::Max(Trace.LeanMax,Lean);
            Trace.BankMin=FMath::Min(Trace.BankMin,Bank);
            Trace.BankMax=FMath::Max(Trace.BankMax,Bank);
            const double Tilt=FMath::RadiansToDegrees(FMath::Acos(Sheaf.GetUnitAxis(EAxis::Z).Z));
            Trace.LoadTilt=FMath::Max(Trace.LoadTilt,Tilt);
            Trace.SheafKg=Cargo.Kg;
            Trace.SheafHeight=Sheaf.GetScale3D().Z*100.;
            ++Trace.Sheaves;
        }
        if(Trace.Samples) Trace.Travel+=FVector2D::Distance(Trace.Previous,Root);
        Trace.Previous=Root;
        ++Trace.Samples;
        double Lowest=MAX_dbl;
        for(int32 Side=0;Side<2;++Side) {
            FTransform Shoe;
            if(!ReadFoot(P->RiseRig,Side,Shoe)) {
                UE_LOG(LogTemp,Error,TEXT("TCE_ROUTE_FOOT_MISSING"));
                return;
            }
            auto& Foot=Trace.Feet[Side];
            const FVector Sole=Shoe.TransformPosition(FVector(0,0,-5));
            const double Gap=Sole.Z-100.*DisplayedGround(Sole.X*.01,Sole.Y*.01);
            Lowest=FMath::Min(Lowest,FMath::Abs(Gap));
            Trace.Penetration=FMath::Max(Trace.Penetration,-Gap);
            if(P->RouteFeet) {
                // Test the rendered toe and heel, without assuming which
                // foot is in stance or reading the fitted stride phase.
                const double Down=FMath::RadiansToDegrees(FMath::Asin(-Shoe.GetUnitAxis(EAxis::X).Z));
                auto EdgeGap=[&](FVector Point) {
                    const FVector Edge=Shoe.TransformPosition(Point);
                    const double D=Edge.Z-100.*DisplayedGround(Edge.X*.01,Edge.Y*.01);
                    Trace.EdgeDepth=FMath::Max(Trace.EdgeDepth,-D);
                    return FMath::Abs(D);
                };
                const double Toe=EdgeGap(FVector(11.85,Side?-3.72:3.72,-4.55));
                const double Heel=EdgeGap(FVector(-9.8,0,-5));
                if(Gap<.12) Foot.ToeOff=Foot.Airborne=false;
                if(Down>10. && Toe<.5) {
                    Foot.Push=FMath::Max(Foot.Push,Down);
                    Foot.ToeOff=true;
                }
                if(Foot.ToeOff && Toe>2. && Heel>2.) Foot.Airborne=true;
                if(Down<-6. && Heel<.5) {
                    Foot.Strike=FMath::Max(Foot.Strike,-Down);
                    if(Foot.Airborne) ++Foot.Rolls;
                    Foot.ToeOff=Foot.Airborne=false;
                }
            }
            Foot.Lift=FMath::Max(Foot.Lift,Gap);
            if(FMath::Abs(Gap)<.12) {
                if(Foot.Held) {
                    Trace.Slip=FMath::Max(Trace.Slip,FVector::Dist(Foot.Anchor,Sole));
                    ++Trace.Holds;
                } else {
                    Foot.Anchor=Sole;
                    ++Foot.Plants;
                }
                Foot.Held=true;
            } else Foot.Held=false;
        }
        Trace.Support=FMath::Max(Trace.Support,Lowest);
    } else {
        for(auto& Foot:Trace.Feet) Foot.Held=false;
    }
    if(Inspect) UE_LOG(LogTemp,Display,TEXT("TCE_ROUTE_FEET id=%llu trip=%llu samples=%d holds=%d plants=%d,%d lift_cm=%.3f,%.3f slip_cm=%.4f support_cm=%.4f penetration_cm=%.4f travel_cm=%.1f speed=%.3f"),
        Trace.Person,Trace.Trip,Trace.Samples,Trace.Holds,Trace.Feet[0].Plants,Trace.Feet[1].Plants,
        Trace.Feet[0].Lift,Trace.Feet[1].Lift,Trace.Slip,Trace.Support,Trace.Penetration,Trace.Travel,Speed);
    if(Inspect) UE_LOG(LogTemp,Display,TEXT("TCE_ROUTE_ROLL id=%llu trip=%llu cycles=%d,%d push_deg=%.2f,%.2f strike_deg=%.2f,%.2f edge_depth_cm=%.4f"),
        Trace.Person,Trace.Trip,Trace.Feet[0].Rolls,Trace.Feet[1].Rolls,
        Trace.Feet[0].Push,Trace.Feet[1].Push,Trace.Feet[0].Strike,Trace.Feet[1].Strike,Trace.EdgeDepth);
    if(Inspect && Trace.Sheaves) UE_LOG(LogTemp,Display,TEXT("TCE_ROUTE_SHEAF id=%llu trip=%llu samples=%d kg=%.3f height_cm=%.3f grip_cm=%.4f lean_deg=%.3f,%.3f bank_deg=%.3f,%.3f tilt_deg=%.3f"),
        Trace.Person,Trace.Trip,Trace.Sheaves,Trace.SheafKg,Trace.SheafHeight,Trace.SheafGrip,
        Trace.LeanMin,Trace.LeanMax,Trace.BankMin,Trace.BankMax,Trace.LoadTilt);
    if(Inspect && Trace.Sheaves) UE_LOG(LogTemp,Display,TEXT("TCE_ROUTE_PADS id=%llu trip=%llu near_cm=%.4f far_cm=%.4f before_cm=%.4f spread=%.5f"),
        Trace.Person,Trace.Trip,Trace.PadNear,Trace.PadFar,Trace.OriginalFar,Trace.CurlSpread);
    if(Inspect && Trace.Sheaves) UE_LOG(LogTemp,Display,TEXT("TCE_ROUTE_ARMS id=%llu trip=%llu error_cm=%.4f left_cm=%.3f,%.3f right_cm=%.3f,%.3f"),
        Trace.Person,Trace.Trip,Trace.ArmError,Trace.BendMin[0],Trace.BendMax[0],Trace.BendMin[1],Trace.BendMax[1]);
}

bool AObserverScene::ReadFoot(int32 Rig,int32 Side,FTransform& Out) const {
    return (Side?RightFeet:LeftFeet)->GetInstanceTransform(Rig,Out,true) && !Out.ContainsNaN();
}

// A camera cutaway zeroes the instance scale. Check that separately
// before measuring a remaining worker against the installed surface.
bool AObserverScene::ReadInstalledPanel(int32 Index,FTransform& Panel) const {
    if(!RoofMembers.IsValidIndex(Index)) return false;
    const auto& Member=RoofMembers[Index];
    if(!Member.Pool->GetInstanceTransform(Member.Slot,Panel,true)) return false;
    for(const int32 Hidden:{ApproachRoof,OpenRoof,DepartingRoof}) {
        if(!RoofFootprints.IsValidIndex(Hidden)) continue;
        const auto& Roof=RoofFootprints[Hidden];
        if(Index<Roof.First || Index>=Roof.End) continue;
        if(!Panel.GetScale3D().IsNearlyZero() || !Panel.GetLocation().Equals(Member.Built.GetLocation(),.1))
            return false;
        Panel=Member.Built;
        return true;
    }
    return !Panel.GetScale3D().IsNearlyZero();
}

// Far-side chords only exist on a partial roof if the next paid mesh
// meets the same radial cut. Check the uploaded instances, even on a
// close inspection where the cutaway has temporarily hidden the roof.
bool AObserverScene::ReadSharedEdge(const FWorkSite& Site,const FTransform& Leading) const {
    if(!Site.RimOut.IsZero()) return true;
    FTransform Next;
    if(!RoofMembers.IsValidIndex(Site.NextSector) || Site.NextSector!=Site.Panel+1 ||
       RoofMembers[Site.Panel].Pool!=RoofWedges || RoofMembers[Site.NextSector].Pool!=RoofWedges ||
       !ReadInstalledPanel(Site.NextSector,Next) ||
       !Next.GetLocation().Equals(Leading.GetLocation(),.05) ||
       !Next.GetScale3D().Equals(Leading.GetScale3D(),.0001)) return false;
    const FVector Cut=Next.GetRotation().GetAxisX().RotateAngleAxis(-22.5,FVector::UpVector);
    return Cut.Equals(Leading.GetRotation().GetAxisX(),.0001);
}

void AObserverScene::MeasureStroke(const FWalker& Resident,const FWorkContact& Contact,FStrokeTrace& Trace) const {
    const auto* Person=&Resident;
    const auto* Work=&Contact;
    const auto* Site=WorkSites.Find(Person->WorkBuilding);
    if(!Site || !RoofMembers.IsValidIndex(Site->Panel)) { Trace.MaxError=MAX_dbl; return; }
    if(Trace.Builder!=Person->Id || Trace.Building!=Person->WorkBuilding) {
        Trace={};
        Trace.Builder=Person->Id;
        Trace.Building=Person->WorkBuilding;
    }
    const auto& Member=RoofMembers[Site->Panel];
    FTransform Panel;
    if(!ReadInstalledPanel(Site->Panel,Panel) ||
       (Member.Pool==RoofWedges && Work->Sweep>0. && !ReadSharedEdge(*Site,Panel))) {
        Trace.MaxError=MAX_dbl;
        return;
    }
    const double Size=Work->Bay?FMath::Clamp(Person->Age/16.f,.45f,1.f):1.;
    if(!Site->RimOut.IsZero()) {
        const FVector Out=Site->RimOut.RotateAngleAxis(22.5*Work->Bay,FVector::UpVector);
        Panel.SetRotation(Out.Rotation().Quaternion());
    }
    if(Work->Bay) {
        if(!Trace.Samples) Trace.FirstRoot=Work->Root;
        Trace.MaxDrift=FMath::Max(Trace.MaxDrift,100.*FVector2D::Distance(Trace.FirstRoot,Work->Root));
    }
    const FVector Scale=Panel.GetScale3D();
    const FVector Face=Panel.GetRotation().GetAxisX();
    double Y[2];
    for(int32 Side=0;Side<2;++Side) {
        FTransform Hand,Upper,Lower;
        const int32 Arm=4*Work->Hand+2*Side+1;
        if(!(Side?RightHands:LeftHands)->GetInstanceTransform(Work->Hand,Hand,true) ||
           !UpperLimbs->GetInstanceTransform(Arm,Upper,true) ||
           !LowerLimbs->GetInstanceTransform(Arm,Lower,true)) {Trace.MaxError=MAX_dbl;return;}
        const FVector Local=Panel.InverseTransformPosition(Hand.TransformPosition(FVector(2,0,0)));
        double Gap=(-50.-Local.X)*Scale.X;
        Y[Side]=Local.Y*Scale.Y;
        auto Check=[&](double Error){Trace.MaxError=FMath::Max(Trace.MaxError,Error);};
        Check(FMath::Abs(Upper.GetScale3D().Z*100.-31.*Size));
        Check(FMath::Abs(Lower.GetScale3D().Z*100.-31.*Size));
        Check(FVector::Dist(Upper.TransformPosition(FVector(0,0,50)),Lower.TransformPosition(FVector(0,0,-50))));
        Check(FVector::Dist(Lower.TransformPosition(FVector(0,0,50)),Hand.GetLocation()));
        if(Member.Pool==RoofWedges || !Site->RimOut.IsZero()) {
            FTransform Thigh,Shin,Foot;
            if(!UpperLimbs->GetInstanceTransform(Arm-1,Thigh,true) ||
               !LowerLimbs->GetInstanceTransform(Arm-1,Shin,true) ||
               !ReadFoot(Work->Hand,Side,Foot)) {Trace.MaxError=MAX_dbl;return;}
            Check(FMath::Abs(Thigh.GetScale3D().Z*100.-39.5*Size));
            Check(FMath::Abs(Shin.GetScale3D().Z*100.-39.5*Size));
            Check(FVector::Dist(Thigh.TransformPosition(FVector(0,0,50)),Shin.TransformPosition(FVector(0,0,-50))));
            Check(FVector::Dist(Shin.TransformPosition(FVector(0,0,50)),Foot.TransformPosition(FVector(-6,0,0))));
            const FSectorTouch Touch(Panel,Hand,Work->Sweep>0.);
            if(Work->Bay) {
                const FVector Sole=Foot.TransformPosition(FVector(0,0,-5));
                const double Error=FMath::Abs(Sole.Z-DisplayedGround(Sole.X*.01,Sole.Y*.01)*100.);
                Trace.MaxSole=FMath::Max(Trace.MaxSole,Error);
                Check(Error);
            }
            // Normalize arc and lift to compare strokes across body scales.
            Gap=Touch.Gap/Size;
            Y[Side]=Touch.Arc/Size;
            // Check the material input against the measured palm gap on the
            // uploaded panel. Both hands must have their own contact state.
            const auto* Fingers=Side?RightHands.Get():LeftHands.Get();
            if(!Fingers->PerInstanceSMCustomData.IsValidIndex(HandStride*Work->Hand+1) ||
               Fingers->PerInstanceSMCustomData[HandStride*Work->Hand+1]!=0.f ||
               !Fingers->GetMaterial(0) || Fingers->GetMaterial(0)->GetName()!=TEXT("HandMaterial")) {
                Trace.MaxError=MAX_dbl;
                return;
            }
            const double Bend=Fingers->PerInstanceSMCustomData[HandStride*Work->Hand];
            const double Full=FMath::Min(.94,.74*Scale.X/Scale.Z);
            const double Expected=Full*(1.-.92*FMath::SmoothStep(0.,7.,Gap));
            if(!FMath::IsFinite(Bend) || Bend<0. || Bend>.941) Trace.MaxError=MAX_dbl;
            Trace.BendError=FMath::Max(Trace.BendError,FMath::Abs(Bend-Expected));
            Trace.PeakBend=FMath::Max(Trace.PeakBend,Bend);
            if(Side==(Work->Sweep>0.)) {
                Trace.Curled+=Gap<.1 && Bend>.98*Full;
                Trace.Opened+=Gap>6. && Bend<.15*Full;
            }
            Check(10.*Touch.Alignment);
            Check(6.8-Touch.End);
            Check(FMath::Abs(Touch.Height));
            if(Side!=(Work->Sweep>0.)) Check(FMath::Abs(Y[Side]-(Work->Sweep>0.?-1.:1.)*ThatchEave::StanceCm));
        } else {
            Check(10.*FVector::Dist(Hand.GetRotation().GetAxisX(),Face));
            Check(FMath::Abs(Y[Side])+6.8-Scale.Y*50.);
            Check(Local.Z*Scale.Z+11.2-Scale.Z*50.);
            Check(6.8-Local.Z*Scale.Z-Scale.Z*50.);
        }
        if(Side==(Work->Sweep>0.)) {
            // Relative to the paid edge, so moving the whole staging bay
            // cannot count as the resident moving a hand.
            const FVector Palm(Gap,Y[Side],Local.Z*Scale.Z);
            if(Trace.Samples) Trace.PeakStep=FMath::Max(Trace.PeakStep,FVector::Dist(Palm,Trace.PreviousPalm));
            Trace.PreviousPalm=Palm;
            Check(-Gap);
            Check(Gap-8.);
            if(Gap<.1) ++Trace.Presses;
            if(Gap>6.) ++Trace.Releases;
        } else Check(FMath::Abs(Gap));
    }
    const double Span=Y[1]-Y[0];
    Trace.MinY=FMath::Min(Trace.MinY,Span);
    Trace.MaxY=FMath::Max(Trace.MaxY,Span);
    ++Trace.Samples;
}

// Measure the uploaded crew, shoes and wrists through a witnessed transition
// from working indoors to the first repair of the covering.
void AObserverScene::SampleApproach() {
    auto& S=ApproachTrace;
    if(WorkSiteRev!=BuildingRev || FollowId!=S.Id) return;
    const int32 Index=People.IndexOfByPredicate([&](const FWalker& P){return P.Id==S.Id;});
    const auto* Door=Entrances.Find(S.Building);
    if(Index==INDEX_NONE || !Door) return;
    const auto& P=People[Index];
    if(P.WorkBuilding!=S.Building || P.Asleep || P.Trip || P.BlockUntilMinute ||
       P.Action!=uint8(tce::wire::PersonAction::Building)) {
        if(S.Ready && !S.Presses) S.Failed=true;
        return;
    }
    auto HipAt=[&](int32 I) {
        FTransform Body;
        if(!Citizens->GetInstanceTransform(I,Body,true)) S.Failed=true;
        return Body.GetLocation()-Body.GetRotation().GetAxisZ()*(27.*FMath::Clamp(People[I].Age/16.f,.45f,1.f));
    };
    const FVector Hip=HipAt(Index);
    const auto* R=YardWalk(P.Id);
    if(!S.Ready && !IndoorBuilders.Contains(P.Id)) return;
    if(S.Ready) {
        const double Step=FVector::Dist2D(Hip,S.Last);
        S.Peak=FMath::Max(S.Peak,Step);
        S.Distance+=Step;
    }
    S.Last=Hip;
    for(int32 I=0;I<People.Num();++I) {
        if(I==Index || People[I].WorkBuilding!=S.Building || People[I].Trip) continue;
        ++S.Crew;
        S.Gap=FMath::Min(S.Gap,FVector::Dist2D(Hip,HipAt(I)));
    }
    const bool Open=RoofFootprints.IsValidIndex(OpenRoof) && RoofFootprints[OpenRoof].Building==S.Building;
    if(IndoorBuilders.Contains(P.Id)) {
        S.Failed |= !Open || WorkContacts.Contains(P.Id) || S.Inside>0;
        ++S.Ready;
        return;
    }
    const auto* Work=WorkContacts.Find(P.Id);
    if(!Work || P.RiseRig==INDEX_NONE) { S.Failed=true; return; }
    FTransform Head;
    if(!ResidentFaces->GetInstanceTransform(P.RiseRig,Head,true) || Head.ContainsNaN()) S.Failed=true;
    else S.Face=Head.GetLocation();
    if(!R) {
        FStrokeTrace Trace;
        if(Work->Hand==INDEX_NONE) { S.Failed=true; return; }
        MeasureStroke(P,*Work,Trace);
        S.Contact=FMath::Max(S.Contact,Trace.MaxError);
        S.Failed |= Open || !S.Outside || Trace.Samples!=1 ||
            !FVector2D(Hip).Equals(Work->Root*100.,.1);
        ++S.Presses;
        return;
    }
    S.Failed |= !R->Move.Walk.Outbound || Work->Hand!=INDEX_NONE || S.Presses>0;
    const auto Out=(Door->Door-Door->Centre).GetSafeNormal();
    const auto Delta=FVector2D(Hip)-Door->Door;
    const double Radius=FVector2D::Distance(FVector2D(Hip),Door->Centre)-(Door->Door-Door->Centre).Size();
    if(Radius < -55.) {
        S.Failed |= !Open || S.Door>0;
        ++S.Inside;
    } else if(Radius>55.) {
        S.Failed |= Open || !S.Door;
        ++S.Outside;
    } else if(FMath::Abs(Delta|Out)<25.) {
        S.Failed |= FMath::Abs(Delta^Out)>6.;
        ++S.Door;
    } else if((Delta|Out)<-55.) S.Failed=true;
    double Best=MAX_dbl;
    for(int32 Side=0;Side<2;++Side) {
        FTransform Shoe;
        if(!ReadFoot(P.RiseRig,Side,Shoe)) {S.Failed=true;return;}
        const FVector Sole=Shoe.TransformPosition(FVector(0,0,-5));
        double Floor=DisplayedGround(Sole.X*.01,Sole.Y*.01)*100.;
        if(Work->Board!=INDEX_NONE) for(int32 N=0;N<2;++N) {
            FTransform Board;
            if(!Decks->GetInstanceTransform(Work->Board+N,Board,true)) {S.Failed=true;return;}
            const FVector Local=Board.InverseTransformPosition(Sole);
            if(FMath::Abs(Local.X)<=50. && FMath::Abs(Local.Y)<=51.)
                Floor=Board.TransformPosition(FVector(0,0,50)).Z;
        }
        S.Failed |= Sole.Z<Floor-.15;
        Best=FMath::Min(Best,FMath::Abs(Sole.Z-Floor));
    }
    S.Sole=FMath::Max(S.Sole,Best);
}

void AObserverScene::SampleReturn() {
    auto& S=ReturnTrace;
    const int32 I=People.IndexOfByPredicate([&](const FWalker& P){return P.Id==S.Id;});
    if(I==INDEX_NONE || WorkSiteRev!=BuildingRev) return;
    const auto& P=People[I];
    FTransform Body;
    if(P.RiseRig==INDEX_NONE || !Citizens->GetInstanceTransform(I,Body,true)) {
        S.Failed=true;
        return;
    }
    const double Size=FMath::Clamp(P.Age/16.f,.45f,1.f);
    const FVector Hip=Body.GetLocation()-Body.GetRotation().GetAxisZ()*(27.*Size);
    const FVector2D At=FVector2D(Hip)*.01;
    const auto* R=YardWalk(P.Id);
    auto ReadWrists=[&](bool Check) {
        for(int32 Side=0;Side<2;++Side) {
            FTransform Hand;
            if(!(Side?RightHands:LeftHands)->GetInstanceTransform(P.RiseRig,Hand,true)) {
                S.Failed=true;
                return;
            }
            if(Check) {
                const double Change=FVector::Dist(Hand.GetLocation(),S.Wrists[Side]);
                S.WristStep=FMath::Max(S.WristStep,Change);
                S.ReachChange+=Change;
            }
            S.Wrists[Side]=Hand.GetLocation();
        }
    };
    if(!R && !S.Outside) {
        ReadWrists(false);
        const auto* Work=WorkContacts.Find(P.Id);
        if(S.GroundSite && Work && Work->Bay && Work->Hand!=INDEX_NONE) {
            FStrokeTrace Frame;
            MeasureStroke(P,*Work,Frame);
            S.Failed |= Work->GroundBuilding!=S.GroundSite || P.WorkBuilding!=S.GroundSite ||
                P.Action!=uint8(tce::wire::PersonAction::Building) || P.Trip || P.Asleep ||
                P.BlockUntilMinute || Work->Board!=INDEX_NONE || !At.Equals(Work->Root,.001) ||
                Frame.Samples!=1 || Frame.MaxError>=.15 || Frame.MaxSole>=.15;
            S.Building=P.WorkBuilding;
            S.Last=Hip;
            S.Bay=Work->Bay;
            ++S.GroundSamples;
        } else if(Work && Work->Board!=INDEX_NONE && Work->Sweep) {
            S.Building=P.WorkBuilding;
            S.Last=Hip;
            ++S.Board;
        }
        return;
    }
    if(S.Finished && P.Action!=uint8(tce::wire::PersonAction::Eating)) return;
    if(!S.Building || FollowId!=P.Id || P.Asleep || P.Trip || P.BlockUntilMinute || P.WorkBuilding ||
       P.Action!=uint8(tce::wire::PersonAction::Eating) || !HomeAreas.IsValidIndex(P.HomeArea)) {
        S.Failed=true;
        return;
    }
    const auto& H=HomeAreas[P.HomeArea];
    const auto* Entry=Entrances.Find(S.Building);
    if(!Entry || H.Building!=S.Building || !H.Places.IsValidIndex(P.HomeSlot)) { S.Failed=true; return; }
    const bool Open=RoofFootprints.IsValidIndex(OpenRoof) && RoofFootprints[OpenRoof].Building==S.Building;
    const double Stride=FVector::Dist2D(S.Last,Hip);
    S.Distance+=Stride;
    S.Peak=FMath::Max(S.Peak,Stride);
    S.Last=Hip;
    const FVector2D Delta=At-Entry->Door*.01;
    if(S.PartialSite && (!R || (Delta|H.Out)<.65) && !S.Finished)
        UE_LOG(LogTemp,Display,TEXT("TCE_PARTIAL_STEP id=%llu depth=%.3f across=%.3f wall=%.3f open=%d walk=%d invalid=%d"),
            S.Id,Delta|H.Out,Delta^H.Out,H.Radius-FVector2D::Distance(At,H.Centre),int32(Open),int32(R!=nullptr),int32(S.Failed));
    if(!R) {
        S.Failed |= !Open || !At.Equals(H.Places[P.HomeSlot].Root,.005);
        ++S.Finished;
        return;
    }
    S.Failed |= R->Stance.Bay!=S.Bay;
    if(R->Minute<=R->Move.Walk.Seen+.12) {
        ReadWrists(true);
        ++S.Releasing;
    }
    // A separate probe for an unfinished covering with open sky over
    // the entry. Require actual installed wedges away from the doorway.
    if(S.PartialSite && (Delta|H.Out)>.15 && (Delta|H.Out)<1. && FMath::Abs(Delta^H.Out)<.06) {
        const auto* Site=SiteViews.Find(S.Building);
        if(!Site || Site->Stage!=3 || Site->Roofed || !RoofFootprints.IsValidIndex(Site->Roof) ||
           Entry->EaveMember!=INDEX_NONE || Open) { S.Failed=true; return; }
        const auto& Roof=RoofFootprints[Site->Roof];
        int32 Wedges=0;
        for(int32 K=Roof.First;K<Roof.End;++K) {
            const auto& Member=RoofMembers[K];
            if(Member.Pool!=RoofWedges) continue;
            FTransform Piece;
            if(!Member.Pool->GetInstanceTransform(Member.Slot,Piece,true) ||
               !Piece.Equals(Member.Built,.05)) { S.Failed=true; return; }
            const FVector2D Mid(Piece.TransformVectorNoScale(FRotator(0.,-11.25,0.).Vector()));
            S.Failed |= (Mid|H.Out)>=FMath::Cos(FMath::DegreesToRadians(11.25));
            ++Wedges;
        }
        S.Failed |= !Wedges || Wedges>=16;
        S.Wedges=Wedges;
        ++S.OpenLane;
    }
    // Read the actual installed member over the head, including the
    // last part of the approach outside the room polygon.
    if(RoofMembers.IsValidIndex(Entry->EaveMember)) {
        const auto& Rim=RoofMembers[Entry->EaveMember];
        FTransform Panel;
        if(!Rim.Pool->GetInstanceTransform(Rim.Slot,Panel,true)) { S.Failed=true; return; }
        const double Gap=FVector::Dist2D(Hip,Rim.Built.GetLocation())-Rim.Built.GetScale3D().X*50.;
        if(Gap>110. && Panel.GetScale3D().IsNearlyZero()) S.Failed=true;
        if(Gap<=50. && (Delta|H.Out)>.03 && FMath::Abs(Delta^H.Out)<.06) {
            S.Failed |= !Panel.GetScale3D().IsNearlyZero();
            ++S.Eave;
        }
    }
    const double Radius=FVector2D::Distance(At,H.Centre);
    if(Radius>H.Radius+.55) {
        S.Failed |= Open || S.Inside>0;
        ++S.Outside;
    } else if(Radius<H.Radius-.55) {
        S.Failed |= !Open || !S.Door;
        ++S.Inside;
    } else if(FMath::Abs(Delta|H.Out)<.25) {
        S.Failed |= FMath::Abs(Delta^H.Out)>.06;
        ++S.Door;
    } else if((Delta|H.Out)<-.55) S.Failed=true;
    if(R->Move.Weight(R->Minute)>0.) return;
    double Best=MAX_dbl;
    for(int32 Side=0;Side<2;++Side) {
        FTransform Shoe;
        if(!ReadFoot(P.RiseRig,Side,Shoe)) {S.Failed=true;return;}
        const FVector Sole=Shoe.TransformPosition(FVector(0,0,-5));
        double Floor=DisplayedGround(Sole.X*.01,Sole.Y*.01)*100.;
        if(const auto* Site=WorkSites.Find(S.Building); Site && Site->Board!=INDEX_NONE) {
            for(int32 N=0;N<2;++N) {
                FTransform Board;
                if(!Decks->GetInstanceTransform(Site->Board+N,Board,true)) {S.Failed=true;return;}
                const FVector Local=Board.InverseTransformPosition(Sole);
                if(FMath::Abs(Local.X)<=50. && FMath::Abs(Local.Y)<=51.)
                    Floor=Board.TransformPosition(FVector(0,0,50)).Z;
            }
        }
        Best=FMath::Min(Best,FMath::Abs(Sole.Z-Floor));
    }
    S.MaxGap=FMath::Max(S.MaxGap,Best);
}

// Keep measuring the same worker after the other leaves the building.
void AObserverScene::SampleRoofPair() {
    auto& C=CrewTrace;
    if(WorkSiteRev!=BuildingRev) return;
    const auto* Site=WorkSites.Find(C.Building);
    const auto* Pair=RepairPairs.Find(C.Building);
    if(!Site || (C.Construction?Site->NextSector==INDEX_NONE:Site->RimOut.IsZero()) || !Pair || !Pair->Far) {
        C.Failed |= C.Together>0 && !C.Remaining;
        return;
    }
    if(!C.Together && !Pair->Near) return;
    auto Read=[&](uint64 Id,FStrokeTrace& T)->const FWorkContact* {
        const auto* P=People.FindByPredicate([Id](const FWalker& W){return W.Id==Id;});
        const auto* Work=WorkContacts.Find(Id);
        if(!P || !Work || P->Trip || P->Asleep || P->BlockUntilMinute || P->Age<16. ||
           P->WorkBuilding!=C.Building || P->Action!=uint8(tce::wire::PersonAction::Building) ||
           Work->Board!=Site->Board || Work->Hand==INDEX_NONE || !Work->Sweep ||
           (T.Builder && T.Builder!=Id)) return nullptr;
        MeasureStroke(*P,*Work,T);
        return Work;
    };
    const auto* Far=Read(Pair->Far,C.Far);
    if(!Far || Far->Sweep<0.) { C.Failed=true; return; }
    if(!C.Together) C.RetainedRoot=Far->Root;
    C.MaxDrift=FMath::Max(C.MaxDrift,100.*FVector2D::Distance(Far->Root,C.RetainedRoot));
    if(Pair->Near) {
        const auto* Near=Read(Pair->Near,C.Near);
        if(!Near || Near->Sweep>0. || Near->Hand==Far->Hand) { C.Failed=true; return; }
        // Bound each moving arm on its own side of the board midplane.
        // The sleeve is at most 8.4 cm in radius and ends at 23.9/32
        // of the upper arm. Include both ends of each segment.
        const FVector Across((Near->Root-Far->Root).GetSafeNormal(),0.);
        const FVector Mid((Near->Root+Far->Root)*50.,0.);
        for(const auto* W:{Near,Far}) {
            const bool Right=W==Far;
            const int32 Arm=W->Hand*4+(Right?3:1);
            FTransform Upper,Lower;
            if(!UpperLimbs->GetInstanceTransform(Arm,Upper,true) ||
               !LowerLimbs->GetInstanceTransform(Arm,Lower,true)) { C.Failed=true; return; }
            const FVector Axis=Right?-Across:Across;
            auto Margin=[&](const FTransform& Bone,double End,double Radius) {
                const double Distance=(Bone.TransformPosition(FVector(0,0,End))-Mid)|Axis;
                C.MinArmClearance=FMath::Min(C.MinArmClearance,Distance-Radius);
            };
            Margin(Upper,-50.,8.4);
            Margin(Upper,25.,8.4);
            Margin(Upper,50.,5.75);
            Margin(Lower,50.,6.8);
        }
        C.MinSpacing=FMath::Min(C.MinSpacing,100.*FVector2D::Distance(Near->Root,Far->Root));
        ++C.Together;
    } else if(!WorkContacts.Contains(C.Near.Builder) && !People.ContainsByPredicate([&](const FWalker& W){
        return W.Id==C.Near.Builder && W.WorkBuilding==C.Building;
    })) ++C.Remaining;
}

// Probe actual garment transforms during work and departure. A shared
// route can last several minutes even when its two loads are different.
void AObserverScene::SampleHarvestSpacing(bool Report) {
    int32 Crew=0;
    for(int32 I=0;I<People.Num();++I) {
        const auto& A=People[I];
        if(A.RiseRig==INDEX_NONE) continue;
        // Read back the meshes on both sides of the change of trip id.
        // Include unassigned household members so a dropped reservation
        // cannot hide an overlap with a resident who was already there.
        if(const auto* Claim=PlotPlaces.Find(A.Id)) {
            FTransform Body;
            if(!Tunics->GetInstanceTransform(A.RiseRig,Body,true) || Body.ContainsNaN()) PlotGap=0.;
            else {
                // A one-minute snapshot can skip the entire first 50 m.
                // Check the real departure and the first six metres against
                // the other residents' rendered positions as well.
                const auto* Route=A.Trip && !Claim->Inbound?Trips.Find(A.Trip):nullptr;
                if(Route && !Still && Route->XY.Num()>=4 && Route->Minutes.Num()>=2) {
                    const FVector2D Start(Route->XY[0],Route->XY[1]);
                    const double Length=FVector2D::Distance(Start,FVector2D(Route->XY[2],Route->XY[3]));
                    if(Length>=6. && Route->Minutes[1]>0 && Start.Equals(Claim->Centre,.1)) {
                        for(int32 K=0;K<=12;++K) {
                            const auto Root=WalkerPosition(A,Route->Depart+.5*K*Route->Minutes[1]/Length);
                            if(!K && !Root.Equals(Start+Claim->Offset,.01)) PlotGap=0.;
                            for(const auto& B:People) {
                                if(B.Trip || B.Id==A.Id || B.Household!=A.Household || B.RiseRig==INDEX_NONE ||
                                   !B.Pos.Equals(Claim->Centre,.1)) continue;
                                FTransform Peer;
                                if(!Tunics->GetInstanceTransform(B.RiseRig,Peer,true) || Peer.ContainsNaN()) {
                                    PlotGap=0.; continue;
                                }
                                ++PlotDepartures;
                                PlotGap=FMath::Min(PlotGap,FVector2D::Distance(Root*100.,FVector2D(Peer.GetLocation())));
                            }
                        }
                    }
                }
            }
            if(PlotGap>0. && FVector2D::Distance(FVector2D(Body.GetLocation())*.01,Claim->Centre)<6.) {
                for(const auto& B:People) {
                    if(B.Id==A.Id || B.Household!=A.Household || B.RiseRig==INDEX_NONE) continue;
                    FTransform PeerBody;
                    if(!Tunics->GetInstanceTransform(B.RiseRig,PeerBody,true) || PeerBody.ContainsNaN()) {
                        PlotGap=0.; continue;
                    }
                    const double Gap=FVector::Dist2D(Body.GetLocation(),PeerBody.GetLocation());
                    if(Gap>700.) continue;
                    ++PlotPairs;
                    if(Claim->Inbound && Carried.FindRef(A.Id).Kg>.01f) ++PlotArrivals;
                    if(Gap<90. && Gap<PlotGap)
                        UE_LOG(LogTemp,Display,TEXT("TCE_PLOT_OVERLAP a=%llu b=%llu action=%u/%u gap_cm=%.2f minute=%.2f"),
                            A.Id,B.Id,uint32(A.Action),uint32(B.Action),Gap,double(Minute));
                    PlotGap=FMath::Min(PlotGap,Gap);
                }
            }
        }
        const auto* Place=HarvestPlaces.Find(A.Id);
        if(!Place) continue;
        if(!A.Trip) ++Crew;
        for(int32 J=0;J<I;++J) {
            const auto& B=People[J];
            if(B.RiseRig==INDEX_NONE || bool(B.Trip)!=bool(A.Trip)) continue;
            const auto* Peer=HarvestPlaces.Find(B.Id);
            if(!Peer || Place->Source!=Peer->Source) continue;
            if(A.Trip) {
                const auto* Route=Trips.Find(A.Trip);
                const auto* Other=Trips.Find(B.Trip);
                if(!Route || !Other || Route->Depart!=Other->Depart || Route->XY!=Other->XY ||
                   Route->Minutes!=Other->Minutes || Carried.FindRef(A.Id).Kg<=.01f ||
                   Carried.FindRef(B.Id).Kg<=.01f) continue;
                const FVector2D End(Route->XY.Last(1),Route->XY.Last());
                if(FVector2D::Distance(FVector2D(LastPositions.FindRef(A.Id))*.01,End)<18.) continue;
            }
            FTransform One,Two;
            if(!Tunics->GetInstanceTransform(A.RiseRig,One,true) || !Tunics->GetInstanceTransform(B.RiseRig,Two,true) ||
               One.ContainsNaN() || Two.ContainsNaN()) { HarvestGap=0.; continue; }
            const double Gap=FVector::Dist2D(One.GetLocation(),Two.GetLocation());
            if(A.Trip) { ++HarvestTravelling; HaulGap=FMath::Min(HaulGap,Gap); }
            else { ++HarvestSamples; HarvestGap=FMath::Min(HarvestGap,Gap); }
        }
    }
    HarvestWorkers=FMath::Max(HarvestWorkers,Crew);
    if(Report) {
        const bool Valid=HarvestWorkers>=10 && HarvestSamples>100 && HarvestTravelling>=10 &&
            HarvestGap>90. && HaulGap>90. && PlotPairs>=20 && PlotGap>90. && PlotArrivals && PlotDepartures;
        UE_LOG(LogTemp,Display,TEXT("TCE_PLOT_SPACE pairs=%d arrival=%d departure=%d gap_cm=%.2f"),
            PlotPairs,PlotArrivals,PlotDepartures,PlotPairs?PlotGap:0.);
        UE_LOG(LogTemp,Display,TEXT("TCE_HARVEST_SPACE_%s workers=%d pairs=%d hauls=%d work_cm=%.2f haul_cm=%.2f"),
            Valid?TEXT("OK"):TEXT("FAILED"),HarvestWorkers,HarvestSamples,HarvestTravelling,
            HarvestSamples?HarvestGap:0.,HarvestTravelling?HaulGap:0.);
    }
}

bool AObserverScene::CheckCrowdActions() const {
    namespace w=tce::wire;
    int32 Counts[11]={};
    const bool Watch=FParse::Param(FCommandLine::Get(),TEXT("TCEWatchBuilder"));
    bool FollowedBuilder=false;
    int32 Braced=0;
    int32 Placed=0, AtEntrance=0;
    double MinGap=MAX_dbl;
    int32 Lying=0,EntranceLying=0,Cheeks[2]={};
    double SleepGap=0.;
    struct FBodySpan { FVector2D A,B; };
    TMultiMap<int32,FBodySpan> HomeBodies;
    auto Distance=[](const FVector2D& P,const FBodySpan& Span) {
        const FVector2D Along=Span.B-Span.A;
        const double T=FMath::Clamp(((P-Span.A)|Along)/FMath::Max(1.e-12,Along.SizeSquared()),0.,1.);
        return FVector2D::Distance(P,Span.A+T*Along);
    };
    TSet<TTuple<uint64,uint32>> Occupied;
    TSet<TTuple<int32,bool>> UsedBoards;
    TMultiMap<uint64,FVector2D> GroundCrew;
    TSet<int32> UsedWalls,UsedHoles;
    TMultiMap<uint64,FVector2D> FarmRoots;
    double FarmSpacing=MAX_dbl;
    int32 HomeThreshers=0;
    bool Valid=!People.IsEmpty() && Citizens->GetInstanceCount()==People.Num();
    for(int32 I=0;Valid && I<People.Num();++I) {
        const auto Action=People[I].Asleep?w::PersonAction::Sleeping:w::PersonAction(People[I].Action);
        if(uint8(Action)<11) ++Counts[uint8(Action)];
        FTransform Body;
        Valid=Citizens->GetInstanceTransform(I,Body,true) && !Body.ContainsNaN();
        if(!Valid) break;
        const double Upright=Body.GetRotation().GetAxisZ().Z;
        const auto& Worker=People[I];
        const auto* Target=Worker.WorkBuilding && WorkSiteRev==BuildingRev &&
            Action==w::PersonAction::Building && !Worker.Trip && !Worker.BlockUntilMinute?
            SiteViews.Find(Worker.WorkBuilding):nullptr;
        const double DistanceCm=Target?FVector2D::Distance(Target->Centre,Worker.Pos*100.):0.;
        const bool Away=DistanceCm>10.;
        if(Away!=Worker.AwayFromSite()) return false;
        if(Away) {
            const double Size=FMath::Clamp(Worker.Age/16.f,.45f,1.f);
            bool Neutral=Upright>.999 && !WorkContacts.Contains(Worker.Id) &&
                !IndoorBuilders.Contains(Worker.Id) && !YardWalk(Worker.Id);
            if(Worker.HomeArea==INDEX_NONE)
                Neutral &= FVector2D(Body.GetLocation()).Equals(Worker.Pos*100.,.1);
            double WristHeight=-1.;
            if(Worker.RiseRig!=INDEX_NONE) {
                for(auto* Pool:{LeftHands.Get(),RightHands.Get()}) {
                    FTransform Hand;
                    if(!Pool->GetInstanceTransform(Worker.RiseRig,Hand,true)) return false;
                    WristHeight=FMath::Max(WristHeight,(Hand.GetLocation().Z-Body.GetLocation().Z)/Size+110.);
                }
                Neutral &= WristHeight>60. && WristHeight<(Carried.FindRef(Worker.Id).Kg>.01f?105.:80.);
            }
            Valid &= Neutral;
            UE_LOG(LogTemp,Display,TEXT("TCE_OFFSITE_%s id=%llu building=%llu distance_m=%.3f home=%llu wrist_cm=%.2f"),
                Neutral?TEXT("OK"):TEXT("FAILED"),Worker.Id,Worker.WorkBuilding,DistanceCm*.01,
                Worker.HomeArea==INDEX_NONE?uint64(0):HomeAreas[Worker.HomeArea].Building,WristHeight);
        }
        if(EntranceId) if(const auto* Entry=Entrances.Find(EntranceId)) {
            const auto& P=People[I];
            const FVector2D Root=FVector2D(Body.GetLocation());
            if(FVector2D::DistSquared(Root,Entry->Door)<FMath::Square(600.))
                UE_LOG(LogTemp,Display,TEXT("TCE_ENTRANCE_RESIDENT id=%llu household=%llu action=%d trip=%llu block=%lld home=%d xy=%.2f,%.2f source=%.2f,%.2f"),
                    P.Id,P.Household,int32(Action),P.Trip,P.BlockUntilMinute,P.HomeArea,Root.X,Root.Y,P.Pos.X*100.,P.Pos.Y*100.);
        }
        if(const auto* Place=FieldPlaces.Find(People[I].Id)) {
            const auto& P=People[I];
            const int32* Index=FieldById.Find(P.WorkField);
            const double Scale=FMath::Clamp(P.Age/16.f,.45f,1.f);
            const FVector2D Root=FVector2D(Body.GetLocation()-Body.GetRotation().GetAxisZ()*(27.*Scale))*.01;
            const FVector2D Out=Root-P.Pos;
            const auto* A=FieldArrivals.Find(P.Id);
            Valid &= Index && P.WorkField==Place->Plot && Action==w::PersonAction::Farming &&
                P.Operation!=w::FarmOperation::Thresh && FieldPresentations[*Index].Bounds.ExpandBy(-.98).IsInside(Root);
            if(A && BuildingMinute<A->End) {
                Valid &= Root.Equals(A->Walk.Point(A->Walk.Progress(BuildingMinute)),.005) &&
                    A->Walk.To.Equals(Place->Root,.005) && !P.Trip && !P.BlockUntilMinute;
            } else {
                Valid &= Root.Equals(Place->Root,.005) && Out.Size()>1.79 && Out.Size()<8.8 &&
                    Body.GetRotation().GetAxisX().GetSafeNormal2D().X>.925;
            }
            for(auto It=FarmRoots.CreateConstKeyIterator(P.WorkField);It;++It)
                FarmSpacing=FMath::Min(FarmSpacing,FVector2D::Distance(It.Value(),Root));
            FarmRoots.Add(P.WorkField,Root);
        }
        if(const auto* Return=YardWalk(People[I].Id)) {
            const auto& P=People[I];
            const auto& W=Return->Move.Walk;
            const double Size=FMath::Clamp(P.Age/16.f,.45f,1.f);
            const FVector2D At=FVector2D(Body.GetLocation()-Body.GetRotation().GetAxisZ()*(27.*Size))*.01;
            if(W.Outbound) {
                const auto* Work=WorkContacts.Find(P.Id);
                Valid &= Work && Work->Root.Equals(W.To,.001) && W.Building==P.WorkBuilding &&
                    !P.Asleep && !P.Trip && !P.BlockUntilMinute && Action==w::PersonAction::Building &&
                    Work->Hand==INDEX_NONE && At.Equals(W.Point(W.Progress(Return->Minute)),.005);
            } else Valid &= HomeAreas.IsValidIndex(P.HomeArea) && HomeAreas[P.HomeArea].Building==W.Building &&
                HomeAreas[P.HomeArea].Places.IsValidIndex(P.HomeSlot) &&
                HomeAreas[P.HomeArea].Places[P.HomeSlot].Root.Equals(W.To,.001) &&
                !P.Trip && !P.WorkBuilding && !P.BlockUntilMinute && Action==w::PersonAction::Eating &&
                At.Equals(W.Point(W.Progress(Return->Minute)),.005);
        } else if(People[I].HomeArea!=INDEX_NONE) {
            const auto& P=People[I];
            const auto& Home=HomeAreas[P.HomeArea];
            if(!Home.Places.IsValidIndex(P.HomeSlot)) { Valid=false; break; }
            const double Scale=FMath::Clamp(P.Age/16.f,.45f,1.f);
            const FVector Axis=Body.GetRotation().GetAxisZ();
            const FVector Up=-Body.GetRotation().GetAxisX();
            const bool Thresh=P.Operation==w::FarmOperation::Thresh && Action==w::PersonAction::Farming;
            if(Thresh) ++HomeThreshers;
            const bool Preparing=P.WorkBuilding && P.WorkBuilding==Home.Building &&
                Action==w::PersonAction::Building && !WorkSites.Contains(P.WorkBuilding) &&
                !P.Asleep && IndoorBuilders.FindRef(P.Id)==P.WorkBuilding;
            const FVector Root=P.Rise<1.?RisingRoot(Body,P):P.Asleep?Body.GetLocation()-(Axis*27.+Up*22.)*Scale:
                (Thresh || Preparing)?Body.GetLocation()-Axis*(27.*Scale):Body.GetLocation();
            const FVector2D At=FVector2D(Root)/100.;
            const FVector2D In=Home.Centre-At;
            Valid &= !P.Trip && (!P.WorkBuilding || Preparing || (Away && Home.Building!=P.WorkBuilding)) && !P.BlockUntilMinute &&
                     (P.Asleep || Thresh || Preparing || Away || Action==w::PersonAction::Idle || Action==w::PersonAction::Resting || Action==w::PersonAction::Eating) &&
                     WorkSiteRev==BuildingRev && P.Household==Home.Household &&
                     FVector2D::Distance(P.Pos,Home.Centre)<=.1 && In.Size()<=Home.Radius-.47 &&
                     FVector2D::Distance(At,Home.Places[P.HomeSlot].Root)<.01;
            FBodySpan Span{At,At};
            if(P.Asleep) {
                ++Lying;
                if(P.RiseRig!=INDEX_NONE) {
                    FTransform Head;
                    if(!ResidentFaces->GetInstanceTransform(P.RiseRig,Head,true)) return false;
                    const double Sideways=Head.GetRotation().GetAxisX()|Body.GetRotation().GetAxisY();
                    Valid &= FMath::Abs(Sideways)>.85;
                    ++Cheeks[Sideways>0.?1:0];
                    for(int32 Side=0;Side<2;++Side) {
                        FTransform Arm,Forearm,Hand;
                        const int32 Index=P.RiseRig*4+Side*2+1;
                        if(!UpperLimbs->GetInstanceTransform(Index,Arm,true) ||
                           !LowerLimbs->GetInstanceTransform(Index,Forearm,true) ||
                           !(Side?RightHands:LeftHands)->GetInstanceTransform(P.RiseRig,Hand,true)) return false;
                        SleepGap=FMath::Max(SleepGap,FVector::Distance(
                            Arm.TransformPosition(FVector(0,0,50)),Forearm.TransformPosition(FVector(0,0,-50)))/Scale);
                        SleepGap=FMath::Max(SleepGap,FVector::Distance(
                            Forearm.TransformPosition(FVector(0,0,50)),Hand.GetLocation())/Scale);
                        Valid &= SleepGap<.1 && FMath::Abs(Arm.GetScale3D().Z*100./Scale-32.)<.1 &&
                                 FMath::Abs(Forearm.GetScale3D().Z*100./Scale-32.)<.1;
                    }
                }
                EntranceLying+=EntranceId==Home.Building;
                Valid &= Action==w::PersonAction::Sleeping && P.HomeSlot>=Home.Upright &&
                         (FVector2D(Axis)|-Home.Out)>.98 && FMath::Abs(In^Home.Out)>.94;
                Span={At-Home.Out*.58,At+Home.Out*.58};
            } else if(P.Rise<1.) {
                Valid &= P.RiseStart>=0. && P.HomeSlot>=Home.Upright && P.Rise>=0. && !Still;
                Span={At-Home.Out*.58,At+Home.Out*.58};
            } else {
                const auto* Assigned=PreviousPlaces.Find(P.Id);
                const FVector2D Forward(Body.GetRotation().GetAxisX());
                Valid &= Assigned && (P.HomeSlot<Home.Upright || Assigned->InRow) &&
                         (In.GetSafeNormal()|((Thresh || Preparing)?Forward.GetSafeNormal():Forward))>.99;
            }
            Valid &= FVector2D::Distance(Span.A,Home.Centre)<=Home.Radius-.47 &&
                     FVector2D::Distance(Span.B,Home.Centre)<=Home.Radius-.47;
            for(const FVector& Obstacle:Home.Obstacles)
                Valid &= Distance(FVector2D(Obstacle),Span)>=Obstacle.Z-.005;
            for(auto It=HomeBodies.CreateConstKeyIterator(P.HomeArea);It;++It) {
                const auto& Other=It.Value();
                MinGap=FMath::Min(MinGap,FMath::Min(
                    FMath::Min(Distance(Span.A,Other),Distance(Span.B,Other)),
                    FMath::Min(Distance(Other.A,Span),Distance(Other.B,Span))));
                Valid &= MinGap>=.89;
            }
            HomeBodies.Add(P.HomeArea,Span);
            ++Placed;
            if(EntranceId==Home.Building) ++AtEntrance;
        }
        const auto* WorkAtSite=YardWalk(People[I].Id)?nullptr:WorkContacts.Find(People[I].Id);
        if(const auto* Contact=WorkAtSite) {
            const auto& P=People[I];
            if(Contact->Bay) {
                const auto* Site=WorkSites.Find(P.WorkBuilding);
                const double Size=FMath::Clamp(P.Age/16.f,.45f,1.f);
                const FVector2D Footing=FVector2D(Body.GetLocation()-Body.GetRotation().GetAxisZ()*(27.*Size));
                FTransform Board;
                Valid &= WorkSiteRev==BuildingRev && Site && !Site->RimOut.IsZero() &&
                    Contact->Board==INDEX_NONE && !P.Trip && !P.BlockUntilMinute && !P.Asleep &&
                    Action==w::PersonAction::Building && FVector2D::Distance(P.Pos,Site->Centre)<=.1 &&
                    RoofMembers.IsValidIndex(Site->Panel) && RoofMembers[Site->Panel].Pool==Roofs &&
                    Footing.Equals(Contact->Root*100.,.1) && Decks->GetInstanceTransform(Site->Board,Board,true);
                if(!Valid) break;
                const FVector2D Delta=Footing-FVector2D(Board.GetLocation());
                const double Across=FMath::Abs(Delta^FVector2D(Site->RimOut));
                Valid &= Across>Board.GetScale3D().X*50.+45. || FMath::Abs(Delta|FVector2D(Site->RimOut))>135.;
                for(auto It=GroundCrew.CreateConstKeyIterator(P.WorkBuilding);It;++It)
                    Valid &= FVector2D::Distance(It.Value(),Footing)>94.9;
                GroundCrew.Add(P.WorkBuilding,Footing);
                if(Contact->Hand!=INDEX_NONE) {
                    FStrokeTrace Frame;
                    MeasureStroke(P,*Contact,Frame);
                    Valid &= Frame.Samples==1 && Frame.MaxError<.15;
                    UE_LOG(LogTemp,Display,TEXT("TCE_GROUND_REPAIR_%s id=%llu building=%llu bay=%d size=%.4f reach_cm=%.2f error_cm=%.4g sole_cm=%.4g"),
                        Valid?TEXT("OK"):TEXT("FAILED"),P.Id,P.WorkBuilding,Contact->Bay,Size,Contact->ReachZ*Size,Frame.MaxError,Frame.MaxSole);
                    ++Braced;
                } else if(P.Id==FollowId) Valid=false;
            } else if(Contact->Excavation!=INDEX_NONE) {
                const auto* Site=WorkSites.Find(P.WorkBuilding);
                const int32 SocketIndex=Contact->Excavation;
                Valid &= WorkSiteRev==BuildingRev && Site && Site->Excavation==SocketIndex &&
                    !UsedHoles.Contains(SocketIndex) && P.Age>=16.f && !P.Trip && !P.BlockUntilMinute &&
                    Action==w::PersonAction::Building && FVector2D::Distance(P.Pos,Site->Centre)<=.1 &&
                    Sockets.IsValidIndex(SocketIndex);
                if(!Valid) break;
                UsedHoles.Add(SocketIndex);
                const auto& Socket=Sockets[SocketIndex];
                const FVector2D Goal(Socket.XY.X,Socket.XY.Y);
                const FVector Hip=Body.GetLocation()-Body.GetRotation().GetAxisZ()*27.;
                const double Base=DisplayedGround(Hip.X*.01,Hip.Y*.01)*100.;
                Valid &= Socket.Dug>0 && Socket.Dug<1 && !Socket.Filled &&
                    FMath::Abs(Hip.Z-Base-27.)<.1 &&
                    FVector2D::Distance(FVector2D(Hip)+Contact->Axis*56.,Goal)<.1;
                if(Contact->Hand!=INDEX_NONE) {
                    FTransform Hand;
                    Valid &= RightHands->GetInstanceTransform(Contact->Hand,Hand,true) &&
                        FVector2D::Distance(FVector2D(Hand.GetLocation()),Goal)<24. &&
                        Hand.GetLocation().Z-Base>9. && Hand.GetLocation().Z-Base<29.;
                }
            } else if(Contact->Wall!=INDEX_NONE) {
                const auto* Site=WorkSites.Find(P.WorkBuilding);
                Valid &= WorkSiteRev==BuildingRev && Site && Site->Wall==Contact->Wall &&
                    !UsedWalls.Contains(Contact->Wall) && P.Age>=16.f && !P.Trip && !P.BlockUntilMinute &&
                    Action==w::PersonAction::Building && FVector2D::Distance(P.Pos,Site->Centre)<=.1 &&
                    ((Contact->Root-Site->Centre)|Contact->Axis)>0.;
                UsedWalls.Add(Contact->Wall);
                if(Contact->Hand!=INDEX_NONE) {
                    FStrokeTrace Frame;
                    Valid &= CheckWallHands(*Contact,Frame);
                    ++Braced;
                    if(P.Id==FollowId || !Valid || Watch) UE_LOG(LogTemp,Display,
                        TEXT("TCE_WALL_CONTACT_%s id=%llu building=%llu slot=%d height_cm=%.2f error_cm=%.4g kneeling=%d"),
                        Valid?TEXT("OK"):TEXT("FAILED"),P.Id,P.WorkBuilding,Contact->Wall,Contact->PressZ,Frame.MaxError,int32(Contact->PressZ<55.));
                } else if(P.Id==FollowId) Valid=false;
            } else if(Contact->Board!=INDEX_NONE) {
                const auto* Site=WorkSites.Find(P.WorkBuilding);
                FTransform Board;
                const bool Far=Site && Site->SharedBoard() && Contact->Sweep>0.;
                const TTuple<int32,bool> Place(Contact->Board,Far);
                Valid &= WorkSiteRev==BuildingRev && Site && Site->Board==Contact->Board &&
                    RoofMembers.IsValidIndex(Site->Panel) && !UsedBoards.Contains(Place) &&
                    !P.BlockUntilMinute && !P.Trip && P.Age>=16.f && Action==w::PersonAction::Building &&
                    FVector2D::Distance(P.Pos,Site->Centre)<=.1 &&
                    Decks->GetInstanceTransform(Contact->Board,Board,true);
                if(!Valid) break;
                UsedBoards.Add(Place);
                if(Site->SharedBoard()) {
                    const auto* Pair=RepairPairs.Find(P.WorkBuilding);
                    Valid &= Pair && (Far?Pair->Far:Pair->Near)==P.Id;
                }
                if(Contact->Hand!=INDEX_NONE) {
                    const auto& Member=RoofMembers[Site->Panel];
                    FTransform Panel,Hand;
                    auto* Brace=Contact->Sweep<0.?RightHands.Get():LeftHands.Get();
                    if(!ReadInstalledPanel(Site->Panel,Panel) ||
                       !Brace->GetInstanceTransform(Contact->Hand,Hand,true)) {Valid=false;break;}
                    const FVector Local=Panel.InverseTransformPosition(Hand.GetLocation());
                    const FVector Scale=Panel.GetScale3D();
                    const double Gap=(-50.-Local.X)*Scale.X;
                    const double End=(50.-FMath::Abs(Local.Y))*Scale.Y;
                    const double ExpectedEnd=FMath::Min(Site->Inset,Scale.Y*100.-Site->Inset);
                    double SoleError=0;
                    for(int32 Side=0;Side<2;++Side) {
                        FTransform Foot;
                        if(!ReadFoot(Contact->Hand,Side,Foot)) {Valid=false;break;}
                        const FVector Sole=Foot.TransformPosition(FVector(0,0,-5));
                        const FVector OnBoard=Board.InverseTransformPosition(Sole);
                        SoleError=FMath::Max(SoleError,FMath::Abs(OnBoard.Z-50.)*Board.GetScale3D().Z);
                        Valid &= FMath::Abs(OnBoard.X)*Board.GetScale3D().X+5.75<75. &&
                                 FMath::Abs(OnBoard.Y)*Board.GetScale3D().Y+12.25<14.5;
                    }
                    Valid &= SoleError<.15;
                    if(Member.Pool==RoofWedges || !Site->RimOut.IsZero()) {
                        if(!Site->RimOut.IsZero()) Panel.SetRotation(Site->RimOut.Rotation().Quaternion());
                        if(Far) Valid &= ReadSharedEdge(*Site,Panel);
                        const FSectorTouch Touch(Panel,Hand,Far);
                        Valid &= (Far?Contact->Sweep>0.:Contact->Sweep<0.) && Touch.Alignment<.015 && Touch.End>=11.8 &&
                            FMath::Abs(Touch.Arc-(Far?-1.:1.)*ThatchEave::StanceCm)<.15 &&
                            FMath::Abs(Touch.Gap)<.15 && FMath::Abs(Touch.Height)<.15;
                        UE_LOG(LogTemp,Display,TEXT("TCE_ROUND_CONTACT_%s id=%llu building=%llu board=%d arc_cm=%.2f gap_cm=%.3f height_cm=%.3f sole_cm=%.3f reach_cm=%.2f"),
                            Valid?TEXT("OK"):TEXT("FAILED"),P.Id,P.WorkBuilding,Contact->Board,Touch.Arc,Touch.Gap,Touch.Height,SoleError,Contact->ReachZ);
                    } else {
                        Valid &= Gap>=0. && Gap<5.5 && FMath::Abs(Gap-2.)<.15 && FMath::Abs(Local.Z)<50. &&
                                 End>=11.8 && FMath::Abs(End-ExpectedEnd)<.2;
                        UE_LOG(LogTemp,Display,TEXT("TCE_ROOF_CONTACT_%s id=%llu building=%llu board=%d gap_cm=%.2f end_cm=%.2f sole_cm=%.3f"),
                            Valid?TEXT("OK"):TEXT("FAILED"),P.Id,P.WorkBuilding,Contact->Board,Gap,End,SoleError);
                    }
                    ++Braced;
                } else if(P.Id==FollowId) Valid=false;
            } else {
                const TTuple<uint64,uint32> Key(P.WorkBuilding,Contact->Post);
                const int32* Slot=PostSlots.Find(Key);
                FTransform Timber,Hand;
                Valid &= P.WorkBuilding && !P.BlockUntilMinute && !P.Trip && Action==w::PersonAction::Building &&
                         !Occupied.Contains(Key) && Slot && Posts->GetInstanceTransform(*Slot,Timber,true);
                Occupied.Add(Key);
                if(!Valid) break;
                if(Contact->Hand!=INDEX_NONE) {
                    if(!LeftHands->GetInstanceTransform(Contact->Hand,Hand,true)) {Valid=false;break;}
                    const FVector Centre=Timber.GetLocation();
                    const double Gap=FVector::Dist2D(Hand.GetLocation(),Centre)-Timber.GetScale3D().X*50.;
                    const double VerticalOffset=FMath::Abs(Hand.GetLocation().Z-Centre.Z);
                    const bool Touch=Gap>=0 && Gap<5.5 && VerticalOffset<Timber.GetScale3D().Z*50.;
                    Valid &= Touch;
                    ++Braced;
                    if(P.Id==FollowId || !Touch || Watch) UE_LOG(LogTemp,Display,
                        TEXT("TCE_POST_CONTACT_%s id=%llu building=%llu part=%u gap_cm=%.2f"),
                        Touch?TEXT("OK"):TEXT("FAILED"),P.Id,P.WorkBuilding,Contact->Post,Gap);
                } else if(P.Id==FollowId) Valid=false;
            }
        }
        if(Watch && Action==w::PersonAction::Building && People[I].Id==FollowId) {
            const double Offset=FVector::Dist2D(Body.GetLocation(),Focus);
            FollowedBuilder=SelectedId==FollowId && Offset<60.;
            UE_LOG(LogTemp,Display,TEXT("TCE_BUILDER_CONTACT_%s id=%llu offset_cm=%.2f"),
                   FollowedBuilder?TEXT("OK"):TEXT("FAILED"),FollowId,Offset);
        }
        // Broad independent anatomical invariants, not a second copy of the pose generator.
        if(People[I].Rise<1.) {
            const auto& P=People[I];
            Valid &= !P.Asleep && P.HomeArea!=INDEX_NONE && P.RiseStart>=0. &&
                     Upright>-.2 && (P.Rise>.91?Upright>.94:P.Rise>.55?Upright>.5:true);
        } else if(Action==w::PersonAction::Sleeping) Valid &= FMath::Abs(Upright)<.8;
        else if(const auto* A=FieldArrivals.Find(People[I].Id); A && BuildingMinute<A->End)
            Valid &= Action==w::PersonAction::Farming && Upright>.6 && (BuildingMinute>A->Finish || Upright>.99);
        else if(Action==w::PersonAction::Farming || Action==w::PersonAction::Digging || Action==w::PersonAction::Gathering)
            Valid &= Upright>.6 && Upright<.9;
        else if(Action==w::PersonAction::Building && WorkAtSite && WorkAtSite->Excavation!=INDEX_NONE) {
            Valid &= Upright>.50 && Upright<.64 &&
                (Body.GetRotation().GetAxisZ().GetSafeNormal2D()|FVector(WorkAtSite->Axis,0))>.999;
        } else if(Action==w::PersonAction::Building && WorkAtSite &&
                WorkAtSite->Wall!=INDEX_NONE && WorkAtSite->PressZ<55.) {
            // Recover the hip from the uploaded torso independently of
            // the leg solver. Other builders must still stand upright.
            const FVector Spine=Body.GetRotation().GetAxisZ();
            const FVector Hip=Body.GetLocation()-Spine*27.;
            const double HipCm=Hip.Z-DisplayedGround(Hip.X*.01,Hip.Y*.01)*100.;
            Valid &= WorkAtSite->PressZ>=21. && Upright>.85 && Upright<.88 &&
                HipCm>23. && HipCm<34. &&
                (Spine.GetSafeNormal2D()|FVector(WorkAtSite->Axis,0))>.999;
        } else if((Action==w::PersonAction::Walking || YardWalk(People[I].Id)) && Upright<=.95) {
            // An inclined walking torso must have a real low cover nearby.
            // Recover hip and ankle positions independently of the pose solver.
            const auto& P=People[I];
            const auto* Return=YardWalk(P.Id);
            const auto* Walk=Return?&Return->Move.Walk:ShortWalk(P);
            const auto* Entry=Walk?Entrances.Find(Walk->Building):nullptr;
            if(!Entry || !Walk->Ready || P.WalkLeg==INDEX_NONE || !RoofMembers.IsValidIndex(Entry->EaveMember)) {
                Valid=false; break;
            }
            const auto& SkinFit=RoofMembers[Entry->EaveMember].Built;
            const double Size=FMath::Clamp(P.Age/16.f,.45f,1.f);
            const FVector Hip=Body.GetLocation()-Body.GetRotation().GetAxisZ()*27.*Size;
            const double Rim=FVector::Dist2D(Hip,SkinFit.GetLocation())-SkinFit.GetScale3D().X*50.;
            const double GroundZ=DisplayedGround(Hip.X*.01,Hip.Y*.01)*100.;
            const double HipCm=(Hip.Z-GroundZ)/Size;
            const double Room=(ThatchEave::SoffitZ(SkinFit)-GroundZ)/Size;
            Valid &= Upright>.64 && Rim>-175. && Rim<161. && HipCm>40. && HipCm<80. && Room<160.;
            UE_LOG(LogTemp,Display,TEXT("TCE_CROUCH_%s id=%llu rim_cm=%.2f hip_cm=%.2f room_cm=%.2f vertical=%.3f"),
                Valid?TEXT("OK"):TEXT("FAILED"),P.Id,Rim,HipCm,Room,Upright);
        } else Valid &= Upright>.95;
        if(!Valid) UE_LOG(LogTemp,Display,TEXT("TCE_POSE_MISMATCH id=%llu action=%d home=%d returning=%d upright=%.3f"),
            People[I].Id,int32(Action),People[I].HomeArea,int32(YardWalk(People[I].Id)!=nullptr),Upright);
    }
    const int32 Detailed=Tunics->GetInstanceCount();
    Valid &= FarmSpacing>1.59 && FarmRoots.Num()==FieldPlaces.Num();
    int32 Crew=0;
    for(auto It=FarmRoots.CreateConstKeyIterator(FarmTrace.Field);It;++It) ++Crew;
    UE_LOG(LogTemp,Display,TEXT("TCE_FARM_PLACES placed=%d min_gap_cm=%.2f threshing_at_home=%d focus_crew=%d"),
        FarmRoots.Num(),FarmSpacing==MAX_dbl?0.:FarmSpacing*100.,HomeThreshers,Crew);
    if(FarmTrace.Id) {
        const auto& T=FarmTrace;
        const double Left=T.High[0]-T.Low[0],Right=T.High[1]-T.Low[1];
        const bool Ground=T.Operation==w::FarmOperation::Prepare || T.Operation==w::FarmOperation::Tend;
        const bool Touch=!Ground || (T.Gap>=-.15 && T.Touches[0] && T.Touches[1] && T.Releases[0] && T.Releases[1]);
        const bool Pass=SelectedId==T.Id && !T.Broken && T.Samples>=60 && Touch &&
            T.Error<.15 && Left>9. && Right>9. && T.Peak<8.;
        UE_LOG(LogTemp,Display,TEXT("TCE_FARM_OPERATION id=%llu field=%llu task=%s at_plot=%d at_home=%d contacts=%d,%d lifts=%d,%d gap_cm=%.3f"),
            T.Id,T.Field,UTF8_TO_TCHAR(w::EnumNameFarmOperation(T.Operation)),T.AtField,T.AtHome,T.Touches[0],T.Touches[1],
            T.Releases[0],T.Releases[1],T.Gap==MAX_dbl?-1.:T.Gap);
        Valid &= Pass;
        UE_LOG(LogTemp,Display,TEXT("TCE_FARM_REACH_%s id=%llu samples=%d left_cm=%.2f right_cm=%.2f error_cm=%.3f peak_cm=%.2f broken=%d"),
            Pass?TEXT("OK"):TEXT("FAILED"),T.Id,T.Samples,Left,Right,T.Error,T.Peak,int32(T.Broken));
    }
    // Count occupied dwellings around the actual view centre. Site totals
    // alone include unfinished frames. Pair each household with its own
    // installed covering and the independently checked bodies in this room.
    if(FParse::Param(FCommandLine::Get(),TEXT("TCECheckNeighborhood"))) {
        int32 Covered=0, OccupiedHomes=0, Residents=0;
        TSet<uint64> Seen;
        for(int32 I=0;I<HomeAreas.Num();++I) {
            const auto& Home=HomeAreas[I];
            if(FVector2D::DistSquared(Home.Centre,FVector2D(Focus)*.01)>40.*40.) continue;
            const auto* View=SiteViews.Find(Home.Building);
            if(!View || !View->Roofed || !RoofFootprints.IsValidIndex(View->Roof)) continue;
            const auto& Roof=RoofFootprints[View->Roof];
            if(Roof.Building!=Home.Building || Seen.Contains(Home.Building)) { Valid=false; break; }
            Seen.Add(Home.Building);
            bool Installed=false;
            for(int32 J=Roof.First;J<Roof.End;++J) {
                const auto& Part=RoofMembers[J];
                if(Part.Pool!=Roofs && Part.Pool!=RoofPanels && Part.Pool!=TileRoofs) continue;
                FTransform Mesh;
                if(!ReadInstalledPanel(J,Mesh) || !Mesh.Equals(Part.Built,.01)) { Valid=false; break; }
                Installed=true;
            }
            if(!Installed) continue;
            ++Covered;
            int32 Here=0;
            for(auto It=HomeBodies.CreateConstKeyIterator(I);It;++It) ++Here;
            OccupiedHomes+=Here>0;
            Residents+=Here;
        }
        Valid &= WorkSiteRev==BuildingRev && OccupiedHomes<=Covered && Residents<=Placed;
        UE_LOG(LogTemp,Display,TEXT("TCE_NEIGHBORHOOD radius_m=40 x=%.2f y=%.2f covered=%d occupied=%d residents=%d"),
            Focus.X*.01,Focus.Y*.01,Covered,OccupiedHomes,Residents);
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_HOME_PLACES assigned=%d entrance=%d min_gap_cm=%.2f homes=%d"),
           Placed,AtEntrance,MinGap==MAX_dbl?0.:MinGap*100.,HomeAreas.Num());
    UE_LOG(LogTemp,Display,TEXT("TCE_SLEEP_RIG left=%d right=%d gap_cm=%.3f"),Cheeks[0],Cheeks[1],SleepGap);
    UE_LOG(LogTemp,Display,TEXT("TCE_HOME_SLEEP assigned=%d entrance=%d overflow=%d sleep_overflow=%d retained=%d"),
           Lying,EntranceLying,HomeUnplaced,HomeSleepUnplaced,HomeRetained);
    UE_LOG(LogTemp,Display,TEXT("TCE_WORK_SITES assigned=%d braced=%d revision_match=%d"),
           Occupied.Num()+UsedBoards.Num()+UsedWalls.Num()+UsedHoles.Num()+GroundCrew.Num(),Braced,WorkSiteRev==BuildingRev?1:0);
    Valid &= CrowdPoseSolves>0 && CrowdPoseSolves<=People.Num();
    Valid &= CheckRigSelection();
    Valid &= Detailed<=128 && Clothing->GetInstanceCount()==2*Detailed &&
             Necks->GetInstanceCount()==Detailed && LeftFeet->GetInstanceCount()==Detailed &&
             RightFeet->GetInstanceCount()==Detailed && LeftFeet->GetStaticMesh() &&
             RightFeet->GetStaticMesh() && LeftFeet->GetStaticMesh()!=RightFeet->GetStaticMesh() &&
             LeftFeet->GetStaticMesh()->GetBoundingBox().GetSize().Equals(FVector(24.5,11.1,10.8),.02) &&
             RightFeet->GetStaticMesh()->GetBoundingBox().GetSize().Equals(FVector(24.5,11.1,10.8),.02) &&
             ResidentFaces->GetInstanceCount()==Detailed &&
             LeftHands->GetStaticMesh() && RightHands->GetStaticMesh() &&
             LeftHands->GetInstanceCount()==Detailed && RightHands->GetInstanceCount()==Detailed &&
             Clothing->GetStaticMesh() && ResidentFaces->GetStaticMesh() && Tunics->GetStaticMesh() &&
             UpperLimbs->GetStaticMesh() && LowerLimbs->GetStaticMesh() &&
             UpperLimbs->GetInstanceCount()==4*Detailed && LowerLimbs->GetInstanceCount()==4*Detailed &&
             Limbs->GetInstanceCount()==4*Heads->GetInstanceCount() &&
             Heads->GetInstanceCount()+Detailed<=People.Num();
    if(FollowedBuilder) Valid &= Detailed>0;
    // Read back by resident, including culled heads and compacted
    // limb slots. A count alone misses colour swaps after a tier change.
    const auto& Dyes=Citizens->PerInstanceSMCustomData;
    const auto& Simple=Heads->PerInstanceSMCustomData;
    const auto& Arms=Limbs->PerInstanceSMCustomData;
    int32 SimpleCount=0;
    bool Colours=Dyes.Num()==People.Num() && Simple.Num()==2*Heads->GetInstanceCount() &&
        Limbs->NumCustomDataFloats==2 && Arms.Num()==8*Heads->GetInstanceCount();
    for(int32 J=0;Colours && J<People.Num();++J) {
        const FWalker& Walker=People[J];
        Colours=Dyes[J]==Walker.ClothDye();
        if(!Colours) {
            UE_LOG(LogTemp,Error,TEXT("TCE_DYE_MISMATCH id=%llu slot=%d dye=%.9f expected=%.9f"),
                   Walker.Id,J,Dyes[J],Walker.ClothDye());
            break;
        }
        if(Walker.SimpleHead==INDEX_NONE) continue;
        const FVector3f Traits=Walker.HairAndEyes();
        Colours=Colours && Walker.RiseRig==INDEX_NONE && Walker.SimpleHead==SimpleCount &&
            Simple.IsValidIndex(2*SimpleCount+1) && Simple[2*SimpleCount]==Traits.X &&
            Simple[2*SimpleCount+1]==Traits.Y;
        for(int32 K=0;Colours && K<4;++K) {
            const int32 Start=8*SimpleCount+2*K;
            Colours=Arms[Start]==Traits.X && Arms[Start+1]==(K%2?Walker.ClothDye():-1.f);
        }
        if(!Colours && Simple.IsValidIndex(2*SimpleCount+1)) {
            UE_LOG(LogTemp,Error,TEXT("TCE_TIER_MISMATCH id=%llu slot=%d expected=%d pigment=%.9f,%.9f grey=%.9f,%.9f arm=%.9f"),
                   Walker.Id,Walker.SimpleHead,SimpleCount,Simple[2*SimpleCount],Traits.X,
                   Simple[2*SimpleCount+1],Traits.Y,Arms[8*SimpleCount+2]);
        }
        ++SimpleCount;
    }
    Colours &= SimpleCount==Heads->GetInstanceCount();
    Valid &= Colours;
    UE_LOG(LogTemp,Display,TEXT("TCE_CROWD_COLOUR_%s bodies=%d heads=%d limbs=%d"),
           Colours?TEXT("OK"):TEXT("FAILED"),Dyes.Num(),SimpleCount,Limbs->GetInstanceCount());
    const auto& Channels=ResidentFaces->PerInstanceSMCustomData;
    // Check the cooked instances too. A stale kit can still have a valid
    // channel layout while silently using ordinary opaque lighting.
    const UMaterialInterface* SkinMaterial=ResidentFaces->GetMaterial(0);
    const bool SkinProfile=SkinMaterial && SkinMaterial==Necks->GetMaterial(0) &&
        SkinMaterial->GetShadingModels().HasShadingModel(MSM_SubsurfaceProfile);
    UE_LOG(LogTemp,Display,TEXT("TCE_SKIN_PROFILE detailed=%d shared=%d"),Detailed,int32(SkinProfile));
    const UMaterialInterface* PalmMaterial=LeftHands->GetMaterial(0);
    const bool PalmProfile=PalmMaterial && PalmMaterial==RightHands->GetMaterial(0) &&
        PalmMaterial->GetShadingModels().HasShadingModel(MSM_SubsurfaceProfile);
    int32 MatchedSkin=0,AttachedHair=0;
    const auto& StrandData=LooseHair->PerInstanceSMCustomData;
    const bool HairReady=LooseHair->GetStaticMesh() && LooseHair->GetMaterial(0)==SkinMaterial &&
        LooseHair->GetInstanceCount()==Detailed && StrandData.Num()==HairStride*Detailed;
    double PeakBend=0.;
    bool PortraitsOk=(!Detailed || (SkinProfile && PalmProfile)) &&
        Channels.Num()==PortraitStride*Detailed && RigHistory.Owners.Num()==Detailed &&
        LeftHands->PerInstanceSMCustomData.Num()==HandStride*Detailed &&
        RightHands->PerInstanceSMCustomData.Num()==HandStride*Detailed;
    int32 Routes=0,LookDown=0,LookAcross=0;
    double RouteError=0.;
    int32 Seen=0,Closed=0,Grey=0,Blinking=0,Stubble=0,Attentive=0,Chewing=0;
    double NeckError=0.,ThroatError=0.,ThroatTurn=0.;
    float GreyError=0.f;
    TSet<int32> Pigments,FaceKeys,Combinations;
    float AgeError=0.f;
    for(const auto& Person:People) {
        const int32 Slot=Person.RiseRig;
        if(Slot==INDEX_NONE) continue;
        FTransform Head,Neck,Tunic;
        if(!PortraitsOk || !RigHistory.Owners.IsValidIndex(Slot) || RigHistory.Owners[Slot]!=Person.Id ||
           !Necks->GetInstanceTransform(Slot,Neck,true) || !Tunics->GetInstanceTransform(Slot,Tunic,true) ||
           !ResidentFaces->GetInstanceTransform(Slot,Head,true)) { PortraitsOk=false; break; }
        const FVector3f Input=Person.HairAndEyes();
        FTransform Strands;
        if(HairReady && LooseHair->GetInstanceTransform(Slot,Strands,true) && Strands.Equals(Head,.001)) {
            const float* Values=StrandData.GetData()+Slot*HairStride;
            const FVector Bend=Head.GetRotation().RotateVector(
                FVector(Values[HairWindStart],Values[HairWindStart+1],Values[HairWindStart+2]));
            PeakBend=FMath::Max(PeakBend,Bend.Size());
            const double Limit=FMath::Min(8.,HairWind.Size())*.01125;
            if(Values[0]==Input.X && Values[1]==Input.Y && Bend.Size()<=Limit+.0001 &&
               (Bend|HairWind.GetSafeNormal())>=Limit*.43-.0001) ++AttachedHair;
        }
        const double Stature=FMath::Clamp(Person.Age/16.f,.45f,1.f);
        const FVector Size=Head.GetScale3D()/Stature;
        const FVector Inset=Neck.GetUnitAxis(EAxis::Z)*2.*Stature;
        NeckError=FMath::Max3(NeckError,
            FVector::Distance(Neck.TransformPosition(FVector(0,0,-50))+Inset,Tunic.TransformPosition(FVector(0,0,51))),
            FVector::Distance(Neck.TransformPosition(FVector(0,0,50))-Inset,Head.TransformPosition(FVector(0,0,-4))));
        PortraitsOk &= NeckError<.15;
        // Compare the rendered throat direction to both neighbours in
        // the cross-section of the neck, independent of body pitch.
        const FVector Axis=Neck.GetUnitAxis(EAxis::Z);
        const FVector Front=Neck.GetUnitAxis(EAxis::X);
        auto Twist=[&](const FTransform& Part) {
            const FVector Forward=Part.GetUnitAxis(EAxis::X);
            return FMath::RadiansToDegrees(FMath::Atan2((Front^Forward)|Axis,Front|Forward));
        };
        const double ChestYaw=Twist(Tunic);
        const double JawYaw=Twist(Head);
        ThroatTurn=FMath::Max(ThroatTurn,FMath::Abs(ChestYaw));
        ThroatError=FMath::Max(ThroatError,FMath::Abs(.45*ChestYaw+.55*JawYaw));
        PortraitsOk &= ThroatError<1. && FMath::Abs(ChestYaw)<45. && FMath::Abs(JawYaw)<45.;
        PortraitsOk &= Size.Equals(Person.HeadProportions(),.001) && Size.GetMin()>=.879 && Size.GetMax()<=1.001;
        const int32 FaceBase=PortraitStride*Slot;
        for(int32 J=0;J<3;++J) {
            const float Value=Channels[FaceBase+J];
            if(J==1) GreyError=FMath::Max(GreyError,FMath::Abs(Value-Input[J]));
            PortraitsOk &= Value>=0.f && Value<=1.f && (J==1?GreyError<=1.e-6f:Value==Input[J]);
        }
        bool Matches=true;
        for(auto* Pool:{Necks.Get(),LeftFeet.Get(),RightFeet.Get(),UpperLimbs.Get(),LowerLimbs.Get()}) {
            const int32 Count=(Pool==UpperLimbs.Get() || Pool==LowerLimbs.Get())?4:1;
            const auto& Data=Pool->PerInstanceSMCustomData;
            Matches &= Pool->GetMaterial(0)==SkinMaterial && Pool->NumCustomDataFloats==1;
            for(int32 J=Count*Slot;J<Count*(Slot+1);++J)
                Matches &= Data.IsValidIndex(J) && Data[J]==Input.X;
        }
        for(auto* Pool:{LeftHands.Get(),RightHands.Get()})
            Matches &= Pool->PerInstanceSMCustomData[HandStride*Slot+4]==Input.X;
        if(Matches) ++MatchedSkin;
        if(Person.Age<36.) PortraitsOk &= Input.Y==0.f;
        if(Person.Asleep) PortraitsOk &= Input.Z==1.f;
        const float Shape=Channels[FaceBase+8],Years=Channels[FaceBase+9];
        AgeError=FMath::Max(AgeError,FMath::Abs(Years-FMath::Clamp(float(Person.Age)/100.f,0.f,1.f)));
        PortraitsOk &= Shape==Person.FaceKey() && Years>=0.f && Years<=1.f && AgeError<1.e-6f;
        const int32 ShapeIndex=FMath::RoundToInt(Shape*255.f);
        FaceKeys.Add(ShapeIndex);
        Combinations.Add(256*ShapeIndex+FMath::RoundToInt(Input.X*255.f));
        const float Lid=Channels[FaceBase+3],Beard=Channels[FaceBase+4];
        const float Lateral=Channels[FaceBase+5],Vertical=Channels[FaceBase+6],Jaw=Channels[FaceBase+7];
        PortraitsOk &= FMath::Abs(Lateral)<=.31f && Vertical>=-.26f && Vertical<=.20f &&
            Jaw>=0.f && Jaw<=1.f;
        const float Inward=Channels[FaceBase+10];
        const float* Prior=Channels.GetData()+FaceBase+11;
        PortraitsOk &= Prior[0]>=0.f && Prior[0]<=1.f && FMath::Abs(Prior[1])<=.31f &&
            Prior[2]>=-.26f && Prior[2]<=.20f && Prior[3]>=0.f && Prior[3]<=1.f &&
            Prior[4]>=0.f && Prior[4]<=.11f;
        PortraitsOk &= Inward>=0.f && Inward<=.11f;
        if(Person.Asleep) PortraitsOk &= Lateral==0.f && Vertical==0.f && Jaw==0.f && Inward==0.f;
        if(Person.Action!=uint8(tce::wire::PersonAction::Eating)) PortraitsOk &= Jaw==0.f;
        const float Thumb=LeftHands->PerInstanceSMCustomData[HandStride*Slot+1];
        PortraitsOk &= Thumb>=0.f && Thumb<=1.f && (Jaw>0.f || Thumb==0.f) &&
            RightHands->PerInstanceSMCustomData[HandStride*Slot+1]==0.f;
        // Reconstruct in the submitted head frame. Ignore its nonuniform
        // facial proportions when converting the ground point to body units.
        if(const auto Aim=RouteLook(Person,CrowdPoseMinute); Aim.IsSet()) {
            const FVector Local=Head.InverseTransformPositionNoScale(Aim.GetValue())/Stature;
            const double Weight=FMath::SmoothStep(68.,275.,Local.X);
            const double Depth=FMath::Max(68.,Local.X);
            const auto Glance=PassingLook(Slot);
            const FVector2D Road(Weight*FMath::Clamp(.76*Local.Y/Depth,-.28,.28),
                                 Weight*FMath::Clamp(.52*Local.Z/Depth,-.22,.13));
            const auto Expected=FMath::Lerp(Road,Glance.Iris,Glance.Weight);
            const double Error=FMath::Max(FMath::Abs(Lateral-Expected.X),FMath::Abs(Vertical-Expected.Y));
            RouteError=FMath::Max(RouteError,Error);
            PortraitsOk &= Error<.001 && Inward==0.f;
            ++Routes;
            LookDown+=Vertical<-.04f;
            LookAcross+=FMath::Abs(Lateral)>.04f;
            if(Person.Id==FollowId)
                UE_LOG(LogTemp,Display,TEXT("TCE_ROUTE_FOLLOW id=%llu trip=%llu ahead_cm=%.1f lateral=%.4f vertical=%.4f"),
                    Person.Id,Person.Trip,Local.X,Lateral,Vertical);
        }
        Attentive+=FMath::Abs(Lateral)+FMath::Abs(Vertical)>.04f;
        Chewing+=Jaw>0.f;
        PortraitsOk &= Lid>=Input.Z && Lid<=1.f && Beard>=0.f && Beard<=1.f &&
            FMath::IsNearlyEqual(Lid,Person.LidClosure(FaceSeconds),1.e-5f) &&
            FMath::IsNearlyEqual(Beard,Person.Stubble(),1.e-5f);
        if(!Person.Male || Person.Age<=17.) PortraitsOk &= Beard==0.f;
        Blinking+=Input.Z==0.f && Lid>0.f;
        Stubble+=Beard>0.f;
        if(!PortraitsOk) {
            const FVector Expected=Person.HeadProportions();
            UE_LOG(LogTemp,Error,TEXT("TCE_PORTRAIT_MISMATCH id=%llu slot=%d age=%.4f scale=%s expected=%s channels=%.9f,%.9f,%.9f expected=%.9f,%.9f,%.9f"),
                Person.Id,Slot,Person.Age,*Size.ToString(),*Expected.ToString(),Channels[FaceBase],Channels[FaceBase+1],
                Channels[FaceBase+2],Input.X,Input.Y,Input.Z);
        }
        Grey+=Input.Y>0.f;
        Closed+=Input.Z==1.f;
        Pigments.Add(FMath::RoundToInt(Input.X*255.f));
        ++Seen;
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_NECK_FIT count=%d turn_deg=%.3f error_deg=%.4f inset_cm=%.5f"),
        Seen,ThroatTurn,ThroatError,NeckError);
    UE_LOG(LogTemp,Display,TEXT("TCE_FACE_KEYS count=%d shapes=%d pairs=%d age_error=%.9f"),
        Seen,FaceKeys.Num(),Combinations.Num(),AgeError);
    UE_LOG(LogTemp,Display,TEXT("TCE_SKIN_MATCH count=%d matched=%d hands=%d"),
        Detailed,MatchedSkin,int32(PalmProfile));
    UE_LOG(LogTemp,Display,TEXT("TCE_ROUTE_GAZE walkers=%d down=%d across=%d error_cm=%.5f"),
        Routes,LookDown,LookAcross,RouteError);
    UE_LOG(LogTemp,Display,TEXT("TCE_STRANDS count=%d attached=%d wind_ms=%.3f bend_cm=%.5f"),
        Detailed,AttachedHair,HairWind.Size(),PeakBend);
    PortraitsOk &= Seen==Detailed && MatchedSkin==Detailed && AttachedHair==Detailed;
    Valid &= PortraitsOk;
    UE_LOG(LogTemp,Display,TEXT("TCE_PORTRAITS_%s count=%d pigments=%d greying=%d closed=%d neck_cm=%.5f grey_error=%.9f blinking=%d stubble=%d attentive=%d chewing=%d"),
        PortraitsOk?TEXT("OK"):TEXT("FAILED"),Seen,Pigments.Num(),Grey,Closed,NeckError,GreyError,Blinking,Stubble,Attentive,Chewing);
    // Compare the actual grip channels with the elbow-to-palm
    // segment on both sides, including residents with smaller rigs.
    int32 Wrists=0;
    double PeakWristDraw=0.,WristError=0.;
    bool WristFit=PortraitsOk;
    for(int32 I=0;WristFit && I<2*Detailed;++I) {
        auto* Hand=I%2?RightHands.Get():LeftHands.Get();
        const int32 BaseIndex=HandStride*(I/2);
        const auto& Inputs=Hand->PerInstanceSMCustomData;
        FTransform Forearm,Palm;
        WristFit=Hand->GetInstanceTransform(I/2,Palm,true) &&
            LowerLimbs->GetInstanceTransform(2*I+1,Forearm,true);
        if(!WristFit) break;
        const FVector2D Draw(Inputs[BaseIndex+2],Inputs[BaseIndex+3]);
        const FVector Proximal=Forearm.TransformPosition(FVector(0,0,-50));
        const FVector Distal=Forearm.TransformPosition(FVector(0,0,50));
        const FVector Axis=Palm.InverseTransformVectorNoScale((Proximal-Distal).GetSafeNormal());
        const FVector2D Aim=FVector2D(Axis)*6.8;
        const FVector2D Desired=Aim*(1.75/FMath::Max(1.75,Aim.Size()));
        WristFit=!Draw.ContainsNaN() && !Desired.ContainsNaN();
        WristError=FMath::Max3(WristError,(Draw-Desired).Size(),(Distal-Palm.GetLocation()).Size());
        PeakWristDraw=FMath::Max(PeakWristDraw,Draw.Size());
        ++Wrists;
    }
    WristFit &= Wrists==2*Detailed && WristError<.01 && PeakWristDraw<1.751;
    Valid &= WristFit;
    UE_LOG(LogTemp,Display,TEXT("TCE_WRIST_%s count=%d error_cm=%.5f pull_cm=%.4f"),
        WristFit?TEXT("OK"):TEXT("FAILED"),Wrists,WristError,PeakWristDraw);
    bool Fitted=Clothing->GetMaterial(0)==Tunics->GetMaterial(0) &&
        Clothing->PerInstanceSMCustomData.Num()==ClothStride*2*Detailed &&
        Tunics->PerInstanceSMCustomData.Num()==ClothStride*Detailed;
    double YokeError=0.,PeakLift=0.;
    double SleeveError=0.,SeamError=0.,PeakPull=0.;
    for(int32 I=0;Fitted && I<2*Detailed;++I) {
        FTransform Arm,Sleeve,Shirt;
        const int32 Start=ClothStride*I;
        const auto& Data=Clothing->PerInstanceSMCustomData;
        Fitted=Clothing->GetInstanceTransform(I,Sleeve,true) && Tunics->GetInstanceTransform(I/2,Shirt,true) &&
            UpperLimbs->GetInstanceTransform(2*I+1,Arm,true) &&
            Data[Start]==Tunics->PerInstanceSMCustomData[ClothStride*(I/2)];
        if(!Fitted) break;
        const FVector Shoulder=Arm.TransformPosition(FVector(0,0,-50));
        const FVector Elbow=Arm.TransformPosition(FVector(0,0,50));
        // Reconstruct the arm direction from rendered segment endpoints.
        const FVector LocalArm=Shirt.InverseTransformVector(Elbow-Shoulder).GetSafeNormal();
        const int32 Yoke=ClothStride*(I/2)+3+2*(I%2);
        const auto& ShirtData=Tunics->PerInstanceSMCustomData;
        const double Forward=ShirtData[Yoke],Lift=ShirtData[Yoke+1];
        if(!FMath::IsFinite(Forward) || !FMath::IsFinite(Lift)) { Fitted=false; break; }
        YokeError=FMath::Max3(YokeError,FMath::Abs(Forward-1.85*LocalArm.X),
            FMath::Abs(Lift-1.6*(1.+LocalArm.Z)));
        PeakLift=FMath::Max(PeakLift,Lift);
        const FVector LocalDraw(Data[Start+1],Data[Start+2],Data[Start+3]);
        if(LocalDraw.ContainsNaN()) { Fitted=false; break; }
        const FVector Pull=Sleeve.TransformVector(LocalDraw);
        const FVector Seam=Shirt.TransformPosition(FVector(0.,I%2?17.:-17.,46.));
        const double Scale=Shirt.GetScale3D().Z;
        const FVector Expected=(Seam-Shoulder).GetClampedToMaxSize(4.*Scale)*.35;
        SeamError=FMath::Max(SeamError,FVector::Dist(Expected,Pull));
        PeakPull=FMath::Max(PeakPull,Pull.Size());
        SleeveError=FMath::Max3(SleeveError,FVector::Dist(Shoulder,Sleeve.GetLocation()),
            FVector::Dist(FMath::Lerp(Shoulder,Elbow,23.9/32.),Sleeve.TransformPosition(FVector(0,0,-23.9))));
    }
    Fitted &= YokeError<.001 && PeakLift<=3.201;
    UE_LOG(LogTemp,Display,TEXT("TCE_YOKE_%s count=%d error_cm=%.5f lift_cm=%.4f"),
        Fitted?TEXT("OK"):TEXT("FAILED"),2*Detailed,YokeError,PeakLift);
    Fitted &= SleeveError<.15 && SeamError<.015 && PeakPull<=1.401;
    Valid &= Fitted;
    UE_LOG(LogTemp,Display,TEXT("TCE_SLEEVES_%s count=%d error_cm=%.4f seam_cm=%.5f pull_cm=%.4f"),
        Fitted?TEXT("OK"):TEXT("FAILED"),Clothing->GetInstanceCount(),SleeveError,SeamError,PeakPull);
    for(auto* Pool:{Heads.Get(),Limbs.Get(),Loads.Get(),WaterLoads.Get(),WoodLoads.Get(),ReedLoads.Get(),Clothing.Get(),Necks.Get(),LeftFeet.Get(),RightFeet.Get(),LeftHands.Get(),RightHands.Get(),
                    UpperLimbs.Get(),LowerLimbs.Get(),Tunics.Get(),ResidentFaces.Get()}) for(int32 I=0;Valid && I<Pool->GetInstanceCount();++I) {
        FTransform Part;
        Valid=Pool->GetInstanceTransform(I,Part,true) && !Part.ContainsNaN() && Part.GetScale3D().GetMin()>0;
    }
    if(Watch && Counts[int32(w::PersonAction::Building)]>0) Valid &= FollowedBuilder;
    if(ProbeWallStroke) {
        const auto& Trace=WallTrace;
        const auto* Contact=WorkContacts.Find(FollowId);
        const bool Moving=Contact && Contact->Wall!=INDEX_NONE && Trace.Builder==FollowId &&
            Trace.Samples>=30 && Trace.Presses>=5 && Trace.Releases>=5 &&
            Trace.MaxError<.15 && Trace.MaxY-Trace.MinY>16. && Trace.PeakStep<7. &&
            Trace.Returns>0 && Trace.Returns<=1.+Trace.Seconds*2.4*1.6/(2.*PI);
        Valid &= Moving;
        UE_LOG(LogTemp,Display,TEXT("TCE_WALL_STROKE_%s id=%llu building=%llu samples=%d presses=%d releases=%d rise_cm=%.2f error_cm=%.4g peak_step_cm=%.3f returns=%d seconds=%.3f interruptions=%d"),
            Moving?TEXT("OK"):TEXT("FAILED"),Trace.Builder,Trace.Building,Trace.Samples,Trace.Presses,Trace.Releases,
            Trace.Presses?Trace.MaxY-Trace.MinY:0.,Trace.MaxError,Trace.PeakStep,Trace.Returns,Trace.Seconds,Trace.Interruptions);
    }
    auto CompleteStroke=[](const FStrokeTrace& Trace) {
        return Trace.Samples>=30 && Trace.Presses>=5 && Trace.Releases>=5 &&
            Trace.MaxError<.15 && Trace.MinY>=13.35 && Trace.MaxY-Trace.MinY>6. && Trace.PeakStep<7.;
    };
    if(ApproachTrace.Id) {
        const auto& S=ApproachTrace;
        const bool Passed=!S.Failed && S.Ready>=10 && S.Inside>=10 && S.Door>=3 && S.Outside>=30 &&
            S.Presses>=15 && S.Peak<18. && S.Distance>600. && S.Sole<.15 && S.Contact<.15 &&
            S.Crew>=30 && S.Gap>65.;
        Valid &= Passed;
        UE_LOG(LogTemp,Display,TEXT("TCE_APPROACH_%s id=%llu building=%llu ready=%d inside=%d door=%d outside=%d press=%d travel_cm=%.2f step_cm=%.2f sole_cm=%.3f hand_cm=%.3f spacing_cm=%.2f invalid=%d"),
            Passed?TEXT("OK"):TEXT("FAILED"),S.Id,S.Building,S.Ready,S.Inside,S.Door,S.Outside,S.Presses,
            S.Distance,S.Peak,S.Sole,S.Contact,S.Gap,int32(S.Failed));
        UE_LOG(LogTemp,Display,TEXT("TCE_SECTION id=%llu frames=%d peak=%d step=%d errors=%d remaining=%d"),
            S.Id,S.Sections,S.SectionPeak,S.SectionStep,S.SectionErrors,CutawayWedges->GetInstanceCount());
        UE_LOG(LogTemp,Display,TEXT("TCE_OUTLOOK id=%llu views=%d hidden=%d restored=%d blocked=%d trunks=%d neighbours=%d missed=%d steep=%.2f pitch_step=%.2f eye_step_cm=%.2f frame_y=%.3f handoff_cm=%.2f wall=%d opening=%d"),
            S.Id,S.Views,S.Hidden,S.Restored,S.Blocked,S.Trunks,S.Neighbours,S.Missed,S.Steep,S.PitchStep,S.EyeStep,S.FrameY,S.Handoff,S.Wall,S.Opening);
    }
    if(ReturnTrace.Id) {
        const auto& S=ReturnTrace;
        const bool Departed=S.GroundSite?S.Building==S.GroundSite && S.GroundSamples>=15 && !S.Board:S.Board>=15;
        if(S.PartialSite)
            UE_LOG(LogTemp,Display,TEXT("TCE_BOARD_VIEW id=%llu views=%d screened=%d missed=%d steep=%.2f pitch_step=%.2f handoff_cm=%.2f"),
                S.Id,S.WorkViews,S.Screened,S.Missed,S.Steep,S.PitchStep,S.Handoff);
        const bool Passage=S.PartialSite?
            S.PartialSite==S.Building && S.OpenLane>=3 && !S.Eave && S.Views>=30 &&
            S.WorkViews>=15 && !S.Screened && !S.Missed && S.Handoff<=100. && S.Steep<=70. &&
            !S.Blocked && S.EyeStep<=100. && S.Detour>=10.:S.Eave>=2;
        const bool Release=S.Releasing>=8 && S.WristStep<18. && S.ReachChange>65. && Passage;
        if(S.PartialSite)
            UE_LOG(LogTemp,Display,TEXT("TCE_PARTIAL_RETURN_%s id=%llu building=%llu wedges=%d lane=%d"),
                Passage?TEXT("OK"):TEXT("FAILED"),S.Id,S.Building,S.Wedges,S.OpenLane);
        UE_LOG(LogTemp,Display,TEXT("TCE_RETURN_RELEASE_%s id=%llu samples=%d wrist_step_cm=%.2f travel_cm=%.2f eave=%d"),
            Release?TEXT("OK"):TEXT("FAILED"),S.Id,S.Releasing,S.WristStep,S.ReachChange,S.Eave);
        const int32 Left=CutawayWedges->GetInstanceCount();
        UE_LOG(LogTemp,Display,TEXT("TCE_RETURN_SECTIONS id=%llu frames=%d peak=%d step=%d errors=%d residual=%d"),
            S.Id,S.Sections,S.PeakCover,S.CoverStep,S.CoverErrors,Left);
        const bool Passed=!S.Failed && !S.CoverErrors && !Left &&
            Departed && Release && S.Outside>=30 && S.Door>=3 && S.Inside>=10 &&
            S.Finished>=5 && S.Peak<18. && S.Distance>600. && S.MaxGap<.15;
        Valid &= Passed;
        if(S.GroundSite)
            UE_LOG(LogTemp,Display,TEXT("TCE_GROUND_RETURN_%s id=%llu building=%llu bay=%d samples=%d"),
                Passed?TEXT("OK"):TEXT("FAILED"),S.Id,S.Building,S.Bay,S.GroundSamples);
        UE_LOG(LogTemp,Display,TEXT("TCE_RETURN_HOME_%s id=%llu building=%llu board=%d outside=%d door=%d inside=%d meal=%d distance_cm=%.2f step_cm=%.2f sole_cm=%.3f invalid=%d"),
            Passed?TEXT("OK"):TEXT("FAILED"),S.Id,S.Building,S.Board,S.Outside,S.Door,S.Inside,S.Finished,
            S.Distance,S.Peak,S.MaxGap,int32(S.Failed));
        UE_LOG(LogTemp,Display,TEXT("TCE_RETURN_VIEW id=%llu samples=%d raw_roof=%d raw_tree=%d blocked=%d eye_step_cm=%.2f crown_overlap=%d detour_cm=%.2f stem_gap_cm=%.2f"),
            S.Id,S.Views,S.RoofRisks,S.TreeRisks,S.Blocked,S.EyeStep,S.Foliage,S.Detour,S.StemGap==MAX_dbl?-1.:S.StemGap);
    }
    auto Flexed=[](const FStrokeTrace& Trace) {
        return Trace.Curled>=5 && Trace.Opened>=5 && Trace.BendError<.025;
    };
    if(CrewTrace.Building) {
        const auto& C=CrewTrace;
        const bool Paired=!C.Failed && C.Together>=30 && C.Near.Builder!=C.Far.Builder &&
            Flexed(C.Near) && Flexed(C.Far) &&
            C.MinSpacing>=71.9 && C.MinArmClearance>0. && C.MaxDrift<.1 && CompleteStroke(C.Near) && CompleteStroke(C.Far);
        Valid &= Paired;
        UE_LOG(LogTemp,Display,TEXT("TCE_%s_PAIR_%s building=%llu first=%llu second=%llu together=%d remaining=%d spacing_cm=%.2f drift_cm=%.3f error_cm=%.4g:%.4g step_cm=%.3f:%.3f arm_margin_cm=%.3f"),
            C.Construction?TEXT("ROOF"):TEXT("REPAIR"),Paired?TEXT("OK"):TEXT("FAILED"),C.Building,C.Near.Builder,C.Far.Builder,C.Together,C.Remaining,
            C.Together?C.MinSpacing:0.,C.MaxDrift,C.Near.MaxError,C.Far.MaxError,C.Near.PeakStep,C.Far.PeakStep,C.Together?C.MinArmClearance:0.);
    }
    if(ProbeStroke) {
        const auto& Trace=StrokeTrace;
        const auto* ContactSite=WorkSites.Find(Trace.Building);
        const bool Round=ContactSite && RoofMembers.IsValidIndex(ContactSite->Panel) &&
            (RoofMembers[ContactSite->Panel].Pool==RoofWedges || !ContactSite->RimOut.IsZero());
        if(Round) UE_LOG(LogTemp,Display,TEXT("TCE_REED_GRIP_%s id=%llu building=%llu curled=%d opened=%d peak=%.4f error=%.6f"),
            Flexed(Trace)?TEXT("OK"):TEXT("FAILED"),Trace.Builder,Trace.Building,Trace.Curled,Trace.Opened,Trace.PeakBend,Trace.BendError);
        const bool Moving=Trace.Builder==FollowId && CompleteStroke(Trace) && (!Round || Flexed(Trace));
        if(GroundRepairSite) {
            const auto* Work=WorkContacts.Find(FollowId);
            const bool Grounded=Moving && Work && Work->Bay && Trace.Building==GroundRepairSite &&
                Trace.MaxDrift<.1 && Trace.MaxSole<.15;
            Valid &= Grounded;
            UE_LOG(LogTemp,Display,TEXT("TCE_GROUND_STROKE_%s id=%llu building=%llu samples=%d presses=%d releases=%d drift_cm=%.4g sole_cm=%.4g"),
                Grounded?TEXT("OK"):TEXT("FAILED"),Trace.Builder,Trace.Building,Trace.Samples,Trace.Presses,
                Trace.Releases,Trace.MaxDrift,Trace.MaxSole);
        }
        Valid &= Moving;
        UE_LOG(LogTemp,Display,TEXT("TCE_ROOF_STROKE_%s id=%llu building=%llu samples=%d presses=%d releases=%d span_cm=%.2f:%.2f error_cm=%.4g peak_step_cm=%.3f"),
            Moving?TEXT("OK"):TEXT("FAILED"),Trace.Builder,Trace.Building,Trace.Samples,Trace.Presses,Trace.Releases,
            Trace.Samples?Trace.MinY:0.,Trace.Samples?Trace.MaxY:0.,Trace.MaxError,Trace.PeakStep);
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_CROWD_ACTIONS_%s idle=%d walking=%d sleeping=%d resting=%d gathering=%d digging=%d building=%d farming=%d making=%d eating=%d handling=%d limbs=%d detailed=%d"),
        Valid?TEXT("OK"):TEXT("FAILED"),Counts[0],Counts[1],Counts[2],Counts[3],Counts[4],Counts[5],Counts[6],Counts[7],Counts[8],Counts[9],Counts[10],
        Limbs->GetInstanceCount()+UpperLimbs->GetInstanceCount()+LowerLimbs->GetInstanceCount(),Detailed);
    return Valid;
}

// Move only the camera; verify roots in the very frame that changes the terrain detail.
bool AObserverScene::CheckRigSelection() const {
    // Independently reproduce the original full sort, including ID ties
    // and the reserved follow slot. Run only at validation checkpoints.
    TArray<TPair<double,uint64>> Candidates;
    TSet<uint64> Expected;
    for(const auto& P:People) {
        const auto Root=WalkerPosition(P,CrowdPoseMinute);
        const double D=FVector2D::DistSquared(Root,CrowdPoseFocus/100.);
        if(D>=6400.) continue;
        Candidates.Emplace(D,P.Id);
        if(P.Id==CrowdPoseFollow) Expected.Add(P.Id);
    }
    const bool Watched=!Expected.IsEmpty();
    Candidates.Sort([](const auto& A,const auto& B){return A.Key==B.Key?A.Value<B.Value:A.Key<B.Key;});
    for(const auto& C:Candidates) {
        if(Expected.Num()==128) break;
        Expected.Add(C.Value);
    }
    int32 Count=0;
    bool Ok=Expected.Num()==Tunics->GetInstanceCount() && RigHistory.Owners.Num()==Expected.Num();
    for(const auto& P:People) {
        if(Expected.Contains(P.Id)) {
            Ok &= P.RiseRig==Count && RigHistory.Owners.IsValidIndex(Count) && RigHistory.Owners[Count]==P.Id;
            ++Count;
        } else Ok &= P.RiseRig==INDEX_NONE;
    }
    Ok &= Count==Expected.Num();
    UE_LOG(LogTemp,Display,TEXT("TCE_RIG_SELECTION_%s nearby=%d selected=%d watched=%d"),
        Ok?TEXT("OK"):TEXT("FAILED"),Candidates.Num(),Count,int32(Watched));
    return Ok;
}

void AObserverScene::SampleCrowdSweep(bool Finish) {
    auto& S=CrowdSweep;
    const double Metres=FVector2D::Distance(FVector2D(Focus),S.Origin)*.01;
    S.Furthest=FMath::Max(S.Furthest,Metres);
    if(FMath::Abs(Metres-S.Travel)>.01 || Still || !CrowdPoseFocus.Equals(FVector2D(Focus),.01)) ++S.Bad;
    if(S.Checks<5 && Metres>=12.*S.Checks) {
        if(!CheckRigSelection() || !CheckCrowdContact(false)) ++S.Bad;
        ++S.Checks;
    }
    const int32 Count=Heads->GetInstanceCount();
    if(S.Simple>=0 && Count!=S.Simple) {
        ++S.Changes;
        S.Delta+=FMath::Abs(Count-S.Simple);
    }
    S.Simple=Count;
    if(Limbs->GetInstanceCount()!=4*Count || RigHistory.Owners.Num()!=128) ++S.Bad;

    // Read the actual three component buffers before saving this frame.
    // A new occupant must never inherit the last occupant's velocity.
    TMap<uint64,FCrowdSweep::FPose> Current;
    Current.Reserve(128);
    for(int32 I=0;I<RigHistory.Owners.Num();++I) {
        const uint64 Id=RigHistory.Owners[I];
        auto& Pose=Current.Add(Id);
        Pose.Slot=I;
        if(!Tunics->GetInstanceTransform(I,Pose.Shirt,true) ||
           !ResidentFaces->GetInstanceTransform(I,Pose.Face,true) ||
           !LeftHands->GetInstanceTransform(I,Pose.Hand,true)) {
            ++S.Bad;
            continue;
        }
        const auto& ShirtData=Tunics->PerInstanceSMCustomData;
        const auto& CapData=Clothing->PerInstanceSMCustomData;
        const int32 Base=ClothStride*I+1;
        if(!ShirtData.IsValidIndex(Base+2*ClothChannels-1) ||
           !CapData.IsValidIndex(Base+ClothStride*(I+1)+ClothChannels+2)) {
            ++S.Bad;
            Current.Remove(Id);
            continue;
        }
        for(int32 K=0;K<ClothChannels;++K) Pose.Cloth[K]=ShirtData[Base+K];
        for(int32 Side=0;Side<2;++Side)
            for(int32 K=0;K<3;++K) Pose.Sleeve[Side][K]=CapData[Base+ClothStride*(I+Side)+K];
        if(!S.Samples) continue;
        const auto* Old=S.Previous.Find(Id);
        if(!Old) ++S.Entered;
        else if(FVector::DistSquared(Old->Shirt.GetLocation(),Pose.Shirt.GetLocation())<=FMath::Square(150.)) {
            if(I!=Old->Slot) ++S.Shifted;
            if(!Old->Face.Equals(Pose.Face,.01)) ++S.Moved;
        } else Old=nullptr;
        const auto& Expected=Old?*Old:Pose;
        for(int32 K=0;K<ClothChannels;++K) {
            if(ShirtData[Base+ClothChannels+K]!=Expected.Cloth[K]) ++S.Bad;
            if(K>=2 && FMath::Abs(Pose.Cloth[K]-Expected.Cloth[K])>.001f) ++S.ClothChanges;
        }
        for(int32 Side=0;Side<2;++Side)
            for(int32 K=0;K<3;++K)
                if(CapData[Base+ClothStride*(I+Side)+ClothChannels+K]!=Expected.Sleeve[Side][K]) ++S.Bad;
        FTransform Prev;
        if(!Tunics->GetInstancePrevTransform(I,Prev,true) || !Prev.Equals(Expected.Shirt,.01) ||
           !ResidentFaces->GetInstancePrevTransform(I,Prev,true) || !Prev.Equals(Expected.Face,.01) ||
           !LeftHands->GetInstancePrevTransform(I,Prev,true) || !Prev.Equals(Expected.Hand,.01)) ++S.Bad;
    }
    S.Previous=MoveTemp(Current);
    ++S.Samples;
    if(!Finish) return;
    S.Sampling=false;
    UE_LOG(LogTemp,Display,TEXT("TCE_YOKE_HISTORY changes=%d"),S.ClothChanges);
    UE_LOG(LogTemp,Display,TEXT("TCE_CROWD_SWEEP frames=%d minutes=%.2f out_m=%.2f back_m=%.2f checks=%d entered=%d shifted=%d moved=%d changes=%d head_delta=%d rebuilt=%d errors=%d"),
        S.Samples,Minute-S.StartMinute,S.Furthest,Metres,S.Checks,S.Entered,S.Shifted,S.Moved,
        S.Changes,S.Delta,S.Rebuilt,S.Bad);
}

bool AObserverScene::MoveCrowdLodProbe() {
    if(!FParse::Param(FCommandLine::Get(),TEXT("TCEValidateCrowdLod")) ||
       DemoStarted<=0 || CrowdLodPhase>=3 || FPlatformTime::Seconds()-DemoStarted<2.+CrowdLodPhase) return false;
    if(CrowdLodPhase==0) {CrowdLodOrigin=Focus; CrowdLodFollow=FollowId; FollowId=0;}
    Focus=CrowdLodOrigin;
    if(CrowdLodPhase==0) Focus.X+=Focus.X<MapWidth*MapCell*50.?180000.:-180000.;
    if(CrowdLodPhase==1) Focus.Y+=Focus.Y<MapHeight*MapCell*50.?180000.:-180000.;
    if(CrowdLodPhase==2) FollowId=CrowdLodFollow;
    ++CrowdLodPhase;
    return true;
}

void AObserverScene::CheckCrowdLodStep() {
    // Collision cooks asynchronously. The ordinary final check still tests collision once ready.
    const bool Valid=CheckCrowdContact(false) && CheckRigSelection() && LastChangedTiles>0;
    CrowdLodValid &= Valid;
    UE_LOG(LogTemp,Display,TEXT("TCE_CROWD_LOD_STEP_%s phase=%d changed_tiles=%d"),
        Valid?TEXT("OK"):TEXT("FAILED"),CrowdLodPhase,LastChangedTiles);
    if(CrowdLodPhase==3) UE_LOG(LogTemp,Display,TEXT("TCE_CROWD_LOD_SUMMARY_%s steps=3"),CrowdLodValid?TEXT("OK"):TEXT("FAILED"));
}

bool AObserverScene::CheckGroundCover() const {
    const int32 Requested=IConsoleManager::Get().FindConsoleVariable(TEXT("tce.GrassMaxInstances"))->GetInt();
    const int32 Budget=Requested<=0?0:FMath::Clamp(Requested,256,50000);
    bool Valid=true;
    int32 Checked=0,Ferns=0,Count=0,LargeFerns=0,LowFerns=0;
    const bool FloorEnabled=!FParse::Param(FCommandLine::Get(),TEXT("TCENoWoodlandFloor"));
    const int32 Side=CoverMask?CoverMask->GetSizeX():0;
    int32 RootHits=0,MarginRoots=0,ShortPlants=0,MarginSamples=0;
    int32 Pressed=0,HeightChecks=0,FittedGrass=0,Flattened=0,OffTread=0;
    double Strongest=0.,WorstError=0.;
    const bool InspectMargins=FParse::Param(FCommandLine::Get(),TEXT("TCEValidateFoliageExclusions"));
    const auto* FernMaterial=WeatherMaterials.FindRef(TEXT("UnderstoryMaterial")).Get();
    float Line=0,Season=0,Soil=0;
    FLinearColor FernWind,GrassWind;
    const auto* GrassMaterial=WeatherMaterials.FindRef(TEXT("GrassMaterial")).Get();
    Valid &= FernMaterial && FernMaterial->GetScalarParameterValue(TEXT("SnowLine"),Line) && Line==SnowLine
        && FernMaterial->GetScalarParameterValue(TEXT("Dormancy"),Season) && Season==Dormancy
        && FernMaterial->GetScalarParameterValue(TEXT("SoilSaturation"),Soil) && Soil==SoilSaturation
        && FernMaterial->GetVectorParameterValue(TEXT("Wind"),FernWind)
        && GrassMaterial && GrassMaterial->GetVectorParameterValue(TEXT("Wind"),GrassWind) && FernWind.Equals(GrassWind,.001f);
    for(auto* Pool:GroundCoverPools()) {
      const UStaticMesh* Mesh=Pool->GetStaticMesh();
      Valid &= Mesh!=nullptr;
      Count+=Pool->GetInstanceCount();
      const bool Fern=Pool!=Grass.Get();
      if(Fern) Valid &= Pool->GetMaterial(0)==FernMaterial;
      for(int32 I=0;Valid && I<Pool->GetInstanceCount();++I) {
        FTransform Transform; Valid=Pool->GetInstanceTransform(I,Transform,true);
        const FVector Root=Transform.GetLocation();
        const FVector2D Metres(Root.X/100,Root.Y/100);
        if(Side) {
            const FVector2D Pixel=(Metres-CoverOrigin)/CoverPixelM;
            const int32 U=FMath::FloorToInt(Pixel.X),V=FMath::FloorToInt(Pixel.Y);
            const int32 PixelIndex=4*(V*Side+U);
            if(U>=0 && U<Side && V>=0 && V<Side && CoverPixels.IsValidIndex(PixelIndex+1) &&
               CoverPixels[PixelIndex]>0) {
                ++RootHits;
                if(CoverPixels[PixelIndex+1]>0) ++MarginRoots;
            }
        }
        const int32 X=FMath::Clamp(int32(Metres.X/Cell),0,Width-1),Y=FMath::Clamp(int32(Metres.Y/Cell),0,Height-1);
        Valid &= WaterClasses[Y*Width+X]==0 && FMath::Abs(Root.Z-DisplayedGround(Metres.X,Metres.Y)*100)<.1;
        if(Fern) {
            Valid &= Woodland.IsValidIndex(Y*Width+X) && Woodland[Y*Width+X]>63;
            if(Transform.GetScale3D().X>1.301) {
                const float U=Metres.X,V=Metres.Y;
                const float Delta=(Ground(U-Cell,V)+Ground(U+Cell,V)+Ground(U,V-Cell)+Ground(U,V+Cell))*.25f-Ground(U,V);
                const double MaxShelter=FMath::SmoothStep(.25,.76,double(Woodland[Y*Width+X])/255.)*
                    (.4+.6*FMath::SmoothStep(-.045,.055,double(Delta)/Cell));
                Valid &= FloorEnabled && Transform.GetScale3D().X<=1.301*(1.+.62*MaxShelter);
                ++LargeFerns;
                LowFerns+=Delta>0;
            }
            ++Ferns;
        }
        Valid &= Surface && FMath::Abs(Surface->Elevation(Metres.X,Metres.Y)-Ground(Metres.X,Metres.Y))<.001;
        // Inspect actual instance bounds, including wind, independently of placement weights.
        const FBox Bounds=Mesh->GetBoundingBox().TransformBy(Transform).ExpandBy(12.);
        const FBox2D Footprint(FVector2D(Bounds.Min.X/100,Bounds.Min.Y/100),FVector2D(Bounds.Max.X/100,Bounds.Max.Y/100));
        if(InspectMargins) {
            // A full-sized fern is isotropic. Untapered grass has a known
            // woodland height adjustment. Check the actual in-engine scales.
            const FVector Scale=Transform.GetScale3D();
            const double Ratio=Fern || !Woodland.IsValidIndex(Y*Width+X)?1.:1.-.25*Woodland[Y*Width+X]/255.;
            // Reconstruct the two independent height factors from the source
            // boxes and segments. The actual placement uses spatial indices.
            double Gap=CoverMarginM;
            for(const auto* Set:{&BuildingPlots,&FieldPlots,&EarthworkPlots})
                for(const auto& Plot:*Set) Gap=FMath::Min(Gap,FVector2D::Distance(Metres,Plot.GetClosestPointTo(Metres)));
            double Pressure=0.;
            for(const auto& S:TrailSegments) {
                const FVector2D AB=S.B-S.A;
                const double Along=FMath::Clamp(((Metres-S.A)|AB)/AB.SizeSquared(),0.,1.);
                const double D=(Metres-S.A-AB*Along).Size();
                const double Edge=(1.2+1.3*S.Wear)*.5+.25;
                const double U=FMath::Clamp((3.-D)/(3.-Edge),0.,1.);
                Pressure=FMath::Max(Pressure,S.Wear*U*U*(3.-2.*U));
            }
            const double End=CoverMarginM-(CoverMarginM-2.4)*CoverNoise(Metres,1.8);
            const double Growth=FMath::SmoothStep(1.2,End,Gap);
            const double PlotScaleZ=Scale.X*Ratio*(.24+.76*Growth)/(.64+.36*Growth);
            // Independently filter the material's local byte raster at this
            // root. The placement path reads sparse kernel tiles directly.
            double Wear=0.;
            if(WearSide) {
                const FVector2D UV=Metres/MapCell-FVector2D(WearStart)-FVector2D(.5,.5);
                const int32 U=FMath::FloorToInt(UV.X),V=FMath::FloorToInt(UV.Y);
                if(U<0 || V<0 || U+1>=WearSide || V+1>=WearSide) return false;
                for(int32 J=0;J<=1;++J) for(int32 K=0;K<=1;++K)
                    Wear+=WearPixels[(V+J)*WearSide+U+K]*(1.-FMath::Abs(U+K-UV.X))*
                        (1.-FMath::Abs(V+J-UV.Y))/255.;
            }
            const double Combined=FMath::Max(Pressure,.68*Wear);
            if(Combined>Pressure+.01) { ++Flattened; OffTread+=Pressure==0.; }
            const double ExpectedZ=PlotScaleZ*(1.-.82*Combined);
            WorstError=FMath::Max(WorstError,FMath::Abs(Scale.Z-ExpectedZ));
            ++HeightChecks;
            if(Pressure>.01) ++Pressed;
            Strongest=FMath::Max(Strongest,Pressure);
            if(Gap<CoverMarginM && Scale.Z<Scale.X*Ratio*(1.-.82*Combined)*.99) ++ShortPlants;
            if(!Fern && Growth<1.) {
                // Recover the original spread from the observed instance.
                // It must be the shorter patch that clears the obstacle.
                FTransform Uncut=Transform;
                const double Base=Scale.X/(.64+.36*Growth);
                Uncut.SetScale3D(FVector(Base,Base,Base*Ratio));
                const FBox Full=Mesh->GetBoundingBox().TransformBy(Uncut).ExpandBy(12.);
                const FBox2D Area(FVector2D(Full.Min)*.01,FVector2D(Full.Max)*.01);
                auto Hits=[&](const FBox2D& Plot){return Plot.Intersect(Area);};
                FittedGrass+=BuildingPlots.ContainsByPredicate(Hits) || FieldPlots.ContainsByPredicate(Hits)
                    || EarthworkPlots.ContainsByPredicate(Hits) || TrailOverlaps(Area);
            }
            auto TooClose=[&](const FBox2D& Plot){return Plot.ExpandBy(1.2).IsInside(Metres);};
            Valid &= !BuildingPlots.ContainsByPredicate(TooClose) && !FieldPlots.ContainsByPredicate(TooClose)
                && !EarthworkPlots.ContainsByPredicate(TooClose) && !TrailOverlaps(Footprint);
        }
        for(const FBox2D& Plot:BuildingPlots) Valid &= !Plot.Intersect(Footprint);
        for(const FBox2D& Plot:FieldPlots) Valid &= !Plot.Intersect(Footprint);
        for(const FBox2D& Plot:EarthworkPlots) Valid &= !Plot.Intersect(Footprint);
        ++Checked;
      }
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_FERN_SIZE enabled=%d large=%d hollows=%d ferns=%d"),
        int32(FloorEnabled),LargeFerns,LowFerns,Ferns);
    Valid &= Count<=Budget && Checked==Count;
    if(InspectMargins) {
        Valid &= HeightChecks==Count && WorstError<.001;
        UE_LOG(LogTemp,Display,TEXT("TCE_WEAR_GRASS checked=%d lowered=%d beyond=%d error=%.6f"),
            HeightChecks,Flattened,OffTread,WorstError);
        UE_LOG(LogTemp,Display,TEXT("TCE_GRASS_FIT checked=%d fitted=%d"),HeightChecks,FittedGrass);
        UE_LOG(LogTemp,Display,TEXT("TCE_TRAIL_HEIGHT_%s checked=%d shortened=%d pressure=%.4f scale_error=%.6f"),
            Valid?TEXT("OK"):TEXT("FAILED"),HeightChecks,Pressed,Strongest,WorstError);
    }
    const auto* SurfaceMaterial=WeatherMaterials.FindRef(TEXT("Ground")).Get();
    const bool Expected=Count>0 && !FParse::Param(FCommandLine::Get(),TEXT("TCENoCoverMask"));
    float Ready=0,Radius=0;
    FLinearColor Region;
    UTexture* BoundCover=nullptr;
    Valid &= SurfaceMaterial && SurfaceMaterial->GetScalarParameterValue(TEXT("CoverMaskReady"),Ready)
        && Ready==(Expected?1.f:0.f);
    if(Expected) {
        Valid &= RootHits==Count && Side>0 && CoverPixels.Num()==4*Side*Side &&
            CoverMask->GetPixelFormat()==PF_R8G8B8A8 && !CoverMask->SRGB &&
            SurfaceMaterial && SurfaceMaterial->GetTextureParameterValue(TEXT("CoverMask"),BoundCover) && BoundCover==CoverMask &&
            SurfaceMaterial->GetVectorParameterValue(TEXT("CoverRegion"),Region) &&
            Region.R==float(CoverOrigin.X*100) && Region.G==float(CoverOrigin.Y*100) && Region.B==Side*CoverPixelM*100 &&
            SurfaceMaterial->GetScalarParameterValue(TEXT("CoverRadius"),Radius) && Radius>=2000 && Radius<=18000;
        float Verge=0;
        Valid &= SurfaceMaterial && SurfaceMaterial->GetScalarParameterValue(TEXT("VergeDetail"),Verge)
            && Verge==(FParse::Param(FCommandLine::Get(),TEXT("TCENoVerge"))?0.f:1.f);
        if(Valid && InspectMargins) {
            // Independent world-space samples against all plots, including
            // clipped boxes, overlaps and unaffected ground beyond the edge.
            for(int32 Y=5;Y<Side;Y+=17) for(int32 X=7;X<Side;X+=17) {
                const FVector2D Local(X+.5,Y+.5);
                if((Local-FVector2D(Side*.5,Side*.5)).Size()*CoverPixelM>Radius*.01) continue;
                const FVector2D Point=CoverOrigin+Local*CoverPixelM;
                double Gap=CoverMarginM;
                for(const auto* Set:{&BuildingPlots,&FieldPlots,&EarthworkPlots})
                    for(const auto& Plot:*Set) Gap=FMath::Min(Gap,FVector2D::Distance(Point,Plot.GetClosestPointTo(Point)));
                Valid &= FMath::Abs(CoverPixels[4*(Y*Side+X)+1]-255.*(1.-Gap/CoverMarginM))<.51;
                ++MarginSamples;
            }
        }
    } else Valid &= !CoverMask && CoverPixels.IsEmpty();
    if(FParse::Param(FCommandLine::Get(),TEXT("TCECheckYards"))) {
        const bool Disabled=FParse::Param(FCommandLine::Get(),TEXT("TCENoYards"));
        int32 YardPanels=0,Doors=0,Worn=0,WallPixels=0,ApronPixels=0;
        double Peak=0.;
        if(Valid && Expected) {
            Valid &= !YardDirty;
            // Sample the uploaded cache at each wall centre and a half
            // metre out through each entrance. Allow half a pixel per axis.
            auto Sample=[&](FVector2D P,int32 Channel,int32& Count) {
                const FVector2D Texel=(P-CoverOrigin)/CoverPixelM;
                if(Texel.X<0. || Texel.Y<0. || Texel.X>=Side || Texel.Y>=Side) return false;
                const int32 I=FMath::FloorToInt(Texel.Y)*Side+FMath::FloorToInt(Texel.X);
                Valid &= Disabled?CoverPixels[4*I+Channel]==0:CoverPixels[4*I+Channel]>=210;
                ++Count;
                return true;
            };
            for(const auto& Wall:WallBases) Sample((Wall.A+Wall.B)*.5,2,YardPanels);
            for(const auto& Door:DoorAprons) {
                const FVector2D P=Door.A+(Door.B-Door.A).GetSafeNormal()*.5;
                if(!Sample(P,3,Doors)) continue;
                const double Pressure=SurveyWear(P);
                Worn+=Pressure>.01;
                Peak=FMath::Max(Peak,Pressure);
            }
            for(int32 I=0;I<CoverPixels.Num();I+=4) {
                WallPixels+=CoverPixels[I+2]>0;
                ApronPixels+=CoverPixels[I+3]>0;
            }
            if(Disabled) Valid &= !WallPixels && !ApronPixels;
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_YARDS_%s disabled=%d panels=%d doors=%d worn=%d peak=%.4f wall_pixels=%d door_pixels=%d"),
            Valid?TEXT("OK"):TEXT("FAILED"),int32(Disabled),YardPanels,Doors,Worn,Peak,WallPixels,ApronPixels);
    }
    if(InspectMargins) UE_LOG(LogTemp,Display,TEXT("TCE_COVER_MARGIN_%s samples=%d roots=%d short=%d"),
        Valid?TEXT("OK"):TEXT("FAILED"),MarginSamples,MarginRoots,ShortPlants);
    UE_LOG(LogTemp,Display,TEXT("TCE_COVER_MASK_%s roots=%d hits=%d side=%d"),Valid?TEXT("OK"):TEXT("FAILED"),Count,RootHits,Side);
    UE_LOG(LogTemp,Display,TEXT("TCE_UNDERSTORY_%s instances=%d total=%d snow_line_cm=%.1f dormancy=%.3f soil=%.3f"),
        Valid?TEXT("OK"):TEXT("FAILED"),Ferns,Count,Line,Season,Soil);
    UE_LOG(LogTemp,Display,TEXT("TCE_GRASS_BOUNDS_%s checked=%d budget=%d buildings=%d cleared_fields=%d"),
        Valid?TEXT("OK"):TEXT("FAILED"),Checked,Budget,BuildingPlots.Num(),FieldPlots.Num());
    return Valid;
}

// Explicit kernel-generated diagnostic; live adoption is checked by the normal demo separately.
void AObserverScene::TickBuildingProbe(float Delta) {
    namespace w=tce::wire;
    const double Now=FPlatformTime::Seconds();
    FString Folder;
    auto Fail=[](const TCHAR* Why) {UE_LOG(LogTemp,Error,TEXT("TCE_M3_FAILED %s"),Why);FPlatformMisc::RequestExitWithStatus(false,1);};
    if(!FParse::Value(FCommandLine::Get(),TEXT("TCEM3FixtureDir="),Folder)) {Fail(TEXT("missing fixture"));return;}
    if(!SmokeRequested && !Preset.IsEmpty()) {
        SmokeRequested=true; SmokeStarted=Now; UE_LOG(LogTemp,Display,TEXT("TCE_M3 list saves"));
        flatbuffers::FlatBufferBuilder B;auto Body=w::CreateListSaves(B);
        B.Finish(w::CreateQuery(B,w::QueryBody::ListSaves,Body.Union()));Session.Send(B,true);
    }
    if(SmokeRequested && Now-SmokeStarted>120) {Fail(TEXT("timeout"));return;}
    if(ProbePhase==0 && Heights.Num() && !BuildingQueryPending && BuildingPlots.Num()==6) {
        FString Text; TArray<FString> XY;
        if(!FFileHelper::LoadFileToString(Text,*FPaths::Combine(Folder,TEXT("focus.txt")))) {Fail(TEXT("focus missing"));return;}
        Text.ParseIntoArrayWS(XY); if(XY.Num()!=2) {Fail(TEXT("focus invalid"));return;}
        Focus=FVector(FCString::Atod(*XY[0])*100,FCString::Atod(*XY[1])*100,0); Zoom=4500; Yaw=-35;
        FollowId=0; ShowPanels=false; ProbePhase=1; ProbeStarted=Now;
    }
    if(!ProbePhase) return;
    Caption=TEXT("M3 assembly diagnostic | placed kernel designs | sound / failed covering / repaired");
    if(FParse::Param(FCommandLine::Get(),TEXT("TCEM3Daylight"))) Caption+=TEXT(" | diagnostic daylight");
    const double Elapsed=Now-ProbeStarted;
    if(Elapsed>3 && Elapsed<7) ProbeFrames.Add(Delta*1000);
    if(Elapsed<7) return;
    auto Replay=[&](const TCHAR* Name) {
        TArray<uint8> Bytes;
        if(!FFileHelper::LoadFileToArray(Bytes,*FPaths::Combine(Folder,Name))) return false;
        flatbuffers::Verifier Verify(Bytes.GetData(),Bytes.Num());
        if(!Verify.VerifyBuffer<w::Response>(nullptr)) return false;
        auto* Reply=flatbuffers::GetRoot<w::Response>(Bytes.GetData());
        if(!Reply->body_as_Buildings()) return false;
        BuildBuildings(Reply->body_as_Buildings()); return true;
    };
    // Follow actual retained instances as the four elevation samples under
    // the round house change. Other plots can rise by a different amount.
    auto CheckInfill=[this](int32 Phase) {
        int32 Index=0, Raised=0;
        double MaxError=0;
        if(Phase==5) ProbeInfill.Reset();
        for(auto* Pool:{Walls.Get(),Gables.Get(),FlushWalls.Get(),EarthReturns.Get()}) {
            if(Pool->NumCustomDataFloats!=2 || Pool->PerInstanceSMCustomData.Num()!=2*Pool->GetInstanceCount()) return false;
            for(int32 I=0;I<Pool->GetInstanceCount();++I,++Index) {
                FTransform T;
                if(!Pool->GetInstanceTransform(I,T)) return false;
                const double Z=T.GetLocation().Z, Base=Pool->PerInstanceSMCustomData[I*2+1];
                if(!FMath::IsFinite(Base) || !FMath::IsFinite(Z)) return false;
                if(Phase==5) { ProbeInfill.Emplace(Z,Base); continue; }
                if(!ProbeInfill.IsValidIndex(Index)) return false;
                const FVector2D Before=ProbeInfill[Index];
                const double Rise=Z-Before.X, Shift=Base-Before.Y;
                MaxError=FMath::Max(MaxError,FMath::Abs(Rise-Shift));
                if(Phase==7) MaxError=FMath::Max(MaxError,FMath::Abs(Shift));
                if(Pool==Walls && FMath::Abs(Rise-ProbeAfter)<.1) ++Raised;
            }
        }
        if(!Index || Index!=ProbeInfill.Num() || MaxError>.1 || (Phase==6 && !Raised)) return false;
        if(Phase!=5) UE_LOG(LogTemp,Display,TEXT("TCE_INFILL_GROUND_OK phase=%d checked=%d raised=%d max_error_cm=%.4f"),Phase,Index,Raised,MaxError);
        return true;
    };
    if(ProbePhase==1) {
        // The two-storey frame has 7 lower and 8 upper wall openings.
        if(EarthReturns->GetInstanceCount()!=60 || !FlushWalls->GetInstanceCount()) {
            Fail(TEXT("missing window returns"));return;
        }
        // Version 4: two slopes across 3 house, 2 granary and 3 workshop bays.
        if(RoofPanels->GetInstanceCount()!=16 || Roofs->GetInstanceCount()!=1 || Decks->GetInstanceCount()==0 || Gables->GetInstanceCount()==0 || Ladders->GetInstanceCount()==0) {Fail(TEXT("missing frame modules"));return;}
        if(ThatchCrowns->GetInstanceCount()!=1 || !ThatchCrowns->GetInstanceTransform(0,ProbeCrown)) {
            Fail(TEXT("missing round roof crown")); return;
        }
        const int32 RoundIndex=RoofFootprints.IndexOfByPredicate([this](const FRoofFootprint& Footprint) {
            for(int32 I=Footprint.First;I<Footprint.End;++I) if(RoofMembers[I].Pool==ThatchCrowns) return true;
            return false;
        });
        if(RoundIndex==INDEX_NONE) {Fail(TEXT("crown missing from cutaway"));return;}
        if(ThatchFolds->GetInstanceCount()!=8) {Fail(TEXT("missing folded ridges"));return;}
        for(int32 I=0;I<8;++I) {
            FTransform Fold;
            if(!ThatchFolds->GetInstanceTransform(I,Fold)) {Fail(TEXT("missing ridge pose"));return;}
            ProbeFoldTransforms.Add(Fold);
        }
        int32 Tested=0;
        for(int32 R=0;R<RoofFootprints.Num();++R) {
            const auto& Foot=RoofFootprints[R];
            if(R==RoundIndex) continue;
            SetOpenRoof(R);
            for(int32 I=Foot.First;I<Foot.End;++I) {
                const auto& Member=RoofMembers[I];
                if(Member.Pool!=ThatchFolds) continue;
                FTransform Fold;
                if(!ThatchFolds->GetInstanceTransform(Member.Slot,Fold) || !Fold.GetScale3D().IsNearlyZero()) {
                    Fail(TEXT("fold above cutaway"));return;
                }
                ++Tested;
            }
        }
        SetOpenRoof(RoundIndex);
        if(Tested!=8) {Fail(TEXT("folds missing from cutaways"));return;}
        for(int32 I=0;I<8;++I) {
            FTransform Fold;
            if(!ThatchFolds->GetInstanceTransform(I,Fold) || !Fold.Equals(ProbeFoldTransforms[I])) {
                Fail(TEXT("fold moved after cutaway"));return;
            }
        }
        FTransform Hidden;
        if(!ThatchCrowns->GetInstanceTransform(0,Hidden) || !Hidden.GetScale3D().IsNearlyZero()) {
            Fail(TEXT("crown visible over cutaway"));return;
        }
        SetOpenRoof(INDEX_NONE);
        FTransform Closed;
        if(!ThatchCrowns->GetInstanceTransform(0,Closed) || !Closed.Equals(ProbeCrown)) {
            Fail(TEXT("crown moved after cutaway"));return;
        }
        for(int32 I=0;I<RoofPanels->GetInstanceCount();++I) {FTransform T;RoofPanels->GetInstanceTransform(I,T);ProbeRoofTransforms.Add(T);}
        FScreenshotRequest::RequestScreenshot(FPaths::Combine(Folder,TEXT("sound.png")),true,false);
    } else if(ProbePhase==2) {
        if(!Replay(TEXT("damaged.bin"))) {Fail(TEXT("damage response"));return;}
        if(ThatchFolds->GetInstanceCount()!=0) {Fail(TEXT("failed covering retained a fold"));return;}
        if(ThatchCrowns->GetInstanceCount()!=0) {Fail(TEXT("failed covering retained a crown"));return;}
        for(int32 I=0;I<RoofPanels->GetInstanceCount();++I) {
            FTransform T;RoofPanels->GetInstanceTransform(I,T);
            if(T.GetLocation().Z>=ProbeRoofTransforms[I].GetLocation().Z-50) {Fail(TEXT("failed roof still overhead"));return;}
        }
    } else if(ProbePhase==3) {
        FScreenshotRequest::RequestScreenshot(FPaths::Combine(Folder,TEXT("damaged.png")),true,false);
    } else if(ProbePhase==4) {
        if(!Replay(TEXT("repaired.bin")) || RoofPanels->GetInstanceCount()!=ProbeRoofTransforms.Num()) {Fail(TEXT("repair response"));return;}
        FTransform Repaired;
        if(ThatchFolds->GetInstanceCount()!=ProbeFoldTransforms.Num()) {Fail(TEXT("missing repaired folds"));return;}
        for(int32 I=0;I<ProbeFoldTransforms.Num();++I) {
            FTransform Fold;
            if(!ThatchFolds->GetInstanceTransform(I,Fold) || !Fold.Equals(ProbeFoldTransforms[I])) {
                Fail(TEXT("fold repair differs"));return;
            }
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_FOLDS_OK cutaway=8 failed=0 restored=8"));
        if(ThatchCrowns->GetInstanceCount()!=1 || !ThatchCrowns->GetInstanceTransform(0,Repaired) || !Repaired.Equals(ProbeCrown)) {
            Fail(TEXT("repaired crown differs"));return;
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_CROWN_OK cutaway=restored failed=absent repaired=exact"));
        for(int32 I=0;I<ProbeRoofTransforms.Num();++I) {FTransform T;RoofPanels->GetInstanceTransform(I,T);if(!T.Equals(ProbeRoofTransforms[I])) {Fail(TEXT("repair differs"));return;}}
        FScreenshotRequest::RequestScreenshot(FPaths::Combine(Folder,TEXT("repaired.png")),true,false);
    } else if(ProbePhase==5) {
        if(!CheckInfill(ProbePhase)) {Fail(TEXT("missing wall data before fill"));return;}
        FTransform Roof;
        if(!Roofs->GetInstanceTransform(0,Roof)) {Fail(TEXT("round roof missing before fill"));return;}
        const FVector Centre=Roof.GetLocation()/100.;
        const double BeforeGround=Ground(Centre.X,Centre.Y);
        ProbeBefore=Roof.GetLocation().Z;
        TArray<uint8> Bytes;
        if(!FFileHelper::LoadFileToArray(Bytes,*FPaths::Combine(Folder,TEXT("raised-ground.bin")))) {Fail(TEXT("missing filled terrain"));return;}
        flatbuffers::Verifier Verify(Bytes.GetData(),Bytes.Num());
        if(!Verify.VerifyBuffer<w::Response>(nullptr)) {Fail(TEXT("invalid filled terrain"));return;}
        const auto* Tile=flatbuffers::GetRoot<w::Response>(Bytes.GetData())->body_as_RasterTile();
        if(!Tile) {Fail(TEXT("missing elevation tile"));return;}
        BuildTerrain(Tile);
        ProbeAfter=(Ground(Centre.X,Centre.Y)-BeforeGround)*100.;
        if(FMath::Abs(ProbeAfter-40.f)>1.5f) {Fail(TEXT("ground beneath roof did not rise by 40 cm"));return;}
    } else if(ProbePhase==6 || ProbePhase==7) {
        if(BuildingQueryPending) return;
        if(!CheckInfill(ProbePhase)) {Fail(TEXT("infill surface lost its foundation"));return;}
        FTransform Roof;
        const float Expected=ProbePhase==6?ProbeAfter:0.f;
        if(!Roofs->GetInstanceTransform(0,Roof) || FMath::Abs(Roof.GetLocation().Z-ProbeBefore-Expected)>.1) {
            Fail(TEXT("standing roof did not follow the revised terrain"));return;
        }
        if(ProbePhase==6) QueryTerrain(); // Restore the elevation raster from the live saved world.
        else UE_LOG(LogTemp,Display,TEXT("TCE_BUILDING_GROUND_OK rise_cm=%.3f restored_cm=%.3f"),ProbeAfter,Roof.GetLocation().Z-ProbeBefore);
    } else {
        if(!CheckWoodlandWeather() || !CheckGroundWeather() || !CheckRoofWeather()) {Fail(TEXT("material weather differs from kernel"));return;}
        ProbeFrames.Sort(); double Sum=0;for(double V:ProbeFrames) Sum+=V;
        const auto Memory=FPlatformMemory::GetStats();
        UE_LOG(LogTemp,Display,TEXT("TCE_M3_OK roof_panels=%d restored=exact mean_ms=%.3f p99_ms=%.3f samples=%d resident_mb=%.1f"),RoofPanels->GetInstanceCount(),Sum/FMath::Max(1,ProbeFrames.Num()),ProbeFrames.IsEmpty()?0:ProbeFrames[FMath::Min(ProbeFrames.Num()-1,int32(ProbeFrames.Num()*.99))],ProbeFrames.Num(),Memory.UsedPhysical/1048576.);
        GetWorld()->GetFirstPlayerController()->ConsoleCommand(TEXT("quit"));
    }
    if(ProbePhase==1 || ProbePhase==4) {
        const int32 Stride=RoofPanels->NumCustomDataFloats;
        const auto& Custom=RoofPanels->PerInstanceSMCustomData;
        for(int32 I=0;I<RoofPanels->GetInstanceCount();++I) {
            if(Stride<4 || !Custom.IsValidIndex(I*Stride+3)) {Fail(TEXT("roof surface data missing"));return;}
            FTransform T;RoofPanels->GetInstanceTransform(I,T);
            const float U=Custom[I*Stride+1],V=Custom[I*Stride+2];
            if(U<=0 || V<=0 || FMath::Abs(T.GetScale3D().Y/U-.54)>.001 || FMath::Abs(T.GetScale3D().X/V-.54)>.001) {
                Fail(TEXT("roof texture tile dimensions differ from source scale"));return;
            }
        }
        if(ProbePhase==1 || ProbePhase==4) {
            int32 Joins=0;
            for(int32 I=0;I<RoofPanels->GetInstanceCount();++I) {
                FTransform A; RoofPanels->GetInstanceTransform(I,A);
                const FVector Axis=A.GetRotation().RotateVector(FVector(0,1,0));
                for(int32 J=0;J<RoofPanels->GetInstanceCount();++J) {
                    if(I==J) continue;
                    FTransform B; RoofPanels->GetInstanceTransform(J,B);
                    if(!A.GetRotation().Equals(B.GetRotation(),.0001f)) continue;
                    const FVector Separation=B.GetLocation()-A.GetLocation();
                    const double Along=FVector::DotProduct(Separation,Axis);
                    const double Edges=(A.GetScale3D().Y+B.GetScale3D().Y)*50;
                    if(FMath::Abs(Along-Edges)>1.5 || (Separation-Axis*Along).Size()>1.5) continue;
                    // Compare at the same physical point; integer-centimetre part centres
                    // can round to slightly different edge positions on a rotated roof.
                    const double StartDistance=Along+(A.GetScale3D().Y-B.GetScale3D().Y)*50;
                    const double Seam=Custom[I*Stride+3]+StartDistance/54-Custom[J*Stride+3];
                    if(FMath::Abs(Seam-FMath::RoundToDouble(Seam))>.001) {Fail(TEXT("roof texture discontinuity at bay join"));return;}
                    ++Joins;
                }
            }
            if(Joins!=10) {Fail(TEXT("roof bay joins missing"));return;}
            UE_LOG(LogTemp,Display,TEXT("TCE_ROOF_JOINS_OK joins=%d phase=%d"),Joins,ProbePhase);
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_ROOF_TEXELS_OK panels=%d tile_m=0.54 phase=%d"),RoofPanels->GetInstanceCount(),ProbePhase);
    }
    ++ProbePhase; ProbeStarted=Now;
}

void AObserverScene::TickSessionProbe() {
    namespace w=tce::wire;
    const double Now=FPlatformTime::Seconds();
    if(!SmokeRequested && !Preset.IsEmpty()) {SmokeRequested=true;SmokeStarted=Now;NewWorld();}
    if(!SmokeRequested) return;
    if(Now-SmokeStarted>90) {
        UE_LOG(LogTemp,Error,TEXT("TCE_SMOKE_FAILED save/load did not complete"));
        FPlatformMisc::RequestExitWithStatus(false,1);return;
    }
    const bool Ready=Heights.Num() && People.Num() && Grass->GetInstanceCount()>0 && TerrainCollisionReady();
    if(SmokePhase==0 && Ready) {
        // Exercise the same fit used for live loads. An ordinary river
        // trip alone cannot cover a partly depleted well or mixed goods.
        double Previous=0.;
        for(float Litres:{1.f,3.f,7.5f,10.f,15.f,20.f}) {
            const FResidentLoad Pure{Litres,Litres,INDEX_NONE,ELoadShape::Water};
            const FVector Size=Pure.Envelope(Pure.Span());
            const double Volume=389.*Size.X*Size.Y*Size.Z;
            // A 20 L pure load hits both clearance limits. Extra mass
            // from mixed goods increases the grip span enough to fit.
            const double Expected=Litres==20.f ? 389.*.36*Pure.Span()*.41 : Litres;
            const FResidentLoad Mixed{Litres*1.35f,Litres,0,ELoadShape::Water};
            const FVector Other=Mixed.Envelope(Mixed.Span());
            const FResidentLoad Timber{Litres,0.f,0,ELoadShape::Wood};
            const FVector LogSize=Timber.Envelope(Timber.Span());
            if(Size.ContainsNaN() || Other.ContainsNaN() || Size.Y!=Pure.Span() ||
               Volume<=Previous || FMath::Abs(Volume-Expected)>.005 ||
               FMath::Abs(389.*Other.X*Other.Y*Other.Z-Litres)>.005 ||
               LogSize.X!=LogSize.Y || LogSize.Z!=.3) {
                UE_LOG(LogTemp,Error,TEXT("TCE_SMOKE_FAILED load volume litres=%.2f"),Litres);
                FPlatformMisc::RequestExitWithStatus(false,1);return;
            }
            Previous=Volume;
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_WATERSKIN_FIT_OK water=6 mixed=6 wood=6"));
        SmokeWorld=WorldId;SmokePeople=People.Num();SmokeSavedMinute=Minute;SmokeEpoch=Session.Epoch;
        flatbuffers::FlatBufferBuilder B;auto Body=w::CreateSaveWorldDirect(B,"Packaged lifecycle check");
        B.Finish(w::CreateCommand(B,w::CommandBody::SaveWorld,Body.Union()));Session.Send(B);
        SmokePhase=1;SmokeStarted=Now;
    }
    if(SmokePhase==1 && Now-SmokeStarted>3) {
        flatbuffers::FlatBufferBuilder B;auto Body=w::CreateListSaves(B);
        B.Finish(w::CreateQuery(B,w::QueryBody::ListSaves,Body.Union()));Session.Send(B,true);
        SmokePhase=2;
    }
    if(SmokePhase==2 && Session.Epoch!=SmokeEpoch && Ready) {
        if(WorldId!=SmokeWorld || People.Num()!=SmokePeople || Minute!=SmokeSavedMinute) {
            UE_LOG(LogTemp,Error,TEXT("TCE_SMOKE_FAILED loaded world differs"));
            FPlatformMisc::RequestExitWithStatus(false,1);return;
        }
        SmokePhase=3;
        UE_LOG(LogTemp,Display,TEXT("TCE_SMOKE_OK people=%d terrain=%dx%d pcg_foliage=%d collision=ok save_load=ok"),People.Num(),Width,Height,Grass->GetInstanceCount());
        GetWorld()->GetFirstPlayerController()->ConsoleCommand(TEXT("quit"));
    }
}

// Replays kernel-produced raster responses only in an explicit diagnostic session. No edits
// enter the live kernel, no fixture is saved as a world, and the original surface is restored.
void AObserverScene::TickTerrainProbe(float Delta) {
    const double Now=FPlatformTime::Seconds();
    auto Fail=[](const TCHAR* Reason) {
        UE_LOG(LogTemp,Error,TEXT("TCE_SPIKE_FAILED %s"),Reason);
        FPlatformMisc::RequestExitWithStatus(false,1);
    };
    if(!SmokeRequested && !Preset.IsEmpty()) {SmokeRequested=true;NewWorld();}
    if(ProbePhase==0 && Heights.Num() && Grass->GetInstanceCount()>0 && WaterClasses.Num()==Heights.Num() && LakeIds.Num()==Heights.Num() && !RiverReaches.IsEmpty()) {
        auto* WaterMaterial=Cast<UMaterialInstanceDynamic>(Water->GetMaterial(0));
        if(!WaterMaterial || !WaterMaterial->GetShadingModels().HasShadingModel(MSM_SingleLayerWater)) {Fail(TEXT("water shading model missing"));return;}
        float BedLight=0;
        if(!WaterMaterial->GetScalarParameterValue(TEXT("BedLight"),BedLight) || !(BedLight>0 && BedLight<1)) {
            Fail(TEXT("water bed lighting unavailable"));return;
        }
        const FLinearColor Wind=WaterMaterial->K2_GetVectorParameterValue(TEXT("Wind"));
        if(FMath::Abs(FVector2D(Wind.R,Wind.G).Size()-GroundCoverWindMs)>.001f) {Fail(TEXT("water wind differs from kernel weather"));return;}
        UE_LOG(LogTemp,Display,TEXT("TCE_WATER_PRESENTATION model=single_layer wind_ms=%.3f"),GroundCoverWindMs);
        for(const FWaterReach& River:RiverReaches) {
            if(!FMath::IsFinite(River.Stage) || River.Stage<0) {Fail(TEXT("kernel channel stage missing"));return;}
            if(River.Points.Num()>1 && River.Points.Num()!=River.BankOffsets.Num()) {Fail(TEXT("kernel channel banks missing"));return;}
            for(int32 I=1;I<River.Points.Num();++I) for(double Along:{.25,.5,.75}) for(double Across:{-.99,0.,.99}) {
                const FVector2D P=FMath::Lerp(River.Points[I-1],River.Points[I],Along)+FMath::Lerp(River.BankOffsets[I-1],River.BankOffsets[I],Along)*Across;
                const int32 X=FMath::FloorToInt(P.X/Cell),Y=FMath::FloorToInt(P.Y/Cell);
                if(X>=0 && Y>=0 && X<Width && Y<Height && WaterClasses[Y*Width+X]==0) {Fail(TEXT("channel surface crosses dry land-use cells"));return;}
            }
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_CHANNEL_FOOTPRINT kernel_banks=ok land_use=ok"));
        // Inspect the uploaded data and binding, independently of the terrain mesh LOD.
        if(!RiverbedMask || RiverbedMask->GetSizeX()!=Width || RiverbedMask->GetSizeY()!=Height ||
            RiverbedMask->SRGB || RiverbedMask->GetPlatformData()->Mips.Num()!=1) {Fail(TEXT("riverbed mask dimensions/format"));return;}
        auto& MaskData=RiverbedMask->GetPlatformData()->Mips[0].BulkData;
        const auto* MaskPixels=static_cast<const uint8*>(MaskData.LockReadOnly());
        bool MaskMatches=MaskPixels && MaskData.GetBulkDataSize()==WaterClasses.Num();
        int32 RiverCount=0,DryCount=0;
        if(MaskMatches) for(int32 I=0;I<WaterClasses.Num();++I) {
            MaskMatches &= MaskPixels[I]==(WaterClasses[I]==1?255:0);
            RiverCount+=WaterClasses[I]==1; DryCount+=WaterClasses[I]==0;
        }
        MaskData.Unlock();
        auto* GroundMaterial=WeatherMaterials.FindRef(TEXT("Ground")).Get();
        UTexture* BoundMask=nullptr; float MaskReady=0; FLinearColor MapSize;
        const bool Bound=GroundMaterial && GroundMaterial->GetTextureParameterValue(TEXT("RiverMask"),BoundMask) && BoundMask==RiverbedMask &&
            GroundMaterial->GetScalarParameterValue(TEXT("RiverMaskReady"),MaskReady) && MaskReady==1 &&
            GroundMaterial->GetVectorParameterValue(TEXT("RiverMapSize"),MapSize) &&
            FMath::IsNearlyEqual(MapSize.R,Width*Cell*100) && FMath::IsNearlyEqual(MapSize.G,Height*Cell*100);
        if(!MaskMatches || !RiverCount || !DryCount || !Bound) {Fail(TEXT("riverbed mask differs from kernel or material binding"));return;}
        UE_LOG(LogTemp,Display,TEXT("TCE_RIVERBED_MASK_OK river=%d dry=%d binding=ok"),RiverCount,DryCount);
        RefreshBankMask();
        FitChannels();
        if(!CheckBankMask()) {Fail(TEXT("bank material disagrees with supplied reaches"));return;}
        if(!CheckWoodlandWeather()) {Fail(TEXT("woodland snow line differs from kernel weather"));return;}
        if(!CheckGroundWeather() || !CheckRoofWeather()) {Fail(TEXT("surface material differs from kernel weather"));return;}
        // The kernel stores heights at cell centres, with clamped half-cell borders.
        // Check a known sloping raster independently of the live terrain's own sampler.
        auto* Sample=NewObject<UKernelTerrainSurface>(this);
        Sample->Initialize(TArray<float>{0,8,16,24},2,2,8);
        for(const FVector& Check:{FVector(4,4,0),FVector(12,4,8),FVector(8,8,12),FVector(0,0,0),FVector(16,16,24)}) {
            if(FMath::Abs(Sample->Elevation(Check.X,Check.Y)-Check.Z)>.001f) {Fail(TEXT("height samples are not at kernel cell centres"));return;}
        }
        // Shuffled source ids must not put rafters before the posts supporting them.
        TArray<FFrameConstructionMember> FrameSequence{
            {0x03000010,12,400}, {9,2,210}, {0x03000008,22,320}, {0x03000007,21,220}, {0x03000006,9,210},
            {5,1,220}, {4,10,210}, {3,9,200}, {2,1,-60}};
        OrderFrameMembers(FrameSequence);
        const uint32 ExpectedFrameIds[]{2,3,4,5,0x03000006,0x03000007,0x03000008,9,0x03000010};
        for(int32 I=0;I<FrameSequence.Num();++I) if(FrameSequence[I].Id!=ExpectedFrameIds[I]) {
            Fail(TEXT("partial frame shows upper members before their supports"));return;
        }
        if(FMath::Abs(FrameMemberBaseCm(2,200,100,10,90)-150)>.001 ||
            FMath::Abs(FrameMemberBaseCm(15,100,10,200,45))>.001) {
            Fail(TEXT("frame ordering bounds disagree with member orientation"));return;
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_FRAME_ORDER supports=ok upper_members=ok rotated_bounds=ok"));
        // A right-angle reach must cover its outside bank corner without a hole.
        // Temporarily render a synthetic reach, inspect triangles, then restore real water.
        auto SavedRivers=MoveTemp(RiverReaches);
        auto SavedWater=MoveTemp(WaterClasses);
        WaterClasses.Init(0,Heights.Num());
        FWaterReach Bend; Bend.Width=4; Bend.Stage=.75f; Bend.Velocity=2.5f;
        Bend.Points={FVector2D(100,100),FVector2D(110,100),FVector2D(110,110)};
        RiverReaches.Add(Bend); BuildWater();
        // Degenerate reaches stay empty; near reversals keep finite, bounded banks.
        const auto Empty=RiverSections({FVector2D(0,0),FVector2D(0,0)},4);
        const auto Sharp=RiverSections({FVector2D(0,0),FVector2D(10,0),FVector2D(0,.01)},4);
        bool Valid=Empty.IsEmpty() && !Sharp.IsEmpty();
        const auto Supplied=ResampleRiverSections({{FVector2D(0,0),FVector2D(0,3)},{FVector2D(4,0),FVector2D(0,5)}});
        Valid &= Supplied.Num()==3 && Supplied[1].HalfSpan.Equals(FVector2D(0,4),.001);
        for(const auto& Section:Sharp) Valid &= FMath::IsFinite(Section.HalfSpan.X) && FMath::IsFinite(Section.HalfSpan.Y) && Section.HalfSpan.Size()<=4.001;
        const FVector2D Corner(11100,9900);
        bool Covered=false;
        if(const auto* Mesh=Water->GetProcMeshSection(0)) {
            auto Side=[](FVector2D A,FVector2D B,FVector2D P) {return FVector2D::CrossProduct(B-A,P-A);};
            for(int32 I=0;I+2<Mesh->ProcIndexBuffer.Num();I+=3) {
                const FVector2D A(Mesh->ProcVertexBuffer[Mesh->ProcIndexBuffer[I]].Position);
                const FVector2D B(Mesh->ProcVertexBuffer[Mesh->ProcIndexBuffer[I+1]].Position);
                const FVector2D C(Mesh->ProcVertexBuffer[Mesh->ProcIndexBuffer[I+2]].Position);
                const double AB=Side(A,B,Corner),BC=Side(B,C,Corner),CA=Side(C,A,Corner);
                if(FMath::Abs(Side(A,B,C))>1 && ((AB>=0 && BC>=0 && CA>=0) || (AB<=0 && BC<=0 && CA<=0))) {Covered=true;break;}
            }
        }
        const float Bed=Ground(100,100)*100;
        const auto* WetMesh=Water->GetProcMeshSection(0);
        const bool WetStage=WetMesh && !WetMesh->ProcVertexBuffer.IsEmpty() && FMath::Abs(WetMesh->ProcVertexBuffer[0].Position.Z-Bed-75)<.1f;
        bool Current=WetMesh && WetMesh->ProcVertexBuffer.Num()>=4;
        if(Current) {
            const auto& V=WetMesh->ProcVertexBuffer;
            Current &= V[0].UV1.Equals(FVector2D(2.5,0),.001) && V.Last().UV1.Equals(FVector2D(0,2.5),.001);
            for(int32 I=0;I<V.Num();I+=2) Current &= V[I].UV1.Equals(V[I+1].UV1,.001) && FMath::Abs(V[I].UV1.Size()-2.5)<.001;
        }
        const auto Reversed=RiverCurrentVectors(RiverSections({FVector2D(110,100),FVector2D(100,100)},4),2.5f);
        Current &= Reversed.Num()>1 && Reversed[0].Equals(FVector2D(-2.5,0),.001);
        for(float ChannelSpeed:{0.f,-1.f}) {
            const auto StillFlow=RiverCurrentVectors(Sharp,ChannelSpeed);
            for(const auto& Value:StillFlow) Current &= Value.IsNearlyZero();
        }
        RiverReaches[0].Stage=0; BuildWater();
        const auto* DryMesh=Water->GetProcMeshSection(0);
        const bool Dry=!DryMesh || DryMesh->ProcVertexBuffer.IsEmpty();
        RiverReaches[0].Stage=-1; RiverReaches[0].Velocity=-1; BuildWater();
        const auto* LegacyMesh=Water->GetProcMeshSection(0);
        const bool Legacy=LegacyMesh && !LegacyMesh->ProcVertexBuffer.IsEmpty() && FMath::Abs(LegacyMesh->ProcVertexBuffer[0].Position.Z-Bed-8)<.1f && LegacyMesh->ProcVertexBuffer[0].UV1.IsNearlyZero();
        RiverReaches=MoveTemp(SavedRivers); WaterClasses=MoveTemp(SavedWater); BuildWater();
        if(!WetStage || !Dry || !Legacy) {Fail(TEXT("river stage, dry reach or legacy fallback differs"));return;}
        UE_LOG(LogTemp,Display,TEXT("TCE_WATER_STAGE wet=ok dry=ok legacy=ok"));
        if(!Current) {Fail(TEXT("river current direction, speed or unavailable fallback differs"));return;}
        UE_LOG(LogTemp,Display,TEXT("TCE_WATER_CURRENT downstream=ok speed=ok reverse=ok unavailable=ok"));
        if(!Covered || !Valid) {Fail(TEXT("river bend coverage or bounded joins failed"));return;}
        FString Folder,Metadata;
        if(!FParse::Value(FCommandLine::Get(),TEXT("TCESpikeDir="),Folder) || !FFileHelper::LoadFileToString(Metadata,*FPaths::Combine(Folder,TEXT("metadata.txt")))) {Fail(TEXT("fixture metadata missing"));return;}
        TArray<FString> Values; Metadata.ParseIntoArrayWS(Values);
        if(Values.Num()!=4 || !FFileHelper::LoadFileToArray(ProbeBaseline,*FPaths::Combine(Folder,TEXT("baseline.bin"))) || !FFileHelper::LoadFileToArray(ProbeEdited,*FPaths::Combine(Folder,TEXT("edited.bin")))) {Fail(TEXT("fixture rasters missing"));return;}
        ProbeX=FCString::Atoi(*Values[0]); ProbeY=FCString::Atoi(*Values[1]); ProbeBefore=FCString::Atof(*Values[2]); ProbeAfter=FCString::Atof(*Values[3]);
        if(ProbeX<0 || ProbeY<0 || ProbeX>=Width-1 || ProbeY>=Height-1 || FMath::Abs(Heights[ProbeY*Width+ProbeX]-ProbeBefore)>.02f) {Fail(TEXT("kernel and fixture terrain differ"));return;}
        Focus=FVector((ProbeX+.5)*Cell*100,(ProbeY+.5)*Cell*100,ProbeBefore*100);
        Zoom=18000; ProbeStarted=Now; ProbePhase=1;
        return;
    }
    if(ProbePhase==1 && Now-ProbeStarted>5 && TerrainCollisionReady()) {
        FBox RenderedBounds(ForceInit);
        bool CentreVertex=false;
        for(const auto& Tile:TerrainTiles) {
            const auto* Section=Tile->GetProcMeshSection(0);
            if(!Section) continue;
            for(const auto& Vertex:Section->ProcVertexBuffer) {
                RenderedBounds+=Vertex.Position;
                if(FMath::Abs(Vertex.Position.X-Focus.X)<.1 && FMath::Abs(Vertex.Position.Y-Focus.Y)<.1 && FMath::Abs(Vertex.Position.Z-ProbeBefore*100)<.1) CentreVertex=true;
            }
        }
        if(!CentreVertex || FMath::Abs(RenderedBounds.Min.X)>.1 || FMath::Abs(RenderedBounds.Min.Y)>.1 ||
           FMath::Abs(RenderedBounds.Max.X-Width*Cell*100)>.1 || FMath::Abs(RenderedBounds.Max.Y-Height*Cell*100)>.1) {
            Fail(TEXT("terrain vertices or full-map borders differ from the kernel"));return;
        }
        // Shared PCG cells must keep their orientation/scale as the view window moves.
        if(FParse::Param(FCommandLine::Get(),TEXT("TCEValidateFoliageExclusions")) && !CheckPlantContact()) {Fail(TEXT("plant roots differ from terrain collision"));return;}
        if(!CheckGroundCover()) {Fail(TEXT("ground cover violates terrain, clearing or budget"));return;}
        auto CoverState=[&]() {
            TMap<FIntVector,FTransform> Result; int32 Variant=0;
            for(auto* Pool:GroundCoverPools()) {
                for(int32 I=0;I<Pool->GetInstanceCount();++I) {
                    FTransform T;Pool->GetInstanceTransform(I,T);
                    Result.Add(FIntVector(FMath::FloorToInt(T.GetLocation().X),FMath::FloorToInt(T.GetLocation().Y),Variant),T);
                }
                ++Variant;
            }
            return Result;
        };
        const auto Before=CoverState();
        auto TreeState=[&]() {
            TMap<FIntVector,FTransform> Result; int32 Variant=0;
            for(auto* Trees:WoodlandPools()) {
                for(int32 I=0;I<Trees->GetInstanceCount();++I) {
                    FTransform T; Trees->GetInstanceTransform(I,T);
                    const FVector P=T.GetLocation();
                    Result.Add(FIntVector(FMath::FloorToInt(P.X),FMath::FloorToInt(P.Y),Variant),T);
                }
                ++Variant;
            }
            return Result;
        };
        const auto TreesBefore=TreeState();
        const int32 RequestedTrees=IConsoleManager::Get().FindConsoleVariable(TEXT("tce.WoodlandMaxInstances"))->GetInt();
        const int32 TreeBudget=RequestedTrees<=0?0:FMath::Clamp(RequestedTrees,256,16000);
        if(TreesBefore.Num()>TreeBudget) {Fail(TEXT("woodland exceeded instance budget"));return;}
        for(const auto& Pair:TreesBefore) {
            const FVector P=Pair.Value.GetLocation(); const FVector2D Metres(P.X/100,P.Y/100);
            const int32 X=FMath::Clamp(int32(Metres.X/Cell),0,Width-1),Y=FMath::Clamp(int32(Metres.Y/Cell),0,Height-1);
            bool Excluded=WaterClasses[Y*Width+X]!=0 || Woodland[Y*Width+X]==0;
            for(const FBox2D& Plot:BuildingPlots) Excluded|=Plot.ExpandBy(2).IsInside(Metres);
            for(const FBox2D& Plot:FieldPlots) Excluded|=Plot.IsInside(Metres);
            for(const FBox2D& Plot:EarthworkPlots) Excluded|=Plot.IsInside(Metres);
            if(Excluded || FMath::Abs(P.Z-DisplayedGround(Metres.X,Metres.Y)*100)>.1) {Fail(TEXT("woodland differs from habitat, clearing or terrain"));return;}
        }
        const FVector OriginalFocus=Focus; Focus.X+=3200; BuildFoliage();
        int32 Shared=0;
        for(const auto& Pair:CoverState()) {
            const auto* Prior=Before.Find(Pair.Key);
            if(Prior) {
                if(!Pair.Value.Equals(*Prior,.001)) {Fail(TEXT("ground cover reshuffled with camera"));return;}
                ++Shared;
            }
        }
        int32 SharedTrees=0;
        for(const auto& Pair:TreeState()) if(const auto* Prior=TreesBefore.Find(Pair.Key)) {
            if(!Prior->Equals(Pair.Value,.001)) {Fail(TEXT("woodland reshuffled with camera"));return;}
            ++SharedTrees;
        }
        Focus=OriginalFocus; BuildFoliage();
        const auto Restored=CoverState();
        if(Shared<Before.Num()/2 || Restored.Num()!=Before.Num()) {Fail(TEXT("ground cover view restoration differs"));return;}
        for(const auto& Pair:Before) {
            const auto* Pose=Restored.Find(Pair.Key);
            if(!Pose || !Pose->Equals(Pair.Value,.001)) {Fail(TEXT("ground cover variant or pose changed on restoration"));return;}
        }
        UE_LOG(LogTemp,Display,TEXT("TCE_GRASS_STABLE shared=%d restored=%d"),Shared,Before.Num());
        if(TreeState().Num()!=TreesBefore.Num() || SharedTrees<TreesBefore.Num()/2) {Fail(TEXT("woodland view restoration differs"));return;}
        int32 StartCull=0,EndCull=0; TreesA->GetCullDistances(StartCull,EndCull);
        if(EndCull<Zoom*1.3+15000) {Fail(TEXT("woodland culling ignores camera offset"));return;}
        UE_LOG(LogTemp,Display,TEXT("TCE_WOODLAND_STABLE shared=%d restored=%d budget=%d habitat=ok clearing=ok roots=ok"),SharedTrees,TreesBefore.Num(),TreeBudget);
        ProbePhase=2; ProbeNextEdit=Now; ProbeStarted=Now;
    }
    if(ProbePhase!=2) return;
    ProbeFrames.Add(Delta*1000.0);
    if(ProbeEdits>0 && Now>ProbeNextEdit-.25 && Now<ProbeNextEdit-.1) {
        if(!TerrainCollisionReady()) {Fail(TEXT("collision did not follow the current patch"));return;}
        int32 Covered=0;
        for(auto* Pool:GroundCoverPools()) for(int32 I=0;I<Pool->GetInstanceCount();++I) {
            FTransform Instance; Pool->GetInstanceTransform(I,Instance,false);
            FVector P=Instance.GetLocation();
            if(FMath::Abs(P.Z-DisplayedGround(P.X/100,P.Y/100)*100)>.1f ||
                FMath::Abs(Surface->Elevation(P.X/100,P.Y/100)-Ground(P.X/100,P.Y/100))>.001f) {Fail(TEXT("PCG foliage did not follow the current patch"));return;}
            if(P.X>=ProbeX*Cell*100 && P.Y>=ProbeY*Cell*100 && P.X<(ProbeX+2)*Cell*100 && P.Y<(ProbeY+2)*Cell*100) ++Covered;
        }
        if(Covered==0) {Fail(TEXT("no foliage samples covered the edited patch"));return;}
    }
    if(ProbeEdits<20 && Now>=ProbeNextEdit) {
        const bool Changed=ProbeEdits%2==0;
        const auto& Payload=Changed?ProbeEdited:ProbeBaseline;
        commons_wire::FrameMeta Meta; Meta.kind=commons_wire::FrameKind::Response; Meta.schema.major=1;
        FMemory::Memcpy(Meta.schema.tag,"TCE",4); Meta.epoch=Session.Epoch; Meta.correlation=10000+ProbeEdits;
        std::vector<uint8> Bytes;
        if(commons_wire::encode_into(Meta,Payload.GetData(),Payload.Num(),false,Bytes)!=commons_wire::Error::None) {Fail(TEXT("fixture frame invalid"));return;}
        TArray<uint8> Frame; Frame.Append(Bytes.data(),static_cast<int32>(Bytes.size()));
        const double Started=FPlatformTime::Seconds(); ReadReply(Frame);
        ProbePatchTimes.Add((FPlatformTime::Seconds()-Started)*1000);
        const float Expected=Changed?ProbeAfter:ProbeBefore;
        if(FMath::Abs(Heights[ProbeY*Width+ProbeX]-Expected)>.02f || FMath::Abs(Surface->Elevation((ProbeX+.5)*Cell,(ProbeY+.5)*Cell)-Expected)>.02f || FMath::Abs(Ground((ProbeX+.5)*Cell,(ProbeY+.5)*Cell)-Expected)>.02f || LastChangedTiles>4) {Fail(TEXT("local terrain or PCG height mismatch"));return;}
        UE_LOG(LogTemp,Display,TEXT("TCE_SPIKE_PATCH index=%d changed_tiles=%d terrain_ms=%.3f reader_ms=%.3f"),ProbeEdits,LastChangedTiles,LastTerrainBuildMs,ProbePatchTimes.Last());
        ++ProbeEdits; ProbeNextEdit=Now+.5;
    }
    if(ProbeEdits==20 && Now-ProbeStarted>12 && TerrainCollisionReady()) {
        ProbeFrames.Sort(); ProbePatchTimes.Sort();
        auto Percentile=[](const TArray<double>& Values) {return Values[FMath::Min(Values.Num()-1,FMath::FloorToInt(Values.Num()*.99))];};
        double Sum=0; for(double Value:ProbeFrames) Sum+=Value;
        const double P99=Percentile(ProbeFrames),PatchP99=Percentile(ProbePatchTimes);
        UE_LOG(LogTemp,Display,TEXT("TCE_SPIKE_RESULT frames=%d mean_ms=%.3f p99_ms=%.3f patch_p99_ms=%.3f foliage=%d area_km2=%.3f collision=ok restored=ok"),ProbeFrames.Num(),Sum/ProbeFrames.Num(),P99,PatchP99,Grass->GetInstanceCount(),double(MapWidth)*MapHeight*MapCell*MapCell/1000000.0);
        ProbePhase=3;
        if(P99>16.667 || PatchP99>16.667) {Fail(TEXT("60 fps/edit budget not met"));return;}
        UE_LOG(LogTemp,Display,TEXT("TCE_SPIKE_OK"));
        GetWorld()->GetFirstPlayerController()->ConsoleCommand(TEXT("quit"));
    }
}
