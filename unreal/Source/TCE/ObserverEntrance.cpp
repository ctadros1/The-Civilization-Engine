#include "ObserverMode.h"
#include "Camera/CameraComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Engine/World.h"
#include "GameFramework/PlayerController.h"

void AObserverScene::RefreshSiteLink() {
    RelatedSite=0;
    const auto* Current=SiteViews.Find(InspectedSite);
    if(!Current || !Current->Firm) return;
    // Cycle in permanent id order even if the kernel changes delivery order.
    uint64 First=0;
    for(const auto& Pair:SiteViews) {
        if(Pair.Key==InspectedSite || Pair.Value.Firm!=Current->Firm) continue;
        if(!First || Pair.Key<First) First=Pair.Key;
        if(Pair.Key>InspectedSite && (!RelatedSite || Pair.Key<RelatedSite)) RelatedSite=Pair.Key;
    }
    if(!RelatedSite) RelatedSite=First;
}

void AObserverScene::InspectSite(uint64 Requested) {
    if(InspectedSite && !Requested) { InspectedSite=RelatedSite=0; return; }
    uint64 Choice=Requested?Requested:EntranceId;
    if(!Choice) {
        double Best=FMath::Square(4000.);
        for(const auto& Pair:SiteViews) {
            const double D=FVector2D::DistSquared(Pair.Value.Centre,FVector2D(Focus));
            if(D<Best || (D==Best && Pair.Key<Choice)) { Best=D; Choice=Pair.Key; }
        }
    }
    const auto* Site=SiteViews.Find(Choice);
    if(!Site) { SiteNoticeUntil=FPlatformTime::Seconds()+3.; return; }
    FollowId=EntranceId=PendingWorkView=0;
    SiteNoticeUntil=EntranceNoticeUntil=BuilderMessageUntil=0.;
    InspectedSite=Choice;
    RefreshSiteLink();
    Focus=FVector(Site->Centre,0.);
    Zoom=FMath::Clamp(145.f*Site->Span,600.f,1800.f);
}

FString AObserverScene::SiteSummary() const {
    const auto* Site=SiteViews.Find(InspectedSite);
    if(!Site) return TEXT("");
    FString Line=FString::Printf(TEXT("%s %llu  |  %s  |  %.1f m²"),*Site->Program,InspectedSite,
        *Site->Condition,Site->Area);
    if(Site->Places) Line+=FString::Printf(TEXT("  |  %u %swork %s"),Site->Places,
        Site->Roofed?TEXT(""):TEXT("planned "),Site->Places==1?TEXT("place"):TEXT("places"));
    if(Site->Firm) Line+=FString::Printf(TEXT("  |  %s (#%llu)"),*Site->FirmName,Site->Firm);
    if(const auto* Other=SiteViews.Find(RelatedSite))
        Line+=FString::Printf(TEXT("  |  G to see site %llu (%s)"),RelatedSite,*Other->Condition);
    return Line;
}

void AObserverScene::ToggleEntrance(uint64 Requested) {
    if(EntranceId && !Requested) { EntranceId=0; return; }
    uint64 Choice=Requested?Requested:InspectedSite;
    if(!Choice) {
        double Best=FMath::Square(4000.);
        for(const auto& Pair:Entrances) {
            const double D=FVector2D::DistSquared(Pair.Value.Door,FVector2D(Focus));
            if(D<Best || (D==Best && Pair.Key<Choice)) { Best=D; Choice=Pair.Key; }
        }
    }
    if(!Choice || !Entrances.Contains(Choice)) {
        EntranceNoticeUntil=FPlatformTime::Seconds()+3.;
        return;
    }
    FollowId=0;
    EntranceId=Choice;
    ThresholdView=false;
    EntranceDirty=true;
    EntranceTurn=0;
    EntranceDistance=550;
    EntranceNoticeUntil=0;
}

void AObserverScene::ToggleThreshold() {
    if(!EntranceId) return;
    ThresholdView=!ThresholdView;
    ThresholdTurn=ThresholdPitch=0.;
}

// Horizontal distance to first contact, even if the eye is beyond the obstacle.
double AObserverScene::FViewObstacle::Limit(FVector2D Origin,FVector2D Out,double Length,double Pad) const {
    const FVector2D D=Centre-Origin;
    const FVector2D Radius=Half+FVector2D(Pad,Pad);
    if(D.SizeSquared()>FMath::Square(Length+Radius.Size())) return Length;
    double NearT=0.,FarT=Length;
    if(Round) {
        const double Cross=D^Out;
        if(FMath::Abs(Cross)>=Radius.X) return Length;
        const double Chord=FMath::Sqrt(Radius.X*Radius.X-Cross*Cross);
        NearT=(D|Out)-Chord;
        FarT=(D|Out)+Chord;
    } else {
        auto Slab=[&](double CentreOffset,double Direction,double Extent) {
            if(FMath::Abs(Direction)<1.e-6) return FMath::Abs(CentreOffset)<=Extent;
            const double A=(CentreOffset-Extent)/Direction,B=(CentreOffset+Extent)/Direction;
            NearT=FMath::Max(NearT,FMath::Min(A,B));
            FarT=FMath::Min(FarT,FMath::Max(A,B));
            return NearT<=FarT;
        };
        if(!Slab(D|Along,Out|Along,Radius.X) || !Slab(D^Along,Out^Along,Radius.Y)) return Length;
    }
    return FarT>0.?FMath::Min(Length,NearT):Length;
}

double AObserverScene::AvailableSetback(const FEntrance& Entrance,FVector2D Out) const {
    double Distance=EntranceDistance;
    for(const auto& Pair:Entrances) {
        if(Pair.Key==EntranceId) continue;
        const auto& E=Pair.Value;
        const FViewObstacle Other{E.Centre,E.Along,E.Extent,E.Round,false};
        Distance=Other.Limit(Entrance.Door,Out,Distance,35.);
    }
    return Distance;
}

bool AObserverScene::FEntrance::ThroughDoor(FVector2D Target,FVector2D Ray) const {
    if(!Round || Left==MAX_dbl || Right==MAX_dbl) return false;
    const FVector2D Out=(Door-Centre).GetSafeNormal();
    const double Depth=Ray|Out;
    if(Depth<=0.) return false;
    const FVector2D Delta=Target-Door;
    const double T=-(Delta|Out)/Depth;
    if(T>1.) return false;
    // Test the post centres' plane with room for the face on each side.
    const double Across=(Delta+Ray*T)^Out;
    return Across>12.-Left && Across<Right-12.;
}

double AObserverScene::FYardWalk::CameraTurn(double Now,double Bearing) const {
    const auto& W=Move.Walk;
    // Use the wait and initial pivot to face the door before the
    // resident reaches it. Align over the same path in the look-ahead.
    const double PivotEnd=W.Seen+W.Duration*W.TurnShare;
    const double DoorTime=PivotEnd+(W.Length()-DoorDistance)/1.34;
    const double Span=W.Outbound?FMath::Clamp(DoorTime-ClockStart-.35,1.8,4.):
        FMath::Max(1.8,FMath::Abs(Bearing)/49.);
    const double Align=FMath::SmoothStep(0.,Span,Now-(W.Outbound?ClockStart:W.Seen));
    const double Phase=FMath::SmoothStep(.5,DoorDistance-2.,W.Progress(Now)*W.Length());
    if(W.Outbound) {
        const double Remaining=W.Length()*(1.-W.Progress(Now));
        return Bearing*Align-Arc*(1.-FMath::SmoothStep(.5,DoorDistance-2.,Remaining));
    }
    return Bearing*Align+Arc*Phase;
}

// Cache only the current subject's short crossing. Scan the rendered pools once,
// excluding roots rejected for paths, clearing or the woodland instance budget.
void AObserverScene::PlanYardView(const FYardWalk& Return) {
    auto& Track=FollowView;
    const auto& W=Return.Move.Walk;
    const FVector2D Start=W.From*100.;
    const double Radius=W.Length()*100.+Zoom;
    Track.Nearby.Reset();
    for(const auto& Pair:Entrances) {
        const auto& E=Pair.Value;
        if(Pair.Key!=W.Building && FVector2D::DistSquared(Start,E.Centre)<FMath::Square(Radius+E.Extent.Size()))
            Track.Nearby.Add(FViewObstacle{E.Centre,E.Along,E.Extent,E.Round,false});
    }
    GatherStems(Start,Radius,Track.Nearby);
    FitYardView(Return);
}

void AObserverScene::GatherStems(FVector2D Start,double Radius,TArray<FViewObstacle>& Out) const {
    auto Pools=WoodlandPools();
    Pools.Append({StandingStems.Get(),LeafyStems.Get()});
    for(auto* Pool:Pools) {
        if(!Pool || !Pool->GetStaticMesh()) continue;
        const FVector Bounds=Pool->GetStaticMesh()->GetBoundingBox().GetExtent();
        for(int32 I=0;I<Pool->GetInstanceCount();++I) {
            FTransform Instance;
            if(!Pool->GetInstanceTransform(I,Instance,true)) continue;
            const FVector2D At(Instance.GetLocation());
            const FVector Size=Bounds*Instance.GetScale3D().GetAbs();
            const double Spread=FMath::Max(Size.X,Size.Y);
            if(Size.Z<55. || FVector2D::DistSquared(Start,At)>FMath::Square(Radius+Spread)) continue;
            // Trunk envelopes at person height from the prepared meshes in cm.
            // The wider crown is a framing preference. A route can run below it.
            const double Stem=Pool==StandingStems.Get()?5.:
                (Pool==LeafyStems.Get() || Pool==BroadleafTrees.Get())?19.:24.;
            const double Trunk=Stem*FMath::Max(FMath::Abs(Instance.GetScale3D().X),FMath::Abs(Instance.GetScale3D().Y));
            Out.Add(FViewObstacle{At,FVector2D(1.,0.),FVector2D(Spread,Spread),true,true,Trunk});
        }
    }
}

