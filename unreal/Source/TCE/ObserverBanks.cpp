#include "ObserverMode.h"
#include "RiverRibbon.h"
#include "ProceduralMeshComponent.h"
#include "Engine/Texture2D.h"
#include "Materials/MaterialInstanceDynamic.h"

namespace {
// Half-metre texels. Keep the same world lattice when the camera moves.
constexpr double Step=.5;
constexpr uint8 Falloff=32;
constexpr int32 Tile=16;
// Allow 48 m of travel and the material's 52 m edge blend in aerial views.
int32 BankSide(double Radius) {
    return Radius>360.?2560:Radius>96.?1920:768;
}

// Only visit blocks within the falloff radius of a filled span. Multiple
// reaches can cross the same block and will share the same distance pass.
struct FBankGrid {
    TArrayView<uint8> Pixels;
    const int32 Side,Columns;
    TArray<uint8> Active;
    FBankGrid(int32 Size,TArrayView<uint8> Storage):Pixels(Storage),Side(Size),Columns(Size/Tile) {
        check(Size%Tile==0 && Pixels.Num()==Side*Side*2);
        FMemory::Memzero(Pixels.GetData(),Pixels.Num());
        Active.SetNumZeroed(Columns*Columns);
    }
    void Mark(int32 Y,int32 X0,int32 X1) {
        constexpr int32 Pad=255/Falloff;
        for(int32 J=FMath::Max(Y-Pad,0)/Tile;J<=FMath::Min(Y+Pad,Side-1)/Tile;++J)
            for(int32 I=FMath::Max(X0-Pad,0)/Tile;I<=FMath::Min(X1+Pad,Side-1)/Tile;++I)
                Active[J*Columns+I]=1;
    }
};

// Red follows every supplied reach, green only reaches with positive stage.
// Fill the actual two triangles of each water strip, including skewed mitres.
void Stamp(FBankGrid& Grid,FVector2D A,FVector2D B,FVector2D C,bool Wet) {
    const int32 Side=Grid.Side;
    if(FMath::Abs(FVector2D::CrossProduct(B-A,C-A))<1.e-8) return;
    const int32 First=FMath::Max(0,FMath::CeilToInt(FMath::Min3(A.Y,B.Y,C.Y)-.5));
    const int32 Last=FMath::Min(Side-1,FMath::FloorToInt(FMath::Max3(A.Y,B.Y,C.Y)-.5));
    for(int32 Y=First;Y<=Last;++Y) {
        const double Row=Y+.5;
        double Low=MAX_dbl,High=-MAX_dbl;
        auto Intersect=[&](FVector2D P,FVector2D Q) {
            if((P.Y>Row)==(Q.Y>Row)) return;
            const double X=P.X+(Q.X-P.X)*((Row-P.Y)/(Q.Y-P.Y));
            Low=FMath::Min(Low,X); High=FMath::Max(High,X);
        };
        Intersect(A,B); Intersect(B,C); Intersect(C,A);
        if(High<0 || Low>=Side) continue;
        const int32 End=FMath::Min(Side-1,FMath::FloorToInt(High-.5));
        const int32 Start=FMath::Max(0,FMath::CeilToInt(Low-.5));
        if(Start>End) continue;
        Grid.Mark(Y,Start,End);
        for(int32 X=Start;X<=End;++X) {
            const int32 I=2*(Y*Side+X);
            Grid.Pixels[I]=255;
            if(Wet) Grid.Pixels[I+1]=255;
        }
    }
}

// Distance to the union of channels, so no internal seams at confluences.
// Only the dry side of each bank needs a gradient. Saturate after four metres.
void Feather(FBankGrid& Grid) {
    const int32 Side=Grid.Side;
    uint8* Pixels=Grid.Pixels.GetData();
    for(int32 D:{1,-1}) {
        for(int32 Y=D>0?0:Side-1;Y>=0 && Y<Side;Y+=D) {
            for(int32 X=D>0?0:Side-1;X>=0 && X<Side;X+=D) {
                if(!Grid.Active[(Y/Tile)*Grid.Columns+X/Tile]) {X+=D*(Tile-1); continue;}
                const int32 I=2*(Y*Side+X);
                if(Pixels[I+1]==255) continue;
                auto Spread=[&](int32 J,int32 Cost) {
                    for(int32 K=0;K<2;++K) if(Pixels[J+K]>Pixels[I+K]+Cost)
                        Pixels[I+K]=uint8(Pixels[J+K]-Cost);
                };
                if(X-D>=0 && X-D<Side) Spread(I-D*2,Falloff);
                if(Y-D>=0 && Y-D<Side) {
                    const int32 Above=I-D*Side*2;
                    Spread(Above,Falloff);
                    if(X>0) Spread(Above-2,45);
                    if(X+1<Side) Spread(Above+2,45);
                }
            }
        }
    }
}
}

