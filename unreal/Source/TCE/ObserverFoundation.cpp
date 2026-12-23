// Temporary excavation surfaces follow visible terrain, never the collision mesh.
#include "ObserverMode.h"
#include "ProceduralMeshComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Math/RandomStream.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"

void AObserverScene::FocusDigSite(int32 Stage) {
    const bool Watch=FParse::Param(FCommandLine::Get(),TEXT("TCEWatchDig"));
    TMap<uint64,uint64> Workers;
    if(Watch) for(const auto& Person:People) {
        const auto* Work=WorkContacts.Find(Person.Id);
        if(Work && Work->Excavation!=INDEX_NONE) Workers.Add(Person.WorkBuilding,Person.Id);
    }
    double Best=MAX_dbl;
    const FDigSite* Chosen=nullptr;
    for(const auto& Site:DigSites) {
        if(Site.Stage!=Stage || (Watch && !Workers.Contains(Site.Id))) continue;
        int32 Open=0,Installed=0;
        for(int32 I=Site.First;I<Site.End;++I) {
            Open+=Sockets[I].Dug>0 && !Sockets[I].Filled;
            Installed+=Sockets[I].Filled;
        }
        if(Open<3 || (Stage==1 && Installed==0)) continue;
        const double Distance=FVector2D::DistSquared(Site.Centre,FVector2D(Focus));
        if(Distance<Best) { Best=Distance; Chosen=&Site; }
    }
    if(!Chosen) { UE_LOG(LogTemp,Display,TEXT("TCE_DIG_FOCUS_MISSING stage=%d"),Stage); return; }
    DigTarget=Chosen->Id;
    FollowId=0;
    Focus=FVector(Chosen->Centre,0);
    if(Watch) {
        DigWorker=Workers.FindChecked(DigTarget);
        DigLow=MAX_dbl; DigHigh=-MAX_dbl; DigSamples=0; DigStroke={};
        FollowId=PendingWorkView=DigWorker;
        SelectPersonInPanels(FollowId);
        FollowCrowd(Minute);
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_DIG_FOCUS id=%llu stage=%d x=%.2f y=%.2f"),
        Chosen->Id,Stage,Focus.X/100.,Focus.Y/100.);
}

namespace {
constexpr int32 LipSides=16, Rings=5, ClodCount=7, ClodSides=5;
constexpr int32 SocketVertices=1+Rings*LipSides+ClodCount*(1+ClodSides);
constexpr int32 SocketIndices=3*(LipSides*(2*Rings-1)+ClodCount*ClodSides);
constexpr int32 CoarseSides=LipSides/2,CoarseRings=3;
constexpr int32 CoarseVertices=1+CoarseRings*CoarseSides;
constexpr int32 CoarseIndices=3*CoarseSides*(2*CoarseRings-1);
// Sites are in distance order, so the detailed sockets form a prefix.
int32 FirstIndex(int32 Socket,int32 Detailed) {
    return Socket*CoarseIndices+FMath::Min(Socket,Detailed)*(SocketIndices-CoarseIndices);
}
int32 FirstVertex(int32 Socket,int32 Detailed) {
    return Socket*CoarseVertices+FMath::Min(Socket,Detailed)*(SocketVertices-CoarseVertices);
}
}

