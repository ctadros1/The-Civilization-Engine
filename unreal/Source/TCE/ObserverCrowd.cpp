#include "ObserverMode.h"
#include "SheafGrip.h"
#include "Algo/BinarySearch.h"
#include "Algo/Reverse.h"
#include "ThatchEave.h"
#include "ProfilingDebugging/CsvProfiler.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "timed_path.hpp"
#include "GameFramework/PlayerController.h"
#include "Engine/World.h"
#include "SWebBrowser.h"
#include <algorithm>

namespace w=tce::wire;

namespace {
constexpr int32 PhaseCount=19;
constexpr double RiseMinutes=1.8;
struct FSegment {
    FVector Centre,Scale;
    FQuat Rotation;
    void Fit(FVector A,FVector B,double Width) {
        const FVector Delta=B-A;
        Centre=(A+B)*.5;
        Scale=FVector(Width,Width,Delta.Size()/100.);
        const FVector Axis=Delta.GetSafeNormal();
        // FindBetweenNormals snaps almost antiparallel vectors to a half
        // turn. Approach a nearly vertical hanging limb from below so the
        // rendered axis still agrees with the joint targets.
        Rotation=Axis.Z<-.99999
            ? FQuat::FindBetweenNormals(FVector::DownVector,Axis)*FQuat(0.,1.,0.,0.)
            : FQuat::FindBetweenNormals(FVector::UpVector,Axis);
    }
};
struct FWorkPose {
    FVector Hip,Body,Head;
    FVector Shoulders[2],Elbows[2],Hands[2],Knees[2],Ankles[2];
    FQuat Palms[2];
    FVector2f FingerBend=FVector2f::ZeroVector;
    float Holding=0.f;
    float Attention=0.f, OpenJaw=0.f, Opposition=0.f;
    FQuat Trunk=FQuat::Identity;
    FQuat LoadTurn=FQuat::Identity;
    double LoadSide=0.;
    FVector LoadCentre() const { return FVector(30.,LoadSide,100.-LoadDrop); }
    double NeckTurn=0., LookUp=0., LoadDrop=0., ShoulderYaw=0., GazeYaw=0.;
    FQuat ShoeTurn[2]={FQuat::Identity,FQuat::Identity};
    FSegment Silhouette[4];
};

// Share the same resting shoulder sockets through pickup, travel and
// release. The elbows take up the change in reach to each load.
FVector TravelShoulder(const FWorkPose& P,double Side) {
    return P.Hip+P.Trunk.RotateVector(FVector(0.,Side*19.5,47.));
}

// Seat the skull over the collar with a slight forward cant. A short
// neck still has to clear the turned jaw and overlap the shirt opening.
FVector TravelHead(const FWorkPose& P) {
    return P.Hip+P.Trunk.RotateVector(FVector(1.8,0.,68.));
}

// Preserve the leg lengths while lowering the hips. The knee bends
// forward in the local plane of the moving foot and its hip.
FVector WalkingKnee(const FVector& Hip,const FVector& Ankle) {
    const FVector Axis=Ankle-Hip;
    const FVector Forward=FVector::VectorPlaneProject(FVector::ForwardVector,Axis.GetSafeNormal()).GetSafeNormal();
    return (Hip+Ankle)*.5+Forward*FMath::Sqrt(FMath::Max(0.,39.5*39.5-.25*Axis.SizeSquared()));
}

// The distance clock follows timed segments, including changes in speed.
// Invert it at just the planted and swinging foot stations. The existing
// observer interpolation still supplies all final plotted positions.
template<class TSample>
struct FRouteStride {
    const FWalkPath& Path;
    TSample Position;
    double At,Length;
    int32 Steps;
    FRouteStride(const FWalkPath& In,double Minute,double Size,TSample InPosition):Path(In),Position(InPosition) {
        Length=Path.Metres.Last();
        const double Since=Minute-Path.Depart;
        const int32 I=FMath::Clamp(Algo::UpperBound(Path.Minutes,Since),1,Path.Minutes.Num()-1);
        const double Span=Path.Minutes[I]-Path.Minutes[I-1];
        const double U=Span>0.?FMath::Clamp((Since-Path.Minutes[I-1])/Span,0.,1.):0.;
        At=FMath::Lerp(Path.Metres[I-1],Path.Metres[I],U);
        Steps=FMath::Max(2,FMath::CeilToInt(Length/(.57*Size)));
    }
    double TimeAt(double M) const {
        const int32 I=FMath::Clamp(Algo::UpperBound(Path.Metres,M),1,Path.Metres.Num()-1);
        const double Span=Path.Metres[I]-Path.Metres[I-1];
        const double U=Span>0.?FMath::Clamp((M-Path.Metres[I-1])/Span,0.,1.):0.;
        return Path.Depart+FMath::Lerp(double(Path.Minutes[I-1]),double(Path.Minutes[I]),U);
    }
    FVector2D Point(double T) const { return Position(TimeAt(T*Length)); }
    FVector2D Tangent(double T) const {
        const double S=T*Length;
        const auto A=Position(TimeAt(FMath::Max(0.,S-.28)));
        const auto B=Position(TimeAt(FMath::Min(Length,S+.28)));
        if(!B.Equals(A,.0001)) return (B-A).GetSafeNormal();
        const auto Out=(B-Point(T)).GetSafeNormal();
        return Out.IsNearlyZero()?FVector2D(1.,0.):Out;
    }
};

// Sample a footfall by its centre on the travel curve. During support
// the position and yaw stay constant even when the hips change direction.
struct FFootTarget {
    FVector2D Sole, Forward;
    double Lift;
    FVector2D Takeoff=FVector2D::ZeroVector, Landing=FVector2D::ZeroVector;
    double Swing=0., Pitch=0.;
    FVector Normal=FVector::UpVector;
};
// Open the foot on the turning side first. The other foot supports
// the body throughout the swing. The last foot closes onto the
// first walking stance, at the same world position and bearing.
FFootTarget TurnFoot(const FShortWalk& Walk,double Phase,int32 Side,double Size) {
    const int32 Steps=Walk.TurnSteps();
    const double Time=Phase*Steps;
    const int32 Index=FMath::Min(Steps-1,FMath::FloorToInt(Time));
    const bool Moving=(Index%2==0)==(Side==(Walk.TurnDegrees>0.?1:0));
    const double U=Time-Index;
    const double Fraction=Moving?FMath::Lerp(FMath::Max(0,Index-1)/double(Steps-1),
        FMath::Min(1.,(Index+1.)/(Steps-1)),FMath::SmoothStep(0.,1.,U)):Index/double(Steps-1);
    const double Angle=FMath::DegreesToRadians(Walk.StartYaw+Walk.TurnDegrees*Fraction);
    const FVector2D Forward(FMath::Cos(Angle),FMath::Sin(Angle));
    const FVector2D Right(-Forward.Y,Forward.X);
    const double Lift=Moving?FMath::Sin(UE_PI*U):0.;
    return {Walk.Point(0.)*100.+Size*(Forward*6.+Right*((Side?1.:-1.)*(12.+3.*Lift))),Forward,6.*Lift};
}

template<class TWalk>
FFootTarget FootTarget(const TWalk& Walk,double T,int32 Steps,int32 Side,double Size,double Roll=0.) {
    const double Distance=T*Steps;
    const int32 Stance=FMath::RoundToInt(Distance);
    const bool Moving=(Stance&1)!=Side;
    const int32 A=Moving?FMath::Max(0,Stance-1):Stance;
    const int32 B=Moving?FMath::Min(Steps,Stance+1):Stance;
    const double Start=FMath::Max(0.,Stance-.5),End=FMath::Min(double(Steps),Stance+.5);
    const double U=Moving?FMath::Clamp((Distance-Start)/(End-Start),0.,1.):0.;
    const double Blend=FMath::SmoothStep(0.,1.,U);
    auto Sample=[&](int32 Index) {
        const double Fraction=double(Index)/Steps;
        const FVector2D Forward=Walk.Tangent(Fraction);
        const FVector2D Right(-Forward.Y,Forward.X);
        const FVector2D Centre=Walk.Point(Fraction)*100.+Size*(Forward*6.+Right*(Side?12.:-12.));
        return FFootTarget{Centre,Forward,0.};
    };
    const auto First=Sample(A);
    if(!Moving) return First;
    const auto Last=Sample(B);
    if(Roll>0.) {
        // Rock in place at each end. Only move between prints in flight.
        const double Air=FMath::Clamp((U-.14)/.74,0.,1.);
        const double Across=FMath::SmoothStep(0.,1.,Air);
        const double Amount=Roll*FMath::Min(1.,FVector2D::Distance(First.Sole,Last.Sole)/(108.*Size));
        const double Push=FMath::DegreesToRadians(24.*Amount)*FMath::SmoothStep(0.,.14,U);
        const double Strike=FMath::DegreesToRadians(13.*Amount)*(1.-FMath::SmoothStep(.88,1.,U));
        // Lower hull of the bare foot in build_residents.py, relative to
        // the sole centre. Interpolate the two supported heights in air.
        double S,C;
        FMath::SinCos(&S,&C,Push);
        const double Toe=FMath::Max(FMath::Max(5.5*S,7.*S-.05*C),
                                    FMath::Max(10.8*S-.2*C,11.85*S-.45*C));
        const double Back=9.8*FMath::Sin(Strike);
        const double Pitch=FMath::Lerp(Push,-Strike,Across);
        const double Raise=FMath::Lerp(Toe,Back,Across)+(B-A==1?3.:5.)*FMath::Square(FMath::Sin(UE_PI*Air));
        const FVector2D Axis=FMath::Lerp(First.Forward,Last.Forward,Across).GetSafeNormal();
        const double Shift=FMath::Lerp(11.85*(1.-C)-.45*S,-9.8*(1.-FMath::Cos(Strike)),Across);
        const FVector2D Centre=FMath::Lerp(First.Sole,Last.Sole,Across)+Axis*Size*Shift;
        return {Centre,Axis,Raise,First.Sole,Last.Sole,Across,Pitch};
    }
    return {FMath::Lerp(First.Sole,Last.Sole,Blend),FMath::Lerp(First.Forward,Last.Forward,Blend).GetSafeNormal(),
        (B-A==1?6.:10.)*FMath::Sin(UE_PI*U),First.Sole,Last.Sole,Blend};
}

// Solve from shoulder to palm. Keep elbows outside the trunk as the
// wrist rises past the chest, including the first bite after waking.
void ReachHand(FWorkPose& P,int32 Side,const FVector& Wrist,double Meal,double Tuck=0.,bool FineWork=false) {
    const double Sign=Side?1.:-1.;
    const FVector Reach=Wrist-P.Shoulders[Side];
    const FVector Dir=Reach.GetSafeNormal();
    const double Length=FMath::Min(Reach.Size(),64.);
    P.Hands[Side]=P.Shoulders[Side]+Dir*Length;
    const FVector Pole=FineWork?FVector(-.5,Sign*1.3,-.5):
        FMath::Lerp(FVector(-1.,Sign*(.9-.63*Tuck),-.5),FVector(.45,Sign*.2,-1.),Meal);
    const FVector Bend=FVector::VectorPlaneProject(Pole,Dir).GetSafeNormal();
    P.Elbows[Side]=P.Shoulders[Side]+Dir*(.5*Length)+Bend*FMath::Sqrt(1024.-.25*Length*Length);
}

// The palm plane is two adult centimetres from the grip pivot. Roll
// both thumbs up and curl the fingers farther around narrower loads.
void HoldBundle(FWorkPose& P,int32 Side,double Width,double Tuck=0.) {
    const double Sign=Side?1.:-1.;
    const double Radius=Width*50.;
    ReachHand(P,Side,P.LoadCentre()+P.LoadTurn.GetAxisY()*(Sign*(Radius+2.)),0.,Tuck);
    P.Palms[Side]=P.LoadTurn*FRotationMatrix::MakeFromZX(FVector::ForwardVector,FVector(0,-Sign,0)).ToQuat();
    P.Holding=1.f;
    P.FingerBend[Side]=float(FMath::Clamp(9./Radius,.35,1.));
}

void FitShoe(FWorkPose& P,int32 Side,const FFootTarget& Target,double FloorZ,
             const FQuat& Facing,const FVector& Base,double Size,double& Drop) {
    const FQuat Slope=FQuat::FindBetweenNormals(FVector::UpVector,Target.Normal);
    const FQuat Turn=Slope*FVector(Target.Forward,0).Rotation().Quaternion()*FQuat(FVector::RightVector,Target.Pitch);
    const FVector Ankle=FVector(Target.Sole,FloorZ+Size*Target.Lift)+Size*Turn.RotateVector(FVector(-6,0,5));
    P.Ankles[Side]=Facing.UnrotateVector(Ankle-Base)/Size;
    P.ShoeTurn[Side]=Facing.Inverse()*Turn;
    // Keep both segments in reach across slopes and turns.
    const FVector D=P.Ankles[Side]-FVector(0,Side?12.:-12.,0);
    const double Reach=FMath::Sqrt(FMath::Max(0.,78.9*78.9-D.SizeSquared2D()));
    Drop=FMath::Max(Drop,83.-D.Z-Reach);
}

// One world anchor per supporting foot. This pass updates a private
// copy of the walking pose, never a shared phase in the crowd cache.
void FitRouteStride(FWorkPose& P,const FFootTarget (&Feet)[2],const double (&Floor)[2],
                    const FQuat& Facing,const FVector& Base,double Size,double BundleWidth,double Kg) {
    double Drop=0.;
    for(int32 Side=0;Side<2;++Side) {
        FitShoe(P,Side,Feet[Side],Floor[Side],Facing,Base,Size,Drop);
    }
    P.Hip.Z=83.-Drop;
    P.LoadDrop=Drop;
    const double Split=FMath::Clamp((P.Ankles[1].X-P.Ankles[0].X)/57.,-1.,1.);
    P.ShoulderYaw=FMath::DegreesToRadians(BundleWidth?2.:7.)*Split;
    P.Trunk=FQuat(FVector::UpVector,P.ShoulderYaw);
    double Brace=0.,Shift=0.;
    if(BundleWidth>0.) {
        // A front load pulls the shoulders back. As a foot comes off
        // the ground, settle toward the planted side. Fade to centre
        // at double support, even if playback stops between steps.
        const double Weight=FMath::Clamp(Kg/24.,0.,1.);
        const double Support=FMath::Sin(UE_PI*Feet[0].Swing)-FMath::Sin(UE_PI*Feet[1].Swing);
        const double Lean=FMath::DegreesToRadians(7.*Weight);
        const double Bank=FMath::DegreesToRadians((1.+1.2*Weight)*Support);
        P.Trunk=FQuat(FVector::ForwardVector,-Bank)*FQuat(FVector::RightVector,-Lean)*P.Trunk;
        P.LookUp=.88*Lean;
        // Keep the load close to level. The elbows absorb most of
        // the rise of the pelvis and the twist of the shoulders.
        P.LoadDrop=Drop*(1.-.45*Weight)+2.*Weight;
        P.LoadSide=Support*(.7+.6*Weight);
        // Bring the arms in under the weight. The supporting side
        // opens a little to balance the load while the other folds.
        // Use the planted feet so this also holds still when paused.
        Brace=.18+.46*Weight;
        Shift=(.10+.15*Weight)*Support;
        P.LoadTurn=FQuat(FVector::ForwardVector,-.45*Bank)*FQuat(FVector::UpVector,.5*P.ShoulderYaw);
    }
    P.Body=P.Hip+P.Trunk.GetAxisZ()*27.;
    P.Head=TravelHead(P);
    for(int32 Side=0;Side<2;++Side) {
        const double Sign=Side?1.:-1.;
        P.Knees[Side]=WalkingKnee(P.Hip+FVector(0.,Sign*12.,0.),P.Ankles[Side]);
        P.Shoulders[Side]=TravelShoulder(P,Sign);
        if(BundleWidth>0.) HoldBundle(P,Side,BundleWidth,Brace-Sign*Shift);
        else {
            ReachHand(P,Side,P.Shoulders[Side]+FVector(-18.*Sign*Split,Sign*2.,-59.),0.);
            P.Palms[Side]=FRotationMatrix::MakeFromZX(P.Hands[Side]-P.Elbows[Side],FVector(0,-Sign,0)).ToQuat();
        }
    }
}

// Lower from the last planted stance into the live task. Interpolate
// targets and solve the joints again so the arms do not shrink mid-reach.
void SettleIntoWork(FWorkPose& P,const FWorkPose& Work,double T) {
    P.Hip=FMath::Lerp(P.Hip,Work.Hip,T);
    P.Trunk=FQuat::Slerp(P.Trunk,Work.Trunk,T);
    const FVector Spine=P.Trunk.GetAxisZ();
    P.Body=P.Hip+27.*Spine;
    P.Head=P.Hip+72.*Spine+T*(Work.Head-Work.Hip-72.*Work.Trunk.GetAxisZ());
    P.LookUp=T*Work.LookUp;
    P.Attention=float(T)*Work.Attention;
    P.OpenJaw=float(T)*Work.OpenJaw;
    P.Opposition=float(T)*Work.Opposition;
    P.Holding=Work.Holding*float(T);
    P.FingerBend=Work.FingerBend*float(T);
    for(int32 Side=0;Side<2;++Side) {
        const double Sign=Side?1.:-1.;
        const FVector Hip=P.Hip+FVector(0,Sign*12.,0);
        const double Foot=FMath::SmoothStep(Side?.38:0.,Side?1.:.62,T);
        P.Ankles[Side]=FMath::Lerp(P.Ankles[Side],Work.Ankles[Side],Foot);
        P.Ankles[Side].Z+=3.*FMath::Sin(UE_PI*Foot);
        P.ShoeTurn[Side]=FQuat::Slerp(P.ShoeTurn[Side],Work.ShoeTurn[Side],Foot);
        P.Knees[Side]=WalkingKnee(Hip,P.Ankles[Side]);
        P.Shoulders[Side]=P.Hip+50.*Spine+FVector(0,Sign*22.,0);
        ReachHand(P,Side,FMath::Lerp(P.Hands[Side],Work.Hands[Side],T),0.);
        P.Palms[Side]=FQuat::Slerp(P.Palms[Side],Work.Palms[Side],T);
        P.Silhouette[Side*2].Fit(Hip,P.Ankles[Side],.13);
        P.Silhouette[Side*2+1].Fit(P.Shoulders[Side],P.Hands[Side],.11);
    }
}

// Both feet already share the first pivot stance. Leave them on their
// measured supports and unwind the shoulders before changing the bearing.
void ReleasePress(FWorkPose& P,const FWorkPose& Press,double Phase) {
    const double T=FMath::SmoothStep(0.,1.,Phase);
    P.Hip=FMath::Lerp(Press.Hip,P.Hip,T);
    P.Trunk=FQuat::Slerp(Press.Trunk,P.Trunk,T);
    const FVector Spine=P.Trunk.GetAxisZ();
    P.Head=P.Hip+72.*Spine;
    P.Body=P.Hip+27.*Spine;
    P.LookUp=FMath::DegreesToRadians(7.)*(1.-T);
    P.Attention=float(1.-T)*Press.Attention;
    P.Holding=Press.Holding*float(1.-T);
    P.FingerBend=Press.FingerBend*float(1.-T);
    for(int32 Side=0;Side<2;++Side) {
        const double Sign=Side?1.:-1.;
        const FVector Hip=P.Hip+FVector(0,Sign*12.,0);
        P.Knees[Side]=WalkingKnee(Hip,P.Ankles[Side]);
        P.Shoulders[Side]=P.Hip+50.*Spine+FVector(0,Sign*22.,0);
        const FVector Wrist=FMath::Lerp(Press.Hands[Side],P.Hands[Side],T);
        const FVector Delta=Wrist-P.Shoulders[Side];
        const FVector Axis=Delta.GetSafeNormal();
        const double Bone=31.+T;
        const double Half=FMath::Min(Bone,Delta.Size()*.5);
        const FVector Pole=FMath::Lerp(FVector(0,Sign*.55,-1.),FVector(-1.,Sign*.9,-.5),T);
        const FVector Bend=FVector::VectorPlaneProject(Pole,Axis).GetSafeNormal();
        P.Elbows[Side]=P.Shoulders[Side]+Axis*Half+Bend*FMath::Sqrt(Bone*Bone-Half*Half);
        P.Hands[Side]=P.Shoulders[Side]+Axis*(2.*Half);
        P.Palms[Side]=FQuat::Slerp(Press.Palms[Side],P.Palms[Side],T);
        P.Silhouette[Side*2].Fit(Hip,P.Ankles[Side],.13);
        P.Silhouette[Side*2+1].Fit(P.Shoulders[Side],P.Hands[Side],.11);
    }
}

// A sleeping resident keeps the allocated row and turns the cheek clear
// of the floor. Work in the tangent plane, within the 45 cm half-width.
// Use the same resting joints when the person starts pushing upright.
void RestOnFloor(FWorkPose& P,int32 PhaseIndex,double Weight) {
    const int32 Cheek=PhaseIndex&1;
    const double Fold=(PhaseIndex*7%PhaseCount)/double(PhaseCount-1);
    const double Turn=(Cheek?1.:-1.)*(63.+14.*Fold);
    P.NeckTurn=Weight*FMath::DegreesToRadians(Turn);
    P.Head.Z=FMath::Lerp(P.Head.Z,12.5,Weight);
    for(int32 Side=0;Side<2;++Side) {
        const double Sign=Side?1.:-1.;
        const bool Near=Side==Cheek;
        // Slide one forearm up beside the cheek, leaving the other relaxed.
        const double Y=Near?35.:28.+7.*Fold;
        const double X=50.-FMath::Sqrt(32.*32.-13.*13.-FMath::Square(Y-22.));
        const FVector Elbow(X,Sign*Y,9.);
        const double Curl=Near?.24+.55*Fold:.12+.30*Fold;
        const double Delta=-(Y-21.)*Curl;
        const double Along=FMath::Sqrt(32.*32.-Delta*Delta-1.);
        const FVector Wrist(X+(Near?Along:-Along),Sign*(Y+Delta),8.);
        // Guide the wrist to the supporting pose. The elbow swings out
        // as the hand comes back past it, preserving forearm length.
        const FVector StartArm=P.Elbows[Side]-P.Shoulders[Side];
        const FVector StartForearm=P.Hands[Side]-P.Elbows[Side];
        P.Hands[Side]=FMath::Lerp(P.Hands[Side],Wrist,Weight);
        if(Weight==1.) P.Elbows[Side]=Elbow;
        else {
            const FVector Reach=P.Hands[Side]-P.Shoulders[Side];
            const double D=FMath::Max(Reach.Size(),.01);
            const FVector Dir=Reach/D;
            const double A=FMath::Lerp(StartArm.Size(),32.,Weight);
            const double B=FMath::Lerp(StartForearm.Size(),32.,Weight);
            const double AlongArm=(D*D+A*A-B*B)/(2.*D);
            const FVector Pole=FMath::Lerp(StartArm,Elbow-P.Shoulders[Side],Weight);
            const FVector BendAxis=FVector::VectorPlaneProject(Pole+FVector(0,Sign*14.,-4.)*(4.*Weight*(1.-Weight)),Dir).GetSafeNormal();
            P.Elbows[Side]=P.Shoulders[Side]+Dir*AlongArm+BendAxis*FMath::Sqrt(FMath::Max(0.,A*A-AlongArm*AlongArm));
        }
        const FVector Fingers=(P.Hands[Side]-P.Elbows[Side]).GetSafeNormal();
        const FVector Palm=FMath::Lerp(FVector(0,-Sign,0),FVector(0,0,-1),Weight);
        P.Palms[Side]=FRotationMatrix::MakeFromZX(Fingers,Palm).ToQuat();
        const double Bend=Near?5.+11.*Fold:1.5;
        const double Thigh=FMath::Sqrt(40.*40.-14.*14.-Bend*Bend);
        P.Knees[Side]=FMath::Lerp(P.Knees[Side],FVector(-Thigh,Sign*(12.+Bend),8.),Weight);
        P.Ankles[Side]=FMath::Lerp(P.Ankles[Side],FVector(-Thigh-FMath::Sqrt(1600.-Bend*Bend),Sign*12.,8.),Weight);
        P.ShoeTurn[Side]=FQuat(FVector::UpVector,Sign*Weight*2.65);
        P.Silhouette[Side*2].Fit(P.Hip+FVector(0,Sign*12,0),P.Ankles[Side],.13);
        P.Silhouette[Side*2+1].Fit(P.Shoulders[Side],P.Hands[Side],.11);
    }
}

// Progress from prone through a supported crouch. Keep the planted hand
// and the advancing foot on opposite sides. Coordinates are local cm.
void RiseFromFloor(FWorkPose& P,double T,bool Seated,int32 Lead) {
    auto Ease=[T](double A,double B) {return FMath::SmoothStep(A,B,T);};
    const double Press=Ease(.04,.54),Stand=Ease(.47,1.),Finish=Ease(.76,1.);
    const double Lift=Seated?0.:Stand;
    P.Holding*=float(Finish);
    P.FingerBend*=float(Finish);
    P.LookUp*=Finish;
    P.Attention*=float(Finish);
    P.OpenJaw*=float(Finish);
    P.Opposition*=float(Finish);
    const double Height=22.+(Seated?-2.:11.)*Press+50.*Lift;
    const double Tilt=90.-(Seated?90.:42.)*Press-(Seated?0.:48.)*Stand;
    P.Trunk=FQuat(FVector::RightVector,FMath::DegreesToRadians(Tilt));
    const FVector Up=P.Trunk.GetAxisZ();
    P.Hip=FVector(0,0,Height);
    P.Body=P.Hip+27.*Up;
    P.Head=P.Hip+(67.+5.*Press)*Up-FVector(0,0,4.*(1.-Press));
    for(int32 Side=0;Side<2;++Side) {
        const double Sign=Side?1.:-1.;
        const double Step=Side==Lead?Ease(.07,.55):Ease(.26,.76);
        const FVector EndFoot=P.Ankles[Side],EndKnee=P.Knees[Side];
        const FVector Hip=P.Hip+FVector(0,Sign*12,0);
        const FVector Plant=Seated?EndFoot:FVector(Side==Lead?7.:-6.,Sign*12,5.);
        P.Ankles[Side]=FMath::Lerp(FMath::Lerp(FVector(-80,Sign*14,8),Plant,Step),EndFoot,Finish);
        P.Ankles[Side].Z+=5.*FMath::Sin(UE_PI*Step);
        // The rear knee starts on the floor. As weight transfers, flex the
        // knee out and forward, keeping both leg segments near 40 cm.
        const FVector Leg=P.Ankles[Side]-Hip;
        const FVector Pole=FVector(1.,Sign*(1.-Stand)*.58,0.);
        const FVector Bend=FVector::VectorPlaneProject(Pole,Leg.GetSafeNormal()).GetSafeNormal();
        const FVector Knee=Hip+.5*Leg+Bend*FMath::Sqrt(FMath::Max(0.,1600.-.25*Leg.SizeSquared()));
        P.Knees[Side]=FMath::Lerp(FMath::Lerp(FVector(-40,Sign*14,8),Knee,Ease(0.,.24)),EndKnee,Finish);
        P.Knees[Side].Z=FMath::Max(8.,P.Knees[Side].Z);
        P.Shoulders[Side]=P.Hip+Up*50.+FVector(0,Sign*22,0);
        const FVector Target=FMath::Lerp(FVector(2,Sign*28,8),FVector(34,Sign*28,7),Ease(0.,.22));
        const double Release=Ease(Side==Lead?.32:.40,.73);
        const FVector Free=P.Hip+FVector(29,Sign*26,Seated?10.:0.);
        const FVector EndElbow=P.Elbows[Side];
        const FQuat EndPalm=P.Palms[Side];
        const double Settle=Ease(.68,1.);
        const FVector Wrist=FMath::Lerp(FMath::Lerp(Target,Free,Release),P.Hands[Side],Settle);
        ReachHand(P,Side,Wrist,Settle);
        P.Elbows[Side]=FMath::Lerp(FMath::Lerp(FVector(25,Sign*34,9),P.Elbows[Side],Ease(.02,.24)),EndElbow,Finish);
        const FQuat Support=FRotationMatrix::MakeFromZX(P.Hands[Side]-P.Elbows[Side],FVector(0,-Sign,0)).ToQuat();
        P.Palms[Side]=FQuat::Slerp(Support,EndPalm,Finish);
        P.Silhouette[Side*2].Fit(Hip,P.Ankles[Side],.13);
        P.Silhouette[Side*2+1].Fit(P.Shoulders[Side],P.Hands[Side],.11);
    }
}

// Joint locations in centimetres. This is a shared presentation rig, never a work scheduler.
FWorkPose WorkPose(w::PersonAction Action,w::FarmOperation Operation,double Minute,int32 PhaseIndex,float CarryWidth,bool AtPost,
                   double RoofHeight,double Pitch,double Sweep,const FVector& SectorScale,double PressZ,double Drop,bool Excavating,double CoreScale,const double* FootRise,
                   TFunctionRef<double(const FVector&,const FQuat&,int32)> Clearance,double LipDepth=11.06413) {
    FWorkPose P;
    // Keep a bounded timeline before converting to float, including very old saved worlds.
    const float Phase=float(FMath::Fmod(Minute*6.+PhaseIndex,2.*PI));
    const float WalkPhase=float(FMath::Fmod(Minute*15.+PhaseIndex,2.*PI));
    const float Cycle=FMath::Sin(Phase),Stride=FMath::Sin(WalkPhase)*18.f;
    const bool Sleeping=Action==w::PersonAction::Sleeping;
    const bool Resting=Action==w::PersonAction::Resting;
    const bool Farming=Action==w::PersonAction::Farming;
    using Op=w::FarmOperation;
    const bool GroundWork=Operation==Op::Prepare || Operation==Op::Tend;
    const bool LowWork=Action==w::PersonAction::Gathering || Action==w::PersonAction::Digging;
    const double ReachPhase=Farming?FMath::Fmod(Minute*2.4+PhaseIndex,2.*PI):0.;
    const double BendDown=Farming?.5-.5*FMath::Cos(ReachPhase):0.;
    const bool Building=Action==w::PersonAction::Building;
    const bool Making=Action==w::PersonAction::Making || Action==w::PersonAction::Handling;
    const bool Craft=Action==w::PersonAction::Making && CarryWidth<=0.;
    // A deliberate working stroke and slower return. The action doesn't
    // identify the tool, recipe or employer. Keep the other hand steady.
    const double ArcPhase=Craft?FMath::Fmod(Minute*2.8+PhaseIndex,2.*PI):0.;
    const double Draw=Craft?.5-.5*FMath::Cos(ArcPhase+.32*(1.-FMath::Cos(ArcPhase))):0.;
    const bool Walking=Action==w::PersonAction::Walking;
    const double Stroke=RoofHeight>0. || PressZ>0. || Excavating?FMath::Fmod(Minute*2.4+PhaseIndex,2.*PI):0.;
    const float WorkLean=RoofHeight<100.?17.f+Cycle*.8f:14.f+float(FMath::Sin(Stroke))*3.f;
    const bool Kneeling=GroundWork || Excavating || (PressZ>0. && PressZ<55.);
    const float Lean=GroundWork?42.f+float(BendDown)*10.f:Excavating?55.f+float(FMath::Cos(Stroke))*4.f:Kneeling?30.f+Cycle*.4f:Sleeping?90.f:Farming?34.f+float(BendDown)*15.f:LowWork?38.f+Cycle*5.f:RoofHeight>0.?WorkLean:
                     Building?11.f+Cycle*5.f:Craft?9.f+float(Draw)*8.f:Making?12.f:0.f;
    const FVector Axis(FMath::Sin(FMath::DegreesToRadians(Lean)),0,FMath::Cos(FMath::DegreesToRadians(Lean)));
    P.Hip=FVector(0,0,Sleeping?22.:Resting?20.:83.-Drop);
    P.Trunk=FQuat::FindBetweenNormals(FVector::UpVector,Axis);
    P.Body=P.Hip+Axis*27.f;
    const bool Travelling=Walking || Action==w::PersonAction::Idle || (Making && CarryWidth>0.);
    P.Head=Travelling?TravelHead(P):P.Hip+Axis*(Sleeping?67.f:72.f);
    const bool Eating=Action==w::PersonAction::Eating;
    const double Bite=Eating?FMath::SmoothStep(-.68,.81,double(Cycle)):0.;
    P.Attention=(Eating || Farming || Craft || Building || LowWork)?1.f:0.f;
    if(Eating) {
        // Leave space between the moving chin and the tunic collar.
        P.Head=TravelHead(P)+FVector(0.,0.,1.5)+FVector(2.3,-.64,-1.15)*Bite;
        P.LookUp=FMath::DegreesToRadians(14.-8.*Bite);
        // A hand at the lips is below the visual field. Let the eyes
        // leave it before contact, then lead it on the return stroke.
        // Use the gesture clock so pause and slower playback agree.
        const double Lead=FMath::Sin(double(Phase)+.32);
        P.Attention=float(1.-.88*FMath::SmoothStep(-.28,.58,Lead));
        // Open just ahead of the fingers. Smaller chewing strokes as the
        // hand lowers, on the same presentation clock as the reach.
        P.Opposition=float(FMath::SmoothStep(.05,.90,Bite));
        const double Chew=.14+.13*FMath::Cos(4.*Phase);
        P.OpenJaw=float(FMath::Lerp(Chew,1.,FMath::SmoothStep(.39,.94,Bite)));
    }
    if(Farming) P.LookUp=FMath::DegreesToRadians(12.-BendDown*6.);
    if(Craft) {
        P.LookUp=FMath::DegreesToRadians(20.-Draw*3.);
        P.NeckTurn=(PhaseIndex&1?1.:-1.)*FMath::DegreesToRadians(8.-Draw*6.);
    }
    if(Sleeping) P.Head.Z=18.f;
    if(Kneeling) P.Head-=FVector(4.,0.,0.);
    for(int32 Side=0;Side<2;++Side) {
        const float Sign=Side?1.f:-1.f;
        FQuat Face=FRotator(Pitch,0,0).Quaternion();
        const float Swing=Walking?Stride*Sign:0.f;
        // Relax the shoulders into the wide seam below the tapered
        // collar. Both elbows are solved from here to the work, so
        // the cuff follows the arm even at the top of the stroke.
        P.Shoulders[Side]=(Craft || Eating)?P.Hip+Axis*46.5+FVector(0,Sign*18.5,0):
            Travelling?TravelShoulder(P,Sign):
            P.Hip+Axis*50.f+FVector(0,Sign*22,0);
        if(Eating) {
            // The reaching clavicle leads the elbow up, then settles
            // as the wrist comes back down. Keep the other arm low.
            const double Lift=FMath::SmoothStep(.09,.91,Bite);
            P.Shoulders[Side]+=(Side?FVector(-.44,0.,-.25):FVector(2.2,.45,1.4))*Lift;
        }
        P.Elbows[Side]=P.Shoulders[Side]+FVector(-Swing*.5,0,-32);
        P.Hands[Side]=P.Shoulders[Side]+FVector(-Swing,0,-64);
        P.Knees[Side]=FVector(Swing*.5,Sign*12,44);
        P.Ankles[Side]=FVector(Swing,Sign*12,5+FMath::Max(0.f,Swing*.25f));
        if(Kneeling) {
            // Knees on the ground, toes tucked. Fit the ankle to the
            // big toe on the floor, then solve both links in cm.
            constexpr double KneeZ=5.8, BoneCm=39.5;
            P.ShoeTurn[Side]=FRotator(-55,0,0).Quaternion();
            const FVector Toe=P.ShoeTurn[Side].GetAxisX();
            const double AnkleZ=4.*Toe.X-(6.+12.25)*Toe.Z;
            const double KneeX=FMath::Sqrt(BoneCm*BoneCm-FMath::Square(P.Hip.Z-KneeZ));
            P.Knees[Side]=FVector(KneeX,Sign*12,KneeZ);
            P.Ankles[Side]=FVector(KneeX-FMath::Sqrt(BoneCm*BoneCm-FMath::Square(AnkleZ-KneeZ)),Sign*12,AnkleZ);
        } else if(Farming || Craft) {
            // Keep the stance fixed while the worker reaches forward.
            const FVector Hip=P.Hip+FVector(0,Sign*12,0);
            P.Ankles[Side].X=Side==(PhaseIndex&1)?10.:-8.;
            const FVector Leg=P.Ankles[Side]-Hip;
            const FVector Pole=FVector::VectorPlaneProject(FVector::ForwardVector,Leg.GetSafeNormal()).GetSafeNormal();
            P.Knees[Side]=Hip+.5*Leg+Pole*FMath::Sqrt(39.5*39.5-.25*Leg.SizeSquared());
        } else if(FootRise) {
            P.Ankles[Side].Z+=FootRise[Side];
            P.Knees[Side]=WalkingKnee(P.Hip+FVector(0,Sign*12,0),P.Ankles[Side]);
        } else if(SectorScale.X>0. || PressZ>0.) {
            // Solve a fixed-length thigh and shin between hip and ankle.
            // As the worker squats the knees move forward, not the feet.
            const double Half=(P.Hip.Z-P.Ankles[Side].Z)*.5;
            P.Knees[Side].Z=P.Ankles[Side].Z+Half;
            P.Knees[Side].X=FMath::Sqrt(39.5*39.5-Half*Half);
        } else if(RoofHeight>0.) {
            // Knees flex toward the load while both soles stay on the board.
            P.Knees[Side].X=5.+(Side==(Sweep>0.)?2.:1.)*FMath::Sin(Stroke);
        }
        if(Farming) {
            // The operation identifies the gesture. No tool or stock is implied.
            const bool Lead=Side==(PhaseIndex&1);
            const double Arc=ReachPhase+(Lead?.42:-.42);
            const double Down=.5-.5*FMath::Cos(Arc);
            const double Out=FMath::Sin(Arc);
            FVector Wrist;
            if(GroundWork) {
                // Pull back through the earth or pinch and lift near a shoot.
                const bool Tend=Operation==Op::Tend;
                const double Lift=1.-FMath::SmoothStep(.09,.78,Down);
                const double Curl=Tend?1.30:.77+Lift*.34;
                Face=FRotationMatrix::MakeFromZX(FVector(FMath::Cos(Curl),0,-FMath::Sin(Curl)),
                    -FVector::UpVector).ToQuat();
                Wrist=FVector(53.+Out*(Tend?3.:9.),Sign*(Tend?10.+6.*Lift:18.),22.);
                Wrist.Z+=.09-Clearance(Wrist,Face,Side)+Lift*(Tend?21.:14.);
            } else if(Operation==Op::Reap) {
                // One arm gathers stems while the other sweeps lower and across.
                Wrist=Lead?FVector(53.+6.*Out,Sign*(22.-26.*Down),57.-15.*Down):
                    FVector(46.+12.*Out,Sign*(16.-9.*Down),81.-19.*Down);
            } else if(Operation==Op::Sow || Operation==Op::Manure) {
                // Cast from close to the body. Spreading takes a wider two-arm pass.
                const double Span=Operation==Op::Manure?35.:Lead?32.:9.;
                Wrist=FVector(32.+Span*Down,Sign*(10.+Span*.8*Down),91.-16.*Down+6.*Out);
            } else if(Operation==Op::Thresh) {
                // Thresh at the reported work position, often back at home.
                Wrist=FVector(46.+14.*Down,Sign*13.,112.-44.*Down);
            } else {
                Wrist=FVector(41.+17.*Down+10.*Out,Sign*(16.-6.*Down),81.-21.*Down+(Lead?0.:6.));
            }
            ReachHand(P,Side,Wrist,0.);
        } else if(LowWork) {
            P.Elbows[Side]=FVector(53+Cycle*5,Sign*22,91);
            P.Hands[Side]=FVector(51+Cycle*9,Sign*13,62+Cycle*7);
        } else if(Craft && CoreScale>0.) {
            // Hold the flat base on the supporting palm. The long finger
            // of the other hand meets the opposite face, then withdraws.
            const bool Lead=Side==(PhaseIndex&1);
            const double Direction=Lead?Sign:-Sign;
            const double Tilt=.65+.08*FMath::Sin(ArcPhase);
            const FVector Normal(0.,Direction*FMath::Sin(Tilt),FMath::Cos(Tilt));
            const FVector Brace(39.+Draw*1.5,-Direction*6.,99.+Draw);
            FVector Target=Brace;
            if(Lead) {
                const double Lift=1.-Draw;
                // Aim the middle fingertip at the centre of the facet.
                // A lateral elbow pole avoids the upstroke flipping the
                // elbow around the shoulder-to-wrist axis.
                const FVector Finger=FVector(.5,-Sign,-.24).GetSafeNormal();
                const FQuat Touch=FRotationMatrix::MakeFromZX(Finger,-Normal).ToQuat();
                Target+=Normal*(2.+4.6*CoreScale)-Touch.RotateVector(FVector(1.8,-Sign*1.08,11.2))+
                    FVector(-5.,Direction*8.,24.)*Lift;
                ReachHand(P,Side,Target,0.,.38,true);
                const FVector Forearm=(P.Hands[Side]-P.Elbows[Side]).GetSafeNormal();
                Face=FRotationMatrix::MakeFromZX(FMath::Lerp(Finger,Forearm,Lift),-Normal).ToQuat();
            } else {
                ReachHand(P,Side,Target,0.,.38);
                Face=FRotationMatrix::MakeFromXZ(Normal,FVector(1.,Direction*.6,0.)).ToQuat();
            }
        } else if(Craft) {
            const bool Lead=Side==(PhaseIndex&1);
            const FVector Target=Lead?
                FVector(30.+15.*Draw,Sign*(21.-12.*Draw),130.-24.*Draw+3.*FMath::Sin(ArcPhase)):
                FVector(43.+2.*Draw,Sign*10.,103.+1.5*Draw);
            ReachHand(P,Side,Target,0.,.38);
            // Turn the bracing palm up and roll the working palm
            // downward towards it. Fingers still follow the forearm.
            Face=FRotationMatrix::MakeFromZX(P.Hands[Side]-P.Elbows[Side],
                FVector(0.,-Sign,Lead?-.8*Draw:.65)).ToQuat();
        } else if(Building || Making) {
            // A bracing arm and a reaching arm. Solve the elbow on the circle
            // between shoulder and wrist so the forearm cannot stretch with the stroke.
            const float Reach=Building?(Side?Cycle:Cycle*.2f):Cycle*.15f;
            FVector Target(49+Reach*10,Sign*13,Building?117-Reach*13:99+Reach*3);
            if(Excavating) {
                // Brace beside the lip, rake loose earth back and lift on return.
                const double Lift=FMath::SmoothStep(.12,.96,.5-.5*FMath::Cos(Stroke));
                const double Curl=Side?FMath::Lerp(1.16,.43,Lift):.11;
                Face=FRotationMatrix::MakeFromZX(FVector(FMath::Cos(Curl),0,-FMath::Sin(Curl)),
                    -FVector::UpVector).ToQuat();
                Target=Side?FVector(51.-5.*Lift,3.+15.*Lift,28.):FVector(41.,-27.,9.);
                const double Touch=Target.Z-Clearance(Target,Face,Side)+.08;
                Target.Z=Side?FMath::Lerp(Touch,28.,Lift):Touch;
            } else if(PressZ>0.) {
                // Smooth upwards against the coat. Peel away on the downstroke
                // while the opposite palm stays planted on the same strip.
                const double Lift=FMath::Max(0.,-FMath::Sin(Stroke));
                Target=Side?FVector(45.-8.*Lift*Lift,16.+4.*FMath::Sin(Stroke),PressZ-10.*FMath::Cos(Stroke)):
                            FVector(45.,-16.,PressZ-3.);
            } else if(RoofHeight>0.) {
                // In worker space the paid strip ends 48 cm ahead. One palm
                // stays planted. Slide the other out, then lift it on return.
                // The sign selects the side with room for a stroke.
                const bool Moving=Side==(Sweep>=0.);
                const double Lift=FMath::Max(0.,-FMath::Sin(Stroke));
                const double Outward=Moving?8.*Lift*Lift:0.;
                const double Along=Moving?Sign*FMath::Lerp(13.5,FMath::Abs(Sweep),.5-.5*FMath::Cos(Stroke)):0.;
                if(SectorScale.X>0.) {
                    // Worker X points inward, opposite the leading radius.
                    // Move around the lip toward the cut, lifting on return.
                    const double Stance=Sweep>0.?-ThatchEave::StanceCm:ThatchEave::StanceCm;
                    const FVector Rim=ThatchEave::AtArc(Stance+Along,SectorScale);
                    Face=Rim.GetSafeNormal2D().Rotation().Quaternion();
                    // The palm braces the rim. Curl the distal joints into
                    // the space above it, leaving less room on steep roofs.
                    // The returning fingers open as the wrist lifts clear.
                    const double RunPerRise=.5*SectorScale.X/SectorScale.Z;
                    const double BendLimit=FMath::Min(.94,1.48*RunPerRise);
                    P.FingerBend[Side]=float(BendLimit*(1.-.92*FMath::SmoothStep(0.,7.,Outward)));
                    Target=FVector(48.+50.*SectorScale.X-Rim.X,-Rim.Y-Stance,
                                   RoofHeight+50.*SectorScale.Z+Rim.Z)-Face.GetAxisX()*(2.+Outward);
                } else {
                    Target=FVector(48,Along,RoofHeight)-Face.GetAxisX()*(2.+Outward);
                    if(Sweep!=0.) Target-=Face.GetAxisZ()*3.;
                }
                if(Moving && Sweep==0.) Target=FVector(28+4*Cycle,17,RoofHeight-13);
            } else if(AtPost) {
                // Brace against the post while the other hand works lower down.
                Target=Side?FVector(38+7*Cycle,5-5*Cycle,104+7*Cycle):FVector(45,0,127);
            }
            const FVector Delta=Target-P.Shoulders[Side];
            const FVector Out=Delta.GetSafeNormal();
            const double Length=FMath::Clamp(Delta.Size(),1.,61.);
            // The sweeping arm faces the shared cut. Bend it down instead
            // of into the other worker's sleeve. Keep the outside brace wide.
            const double Flare=SectorScale.X>0. && Side==(Sweep>0.)?.09:.55;
            const FVector Bend=FVector::VectorPlaneProject(FVector(0,Sign*Flare,-1),Out).GetSafeNormal();
            P.Hands[Side]=P.Shoulders[Side]+Out*Length;
            P.Elbows[Side]=P.Shoulders[Side]+Out*(Length*.5)+Bend*FMath::Sqrt(31.*31.-.25*Length*Length);
        } else if(Eating) {
            const FVector Rest(27.,Sign*10.,103.);
            if(Side) {
                ReachHand(P,Side,Rest,1.);
                P.FingerBend.Y=.25f;
            } else {
                // Lead with the middle finger. Leave room for the upper
                // lip's convex surface and keep the index off the cheek.
                const FQuat Nod(FVector::RightVector,P.LookUp);
                const FVector Lip=P.Head+Nod.RotateVector(FVector(LipDepth+.18,0.,-5.9));
                const FQuat Hold=FQuat(FVector::UpVector,FMath::DegreesToRadians(18.))*FRotationMatrix::MakeFromZX(
                    FVector(-.47,.34,.815),FVector(-.70,.41,-.58)).ToQuat()*
                    FQuat(FVector::RightVector,FMath::DegreesToRadians(-14.));
                const FVector Pad(5.27693,1.37389,8.74637); // validated on exported left hand at .68
                const FVector Target=Lip-Hold.RotateVector(Pad);
                ReachHand(P,Side,FMath::Lerp(Rest,Target,Bite)+FVector(6.,-4.,0.)*FMath::Sin(PI*Bite),1.);
                const FQuat Low=FRotationMatrix::MakeFromZX(FVector(.48,.79,.38),FVector(0.,0.,1.)).ToQuat();
                Face=FQuat::Slerp(Low,Hold,FMath::SmoothStep(.0,.81,Bite));
                // Keep the back of the hand inside the taper of the
                // forearm. Preserve roll and the final fingertip target.
                const FVector Forearm=(P.Hands[Side]-P.Elbows[Side]).GetSafeNormal();
                const FQuat SwingBack=FQuat::FindBetweenNormals(Face.GetAxisZ(),Forearm);
                const double Angle=SwingBack.GetAngle();
                const double Limit=FMath::DegreesToRadians(22.5);
                if(Angle>Limit)
                    Face=FQuat::Slerp(FQuat::Identity,SwingBack,1.-Limit/Angle)*Face;
                P.FingerBend.X=float(.31+.37*Bite);
            }
        }
        if(Resting) {
            P.Knees[Side]=FVector(37,Sign*20,28);
            P.Ankles[Side]=FVector(15,Sign*34,7);
            P.Elbows[Side]=FVector(24,Sign*25,42);
            P.Hands[Side]=FVector(34,Sign*19,30);
        } else if(Sleeping) {
            P.Knees[Side]=FVector(-40,Sign*14,8);
            P.Ankles[Side]=FVector(-80,Sign*14,8);
            P.Elbows[Side]=FVector(25,Sign*34,9);
            P.Hands[Side]=FVector(2,Sign*28,8);
        }
        // Local +X is the palm, +Z the fingers. Free hands follow the
        // forearm, with palms facing the body. Contact hands face the work.
        P.Palms[Side]=((Eating && !Side) || Craft || GroundWork || Excavating || RoofHeight>0. || PressZ>0. || AtPost)?Face:
            FRotationMatrix::MakeFromZX(P.Hands[Side]-P.Elbows[Side],FVector(0,-Sign,0)).ToQuat();
        if(CarryWidth>0 && (Walking || Action==w::PersonAction::Idle || Making)) HoldBundle(P,Side,CarryWidth);
        P.Silhouette[Side*2].Fit(P.Hip+FVector(0,Sign*12,0),P.Ankles[Side],.13);
        P.Silhouette[Side*2+1].Fit(P.Shoulders[Side],P.Hands[Side],.11);
    }
    return P;
}
}