void AObserverScene::RefreshBankMask() {
    const FVector2D Centre=FVector2D(Focus)/100.;
    const int32 Side=BankSide(ChannelViewRadius());
    const double Extent=Step*Side;
    if(!BankDirty && (!BankMask || BankMask->GetSizeX()==Side) &&
        (Centre-BankOrigin-FVector2D(Extent*.5)).GetAbsMax()<48.) return;
    auto* Material=WeatherMaterials.FindRef(TEXT("Ground")).Get();
    if(!Material || !RiverbedMask) return;
    BankOrigin=FVector2D(FMath::GridSnap(Centre.X,Step),FMath::GridSnap(Centre.Y,Step))-FVector2D(Extent*.5);
    BankDirty=false;
    // Keep the original raster on legacy worlds without surveyed bank geometry.
    if(RiverReaches.IsEmpty() || RiverReaches.ContainsByPredicate([](const FWaterReach& River) {
        return River.Points.Num()>=2 && River.Points.Num()!=River.BankOffsets.Num();
    })) {
        UE_LOG(LogTemp,Display,TEXT("TCE_BANK_FALLBACK reaches=%d"),RiverReaches.Num());
        Material->SetScalarParameterValue(TEXT("BankReady"),0);
        BankMask=nullptr; return;
    }
    const double Start=FPlatformTime::Seconds();
    // Supplying bytes to CreateTransient would upload once with default
    // settings and again after configuring filtering and linear sampling.
    BankMask=UTexture2D::CreateTransient(Side,Side,PF_R8G8);
    if(!BankMask) {
        Material->SetScalarParameterValue(TEXT("BankReady"),0);
        UE_LOG(LogTemp,Error,TEXT("TCE_BANK_MASK_FAILED allocation"));
        return;
    }
    auto& Data=BankMask->GetPlatformData()->Mips[0].BulkData;
    check(Data.GetBulkDataSize()==Side*Side*2);
    auto* Pixels=static_cast<uint8*>(Data.Lock(LOCK_READ_WRITE));
    FBankGrid Grid(Side,MakeArrayView(Pixels,Side*Side*2));
    const FBox2D Window(BankOrigin,BankOrigin+FVector2D(Extent));
    int32 Reaches=0,Short=0;
    for(const auto& River:RiverReaches) {
        // A singleton has neither bank offsets nor a water triangle. It
        // must not disable the supplied geometry on every other channel.
        if(River.Points.Num()<2) {++Short; continue;}
        FBox2D Box(ForceInit);
        for(int32 I=0;I<River.Points.Num();++I) {
            Box+=River.Points[I]-River.BankOffsets[I];
            Box+=River.Points[I]+River.BankOffsets[I];
        }
        if(!Box.bIsValid || !Box.Intersect(Window)) continue;
        const auto Sections=SuppliedRiverSections(River.Points,River.BankOffsets);
        auto Edge=[&](int32 I,double Sign) {
            return (Sections[I].Centre+Sections[I].HalfSpan*Sign-BankOrigin)/Step;
        };
        for(int32 I=1;I<Sections.Num();++I) {
            const FVector2D A=Edge(I-1,-1.),B=Edge(I-1,1.),C=Edge(I,-1.),D=Edge(I,1.);
            Stamp(Grid,A,B,C,River.Stage>0);
            Stamp(Grid,C,B,D,River.Stage>0);
        }
        ++Reaches;
    }
    if(Reaches) Feather(Grid);
    Data.Unlock();
    BankMask->SRGB=false; BankMask->NeverStream=true;
    BankMask->Filter=TF_Bilinear; BankMask->AddressX=TA_Clamp; BankMask->AddressY=TA_Clamp;
    BankMask->UpdateResource();
    Material->SetTextureParameterValue(TEXT("BankMask"),BankMask);
    Material->SetVectorParameterValue(TEXT("BankRegion"),FLinearColor(BankOrigin.X*100.,BankOrigin.Y*100.,Extent*100.,0));
    Material->SetScalarParameterValue(TEXT("BankReady"),1);
    UE_LOG(LogTemp,Display,TEXT("TCE_BANK_BUILD reaches=%d ms=%.3f singletons=%d side=%d"),
        Reaches,(FPlatformTime::Seconds()-Start)*1000.,Short,Side);
}