// Read the same rim and loose clods that are uploaded to the renderer.
double AObserverScene::SoilSurface(int32 Socket,FVector2D XY) const {
    const auto* Mesh=FoundationSoil->GetProcMeshSection(0);
    double HeightCm=DisplayedGround(XY.X*.01,XY.Y*.01)*100.;
    if(Mesh && VisibleSockets.IsValidIndex(Socket)) {
        const auto& Vertices=Mesh->ProcVertexBuffer;
        const auto& Faces=Mesh->ProcIndexBuffer;
        const int32 EndIndex=FirstIndex(Socket+1,DetailedSockets);
        for(int32 I=FirstIndex(Socket,DetailedSockets);I<EndIndex;I+=3) {
            const FVector A=Vertices[Faces[I]].Position;
            const FVector& End=Vertices[Faces[I+1]].Position;
            const FVector& Other=Vertices[Faces[I+2]].Position;
            if(XY.X<FMath::Min3(A.X,End.X,Other.X) || XY.X>FMath::Max3(A.X,End.X,Other.X) ||
               XY.Y<FMath::Min3(A.Y,End.Y,Other.Y) || XY.Y>FMath::Max3(A.Y,End.Y,Other.Y)) continue;
            const FVector B=End-A,C=Other-A;
            const FVector2D U(B),V(C),P=XY-FVector2D(A);
            const double Area=U^V;
            if(FMath::Abs(Area)<1.e-8) continue;
            const double X=(P^V)/Area,Y=(U^P)/Area;
            if(X>=-1.e-6 && Y>=-1.e-6 && X+Y<=1.000001)
                HeightCm=FMath::Max(HeightCm,A.Z+X*B.Z+Y*C.Z);
        }
    }
    return HeightCm;
}

double AObserverScene::FieldFingerGap(uint64 FieldId,const FTransform& Hand,int32 Side) const {
    const int32* Index=FieldById.Find(FieldId);
    return FingerGap(INDEX_NONE,Hand,Side,Index?&FieldPresentations[*Index]:nullptr);
}

double AObserverScene::FingerGap(int32 Socket,const FTransform& Hand,int32 Side,const FFieldPresentation* Field) const {
    // Palm and four tip rings in art/vernacular/build_residents.py, in cm.
    // Probe both sides of the fingertips where a tilted hand meets the rim.
    double Lowest=MAX_dbl;
    auto Sample=[&](double X,double Y,double Z) {
        const FVector P=Hand.TransformPosition(FVector(X,Side?Y:-Y,Z));
        const FVector2D XY(P);
        const FVector2D Metres=XY*.01;
        const double Lift=Field && Field->Bounds.IsInside(Metres) && Metres.X<Field->ClearedX()?FieldLiftCm:0.;
        Lowest=FMath::Min(Lowest,P.Z-SoilSurface(Socket,XY)-Lift);
    };
    Sample(2.,0.,-4.6);
    Sample(2.,0.,-.8);
    constexpr double Ends[]={10.4,11.2,10.6,8.8};
    for(int32 I=0;I<4;++I) {
        const double Y=(2*I-3)*1.08;
        Sample(1.8,Y,Ends[I]);
        Sample(1.9,Y,Ends[I]-.5);
    }
    return Lowest;
}

void AObserverScene::SampleExcavation() {
    const auto* Work=WorkContacts.Find(DigWorker);
    const auto* Site=WorkSites.Find(DigTarget);
    if(!Work || !Site || Work->Excavation==INDEX_NONE || Site->Excavation!=Work->Excavation ||
       Work->Hand==INDEX_NONE || WorkSiteRev!=BuildingRev) {
        if(DigSamples) ++DigStroke.Missing;
        return;
    }
    FTransform Hand;
    const int32 Socket=VisibleSockets.IndexOfByKey(Sockets[Work->Excavation]);
    if(Socket==INDEX_NONE) { if(DigSamples) ++DigStroke.Missing; return; }
    auto& Trace=DigStroke;
    for(int32 Side=0;Side<2;++Side) {
        FTransform Upper,Lower;
        const int32 Arm=4*Work->Hand+2*Side+1;
        if(!(Side?RightHands:LeftHands)->GetInstanceTransform(Work->Hand,Hand,true) ||
           !UpperLimbs->GetInstanceTransform(Arm,Upper,true) ||
           !LowerLimbs->GetInstanceTransform(Arm,Lower,true)) { Trace.WorstJoint=MAX_dbl; return; }
        auto Joint=[&](double Error) { Trace.WorstJoint=FMath::Max(Trace.WorstJoint,Error); };
        Joint(FMath::Abs(Upper.GetScale3D().Z*100.-31.));
        Joint(FMath::Abs(Lower.GetScale3D().Z*100.-31.));
        Joint(FVector::Distance(Upper.TransformPosition(FVector(0,0,50)),Lower.TransformPosition(FVector(0,0,-50))));
        Joint(FVector::Distance(Lower.TransformPosition(FVector(0,0,50)),Hand.GetLocation()));
        const double Gap=FingerGap(Socket,Hand,Side);
        Trace.MinGap=FMath::Min(Trace.MinGap,Gap);
        if(!Side) Trace.MaxBrace=FMath::Max(Trace.MaxBrace,FMath::Abs(Gap));
        else {
            if(Gap<.2) {
                ++Trace.Presses;
                if(Trace.Released) ++Trace.Cycles;
                Trace.Released=false;
            } else if(Gap>14.) {
                ++Trace.Releases;
                Trace.Released=true;
            }
            if(DigSamples) Trace.MaxTravel=FMath::Max(Trace.MaxTravel,FVector::Distance(Trace.Previous,Hand.GetLocation()));
            Trace.Previous=Hand.GetLocation();
        }
    }
    const double Z=Hand.GetLocation().Z-DisplayedGround(Work->Root.X,Work->Root.Y)*100.;
    DigLow=FMath::Min(DigLow,Z);
    DigHigh=FMath::Max(DigHigh,Z);
    ++DigSamples;
}

