#pragma once
#include "CoreMinimal.h"

// Match civ-land's bed_height: raster values live at cell centres; outer half
// cells retain the nearest sample. Coordinates and returned elevation are metres.
inline float SampleTerrainHeight(const TArray<float>& Heights,int32 Width,int32 Height,float Cell,float X,float Y) {
    if(Width<2 || Height<2 || Cell<=0 || Heights.Num()!=Width*Height) return 0;
    const float GX=FMath::Clamp(X/Cell-.5f,0.f,float(Width-1));
    const float GY=FMath::Clamp(Y/Cell-.5f,0.f,float(Height-1));
    const int32 IX=FMath::Min(int32(GX),Width-2),IY=FMath::Min(int32(GY),Height-2);
    return FMath::Lerp(FMath::Lerp(Heights[IY*Width+IX],Heights[IY*Width+IX+1],GX-IX),FMath::Lerp(Heights[(IY+1)*Width+IX],Heights[(IY+1)*Width+IX+1],GX-IX),GY-IY);
}