// Ground samples are bilinear, but the visible bed consists of triangles.
// Keep each section level across its width and use the reported depth over
// the displayed centre. Blend beyond the current channel survey.
void AObserverScene::FitChannels() {
    const FVector2D Centre=FVector2D(Focus.X,Focus.Y)*.01;
    const double Radius=ChannelViewRadius();
    if(ChannelBatches.IsEmpty() || (!ChannelFitDirty && ChannelFitRadius==Radius &&
        (Centre-ChannelFocus).GetAbsMax()<32.)) return;
    const double Started=FPlatformTime::Seconds();
    const FVector2D Extent(Radius+96.,Radius+96.);
    const FBox2D Survey(Centre-Extent,Centre+Extent);
    TArray<FVector> Positions;
    int32 Local=0,Changed=0,Updated=0,Submitted=0;
    for(int32 Slot=0;Slot<ChannelBatches.Num();++Slot) {
        auto& Batch=ChannelBatches[Slot];
        // A previously fitted reach still needs its original level restored
        // on leaving the survey, even after a camera jump.
        if(Batch.Samples.IsEmpty() || (!Batch.Fitted && !Batch.Centres.Intersect(Survey))) continue;
        const auto* Mesh=Water->GetProcMeshSection(Slot);
        if(!Mesh || !Mesh->ProcVertexBuffer.IsValidIndex(Batch.Samples.Last().Vertex+1)) return;
        const auto& Buffer=Mesh->ProcVertexBuffer;
        Positions.Reset();
        Batch.Fitted=false;
        for(const auto& Sample:Batch.Samples) {
            const int32 Index=Sample.Vertex;
            const FVector Mid=(Buffer[Index].Position+Buffer[Index+1].Position)*.5;
            const FVector2D P(Mid.X*.01,Mid.Y*.01);
            const double Distance=(P-Centre).GetAbsMax();
            double Z=Sample.LevelCm;
            // Keep 32 m of travel allowance and blend over the next 64 m.
            if(Distance<Radius+96.) {
                const double Weight=1.-FMath::SmoothStep(Radius+32.,Radius+96.,Distance);
                Z+=Weight*(DisplayedGround(P.X,P.Y)*100.+Sample.DepthCm-Z);
                Batch.Fitted=true;
                ++Local;
            }
            if(FMath::Abs(Z-Mid.Z)<.001) continue;
            if(Positions.IsEmpty()) {
                Positions.Reserve(Buffer.Num());
                for(const auto& V:Buffer) Positions.Add(V.Position);
            }
            Positions[Index].Z=Positions[Index+1].Z=Z;
            ++Changed;
        }
        if(!Positions.IsEmpty()) {
            Water->UpdateMeshSection(Slot,Positions,{},{},{},{},{},{},{});
            Submitted+=Positions.Num();
            ++Updated;
        }
    }
    ChannelFocus=Centre;
    ChannelFitRadius=Radius;
    ChannelFitDirty=false;
    UE_LOG(LogTemp,Display,TEXT("TCE_CHANNEL_FIT local=%d changed=%d ms=%.3f updated=%d vertices=%d"),
        Local,Changed,1000.*(FPlatformTime::Seconds()-Started),Updated,Submitted);
}