void AObserverScene::CheckFoundationSoil() const {
    int32 Stage=0;
    if(!FParse::Value(FCommandLine::Get(),TEXT("TCEDigStage="),Stage)) return;
    const auto* Mesh=FoundationSoil->GetProcMeshSection(0);
    const int32 Count=VisibleSockets.Num();
    bool Fits=Mesh && Count>0 && Count<=320 && DetailedSockets>0 && DetailedSockets<=Count &&
        Mesh->ProcVertexBuffer.Num()==FirstVertex(Count,DetailedSockets) &&
        Mesh->ProcIndexBuffer.Num()==FirstIndex(Count,DetailedSockets) && !Mesh->bEnableCollision;
    int32 Open=0,Closed=0,Partial=0;
    // Read actual world-space post transforms, independently of the grammar scan.
    TSet<FIntPoint> Feet;
    for(int32 I=0;I<Posts->GetInstanceCount();++I) {
        FTransform T;
        if(!Posts->GetInstanceTransform(I,T,true)) { Fits=false; break; }
        const FVector P=T.GetLocation();
        Feet.Add(FIntPoint(FMath::RoundToInt(P.X),FMath::RoundToInt(P.Y)));
    }
    if(FParse::Param(FCommandLine::Get(),TEXT("TCEWatchDig"))) {
        const auto* Contact=WorkContacts.Find(DigWorker);
        const auto* Site=WorkSites.Find(DigTarget);
        const bool Moving=Contact && Site && FollowId==DigWorker && SelectedId==DigWorker &&
            Contact->Excavation!=INDEX_NONE && Contact->Excavation==Site->Excavation && Contact->Hand!=INDEX_NONE &&
            Sockets.IsValidIndex(Contact->Excavation) && VisibleSockets.Contains(Sockets[Contact->Excavation]) &&
            WorkSiteRev==BuildingRev &&
            DigSamples>=30 && DigLow>=9. && DigHigh<=29. && DigHigh-DigLow>15.;
        const auto& T=DigStroke;
        const bool ContactOK=T.Presses>=5 && T.Releases>=5 && T.Cycles>=2 && T.MinGap>=-.1 &&
            T.MaxBrace<=.2 && T.WorstJoint<.15 && T.MaxTravel<7.;
        Fits &= Moving && ContactOK;
        UE_LOG(LogTemp,Display,TEXT("TCE_DIG_TRACK gaps=%d eye_step_cm=%.3f"),T.Missing,T.EyeStep);
        UE_LOG(LogTemp,Display,TEXT("TCE_DIG_CONTACT_%s touches=%d lifts=%d cycles=%d min_cm=%.3f brace_cm=%.3f joint_cm=%.3f step_cm=%.3f"),
            ContactOK?TEXT("OK"):TEXT("FAILED"),T.Presses,T.Releases,T.Cycles,T.MinGap,T.MaxBrace,T.WorstJoint,T.MaxTravel);
        UE_LOG(LogTemp,Display,TEXT("TCE_DIG_HAND_%s person=%llu site=%llu samples=%d low_cm=%.2f high_cm=%.2f"),
            Moving?TEXT("OK"):TEXT("FAILED"),DigWorker,DigTarget,DigSamples,DigSamples?DigLow:0.,DigSamples?DigHigh:0.);
    }
    int32 SiteOpen=0,SiteFilled=0;
    for(const auto& Site:DigSites) if(Site.Id==DigTarget && Site.Stage==Stage) {
        for(int32 I=Site.First;I<Site.End;++I) if(Sockets[I].Dug>0) {
            Fits &= VisibleSockets.Contains(Sockets[I]);
            if(Sockets[I].Filled) ++SiteFilled;
            else ++SiteOpen;
        }
    }
    Fits &= SiteOpen>0 && (Stage==1 ? SiteFilled>0 : SiteFilled==0);
    double Error=0;
    int32 LooseTips=0, BuriedEdges=0;
    for(int32 I=0;Fits && I<Count;++I) {
        const auto& H=VisibleSockets[I];
        const auto& P=Mesh->ProcVertexBuffer[FirstVertex(I,DetailedSockets)].Position;
        const double Z=DisplayedGround(H.XY.X*.01,H.XY.Y*.01)*100+.55;
        Error=FMath::Max(Error,FVector::Distance(P,FVector(H.XY.X,H.XY.Y,Z)));
        Fits=H.Dug>0 && H.Dug<=1 && Error<.01 && H.Filled==Feet.Contains(H.XY);
        // Measure the uploaded fragments against the same displayed ground.
        const int32 First=I*SocketVertices+1+LipSides*Rings;
        for(int32 J=0;I<DetailedSockets && J<ClodCount;++J) {
            const int32 Tip=First+J*(ClodSides+1);
            for(int32 K=0;K<=ClodSides;++K) {
                const FVector Q=Mesh->ProcVertexBuffer[Tip+K].Position;
                const double Rise=Q.Z-DisplayedGround(Q.X*.01,Q.Y*.01)*100.;
                if(K) BuriedEdges+=Rise<0;
                else LooseTips+=Rise>.15;
            }
        }
        if(H.Filled) ++Closed;
        else { ++Open; Partial+=H.Dug<1; }
    }
    Fits &= LooseTips>0 && BuriedEdges==DetailedSockets*ClodCount*ClodSides;
    UE_LOG(LogTemp,Display,TEXT("TCE_DIG_SPOIL tips=%d buried=%d triangles=%d detailed=%d coarse=%d"),
        LooseTips,BuriedEdges,Mesh?Mesh->ProcIndexBuffer.Num()/3:0,DetailedSockets,Count-DetailedSockets);
    UE_LOG(LogTemp,Display,TEXT("TCE_DIG_%s stage=%d open=%d filled=%d partial=%d error_cm=%.4f target_open=%d target_filled=%d"),
        Fits?TEXT("OK"):TEXT("FAILED"),Stage,Open,Closed,Partial,Error,SiteOpen,SiteFilled);
}

