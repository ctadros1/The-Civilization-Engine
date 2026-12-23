// Close detail for the hearth already present in an open, earth-floored home.
#include "ObserverMode.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "ProceduralMeshComponent.h"

namespace {
struct FHearthMesh {
    TArray<FVector> Points,Normals;
    TArray<FColor> Colours;
    TArray<int32> Indices;

    void Face(FVector A,FVector B,FVector C,FVector Out,FLinearColor Tone) {
        FVector N=FVector::CrossProduct(C-A,B-A).GetSafeNormal();
        if(N.IsNearlyZero()) return;
        if((N|Out)<0.) { Swap(B,C); N=-N; }
        for(const auto& V:{A,B,C}) {
            Indices.Add(Points.Add(V));
            Normals.Add(N);
            Colours.Add(Tone.ToFColor(false));
        }
    }
};
}

void AObserverScene::RestoreHearth() {
    if(FittedHearth==INDEX_NONE) return;
    const bool Updated=Hearths->UpdateInstanceTransform(FittedHearth,HearthProxy,false,true,true);
    InteriorHearth->ClearAllMeshSections();
    if(ProbeHearth) {
        FTransform Actual;
        const bool Exact=Updated && Hearths->GetInstanceTransform(FittedHearth,Actual) &&
            Actual.ToMatrixWithScale().Equals(HearthProxy.ToMatrixWithScale(),.05);
        UE_LOG(LogTemp,Display,TEXT("TCE_HEARTH_RESTORE_%s slot=%d"),Exact?TEXT("OK"):TEXT("FAILED"),FittedHearth);
    }
    FittedHearth=INDEX_NONE;
}