void AObserverScene::QueryCarry(uint64 Resident) {
    flatbuffers::FlatBufferBuilder B;
    auto Body=w::CreateGetPerson(B,Resident,0);
    B.Finish(w::CreateQuery(B,w::QueryBody::GetPerson,Body.Union()));
    Session.Send(B,true);
}

void AObserverScene::RefreshCarriedGoods() {
    const double Now=FPlatformTime::Seconds();
    if(Now-LastCarryQuery<.5 || People.IsEmpty()) return;
    LastCarryQuery=Now;
    int32 Requested=0;
    // Rotate through the population so a busy neighbourhood cannot starve later residents.
    for(int32 Visited=0;Visited<People.Num() && Requested<64;++Visited) {
        CarryQueryCursor%=People.Num();
        const FWalker& Person=People[CarryQueryCursor];
        CarryQueryCursor=(CarryQueryCursor+1)%People.Num();
        if(FVector2D::DistSquared(Person.Pos,FVector2D(Focus.X/100,Focus.Y/100))>FMath::Square(180.)) continue;
        QueryCarry(Person.Id);
        ++Requested;
    }
}

bool AObserverScene::CheckCrowdLoads() const {
    int32 Eligible=0,ReceivedLoads=0;
    for(const FWalker& Person:People) {
        if(FVector2D::DistSquared(Person.Pos,FVector2D(Focus.X/100,Focus.Y/100))>FMath::Square(180.)) continue;
        ++Eligible;
        if(const auto* Item=Carried.Find(Person.Id); Item && FMath::IsFinite(Item->Kg) &&
            Item->Kg>=Item->WaterL && Item->WaterL>=0.f) ++ReceivedLoads;
    }
    const bool Valid=Eligible>64 && ReceivedLoads==Eligible;
    UE_LOG(LogTemp,Display,TEXT("TCE_CROWD_LOADS_%s eligible=%d received=%d"),
        Valid?TEXT("OK"):TEXT("FAILED"),Eligible,ReceivedLoads);
    return Valid;
}