void AObserverScene::FitYardView(const FYardWalk& Return) {
    auto& Track=FollowView;
    const auto& W=Return.Move.Walk;
    // The same bounded work clock drives the walker, orbit and look-ahead.
    // Limit the rate of extension in both directions to ease in before a
    // tangent clips an eave, and come back out without a single-frame jump.
    const double Start=W.Outbound?Return.ClockStart:W.Seen;
    const double Duration=W.Seen+W.Duration-Start;
    const int32 Count=FMath::CeilToInt(Duration*12.);
    const double Step=Duration/Count;
    Track.Reach.SetNum(Count+1);
    for(int32 I=0;I<=Count;++I) {
        const double Now=Start+I*Step;
        const FVector2D At=W.Point(W.Progress(Now))*100.;
        const double Angle=Yaw+45.+Return.CameraTurn(Now,Track.ReturnYaw);
        const FVector2D Out=FVector2D(-1.,0.).GetRotated(Angle);
        double Reach=Zoom;
        for(const auto& Obstacle:Track.Nearby) {
            double Limit=Obstacle.Limit(At,Out,Reach,45.);
            if(W.Outbound && Obstacle.Tree && Limit<320.) {
                // Within a canopy, allow the boom under foliage without
                // running a sight line through the stem.
                const double Hard=Obstacle.Limit(At,Out,Reach,Obstacle.Trunk+45.-Obstacle.Half.X);
                Limit=FMath::Min(Hard,FMath::Max(Limit,320.));
            }
            Reach=FMath::Min(Reach,FMath::Max(70.,Limit));
        }
        Track.Reach[I]=I?FMath::Min(Reach,Track.Reach[I-1]+140.*Step):Reach;
    }
    for(int32 I=Count-1;I>=0;--I)
        Track.Reach[I]=FMath::Min(Track.Reach[I],Track.Reach[I+1]+140.*Step);
}

int32 AObserverScene::CheckSections(const FEntrance& Entry,const FRoofMember& Rim) const {
    const int32 N=CutawayWedges->GetInstanceCount();
    int32 Errors=0;
    uint32 Seen=0;
    for(int32 I=0;I<N;++I) {
        FTransform Slice;
        const auto& ThatchData=CutawayWedges->PerInstanceSMCustomData;
        const int32 K=I*CutawayWedges->NumCustomDataFloats;
        if(!CutawayWedges->GetInstanceTransform(I,Slice) || !ThatchData.IsValidIndex(K+5)) {
            ++Errors;
            continue;
        }
        const double Turn=Slice.Rotator().Yaw/360.+ThatchData[K+3];
        const FVector Axis=Slice.GetRotation().RotateVector(FRotator(0.,-11.25,0.).Vector());
        const FVector2D Out=(Entry.Door-Entry.Centre).GetSafeNormal();
        const int32 Sector=(16+FMath::RoundToInt(FMath::Atan2(Out^FVector2D(Axis),Out|FVector2D(Axis))*8./PI))%16;
        Errors+=!Sector || (Seen&(1u<<Sector)) ||
            !Slice.GetLocation().Equals(Rim.Built.GetLocation(),.05) ||
            !Slice.GetScale3D().Equals(Rim.Built.GetScale3D(),.001) ||
            FMath::Abs(Turn-FMath::RoundToDouble(Turn))>.00001;
        Seen|=1u<<Sector;
        for(int32 J:{0,1,2,4,5}) Errors+=ThatchData[K+J]!=
            Rim.Pool->PerInstanceSMCustomData[Rim.Slot*Rim.Pool->NumCustomDataFloats+J];
    }
    return Errors;
}

