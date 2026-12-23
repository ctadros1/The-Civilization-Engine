#pragma once
#include "CoreMinimal.h"

// The 33 exposed corners of the first ring in art/vernacular/build_kit.py.
// FBX import mirrors Y. Fit to the actual chords, including the uneven reed
// ends, without retaining a CPU copy of the full cooked roof mesh.
namespace ThatchEave {
constexpr int32 Segments=32;
constexpr double Step=UE_DOUBLE_PI/(8.*Segments);
constexpr double StanceCm=36.;
constexpr double LowestReachCm=69.;

// The return ring at (.485,-.52) in build_kit.py sits below the
// visible outer edge. Allow for the maximum .008 bundle drift.
inline double SoffitZ(const FTransform& Cover) {
    return Cover.GetLocation().Z-52.8*Cover.GetScale3D().Z;
}

// Keep the elbows bent when the ground limits how far the platform
// can sit below the roof. Beyond a 30 cm squat leave the worker off it.
inline double HipDrop(double Reach) {
    return FMath::Clamp(99.-Reach,0.,30.);
}

inline FVector Corner(int32 Index,const FVector& Scale) {
    const double Q=(Index%Segments)*(2.*UE_DOUBLE_PI/Segments);
    const double Bundle=.005*FMath::Sin(Q)+.003*FMath::Sin(3.*Q);
    const double Tips=FMath::Sin(4.*Q)*(.0028*FMath::Sin(7.*Q)+.0022*FMath::Cos(9.*Q)+.0018*FMath::Sin(2.*Q));
    const double Drift=FMath::Clamp(Bundle+Tips,-.008,.008);
    const double R=50.*(1.-Drift);
    return FVector(R*FMath::Cos(Index*Step),-R*FMath::Sin(Index*Step),-50.+100.*Drift)*Scale;
}

inline FVector AtArc(double Cm,const FVector& Scale) {
    // A complete skin continues through the negative-angle side of the seam.
    // Evaluate those actual chords too. Mirroring the drift raises the wrong bundles.
    const double T=FMath::Clamp(Cm/(50.*Scale.X*Step),-double(Segments),double(Segments));
    const int32 I=FMath::Min(Segments-1,FMath::FloorToInt(T));
    return FMath::Lerp(Corner(I,Scale),Corner(I+1,Scale),T-I);
}
}