void AObserverScene::FHomeArea::AddSleepingPlaces() {
    Prepared=true;
    if(Out.IsNearlyZero()) return;
    // If sleeping neighbours block the usual positions, look for clear
    // floor elsewhere. Keep the approach to the door open all the way in.
    for(double RadiusM:{.98,2.46,3.06}) {
        if(RadiusM>Radius-.48) break;
        const int32 Count=FMath::FloorToInt(UE_PI/FMath::Asin(.45/RadiusM));
        for(int32 I=1;I<Count;++I) {
            const FVector2D Direction=Out.GetRotated(360.*I/Count);
            const FVector2D Root=Centre+Direction*RadiusM;
            if(Obstacles.ContainsByPredicate([&](const FVector& Obstacle) {
                return FVector2D::DistSquared(Root,FVector2D(Obstacle))<Obstacle.Z*Obstacle.Z;
            })) continue;
            Places.Add(FHomePlace{Root,-Direction});
        }
    }
    Upright=Places.Num();
    // Parallel body capsules on the clear ground to either side of the
    // entrance. Reserve the centre for circulation and unresolved poses.
    // A 58 cm half-segment with a 45 cm radius includes heels and hands.
    const FVector2D Across(-Out.Y,Out.X);
    const double Inner=FMath::Min(4.,Radius-.48);
    for(double X=.96;X<Inner;X+=.96) {
        const double Run=FMath::Sqrt(Inner*Inner-X*X)-.58;
        if(Run<0.) break;
        for(int Side:{-1,1}) {
            const FVector2D Row=Centre+Across*(X*Side);
            auto Try=[&](double Y) {
                const FHomePlace Place{Row+Out*Y,-Out,.58};
                for(const FVector& Obstacle:Obstacles) {
                    const FVector2D D=FVector2D(Obstacle)-Place.Root;
                    const double Along=FMath::Clamp(D|Out,-.58,.58);
                    if((D-Out*Along).SizeSquared()<Obstacle.Z*Obstacle.Z) return;
                }
                Places.Add(Place);
            };
            if(Run>=1.06) {Try(-1.06);Try(1.06);}
            else Try(0.);
        }
    }
}

void AObserverScene::ResolveHomePlaces() {
    CSV_SCOPED_TIMING_STAT_GLOBAL(TCEHomePlaces);
    for(auto& Home:HomeAreas) Home.Occupied.Reset();
    HomeUnplaced=HomeSleepUnplaced=HomeRetained=0;
    HasIndoorBuilders=false;
    TArray<int32> Awake,Sleepers;
    for(int32 Index=0;Index<People.Num();++Index) {
        auto& Person=People[Index];
        Person.HomeArea=Person.HomeSlot=INDEX_NONE;
        Person.SiteDistanceM=-1.;
        Person.RiseStart=-1;
        Person.Rise=1;
        if(WorkSiteRev!=BuildingRev || Person.Trip || Person.BlockUntilMinute) continue;
        const auto Action=w::PersonAction(Person.Action);
        // A household can already be working before its first booked
        // repair identifies a component. Keep distinct places in the room
        // until the kernel supplies a matching physical station.
        if(Person.WorkBuilding) {
            const auto* View=SiteViews.Find(Person.WorkBuilding);
            if(Person.Asleep || Action!=w::PersonAction::Building || !View) continue;
            // Older snapshots can report a work step at a different address.
            // Respect both addresses. Only the current one can provide a floor.
            Person.SiteDistanceM=FVector2D::Distance(Person.Pos,View->Centre*.01);
            if(!Person.AwayFromSite() && (!View->Roofed || WorkSites.Contains(Person.WorkBuilding))) continue;
        } else if(!Person.Asleep && Action!=w::PersonAction::Idle && Action!=w::PersonAction::Resting &&
           Action!=w::PersonAction::Eating && Person.Operation!=w::FarmOperation::Thresh) continue;
        for(auto It=HouseholdAreas.CreateConstKeyIterator(Person.Household);It;++It) {
            auto& Home=HomeAreas[It.Value()];
            if(Person.WorkBuilding && !Person.AwayFromSite() && Person.WorkBuilding!=Home.Building) continue;
            if(FVector2D::DistSquared(Home.Centre,Person.Pos)>.01) continue;
            if(Person.Asleep && !Home.Prepared) Home.AddSleepingPlaces();
            Person.HomeArea=It.Value();
            (Person.Asleep?Sleepers:Awake).Add(Index);
            break;
        }
    }
    if(WorkSiteRev!=BuildingRev) return;
    // Reuse valid positions before filling vacancies. Resolve the larger
    // sleeping footprints first so a waking neighbour cannot displace them.
    TMap<uint64,FResidentPlace> Next;
    Next.Reserve(Sleepers.Num()+Awake.Num());
    auto Assign=[&](const TArray<int32>& Residents,bool Retain) {
        for(int32 Index:Residents) {
            auto& Person=People[Index];
            if(Person.HomeSlot!=INDEX_NONE) continue;
            auto& Home=HomeAreas[Person.HomeArea];
            const auto* Old=Retain?PreviousPlaces.Find(Person.Id):nullptr;
            if(Retain && (!Old || Old->Building!=Home.Building || (Person.Asleep && !Old->Sleeping))) continue;
            // A waking resident can sit up and stand on the same patch of floor.
            // Keep the full sleeping footprint clear until the rise has finished.
            if(Person.WorkBuilding && Old && Old->InRow) continue;
            const bool FromSleep=Old && Old->InRow && !Person.Asleep;
            const bool UseRow=Person.Asleep || FromSleep;
            if(FromSleep && !Home.Prepared) Home.AddSleepingPlaces();
            const double Start=FromSleep && !Still && Speed<=BaseSpeed*2. ?
                (Old->Sleeping?GestureMinute:Old->RiseStart):-1.;
            if(!Person.Asleep && !Home.Prepared && Home.Occupied.Num()>=Home.Primary)
                Home.AddSleepingPlaces();
            const int32 Count=UseRow?Home.Places.Num()-Home.Upright:Home.Upright;
            for(int32 I=0;I<Count;++I) {
                const bool Extra=!UseRow && I>=Home.Primary;
                const int32 First=UseRow?Home.Upright:Extra?Home.Primary:0;
                const int32 Span=UseRow?Count:Extra?Count-Home.Primary:Home.Primary;
                // Use both sides of the free spoke nearest the door first.
                const int32 Slot=Person.WorkBuilding && !Extra?
                    (I%2?Span-1-I/2:I/2):First+(Person.Id+I)%Span;
                auto Place=Home.Places[Slot];
                if(Old && !Place.Root.Equals(Old->Root,.001)) continue;
                if(FromSleep && (Start<0. || GestureMinute-Start>=RiseMinutes)) Place.HalfLength=0.;
                const bool Taken=Home.Occupied.ContainsByPredicate([&](const FHomePlace& Used) {
                    const FVector2D D=Place.Root-Used.Root;
                    const double Half=Place.HalfLength+Used.HalfLength;
                    // All non-degenerate segments are parallel to the door.
                    return (D-Home.Out*FMath::Clamp(D|Home.Out,-Half,Half)).SizeSquared()<.90*.90;
                });
                if(Taken) continue;
                Person.HomeSlot=Slot;
                HasIndoorBuilders |= Person.WorkBuilding && !Person.AwayFromSite();
                Home.Occupied.Add(Place);
                if(FromSleep && Place.HalfLength>0.) Person.RiseStart=Start;
                Next.Add(Person.Id,FResidentPlace{Home.Building,Place.Root,Person.Asleep,UseRow,Person.RiseStart});
                HomeRetained+=Retain;
                break;
            }
            if(!Retain && Person.HomeSlot==INDEX_NONE) {
                Person.HomeArea=INDEX_NONE;
                ++HomeUnplaced;
                HomeSleepUnplaced+=Person.Asleep;
            }
        }
    };
    Assign(Sleepers,true); Assign(Sleepers,false);
    Assign(Awake,true); Assign(Awake,false);
    PreviousPlaces=MoveTemp(Next);
}

// Sit back toward the heels for the bottom of a fresh coat. Keep
// the whole 20 cm stroke in reach without lengthening the forearm.
static double KneelingHipZ(double HeightCm) {
    return FMath::Min(33.,HeightCm+3.);
}

double AObserverScene::FWorkContact::HipDrop() const {
    if(Excavation!=INDEX_NONE) return 56.;
    if(Wall!=INDEX_NONE) return PressZ<55.?83.-KneelingHipZ(PressZ):FMath::Clamp(115.-PressZ,0.,54.);
    const double Squat=SectorScale.X>0.?ThatchEave::HipDrop(ReachZ):0.;
    return Bay?FMath::Max(Squat,-FMath::Min(FootRise[0],FootRise[1])):Squat;
}

// Several people can report one exact plot centre. Keep the arrival point
// free and preserve working space when another resident joins or leaves.
void AObserverScene::ResolveFieldPlaces() {
    TMap<uint64,uint64> Taken;
    TMultiMap<uint64,FVector2D> Reserved;
    TMap<uint64,FFieldPlace> Next;
    const bool Continuous=Minute>=LastCrowdMinute && Minute<=LastCrowdMinute+1. &&
        (Paused || (!Still && Speed>0 && Speed<=BaseSpeed));
    if(!Continuous) FieldArrivals.Reset();
    for(bool Retain:{true,false}) for(const auto& P:People) {
        if(!P.WorkField || P.Operation==w::FarmOperation::Thresh || Next.Contains(P.Id)) continue;
        const int32* Index=FieldById.Find(P.WorkField);
        if(!Index) continue;
        const FBox2D& Bounds=FieldPresentations[*Index].Bounds;
        const FVector2D Centre=Bounds.GetCenter();
        if(!Centre.Equals(P.Pos,.01)) continue;
        const auto* Old=Retain?FieldPlaces.Find(P.Id):nullptr;
        if(Retain && (!Old || Old->Plot!=P.WorkField)) continue;
        const FVector2D From=FVector2D(LastPositions.FindRef(P.Id))*.01;
        const bool Arriving=!Retain && Continuous && !Still && LastWalkers.Contains(P.Id) &&
            Bounds.ExpandBy(-.5).IsInside(From) && FVector2D::Distance(From,Centre)<1. &&
            FVector2D::DistSquared(From,FVector2D(Focus)*.01)<6400.;
        uint64& Mask=Taken.FindOrAdd(P.WorkField);
        for(int32 I=0;I<(Retain?1:Arriving?96:48);++I) {
            const int32 Slot=Retain?Old->Slot:I%48;
            const uint64 Bit=uint64(1)<<Slot;
            if(Mask&Bit) continue;
            // Work along the same X direction as clearing and cutting. Fill
            // adjacent two-metre strips first, leaving the centre for arrivals.
            const int32 R=Slot<8?1:Slot<24?2:3;
            const int32 K=Slot-4*R*(R-1);
            const int32 Along=K%(2*R);
            const int32 J=(Along&1)?-(Along+1)/2:Along/2;
            const FVector2D WorkCell=K<2*R?FVector2D(J,-R):K<4*R?FVector2D(-J,R):
                K<6*R?FVector2D(R,J):FVector2D(-R,-J);
            // Stable offsets within each cell keep neighbouring bases at
            // least 1.6 m apart regardless of arrival order.
            FRandomStream Stance(int32(HashCombineFast(GetTypeHash(P.WorkField),GetTypeHash(P.Id))));
            const double DX=Stance.FRandRange(-.20f,.20f);
            const double DY=Stance.FRandRange(-.20f,.20f);
            const FVector2D Root=Centre+WorkCell*2.+FVector2D(DX,DY);
            if(!Bounds.ExpandBy(-1.).IsInside(Root)) continue;
            // Check the entire approach, including the diagonal past an
            // occupied row. Never animate through a neighbour if all paths
            // are obstructed. Fall back to the ordinary static allocation.
            const bool Approach=Arriving && I<48;
            if(Approach) {
                const FVector2D Path=Root-From;
                bool Clear=Path.SizeSquared()>1. && Path.SizeSquared()<81.;
                for(auto It=Reserved.CreateConstKeyIterator(P.WorkField);It && Clear;++It) {
                    const double T=FMath::Clamp(((It.Value()-From)|Path)/Path.SizeSquared(),0.,1.);
                    Clear=FVector2D::DistSquared(It.Value(),From+Path*T)>=1.6*1.6;
                }
                if(!Clear) continue;
            }
            Mask|=Bit;
            Reserved.Add(P.WorkField,Root);
            const float WorkYaw=float(Stance.FRandRange(-22.f,22.f));
            Next.Add(P.Id,FFieldPlace{P.WorkField,Slot,Root,WorkYaw});
            if(Approach) {
                const double Distance=FVector2D::Distance(From,Root);
                ArrivalSamples.Remove(P.Id);
                auto& Arrival=FieldArrivals.Add(P.Id);
                auto& Walk=Arrival.Walk;
                Walk=FShortWalk{P.Id,0,From,Root,From,FVector2D::ZeroVector,
                    BuildingMinute,1.,Minute,true};
                Walk.StartYaw=LastFacing.FindRef(P.Id);
                Walk.BeginTurn();
                const double Pivot=FMath::Abs(Walk.TurnDegrees)/300.;
                Walk.Duration=Pivot+Distance/2.45;
                Walk.TurnShare=Pivot/Walk.Duration;
                Walk.Departure=Walk.TurnShare;
                Arrival.Turn=FMath::FindDeltaAngleDegrees(Walk.StartYaw+Walk.TurnDegrees,double(WorkYaw));
                Arrival.Finish=Walk.Seen+Walk.Duration+FMath::Abs(Arrival.Turn)/280.;
                Arrival.End=Arrival.Finish+(P.FarmDrop()>30.?.55:.38);
            }
            break;
        }
    }
    for(auto It=FieldArrivals.CreateIterator();It;++It) {
        const auto* Place=Next.Find(It.Key());
        if(!Place || !Place->Root.Equals(It.Value().Walk.To,.001) || BuildingMinute>It.Value().End+.2)
            It.RemoveCurrent();
    }
    FieldPlaces=MoveTemp(Next);
}

// At one shared address the kernel can change activity without a trip.
// Only interpolate two observed places at the same standing dwelling.
const AObserverScene::FYardWalk* AObserverScene::YardWalk(uint64 Id) const {
    if(YardWalks.IsEmpty()) return nullptr;
    const auto* R=YardWalks.Find(Id);
    return R && R->Minute<R->Move.End?R:nullptr;
}

double AObserverScene::FYardWalk::DeckWeight(const FVector2D& At) const {
    if(Stance.Bay) return 0.;
    const FVector2D D=At-Stance.Root;
    if(FMath::Abs(D^Out)>.35 || (D|Out)<-.2) return 0.;
    // The last support is 39.5 cm beyond the initial stance.
    return 1.-FMath::SmoothStep(.395,.70,D|Out);
}

void AObserverScene::ResolveReturns() {
    if(WorkSiteRev!=BuildingRev || Minute<LastCrowdMinute || Minute>LastCrowdMinute+1. ||
       (!Paused && (Still || !(Speed>0. && Speed<=BaseSpeed)))) {
        YardWalks.Reset();
        return;
    }
    if(YardWalks.IsEmpty() && WorkContacts.IsEmpty()) return;
    TSet<uint64> Active;
    for(const auto& P:People) {
        if(P.HomeArea==INDEX_NONE || P.Action!=uint8(w::PersonAction::Eating) || P.Asleep ||
           P.Trip || P.WorkBuilding || P.BlockUntilMinute || Carried.FindRef(P.Id).Kg>.01f) continue;
        const auto& H=HomeAreas[P.HomeArea];
        const auto& Target=H.Places[P.HomeSlot].Root;
        const auto* Entry=Entrances.Find(H.Building);
        if(!Entry || !Entry->Round || H.Out.IsNearlyZero() ||
           FVector2D::Distance(Entry->Door*.01,H.Centre)<1.5) continue;
        const FVector2D Door=Entry->Door*.01;
        if(const auto* R=YardWalks.Find(P.Id)) {
            const auto& Walk=R->Move.Walk;
            if(!Walk.Outbound && R->Minute<R->Move.End && Walk.Building==H.Building && Walk.To.Equals(Target,.001) &&
               Walk.Door.Equals(Door,.001)) Active.Add(P.Id);
            continue;
        }
        const auto* Pair=RepairPairs.Find(H.Building);
        const auto* Old=WorkContacts.Find(P.Id);
        const auto* Last=LastPositions.Find(P.Id);
        if(Still || !Old || !Last || Old->Hand==INDEX_NONE || !Old->Sweep) continue;
        if(Old->Bay) {
            if(Old->GroundBuilding!=H.Building || Old->Board!=INDEX_NONE ||
               !FVector2D(*Last).Equals(Old->Root*100.,.1)) continue;
        } else if(!Pair || (Pair->Near!=P.Id && Pair->Far!=P.Id) || Old->Board==INDEX_NONE ||
                  !Last->Equals(FVector(Old->Root*100.,Old->DeckZ),.1)) continue;
        if(PlanYardWalk(P,H,Target,*Old,Last->Z,false)) Active.Add(P.Id);
    }
    for(auto It=YardWalks.CreateIterator();It;++It)
        if(!It.Value().Move.Walk.Outbound && !Active.Contains(It.Key())) It.RemoveCurrent();
}