void AObserverScene::FitHearth(uint64 Building) {
    const auto* Item=HearthPresentations.FindByPredicate([Building](const FHearthPresentation& H) {
        return H.Building==Building && H.Grounded;
    });
    if(!Item || !InteriorHearth->GetMaterial(0) ||
        !Hearths->GetInstanceTransform(Item->Slot,HearthProxy)) return;
    const FVector Centre=HearthProxy.GetLocation();
    const FVector Size=HearthProxy.GetScale3D()*100.;
    const double Radius=.5*FMath::Min(Size.X,Size.Y);
    if(Radius<10. || Size.Z<2.) return;

    // The origin is the grammar's hearth, not a new prop slot. Drape a shallow
    // bed over the same face samples as the cutaway. Low skirts bury the seams.
    auto At=[&](double Angle,double R,double Height) {
        const double X=Centre.X+R*FMath::Cos(Angle), Y=Centre.Y+R*FMath::Sin(Angle);
        return FVector(X,Y,DisplayedGround(X*.01,Y*.01)*100.+FieldLiftCm+Height);
    };
    const FVector Up=FVector::UpVector;
    FRandomStream Stream(int32(Building^(Building>>32)));
    const int32 Count=FMath::Clamp(FMath::RoundToInt(2.*PI*Radius/21.),8,24);
    const double Arc=2.*PI/Count;
    const double Start=Stream.FRand()*Arc;
    const double BedHeight=FMath::Min(2.,Size.Z*.2);
    const FVector Base=At(0.,0.,BedHeight);
    FHearthMesh Mesh;
    double MinClear=MAX_dbl,MaxClear=0.;
    for(int32 I=0;I<Count;++I) {
        const double A=Start+I*Arc;
        const FVector Radial(FMath::Cos(A),FMath::Sin(A),0);
        const double H=Size.Z*Stream.FRandRange(.79f,1.f)*(1.-.25*Item->Loss);
        const double Outer=Radius*Stream.FRandRange(.90f,1.f);
        const double Inner=Radius*Stream.FRandRange(.54f,.63f);
        const FLinearColor Stone=FLinearColor(.21f,.178f,.143f)*Stream.FRandRange(.52f,1.15f)*(1.f-.4f*Item->Loss);
        // A chipped octagonal stone with a wider base and a bevelled crown.
        FVector Foot[8],Edge[8],Top[8];
        const FVector Hub=At(A,(Outer+Inner)*.5,H);
        for(int32 J=0;J<8;++J) {
            const double T=PI*(J+.5)/4.;
            const double R=FMath::Lerp(Inner,Outer,.5+.54*FMath::Cos(T));
            const double Turn=Arc*.52*FMath::Sin(T);
            Foot[J]=At(A+Turn,R,-1.);
            Edge[J]=At(A+Turn*.96,R,H*Stream.FRandRange(.54f,.73f));
            Top[J]=At(A+Turn*.77,FMath::Lerp(R,(Outer+Inner)*.5,.22),H*Stream.FRandRange(.86f,1.f));
            const double Clearance=Top[J].Z-DisplayedGround(Top[J].X*.01,Top[J].Y*.01)*100.-FieldLiftCm;
            MinClear=FMath::Min(MinClear,Clearance);
            MaxClear=FMath::Max(MaxClear,Clearance);
        }
        for(int32 J=0;J<8;++J) {
            const int32 K=(J+1)%8;
            FVector Out=Foot[J]+Foot[K]-2.*Hub;
            Out.Z=0.;
            const FLinearColor Side=Stone*((Out|Radial)<0.?.34f:.72f);
            Mesh.Face(Foot[J],Foot[K],Edge[J],Out,Side);
            Mesh.Face(Edge[J],Foot[K],Edge[K],Out,Side);
            Mesh.Face(Edge[J],Edge[K],Top[J],Up,Stone*.89f);
            Mesh.Face(Top[J],Edge[K],Top[K],Up,Stone*.89f);
            Mesh.Face(Top[J],Top[K],Hub,Up,Stone);
        }
    }
    for(int32 I=0;I<Count*3;++I) {
        const double A=Start+I*Arc/3., B=A+Arc/3.;
        const FVector L=At(A,Radius*.75,BedHeight), R=At(B,Radius*.75,BedHeight);
        const FLinearColor Ash(.038f,.029f,.023f);
        Mesh.Face(Base,L,R,Up,Ash);
        const FVector Out=(L+R)-2.*Base;
        const FVector P=At(A,Radius*.86,-1.), Q=At(B,Radius*.86,-1.);
        Mesh.Face(L,R,P,Out,Ash);
        Mesh.Face(P,Q,R,Out,Ash);
    }

    // Keep the dark, heat-stained fragments in the bed. Only their broken
    // seams emit light, under the same night and household fuel test.
    FHearthMesh Glow;
    for(int32 I=0;I<29;++I) {
        const double A=Start+I*2.399963;
        const double R=Radius*.42*FMath::Sqrt(I/29.);
        const double W=Radius*Stream.FRandRange(.041f,.099f);
        const FVector Axis(FMath::Cos(A),FMath::Sin(A),0.);
        const FVector Side(-Axis.Y,Axis.X,0.);
        const FVector Root=At(A,R,BedHeight);
        const FVector Ridge=Root+Up*(W*.48);
        const auto Tone=FLinearColor(.072f,.056f,.042f)*Stream.FRandRange(.32f,1.2f);
        FVector Ring[6];
        for(int32 J=0;J<6;++J) {
            const double T=J*PI/3.;
            Ring[J]=Root+(Axis*(.64*FMath::Cos(T))+Side*FMath::Sin(T))*W-Up*.25;
        }
        for(int32 J=0;J<6;++J) {
            const FVector P=Ring[J], Q=Ring[(J+1)%6];
            Mesh.Face(P,Q,Ridge,Up,Tone);
            if(J==I%6 || J==(I+2)%6) {
                const FVector E=Up*.11;
                Glow.Face(FMath::Lerp(P,Ridge,.17)+E,FMath::Lerp(Q,Ridge,.17)+E,
                          FMath::Lerp(P,Ridge,.84)+E,Up,FLinearColor::White);
            }
        }
    }
    FTransform Hidden=HearthProxy;
    Hidden.SetScale3D(FVector::ZeroVector);
    if(!Hearths->UpdateInstanceTransform(Item->Slot,Hidden,false,true,true)) return;
    FittedHearth=Item->Slot;
    BedCentre=Base+Up*2.;
    InteriorHearth->CreateMeshSection(0,Mesh.Points,Mesh.Indices,Mesh.Normals,TArray<FVector2D>(),
        Mesh.Colours,TArray<FProcMeshTangent>(),false);
    InteriorHearth->CreateMeshSection(1,Glow.Points,Glow.Indices,Glow.Normals,TArray<FVector2D>(),
        Glow.Colours,TArray<FProcMeshTangent>(),false);
    InteriorHearth->SetMeshSectionVisible(1,false);
    if(ProbeHearth) {
        FTransform Actual;
        const auto* Section=InteriorHearth->GetProcMeshSection(0);
        const bool Fits=Section && Section->ProcIndexBuffer.Num()==(Count*49+29*6)*3 &&
            Hearths->GetInstanceTransform(Item->Slot,Actual) && Actual.GetScale3D().IsNearlyZero() &&
            MinClear>.45*Size.Z && MaxClear<=Size.Z+.01;
        UE_LOG(LogTemp,Display,TEXT("TCE_HEARTH_FIT_%s building=%llu stones=%d radius_cm=%.1f height_cm=%.1f min_cm=%.2f max_cm=%.2f triangles=%d"),
            Fits?TEXT("OK"):TEXT("FAILED"),Building,Count,Radius,Size.Z,MinClear,MaxClear,Mesh.Indices.Num()/3);
    }
}