// Ease into sustained turns without chasing each small head movement.
// Keep manual orbit relative to the resident.
bool AObserverScene::FramePortrait(bool Inspect,int32 CaptureIndex) {
    const int32 Slot=RigHistory.Owners.IndexOfByKey(FollowId);
    FTransform Head;
    if(Slot==INDEX_NONE || !ResidentFaces->GetInstanceTransform(Slot,Head,true)) return false;
    const FVector Forward=Head.GetUnitAxis(EAxis::X);
    const double Heading=Forward.Rotation().Yaw;
    const double Dt=FMath::Clamp(WalkNow-PortraitTime,0.,.1);
    PortraitTime=WalkNow;
    if(PortraitTarget!=FollowId) {
        PortraitTarget=FollowId;
        PortraitClearTime=-1.;
        PortraitCarry=0.;
        BendSamples=BendPeers=BendTouches=BendOpposed=0;
        PassingSamples=PassingErrors=PassingReturns=0;
        PassingPeak=0.;
        BendGap=BendOpposedGap=MAX_dbl;
        BendTrip=0;
        BendStep=BendArc=BendLead=BendDrift=0.;
        MealTouches=MealReleases=0;
        BitePosture=RestPosture=FVector::ZeroVector;
        MealError=MealLipError=0.;
        MealWristSamples=0;
        MealWristInset=MAX_dbl;
        BiteOpen=BiteThumb=1.f;
        RestThumb=0.f;
        RestOpen=MealLook=0.f;
        BiteGaze=ReturnGaze=0.f;
        BiteConvergence=ReturnConvergence=0.f;
        MealReturns=0;
        AwaitingReturn=false;
        PortraitYaw=Heading;
        PortraitAvoid=0.;
    } else if(Forward.SizeSquared2D()>.12) {
        const double Change=FMath::UnwindDegrees(Heading-PortraitYaw);
        const double Drift=Change-FMath::Clamp(Change,-4.,4.);
        PortraitYaw=FMath::UnwindDegrees(PortraitYaw+Dt*FMath::Clamp(Drift*5.,-155.,155.));
    }
    const double Stature=Head.GetScale3D().Z;
    // Ease out to show both hands when the followed resident picks up
    // a load. Keep the head in frame, even if a nearby wall limits range.
    const double Loaded=Carried.FindRef(FollowId).Kg>.01f?1.:0.;
    PortraitCarry=FMath::FInterpConstantTo(PortraitCarry,Loaded,Dt,2.);
    const double Widen=FMath::SmoothStep(0.,1.,PortraitCarry);
    const FVector Point=Head.GetLocation()-FVector::UpVector*(6.+27.*Widen)*Stature;
    if(DemoStarted>0.) {
        const auto* Diner=People.FindByPredicate([this](const FWalker& W){return W.Id==FollowId;});
        FTransform Hand,Shirt,Sleeve;
        const auto& Curls=LeftHands->PerInstanceSMCustomData;
        const auto& FaceData=ResidentFaces->PerInstanceSMCustomData;
        const int32 Entry=PortraitStride*Slot, PalmBase=HandStride*Slot;
        const auto WalkAim=Diner?RouteLook(*Diner,CrowdPoseMinute):TOptional<FVector>{};
        if(WalkAim.IsSet() &&
           Tunics->GetInstanceTransform(Slot,Shirt,true)) {
            const double ShirtHeading=Shirt.Rotator().Yaw;
            const double DtMinutes=CrowdPoseMinute-BendMinute;
            if(Diner->Trip==BendTrip && DtMinutes>0. && DtMinutes<.012) {
                const double Delta=FMath::Abs(FMath::FindDeltaAngleDegrees(BendYaw,ShirtHeading));
                BendStep=FMath::Max(BendStep,Delta);
                BendArc+=Delta;
                ++BendSamples;
            }
            BendLead=FMath::Max(BendLead,FMath::Abs(FMath::FindDeltaAngleDegrees(ShirtHeading,Heading)));
            const auto Expected=WalkerPosition(*Diner,CrowdPoseMinute)*100.;
            BendDrift=FMath::Max(BendDrift,FVector2D::Distance(FVector2D(Shirt.GetLocation()),Expected));
            // A blocked camera need not mean the residents intersect.
            // Read both hips from the actual detailed garments.
            for(int32 I=0;I<RigHistory.Owners.Num();++I) {
                if(I==Slot || !LastWalkers.Contains(RigHistory.Owners[I])) continue;
                FTransform Peer;
                if(!Tunics->GetInstanceTransform(I,Peer,true)) continue;
                const double Gap=FVector::Distance(Shirt.GetLocation(),Peer.GetLocation());
                if(Gap>175.) continue;
                ++BendPeers;
                if(Gap<40.) ++BendTouches;
                BendGap=FMath::Min(BendGap,Gap);
                if(Shirt.GetUnitAxis(EAxis::X).Dot(Peer.GetUnitAxis(EAxis::X))<-.8) {
                    ++BendOpposed;
                    BendOpposedGap=FMath::Min(BendOpposedGap,Gap);
                }
            }
            // Verify the submitted pupils against the other submitted
            // head, including the turn back to the path after the pass.
            const auto Glance=PassingLook(Slot);
            if(Glance.Weight>.97 && DtMinutes>0. && FaceData.IsValidIndex(Entry+6)) {
                FTransform OtherHead;
                if(!ResidentFaces->GetInstanceTransform(Glance.Peer,OtherHead,true)) ++PassingErrors;
                else {
                    const auto Eye=FVector(9.,0.,-.2);
                    const FVector Offset=Head.InverseTransformVectorNoScale(
                        OtherHead.TransformPosition(Eye)-Head.TransformPosition(Eye));
                    const double Horizontal=FaceData[Entry+5],Vertical=FaceData[Entry+6];
                    if(Offset.X<35. || Offset.X>565. ||
                       FMath::Abs(Horizontal-FMath::Clamp(.76*Offset.Y/Offset.X,-.28,.28))>.019 ||
                       FMath::Abs(Vertical-FMath::Clamp(.52*Offset.Z/Offset.X,-.22,.13))>.014)
                        ++PassingErrors;
                    ++PassingSamples;
                    PassingPeak=FMath::Max(PassingPeak,FMath::Abs(Horizontal));
                    PassingReturns=0;
                    if(CaptureIndex!=INDEX_NONE)
                        UE_LOG(LogTemp,Display,TEXT("TCE_GLANCE frame=%d other=%llu forward=%.2f lateral=%.4f vertical=%.4f"),
                            CaptureIndex,RigHistory.Owners[Glance.Peer],Offset.X,Horizontal,Vertical);
                }
            }
            if(PassingSamples && !Glance.Weight && DtMinutes>0. &&
               FaceData.IsValidIndex(Entry+6) && FaceData[Entry+6]<-.04f) {
                const FVector PathPoint=Head.InverseTransformPositionNoScale(WalkAim.GetValue())/Stature;
                const double Depth=FMath::Max(68.,PathPoint.X);
                const double Weight=FMath::SmoothStep(68.,275.,PathPoint.X);
                if(FMath::Abs(FaceData[Entry+6]-Weight*FMath::Clamp(.52*PathPoint.Z/Depth,-.22,.13))>.001 ||
                   FMath::Abs(FaceData[Entry+5]-Weight*FMath::Clamp(.76*PathPoint.Y/Depth,-.28,.28))>.001)
                    ++PassingErrors;
                ++PassingReturns;
            }
            BendTrip=Diner->Trip;
            BendMinute=CrowdPoseMinute;
            BendYaw=ShirtHeading;
        } else BendTrip=0;
        if(Inspect && BendSamples)
            UE_LOG(LogTemp,Display,TEXT("TCE_PASSING_LOOK id=%llu samples=%d peak_cm=%.4f returns=%d errors=%d"),
                FollowId,PassingSamples,PassingPeak,PassingReturns,PassingErrors);
        if(Inspect && BendSamples)
            UE_LOG(LogTemp,Display,TEXT("TCE_ROUTE_SPACE id=%llu pairs=%d within40=%d gap_cm=%.2f opposed=%d opposed_cm=%.2f"),
                FollowId,BendPeers,BendTouches,BendPeers?BendGap:-1.,BendOpposed,BendOpposed?BendOpposedGap:-1.);
        if(Inspect && BendSamples)
            UE_LOG(LogTemp,Display,TEXT("TCE_ROUTE_TURN id=%llu samples=%d arc_deg=%.2f max_step_deg=%.2f lead_deg=%.2f drift_cm=%.4f"),
                FollowId,BendSamples,BendArc,BendStep,BendLead,BendDrift);
        if(Diner && !Diner->Asleep && Diner->Action==uint8(tce::wire::PersonAction::Eating) &&
           Diner->Rise>=1. && Diner->WalkLeg==INDEX_NONE && Curls.IsValidIndex(PalmBase+1) && FaceData.IsValidIndex(Entry+10) &&
           LeftHands->GetInstanceTransform(Slot,Hand,true) && Tunics->GetInstanceTransform(Slot,Shirt,true) &&
           Clothing->GetInstanceTransform(Slot*2,Sleeve,true)) {
            // Read back the left shoulder and head in shirt space.
            // Cancel world travel, body orientation and stature.
            const FVector Shoulder=Shirt.InverseTransformPosition(Sleeve.GetLocation());
            const FVector Skull=Shirt.InverseTransformPosition(Head.GetLocation());
            const FVector Posture(Shoulder.X,Shoulder.Z,Skull.X);
            const FVector Mouth=Head.TransformPosition(FVector(10.8,0.,-6.12));
            const FVector Pad=Hand.TransformPosition(FVector(5.2783,1.08,8.7712));
            // Sample the whole rear rim throughout the reach. The palm
            // pivot alone cannot detect a flat cap jutting through skin.
            FTransform Arm;
            if(Curls.IsValidIndex(PalmBase+3) && LowerLimbs->GetInstanceTransform(4*Slot+1,Arm,true)) {
                for(int32 J=0;J<10;++J) {
                    const double A=2.*UE_PI*J/10.;
                    const FVector Rim(1.6*FMath::Cos(A)+Curls[PalmBase+2],
                                      1.9*FMath::Sin(A)+Curls[PalmBase+3],-6.8);
                    const FVector Local=Arm.InverseTransformPosition(Hand.TransformPosition(Rim));
                    // Use the inscribed circle of the 14-sided lower arm.
                    const double Radius=FMath::Lerp(36.,29.,(Local.Z-19.)/18.);
                    const double Inset=(Radius*FMath::Cos(UE_PI/14.)-Local.Size2D())*Arm.GetScale3D().X/Stature;
                    MealWristInset=FMath::Min(MealWristInset,Local.Z>=19. && Local.Z<=37.?Inset:-1.);
                }
                ++MealWristSamples;
            } else MealWristInset=-1.;
            const double Gap=FVector::Distance(Pad,Mouth)/Stature;
            if(FMath::Abs(Curls[PalmBase]-.68f)<1.e-5f) {
                ++MealTouches;
                BitePosture+=Posture;
                AwaitingReturn=true;
                BiteGaze=FMath::Max(BiteGaze,FMath::Abs(FaceData[Entry+6]));
                BiteConvergence=FMath::Max(BiteConvergence,FaceData[Entry+10]);
                BiteThumb=FMath::Min(BiteThumb,Curls[PalmBase+1]);
                BiteOpen=FMath::Min(BiteOpen,FaceData[Entry+7]);
                MealError=FMath::Max(MealError,Gap);
                const FVector Tip=Hand.TransformPosition(FVector(5.27693,1.37389,8.74637));
                const FVector Lip=Head.TransformPosition(FVector(FWalker::UpperLipX(FaceData[Entry]),0.,-5.9));
                const FVector Offset=Head.GetRotation().UnrotateVector(Tip-Lip)/Stature;
                MealLipError=FMath::Max(MealLipError,(Offset-FVector(.18,0.,0.)).Size());
            } else if(Curls[PalmBase]<.34f && Gap>23.) {
                ++MealReleases;
                RestPosture+=Posture;
                if(AwaitingReturn) {
                    ++MealReturns;
                    ReturnGaze=FMath::Min(ReturnGaze,FaceData[Entry+6]);
                    ReturnConvergence=FMath::Max(ReturnConvergence,FaceData[Entry+10]);
                    AwaitingReturn=false;
                }
                RestThumb=FMath::Max(RestThumb,Curls[PalmBase+1]);
                RestOpen=FMath::Max(RestOpen,FaceData[Entry+7]);
                MealLook=FMath::Min(MealLook,FaceData[Entry+6]);
            }
        }
        if(Inspect && MealTouches && MealReleases) {
            const FVector Delta=BitePosture/double(MealTouches)-RestPosture/double(MealReleases);
            UE_LOG(LogTemp,Display,TEXT("TCE_MEAL_WRIST id=%llu samples=%d inset_cm=%.4f"),
                FollowId,MealWristSamples,MealWristInset);
            UE_LOG(LogTemp,Display,TEXT("TCE_MEAL_LIP id=%llu error_cm=%.4f"),FollowId,MealLipError);
            UE_LOG(LogTemp,Display,TEXT("TCE_MEAL_POSE id=%llu reach_cm=%.3f lift_cm=%.3f nod_cm=%.3f"),
                FollowId,Delta.X,Delta.Y,Delta.Z);
        }
        if(Inspect) UE_LOG(LogTemp,Display,TEXT("TCE_MEAL_GAZE id=%llu returns=%d contact_z=%.4f return_z=%.4f"),
            FollowId,MealReturns,BiteGaze,ReturnGaze);
        if(Inspect) UE_LOG(LogTemp,Display,TEXT("TCE_MEAL_FOCUS id=%llu contact_cm=%.4f return_cm=%.4f"),
            FollowId,BiteConvergence,ReturnConvergence);
        if(Inspect) UE_LOG(LogTemp,Display,TEXT("TCE_MEAL id=%llu contacts=%d lowered=%d gap_cm=%.3f open=%.3f rest=%.3f gaze_z=%.3f thumb=%.3f relaxed=%.3f"),
            FollowId,MealTouches,MealReleases,MealError,BiteOpen,RestOpen,MealLook,BiteThumb,RestThumb);
    }
    const FVector2D Start(Point);
    const double Goal=(PortraitDistance+44.*Widen)*Stature;
    TArray<FViewObstacle,TInlineAllocator<32>> PortraitWalls;
    for(const auto& Span:WallBases) {
        const FVector2D Centre=(Span.A+Span.B)*50.;
        const FVector2D Delta=(Span.B-Span.A)*100.;
        const double Depth=Span.HalfDepth*100.;
        if((Centre-Start).SizeSquared()>FMath::Square(Goal+Depth+24.+.5*Delta.Size())) continue;
        PortraitWalls.Add(FViewObstacle{Centre,Delta.GetSafeNormal(),FVector2D(Delta.Size()*.5,Depth),false,false});
    }
    // The base of a wall cannot bound an overhanging roof, especially
    // on a shared scaffold. Test the fitted cone in local centimetres.
    // A partial roof only blocks installed sectors. Include the narrow
    // return on the underside and a margin for the temples.
    TArray<const FRoofMember*,TInlineAllocator<24>> Covers;
    for(int32 Index=0;Index<RoofFootprints.Num();++Index) {
        if(Index==OpenRoof || Index==DepartingRoof || Index==ApproachRoof) continue;
        const auto& Roof=RoofFootprints[Index];
        if(!Roof.Bounds.ExpandBy(Goal*.01+2.).IsInside(Start*.01)) continue;
        for(int32 J=Roof.First;J<Roof.End;++J) {
            const auto& Member=RoofMembers[J];
            if(Member.Pool==Roofs || Member.Pool==RoofWedges) Covers.Add(&Member);
        }
    }
    auto Screened=[&](const FVector& Lens,double MarginCm=13.) {
        const FVector Ray=Lens-Head.GetLocation();
        const int32 Steps=FMath::CeilToInt(Ray.Size()/5.);
        for(const auto* Cover:Covers) {
            const FVector Size=Cover->Built.GetScale3D();
            const FVector Origin=Cover->Built.InverseTransformPosition(Head.GetLocation());
            const FVector Step=Cover->Built.InverseTransformVector(Ray)/Steps;
            // In the source mesh the ridge is at +50, eave at -50.
            // For a ray sample on the outer slope z + 2r = 50.
            const double Pad=MarginCm/Size.Z+2.*MarginCm/Size.X;
            for(int32 J=1;J<=Steps;++J) {
                const FVector V=Origin+Step*J;
                if(V.Z< -53.-MarginCm/Size.Z || V.Z>51.+MarginCm/Size.Z) continue;
                const double Radius=V.Size2D();
                if(FMath::Abs(V.Z+2.*Radius-50.)>6.+Pad) continue;
                if(Cover->Pool==Roofs) return true;
                // A wedge spans -22.5 through 0 degrees in local XY.
                if(V.Y*Size.X<=MarginCm && (.38268343*V.X+.92387953*V.Y)*Size.X>=-MarginCm) return true;
            }
        }
        return false;
    };
    // Prefer the requested angle, then the nearest open shoulder.
    // Bias toward the previous side so a grazing view does not chatter.
    double Range=0.,Best=MAX_dbl,Choice=0.;
    FVector2D Out=FVector2D::ZeroVector;
    FVector Eye=FVector::ZeroVector;
    // Keep the ordinary view first. Under an eave the rising ray
    // can hit every sector while a lower lens still sees the face.
    // Move in only if necessary, preserving the framing below.
    auto FindLens=[&](double Minimum,double Lift,double Limit) {
        for(int32 I=0;I<=24;++I) {
            const double Bias=((I+1)/2)*(I%2?-15.:15.);
            const double Cost=FMath::Abs(Bias)+.47*FMath::Abs(FMath::UnwindDegrees(Bias-PortraitAvoid));
            if(Cost>=Best) continue;
            const FVector2D Dir(FRotator(0.,PortraitYaw+PortraitOrbit+Bias,0.).Vector());
            double Reach=FMath::Min(Goal,Limit);
            for(const auto& Wall:PortraitWalls) Reach=Wall.Limit(Start,Dir,Reach,11.);
            if(Reach<Minimum*Stature) continue;
            const FVector Candidate=Point+FVector(Dir*Reach,Lift*Reach);
            if(Candidate.Z<DisplayedGround(Candidate.X*.01,Candidate.Y*.01)*100.+18.) continue;
            const double Score=Cost+42.*(1.-Reach/Goal);
            if(Score>=Best || Screened(Candidate)) continue;
            Best=Score;
            Eye=Candidate;
            Out=Dir;
            Range=Reach;
            Choice=Bias;
            if(Best==0.) break;
        }
    };
    FindLens(114.,.075,Goal);
    const bool Tight=Range==0.;
    // When a moving head enters a clearance margin at a doorway,
    // briefly keep the last safe lens and turn it toward the head.
    // Test the actual sightline again. Never renew a hold from a hold.
    bool Holding=false;
    if(Tight && !Inspect && WalkNow-PortraitClearTime<=.16 &&
       FVector::DistSquared(Point,PortraitClearAim)<=FMath::Square(48.*Stature)) {
        const FVector2D Delta=FVector2D(PortraitClearEye)-Start;
        const double Distance=Delta.Size();
        const FVector2D Dir=Delta.GetSafeNormal();
        bool Clear=Distance>=68.*Stature && Distance<=Goal+48.*Stature;
        for(const auto& Wall:PortraitWalls) {
            if(Wall.Limit(Start,Dir,Distance,0.)<Distance) Clear=false;
        }
        if(Clear && !Screened(PortraitClearEye,0.)) {
            Holding=true;
            Eye=PortraitClearEye;
            Out=Dir;
            Range=Distance;
            Choice=FMath::UnwindDegrees(FMath::RadiansToDegrees(FMath::Atan2(Dir.Y,Dir.X))-PortraitYaw-PortraitOrbit);
        }
    }
    if(Range==0.) FindLens(86.,-.13,114.*Stature);
    if(Range==0.) FindLens(68.,-.24,86.*Stature);
    if(Tight && DemoStarted>0.) {
        UE_LOG(LogTemp,Display,TEXT("TCE_PORTRAIT_CLEARANCE id=%llu capture=%d walls=%d covers=%d range=%.2f held=%d dt=%.4f step_cm=%.2f"),
            FollowId,CaptureIndex,PortraitWalls.Num(),Covers.Num(),Range,int32(Holding),
            WalkNow-PortraitClearTime,FVector::Distance(Point,PortraitClearAim));
    }
    if(Range==0.) return false;
    if(!Holding) {
        PortraitClearEye=Eye;
        PortraitClearAim=Point;
        PortraitClearTime=WalkNow;
        PortraitAvoid=Choice;
    }
    double Angle=43.+Widen*FMath::Clamp(31.+(195.-Range/Stature)*.21,20.,49.);
    // Preserve face size when the lens moves closer under a roof.
    const double Framing=Tight?FMath::Min(Goal,151.*Stature):114.*Stature;
    if(Range<Framing) {
        const double Extent=Framing*FMath::Tan(FMath::DegreesToRadians(.5*Angle));
        Angle=FMath::RadiansToDegrees(2.*FMath::Atan(Extent/Range));
    }
    Camera->SetFieldOfView(float(Angle));
    Camera->SetWorldLocationAndRotation(Eye,(Point-Eye).Rotation());
    // The camera can pull back for a load after the sampled portrait.
    // Associate framing with its requested screenshot, not the final tick.
    if(CaptureIndex!=INDEX_NONE) {
        UE_LOG(LogTemp,Display,TEXT("TCE_PORTRAIT_VIEW frame=%d id=%llu distance_cm=%.2f facing=%.3f fov=%.2f avoid=%.1f"),
            CaptureIndex,FollowId,Range,Forward|FVector(Out,0.),Angle,Choice);
        const int32 Base=Slot*PortraitStride;
        const auto& Samples=ResidentFaces->PerInstanceSMCustomData;
        if(Samples.IsValidIndex(Base+PortraitStride-1)) {
            UE_LOG(LogTemp,Display,TEXT("TCE_FACE_MOTION frame=%d id=%llu lid=%.5f previous=%.5f jaw=%.5f previous_jaw=%.5f"),
                CaptureIndex,FollowId,Samples[Base+3],Samples[Base+11],Samples[Base+7],Samples[Base+14]);
        }
    }
    if(Inspect) {
        const FVector Local=Camera->GetComponentTransform().InverseTransformPosition(Head.GetLocation());
        const double Margin=Local.X*FMath::Tan(FMath::DegreesToRadians(.5*Angle))/Camera->AspectRatio;
        const bool Framed=Local.X>0. && FMath::Abs(Local.Y)<.2 &&
            FMath::Abs(Local.Z)+14.*Stature<Margin && PortraitTarget==FollowId &&
            !Screened(Camera->GetComponentLocation());
        UE_LOG(LogTemp,Display,TEXT("TCE_CLOSE_FACE_%s id=%llu slot=%d distance_cm=%.2f height_cm=%.2f facing=%.3f avoid=%.1f covers=%d"),
            Framed?TEXT("OK"):TEXT("FAILED"),FollowId,Slot,Range,2.*Margin,Forward|FVector(Out,0.),Choice,Covers.Num());
    }
    return true;
}