// Both directions use the same measured door, eave, support and tree detours.
// Build the route out from the stance so the last step onto a plank follows
// the same normal as the first step down.
bool AObserverScene::PlanYardWalk(const FWalker& P,const FHomeArea& H,FVector2D Target,
                                  const FWorkContact& Stance,double SupportZ,bool Outbound) {
    const auto* Entry=Entrances.Find(H.Building);
    if(!Entry || !Entry->Round || H.Out.IsNearlyZero() ||
       FVector2D::Distance(Entry->Door*.01,H.Centre)<1.5) return false;
    const FVector2D Door=Entry->Door*.01;
    const FVector2D Out=-Stance.Axis;
    const FVector2D Start=Stance.Root;
    const double Drop=Stance.DeckZ-DisplayedGround(Start.X+Out.X*.7,Start.Y+Out.Y*.7)*100.;
    if(!Stance.Bay && (Drop<0. || Drop>36.)) return false;
    FLocalArrival Move;
    auto& W=Move.Walk;
    W=FShortWalk{P.Id,H.Building,Start,Target,Door,FVector2D::ZeroVector,BuildingMinute,1.,Minute,true};
    auto Add=[&](FVector2D At) {
        const double D=W.Route.IsEmpty()?0.:W.Length()+FVector2D::Distance(FVector2D(W.Route.Last()),At);
        W.Route.Emplace(At,D);
    };
    Add(Start);
    const FVector2D Landing=Start+Out*.94;
    Add(Landing);
    // Platform workers leave on their own side. On the ground the stance
    // offset serves the reaching hand, so take the shorter arc to the door.
    const FVector2D Ray=Landing-H.Centre;
    const double Bearing=FMath::RadiansToDegrees(FMath::Atan2(Out^Ray,Out|Ray));
    const double Side=(Out^Ray)>0.?1.:-1.;
    double Arc=FMath::RadiansToDegrees(FMath::Atan2(Ray^H.Out,Ray|H.Out));
    if(!Stance.Bay && Arc*Side<0.) Arc+=360.*Side;
    const int32 Segments=FMath::CeilToInt(FMath::Abs(Arc)/5.);
    // Pass between the wall and woody stems in the visible yard. Keep
    // the landing and door approach straight. The lowest adult headroom
    // is under the roof, so leave at least 52 cm beyond the roof edge.
    TArray<FViewObstacle> Stems;
    GatherStems(H.Centre*100.,Ray.Size()*100.+160.,Stems);
    const double Inset=FMath::Max(0.,Ray.Size()-Entry->Extent.X*.01-.52);
    // A neighbour can stand closer than the outer walking arc. Bound
    // the radial distance by its projected eaves before fitting the
    // camera. Keep this local to the yard, without changing a trip.
    TArray<FViewObstacle,TInlineAllocator<8>> Neighbours;
    const double Range=Ray.Size()*100.;
    for(const auto& Pair:Entrances) {
        const auto& E=Pair.Value;
        if(Pair.Key!=H.Building &&
           FVector2D::DistSquared(E.Centre,H.Centre*100.)<FMath::Square(Range+E.Extent.Size()+150.))
            Neighbours.Add(FViewObstacle{E.Centre,E.Along,E.Extent,E.Round,false});
    }
    double Detour=0.;
    for(int32 I=1;I<=Segments;++I) {
        const FVector2D Radial=Ray.GetRotated(Arc*I/Segments);
        const FVector2D At=H.Centre+Radial;
        double Bend=0.;
        for(const auto& Stem:Stems) {
            const FVector2D D=Stem.Centre*.01-H.Centre;
            const double Space=D.Size()-Ray.Size()-Stem.Trunk*.01;
            if(Space>=1.15 || Space<-.48) continue;
            const double Across=FVector2D::Distance(Radial,D.GetSafeNormal()*Ray.Size());
            Bend=FMath::Max(Bend,FMath::Min(Inset,1.15-Space)*(1.-FMath::SmoothStep(.25,2.6,Across)));
        }
        // Soften the bend before the closest approach. A hard clip
        // against a padded circle leaves a corner at both tangents.
        const FVector2D Direction=Radial.GetSafeNormal();
        for(const auto& E:Neighbours) {
            const double Gap=E.Limit(H.Centre*100.,Direction,Range+150.,0.)-Range;
            const double Shift=Inset*(1.-FMath::SmoothStep(65.,150.,Gap));
            Bend=FMath::Max(Bend,Shift);
        }
        const double ToEnd=FMath::Min(I,Segments-I)*FMath::DegreesToRadians(FMath::Abs(Arc))*Ray.Size()/Segments;
        Bend*=FMath::SmoothStep(0.,2.4,ToEnd);
        Detour=FMath::Max(Detour,Bend);
        Add(At-Radial.GetSafeNormal()*Bend);
    }
    if(ReturnTrace.Id==P.Id) ReturnTrace.Detour=Detour*100.;
    Add(Door);
    const double DoorDistance=W.Length();
    Add(Door-H.Out*.76);
    Add(Target);
    if(W.Length()>30.) return false;
    if(Outbound) {
        W.Outbound=true;
        Swap(W.From,W.To);
        const double Length=W.Length();
        Algo::Reverse(W.Route);
        for(auto& Point:W.Route) Point.Z=Length-Point.Z;
    }
    W.StartYaw=LastFacing.FindRef(P.Id);
    W.BeginTurn();
    const double Pivot=FMath::Abs(W.TurnDegrees)/205.;
    W.Duration=Pivot+W.Length()/1.34;
    W.TurnShare=Pivot/W.Duration;
    W.Departure=W.TurnShare;
    if(Outbound) {
        // Keep a common speed and stagger crossings at the narrow opening.
        // The queue is presentation only and cannot extend an activity.
        const double Crossing=Pivot+(W.Length()-DoorDistance)/1.34;
        for(const auto& Pair:YardWalks) {
            const auto& Other=Pair.Value;
            const auto& Path=Other.Move.Walk;
            if(Path.Outbound && Path.Building==W.Building && Other.Minute<Other.Move.End) {
                const double Ahead=Path.Seen+Path.Duration-Other.DoorDistance/1.34-Other.Minute;
                W.Seen=FMath::Max(W.Seen,BuildingMinute+Ahead+1.25-Crossing);
            }
        }
    } else W.Seen+=FYardWalk::Release;
    const FVector2D Final=W.Tangent(1.),In=Outbound?Stance.Axis:H.Centre-Target;
    Move.Turn=FMath::RadiansToDegrees(FMath::Atan2(Final^In,Final|In));
    Move.Finish=W.Seen+W.Duration+FMath::Abs(Move.Turn)/225.;
    Move.End=Move.Finish+(Outbound?FYardWalk::Release:.56);
    YardWalks.Add(P.Id,FYardWalk{MoveTemp(Move),Out,SupportZ,DoorDistance,Arc+Bearing,
        BuildingMinute,GestureMinute,Stance,BuildingMinute});
    return true;
}

void AObserverScene::ResolveApproaches() {
    TSet<uint64> Active;
    TMap<uint64,uint64> Next;
    const bool Continuous=Minute>=LastCrowdMinute && Minute<=LastCrowdMinute+1. &&
        (Paused || (!Still && Speed>0 && Speed<=BaseSpeed));
    for(const auto& P:People) {
        if(!P.WorkBuilding || P.Asleep || P.Trip || P.BlockUntilMinute ||
           P.Action!=uint8(w::PersonAction::Building)) continue;
        if(P.HomeArea!=INDEX_NONE) {
            if(!P.AwayFromSite()) Next.Add(P.Id,P.WorkBuilding);
            continue;
        }
        const auto* Site=WorkSites.Find(P.WorkBuilding);
        const auto* Work=WorkContacts.Find(P.Id);
        if(!Continuous || !Site || Site->RimOut.IsZero() || !Work || !Work->Sweep ||
           Carried.FindRef(P.Id).Kg>.01f) continue;
        if(const auto* R=YardWalks.Find(P.Id)) {
            const auto& W=R->Move.Walk;
            const auto* Entry=Entrances.Find(P.WorkBuilding);
            if(W.Outbound && R->Minute<R->Move.End && W.Building==P.WorkBuilding &&
               Entry && Entry->Door.Equals(W.Door*100.,.1) && W.To.Equals(Work->Root,.001) &&
               R->Stance.Bay==Work->Bay && FMath::Abs(Work->DeckZ-R->Stance.DeckZ)<.1)
                Active.Add(P.Id);
            continue;
        }
        const auto* Last=LastPositions.Find(P.Id);
        if(!Last || Still || IndoorBuilders.FindRef(P.Id)!=P.WorkBuilding) continue;
        for(auto It=HouseholdAreas.CreateConstKeyIterator(P.Household);It;++It) {
            const auto& Home=HomeAreas[It.Value()];
            if(Home.Building!=P.WorkBuilding) continue;
            const FVector2D Place=FVector2D(*Last)*.01;
            if(!Home.Places.ContainsByPredicate([&](const FHomePlace& At){return At.Root.Equals(Place,.001);})) break;
            const double Z=Work->Bay?DisplayedGround(Work->Root.X,Work->Root.Y)*100.:Work->DeckZ;
            if(PlanYardWalk(P,Home,Place,*Work,Z,true)) Active.Add(P.Id);
            break;
        }
    }
    IndoorBuilders=MoveTemp(Next);
    for(auto It=YardWalks.CreateIterator();It;++It)
        if(It.Value().Move.Walk.Outbound && !Active.Contains(It.Key())) It.RemoveCurrent();
}

// A complete thatch rim repeats every eight chords. Work from the ground
// beside the staging only where both feet fit and the installed edge is
// within reach. The two board places and any unfinished skin stay separate.
bool AObserverScene::FitGroundRepair(const FWalker& Person,const FWorkSite& Site,int32 Bay,
                                    TMultiMap<uint64,FVector2D>& Taken) {
    const auto* Entry=Entrances.Find(Person.WorkBuilding);
    if(!Entry || Site.RimOut.IsZero() || !RoofMembers.IsValidIndex(Site.Panel)) return false;
    const auto& Panel=RoofMembers[Site.Panel].Built;
    const double Size=FMath::Clamp(Person.Age/16.f,.45f,1.f);
    const FVector2D Out=FVector2D(Site.RimOut).GetRotated(Bay*22.5);
    const FVector2D Axis=-Out, Right(-Axis.Y,Axis.X);
    const double Side=Bay>0?-1.:1.;
    const FVector2D Root=FVector2D(Panel.GetLocation())+
        Out*(50.*Panel.GetScale3D().X+48.*Size)+Right*(Side*ThatchEave::StanceCm*Size);
    const FVector2D DoorAxis=FVector2D(FRotator(0.,Entry->Heading,0.).Vector());
    const FVector2D DoorDelta=Root-Entry->Door;
    if((DoorDelta|DoorAxis)>-60. && FMath::Abs(DoorDelta^DoorAxis)<115.) return false;
    FTransform Board;
    if(!Decks->GetInstanceTransform(Site.Board,Board,true)) return false;
    // Both boards run along the same cap. Leave room for the ends and
    // the residents stepping off the outer plank.
    const FVector2D BoardDelta=Root-FVector2D(Board.GetLocation());
    const FVector2D Normal(Site.RimOut);
    if(FMath::Abs(BoardDelta^Normal)<128. && FMath::Abs(BoardDelta|Normal)<140.) return false;
    for(auto It=Taken.CreateConstKeyIterator(Person.WorkBuilding);It;++It)
        if(FVector2D::DistSquared(Root,It.Value())<FMath::Square(95.)) return false;

    FWorkContact Work{Root*.01,Axis};
    const double Floor=DisplayedGround(Work.Root.X,Work.Root.Y)*100.;
    Work.ReachZ=(Panel.GetLocation().Z-50.*Panel.GetScale3D().Z-Floor)/Size;
    Work.SectorScale=Panel.GetScale3D()/Size;
    if(Work.ReachZ<78. || Work.ReachZ>155. || Work.SectorScale.X<2.6) return false;
    for(double Sign:{-1.,1.}) {
        const FVector2D Foot=Work.Root+(Axis*6.+Right*(Sign*12.))*(.01*Size);
        const double Rise=(DisplayedGround(Foot.X,Foot.Y)*100.-Floor)/Size;
        if(FMath::Abs(Rise)>3.5) return false;
    }
    Work.Sweep=-Side*26.;
    Work.Bay=Bay;
    Work.GroundBuilding=Person.WorkBuilding;
    WorkContacts.Add(Person.Id,Work);
    Taken.Add(Person.WorkBuilding,Root);
    return true;
}

// Several gatherers may share a patch centre for hours. Allocate a
// working stance once per snapshot, retaining it as neighbours leave.
// Positions remain metres. No changes to trips, stores or work rates.
void AObserverScene::ResolveHarvestPlaces() {
    if(Heights.IsEmpty() || WaterClasses.IsEmpty() || Cell<=0.) { HarvestPlaces.Reset(); return; }
    TMap<FVector2D,TArray<uint64>> Groups;
    TMap<uint64,FHarvestPlace> Next;
    for(const auto& P:People) {
        if(P.Asleep || P.WorkField || P.WorkBuilding || P.HomeArea!=INDEX_NONE || P.BlockUntilMinute) continue;
        const auto* Old=HarvestPlaces.Find(P.Id);
        if(P.Trip) {
            // Only carry over the departure we actually saw. A changed
            // route, short door crossing or subsequent trip owns its path.
            if(Old && (!Old->Trip || (P.Trip==Old->Trip && P.Rev==Old->Revision)) &&
               !P.Rev && !ShortWalks.Contains(P.Trip) && P.Action==uint8(w::PersonAction::Walking)) {
                const auto* Path=Trips.Find(P.Trip);
                if(!Path || (Path->Minutes.Last()>=1. &&
                    Old->Source.Equals(FVector2D(Path->XY[0],Path->XY[1]),.01)))
                    Next.Add(P.Id,FHarvestPlace{Old->Source,Old->Offset,P.Trip,P.Rev});
            }
        } else if(P.Action==uint8(w::PersonAction::Gathering)) {
            Groups.FindOrAdd(P.Pos).Add(P.Id);
        }
    }
    constexpr double Pitch=1.34;
    for(auto& Group:Groups) {
        const FVector2D Source=Group.Key;
        auto& Crew=Group.Value;
        if(Crew.Num()==1 && !HarvestPlaces.Contains(Crew[0])) continue;
        // Keep the ring inside the patch cell. Reject water, construction
        // and excessive relief. Bound the search even for very large crews.
        const double Radius=FMath::Min(5.7,double(Cell)*.46);
        const double Z=DisplayedGround(Source.X,Source.Y);
        const FBox2D Area(Source-FVector2D(Radius+.6),Source+FVector2D(Radius+.6));
        auto Blocks=[&](const FBox2D& Plot){return Plot.Intersect(Area);};
        if(BuildingPlots.ContainsByPredicate(Blocks) || FieldPlots.ContainsByPredicate(Blocks) ||
           EarthworkPlots.ContainsByPredicate(Blocks)) continue;
        auto Safe=[&](FVector2D Offset) {
            const auto At=Source+Offset;
            const int32 X=FMath::FloorToInt(At.X/Cell),Y=FMath::FloorToInt(At.Y/Cell);
            return X>=0 && X<Width && Y>=0 && Y<Height && WaterClasses.IsValidIndex(Y*Width+X) &&
                !WaterClasses[Y*Width+X] && FMath::Abs(DisplayedGround(At.X,At.Y)-Z)<.25;
        };
        Crew.Sort();
        TArray<FVector2D,TInlineAllocator<64>> Taken;
        for(uint64 Id:Crew) {
            const auto* Old=HarvestPlaces.Find(Id);
            if(Old && !Old->Trip && Old->Source==Source && Safe(Old->Offset)) {
                Next.Add(Id,*Old);
                Taken.Add(Old->Offset);
            }
        }
        int32 First=0;
        auto Offer=[&](FVector2D Offset) {
            while(First<Crew.Num() && Next.Contains(Crew[First])) ++First;
            if(First>=Crew.Num() || Taken.Contains(Offset) || !Safe(Offset)) return;
            Next.Add(Crew[First++],FHarvestPlace{Source,Offset});
        };
        Offer(FVector2D::ZeroVector);
        for(int32 Ring=1;First<Crew.Num() && Ring*Pitch<=Radius;++Ring) {
            const int32 Count=6*Ring;
            for(int32 I=0;I<Count && First<Crew.Num();++I) {
                const double A=2.*UE_DOUBLE_PI*(I+.31*Ring)/Count;
                Offer(FVector2D(FMath::Cos(A),FMath::Sin(A))*(Ring*Pitch));
            }
        }
    }
    HarvestPlaces=MoveTemp(Next);
}

// No walls or interior yet. A trip and an outdoor job can refer to the
// same claim. Reserve room for the arrivals on its approach side, then
// keep each place through unloading, a new job or the next departure.
void AObserverScene::ResolvePlotPlaces() {
    if(OpenPlots.IsEmpty() || Heights.IsEmpty() || WaterClasses.IsEmpty() ||
       WorkSiteRev!=BuildingRev || Cell<=0.) { PlotPlaces.Reset(); return; }
    struct FVisit {
        const FWalker* Person;
        const FOpenPlot* Plot;
        bool Inbound;
        FVector2D Approach;
    };
    TMap<FVector2D,TArray<FVisit>> Groups;
    for(const auto& P:People) {
        if(P.Asleep || P.WorkField || P.HomeArea!=INDEX_NONE || P.BlockUntilMinute ||
           P.Rev || !OpenPlots.Contains(P.Household) || WaitingPlaces.Contains(P.Id)) continue;
        const auto* Path=P.Trip?Trips.Find(P.Trip):nullptr;
        if(P.Trip && (ShortWalks.Contains(P.Trip) || P.Action!=uint8(w::PersonAction::Walking) ||
           (Path && (Path->Rev || Path->Minutes.Last()<1. || Path->XY.Num()<4)))) continue;
        if(!P.Trip && P.Action==uint8(w::PersonAction::Gathering)) continue;
        for(auto It=OpenPlots.CreateConstKeyIterator(P.Household);It;++It) {
            const auto& Plot=It.Value();
            if(P.WorkBuilding && P.AwayFromSite()) continue;
            const bool Inbound=Path && Plot.Centre.Equals(FVector2D(Path->XY.Last(1),Path->XY.Last()),.1);
            // The brief contains position_at(now), often well beyond
            // the first vertex by the time the new trip is visible.
            if(!Inbound) {
                if(Path) {
                    if(!Plot.Centre.Equals(FVector2D(Path->XY[0],Path->XY[1]),.1) ||
                       Minute>Path->Depart+1.) continue;
                } else if(!Plot.Centre.Equals(P.Pos,.1)) {
                    const auto* Old=PlotPlaces.Find(P.Id);
                    if(!P.Trip || !Old || !Old->Inbound || Old->Centre!=Plot.Centre) continue;
                }
            }
            FVector2D Approach=FVector2D::ZeroVector;
            if(Inbound) Approach=(FVector2D(Path->XY.Last(3),Path->XY.Last(2))-Plot.Centre).GetSafeNormal();
            Groups.FindOrAdd(Plot.Centre).Add(FVisit{&P,&Plot,Inbound,Approach});
            break;
        }
    }
    TMap<uint64,FPlotPlace> Next;
    for(auto& Group:Groups) {
        const auto Centre=Group.Key;
        const auto& Visits=Group.Value;
        if(Visits.Num()<2 && !PlotPlaces.Contains(Visits[0].Person->Id)) continue;
        const auto Bounds=Visits[0].Plot->Bounds;
        const double Ground=DisplayedGround(Centre.X,Centre.Y);
        TArray<FVector2D,TInlineAllocator<4>> Fixed;
        for(const auto& V:Visits)
            if(const auto* Contact=WorkContacts.Find(V.Person->Id)) Fixed.Add(Contact->Root);
        TArray<FVector2D,TInlineAllocator<9>> Slots;
        auto Add=[&](FVector2D Offset) {
            const auto At=Centre+Offset;
            for(const auto& Root:Fixed)
                if(FVector2D::DistSquared(Root,At)<1.35*1.35) return;
            const FBox2D Body(At-FVector2D(.55),At+FVector2D(.55));
            if(!Bounds.IsInside(Body.Min) || !Bounds.IsInside(Body.Max)) return;
            auto Blocks=[&](const FBox2D& Area){ return Body.Intersect(Area); };
            if(FieldPlots.ContainsByPredicate(Blocks) || EarthworkPlots.ContainsByPredicate(Blocks)) return;
            const int32 X=FMath::FloorToInt(At.X/Cell),Y=FMath::FloorToInt(At.Y/Cell);
            if(X>=0 && X<Width && Y>=0 && Y<Height && WaterClasses.IsValidIndex(Y*Width+X) &&
               !WaterClasses[Y*Width+X] && FMath::Abs(Ground-DisplayedGround(At.X,At.Y))<.25)
                Slots.Add(Offset);
        };
        Add(FVector2D::ZeroVector);
        for(int32 I:{0,4,2,6,1,5,3,7}) {
            const double A=I*UE_DOUBLE_PI/4.;
            Add(FVector2D(FMath::Cos(A),FMath::Sin(A))*1.8);
        }
        auto Reserve=[&](const FVisit& V,int32 I) {
            Next.Add(V.Person->Id,FPlotPlace{Centre,Slots[I],V.Person->Trip,V.Inbound});
            Slots.RemoveAt(I);
        };
        // People arrive sorted by permanent id. Existing places win.
        for(const auto& V:Visits) {
            const auto* Old=PlotPlaces.Find(V.Person->Id);
            if(!Old || Old->Centre!=Centre || WorkContacts.Contains(V.Person->Id)) continue;
            const int32 I=Slots.Find(Old->Offset);
            if(I!=INDEX_NONE) Reserve(V,I);
        }
        for(const auto& V:Visits) {
            if(Slots.IsEmpty() || Next.Contains(V.Person->Id) || WorkContacts.Contains(V.Person->Id)) continue;
            int32 Best=0;
            if(V.Inbound) {
                const auto* Place=HarvestPlaces.Find(V.Person->Id);
                const auto Side=FVector2D(-V.Approach.Y,V.Approach.X);
                const double Lane=Place?(Side|Place->Offset):0.;
                auto Score=[&](FVector2D Slot) {
                    return (Slot|V.Approach)-.6*FMath::Abs((Slot|Side)-Lane);
                };
                for(int32 I=1;I<Slots.Num();++I)
                    if(Score(Slots[I])>Score(Slots[Best])) Best=I;
            }
            Reserve(V,Best);
        }
    }
    PlotPlaces=MoveTemp(Next);
}