bool AObserverScene::CheckBankMask() const {
    auto* Material=WeatherMaterials.FindRef(TEXT("Ground")).Get();
    UTexture* Bound=nullptr;
    FLinearColor Region;
    float Ready=0;
    if(RiverReaches.IsEmpty() && Material && !BankMask &&
        Material->GetScalarParameterValue(TEXT("BankReady"),Ready) && Ready==0) {
        UE_LOG(LogTemp,Display,TEXT("TCE_CHANNEL_CONTACT_OK sections=0 hidden=0 no_channels=1"));
        UE_LOG(LogTemp,Display,TEXT("TCE_BANK_MASK_OK bed=0 wet=0 margin=0 centres=0 no_channels=1"));
        return true;
    }
    // Read back the installed strip. Compare its centre against the actual
    // terrain triangles and the source heightfield separately. Keep this out
    // of normal ticks. A whole reach always fits within a single batch.
    int32 Samples=0, Hidden=0, SourceHidden=0, Shallow=0, Outer=0, OuterHidden=0;
    double Worst=0, MinStage=MAX_flt, MaxStage=0;
    int32 Slot=Water->GetNumSections();
    const FProcMeshSection* Strip=nullptr;
    int32 Cursor=0;
    bool Aligned=Slot==ChannelBatches.Num();
    for(int32 I=0;I<Slot;++I) Aligned &= Water->GetMaterial(I)==Water->GetMaterial(0);
    for(int32 R=RiverReaches.Num()-1;R>=0;--R) {
        const auto& River=RiverReaches[R];
        if(River.Stage==0) continue;
        const auto Sections=River.Points.Num()==River.BankOffsets.Num()?
            SuppliedRiverSections(River.Points,River.BankOffsets):RiverSections(River.Points,River.Width);
        if(Sections.Num()<2) continue;
        if(!Cursor && Slot>0) {
            Strip=Water->GetProcMeshSection(--Slot);
            Cursor=Strip?Strip->ProcVertexBuffer.Num():0;
        }
        Cursor-=2*Sections.Num();
        if(!Strip || Cursor<0) {Aligned=false; break;}
        if(!(River.Stage>0)) continue;
        const auto ExpectedFlow=RiverCurrentVectors(Sections,River.Velocity);
        for(int32 I=0;I<Sections.Num();++I) {
            const auto& P=Sections[I].Centre;
            const double Distance=(P-FVector2D(Focus.X,Focus.Y)*.01).GetAbsMax();
            if(Distance>ChannelViewRadius()) {
                // Outside both the blend and the camera travel allowance
                // both edges must be back at their original height.
                if(Distance>ChannelViewRadius()+128.) {
                    const double Z=(Ground(P.X,P.Y)+River.Stage)*100.;
                    for(int32 J=0;J<2;++J)
                        Aligned &= FMath::Abs(Strip->ProcVertexBuffer[Cursor+2*I+J].Position.Z-Z)<.01;
                }
                continue;
            }
            for(int32 SideIndex=0;SideIndex<2;++SideIndex) {
                const auto& Vertex=Strip->ProcVertexBuffer[Cursor+2*I+SideIndex];
                const FVector2D Bank=P+Sections[I].HalfSpan*(SideIndex?1.:-1.);
                Aligned &= Vertex.UV1.Equals(ExpectedFlow[I],.001)
                    && FVector2D(Vertex.Position.X,Vertex.Position.Y).Equals(Bank*100.,.1);
            }
            const auto& A=Strip->ProcVertexBuffer[Cursor+2*I].Position;
            const auto& B=Strip->ProcVertexBuffer[Cursor+2*I+1].Position;
            const FVector Mid=(A+B)*.5;
            Aligned &= (FVector2D(Mid.X,Mid.Y)-P*100.).Size()<.1;
            const double Bed=DisplayedGround(P.X,P.Y)*100.;
            const double Depth=Mid.Z-Bed;
            const double Source=(Ground(P.X,P.Y)+River.Stage)*100.-Bed;
            Aligned &= FMath::Abs(A.Z-B.Z)<.001 && FMath::IsFinite(Depth);
            ++Samples;
            Hidden+=Depth<=0.;
            SourceHidden+=Source<=0.;
            if(Distance>96.) { ++Outer; OuterHidden+=Source<=0.; }
            Shallow+=Depth<5.;
            Worst=FMath::Max(Worst,FMath::Abs(Depth-River.Stage*100.));
            MinStage=FMath::Min(MinStage,double(River.Stage));
            MaxStage=FMath::Max(MaxStage,double(River.Stage));
        }
    }
    Aligned &= Cursor==0 && Slot<=1 && Hidden==0 && Worst<.01;
    UE_LOG(LogTemp,Display,TEXT("TCE_CHANNEL_VIEW radius_m=%.0f outer=%d source_hidden_outer=%d"),
        ChannelViewRadius(),Outer,OuterHidden);
    UE_LOG(LogTemp,Display,TEXT("TCE_CHANNEL_CONTACT_%s sections=%d hidden=%d source_hidden=%d shallow=%d max_error_cm=%.3f stage_m=%.4f..%.4f"),
        Aligned?TEXT("OK"):TEXT("FAILED"),Samples,Hidden,SourceHidden,Shallow,Worst,Samples?MinStage:0.,MaxStage);
    const int32 Side=BankSide(ChannelViewRadius());
    const double Extent=Step*Side;
    bool Valid=Aligned && Material && BankMask && !BankMask->SRGB && BankMask->GetPixelFormat()==PF_R8G8 &&
        BankMask->GetSizeX()==Side && BankMask->GetSizeY()==Side &&
        Material->GetTextureParameterValue(TEXT("BankMask"),Bound) && Bound==BankMask &&
        Material->GetScalarParameterValue(TEXT("BankReady"),Ready) && Ready==1 &&
        Material->GetVectorParameterValue(TEXT("BankRegion"),Region) &&
        Region.Equals(FLinearColor(BankOrigin.X*100.,BankOrigin.Y*100.,Extent*100.,0),.1f);
    int32 Bed=0,Wet=0,Margin=0,Centres=0;
    if(Valid && FParse::Param(FCommandLine::Get(),TEXT("TCESpike"))) {
        // Overlap a wet triangle with a dry one, then sample the two
        // interiors, their junction, the outside shoulder and open ground.
        TArray<uint8> Scratch;
        Scratch.SetNumUninitialized(Side*Side*2);
        FBankGrid Test(Side,Scratch);
        Stamp(Test,{0.,0.},{40.,0.},{0.,40.},true);
        Stamp(Test,{20.,0.},{60.,0.},{20.,40.},false);
        Stamp(Test,{120.,100.},{128.,100.},{128.,110.},true);
        Feather(Test);
        auto At=[&](int32 X,int32 Y,int32 K){return Test.Pixels[2*(Side*Y+X)+K];};
        Valid &= At(2,2,1)==255 && At(22,2,1)==255 && At(52,2,0)==255 && At(52,2,1)==0;
        Valid &= At(60,1,0)>0 && At(60,1,0)<255 && At(70,1,0)==0 && At(Side-1,1,0)==0;
        Valid &= At(128,102,1)==223 && At(134,102,1)==31 && At(135,102,1)==0;
    }
    if(Valid) {
        auto& Data=BankMask->GetPlatformData()->Mips[0].BulkData;
        const uint8* Bytes=static_cast<const uint8*>(Data.LockReadOnly());
        for(int32 I=0;I<Side*Side*2;I+=2) {
            Valid &= Bytes[I]>=Bytes[I+1];
            Bed+=Bytes[I]==255; Wet+=Bytes[I+1]==255;
            Margin+=Bytes[I]>0 && Bytes[I]<255;
        }
        for(const auto& River:RiverReaches) for(int32 I=1;I<River.Points.Num();++I) {
            const FVector2D Mid=((River.Points[I-1]+River.Points[I])*.5-BankOrigin)/Step;
            if(Mid.X<0 || Mid.Y<0 || Mid.X>=Side || Mid.Y>=Side || River.Width<1.) continue;
            const int32 Index=2*(FMath::FloorToInt(Mid.Y)*Side+FMath::FloorToInt(Mid.X));
            Valid &= Bytes[Index+(River.Stage>0)]>=255-2*Falloff;
            ++Centres;
        }
        Data.Unlock();
    }
    UE_LOG(LogTemp,Display,TEXT("TCE_BANK_MASK_%s bed=%d wet=%d margin=%d centres=%d"),
        Valid?TEXT("OK"):TEXT("FAILED"),Bed,Wet,Margin,Centres);
    return Valid;
}
