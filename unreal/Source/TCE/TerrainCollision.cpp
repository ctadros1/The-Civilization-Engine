#include "ObserverMode.h"
#include "Engine/World.h"

bool AObserverScene::TerrainCollisionReady() const {
    if(!Heights.Num()) return false;
    const float X=(FMath::Clamp(FMath::FloorToFloat(Focus.X/(Cell*100)),0.f,float(Width-1))+.5f)*Cell*100;
    const float Y=(FMath::Clamp(FMath::FloorToFloat(Focus.Y/(Cell*100)),0.f,float(Height-1))+.5f)*Cell*100;
    const float Expected=Ground(X/100,Y/100)*100;
    FHitResult Hit;
    if(!GetWorld()->LineTraceSingleByChannel(Hit,FVector(X,Y,Expected+10000),FVector(X,Y,Expected-10000),ECC_Visibility)) return false;
    return Hit.GetComponent() && Hit.GetComponent()->ComponentHasTag(TEXT("TCE_Terrain")) && FMath::Abs(Hit.ImpactPoint.Z-Expected)<2;
}