void AObserverScene::ResolveWorkContacts() {
    ContactsDirty=false;
    ResolveHomePlaces();
    ResolveReturns();
    ResolveFieldPlaces();
    ResolveHarvestPlaces();
    TMap<TTuple<uint64,uint64>,int32> PreviousBays;
    for(const auto& Contact:WorkContacts)
        if(Contact.Value.Bay)
            PreviousBays.Add(MakeTuple(Contact.Key,Contact.Value.GroundBuilding),Contact.Value.Bay);
    WorkContacts.Reset();
    if(WorkSiteRev!=BuildingRev || Heights.IsEmpty()) { IndoorBuilders.Reset(); return; }
    if(WorkSites.IsEmpty()) {
        RepairPairs.Reset();
        if(!IndoorBuilders.IsEmpty() || !YardWalks.IsEmpty() || HasIndoorBuilders) ResolveApproaches();
        return;
    }
    // Keep each returning adult on the same side when a crew changes.
    // The second place needs a complete skin or two installed neighbours.
    TMap<uint64,FBayPair> NextPairs;
    if(!RepairPairs.IsEmpty()) for(const auto& P:People) {
        if(!P.WorkBuilding || P.Age<16.f || P.Asleep || P.Trip || P.BlockUntilMinute ||
           P.Action!=uint8(w::PersonAction::Building)) continue;
        const auto* Old=RepairPairs.Find(P.WorkBuilding);
        const auto* Site=WorkSites.Find(P.WorkBuilding);
        if(!Old || !Site || !Site->SharedBoard() || FVector2D::DistSquared(P.Pos,Site->Centre)>.01) continue;
        if(Old->Near==P.Id) NextPairs.FindOrAdd(P.WorkBuilding).Near=P.Id;
        if(Old->Far==P.Id) NextPairs.FindOrAdd(P.WorkBuilding).Far=P.Id;
    }
    // Briefs arrive in permanent id order. Give each person a distinct installed
    // post on their own building. Never snap a traveller or an off-site worker.
    TSet<TTuple<uint64,uint32>> Occupied;
    TSet<uint64> StagingInUse;
    TArray<const FWalker*> Helpers;
    for(const auto& Person:People) {
        if(!Person.WorkBuilding || Person.AwayFromSite() || Person.Trip || Person.Asleep || Person.BlockUntilMinute ||
           Person.Action!=uint8(w::PersonAction::Building)) continue;
        const auto* Site=WorkSites.Find(Person.WorkBuilding);
        if(!Site || FVector2D::DistSquared(Person.Pos,Site->Centre)>.01) continue;
        const double Size=FMath::Clamp(Person.Age/16.f,.45f,1.f);
        if(Site->Excavation!=INDEX_NONE && Size==1. && !StagingInUse.Contains(Person.WorkBuilding)) {
            const auto& Hole=Sockets[Site->Excavation];
            const FVector2D Mouth(Hole.XY.X*.01,Hole.XY.Y*.01);
            const FVector2D Axis=(Mouth-Site->Centre).GetSafeNormal();
            const FVector2D Root=Mouth-Axis*.56;
            if(Axis.IsNearlyZero() || FMath::Abs(DisplayedGround(Root.X,Root.Y)-DisplayedGround(Mouth.X,Mouth.Y))>.04) continue;
            FWorkContact Contact{Root,Axis};
            Contact.Excavation=Site->Excavation;
            WorkContacts.Add(Person.Id,Contact);
            StagingInUse.Add(Person.WorkBuilding);
            continue;
        }
        if(Site->Wall!=INDEX_NONE && Size==1. && !StagingInUse.Contains(Person.WorkBuilding)) {
            FTransform Wall;
            if(FlushWalls->GetInstanceTransform(Site->Wall,Wall,true)) {
                const FVector2D Mid(Wall.GetLocation());
                FVector2D Axis(Wall.GetRotation().GetAxisY());
                const FVector2D Out=Mid-Site->Centre*100.;
                if((Out|Axis)<0.) Axis=-Axis;
                const FVector Half=Wall.GetScale3D()*50.;
                const FVector2D Root=(Mid-Axis*(Half.Y+47.))*.01;
                const double Floor=DisplayedGround(Root.X,Root.Y)*100.;
                const double Bottom=Wall.GetLocation().Z-Half.Z-Floor;
                const double Top=Bottom+2.*Half.Z;
                const double PressHeight=FMath::Min(Top-22.,FMath::Clamp(Top-24.,55.,146.));
                // Reserve the stroke and finger clearance. Only kneel
                // where both knees and tucked shoes fit on level ground.
                bool Supported=true;
                if(PressHeight>=21. && PressHeight<55.) {
                    const FVector2D Right(-Axis.Y,Axis.X);
                    const double HipZ=KneelingHipZ(PressHeight);
                    const double KneeX=FMath::Sqrt(39.5*39.5-FMath::Square(HipZ-5.8))*.01;
                    for(double X:{KneeX-.352,KneeX}) for(double Y:{-.12,.12}) {
                        const FVector2D Point=Root+Axis*X+Right*Y;
                        Supported &= FMath::Abs(DisplayedGround(Point.X,Point.Y)*100.-Floor)<1.5;
                    }
                }
                if(ProbeWallStroke && !WorkContacts.Num()) UE_LOG(LogTemp,Display,TEXT("TCE_COAT_REACH id=%llu span_cm=%.2f base_cm=%.2f top_cm=%.2f press_cm=%.2f supported=%d"),
                    Person.Id,(Out|Axis)-Half.Y,Bottom,Top,PressHeight,int32(Supported));
                if((Out|Axis)>Half.Y+86. && Supported && PressHeight>=21. && PressHeight>=Bottom+20.) {
                    FWorkContact Contact{Root,Axis};
                    Contact.Wall=Site->Wall;
                    Contact.PressZ=PressHeight;
                    WorkContacts.Add(Person.Id,Contact);
                    StagingInUse.Add(Person.WorkBuilding);
                    continue;
                }
            }
        }
        if(Site->Board!=INDEX_NONE && Size==1. && !StagingInUse.Contains(Person.WorkBuilding)) {
            // At ±36 cm the two stances clear one another and both ends of
            // the 150 cm inner board. A single wedge still has just one place.
            FBayPair* Pair=Site->SharedBoard()?&NextPairs.FindOrAdd(Person.WorkBuilding):nullptr;
            const bool Far=Pair && (Pair->Far==Person.Id || (Pair->Near && Pair->Near!=Person.Id));
            if(Far && Pair->Far && Pair->Far!=Person.Id) {
                // Only a complete covering supports the additional ground bays.
                if(!Site->RimOut.IsZero()) Helpers.Add(&Person);
                continue;
            }
            FTransform Board;
            if(!Decks->GetInstanceTransform(Site->Board,Board,true)) continue;
            const auto& Member=RoofMembers[Site->Panel];
            const auto& Panel=Member.Built;
            const bool Sector=Member.Pool==RoofWedges || !Site->RimOut.IsZero();
            const FVector2D Axis=Site->RimOut.IsZero()?
                FVector2D(Panel.GetRotation().GetAxisX().GetSafeNormal2D())*(Sector?-1.:1.):
                -FVector2D(Site->RimOut);
            FWorkContact Contact{(FVector2D(Board.GetLocation())-Axis*5.)/100.,Axis};
            Contact.Board=Site->Board;
            Contact.ReachZ=Site->ReachZ;
            Contact.DeckZ=Board.GetLocation().Z+Board.GetScale3D().Z*50.;
            if(Sector) {
                Contact.Root+=FVector2D(-Axis.Y,Axis.X)*((Far?-1.:1.)*ThatchEave::StanceCm/100.);
                if(DisplayedGround(Contact.Root.X,Contact.Root.Y)*100.>=Contact.DeckZ) continue;
                Contact.SectorScale=Panel.GetScale3D();
                Contact.Sweep=Far?26.:-26.;
            } else {
                Contact.Pitch=Panel.GetRotation().GetAxisX().Rotation().Pitch;
                // Project the worker onto the actual strip, including reversed
                // slopes and staging shifted to keep an entrance clear.
                const double HalfStrip=Panel.GetScale3D().Y*50.;
                const double Offset=(Board.GetLocation()-Panel.GetLocation())|Panel.GetRotation().GetAxisY();
                const double Room=HalfStrip+FMath::Abs(Offset);
                // A thin tile or a strip too narrow for two palms stays a single
                // brace. Don't put the free hand into an unpaid bay.
                if(Room>=21. && Panel.GetScale3D().Z>=.24 && Contact.ReachZ>=99.)
                    Contact.Sweep=(Offset>0.?-1.:1.)*FMath::Min(29.,Room-7.);
            }
            WorkContacts.Add(Person.Id,Contact);
            if(Pair) (Far?Pair->Far:Pair->Near)=Person.Id;
            else StagingInUse.Add(Person.WorkBuilding);
            continue;
        }
        if(!Site->RimOut.IsZero()) {
            Helpers.Add(&Person);
            continue;
        }
        for(int32 I=0;I<Site->Posts.Num();++I) {
            const uint32 Part=Site->Posts[(Person.Id+I)%Site->Posts.Num()];
            const TTuple<uint64,uint32> Key(Person.WorkBuilding,Part);
            if(Occupied.Contains(Key)) continue;
            const int32* Slot=PostSlots.Find(Key);
            FTransform Timber;
            if(!Slot || !Posts->GetInstanceTransform(*Slot,Timber,true)) continue;
            const FVector2D Post(Timber.GetLocation());
            const FVector2D Axis=(Post-Site->Centre*100.).GetSafeNormal();
            const double Radius=50.*Timber.GetScale3D().X;
            const double Reach=Radius+47.*Size;
            if(FVector2D::Distance(Post,Site->Centre*100.)<Reach+20.) continue;
            const FVector2D Root=(Post-Axis*Reach)/100.;
            const double Z=DisplayedGround(Root.X,Root.Y)*100.;
            const double Half=Timber.GetScale3D().Z*50.;
            if(Timber.GetLocation().Z-Half>Z+90.*Size || Timber.GetLocation().Z+Half<Z+135.*Size) continue;
            WorkContacts.Add(Person.Id,FWorkContact{Root,Axis,Part});
            Occupied.Add(Key);
            break;
        }
    }
    // Claim returning positions first, then expand to either side.
    TMultiMap<uint64,FVector2D> Taken;
    for(const auto* P:Helpers) if(const int32* Bay=PreviousBays.Find(MakeTuple(P->Id,P->WorkBuilding)))
        FitGroundRepair(*P,WorkSites.FindChecked(P->WorkBuilding),*Bay,Taken);
    for(const auto* P:Helpers) if(!WorkContacts.Contains(P->Id)) {
        const auto& Site=WorkSites.FindChecked(P->WorkBuilding);
        for(int32 Step=1;Step<=6;++Step)
            if(FitGroundRepair(*P,Site,Step,Taken) || FitGroundRepair(*P,Site,-Step,Taken)) break;
    }
    RepairPairs=MoveTemp(NextPairs);
    if(!IndoorBuilders.IsEmpty() || !YardWalks.IsEmpty() || HasIndoorBuilders) ResolveApproaches();
}

static bool WaitingOutside(const FWalker& P) {
    return !P.Trip && !P.BlockUntilMinute && !P.WorkBuilding && !P.WorkField && !P.Asleep &&
        P.Action==uint8(w::PersonAction::Idle);
}

// Several household members can use the very same outdoor stop. Leave
// the verified trip alone. An idle person already there can step aside.
void AObserverScene::MakeRoomOutside(const FShortWalk& Walk,uint64 Trip) {
    if(Heights.IsEmpty() || FVector2D::DistSquared(Walk.To,FVector2D(Focus)*.01)>3600. ||
       FVector2D::Distance(Walk.To,Walk.Door)<1.6) return;
    const auto* Traveller=People.FindByPredicate([&](const auto& P){return P.Id==Walk.Resident && P.Trip==Trip;});
    if(!Traveller || !Traveller->Household) return;
    const FVector2D Out=(Walk.Door-Walk.From+Walk.StartOffset).GetSafeNormal();
    const FVector2D Right(-Out.Y,Out.X);
    for(const auto& P:People) {
        if(P.Household!=Traveller->Household || !WaitingOutside(P) || WaitingPlaces.Contains(P.Id) ||
           !P.Pos.Equals(Walk.To,.01) || !LastPositions.Contains(P.Id) ||
           !FVector2D(LastPositions.FindRef(P.Id)).Equals(P.Pos*100.,1.)) continue;
        for(double Side:{1.,-1.}) {
            const FVector2D Step=Right*(Side*1.05);
            const FVector2D Target=P.Pos+Step;
            const FBox2D Area=FBox2D(TArray<FVector2D>{P.Pos,Target}).ExpandBy(.35);
            auto Blocks=[&](const FBox2D& Box){return Box.Intersect(Area);};
            if(BuildingPlots.ContainsByPredicate(Blocks) || EarthworkPlots.ContainsByPredicate(Blocks) ||
               FieldPlots.ContainsByPredicate(Blocks)) continue;
            bool Clear=true;
            const double Z=DisplayedGround(P.Pos.X,P.Pos.Y);
            for(int32 J=1;J<=4;++J) {
                const FVector2D At=P.Pos+Step*(J*.25);
                const int32 X=FMath::FloorToInt(At.X/Cell),Y=FMath::FloorToInt(At.Y/Cell);
                if(X<0 || X>=Width || Y<0 || Y>=Height || !WaterClasses.IsValidIndex(Y*Width+X) ||
                   WaterClasses[Y*Width+X] || FMath::Abs(DisplayedGround(At.X,At.Y)-Z)>.10) Clear=false;
            }
            if(!Clear) continue;
            for(const auto& Other:People) {
                if(Other.Id==P.Id || Other.Id==Traveller->Id) continue;
                const auto* Place=WaitingPlaces.Find(Other.Id);
                const FVector2D At=Place?Place->Move.Walk.To:Other.Pos;
                const double T=FMath::Clamp(((At-P.Pos)|Step)/Step.SizeSquared(),0.,1.);
                if(FVector2D::DistSquared(At,P.Pos+T*Step)<.81) {Clear=false;break;}
            }
            if(!Clear) continue;
            auto& Wait=WaitingPlaces.Add(P.Id);
            Wait.Trip=Trip;
            Wait.Building=Walk.Building;
            Wait.Door=Walk.Door;
            Wait.Minute=BuildingMinute;
            auto& Move=Wait.Move;
            Move.Walk=FShortWalk{P.Id,0,P.Pos,Target,P.Pos,FVector2D::ZeroVector,BuildingMinute,.56,Minute,true};
            Move.Walk.StartYaw=LastFacing.FindRef(P.Id);
            Move.Walk.BeginTurn();
            Move.Walk.Departure=Move.Walk.TurnShare;
            Wait.Yaw=FMath::RadiansToDegrees(FMath::Atan2(-Step.Y,-Step.X));
            Move.Turn=FMath::FindDeltaAngleDegrees(Move.Walk.StartYaw+Move.Walk.TurnDegrees,double(Wait.Yaw));
            Move.Finish=BuildingMinute+Move.Walk.Duration+FMath::Abs(Move.Turn)/280.;
            Move.End=Move.Finish+.25;
            break;
        }
    }
}

// The event scheduler rounds a walk up to a whole minute. At the first
// receipt of a sub-minute trip, the position can already be at the end.
// Interpolate that *active* step once. Never replay on load, a seek or
// a replan. Longer trips keep the normal timestamp interpolation.
void AObserverScene::ObserveShortWalks() {
    const bool Advanced=Minute==PriorMinute+1.;
    const bool Continuous=Advanced || Minute==PriorMinute;
    PriorMinute=Minute;
    if(!Continuous || Speed>BaseSpeed) WaitingPlaces.Reset();
    TMap<uint64,FVector2D> Returning;
    for(auto It=WaitingPlaces.CreateIterator();It;++It) {
        const auto& Place=It.Value();
        const auto* Door=Entrances.Find(Place.Building);
        const auto* Resident=People.FindByPredicate([&](const auto& P){return P.Id==It.Key();});
        if(Advanced && Resident && Resident->Trip && Door && Door->Door.Equals(Place.Door*100.,1.))
            Returning.Add(It.Key(),Place.Move.Walk.From);
        if(!Resident || !WaitingOutside(*Resident) || !Resident->Pos.Equals(Place.Move.Walk.From,.01) ||
           !Door || !Door->Door.Equals(Place.Door*100.,1.)) It.RemoveCurrent();
    }
    if(Advanced) PendingWalkLoads.Reset();
    if(!Continuous || Still || Speed<=0 || Speed>BaseSpeed || !FMath::IsFinite(Speed)) {
        PendingWalkLoads.Reset();
        ShortWalks.Reset();
        CrossingSamples.Reset();
        return;
    }
    TMap<uint64,uint64> First;
    for(const auto& P:People) {
        if(!P.Trip) continue;
        if(P.Rev || P.BlockUntilMinute || P.WorkBuilding || P.Asleep || P.Action!=uint8(w::PersonAction::Walking)) {
            ShortWalks.Remove(P.Trip);
            continue;
        }
        if(const auto* Existing=ShortWalks.Find(P.Trip)) {
            if(Existing->Minute!=Minute || Existing->Resident!=P.Id ||
                !FMath::IsNearlyEqual(Existing->Duration,.80*60./Speed)) ShortWalks.Remove(P.Trip);
            continue;
        }
        if(!Advanced || Trips.Contains(P.Trip)) continue;
        const FVector* Last=LastPositions.Find(P.Id);
        if(!Last) continue;
        const FVector2D From=FVector2D(*Last)*.01;
        const double Distance=FVector2D::Distance(From,P.Pos);
        if(Distance<1. || Distance>16.) continue;
        for(auto It=HouseholdAreas.CreateConstKeyIterator(P.Household);It;++It) {
            const auto& Home=HomeAreas[It.Value()];
            const auto* Entry=Entrances.Find(Home.Building);
            if(!Entry || Home.Out.IsNearlyZero()) continue;
            const bool Outbound=FVector2D::Distance(Home.Centre,P.Pos)>.10;
            const auto* Previous=PreviousPlaces.Find(P.Id);
            if(Outbound && FVector2D::Distance(From,Home.Centre)>.10 &&
               (!Previous || Previous->Building!=Home.Building || !Previous->Root.Equals(From,.01))) continue;
            const FVector2D Door=Entry->Door*.01;
            const auto* Stop=Returning.Find(P.Id);
            const FVector2D Outside=Outbound?P.Pos:(Stop?*Stop:From);
            const FVector2D Path=Outside-Home.Centre;
            const double Length=Path.Size();
            if(Length>12. || ((Outside-Door)|Home.Out)<.4 ||
               FMath::Abs((Door-Home.Centre)^Path)>.25*Length) continue;
            const FVector2D Offset=From-(Outbound?Home.Centre:Outside);
            if(Offset.Size()>(Outbound?Home.Radius-.4:1.06)) continue;
            auto& Crossing=ShortWalks.Add(P.Trip,FShortWalk{P.Id,Home.Building,From,P.Pos,Door,Offset,
                Received,.80*60./Speed,Minute,false,Outbound});
            // Shoulder centre is 22 cm from the spine. Allow for the
            // elbow, sleeve and a little clearance on the passing side.
            Crossing.StartYaw=LastFacing.FindRef(P.Id);
            Crossing.ShoulderRoom=.18+.28*FMath::Clamp(P.Age/16.f,.45f,1.f);
            // An arrival and the next departure can have opposite loads.
            // Get fresh evidence before reusing any pose at this doorway.
            if(PendingWalkLoads.Num()<16 && FVector2D::DistSquared(Door,FVector2D(Focus)*.01)<6400.) {
                PendingWalkLoads.Add(P.Id,P.Trip);
                QueryCarry(P.Id);
            }
            // Only two people retracing the same segment, with room
            // outside to pass. Do not infer priority in a larger group.
            if(auto* Id=First.Find(Home.Building)) {
                if(*Id) {
                    auto& A=ShortWalks.FindChecked(*Id);
                    auto& B=ShortWalks.FindChecked(P.Trip);
                    if(A.Partner) {
                        ShortWalks.FindChecked(A.Partner).Partner=0;
                        A.Partner=0;
                    } else if(A.Outbound!=B.Outbound && (A.Outbound?A.To:A.From-A.StartOffset).Equals(Outside,.01)
                        && ((Home.Centre+Path*.75-Door)|Home.Out)>.95 && ((Outside-Door)|Home.Out)>2.) {
                        A.Partner=P.Trip;
                        B.Partner=*Id;
                    }
                    if(!A.Partner) *Id=0;
                }
            } else First.Add(Home.Building,P.Trip);
            break;
        }
    }
}

const FShortWalk* AObserverScene::ShortWalk(const FWalker& Person) const {
    if(!Person.Trip || Person.Rev || Still) return nullptr;
    const auto* Walk=ShortWalks.Find(Person.Trip);
    if(!Walk || Walk->Resident!=Person.Id || Walk->Minute!=Minute) return nullptr;
    const auto* Door=Entrances.Find(Walk->Building);
    if(!Door || !Door->Door.Equals(Walk->Door*100.,1.)) return nullptr;
    return Walk;
}

// Both the moving hips and stationary foot targets sample the same
// displayed curve. T is the fraction of travel after passing offsets.
FVector2D FShortWalk::Point(double T) const {
    if(!Route.IsEmpty()) {
        const double Along=T*Length();
        int32 A=0,B=Route.Num()-1;
        while(B>A+1) {
            const int32 Mid=(A+B)/2;
            if(Route[Mid].Z<Along) A=Mid;
            else B=Mid;
        }
        return FMath::Lerp(FVector2D(Route[A]),FVector2D(Route[B]),
            (Along-Route[A].Z)/FMath::Max(.00001,Route[B].Z-Route[A].Z));
    }
    if(!Building) return FMath::Lerp(From,To,T);
    const FVector2D Start=From-StartOffset;
    const double Approach=FVector2D::Distance(Start,Door)-.48;
    const double Along=T*FVector2D::Distance(Start,To);
    const double Weight=1.-FMath::SmoothStep(0.,FMath::Max(.1,Approach),Along);
    FVector2D At=FMath::Lerp(Start,To,T)+StartOffset*Weight;
    const FVector2D Centre=Outbound?Start:To;
    const FVector2D Out=(Door-Centre).GetSafeNormal();
    const FVector2D Right(-Out.Y,Out.X);
    const double Depth=(At-Door)|Out;
    const double Run=((Outbound?To:Start)-Door)|Out;
    const double Align=FMath::SmoothStep(0.,FMath::Min(1.,Run),Run-Depth)*
        FMath::SmoothStep(-1.,-.22,Depth);
    // Both walkers keep right after the opening. Stay on the centre
    // line through the threshold, then open room for the moving arms.
    const double Lane=Lead==0.?0.:(Outbound?ShoulderRoom:-ShoulderRoom)*FMath::SmoothStep(.12,.87,Depth);
    const double Blend=Lead==0.?1.-FMath::SmoothStep(.18,1.,Depth):1.;
    return At+Right*((Lane-((At-Door)|Right))*Align*Blend);
}

FVector2D FShortWalk::Tangent(double T) const {
    const double Span=.36/FMath::Max(1.,Route.IsEmpty()?FVector2D::Distance(From,To):Length());
    return (Point(FMath::Min(1.,T+Span))-Point(FMath::Max(0.,T-Span))).GetSafeNormal();
}

void FShortWalk::BeginTurn() {
    const FVector2D Forward=Tangent(0.);
    const double Target=FMath::RadiansToDegrees(FMath::Atan2(Forward.Y,Forward.X));
    TurnDegrees=FMath::FindDeltaAngleDegrees(StartYaw,Target);
    Departure=-1.;
    // Reserve part of the same sub-minute trip. Keep its original end.
    TurnShare=FMath::Abs(TurnDegrees)<4.?0.:.13+.15*FMath::Abs(TurnDegrees)/180.;
}

