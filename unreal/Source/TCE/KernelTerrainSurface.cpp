#include "KernelTerrainSurface.h"
#include "TerrainSampling.h"
#include "Data/PCGPointData.h"
#include "PCGPoint.h"

void UKernelTerrainSurface::Initialize(const TArray<float>& InHeights,int32 InWidth,int32 InHeight,float InCell) {
    Heights=InHeights; Width=InWidth; Height=InHeight; Cell=InCell;
    Transform=FTransform::Identity;
    float Low=TNumericLimits<float>::Max(), High=TNumericLimits<float>::Lowest();
    for(float Value:Heights) { Low=FMath::Min(Low,Value); High=FMath::Max(High,Value); }
    LocalBounds=FBox(FVector(0,0,Low*100),FVector(Width*Cell*100,Height*Cell*100,High*100));
}
float UKernelTerrainSurface::Elevation(float XMetres,float YMetres) const {
    return SampleTerrainHeight(Heights,Width,Height,Cell,XMetres,YMetres);
}
bool UKernelTerrainSurface::ProjectPoint(const FTransform& InTransform,const FBox&,const FPCGProjectionParams&,FPCGPoint& OutPoint,UPCGMetadata*) const {
    FVector Position=InTransform.GetLocation();
    if(Position.X<0 || Position.Y<0 || Position.X>LocalBounds.Max.X || Position.Y>LocalBounds.Max.Y) return false;
    Position.Z=Elevation(Position.X/100,Position.Y/100)*100;
    OutPoint=FPCGPoint(FTransform(InTransform.GetRotation(),Position,InTransform.GetScale3D()),1,0);
    return true;
}
bool UKernelTerrainSurface::SamplePoint(const FTransform& InTransform,const FBox& Bounds,FPCGPoint& OutPoint,UPCGMetadata* OutMetadata) const {
    FPCGProjectionParams Params;
    if(!ProjectPoint(InTransform,Bounds,Params,OutPoint,OutMetadata)) return false;
    return Bounds.TransformBy(InTransform).IsInsideOrOn(OutPoint.Transform.GetLocation());
}
UPCGSpatialData* UKernelTerrainSurface::CopyInternal(FPCGContext*) const {
    auto* Copy=NewObject<UKernelTerrainSurface>(); Copy->Initialize(Heights,Width,Height,Cell); return Copy;
}
const UPCGPointData* UKernelTerrainSurface::CreatePointData(FPCGContext*) const {
    // The surface is sampled by PCG's bounded Surface Sampler; do not expand the whole world.
    return NewObject<UPCGPointData>();
}
