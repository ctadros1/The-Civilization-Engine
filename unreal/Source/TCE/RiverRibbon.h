#pragma once
#include "CoreMinimal.h"

struct FRiverSection {
    FVector2D Centre;
    FVector2D HalfSpan;
};

// The supplied centreline runs downstream. Keep the kernel's speed in metres per
// second; signed float UVs carry this vector without color compression or normalization.
inline TArray<FVector2D> RiverCurrentVectors(const TArray<FRiverSection>& Sections,float Speed) {
    TArray<FVector2D> Flow;
    Flow.Init(FVector2D::ZeroVector,Sections.Num());
    if(Sections.Num()<2 || !FMath::IsFinite(Speed) || Speed<=0) return Flow;
    for(int32 I=0;I<Sections.Num();++I) {
        const FVector2D Before=Sections[FMath::Max(0,I-1)].Centre;
        const FVector2D After=Sections[FMath::Min(Sections.Num()-1,I+1)].Centre;
        FVector2D Direction=(After-Before).GetSafeNormal();
        if(Direction.IsNearlyZero()) Direction=(After-Sections[I].Centre).GetSafeNormal();
        Flow[I]=Direction*Speed;
    }
    return Flow;
}

// Subdivide the supplied bank geometry without changing its footprint.
inline TArray<FRiverSection> ResampleRiverSections(const TArray<FRiverSection>& Input,double Spacing=2.) {
    TArray<FRiverSection> Sections;
    if(Input.Num()<2 || !FMath::IsFinite(Spacing) || Spacing<=0) return Sections;
    for(const auto& S:Input) if(!FMath::IsFinite(S.Centre.X) || !FMath::IsFinite(S.Centre.Y) || !FMath::IsFinite(S.HalfSpan.X) || !FMath::IsFinite(S.HalfSpan.Y)) return {};
    Sections.Add(Input[0]);
    for(int32 I=1;I<Input.Num();++I) {
        const int32 Steps=FMath::Max(1,FMath::CeilToInt((Input[I].Centre-Input[I-1].Centre).Size()/Spacing));
        for(int32 J=1;J<=Steps;++J) {
            const double T=double(J)/Steps;
            Sections.Add({FMath::Lerp(Input[I-1].Centre,Input[I].Centre,T),FMath::Lerp(Input[I-1].HalfSpan,Input[I].HalfSpan,T)});
        }
    }
    return Sections;
}

inline TArray<FRiverSection> SuppliedRiverSections(const TArray<FVector2D>& Points,const TArray<FVector2D>& Offsets) {
    TArray<FRiverSection> Sections;
    if(Points.Num()!=Offsets.Num()) return Sections;
    Sections.Reserve(Points.Num());
    for(int32 I=0;I<Points.Num();++I) Sections.Add({Points[I],Offsets[I]});
    return ResampleRiverSections(Sections);
}

// Shared cross-sections close bank gaps at bends without moving the kernel's
// centreline. Limit miter length at near-reversals; this is surface geometry,
// not a change to discharge, channel width or the simulated wet footprint.
inline TArray<FRiverSection> RiverSections(const TArray<FVector2D>& Input,double Width,double Spacing=2.) {
    TArray<FRiverSection> Sections;
    if(!FMath::IsFinite(Width) || Width<=0 || !FMath::IsFinite(Spacing) || Spacing<=0) return Sections;
    TArray<FVector2D> Points;
    for(const FVector2D& P:Input) {
        if(!FMath::IsFinite(P.X) || !FMath::IsFinite(P.Y)) return {};
        if(Points.IsEmpty() || !Points.Last().Equals(P,.0001)) Points.Add(P);
    }
    if(Points.Num()<2) return Sections;
    const double Half=Width*.5;
    TArray<FVector2D> Spans;
    for(int32 I=0;I<Points.Num();++I) {
        const FVector2D Before=(Points[I]-Points[FMath::Max(0,I-1)]).GetSafeNormal();
        const FVector2D After=(Points[FMath::Min(I+1,Points.Num()-1)]-Points[I]).GetSafeNormal();
        const FVector2D InSide(-Before.Y,Before.X),OutSide(-After.Y,After.X);
        if(I==0) Spans.Add(OutSide*Half);
        else if(I==Points.Num()-1) Spans.Add(InSide*Half);
        else {
            FVector2D Miter=(InSide+OutSide).GetSafeNormal();
            if(Miter.IsNearlyZero()) Miter=OutSide;
            Spans.Add(Miter*(Half/FMath::Max(.5,FVector2D::DotProduct(Miter,OutSide))));
        }
    }
    for(int32 I=0;I<Points.Num();++I) Sections.Add({Points[I],Spans[I]});
    return ResampleRiverSections(Sections,Spacing);
}