// Place walkers on opposite sides of the same open track. Preserve
// the centreline and timing supplied by the kernel. Sample this same
// lateral offset at each planted foot, independent of camera or LOD.
FVector2D AObserverScene::PassingOffset(const FWalkPath& Path,double SampleMinute,FVector2D At) const {
    const int32 N=Path.Minutes.Num();
    if(N<2 || Path.Minutes.Last()<1. || SampleMinute<=Path.Depart ||
       SampleMinute>=Path.Depart+Path.Minutes.Last() || Cell<=0.) return FVector2D::ZeroVector;
    const FVector2D Start(Path.XY[0],Path.XY[1]),End(Path.XY.Last(1),Path.XY.Last());
    double Space=FMath::Min((At-Start).SizeSquared(),(At-End).SizeSquared());
    if(const auto* Plots=RoutePlots.Find(RouteTile(At)))
        for(int32 I:*Plots) Space=FMath::Min(Space,BuildingPlots[I].ComputeSquaredDistanceToPoint(At));
    if(Space<=.64) return FVector2D::ZeroVector;
    auto Point=[&](double Time) {
        const auto P=engine_bridge::position_on_path(Path.XY.GetData(),Path.Minutes.GetData(),N,Path.Depart,Time);
        return FVector2D(P.x,P.y);
    };
    const auto Chord=Point(SampleMinute+.022)-Point(SampleMinute-.022);
    const double WidthM=.34*FMath::SmoothStep(.8,3.,FMath::Sqrt(Space));
    const auto Shift=FVector2D(-Chord.Y,Chord.X)*(WidthM/FMath::Max(1.,Chord.Size()));
    const auto To=At+Shift;
    const int32 X=FMath::FloorToInt(To.X/Cell),Y=FMath::FloorToInt(To.Y/Cell);
    if(X<0 || X>=Width || Y<0 || Y>=Height || !WaterClasses.IsValidIndex(Y*Width+X) ||
       WaterClasses[Y*Width+X]) return FVector2D::ZeroVector;
    const double Rise=FMath::Abs(DisplayedGround(To.X,To.Y)-DisplayedGround(At.X,At.Y));
    return Shift*(1.-FMath::SmoothStep(.06,.15,Rise));
}

FVector2D AObserverScene::WalkerPosition(const FWalker& Person,double RenderMinute) const {
    if(!WaitingPlaces.IsEmpty()) if(const auto* Wait=WaitingPlaces.Find(Person.Id)) {
        const auto& Step=Wait->Move.Walk;
        return Step.Point(Step.Progress(Wait->Minute));
    }
    if(Person.WorkField) if(const auto* Place=FieldPlaces.Find(Person.Id)) {
        if(const auto* A=FieldArrivals.Find(Person.Id)) return A->Walk.Point(A->Walk.Progress(BuildingMinute));
        return Place->Root;
    }
    if(const auto* R=YardWalk(Person.Id)) {
        const auto& Walk=R->Move.Walk;
        return Walk.Point(Walk.Progress(R->Minute));
    }
    if(Person.HomeArea!=INDEX_NONE) return HomeAreas[Person.HomeArea].Places[Person.HomeSlot].Root;
    if(Person.WorkBuilding) if(const auto* Contact=WorkContacts.Find(Person.Id)) return Contact->Root;
    if(const auto* Walk=ShortWalk(Person)) {
        // Hold the observed source for at most one query round trip.
        if(!Walk->Ready && !Trips.Contains(Person.Trip) && WalkNow-Walk->Seen<.12) return Walk->From;
        if(Walk->Ready) return Walk->Point(Walk->Progress(WalkNow));
    }
    if(!Still) if(const auto* Path=Trips.Find(Person.Trip)) if(Path->Rev==Person.Rev) {
        auto Point=engine_bridge::position_on_path(Path->XY.GetData(),Path->Minutes.GetData(),Path->Minutes.Num(),Path->Depart,RenderMinute);
        FVector2D At(Point.x,Point.y);
        const auto* Place=HarvestPlaces.Find(Person.Id);
        const auto* Plot=PlotPlaces.Find(Person.Id);
        const bool Hauling=Place && Place->Trip==Person.Trip && Place->Revision==Path->Rev &&
            Place->Source.Equals(FVector2D(Path->XY[0],Path->XY[1]),.01);
        const bool Visiting=Plot && Plot->Trip==Person.Trip && !Path->Rev &&
            Plot->Centre.Equals(Plot->Inbound?FVector2D(Path->XY.Last(1),Path->XY.Last()):
                FVector2D(Path->XY[0],Path->XY[1]),.1);
        if((Hauling || Visiting) && Path->Minutes.Last()>=1.) {
            const FVector2D End(Path->XY.Last(1),Path->XY.Last());
            const double Fade=FMath::SmoothStep(1.,12.,FVector2D::Distance(At,End));
            auto Shift=Hauling?Place->Offset*Fade:FVector2D::ZeroVector;
            if(Visiting) {
                if(Plot->Inbound) Shift+=Plot->Offset*(1.-Fade);
                else Shift+=Plot->Offset*(1.-FMath::SmoothStep(1.,12.,FVector2D::Distance(At,Plot->Centre)));
            }
            const auto Candidate=At+Shift;
            const int32 X=FMath::FloorToInt(Candidate.X/Cell),Y=FMath::FloorToInt(Candidate.Y/Cell);
            if(X>=0 && X<Width && Y>=0 && Y<Height && WaterClasses.IsValidIndex(Y*Width+X) &&
               !WaterClasses[Y*Width+X] && FMath::Abs(DisplayedGround(Candidate.X,Candidate.Y)-DisplayedGround(At.X,At.Y))<.3)
                At=Candidate;
        }
        if(Person.Action==uint8(w::PersonAction::Walking) && !Person.Asleep)
            At+=PassingOffset(*Path,RenderMinute,At);
        return At;
    }
    if(const auto* Plot=PlotPlaces.Find(Person.Id); Plot && Plot->Centre.Equals(Person.Pos,.1))
        return Person.Pos+Plot->Offset;
    if(const auto* Place=HarvestPlaces.Find(Person.Id); Place && Place->Source.Equals(Person.Pos,.01))
        return Person.Pos+Place->Offset;
    return Person.Pos;
}

// A walker samples the same timed trip as the feet. Ease the look down
// over the approaching ground and let it go before stopping. Short fitted
// walks already have their own gaze at turns and thresholds.
TOptional<FVector> AObserverScene::RouteLook(const FWalker& Person,double RenderMinute) const {
    if(Still || !Person.Trip || Person.Asleep || Person.Rise<1. || Person.WorkField ||
       Person.HomeArea!=INDEX_NONE || Person.WorkBuilding || Person.WalkLeg!=INDEX_NONE ||
       Person.Action!=uint8(w::PersonAction::Walking)) return {};
    const auto* Path=Trips.Find(Person.Trip);
    if(!Path || Person.Rev!=Path->Rev || Path->Minutes.Num()<2 ||
       RenderMinute<Path->Depart || RenderMinute>=Path->Depart+Path->Minutes.Last())
        return {};
    const FVector2D Ahead=WalkerPosition(Person,RenderMinute+.065);
    return FVector(Ahead,DisplayedGround(Ahead.X,Ahead.Y))*100.;
}

AObserverScene::FPassingLook AObserverScene::PassingLook(int32 Slot) const {
    FPassingLook Best;
    if(!RigHistory.RouteSlots.Contains(Slot)) return Best;
    const auto& Faces=RigHistory.Faces;
    const auto& Head=Faces[Slot];
    const FVector Eye=Head.TransformPosition(FVector(9.,0.,-.2));
    const FVector Forward=Head.GetUnitAxis(EAxis::X);
    for(int32 Other:RigHistory.RouteSlots) {
        if(Other==Slot) continue;
        const auto& Peer=Faces[Other];
        if(FVector::DistSquared(Eye,Peer.GetLocation())>FMath::Square(599.)) continue;
        const FVector Target=Peer.TransformPosition(FVector(9.,0.,-.2));
        const FVector Local=Head.InverseTransformVectorNoScale(Target-Eye);
        // Acquire an oncoming face, then release before it passes the
        // shoulder. Distance drives this motion even during slow playback.
        if(Local.X<=35. || Local.X>=565. || FMath::Abs(Local.Y)>=180.) continue;
        const double FacingDot=-(Forward|Peer.GetUnitAxis(EAxis::X));
        const double Weight=FMath::SmoothStep(.52,.80,FacingDot)*
            FMath::SmoothStep(35.,105.,Local.X)*(1.-FMath::SmoothStep(455.,565.,Local.X))*
            (1.-FMath::SmoothStep(115.,180.,FMath::Abs(Local.Y)))*
            (1.-FMath::SmoothStep(45.,100.,FMath::Abs(Local.Z)));
        if(Weight<=0. || Weight<Best.Weight) continue;
        if(Weight==Best.Weight && RigHistory.Owners[Other]>RigHistory.Owners[Best.Peer]) continue;
        // The index includes a three metre margin. The midpoint tile
        // covers the entire sight line for these short encounters.
        const FVector2D A=FVector2D(Eye)*.01,B=FVector2D(Target)*.01;
        if(const auto* Plots=RoutePlots.Find(RouteTile((A+B)*.5))) {
            const FBox2D Sight(A.ComponentMin(B),A.ComponentMax(B));
            if(Plots->ContainsByPredicate([&](int32 I){return Sight.Intersect(BuildingPlots[I]);})) continue;
        }
        Best={Other,Weight,FVector2D(FMath::Clamp(.76*Local.Y/Local.X,-.28,.28),
                                    FMath::Clamp(.52*Local.Z/Local.X,-.22,.13))};
    }
    return Best;
}

void AObserverScene::WatchBuilder(double RenderMinute,bool FrameWork) {
    // Start near the viewer, then cycle through current workers by stable id.
    // A building action also covers boats, carts and dismantling. Follow the
    // person at the reported location without assuming a particular project.
    const FWalker *Nearest=nullptr,*First=nullptr,*Next=nullptr;
    double Best=MAX_dbl;
    bool AlreadyWatching=false;
    for(const FWalker& Person:People) {
        if(Person.Asleep || Person.Action!=uint8(w::PersonAction::Building)) continue;
        const double Distance=FVector2D::DistSquared(Person.Pos,FVector2D(Focus)/100.);
        if(Distance<Best || (Nearest && Distance==Best && Person.Id<Nearest->Id)) {
            Best=Distance; Nearest=&Person;
        }
        AlreadyWatching |= Person.Id==FollowId;
        if(!First || Person.Id<First->Id) First=&Person;
        if(Person.Id>FollowId && (!Next || Person.Id<Next->Id)) Next=&Person;
    }
    const FWalker* Chosen=AlreadyWatching?(Next?Next:First):Nearest;
    if(!Chosen) {
        BuilderMessageUntil=FPlatformTime::Seconds()+3.;
        UE_LOG(LogTemp,Display,TEXT("TCE_WATCH_BUILDER_EMPTY follow=%llu"),FollowId);
        return;
    }
    BuilderMessageUntil=0;
    FollowId=Chosen->Id;
    PendingWorkView=FrameWork && Chosen->WorkBuilding?FollowId:0;
    SelectPersonInPanels(FollowId);
    Zoom=800;
    FollowCrowd(RenderMinute);
    UE_LOG(LogTemp,Display,TEXT("TCE_WATCH_BUILDER id=%llu household=%llu x_m=%.3f y_m=%.3f nearest_m=%.3f source=%s building=%llu"),
           FollowId,Chosen->Household,Chosen->Pos.X,Chosen->Pos.Y,FMath::Sqrt(Best),
           Chosen->BlockUntilMinute?TEXT("household"):TEXT("individual"),Chosen->WorkBuilding);
}

void AObserverScene::FollowCrowd(double RenderMinute) {
    if(PendingWorkView!=FollowId) PendingWorkView=0;
    if(!FollowId) return;
    if(const auto* Person=People.FindByPredicate([this](const FWalker& P){return P.Id==FollowId;})) {
        const FVector2D Pos=WalkerPosition(*Person,RenderMinute);
        Focus.X=Pos.X*100; Focus.Y=Pos.Y*100;
        // The building reply can arrive after selection. Frame just once
        // obliquely enough to see the working arm at the eave or wall.
        if(PendingWorkView && WorkSiteRev==BuildingRev && !ContactsDirty) {
            if(const auto* Work=WorkContacts.Find(FollowId); Work && Work->Excavation!=INDEX_NONE) {
                // See the moving palm and mouth from just ahead of the right shoulder.
                Yaw=FMath::RadiansToDegrees(FMath::Atan2(Work->Axis.Y,Work->Axis.X))-153.;
                Zoom=600;
            } else if(Work && (Work->Bay || Work->Board!=INDEX_NONE || Work->Wall!=INDEX_NONE)) {
                // Watch from the side of the travelling palm, across the
                // installed strip. The standard orbit adds another 45 degrees.
                Yaw=FMath::RadiansToDegrees(FMath::Atan2(Work->Axis.Y,Work->Axis.X))+
                    (Work->Wall!=INDEX_NONE || Work->Sweep>0.?-99.:9.);
                Zoom=600;
            }
            PendingWorkView=0;
        }
    }
}

