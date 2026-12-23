#pragma once
#include "CoreMinimal.h"

// A presentation order within the kernel's aggregate frame stage. Completed parts,
// stage progress, material consumption and structural condition remain authoritative.
struct FFrameConstructionMember {
    uint32 Id;
    int32 Kind;
    double BaseCm;
    int32 SourceOrdinal=0;
};

inline double FrameMemberBaseCm(int32 Kind,double Z,double SizeX,double SizeZ,double TiltDegrees) {
    // Posts are upright in BuildingAssembler; other members use the supplied pitch.
    const double Angle=FMath::DegreesToRadians((Kind==1 || Kind==15)?0.:TiltDegrees);
    return Z-.5*(FMath::Abs(FMath::Sin(Angle))*SizeX+FMath::Abs(FMath::Cos(Angle))*SizeZ);
}

inline void OrderFrameMembers(TArray<FFrameConstructionMember>& Members) {
    Members.Sort([](const FFrameConstructionMember& A,const FFrameConstructionMember& B) {
        // ADR-0009 frame ids encode level in the high byte; level 3 is the roof.
        // Hut rafters have older ids, so their structural role also identifies them.
        const auto Roof=[](const FFrameConstructionMember& M) {
            return M.Kind==2 || M.Kind==12 || M.Kind==21 || M.Kind==22 ||
                ((M.Id>>24)==3 && M.Kind!=1 && M.Kind!=15);
        };
        const bool ARoof=Roof(A),BRoof=Roof(B);
        if(ARoof!=BRoof) return ARoof<BRoof;
        const auto RoofSupport=[](int32 Kind) {
            switch(Kind) {case 8:case 9:case 23:return 0;case 21:return 1;
                case 22:return 2;case 2:return 3;case 12:return 4;default:return 5;}
        };
        // A simple roof has no king-post support: its long ridge must not appear
        // suspended beyond the installed rafter pairs. Trusses support purlins first.
        if(ARoof && RoofSupport(A.Kind)!=RoofSupport(B.Kind)) return RoofSupport(A.Kind)<RoofSupport(B.Kind);
        // Continuous posts start at the ground, even when their tops reach above
        // intermediate floors. Storeyed posts follow the frame beneath their base.
        if(A.BaseCm!=B.BaseCm) return A.BaseCm<B.BaseCm;
        const auto Support=[](int32 Kind) {return (Kind==1 || Kind==15)?0:((Kind==8 || Kind==9 || Kind==23)?1:2);};
        if(Support(A.Kind)!=Support(B.Kind)) return Support(A.Kind)<Support(B.Kind);
        return A.Id<B.Id;
    });
}