void AObserverScene::FitFoundationSoil() {
    constexpr int32 Limit=320;
    const FVector2D Here(Focus);
    const float Damp=FMath::RoundToFloat(FMath::Clamp(SoilSaturation,0.f,1.f)*12)/12;
    const bool Near=Zoom<3600;
    if(!Near) {
        if(VisibleSockets.Num()) {
            VisibleSockets.Reset();
            FoundationSoil->ClearAllMeshSections();
        }
        DigDirty=true;
        return;
    }
    const bool Refit=DigTerrainDirty || Damp!=DigWet || SnowLine!=DigSnow;
    if(!DigDirty && !Refit && FVector2D::DistSquared(Here,DigFocus)<400.*400.) return;
    DigDirty=DigTerrainDirty=false;
    DigWet=Damp; DigSnow=SnowLine;
    if(FVector2D::DistSquared(Here,DigFocus)>=400.*400. || VisibleSockets.IsEmpty()) DigFocus=Here;
    TArray<const FDigSite*> Nearby;
    for(const auto& Site:DigSites)
        if(FVector2D::DistSquared(Site.Centre,DigFocus)<FMath::Square(4600.)) Nearby.Add(&Site);
    Nearby.StableSort([this](const FDigSite& A,const FDigSite& B) {
        return FVector2D::DistSquared(A.Centre,DigFocus)<FVector2D::DistSquared(B.Centre,DigFocus);
    });
    TArray<FPostSocket> Next;
    Next.Reserve(Limit);
    int32 Detailed=0;
    for(const auto* Site:Nearby) {
        for(int32 I=Site->First;I<Site->End && Next.Num()<Limit;++I)
            if(Sockets[I].Dug>0) Next.Add(Sockets[I]);
        // Preserve a whole close site, even when a worker is at its far edge.
        if(!Detailed || FVector2D::DistSquared(Site->Centre,DigFocus)<FMath::Square(1350.))
            Detailed=Next.Num();
        if(Next.Num()==Limit) break;
    }
    if(!Refit && Detailed==DetailedSockets && Next==VisibleSockets) return;
    DetailedSockets=Detailed;
    CrowdPoseValid=false;
    VisibleSockets=MoveTemp(Next);
    if(VisibleSockets.IsEmpty()) { FoundationSoil->ClearAllMeshSections(); return; }

    const double Started=FPlatformTime::Seconds();
    TArray<FVector> V,N;
    TArray<int32> Faces;
    TArray<FColor> Colours;
    const int32 Vertices=FirstVertex(VisibleSockets.Num(),Detailed);
    V.Reserve(Vertices); N.Reserve(Vertices); Colours.Reserve(Vertices);
    Faces.Reserve(FirstIndex(VisibleSockets.Num(),Detailed));
    int32 Installed=0,Partial=0;
    for(int32 I=0;I<VisibleSockets.Num();++I) {
        const auto& Hole=VisibleSockets[I];
        const bool Full=I<Detailed;
        Installed+=Hole.Filled;
        Partial+=Hole.Dug<1;
        const FVector2D XY(Hole.XY.X,Hole.XY.Y);
        const double Radius=.25*(Hole.Width+Hole.Length);
        const double SoilHeight=FMath::Min(.56*Radius,.12*Hole.Depth)*Hole.Dug;
        const double Span=Radius*FMath::Sqrt(Hole.Dug);
        // Loose material slumps when wet and packs down once a post stands.
        const double Loose=(Hole.Filled?.31:1.)*(1.-.28*Damp);
        const uint32 Seed=uint32(Hole.XY.X)*1664525u+uint32(Hole.XY.Y)*1013904223u;
        // Keep clods fixed through work, terrain refreshes and camera changes.
        FRandomStream Clods(int32(Seed & 0x7fffffff));
        const double Offset=Clods.FRand()*UE_TWO_PI;
        const double Pile=Clods.FRandRange(.72f,1.21f);
        auto Vertex=[&](FVector2D P,double Rise,float Shade) {
            const double GroundZ=DisplayedGround(P.X*.01,P.Y*.01)*100;
            V.Add(FVector(P,GroundZ+.55+Rise));
            N.Add(FVector::ZeroVector);
            const float Snow=FMath::SmoothStep(-25.f,25.f,float(GroundZ-SnowLine));
            const FLinearColor Soil=FLinearColor(.235f,.128f,.067f)*Shade*(1.f-.43f*Damp);
            Colours.Add(FMath::Lerp(Soil,FLinearColor(.55f,.61f,.72f),Snow).ToFColor(false));
        };
        const int32 Centre=V.Num();
        Vertex(XY,0,Hole.Filled?.51f:.054f);
        // A dark mouth and a broken lip read as depth without cutting terrain.
        // Leave loose earth mostly on one side, then pack it around the post.
        for(int32 J=0;J<LipSides;++J) {
            const double A=UE_TWO_PI*(J+Clods.FRandRange(-.2f,.2f))/LipSides;
            const FVector2D Ray(FMath::Cos(A),FMath::Sin(A));
            const double Lump=Clods.FRand();
            const double Bank=FMath::Square(.5+.5*FMath::Cos(A-Offset));
            const double Edge=Span*(.86+.28*Clods.FRand());
            const double Crest=SoilHeight*(.35+.95*Lump)*(.13+Bank)*Pile*Loose;
            const double Toe=1.66+Bank*.93+.61*Clods.FRand();
            // Consume the same random stream for both levels and retain
            // alternate rays of the detailed mesh, including their crests.
            const float Flank=.36f+.52f*Clods.FRand();
            if(!Full && J%2) continue;
            Vertex(XY+Ray*Edge*.83,0,Hole.Filled?.60f:.12f);
            if(Full) Vertex(XY+Ray*Edge,Crest*.36,Hole.Filled?.68f:.33f);
            Vertex(XY+Ray*Edge*(1.12+Bank*.31),Crest,.61f+.54f*Lump);
            if(Full) Vertex(XY+Ray*Edge*(Toe*.87),Crest*.24,Flank);
            Vertex(XY+Ray*Edge*Toe,-.74,.33f+.27f*Lump);
        }
        auto Face=[&](int32 A,int32 B,int32 C) {
            Faces.Append({A,B,C});
            const FVector Normal=FVector::CrossProduct(V[C]-V[A],V[B]-V[A]);
            N[A]+=Normal; N[B]+=Normal; N[C]+=Normal;
        };
        const int32 Sides=Full?LipSides:CoarseSides,Stride=Full?Rings:CoarseRings;
        for(int32 J=0;J<Sides;++J) {
            const int32 A=Centre+1+Stride*J,B=Centre+1+Stride*((J+1)%Sides);
            Face(Centre,B,A);
            for(int32 K=0;K<Stride-1;++K) {
                Face(A+K,B+K,B+K+1);
                Face(A+K,B+K+1,A+K+1);
            }
        }
        if(!Full) continue;
        // Fragments beyond the apron. Keep the footprint stable across
        // wetting and backfill. Only their relief changes at a fixed dug fraction.
        for(int32 J=0;J<ClodCount;++J) {
            const double A=Offset+Clods.FRandRange(-1.54f,1.54f);
            const FVector2D Along(FMath::Cos(A),FMath::Sin(A)),Across(-Along.Y,Along.X);
            const FVector2D P=XY+Along*Span*Clods.FRandRange(2.44f,3.79f);
            const double R=Span*Clods.FRandRange(.10f,.29f);
            const int32 Tip=V.Num();
            const float Tint=Clods.FRandRange(.47f,1.02f);
            Vertex(P,FMath::Min(R,SoilHeight)*Loose-.40,Tint);
            for(int32 K=0;K<ClodSides;++K) {
                const double B=UE_TWO_PI*(K+Clods.FRandRange(-.2f,.2f))/ClodSides;
                Vertex(P+(Along*FMath::Cos(B)+Across*(1.5*FMath::Sin(B)))*R,-.71,Tint*.54f);
            }
            for(int32 K=0;K<ClodSides;++K) Face(Tip,Tip+1+(K+1)%ClodSides,Tip+1+K);
        }
    }
    for(auto& Normal:N) Normal=Normal.GetSafeNormal(UE_SMALL_NUMBER,FVector::UpVector);
    FoundationSoil->CreateMeshSection(0,V,Faces,N,TArray<FVector2D>(),Colours,TArray<FProcMeshTangent>(),false);
    UE_LOG(LogTemp,Display,TEXT("TCE_DIG_MESH open=%d filled=%d partial=%d triangles=%d ms=%.3f"),
        VisibleSockets.Num()-Installed,Installed,Partial,Faces.Num()/3,(FPlatformTime::Seconds()-Started)*1000.);
}