void AObserverScene::DrawCrowd(double RenderMinute) {
    CSV_SCOPED_TIMING_STAT_GLOBAL(TCECrowd);
    // Only a paused frame has no path interpolation. Snapshots, ground changes
    // and load changes invalidate the retained instance transforms separately.
    const FVector2D View(Focus);
    if(Paused && Still && CrowdPoseValid && CrowdPoseMinute==RenderMinute &&
       CrowdPoseFocus==View && CrowdPoseFollow==FollowId) {
        ++CrowdPoseReuses;
        return;
    }
    ++CrowdPoseBuilds;
    LastWalkers.Reset();
    RigHistory.RouteSlots.Reset();
    LastCrowdMinute=Minute;
    CrowdPoseMinute=RenderMinute;
    CrowdPoseFocus=View;
    CrowdPoseFollow=FollowId;
    CrowdPoseValid=Paused && Still && !People.IsEmpty();
    TArray<FTransform> Bodies,HeadTransforms,LimbTransforms,Fabric,NeckParts,FootParts[2],Upper,Lower;
    TArray<FTransform> Garments,Portraits,Palms[2],Cores;
    TArray<FTransform> LoadBatches[int32(ELoadShape::Count)];
    TArray<float> WaterLitres;
    auto& Deforms=RigHistory.Spare;
    Deforms.Reset();
    TArray<FVector2f,TInlineAllocator<128>> Grips,WristDraw[2];
    TArray<FVector3f,TInlineAllocator<128>> PortraitData;
    TArray<FVector4f,TInlineAllocator<128>> FaceMotion;
    TArray<FVector4f,TInlineAllocator<128>> Expressions;
    TArray<float,TInlineAllocator<128>> ThumbTurns;
    TArray<uint64> RigIds;
    RigIds.Reserve(128);
    TArray<float> BodyDyes,HeadChannels,LimbPigments;
    BodyDyes.Reserve(People.Num());
    HeadChannels.Reserve(2*Heads->GetInstanceCount());
    LimbPigments.Reserve(2*Limbs->GetInstanceCount());
    Bodies.Reserve(People.Num());
    HeadTransforms.Reserve(Heads->GetInstanceCount());
    LimbTransforms.Reserve(Limbs->GetInstanceCount());
    // In one frame the local joints depend only on action, phase and load width.
    // Loaded residents keep an individual solve. Never reuse paths between frames.
    TArray<TOptional<FWorkPose>> Poses;
    constexpr int32 ActionCount=int32(w::PersonAction::Handling)+1;
    Poses.SetNum((ActionCount+int32(w::FarmOperation::Manure))*PhaseCount);
    CrowdPoseSolves=0;
    TArray<FVector2D> Positions;
    Positions.Reserve(People.Num());
    // Keep articulated joints bounded even when thousands of residents share a small area.
    struct FCandidate { double Distance; uint64 Id; int32 Index; };
    TArray<FCandidate,TInlineAllocator<128>> Nearby;
    const FVector2D Centre=View/100.;
    for(const FWalker& Person:People) {
        const FVector2D Pos=WalkerPosition(Person,RenderMinute);
        const int32 Row=Positions.Add(Pos);
        const double Distance=FVector2D::DistSquared(Pos,Centre);
        if(Distance<6400.) Nearby.Add(FCandidate{Person.Id==FollowId?-1.:Distance,Person.Id,Row});
    }
    // Only membership matters. Pin the watched resident, break ties by ID
    // and emit rigs in frame order so the instance history stays stable.
    if(Nearby.Num()>128) {
        std::nth_element(Nearby.GetData(),Nearby.GetData()+128,Nearby.GetData()+Nearby.Num(),
            [](const FCandidate& A,const FCandidate& B) {
                return A.Distance==B.Distance?A.Id<B.Id:A.Distance<B.Distance;
            });
    }
    TBitArray<> Articulated(false,People.Num());
    for(int32 I=0;I<FMath::Min(128,Nearby.Num());++I) Articulated[Nearby[I].Index]=true;
    for(int32 Index=0;Index<People.Num();++Index) {
        FWalker& Person=People[Index];
        Person.Rise=Person.RiseStart>=0. && !Still?
            FMath::Clamp((GestureMinute-Person.RiseStart)/RiseMinutes,0.,1.):1.;
        const FVector2D Pos=Positions[Index];
        const bool Detailed=Articulated[Index];
        // Anchor to the triangles currently rendered, including distant terrain LODs.
        FVector Base(Pos.X*100,Pos.Y*100,DisplayedGround(Pos.X,Pos.Y)*100);
        const auto* Return=YardWalk(Person.Id);
        if(Return && Return->FromStance()<1.6)
            Base.Z=FMath::Lerp(Base.Z,Return->DeckZ,Return->DeckWeight(Pos));
        FVector Previous=LastPositions.FindRef(Person.Id);
        FVector Direction=(Base-Previous).GetSafeNormal2D();
        float FacingYaw=LastFacing.FindRef(Person.Id);
        if(!Direction.IsNearlyZero() && !Previous.IsNearlyZero()) FacingYaw=Direction.Rotation().Yaw;
        if(Person.HomeArea!=INDEX_NONE) {
            const auto& Home=HomeAreas[Person.HomeArea];
            const FVector2D In=Person.Asleep?Home.Places[Person.HomeSlot].Axis:(Home.Centre-Pos).GetSafeNormal();
            FacingYaw=FMath::RadiansToDegrees(FMath::Atan2(In.Y,In.X));
            if(Person.Rise<1.) {
                const double StartYaw=FMath::RadiansToDegrees(FMath::Atan2(-Home.Out.Y,-Home.Out.X));
                FacingYaw=StartYaw+FMath::FindDeltaAngleDegrees(StartYaw,double(FacingYaw))*FMath::SmoothStep(.48,1.,Person.Rise);
            }
        }
        auto* Contact=Person.WorkBuilding?WorkContacts.Find(Person.Id):nullptr;
        if(Contact) {
            if(Contact->Board!=INDEX_NONE && !Return) Base.Z=Contact->DeckZ;
            FacingYaw=FMath::RadiansToDegrees(FMath::Atan2(Contact->Axis.Y,Contact->Axis.X));
            Contact->Hand=INDEX_NONE;
        }
        if(Person.WorkField) if(const auto* Place=FieldPlaces.Find(Person.Id)) FacingYaw=Place->Yaw;
        LastFacing.Add(Person.Id,FacingYaw);
        LastPositions.Add(Person.Id,Base);
        float Size=FMath::Clamp(Person.Age/16.f,.45f,1.f);
        if(Contact && Contact->Bay && (!Return || Return->FromStance()<.001)) {
            // Refit after a terrain LOD change. A foot is centred 6 cm
            // ahead of the ankle in the unscaled rig.
            const FVector2D Axis=Contact->Axis,Right(-Axis.Y,Axis.X);
            const auto& Panel=RoofMembers[WorkSites.FindChecked(Person.WorkBuilding).Panel].Built;
            Contact->ReachZ=(Panel.GetLocation().Z-50.*Panel.GetScale3D().Z-Base.Z)/Size;
            for(int32 Side=0;Side<2;++Side) {
                const FVector2D Foot=Pos+(Axis*6.+Right*(Side?12.:-12.))*(.01*Size);
                Contact->FootRise[Side]=(DisplayedGround(Foot.X,Foot.Y)*100.-Base.Z)/Size;
            }
        }
        w::PersonAction Action=Person.Asleep?w::PersonAction::Sleeping:w::PersonAction(Person.Action);
        // Keep the inspector and the work order intact. Select the neutral
        // pose before indexing the shared cache so neighbours keep their stroke.
        if(Person.AwayFromSite()) Action=w::PersonAction::Idle;
        if(!SupportsActions && Action==w::PersonAction::Idle && Person.Trip) Action=w::PersonAction::Walking;
        FQuat Facing=FRotator(0,FacingYaw,0).Quaternion();
        if(Action==w::PersonAction::Sleeping || Person.Rise<1.) {
            const float DX=(DisplayedGround(Pos.X+.5,Pos.Y)-DisplayedGround(Pos.X-.5,Pos.Y));
            const float DY=(DisplayedGround(Pos.X,Pos.Y+.5)-DisplayedGround(Pos.X,Pos.Y-.5));
            const double Slope=Person.Asleep?1.:1.-FMath::SmoothStep(0.,.48,Person.Rise);
            Facing=FQuat::FindBetweenNormals(FVector::UpVector,FVector(-DX*Slope,-DY*Slope,1).GetSafeNormal())*Facing;
        }
        const int32 PhaseIndex=int32(Person.Id%PhaseCount);
        const int32 PoseGroup=Person.WorkField?ActionCount+int32(Person.Operation)-1:int32(Action);
        const int32 Key=PoseGroup*PhaseCount+PhaseIndex;
        const bool ShowLimbs=FVector::DistSquared2D(Base,Focus)<FMath::Square(25000.);
        if(!Still && Person.Trip && Action==w::PersonAction::Walking && Detailed)
            LastWalkers.Add(Person.Id);
        const auto* Arrival=Person.WorkField?FieldArrivals.Find(Person.Id):nullptr;
        double LocalNow=BuildingMinute;
        if(!WaitingPlaces.IsEmpty()) if(const auto* Wait=WaitingPlaces.Find(Person.Id)) {
            Arrival=&Wait->Move;
            LocalNow=Wait->Minute;
            Facing=FRotator(0,Wait->Yaw,0).Quaternion();
            LastFacing[Person.Id]=Wait->Yaw;
        }
        if(Return) {
            Arrival=&Return->Move;
            LocalNow=Return->Minute;
        }
        if(Arrival && LocalNow>=Arrival->End) Arrival=nullptr;
        const FShortWalk* Step=Arrival?&Arrival->Walk:
            ShowLimbs && Action==w::PersonAction::Walking?ShortWalk(Person):nullptr;
        const double StepNow=Arrival?LocalNow:WalkNow;
        const auto Cargo=Step && PendingWalkLoads.Contains(Person.Id)?Step->Load:Carried.FindRef(Person.Id);
        auto& LoadTransforms=LoadBatches[int32(Cargo.Shape)];
        const float BundleWidth=Cargo.Span();
        const bool Plant=Step && Step->Ready && Detailed;
        const double TurnPhase=Step && Step->Ready?Step->TurnPhase(StepNow):1.;
        const bool Turning=Step && Step->Ready && Step->InTurn(StepNow);
        const bool Finishing=Arrival && StepNow>=Step->Seen+Step->Duration;
        FShortWalk PivotWalk;
        double PivotPhase=0.;
        if(Finishing) {
            PivotWalk.Ready=true;
            PivotWalk.From=PivotWalk.To=Step->To;
            const FVector2D Final=Step->Tangent(1.);
            PivotWalk.StartYaw=FMath::RadiansToDegrees(FMath::Atan2(Final.Y,Final.X));
            PivotWalk.TurnDegrees=Arrival->Turn;
            const double Start=Step->Seen+Step->Duration;
            PivotPhase=Arrival->Finish>Start?FMath::Clamp((StepNow-Start)/(Arrival->Finish-Start),0.,1.):1.;
            Facing=FRotator(0,PivotWalk.TurnYaw(PivotPhase),0).Quaternion();
            LastFacing[Person.Id]=Facing.Rotator().Yaw;
        } else if(Turning) {
            Facing=FRotator(0,Step->TurnYaw(TurnPhase),0).Quaternion();
            LastFacing[Person.Id]=Facing.Rotator().Yaw;
        } else if(Plant || Arrival) {
            const FVector2D Forward=Step->Tangent(Step->Progress(StepNow));
            Facing=FRotator(0,FMath::RadiansToDegrees(FMath::Atan2(Forward.Y,Forward.X)),0).Quaternion();
            LastFacing[Person.Id]=Facing.Rotator().Yaw;
        }
        const bool FitField=Detailed && (Person.Operation==w::FarmOperation::Prepare ||
            Person.Operation==w::FarmOperation::Tend);
        TOptional<FWorkPose> Individual;
        Person.CoreSlot=Person.SupportHand=INDEX_NONE;
        // Sub-50 g fragments are too small for this grip. Never let a
        // shared pose borrow another resident's material or contact.
        const double CoreScale=Person.FlintKg>=.05f && Action==w::PersonAction::Making &&
            !Step && !Contact && Person.Rise>=1. && !BundleWidth && Detailed?
            FMath::Pow(FMath::Min(1.,double(Person.FlintKg)/.30),1./3.):0.;
        // Detailed diners need their own hand target even at identical phases.
        const bool FitMeal=Action==w::PersonAction::Eating && Detailed;
        auto& Slot=CoreScale>0. || FitField || FitMeal || Contact || Step || Person.Rise<1. || BundleWidth>0 || !Poses.IsValidIndex(Key)?Individual:Poses[Key];
        if(!Slot.IsSet()) {
            const double PoseMinute=(Action==w::PersonAction::Building || Action==w::PersonAction::Farming ||
                Action==w::PersonAction::Making)
                ?BuildingMinute:GestureMinute;
            const bool Excavating=Contact && Contact->Excavation!=INDEX_NONE;
            const bool FitHands=Excavating && Detailed;
            const int32 Socket=FitHands?VisibleSockets.IndexOfByKey(Sockets[Contact->Excavation]):INDEX_NONE;
            auto Clearance=[&](const FVector& Wrist,const FQuat& Turn,int32 Side) {
                if(FitField) {
                    const FTransform Hand(Facing*Turn,Base+Facing.RotateVector(Wrist*Size),FVector(Size));
                    return FieldFingerGap(Person.WorkField,Hand,Side)/Size;
                }
                // Only the articulated tier draws hands. Distant silhouettes
                // retain a bounded stroke without sampling any triangles.
                if(!FitHands) return Wrist.Z-(Side?11.:3.);
                return FingerGap(Socket,FTransform(Facing*Turn,Base+Facing.RotateVector(Wrist)),Side);
            };
            Slot.Emplace(WorkPose(Action,Person.Operation,PoseMinute,PhaseIndex,BundleWidth,Contact && Contact->Post,
                                  Contact?Contact->ReachZ:0.,Contact?Contact->Pitch:0.,Contact?Contact->Sweep:0.,
                                  Contact?Contact->SectorScale:FVector::ZeroVector,
                                  Contact?Contact->PressZ:0.,Contact?Contact->HipDrop():Person.FarmDrop(),Excavating,CoreScale,
                                  Contact && Contact->Bay?Contact->FootRise:nullptr,Clearance,
                                  FitMeal?Person.UpperLipX(Person.HairAndEyes().X)*Person.HeadProportions().X:11.06413));
            if(Person.Rise<1.) {
                RiseFromFloor(Slot.GetValue(),Person.Rise,Action==w::PersonAction::Resting,Person.Id&1);
                if(Person.Rise<.26) RestOnFloor(Slot.GetValue(),PhaseIndex,1.-FMath::SmoothStep(0.,.26,Person.Rise));
            } else if(Action==w::PersonAction::Sleeping) RestOnFloor(Slot.GetValue(),PhaseIndex,1.);
            if(Step) {
                // Keep the cheaper bounded cadence on distant silhouettes.
                auto& WalkPose=Slot.GetValue();
                TOptional<FWorkPose> Work;
                if(Arrival) {
                    Work.Emplace(WalkPose);
                    WalkPose.Hip=FVector(0,0,83);
                }
                WalkPose.Holding=0.f;
                WalkPose.FingerBend=FVector2f::ZeroVector;
                WalkPose.Attention=WalkPose.OpenJaw=WalkPose.Opposition=0.f;
                const double T=Step->Ready?Step->Progress(StepNow):0.;
                const double Length=Step->Length();
                const int32 Steps=Plant && Return?FMath::CeilToInt(Length/(.30*Size)):Plant?Step->StepCount(Size):
                    FMath::Clamp(FMath::RoundToInt(Length/(.64*Size)),2,FMath::Max(2,FMath::FloorToInt(Step->Duration*6.)));
                const double Phase=T*Steps*UE_PI;
                const double Gain=FMath::SmoothStep(0.,.12,FMath::Min(T,1.-T));
                // Fit only to covering already assembled over this entrance.
                // Body and head lean through the opening, but the horizontal
                // root, foot contact and trip timing stay on the observed walk.
                double DuckCm=0.;
                const auto* Entry=Arrival && (!Return || Return->FromStance()<1.2)?nullptr:Entrances.Find(Step->Building);
                if(Entry && RoofMembers.IsValidIndex(Entry->EaveMember)) {
                    const auto& SkinFit=RoofMembers[Entry->EaveMember].Built;
                    const double Depth=FVector::Dist2D(Base,SkinFit.GetLocation())-50.*SkinFit.GetScale3D().X;
                    // Lead with the head. An outward walker can straighten
                    // sooner outside. An arrival must bend before the hips
                    // reach the edge. Include scalp extent and the inner lip.
                    const double Inside=Step->Outbound?-90.:-45.;
                    const double Outside=Step->Outbound?-5.:76.;
                    const double Under=FMath::SmoothStep(Inside-84.,Inside,Depth)*
                        (1.-FMath::SmoothStep(Outside,Outside+84.,Depth));
                    const double Headroom=(ThatchEave::SoffitZ(SkinFit)-Base.Z)/Size;
                    // 83 hip + 68 head pivot + 14 crown + 10 clearance.
                    DuckCm=FMath::Clamp(175.-Headroom,0.,66.)*Under;
                }
                const double Bend=FMath::DegreesToRadians(FMath::Min(50.,DuckCm*.87));
                double Drop=FMath::Max(Plant?0.:2.5*Gain,DuckCm-68.*(1.-FMath::Cos(Bend))-1.8*FMath::Sin(Bend));
                for(int32 Side=0;Side<2;++Side) {
                    const double Sign=Side?1.:-1.;
                    if(Plant) {
                        const auto Target=Finishing?TurnFoot(PivotWalk,PivotPhase,Side,Size):
                            Turning?TurnFoot(*Step,TurnPhase,Side,Size):
                            FootTarget(*Step,T,Steps,Side,Size);
                        double FloorZ=DisplayedGround(Target.Sole.X*.01,Target.Sole.Y*.01)*100.;
                        if(Return && !Return->Stance.Bay && Return->FromStance()<1.6) {
                            // Planted shoes rest on one surface. Only the airborne shoe
                            // can change height, clearing the board before crossing its lip.
                            auto Beyond=[&](FVector2D At) {
                                return (At*.01-Return->Stance.Root)|Return->Out;
                            };
                            constexpr double Lip=.395;
                            const double At=Beyond(Target.Sole);
                            double Support=At<=Lip?1.:0.;
                            if(Target.Swing>0.) {
                                const double A=Beyond(Target.Takeoff),B=Beyond(Target.Landing);
                                if(A>Lip && B<=Lip) Support=1.-FMath::SmoothStep(Lip,A,At);
                                if(A<=Lip && B>Lip) Support=1.-FMath::SmoothStep(Lip,B,At);
                            }
                            FloorZ=FMath::Lerp(FloorZ,Return->DeckZ,Support);
                        }
                        FitShoe(WalkPose,Side,Target,FloorZ,Facing,Base,Size,Drop);
                    } else {
                        const double Lift=FMath::Max(0.,Sign*FMath::Cos(Phase))*Gain;
                        WalkPose.Ankles[Side]=FVector(22.*Sign*FMath::Sin(Phase)*Gain,Sign*12,5.+12.*Lift);
                    }
                }
                WalkPose.Hip.Z-=Drop;
                WalkPose.Trunk=FQuat(FVector::RightVector,Bend);
                if(Plant) {
                    // Oppose the leading foot with the other shoulder. A carried
                    // load or a low eave limits that motion. Twist around the
                    // bent spine so the head and hips stay on the fitted arc.
                    const double Free=Gain*(1.-.70*FMath::SmoothStep(0.,45.,DuckCm));
                    const double Split=WalkPose.Ankles[1].X-WalkPose.Ankles[0].X;
                    WalkPose.ShoulderYaw=FMath::DegreesToRadians(BundleWidth?2.:8.)*
                        FMath::Clamp(Split/36.,-1.,1.)*Free;
                    WalkPose.Trunk*=FQuat(FVector::UpVector,WalkPose.ShoulderYaw);

                    // Aim into the next two footfalls. Ease back to the
                    // final tangent as the walker reaches the destination.
                    const FVector2D Ahead=Step->Point(FMath::Min(1.,T+2./Steps))-Step->Point(T);
                    const FVector LocalAim=Facing.UnrotateVector(FVector(Ahead,0.));
                    const double Turn=FMath::Atan2(LocalAim.Y,FMath::Max(.01,LocalAim.X));
                    WalkPose.GazeYaw=Turning?
                        FMath::Clamp(FMath::DegreesToRadians(Step->TurnDegrees)*.24,-.38,.38)*FMath::Sin(UE_PI*TurnPhase):
                        FMath::Clamp(Turn,-.42,.42)*Free;
                }
                WalkPose.LookUp=-.55*Bend;
                WalkPose.LoadDrop=Drop;
                const FVector Spine=WalkPose.Trunk.GetAxisZ();
                WalkPose.Body=WalkPose.Hip+Spine*27.;
                WalkPose.Head=TravelHead(WalkPose);
                double Tuck=0.;
                if(Plant && Step->Lead!=0.) {
                    if(const auto* Other=ShortWalks.Find(Step->Partner); Other && Other->Ready) {
                        const double Separation=FVector2D::Distance(Pos,Other->Point(Other->Progress(WalkNow)));
                        Tuck=1.-FMath::SmoothStep(1.05,1.85,Separation);
                    }
                }
                for(int32 Side=0;Side<2;++Side) {
                    const double Sign=Side?1.:-1.;
                    const double Swing=FMath::Clamp(WalkPose.Ankles[Side].X/22.,-1.,1.);
                    const double Lift=FMath::Clamp((WalkPose.Ankles[Side].Z-5.)/12.,0.,1.);
                    const FVector Hip=WalkPose.Hip+FVector(0,Sign*12,0);
                    WalkPose.Knees[Side]=WalkingKnee(Hip,WalkPose.Ankles[Side]);
                    WalkPose.Silhouette[Side*2].Fit(Hip,WalkPose.Ankles[Side],.13);
                    WalkPose.Shoulders[Side]=TravelShoulder(WalkPose,Sign);
                    // The left elbow faces the other walker on both legs.
                    // Keep the grip fixed and direct the elbow back.
                    const double Fold=Side?0.:Tuck;
                    if(!BundleWidth) {
                        const double Brace=FMath::SmoothStep(4.,50.,DuckCm);
                        ReachHand(WalkPose,Side,WalkPose.Shoulders[Side]+FVector(
                            -19.*Swing*(1.-.55*Fold)+13.*Brace,Sign*3.*Brace*(1.-Fold),-59.+5.*Lift+20.*Brace),0.,Fold);
                        WalkPose.Palms[Side]=FRotationMatrix::MakeFromZX(WalkPose.Hands[Side]-WalkPose.Elbows[Side],FVector(0,-Sign,0)).ToQuat();
                    } else HoldBundle(WalkPose,Side,BundleWidth,Fold);
                    WalkPose.Silhouette[Side*2+1].Fit(WalkPose.Shoulders[Side],WalkPose.Hands[Side],.11);
                }
                if(Arrival) {
                    const double Blend=Arrival->Weight(StepNow);
                    if(Return && Step->Outbound) {
                        if(Blend>0.) ReleasePress(WalkPose,Work.GetValue(),
                            (Arrival->End-StepNow)/FYardWalk::Release);
                    } else if(Blend>0.) SettleIntoWork(WalkPose,Work.GetValue(),Blend);
                    else if(Return && StepNow<Step->Seen) {
                        const auto& C=Return->Stance;
                        const auto Press=WorkPose(w::PersonAction::Building,Person.Operation,Return->Begin(),
                            PhaseIndex,0.,false,C.ReachZ,C.Pitch,C.Sweep,C.SectorScale,0.,C.HipDrop(),
                            false,0.,C.Bay?C.FootRise:nullptr,Clearance);
                        ReleasePress(WalkPose,Press,(StepNow-Return->Begin())/FYardWalk::Release);
                    }
                    Person.ApproachDrop=83.-WalkPose.Hip.Z;
                }
            }
            ++CrowdPoseSolves;
        }
        auto Part=[&](TArray<FTransform>& Target,FVector Offset,FVector Scale,FQuat Rotation=FQuat::Identity) {
            Target.Add(FTransform(Facing*Rotation,Base+Facing.RotateVector(Offset*Size),Scale*Size));
        };
        Person.RiseRig=Detailed?Garments.Num():INDEX_NONE;
        Person.SimpleHead=ShowLimbs && !Detailed?HeadTransforms.Num():INDEX_NONE;
        BodyDyes.Add(Person.ClothDye());
        Person.WalkLeg=Step?(Detailed?Lower.Num():LimbTransforms.Num()):INDEX_NONE;
        // Average travel direction across a corner without cutting across
        // the route. Use only the current trip, even on a first or paused
        // frame. Rotate the whole rig and its load around the same root.
        double RouteLead=0.;
        TOptional<FVector> Look;
        if(Detailed && !Step && Action==w::PersonAction::Walking) {
            Look=RouteLook(Person,RenderMinute);
            if(Look.IsSet()) {
                // Span the bend over several frames even at 0.1x playback.
                // At real time keep the shorter response for planted steps.
                const double HalfWindow=FMath::Lerp(.024,.038,FMath::SmoothStep(2.,9.6,double(Speed)));
                const FVector2D Before=WalkerPosition(Person,RenderMinute-HalfWindow);
                const FVector2D After=WalkerPosition(Person,RenderMinute+HalfWindow);
                const FVector2D Chord=After-Before;
                if(Chord.SizeSquared()>.01) {
                    const double PathHeading=FMath::Atan2(Chord.Y,Chord.X);
                    Facing=FQuat(FVector::UpVector,PathHeading);
                    LastFacing[Person.Id]=float(FMath::RadiansToDegrees(PathHeading));
                    const FVector Ahead=Facing.UnrotateVector(Look.GetValue()-Base);
                    const double Weight=FMath::SmoothStep(70.,260.,Ahead.X);
                    RouteLead=Weight*FMath::Clamp(.46*FMath::Atan2(Ahead.Y,Ahead.X),-.32,.32);
                }
            }
        }
        // At fast-forward rates individual steps would alias. Keep the
        // shared crowd gait there and resolve contact at viewing speed.
        TOptional<FWorkPose> Routed;
        if(Look.IsSet() && Speed<=2.f) {
            const auto& Path=Trips.FindChecked(Person.Trip);
            if(Path.Metres.Last()>.01) {
                const FRouteStride Travel(Path,RenderMinute,Size,[&](double SampleMinute) {
                    return WalkerPosition(Person,SampleMinute);
                });
                FFootTarget Feet[2];
                double Floor[2];
                for(int32 Side=0;Side<2;++Side) {
                    Feet[Side]=FootTarget(Travel,Travel.At/Travel.Length,Travel.Steps,Side,Size,BundleWidth>0.?.72:1.);
                    const auto& Sole=Feet[Side].Sole;
                    // Use the same triangle for height and sole orientation.
                    // Convert the clearance along its normal to vertical lift.
                    FVector SoleNormal;
                    Floor[Side]=100.*DisplayedGround(Sole.X*.01,Sole.Y*.01,&SoleNormal);
                    if(SoleNormal.Z>.75) {
                        Feet[Side].Normal=SoleNormal;
                        Feet[Side].Lift/=SoleNormal.Z;
                    }
                }
                Routed.Emplace(Slot.GetValue());
                FitRouteStride(Routed.GetValue(),Feet,Floor,Facing,Base,Size,BundleWidth,Cargo.Kg);
            }
        }
        Person.RouteFeet=Routed.IsSet();
        const FWorkPose& Pose=Routed.IsSet()?Routed.GetValue():Slot.GetValue();
        if(Person.RouteFeet) Person.ApproachDrop=83.-Pose.Hip.Z;
        Person.WalkShape=Cargo.Shape;
        Person.WalkLoad=INDEX_NONE;
        auto Bone=[&](TArray<FTransform>& Pool,FVector A,FVector B,double Width) {
            FSegment Segment;
            Segment.Fit(A,B,Width);
            Part(Pool,Segment.Centre,Segment.Scale,Segment.Rotation);
        };
        Part(Bodies,Pose.Body,Detailed?FVector(.165,.24,.39):FVector(.28,.42,.65),Pose.Trunk);
        if(ShowLimbs) {
            if(Detailed) {
                const FVector Spine=Pose.Trunk.GetAxisZ();
                RigIds.Add(Person.Id);
                FDeformPose& ClothPose=Deforms.Emplace_GetRef();
                ClothPose.Cloth[0]=ClothPose.Cloth[1]=0.f;
                ClothPose.Dye=BodyDyes.Last();
                ClothPose.CurlDelta=FVector4f(0,0,0,0);
                if(Cargo.Shape==ELoadShape::Thatch && BundleWidth>0.f && Pose.Holding>0.f && CoreScale<=0.) {
                    // Keep the shared grasp during pickup, then fit each pad
                    // to the compressed section between the bindings.
                    const auto Fit=SheafGrip::Fit(BundleWidth*100.);
                    for(int32 K=0;K<4;++K)
                        ClothPose.CurlDelta[K]=Pose.Holding*Fit[K]-Pose.FingerBend.X;
                }
                if(Plant || Routed.IsSet() || Action==w::PersonAction::Farming || Action==w::PersonAction::Making ||
                   (Contact && (Contact->Bay || Contact->Wall!=INDEX_NONE || Contact->Excavation!=INDEX_NONE))) {
                    // A planted foot can stay still as the hip bends under
                    // a low eave or the worker squats toward wet earth.
                    for(int32 Side=0;Side<2;++Side) {
                        const FVector Hip=Pose.Hip+FVector(0,Side?12:-12,0);
                        const FVector Leg=Pose.Trunk.UnrotateVector(Pose.Knees[Side]-Hip);
                        ClothPose.Cloth[Side]=float(FMath::Atan2(Leg.X,-Leg.Z));
                    }
                }
                FVector2f& Grip=Grips.Add_GetRef(Pose.FingerBend);
                if(CoreScale>0.) {
                    const int32 Support=1-(PhaseIndex&1);
                    Person.SupportHand=Support;
                    // Smaller pieces allow a tighter grip. Keep the
                    // probing fingertips of the other hand unbent.
                    Grip[Support]=float(1.-.27*CoreScale);
                    Person.CoreSlot=Cores.Num();
                    const FVector Axis=Pose.Palms[Support].GetAxisX();
                    Part(Cores,Pose.Hands[Support]+Axis*(2.+2.3*CoreScale),FVector(CoreScale),
                         FRotationMatrix::MakeFromZX(Axis,Pose.Palms[Support].GetAxisZ()).ToQuat());
                }
                Part(Garments,Pose.Hip,FVector::OneVector,Pose.Trunk);
                const double Nod=Contact?FMath::DegreesToRadians(7.):Pose.LookUp;
                FQuat Portrait=Pose.Trunk;
                if(Pose.NeckTurn!=0.) Portrait*=FQuat(FVector::UpVector,Pose.NeckTurn);
                if(Plant || Routed.IsSet()) Portrait*=FQuat(FVector::UpVector,-Pose.ShoulderYaw);
                Portrait*=FQuat(FVector::RightVector,Nod);
                if(Plant) Portrait=FQuat(FVector::UpVector,Pose.GazeYaw)*Portrait;
                else if(RouteLead!=0.) Portrait=FQuat(FVector::UpVector,RouteLead)*Portrait;
                Part(Portraits,Pose.Head,Person.HeadProportions(),Portrait);
                PortraitData.Add(Person.HairAndEyes());
                ThumbTurns.Add(Pose.Opposition);
                Expressions.Emplace(Person.LidClosure(FaceSeconds),Person.Stubble(),
                                    Person.FaceKey(),FMath::Clamp(float(Person.Age)*.01f,0.f,1.f));
                // Work in head space. Bound the excursion
                // for close reaches so the pupils stay within the lids.
                FVector4f& Motion=FaceMotion.Add_GetRef(FVector4f(0.f,0.f,Pose.OpenJaw,0.f));
                // Acquire the exit early, then let the turning head catch up.
                // Use the fitted feet's clock, including when the view pauses.
                if(Plant && Turning && !Person.Asleep && Pose.Attention==0.f) {
                    const double Lead=FMath::SmoothStep(0.,.22,TurnPhase)*
                        (1.-FMath::SmoothStep(.25,.84,TurnPhase));
                    Motion.X=float(FMath::Clamp(Step->TurnDegrees*.0034,-.27,.27)*Lead);
                }
                if(Pose.Attention>0.f) {
                    const FVector Target=Pose.OpenJaw>0.f?Pose.Hands[0]:(Pose.Hands[0]+Pose.Hands[1])*.5;
                    const FVector Relative=Portrait.UnrotateVector(Target-Pose.Head);
                    const double Depth=FMath::Max(18.,Relative.X-9.);
                    Motion.X=Pose.Attention*float(FMath::Clamp(.61*Relative.Y/Depth,-.31,.31));
                    Motion.Y=Pose.Attention*float(FMath::Clamp(.42*Relative.Z/Depth,-.26,.20));
                    // Each eye is 3.2 cm off the midline. Pull both
                    // inward for near work. Release with the attention
                    // envelope as food reaches the lips.
                    const double Range=FMath::Sqrt(Depth*Depth+Relative.Y*Relative.Y+Relative.Z*Relative.Z);
                    Motion.W=Pose.Attention*float(FMath::Min(.11,.61*3.2/Range));
                }
                else if(Plant && !Turning && !Arrival && Step->Building && !Person.Asleep) {
                    // Check the actual sill in the last strides, then look up
                    // before crossing. The walk clock also freezes the glance.
                    const double Progress=Step->Progress(StepNow);
                    const FVector2D ToSill=Step->Door-Pos;
                    const double AheadMetres=ToSill|Step->Tangent(Progress);
                    const double Glance=FMath::SmoothStep(.18,.85,AheadMetres)*
                        (1.-FMath::SmoothStep(1.9,3.,AheadMetres))*FMath::SmoothStep(0.,.09,Progress);
                    if(Glance>0.) {
                        const FVector Sill(100.*ToSill,DisplayedGround(Step->Door.X,Step->Door.Y)*100.-Base.Z);
                        const FVector Relative=Portrait.UnrotateVector(Facing.UnrotateVector(Sill)/Size-Pose.Head);
                        const double Depth=FMath::Max(35.,Relative.X-9.);
                        Motion.X=float(Glance*FMath::Clamp(.64*Relative.Y/Depth,-.28,.28));
                        Motion.Y=float(Glance*FMath::Clamp(.34*Relative.Z/Depth,-.24,0.));
                    }
                }
                else if(Look.IsSet()) {
                    RigHistory.RouteSlots.Add(Person.RiseRig);
                    const FVector Local=Portrait.UnrotateVector(
                        Facing.UnrotateVector(Look.GetValue()-Base)/Size-Pose.Head);
                    const double Weight=FMath::SmoothStep(68.,275.,Local.X);
                    const double Depth=FMath::Max(68.,Local.X);
                    Motion.X=float(Weight*FMath::Clamp(.76*Local.Y/Depth,-.28,.28));
                    Motion.Y=float(Weight*FMath::Clamp(.52*Local.Z/Depth,-.22,.13));
                }
                // Fit the neck between the inside of the collar and the
                // underside of the skull, including a tucked or turned head.
                const FVector Collar=Pose.Hip+Spine*51.;
                const FVector Nape=Pose.Head-Portrait.GetAxisZ()*4.;
                const FVector Neck=Nape-Collar;
                // Share the turn between jaw and chest. Keep the local +X
                // throat facing forward even when the entire spine tilts.
                const FVector NeckAxis=Neck.GetSafeNormal(UE_SMALL_NUMBER,Spine);
                // A sleeper rests one cheek on the floor. Project first so
                // the lowered skull doesn't amplify twist around the spine.
                const FVector Chest=FVector::VectorPlaneProject(Pose.Trunk.GetAxisX(),NeckAxis).GetSafeNormal();
                const FVector Jaw=Portrait.GetAxisX();
                const double Twist=FMath::Atan2((Chest^Jaw)|NeckAxis,Chest|Jaw);
                const FVector Throat=FQuat(NeckAxis,.55*Twist).RotateVector(Chest);
                Part(NeckParts,(Nape+Collar)*.5,FVector(.107,.107,(Neck.Size()+4.)*.01),
                    FRotationMatrix::MakeFromZX(NeckAxis,Throat).ToQuat());
            } else {
                const FVector3f Traits=Person.HairAndEyes();
                HeadChannels.Add(Traits.X);
                HeadChannels.Add(Traits.Y);
                // Each side emits a leg and then an arm. Preserve the
                // garment colour as the resident leaves the detailed set.
                for(int32 Side=0;Side<2;++Side) {
                    LimbPigments.Add(Traits.X);
                    LimbPigments.Add(-1.f);
                    LimbPigments.Add(Traits.X);
                    LimbPigments.Add(BodyDyes.Last());
                }
                Part(HeadTransforms,Pose.Head,FVector(.21,.185,.245)*Person.HeadProportions(),Pose.Trunk);
            }
            for(int32 Side=0;Side<2;++Side) {
                const FVector Hip=Pose.Hip+FVector(0,Side?12:-12,0);
                if(Detailed) {
                    Bone(Upper,Hip,Pose.Knees[Side],.165); Bone(Lower,Pose.Knees[Side],Pose.Ankles[Side],.135);
                    Bone(Upper,Pose.Shoulders[Side],Pose.Elbows[Side],.115); Bone(Lower,Pose.Elbows[Side],Pose.Hands[Side],.098);
                    const FVector Arm=Pose.Elbows[Side]-Pose.Shoulders[Side];
                    // Local -Z follows the arm. Keep the folds aligned with
                    // the trunk as the resident reaches forward or stoops.
                    const FQuat Sleeve=FRotationMatrix::MakeFromZY(-Arm,Pose.Trunk.GetAxisY()).ToQuat();
                    const double Ease=Action==w::PersonAction::Making && BundleWidth<=0.?.9:1.;
                    const FVector SleeveScale(Ease,Ease,Arm.Size()/32.);
                    Part(Fabric,Pose.Shoulders[Side],SleeveScale,Sleeve);
                    // Fit the crown toward a point on the sloping yoke.
                    // Work in adult cm before the common stature transform.
                    // Bound the pull so it cannot uncover the shoulder joint.
                    const FVector Seam=Pose.Hip+Pose.Trunk.RotateVector(FVector(0.,Side?17.:-17.,46.));
                    const FVector Draw=(Seam-Pose.Shoulders[Side]).GetClampedToMaxSize(4.)*.35;
                    FDeformPose& Garment=Deforms.Last();
                    Garment.Sleeve[Side]=FVector3f(Sleeve.UnrotateVector(Draw)/SleeveScale);
                    // Drag the outer yoke forward and lift the armhole with the
                    // upper arm. Keep this in the shirt's local frame so that
                    // leaning the torso alone cannot stretch the fabric.
                    const FVector Axis=Pose.Trunk.UnrotateVector(Arm.GetSafeNormal());
                    Garment.Cloth[2+2*Side]=float(1.85*Axis.X);
                    Garment.Cloth[3+2*Side]=float(1.6*(1.+Axis.Z));
                    if(Contact && !Return && !Side) Contact->Hand=Palms[0].Num();
                    Part(Palms[Side],Pose.Hands[Side],FVector::OneVector,Pose.Palms[Side]);
                    // Tuck the buried wrist ring toward the actual forearm.
                    // Preserve every palm and finger contact in grip space.
                    const FVector ToElbow=Pose.Palms[Side].UnrotateVector(
                        (Pose.Elbows[Side]-Pose.Hands[Side]).GetSafeNormal());
                    const FVector DrawToArm=(ToElbow*6.8).GetClampedToMaxSize2D(1.75);
                    WristDraw[Side].Emplace(float(DrawToArm.X),float(DrawToArm.Y));
                    const FQuat Turn=Pose.ShoeTurn[Side];
                    Part(FootParts[Side],Pose.Ankles[Side]+Turn.RotateVector(FVector(6,0,0)),FVector::OneVector,Turn);
                } else {
                    for(int32 PartIndex=Side*2;PartIndex<Side*2+2;++PartIndex) {
                        const auto& Segment=Pose.Silhouette[PartIndex];
                        Part(LimbTransforms,Segment.Centre,Segment.Scale,Segment.Rotation);
                    }
                }
            }
            if(BundleWidth>0 && Action!=w::PersonAction::Sleeping) {
                Person.WalkLoad=LoadTransforms.Num();
                const FVector Envelope=Cargo.Envelope(BundleWidth);
                if(Cargo.Shape==ELoadShape::Water) WaterLitres.Add(Cargo.WaterL);
                Part(LoadTransforms,Action==w::PersonAction::Resting?FVector(30,0,32):Pose.LoadCentre(),Envelope,Pose.LoadTurn);
            }
        }
    }
    auto Update=[this](UInstancedStaticMeshComponent* Pool,const TArray<FTransform>& Transforms) {
        const int32 Before=Pool->GetInstanceCount(), After=Transforms.Num();
        const int32 Shared=FMath::Min(Before,After);
        const bool Simple=Pool==Heads || Pool==Limbs;
        if(Before!=After) {
            // Preserve the existing slots on small changes at the 250 m
            // boundary. The population is emitted in frame order, so
            // even the retained slots need fresh poses and appearance.
            const int32 Change=FMath::Abs(After-Before);
            if(!Simple || Change>=Shared) {
                if(CrowdSweep.Sampling && Simple) CrowdSweep.Rebuilt+=After;
                Pool->ClearInstances();
                if(After) Pool->AddInstances(Transforms,false,false,false);
                return;
            }
            if(After>Before) {
                Pool->AddInstancesById(MakeArrayView(Transforms).Right(Change),false,false);
            } else {
                // Remove from the end. No retained index is renumbered.
                for(int32 I=Before-1;I>=After;--I) Pool->RemoveInstance(I);
            }
        }
        if(Shared) {
            Pool->BatchUpdateInstancesTransforms(0,MakeArrayView(Transforms).Left(Shared),false,false,true);
            Pool->MarkRenderInstancesDirty();
        }
    };
    Update(Toolstones,Cores);
    Update(Citizens,Bodies); Update(Heads,HeadTransforms); Update(Limbs,LimbTransforms);
    // Appearance rarely changes. Skip the renderer's per-instance
    // dirty tracking unless the ordered channels actually changed.
    auto ApplyColours=[](UInstancedStaticMeshComponent* Pool,const TArray<float>& Values) {
        if(Values.IsEmpty() || Pool->PerInstanceSMCustomData==Values) return;
        Pool->SetCustomData(0,Pool->GetInstanceCount()-1,Values,false);
        Pool->MarkRenderInstancesDirty();
    };
    ApplyColours(Citizens,BodyDyes);
    ApplyColours(Heads,HeadChannels);
    ApplyColours(Limbs,LimbPigments);
    if(CrowdSweep.Sampling) {
        // Probe both sides of the retained/appended boundary as well
        // as the tail and an interior slot after packing and tinting.
        auto CheckPool=[this](UInstancedStaticMeshComponent* Pool,const TArray<FTransform>& PosesToCheck,
                              const TArray<float>& Colours,int32 Parts) {
            const int32 N=PosesToCheck.Num();
            if(Pool->GetInstanceCount()!=N || Pool->PerInstanceSMCustomData!=Colours) {
                ++CrowdSweep.Bad;
                return;
            }
            const int32 Edge=FMath::Min(N,Parts*CrowdSweep.Simple);
            for(const int32 I:{0,N/2,Edge-1,Edge,N-1}) {
                if(!PosesToCheck.IsValidIndex(I)) continue;
                FTransform Actual;
                if(!Pool->GetInstanceTransform(I,Actual,false) || !Actual.Equals(PosesToCheck[I],.01))
                    ++CrowdSweep.Bad;
            }
        };
        CheckPool(Heads,HeadTransforms,HeadChannels,1);
        CheckPool(Limbs,LimbTransforms,LimbPigments,4);
    }
    for(int32 I=0;I<int32(ELoadShape::Count);++I) Update(LoadPool(ELoadShape(I)),LoadBatches[I]);
    for(int32 I=0;I<WaterLitres.Num();++I)
        WaterLoads->SetCustomDataValue(I,0,WaterLitres[I],false);
    // Temporal reconstruction needs the last pose of the same resident,
    // never that of a neighbour who just left the nearest 128. Suppress
    // velocity on cuts, large corrections, fast-forward and paused frames.
    auto& Last=RigHistory;
    const bool Continuous=!Still && Speed<=BaseSpeed && !Last.Owners.IsEmpty();
    TMap<uint64,int32> PreviousSlots;
    const bool Reordered=Continuous && Last.Owners!=RigIds;
    if(Reordered) {
        for(int32 I=0;I<Last.Owners.Num();++I) PreviousSlots.Add(Last.Owners[I],I);
    }
    TArray<int32,TInlineAllocator<128>> Source;
    bool Remap=!Continuous || Reordered;
    for(int32 I=0;I<RigIds.Num();++I) {
        int32 Old=Continuous?I:INDEX_NONE;
        if(Reordered) {
            const int32* Slot=PreviousSlots.Find(RigIds[I]);
            Old=Slot?*Slot:INDEX_NONE;
        }
        if(Old!=INDEX_NONE &&
           FVector::DistSquared(Last.Tunics[Old].GetLocation(),Garments[I].GetLocation())>FMath::Square(150.)) {
            Old=INDEX_NONE;
            Remap=true;
        }
        Source.Add(Old);
    }
    TArray<FTransform> Ordered;
    auto UpdateRig=[&](UInstancedStaticMeshComponent* Pool,TArray<FTransform>& Current,
                       TArray<FTransform>& Previous,int32 Parts) {
        check(Current.Num()==RigIds.Num()*Parts);
        if(Pool->GetInstanceCount()!=Current.Num()) {
            // UE 5.8 ClearInstances does not empty PerInstancePrevTransform.
            Pool->SetHasPerInstancePrevTransforms(false);
            Pool->ClearInstances();
            Pool->SetHasPerInstancePrevTransforms(true);
            Pool->AddInstances(Current,false,false,false);
        }
        if(Current.Num()) {
            if(Remap) {
                Ordered.Reset(Current.Num());
                for(int32 I=0;I<Source.Num();++I) {
                    const int32 Old=Source[I];
                    Ordered.Append(Old==INDEX_NONE?Current.GetData()+I*Parts:Previous.GetData()+Old*Parts,Parts);
                }
            }
            Pool->BatchUpdateInstancesTransforms(0,Current,Remap?Ordered:Previous,false,false,true);
            Pool->MarkRenderInstancesDirty();
        }
        Previous=MoveTemp(Current);
    };
    UpdateRig(Clothing,Fabric,Last.Sleeves,2);
    UpdateRig(Necks,NeckParts,Last.Neck,1);
    UpdateRig(LeftFeet,FootParts[0],Last.LeftFoot,1);
    UpdateRig(RightFeet,FootParts[1],Last.RightFoot,1);
    UpdateRig(LeftHands,Palms[0],Last.Left,1);
    UpdateRig(RightHands,Palms[1],Last.Right,1);
    UpdateRig(UpperLimbs,Upper,Last.Upper,4);
    UpdateRig(LowerLimbs,Lower,Last.Lower,4);
    UpdateRig(Tunics,Garments,Last.Tunics,1);
    // Reuse each head's transform and remapped velocity history. The
    // instance cull radius limits the fine fibres to close views.
    TArray<FTransform> Strands=Portraits;
    UpdateRig(LooseHair,Strands,Last.Strands,1);
    UpdateRig(ResidentFaces,Portraits,Last.Faces,1);
    Last.Owners=MoveTemp(RigIds);
    // All heads now have their current transforms, including later slots.
    for(int32 I:Last.RouteSlots) {
        const auto Glance=PassingLook(I);
        if(Glance.Peer==INDEX_NONE) continue;
        FaceMotion[I].X=FMath::Lerp(FaceMotion[I].X,float(Glance.Iris.X),float(Glance.Weight));
        FaceMotion[I].Y=FMath::Lerp(FaceMotion[I].Y,float(Glance.Iris.Y),float(Glance.Weight));
    }
    // Read back rendered feet and decking by resident, not by batch order.
    if(ObservedRoof && WorkSiteRev==BuildingRev) {
        const auto* Site=WorkSites.Find(ObservedRoof);
        const auto* Pair=RepairPairs.Find(ObservedRoof);
        if(Site && Site->ObservedSectors && Pair) for(uint64 Id:{Pair->Near,Pair->Far}) {
            if(!Id) continue;
            const int32 Index=Last.Owners.IndexOfByKey(Id);
            const auto* Work=WorkContacts.Find(Id);
            if(Index==INDEX_NONE || !Work || Work->Board!=Site->Board || Work->Hand!=Index) continue;
            FTransform L,R,D,Panel;
            if(!LeftFeet->GetInstanceTransform(Index,L,true) || !RightFeet->GetInstanceTransform(Index,R,true) ||
               !Decks->GetInstanceTransform(Site->Board,D,true) || !ReadInstalledPanel(Site->Panel,Panel) ||
               !ReadSharedEdge(*Site,Panel)) {
                UE_LOG(LogTemp,Display,TEXT("TCE_SEAM_FAILED id=%llu"),Id);
                continue;
            }
            const FVector A=L.GetLocation(), B=R.GetLocation(), BasePoint=D.GetLocation();
            UE_LOG(LogTemp,Display,TEXT("TCE_SEAM_STANCE site=%llu person=%llu paid=%d cm=%.3f,%.3f,%.3f,%.3f,%.3f,%.3f,%.3f,%.3f,%.3f"),
                ObservedRoof,Id,Site->ObservedSectors,A.X,A.Y,A.Z,B.X,B.Y,B.Z,BasePoint.X,BasePoint.Y,BasePoint.Z);
        }
    }
    // Keep the same resident correspondence as the head transforms.
    // Never borrow a blink or mouth position from the previous occupant.
    Swap(Last.Deforms,Last.Spare);
    for(int32 I=0;I<Last.Deforms.Num();++I) {
        // Match all visible skin to the portrait even when the closest
        // residents change slots. Slot zero is free on the rigid parts.
        const float Appearance=PortraitData[I].X;
        for(auto* Pool:{Necks.Get(),LeftFeet.Get(),RightFeet.Get()})
            Pool->SetCustomDataValue(I,0,Appearance,false);
        for(int32 J=4*I;J<4*I+4;++J) {
            UpperLimbs->SetCustomDataValue(J,0,Appearance,false);
            LowerLimbs->SetCustomDataValue(J,0,Appearance,false);
        }
        LeftHands->SetCustomDataValue(I,0,Grips[I].X,false);
        RightHands->SetCustomDataValue(I,0,Grips[I].Y,false);
        LeftHands->SetCustomDataValue(I,1,ThumbTurns[I],false);
        RightHands->SetCustomDataValue(I,1,0.f,false);
        for(int32 Side=0;Side<2;++Side) {
            auto* Pool=Side?RightHands.Get():LeftHands.Get();
            Pool->SetCustomDataValue(I,2,WristDraw[Side][I].X,false);
            Pool->SetCustomDataValue(I,3,WristDraw[Side][I].Y,false);
            Pool->SetCustomDataValue(I,4,Appearance,false);
            for(int32 K=0;K<4;++K)
                Pool->SetCustomDataValue(I,5+K,Last.Deforms[I].CurlDelta[K],false);
        }
        for(int32 J=0;J<3;++J) ResidentFaces->SetCustomDataValue(I,J,PortraitData[I][J],false);
        ResidentFaces->SetCustomDataValue(I,3,Expressions[I].X,false);
        ResidentFaces->SetCustomDataValue(I,4,Expressions[I].Y,false);
        for(int32 J=0;J<3;++J) ResidentFaces->SetCustomDataValue(I,5+J,FaceMotion[I][J],false);
        ResidentFaces->SetCustomDataValue(I,8,Expressions[I].Z,false);
        ResidentFaces->SetCustomDataValue(I,9,Expressions[I].W,false);
        ResidentFaces->SetCustomDataValue(I,10,FaceMotion[I].W,false);
        auto& NowPose=Last.Deforms[I];
        NowPose.Motion=FaceMotion[I];
        NowPose.Lid=Expressions[I].X;
        const auto& Prior=Source[I]==INDEX_NONE?NowPose:Last.Spare[Source[I]];
        ResidentFaces->SetCustomDataValue(I,11,Prior.Lid,false);
        for(int32 J=0;J<4;++J) ResidentFaces->SetCustomDataValue(I,12+J,Prior.Motion[J],false);
        LooseHair->SetCustomDataValue(I,0,Appearance,false);
        LooseHair->SetCustomDataValue(I,1,PortraitData[I].Y,false);
        // The head frame rotates through the prevailing wind. Soften
        // gusts with the same presentation clock as blinks and pin the
        // ends in the vertex shader. Maximum movement is 0.9 mm.
        const FVector Local=Last.Faces[I].GetRotation().UnrotateVector(HairWind);
        const double Phase=FaceSeconds*5.3+Expressions[I].Z*17.;
        const double Flex=.72+.19*FMath::Sin(Phase)+.09*FMath::Sin(2.43*Phase);
        const FVector Offset=Local.GetClampedToMaxSize(8.)*(.01125*Flex);
        for(int32 J=0;J<3;++J) LooseHair->SetCustomDataValue(I,HairWindStart+J,float(Offset[J]),false);
        float Channels[ClothStride]={NowPose.Dye};
        for(int32 K=0;K<ClothChannels;++K) {
            Channels[1+K]=NowPose.Cloth[K];
            Channels[1+ClothChannels+K]=Prior.Cloth[K];
        }
        Tunics->SetCustomData(I,MakeArrayView(Channels),false);
        for(int32 Side=0;Side<2;++Side) {
            float Cap[ClothStride]={NowPose.Dye};
            for(int32 K=0;K<3;++K) {
                Cap[1+K]=NowPose.Sleeve[Side][K];
                Cap[1+ClothChannels+K]=Prior.Sleeve[Side][K];
            }
            Clothing->SetCustomData(2*I+Side,MakeArrayView(Cap),false);
        }
    }
}

