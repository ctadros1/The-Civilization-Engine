#pragma once

#include "CoreMinimal.h"

// Adult centimetres in the palm frame. The closed middle ring is
// the widest section between the two ties on the exported sheaf.
// Its 12 sides are a conservative fit away from the centreline.
namespace SheafGrip {
inline double Clearance(int32 Finger,double Bend,double Width) {
    constexpr double Lengths[]={10.4,11.2,10.6,8.8};
    const double Spread=Finger==0 || Finger==3?.81:.27;
    const double Root=(.44+.18*Spread)*Bend;
    double Gap=MAX_dbl;
    for(int32 Pad=0;Pad<2;++Pad) {
        const double X=Pad?1.8:1.9,Z=Lengths[Finger]-(Pad?0.:.5);
        const double Tip=(.60+.24*Spread)*Bend*FMath::SmoothStep(7.,8.6,Z);
        // The two outer pad stations are beyond the base joint ramp.
        const double U=.5+FMath::Cos(Tip)*(X-.5)+FMath::Sin(Tip)*(Z-7.);
        const double V=7.+FMath::Cos(Tip)*(Z-7.)-FMath::Sin(Tip)*(X-.5);
        const double Along=4.2+FMath::Cos(Root)*(V-4.2)-FMath::Sin(Root)*(U-.1);
        const double Across=Width*.5+2.-(.1+FMath::Cos(Root)*(U-.1)+FMath::Sin(Root)*(V-4.2));
        // Signed distances to the three supporting lines in this quadrant.
        double Outside=-MAX_dbl;
        for(double Degrees:{15.,45.,75.}) {
            const double Angle=FMath::DegreesToRadians(Degrees);
            const double A=FMath::Sin(Angle)/(.467*.79), B=FMath::Cos(Angle)/.50;
            Outside=FMath::Max(Outside,(A*Along+B*Across-.965925826289*Width)/FMath::Sqrt(A*A+B*B));
        }
        Gap=FMath::Min(Gap,Outside);
    }
    return Gap;
}

// Sample only the supported span of FResidentLoad. The two hands
// share the symmetric fit. A tight load may need the full curl.
inline FVector4f Fit(double Width) {
    struct FTable {
        FVector4f Values[59];
        FTable() {
            for(int32 I=0;I<59;++I) for(int32 J=0;J<4;++J) {
                double Low=0.,High=1.;
                for(int32 Step=0;Step<10;++Step) {
                    const double Test=.5*(Low+High);
                    if(Clearance(J,Test,13.+.5*I)>.16) Low=Test;
                    else High=Test;
                }
                Values[I][J]=float(Low);
            }
        }
    };
    static const FTable Table;
    const double Row=FMath::Clamp((Width-13.)*2.,0.,58.);
    const int32 I=FMath::Min(int32(Row),57);
    return FMath::Lerp(Table.Values[I],Table.Values[I+1],float(Row-I));
}
}