void AObserverScene::PlaceObserver(bool Inspect) {
    Camera->SetFieldOfView(ObserverFov);
    const auto* Entry=Entrances.Find(EntranceId);
    if(Entry) { FollowView={}; ReleaseDepartingRoof(); UpdateRoofSection(); }
    if(!Entry) {
        // Tilt down as the upper corners approach a finite map boundary.
        // Keep the selected point on the optical axis and preserve orbit yaw.
        const auto* Crossing=YardWalk(FollowId);
        const auto* Builder=Crossing?nullptr:WorkContacts.Find(FollowId);
        const double GoalClose=Builder && (Builder->Bay || Builder->Board!=INDEX_NONE || Builder->Wall!=INDEX_NONE ||
            Builder->Excavation!=INDEX_NONE)?
            FMath::Clamp((1200.-Zoom)/600.,0.,1.):0.;
        // Ease short, discrete pose changes (e.g. leaving the scaffold and
        // taking a place indoors). Rebase on the visible aim on a second step.
        auto& Track=FollowView;
        const bool Tracking=FollowId && Zoom<=1800. && Track.Id==FollowId &&
            Track.Yaw==Yaw && Track.Zoom==Zoom;
        const double Step=FVector::Distance(Track.Target,Focus);
        if(!Tracking || Step>2000.) {
            Track={};
            Track.Close=GoalClose;
        } else if(Step>70. || Track.GoalClose!=GoalClose) {
            Track.Shift=Track.Aim-Focus;
            Track.Start=WalkNow;
            Track.Span=FMath::Clamp(Track.Shift.Size()/950.,.42,1.1);
            Track.FromClose=Track.Close;
            Track.FromLift=Track.Lift;
            Track.FromPitch=Track.InteriorPitch;
            ++Track.Moves;
        }
        // A close follow can start on the far side of the roof. Fit
        // once per working direction. Never counter a manual orbit.
        if(Builder && Builder->Board!=INDEX_NONE && Builder->SectorScale.X>0. &&
           Zoom<=1200. && !PortraitView && !ManualOrbitId) {
            if(!Track.BoardAxis.Equals(Builder->Axis,.001)) {
                Track.BoardAxis=Builder->Axis;
                const double Inward=FMath::RadiansToDegrees(FMath::Atan2(Builder->Axis.Y,Builder->Axis.X))-45.;
                const double Angle=FMath::FindDeltaAngleDegrees(Inward,double(Yaw));
                if(FMath::Abs(Angle)>89.) {
                    // Look over the outside shoulder so a second worker
                    // on the same board cannot stand between us and the hand.
                    Yaw=float(Inward+(Builder->Sweep>0.?32.:-32.));
                    ChooseInitialOrbit=false;
                }
            }
        } else Track.BoardAxis=FVector2D::ZeroVector;
        Track.Id=FollowId;
        Track.Zoom=Zoom;
        Track.Yaw=Yaw;
        Track.Target=Focus;
        Track.GoalClose=GoalClose;
        const double Remaining=Track.Span>0.?1.-FMath::SmoothStep(0.,Track.Span,WalkNow-Track.Start):0.;
        Track.Aim=Focus+Track.Shift*Remaining;
        Track.Close=FMath::Lerp(GoalClose,Track.FromClose,Remaining);
        // A building reply can replace every roof slot on the very frame
        // the resident moves. Carry only its stable ID across that boundary.
        const uint64 Inside=OpenRoof!=INDEX_NONE?RoofFootprints[OpenRoof].Building:0;
        if(Track.Inside && Inside!=Track.Inside && Step>70.) Track.Departed=Track.Inside;
        Track.Inside=Inside;
        if(Remaining<=0. || Track.Departed==Inside) Track.Departed=0;
        // Keep the covering off until the back of the head clears the lip.
        if(Crossing && Crossing->Move.Walk.Outbound && !Inside) {
            const auto& W=Crossing->Move.Walk;
            const auto* Site=SiteViews.Find(W.Building);
            const auto* Door=Entrances.Find(W.Building);
            if(Site && Door) {
                const bool Section=Zoom<=1800. && RoofMembers.IsValidIndex(Door->EaveMember) &&
                    RoofMembers[Door->EaveMember].Pool==Roofs;
                if(Crossing->DoorDistance-Crossing->FromStance()<=Door->ExitClearance()+(Section?SectionSpan:0.))
                    Track.Departed=W.Building;
            }
        }
        if(DepartingRoof!=INDEX_NONE && RoofFootprints[DepartingRoof].Building!=Track.Departed)
            ReleaseDepartingRoof();
        if(Track.Departed && DepartingRoof==INDEX_NONE) {
            DepartingRoof=RoofFootprints.IndexOfByPredicate([&](const FRoofFootprint& Roof) {
                return Roof.Building==Track.Departed;
            });
            if(DepartingRoof==INDEX_NONE) Track.Departed=0;
            else ShowRoof(DepartingRoof,false);
        }
        if(DepartingRoof!=INDEX_NONE) ++Track.Held;
        // Rise over wall plates on longer moves. Preserve the current height
        // when a second position arrives before the first move has finished.
        const double Arch=FMath::Clamp((Track.Shift.Size()-240.)*.34,0.,260.);
        Track.Lift=Remaining*(Track.FromLift+4.*Arch*(1.-Remaining));
        // Keep the upper body in view as the eye descends inside the room.
        const double Detail=InspectedSite && OpenRoof!=INDEX_NONE && SiteZoomLimit()<600.f?
            FMath::SmoothStep(0.,1.,(600.-Zoom)/425.):0.;
        FVector Aim=Track.Aim+FVector(0.,0.,Detail*103.);
        double Reach=MAX_dbl;
        double Close=Track.Close;
        double Standing=0.;
        double Departure=0.;
        // The roof still covers the room as a returning resident rounds
        // the back. Arc towards the actual doorway before the last step
        // under the eave. Keep the user's bearing outside the close view.
        if(const auto* R=Crossing; R && Tracking && Zoom<=1800.) {
            const double Along=R->Along();
            if(Track.ReturnStart!=R->Started) {
                Track.ReturnStart=R->Started;
                Track.LastTurn=0.;
                const double Inward=FMath::RadiansToDegrees(FMath::Atan2(-R->Out.Y,-R->Out.X))-45.+
                    (R->Move.Walk.Outbound?R->Arc:0.);
                Track.ReturnYaw=FMath::FindDeltaAngleDegrees(double(Yaw),Inward);
                // A manual orbit or new selection mid-walk takes precedence.
                if(Along>.1) Track.ReturnYaw=MAX_dbl;
                else PlanYardView(*R);
            }
            if(Track.ReturnYaw!=MAX_dbl) {
                const auto& W=R->Move.Walk;
                const double Start=W.Outbound?R->ClockStart:W.Seen;
                const double T=FMath::Clamp((R->Minute-Start)/(W.Seen+W.Duration-Start),0.,1.)*(Track.Reach.Num()-1);
                const int32 I=FMath::Min(FMath::FloorToInt(T),Track.Reach.Num()-2);
                const double Planned=FMath::Lerp(Track.Reach[I],Track.Reach[I+1],T-I);
                const double Release=FMath::SmoothStep(W.Seen+W.Duration,R->Move.End,R->Minute);
                Reach=FMath::Lerp(Planned,double(Zoom),Release);
                Standing=FMath::SmoothStep(0.,1.6,R->FromStance());
                if(W.Outbound) {
                    Departure=FMath::SmoothStep(0.,1.2,R->Minute-R->ClockStart);
                    // Start on the feet indoors, frame the torso through the
                    // door and meet the work pose at the end of the walk.
                    Aim.Z+=94.*Standing*Departure;
                }
                // Keep the eye near the platform through the fastest part of
                // the turn. Lengthening the boom here amplifies angular motion.
                const double AlignTime=FMath::Max(1.8,FMath::Abs(Track.ReturnYaw)/49.);
                Close=FMath::Max(Close,FMath::Clamp((1200.-Zoom)/600.,0.,1.)*
                    (W.Outbound?1.-FMath::SmoothStep(0.,3.,R->FromStance()):
                     1.-FMath::SmoothStep(.0,AlignTime+.8,R->Minute-W.Seen)));
                // Carry the actual boom length into the first frame of
                // work. Otherwise FromClose starts at the wide indoor view.
                if(W.Outbound) Track.Close=Close;
                const double Turn=R->CameraTurn(R->Minute,Track.ReturnYaw);
                Yaw+=float(Turn-Track.LastTurn);
                Track.Yaw=Yaw;
                Track.LastTurn=Turn;
            }
        }
        const FVector Offset=FRotator(0,Yaw,0).RotateVector(
            FVector(-Zoom*.7,-Zoom*.7,Zoom*(.8-.16*Close)))*(1.-.49*Close)+FVector::UpVector*Track.Lift;
        FRotator Orbit=(-Offset).Rotation();
        if(InspectedSite && Zoom<=1800.) Orbit.Pitch=-66.+Detail*40.;
        double Distance=Offset.Size();
        if(Offset.Size2D()>Reach) {
            // Trade horizontal setback for elevation and keep the torso in frame.
            const double Tight=1.-Reach/Offset.Size2D();
            // In a narrow lane lower the eye with the horizontal reach.
            // Aim above the belt to keep the face in the vertical field.
            const double TightLane=Standing*(1.-FMath::SmoothStep(90.,325.,Reach));
            const double BoomRise=FMath::Lerp(Offset.Z,280.,Tight);
            const double Rise=FMath::Lerp(FMath::Lerp(BoomRise,FMath::Min(BoomRise,Reach*1.94),TightLane),
                // Lower the eye as well as drawing it in between a roof
                // and a trunk. Keep the head in frame at the 70 cm stop.
                FMath::Max(FMath::Min(185.,Reach*1.85),Reach*Offset.Z/Offset.Size2D()),Departure);
            Aim.Z+=FMath::Max(100.*Tight*Standing,102.*TightLane)*(1.-Departure);
            Orbit.Pitch=-FMath::RadiansToDegrees(FMath::Atan2(Rise,Reach));
            Distance=FMath::Sqrt(Reach*Reach+Rise*Rise);
        }
        // Find where each sight line crosses the wall polygon. Keep the
        // resident and near lip of the hearth clear of the top of the posts.
        const bool InRoom=(Detail>0. || FittedHearth!=INDEX_NONE) && OpenRoof!=INDEX_NONE && !Builder;
        auto Clearance=[&](const FVector& Eye) {
            const auto& Roof=RoofFootprints[OpenRoof];
            const auto& Points=Roof.Outline;
            double Space=MAX_dbl;
            auto Trace=[&](const FVector& Target) {
                const FVector2D Ray=FVector2D(Eye-Target);
                FVector2D A=Points.Last()*100.-FVector2D(Target);
                for(const auto& Point:Points) {
                    const FVector2D B=Point*100.-FVector2D(Target);
                    const FVector2D Edge=B-A;
                    const double Cross=Ray^Edge;
                    if(FMath::Abs(Cross)>.001) {
                        const double T=(A^Edge)/Cross;
                        const double U=(A^Ray)/Cross;
                        if(T>0. && T<=1. && U>=0. && U<=1.)
                            Space=FMath::Min(Space,Target.Z+(Eye.Z-Target.Z)*T-Roof.WallTop);
                    }
                    A=B;
                }
            };
            if(Detail>0.) {
                Trace(Aim-FVector(0.,0.,45.));
                return Space;
            }
            if(Crossing && Crossing->Move.Walk.Outbound && Inside==Crossing->Move.Walk.Building) {
                // A following eye needs to see the person crossing the room.
                // Looking at the floor through a solid ring forces a vertical
                // orbit at the threshold even if both jambs are clear.
                const auto* Door=Entrances.Find(Inside);
                if(!Door || !Door->ThroughDoor(FVector2D(Focus),FVector2D(Eye-Focus)))
                    Trace(Focus+FVector(0.,0.,108.*Departure));
                return Space;
            }
            Trace(Focus);
            Trace(BedCentre);
            const double Radius=HearthProxy.GetScale3D().X*50.;
            for(int32 I=0;I<8;++I) {
                const double A=I*PI/4.;
                Trace(BedCentre+FVector(FMath::Cos(A)*Radius,FMath::Sin(A)*Radius,0));
            }
            return Space;
        };
        double Desired=0., Before=0.;
        if(InRoom) {
            auto Margin=[&](double Pitch) {
                return Clearance((Detail>0. || Departure>0.?Aim:Focus)-FRotator(Pitch,Orbit.Yaw,0).Vector()*Distance);
            };
            Before=Margin(Orbit.Pitch);
            if(Before<36.) {
                double Shallow=Orbit.Pitch, Steep=-78.;
                for(int32 I=0;I<9;++I) {
                    const double Mid=(Shallow+Steep)*.5;
                    if(Margin(Mid)<36.) Shallow=Mid; else Steep=Mid;
                }
                Desired=Steep-Orbit.Pitch;
            }
        }
        const double Correction=FMath::Lerp(Desired,Track.FromPitch,Remaining);
        if(Crossing && Crossing->Move.Walk.Outbound && Reach!=MAX_dbl) {
            // Avoid snapping down as the jambs clear. The walk clock also
            // freezes the view on pause and bounds the change after a hitch.
            const double Dt=FMath::Clamp(Crossing->Minute-Track.PitchTime,0.,.12);
            Track.PitchTime=Crossing->Minute;
            Track.InteriorPitch+=FMath::Clamp(Correction-Track.InteriorPitch,-26.*Dt,26.*Dt);
        } else Track.InteriorPitch=Correction;
        Orbit.Pitch=FMath::Max(-78.,Orbit.Pitch+Track.InteriorPitch);
        const FVector2D Limit(Width*Cell*100.,Height*Cell*100.);
        int32 W=0,H=0;
        if(auto* PC=GetWorld()->GetFirstPlayerController()) PC->GetViewportSize(W,H);
        const double TanY=FMath::Tan(FMath::DegreesToRadians(Camera->FieldOfView*.5))/Camera->AspectRatio;
        const double TanX=TanY*(W>0 && H>0?double(W)/H:Camera->AspectRatio);
        auto Fit=[&](double Pitch) {
            const FRotationMatrix Basis(FRotator(Pitch,Orbit.Yaw,0));
            const FVector Forward=Basis.GetUnitAxis(EAxis::X);
            const FVector Right=Basis.GetUnitAxis(EAxis::Y)*TanX;
            const FVector Up=Basis.GetUnitAxis(EAxis::Z)*TanY;
            double Fraction=1.;
            for(const double I:{-1.,1.}) for(const double J:{-1.,1.}) {
                const FVector Ray=Forward+Right*I+Up*J;
                if(Ray.Z>=0.) return 0.;
                // A little extra depth allows for falling ground near the edge.
                const FVector Delta=Distance*(Ray*((Forward.Z-.08)/Ray.Z)-Forward);
                for(int32 K=0;K<2;++K) if(FMath::Abs(Delta[K])>.01) {
                    const double Room=Delta[K]>0.?Limit[K]-Aim[K]:Aim[K];
                    Fraction=FMath::Min(Fraction,Room/FMath::Abs(Delta[K]));
                }
            }
            return Fraction;
        };
        double Pitch=Orbit.Pitch,Scale=1.;
        // Only on first framing, look into the map if the target is near an
        // edge. An explicit bearing or a subsequent turn always takes priority.
        if(ChooseInitialOrbit && !Heights.IsEmpty()) {
            ChooseInitialOrbit=false;
            if(Fit(Pitch)<1.) {
                const double RoomX=FMath::Min(Aim.X,Limit.X-Aim.X);
                const double RoomY=FMath::Min(Aim.Y,Limit.Y-Aim.Y);
                Orbit.Yaw=RoomX<RoomY?(Aim.X<Limit.X*.5?0.:180.):(Aim.Y<Limit.Y*.5?90.:-90.);
                Yaw=Orbit.Yaw-45.;
            }
        }
        if(!Heights.IsEmpty() && Fit(Pitch)<1.) {
            double Shallow=Pitch,Steep=-78.;
            if(Fit(Steep)>=1.) {
                for(int32 N=0;N<10;++N) {
                    const double Mid=.5*(Shallow+Steep);
                    if(Fit(Mid)<1.) Shallow=Mid; else Steep=Mid;
                }
            }
            Pitch=Steep;
            Scale=FMath::Clamp(Fit(Pitch),FMath::Min(1.,750./Distance),1.);
        }
        const FRotator View(Pitch,Orbit.Yaw,0.);
        const FVector PreviousEye=Camera->GetComponentLocation();
        Camera->SetWorldLocationAndRotation(Aim-View.Vector()*Distance*Scale,View);
        UpdateRoofSection();
        // Read the installed head after camera placement. The previous
        // crossing trace only began after the builder released the roof.
        if(ReturnTrace.PartialSite && ReturnTrace.Id==FollowId && WorkSiteRev==BuildingRev &&
           !Inside && (Builder || Crossing)) {
            auto& S=ReturnTrace;
            const int32 Slot=RigHistory.Owners.IndexOfByKey(FollowId);
            FTransform Head;
            if(Slot==INDEX_NONE || !ResidentFaces->GetInstanceTransform(Slot,Head,true)) S.Failed=true;
            else {
                const FVector Eye=Camera->GetComponentLocation();
                const FVector Face=Head.GetLocation();
                const FVector Local=View.UnrotateVector(Face-Eye);
                S.Missed+=Local.X<=0. || FMath::Abs(Local.Z)>=Local.X*TanY || FMath::Abs(Local.Y)>=Local.X*TanX;
                if(Builder && Builder->Board!=INDEX_NONE) {
                    // The ray to the head must stay outside the fitted
                    // circle of the working eave, even on a partial roof.
                    const auto* Site=WorkSites.Find(S.PartialSite);
                    if(!Site || !RoofMembers.IsValidIndex(Site->Panel)) S.Failed=true;
                    else {
                        const auto& Panel=RoofMembers[Site->Panel].Built;
                        const FVector2D D(Panel.GetLocation()-Face),Ray(Eye-Face);
                        const double T=FMath::Clamp((D|Ray)/FMath::Max(1.,Ray.SizeSquared()),0.,1.);
                        S.Screened+=(D-Ray*T).Size()<Panel.GetScale3D().X*50.;
                        ++S.WorkViews;
                    }
                }
                if(Crossing && !S.Views) S.Handoff=FVector::Distance(Eye,PreviousEye);
                if(S.WorkViews>1) S.PitchStep=FMath::Max(S.PitchStep,FMath::Abs(Pitch-S.LastPitch));
                S.LastPitch=Pitch;
                S.Steep=FMath::Max(S.Steep,-Pitch);
            }
        }
        if(ApproachTrace.Id && ApproachTrace.Id==FollowId && ApproachTrace.Inside &&
           WorkSiteRev==BuildingRev && ((Crossing && Crossing->Move.Walk.Outbound) ||
           (ApproachTrace.Presses>0 && ApproachTrace.Presses<=15))) {
            auto& S=ApproachTrace;
            const FVector Eye=Camera->GetComponentLocation();
            const FVector Local=View.UnrotateVector(S.Face-Eye);
            const double Y=FMath::Abs(Local.Z)/(FMath::Max(1.,Local.X)*TanY);
            S.FrameY=FMath::Max(S.FrameY,Y);
            S.Missed+=Local.X<=0. || Y>=1. || FMath::Abs(Local.Y)>=Local.X*TanX;
            S.Steep=FMath::Max(S.Steep,-Pitch);
            if(S.Views++) {
                S.PitchStep=FMath::Max(S.PitchStep,FMath::Abs(Pitch-S.LastPitch));
                S.EyeStep=FMath::Max(S.EyeStep,FVector::Distance(Eye,PreviousEye));
            }
            if(S.Presses==1) S.Handoff=FVector::Distance(Eye,PreviousEye);
            S.LastPitch=Pitch;
            // Test the actual face-to-camera segment against the uploaded
            // covering at the door, including the frames after restoration.
            const FVector2D Ray(Eye-S.Face);
            auto Gap=[&](FVector2D Centre) {
                const FVector2D D=Centre-FVector2D(S.Face);
                return (D-Ray*FMath::Clamp((D|Ray)/FMath::Max(1.,Ray.SizeSquared()),0.,1.)).Size();
            };
            const auto* Door=Entrances.Find(S.Building);
            if(Door && OpenRoof!=INDEX_NONE && RoofFootprints[OpenRoof].Building==S.Building) {
                // Check the sight line at head height against the complete
                // wall ring and its measured opening, independent of aim.
                const auto& Room=RoofFootprints[OpenRoof];
                const FVector2D Face(S.Face);
                if(Door->ThroughDoor(Face,Ray)) ++S.Opening;
                else {
                    FVector2D A=Room.Outline.Last()*100.-Face;
                    for(const auto& Corner:Room.Outline) {
                        const FVector2D B=Corner*100.-Face;
                        const double Cross=Ray^(B-A);
                        if(FMath::Abs(Cross)>.001) {
                            const double T=(A^B)/Cross,U=(A^Ray)/Cross;
                            if(T>0. && T<1. && U>=0. && U<=1. && FMath::Lerp(S.Face.Z,Eye.Z,T)<Room.WallTop) {
                                ++S.Wall;
                                break;
                            }
                        }
                        A=B;
                    }
                }
            }
            if(Door && RoofMembers.IsValidIndex(Door->EaveMember)) {
                const auto& Rim=RoofMembers[Door->EaveMember];
                FTransform Panel;
                if(!Rim.Pool->GetInstanceTransform(Rim.Slot,Panel,true)) S.Failed=true;
                else if(Panel.GetScale3D().IsNearlyZero()) {
                    ++S.Hidden;
                    const int32 N=CutawayWedges->GetInstanceCount();
                    if(N) {
                        ++S.Sections;
                        S.SectionPeak=FMath::Max(S.SectionPeak,N);
                        S.SectionStep=FMath::Max(S.SectionStep,N-S.LastSection);
                        S.SectionErrors+=N<S.LastSection || N>15 || CutawaySource!=Door->EaveMember ||
                            Gap(FVector2D(Rim.Built.GetLocation()))<Rim.Built.GetScale3D().X*50.;
                        S.LastSection=N;
                        S.SectionErrors+=CheckSections(*Door,Rim);
                    }
                }
                else {
                    ++S.Restored;
                    S.SectionErrors+=CutawayWedges->GetInstanceCount()!=0 || !Panel.Equals(Rim.Built,.05);
                    if(S.LastSection) S.SectionStep=FMath::Max(S.SectionStep,16-S.LastSection);
                    S.Blocked+=Gap(FVector2D(Panel.GetLocation()))<Panel.GetScale3D().X*50.;
                }
            }
            for(const auto& Obstacle:Track.Nearby) {
                if(Obstacle.Tree) S.Trunks+=Gap(Obstacle.Centre)<Obstacle.Trunk;
                else S.Neighbours+=Obstacle.Limit(FVector2D(S.Face),Ray.GetSafeNormal(),Ray.Size(),0.)<Ray.Size();
            }
        }
        if(ReturnTrace.Id && ReturnTrace.Id==FollowId && Reach!=MAX_dbl && !Inside) {
            auto& S=ReturnTrace;
            const FVector Eye=Camera->GetComponentLocation();
            // Read the uploaded ring after camera placement. The original
            // cone is either whole or hidden, never behind a second skin.
            if(Crossing && !Crossing->Move.Walk.Outbound) {
                const auto* Door=Entrances.Find(S.Building);
                if(Door && RoofMembers.IsValidIndex(Door->EaveMember)) {
                    const auto& Rim=RoofMembers[Door->EaveMember];
                    FTransform Panel;
                    const int32 N=CutawayWedges->GetInstanceCount();
                    if(!Rim.Pool->GetInstanceTransform(Rim.Slot,Panel,true)) ++S.CoverErrors;
                    else {
                        const bool Hidden=Panel.GetScale3D().IsNearlyZero();
                        const int32 Cover=Hidden?N:16;
                        S.CoverStep=FMath::Max(S.CoverStep,S.PreviousCover-Cover);
                        S.CoverErrors+=Cover>S.PreviousCover;
                        S.PreviousCover=Cover;
                        if(N) {
                            ++S.Sections;
                            S.PeakCover=FMath::Max(S.PeakCover,N);
                            S.CoverErrors+=CheckSections(*Door,Rim);
                            S.CoverErrors+=!Hidden || N>15 || CutawaySource!=Door->EaveMember;
                            const FVector2D D=FVector2D(Rim.Built.GetLocation()-Focus);
                            const FVector2D Ray(Eye-Focus);
                            const double T=FMath::Clamp((D|Ray)/FMath::Max(1.,Ray.SizeSquared()),0.,1.);
                            S.CoverErrors+=(D-Ray*T).Size()<Rim.Built.GetScale3D().X*50.;
                        }
                    }
                }
            }
            const FVector2D Raw(Offset),Actual(Eye-Focus);
            bool Roof=false,Tree=false,Blocked=false,Foliage=false;
            for(const auto& Obstacle:Track.Nearby) {
                auto Hits=[&](FVector2D Ray) {
                    return Obstacle.Limit(FVector2D(Focus),Ray.GetSafeNormal(),Ray.Size(),0.)<Ray.Size();
                };
                if(Obstacle.Tree) {
                    // Independent point-to-segment distance to the woody stem.
                    auto Trunk=[&](FVector2D Ray) {
                        const FVector2D D=Obstacle.Centre-FVector2D(Focus);
                        const double T=FMath::Clamp((D|Ray)/FMath::Max(1.,Ray.SizeSquared()),0.,1.);
                        return (D-Ray*T).SizeSquared()<FMath::Square(Obstacle.Trunk);
                    };
                    S.StemGap=FMath::Min(S.StemGap,FVector2D::Distance(Obstacle.Centre,FVector2D(S.Last))-Obstacle.Trunk);
                    Tree |= Trunk(Raw);
                    Foliage |= Hits(Actual);
                    Blocked |= Trunk(Actual);
                } else {
                    Roof |= Hits(Raw);
                    Blocked |= Hits(Actual);
                }
            }
            S.RoofRisks+=Roof;
            S.TreeRisks+=Tree;
            S.Foliage+=Foliage;
            S.Blocked+=Blocked;
            if(Blocked || FVector::Distance(Eye,PreviousEye)>98.)
                UE_LOG(LogTemp,Display,TEXT("TCE_VIEW_CONFLICT frame=%d obstacle=%d eye_step=%.2f reach=%.2f"),
                    S.Views,int32(Blocked),FVector::Distance(Eye,PreviousEye),Reach);
            if(S.Views++) S.EyeStep=FMath::Max(S.EyeStep,FVector::Distance(Eye,PreviousEye));
        }
        if(ProbeFollow && Tracking && Step<=2000.) {
            Track.PeakTarget=FMath::Max(Step,Track.PeakTarget);
            Track.PeakEye=FMath::Max(FVector::Distance(PreviousEye,Camera->GetComponentLocation()),Track.PeakEye);
            if(Remaining>0.) ++Track.Samples;
            if(Step>70.) {
                UE_LOG(LogTemp,Display,TEXT("TCE_FOLLOW_MOVE id=%llu step=%.1f target=%.2f,%.2f"),
                    FollowId,Step,Focus.X*.01,Focus.Y*.01);
                for(const auto& Pair:Entrances) {
                    const auto& E=Pair.Value;
                    if(FVector2D::Distance(E.Centre,FVector2D(Focus))<1200.)
                        UE_LOG(LogTemp,Display,TEXT("TCE_FOLLOW_SITE id=%llu centre=%.2f,%.2f door=%.2f,%.2f"),
                            Pair.Key,E.Centre.X*.01,E.Centre.Y*.01,E.Door.X*.01,E.Door.Y*.01);
                }
            }
            if(Inspect) UE_LOG(LogTemp,Display,TEXT("TCE_FOLLOW_VIEW id=%llu moves=%d samples=%d peak_target_cm=%.1f peak_eye_cm=%.1f remaining_cm=%.1f held=%d released=%d"),
                FollowId,Track.Moves,Track.Samples,Track.PeakTarget,Track.PeakEye,FVector::Distance(Focus,Aim),
                Track.Held,int32(DepartingRoof==INDEX_NONE));
        }
        if(Inspect) {
            const FVector Eye=Camera->GetComponentLocation();
            if(ProbeHearth && InRoom) {
                const double After=Clearance(Eye);
                UE_LOG(LogTemp,Display,TEXT("TCE_HEARTH_SIGHT_%s building=%llu initial_cm=%.1f final_cm=%.1f pitch=%.2f"),
                    After>=20.?TEXT("OK"):TEXT("FAILED"),Inside,FMath::Min(Before,999.),FMath::Min(After,999.),Pitch);
            }
            if(const auto* Work=WorkContacts.Find(FollowId); Work && Work->Board!=INDEX_NONE) {
                const double Facing=FVector2D(Camera->GetForwardVector()).GetSafeNormal()|Work->Axis;
                UE_LOG(LogTemp,Display,TEXT("TCE_ROOF_VIEW id=%llu inward=%.3f aim_cm=%.1f"),
                    FollowId,Facing,Focus.Z-Work->DeckZ);
            }
            int32 Exposed=0;
            // Cast a fan through the image boundary to the edge of the map.
            // A ray below the boundary terrain must have intersected land.
            for(int32 Row=-8;Row<=8;++Row) for(int32 Col=-8;Col<=8;++Col) {
                if(FMath::Max(FMath::Abs(Row),FMath::Abs(Col))!=8) continue;
                const FVector Ray=Camera->GetForwardVector()+Camera->GetRightVector()*(Col*TanX/8.)+Camera->GetUpVector()*(Row*TanY/8.);
                double T=MAX_dbl;
                for(int32 K=0;K<2;++K) if(FMath::Abs(Ray[K])>1.e-6)
                    T=FMath::Min(T,((Ray[K]>0.?Limit[K]:0.)-Eye[K])/Ray[K]);
                const FVector Edge=Eye+Ray*T;
                Exposed+=T<=0. || Edge.Z>100.*Ground(Edge.X/100.,Edge.Y/100.);
            }
            UE_LOG(LogTemp,Display,TEXT("TCE_VIEW_EDGE pitch=%.3f yaw=%.2f scale=%.4f exposed=%d rays=64 focus_m=%.1f,%.1f"),
                Pitch,Yaw,Scale,Exposed,Focus.X/100.,Focus.Y/100.);
        }
        return;
    }
    if(ThresholdView) {
        // Look into the building from just inside its real opening. Keep the
        // exterior orbit untouched so the same approach can be restored.
        const FVector2D DoorAxis=FVector2D(FRotator(0,Entry->Heading,0).Vector());
        const FVector2D Inside=Entry->Door-DoorAxis*42.;
        const FVector Eye(Inside,DisplayedGround(Inside.X*.01,Inside.Y*.01)*100.+140.);
        const FVector Target(Entry->Centre,DisplayedGround(Entry->Centre.X*.01,Entry->Centre.Y*.01)*100.+54.);
        FRotator Look=(Target-Eye).Rotation();
        Look.Yaw+=ThresholdTurn;
        Look.Pitch=FMath::Clamp(Look.Pitch+ThresholdPitch,-78.,65.);
        Camera->SetWorldLocationAndRotation(Eye,Look);
        if(Inspect) {
            const FVector Actual=Camera->GetComponentLocation();
            const FVector2D Delta=Entry->Door-FVector2D(Actual);
            const double Above=Actual.Z-DisplayedGround(Actual.X*.01,Actual.Y*.01)*100.;
            const double Facing=Camera->GetForwardVector()|Look.Vector();
            const bool Valid=WorkSiteRev==BuildingRev && OpenRoof==INDEX_NONE && Facing>.999 &&
                FMath::Abs(Above-140.)<.1 && FMath::Abs((Delta|DoorAxis)-42.)<.1 &&
                FMath::Abs(Delta^DoorAxis)<.1 && ((Entry->Door-Entry->Centre)|DoorAxis)>42.;
            UE_LOG(LogTemp,Display,TEXT("TCE_THRESHOLD_%s building=%llu inside_cm=%.1f eye_cm=%.1f yaw=%.1f pitch=%.1f"),
                Valid?TEXT("OK"):TEXT("FAILED"),EntranceId,Delta|DoorAxis,Above,Look.Yaw,Look.Pitch);
        }
        return;
    }
    const FVector Out=FRotator(0,Entry->Heading+EntranceTurn,0).Vector();
    if(EntranceDirty) {
        EntranceSetback=AvailableSetback(*Entry,FVector2D(Out));
        EntranceDirty=false;
    }
    FVector Eye=Focus+Out*FMath::Max(60.,EntranceSetback);
    Eye.Z=DisplayedGround(Eye.X/100.,Eye.Y/100.)*100.+160.;
    const FVector Aim(Entry->Door,DisplayedGround(Focus.X/100.,Focus.Y/100.)*100.+165.);
    Camera->SetWorldLocationAndRotation(Eye,(Aim-Eye).Rotation());
    if(Inspect) {
        const FVector Actual=Camera->GetComponentLocation();
        const double Above=Actual.Z-DisplayedGround(Actual.X/100.,Actual.Y/100.)*100.;
        const double Alignment=FVector::DotProduct(Camera->GetForwardVector(),(Aim-Actual).GetSafeNormal());
        const double Distance=FVector2D::Distance(FVector2D(Actual),Entry->Door);
        const bool Valid=FMath::Abs(Above-160.)<.1 && Alignment>.999 && OpenRoof==INDEX_NONE &&
            WorkSiteRev==BuildingRev && Distance>=59.9 && Distance<=AvailableSetback(*Entry,FVector2D(Out))+.1;
        UE_LOG(LogTemp,Display,TEXT("TCE_ENTRANCE_%s building=%llu door_cm=%.1f,%.1f heading=%.1f eye_cm=%.2f distance_cm=%.1f"),
            Valid?TEXT("OK"):TEXT("FAILED"),EntranceId,Entry->Door.X,Entry->Door.Y,Entry->Heading,Above,Distance);
        for(const auto& G:NearGrades) if(G.Building==EntranceId && G.Done>=1.f) {
            double Error=FMath::Abs(Entry->Base-G.Level*100.);
            for(int32 X=0;X<=4;++X) for(int32 Y=0;Y<=4;++Y) {
                const FVector2D P=G.Rect.Min+G.Rect.GetSize()*FVector2D(X*.25,Y*.25);
                Error=FMath::Max(Error,100.*FMath::Abs(DisplayedGround(P.X,P.Y)-G.Level));
            }
            UE_LOG(LogTemp,Display,TEXT("TCE_PLOT_GRADE_%s building=%llu level_m=%.3f max_error_cm=%.3f"),
                Error<.5?TEXT("OK"):TEXT("FAILED"),EntranceId,G.Level,Error);
        }
        MeasureEntrance(*Entry);
    }
}

