#include "ObserverMode.h"

namespace w=tce::wire;

// Only the firm under inspection needs a page. Its books change less
// often than people enter or leave a work step, so also sample the clock.
void AObserverScene::UpdateFirmSample(double Now) {
    const auto* Site=SiteViews.Find(InspectedSite);
    const uint64 Firm=Site?Site->Firm:0;
    auto& Sample=FirmSample;
    if(Firm!=Sample.Id || Sample.Revision!=FirmsRev) {
        // A global book revision can change on every snapshot in
        // fast-forward. Invalidate the reading without losing the
        // query budget for the same firm.
        const double Next=Firm==Sample.Id?Sample.Next:0.;
        Sample={};
        Sample.Next=Next;
        Sample.Id=Firm;
        Sample.Revision=FirmsRev;
    }
    if(!Firm || BuildingRev!=WorkSiteRev || Now<Sample.Next) return;
    if(Sample.Pending) {
        if(Now<Sample.Deadline) return;
        Sample.Failed=true;
        Sample.Pending=0;
    }
    if(!Sample.Failed && Sample.Sampled==Minute) return;
    flatbuffers::FlatBufferBuilder B;
    auto Body=w::CreateGetFirm(B,Firm);
    B.Finish(w::CreateQuery(B,w::QueryBody::GetFirm,Body.Union()));
    if(Session.Send(B,true)) {
        Sample.Pending=Session.LastCorrelation();
        Sample.Requested=Minute;
        Sample.Deadline=Now+2.;
    } else Sample.Failed=true;
    Sample.Next=Now+(Sample.Failed?1.:.25);
}

void AObserverScene::ReadFirmSample(uint64 Correlation,const w::FirmInfo* Info) {
    auto& Sample=FirmSample;
    if(!Sample.Pending || Sample.Pending!=Correlation) return;
    Sample.Pending=0;
    const auto* Site=SiteViews.Find(InspectedSite);
    if(!Site || Sample.Id!=Site->Firm || Sample.Revision!=FirmsRev) return;
    const auto* Brief=Info?Info->brief():nullptr;
    Sample.Failed=!Brief || Brief->id()!=Sample.Id;
    if(Sample.Failed) { Sample.Next=FPlatformTime::Seconds()+1.; return; }
    Sample.Sampled=Sample.Requested;
    Sample.Hands=Info->at_work();
    Sample.Open=Brief->open();
    Sample.Equipment.Reset();
    Sample.Tools=0;
    if(Info->machines()) for(const auto* Machine:*Info->machines()) {
        const int32 Index=Machine->good();
        const FString Name=GoodNames.IsValidIndex(Index) && !GoodNames[Index].IsEmpty()?
            GoodNames[Index]:FString::Printf(TEXT("Good %d"),Index);
        if(Sample.Tools<3) {
            Sample.Equipment+=FString::Printf(TEXT("  |  %s × %.3g (crew %u)"),*Name,Machine->units(),uint32(Machine->crew()));
        }
        ++Sample.Tools;
    }
    if(Sample.Tools>3) Sample.Equipment+=FString::Printf(TEXT("  |  +%d more"),Sample.Tools-3);
    ++Sample.Replies;
}

FString AObserverScene::FirmSummary() const {
    const auto* Site=SiteViews.Find(InspectedSite);
    if(!Site || !Site->Firm) return {};
    const auto& Sample=FirmSample;
    if(Site->Firm!=Sample.Id || Sample.Revision!=FirmsRev || BuildingRev!=WorkSiteRev)
        return TEXT("Updating workshop assignment...");
    if(Sample.Failed) return TEXT("Workshop details unavailable. Retrying...");
    if(Sample.Sampled<0.) return TEXT("Checking firm activity...");
    // The response has no timestamp or per-worker ids. This is a
    // firm-wide reading, even while looking at the replacement frame.
    FString Line=Sample.Open?FString::Printf(TEXT("Across the firm  |  %d at work"),Sample.Hands):TEXT("Firm closed");
    Line+=Sample.Tools?Sample.Equipment:FString(TEXT("  |  No fixed equipment"));
    if(Sample.Sampled!=Minute) Line+=TEXT("  |  Updating");
    return Line;
}

float AObserverScene::SiteZoomLimit() const {
    const auto* Site=SiteViews.Find(InspectedSite);
    return Site && Site->Roofed && Site->Places && Site->Roof!=INDEX_NONE?175.f:600.f;
}