void AObserverScene::SelectPersonInPanels(uint64 Id) {
    SelectedId=Id;
    if(!Browser.IsValid() || !Id) return;
    // The first snapshot clears selection in the inspector. Wait for this world's
    // snapshot before selecting, and cancel a pending request on the next pick.
    Browser->ExecuteJavascript(FString::Printf(TEXT(
        "(()=>{const id=%llu,epoch=%u;let tries=0,sent=false;"
        "clearTimeout(window.tcePickTimer);"
        "function pick(){const api=window.__TCE__,s=api?.state();"
        "if(s?.world&&s.epoch===epoch){"
        "if(!sent){api.select(id);sent=true;}"
        "else if(s.selected?.id!==id)return;"
        "else if(s.selected.name){console.log('TCE_PANEL_PERSON id='+id+' epoch='+epoch);return;}"
        "}else if(sent)return;"
        "if(++tries<100)window.tcePickTimer=setTimeout(pick,100);}"
        "pick();})();"),Id,CurrentEpoch));
}

void AObserverScene::PickPerson() {
    auto* PC=GetWorld()->GetFirstPlayerController();
    float MouseX=0,MouseY=0;
    if(!PC || !PC->GetMousePosition(MouseX,MouseY)) return;
    uint64 Closest=0; double Best=FMath::Square(22.);
    for(const FWalker& Person:People) if(const FVector* Position=LastPositions.Find(Person.Id)) {
        FVector2D Screen;
        if(!PC->ProjectWorldLocationToScreen(*Position+FVector(0,0,90),Screen)) continue;
        double Distance=FVector2D::DistSquared(Screen,FVector2D(MouseX,MouseY));
        if(Distance<Best) {Best=Distance;Closest=Person.Id;}
    }
    if(Closest) SelectPersonInPanels(Closest);
}