// Benchmark only. Intersect vertical lines with oriented instance bounds in
// mesh space. A world AABB would put the low end of a rafter over the whole bay.
void AObserverScene::MeasureEntrance(const FEntrance& Entrance) const {
    if(Entrance.Round) return; // A cone's bounding box would close its doorway.
    const FVector Out=FRotator(0,Entrance.Heading,0).Vector();
    const FVector Across(-Out.Y,Out.X,0);
    const FVector Door(Entrance.Door,0);
    struct FSample { FVector Point; double Free=300.; const TCHAR* Limit=TEXT("none"); };
    TArray<FSample> Samples;
    for(int32 X=-25;X<=125;X+=5) for(int32 Y=-25;Y<=25;Y+=5) {
        FVector Point=Door+Out*X+Across*Y;
        Point.Z=100.*DisplayedGround(Point.X/100.,Point.Y/100.);
        Samples.Add(FSample{Point});
    }
    auto Check=[&](UInstancedStaticMeshComponent* Pool,const TCHAR* Label) {
        if(!Pool->GetStaticMesh()) return;
        const FBox Box=Pool->GetStaticMesh()->GetBoundingBox();
        for(int32 I=0;I<Pool->GetInstanceCount();++I) {
            FTransform Pose;
            if(!Pool->GetInstanceTransform(I,Pose,true) || Pose.GetScale3D().GetMin()<=0) continue;
            const FBox WorldBox=Box.TransformBy(Pose);
            if(WorldBox.ComputeSquaredDistanceToPoint(Samples[0].Point)>FMath::Square(500.)) continue;
            const FVector Ray=Pose.InverseTransformVector(FVector::UpVector);
            for(auto& S:Samples) {
                const FVector Start=Pose.InverseTransformPosition(S.Point);
                double Low=0.,High=S.Free;
                for(int32 Axis=0;Axis<3;++Axis) {
                    if(FMath::Abs(Ray[Axis])<1.e-8) {
                        if(Start[Axis]<Box.Min[Axis] || Start[Axis]>Box.Max[Axis]) { High=-1.;break; }
                    } else {
                        const double A=(Box.Min[Axis]-Start[Axis])/Ray[Axis];
                        const double B=(Box.Max[Axis]-Start[Axis])/Ray[Axis];
                        Low=FMath::Max(Low,FMath::Min(A,B));
                        High=FMath::Min(High,FMath::Max(A,B));
                    }
                }
                if(Low<=High && Low<S.Free) { S.Free=Low; S.Limit=Label; }
            }
        }
    };
    Check(Posts,TEXT("post")); Check(Beams,TEXT("timber")); Check(Walls,TEXT("daub"));
    Check(FlushWalls,TEXT("infill")); Check(EarthReturns,TEXT("reveal"));
    Check(Wattle,TEXT("wattle")); Check(StoneWalls,TEXT("stone")); Check(BrickWalls,TEXT("brick"));
    Check(ThatchFolds,TEXT("fold")); Check(RoofPanels,TEXT("thatch")); Check(ThatchCourses,TEXT("course")); Check(TileRoofs,TEXT("tile")); Check(Scaffolds,TEXT("staging"));
    Check(Decks,TEXT("deck")); Check(Ladders,TEXT("ladder"));
    FSample Least=Samples[0];
    double Threshold=300.;
    for(const auto& S:Samples) {
        if(S.Free<Least.Free) Least=S;
        if(FMath::Abs(FVector::DotProduct(S.Point-Door,Out))<1.) Threshold=FMath::Min(Threshold,S.Free);
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_ENTRANCE_BOUNDS building=%llu samples=%d threshold_cm=%.1f approach_cm=%.1f limit=%s outward_cm=%.1f ground_rise_cm=%.1f"),
        EntranceId,Samples.Num(),Threshold,Least.Free,Least.Limit,FVector::DotProduct(Least.Point-Door,Out),Least.Point.Z-Entrance.Base);
}
