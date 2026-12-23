param(
    [ValidateSet('Smoke','Spike','Night','M3','Woodland','Crops','Village','MissingSave','Winter','GroundCover','Upkeep','Rebuild','Actions')][string]$Scenario = 'Smoke',
    [string]$Snapshot = '',
    [string]$PackageDirectory = '',
    [string]$EvidenceRoot = '',
    [switch]$FreezeSnapshot,
    [switch]$LiveSnapshot,
    [ValidateRange(0.1,600)][double]$LiveRate = 1,
    [ValidateRange(5,180)][int]$CaptureStart = 5,
    [string]$UpkeepEvidence = '',
    [string]$RebuildEvidence = '',
    [ValidateSet('before','collapsed','during','after','resumed')][string]$RebuildPhase = 'resumed',
    [ValidateSet('before','during','after','resumed')][string]$RepairPhase = 'during',
    [ValidateRange(600,150000)][int]$Zoom = 18000,
    [ValidateRange(-360,360)][int]$Yaw = 0,
    [ValidateRange(0,819200)][double]$FocusX = 0,
    [ValidateRange(0,819200)][double]$FocusY = 0,
    [ValidateScript({ $_ -eq 0 -or ($_ -ge 256 -and $_ -le 50000) })][int]$GrassBudget = 20000,
    [ValidateRange(0,1)][double]$UnderstoryShare = 0.55,
    [switch]$RequireUnderstory,
    [switch]$RequireBroadleaf,
    [switch]$RequireLeafyPoles,
    [ValidatePattern('^[0-9a-fA-F]{8}$')][string]$ExpectedPoleRoots,
    [ValidateRange(0,1)][double]$BroadleafShare = 0.45,
    [ValidateScript({ $_ -eq 0 -or ($_ -ge 256 -and $_ -le 16000) })][int]$WoodlandBudget = 8000,
    [ValidateRange(150,1000)][int]$WoodlandRadius = 600,
    [switch]$WoodlandView,
    [switch]$AtmosphericLighting,
    [switch]$RequireWetShade,
    [switch]$RegularGroundTiling,
    [switch]$DryGroundOnly,
    # Capture the same scene through Unreal's frame recorder. Time performance in a separate run.
    [switch]$RecordFrames,
    [switch]$Require1440p,
    [switch]$FullFieldRefresh,
    [switch]$NoCropParting,
    [switch]$RequireCropParting,
    [switch]$RequireCoverReuse,
    [switch]$RequireTerrainReuse,
    [switch]$ValidateFoliage,
    [switch]$RequireCoverMargin,
    [switch]$RequireVerge,
    [switch]$RequireFittedGrass,
    [switch]$RequireWoodlandFloor,
    [switch]$NoWoodlandFloor,
    [switch]$RequireTrailTaper,
    [switch]$RequireSurveyWear,
    [switch]$NoSurveyWear,
    [switch]$CheckYards,
    [switch]$NoYards,
    [switch]$RequireTrailStockClearance,
    [ValidateRange(1,2147483647)][int]$ExpectedActiveTrips,
    [switch]$NoVerge,
    [switch]$NoCoverMask,
    [switch]$RequireMapCoverage,
    [switch]$ValidateBuildingBatches,
    [switch]$RequireSiteVerification,
    [uint64]$RequirePartialRoof = 0,
    [switch]$RequireThatchCourses,
    [uint64]$CheckThatchBuilding = 0,
    [ValidateRange(0,256)][int]$ExpectedFolds,
    [switch]$RequireRoofContact,
    [switch]$RequireRoofStroke,
    [uint64]$RequireWallContact = 0,
    [switch]$RequireWallStroke,
    [switch]$RequireContinuousWall,
    [switch]$RequireKneeling,
    [uint64]$RequireRoundStroke = 0,
    [uint64]$TraceRoofPair = 0,
    [uint64]$TraceRepairPair = 0,
    [uint64]$RequireGroundRepair = 0,
    [switch]$RequireRepairDeparture,
    [switch]$RequireReturnHome,
    [uint64]$RequireGroundReturn = 0,
    [uint64]$RequirePartialReturn = 0,
    [uint64]$RequireRepairApproach = 0,
    [switch]$RequireApproachView,
    [switch]$RequireReturnClearance,
    [switch]$RequireReturnSections,
    [switch]$RequireYardShade,
    [ValidateRange(5,180)][int]$CaptureSeconds = 5,
    [ValidateRange(0,1440)][int]$AdvanceBeforeActions = 0,
    [uint64]$ExpectUnbracedSite = 0,
    [switch]$RequireRoofAdvance,
    [switch]$RequireFoldAdvance,
    [ValidateRange(0,1000000)][int]$ExpectedPlatforms,
    [switch]$RequireRoundAccess,
    [ValidateSet('Exposed','Coating','Enclosed')][string]$ExpectedWattle,
    [ValidateRange(0,1000000)][int]$ExpectedCoatedWindows,
    [switch]$RequireGrowingWindow,
    [switch]$RequireWindowAdvance,
    [switch]$RequirePostGrowth,
    [ValidateRange(0,1)][int]$DigStage,
    [switch]$WatchDig,
    [switch]$BlankPanelStart,
    [switch]$RequirePanelRetry,
    [switch]$RequireFramePrefix,
    [switch]$FullFrameOrder,
    [switch]$ValidateCrowdContact,
    [switch]$ValidateCrowdActions,
    [switch]$RequireFarmReach,
    [ValidateSet('Any','Prepare','Sow','Tend','Reap','Thresh','Manure')][string]$ExpectedFarmOperation = 'Any',
    [uint64]$ExpectedWorkField = 0,
    [switch]$RequireSharedPlot,
    [switch]$RequireFieldArrival,
    [switch]$RequireHomeThreshing,
    [ValidateSet('Any','sleeping','walking','building','farming','gathering')][string]$ExpectedAction = 'Any',
    [uint64]$FocusPerson = 0,
    [switch]$RequireFollowMove,
    [uint64]$Entrance,
    [switch]$RequireLevelPlot,
    [switch]$RequireDawnSky,
    [switch]$RequireSharedHome,
    [switch]$ThresholdView,
    [switch]$RequireRise,
    [switch]$RequireDoorTrips,
    [switch]$RequireFootPlants,
    [switch]$RequireTurn,
    [ValidateRange(1,9223372036854775807)][long]$RequireDeliveryResident,
    [switch]$RequirePassing,
    [switch]$RequireWaitingRoom,
    [switch]$StallAtDoor,
    [ValidateSet('Duck','Open')][string]$ExpectedEave,
    [ValidateRange(1,10000)][int]$ExpectedHomeResidents,
    [ValidateRange(0,10000)][int]$ExpectedHomeSleepers,
    [ValidateRange(1,2147483647)][int]$ExpectedPlacedResidents,
    [ValidateRange(0,2147483647)][int]$ExpectedPlacedSleepers,
    [switch]$ProfileFrames,
    # Occupied dwellings with installed coverings within 40 m of the focus.
    [ValidateRange(1,2147483647)][int]$MinimumOccupiedHomes,
    [ValidateRange(0.1,1000)][double]$MaxNeighborhoodP99Ms,
    [switch]$CrowdDistanceFields,
    [ValidateRange(1,300)][int]$MinimumApproachCm,
    [ValidateSet('Active','Empty')][string]$WatchBuilder,
    [ValidateRange(0.001,819200)][double]$BuilderRadiusM,
    [uint64]$ExpectedBuilderSite,
    [uint64]$ExpectOffsiteTarget,
    [uint64[]]$ExpectedCrew,
    [switch]$ValidateCutaway,
    # Inspect the site nearest FocusX/Y, optionally cycling once to the same firm's next site.
    [uint64]$InspectSite = 0,
    [switch]$VisitRelatedSite,
    [uint64]$ExpectedFirm,
    [ValidateRange(0,65535)][int]$ExpectedFirmHands,
    [ValidateRange(0,65535)][int]$ExpectedFixedToolKinds,
    [ValidateRange(175,1800)][int]$SiteZoom,
    [uint64]$TraceMaker = 0,
    [switch]$RequireToolstone,
    [ValidateRange(0,300)][int]$ExpectedToolstoneGrams,
    [uint64]$ExpectedRelatedSite,
    [ValidateRange(0,5)][int]$ExpectedSiteStage,
    [uint32]$ExpectedWorkPlaces,
    [switch]$RequireFloorAdvance,
    [switch]$RequireSectorAdvance,
    [switch]$RequireOccupiedSeam,
    [switch]$RequireInteriorFloor,
    [uint64]$RequireHearth = 0,
    [switch]$RequireLitHearth,
    [switch]$ValidateCrowdLod,
    [switch]$ValidateCrowdSweep,
    [switch]$RequirePartialChannelUpdate,
    [switch]$RequireCrowdReuse,
    [switch]$RequirePortraitMix,
    [switch]$CloseFace,
    [switch]$RequireHairWind,
    [switch]$RealTime,
    [switch]$MeasureRouteFeet,
    [switch]$RequireRoutePlants,
    [switch]$RequireRouteRoll,
    [switch]$RequireThatchLoad,
    [switch]$RequireCarryBalance,
    [switch]$RequireRouteGaze,
    [switch]$RequireRouteTurn,
    [switch]$RequireRoutePassing,
    [switch]$RequirePassingLook,
    [switch]$RequireBite,
    [switch]$RequireHarvestSpacing,
    [switch]$ValidateCrowdLoads,
    [switch]$ValidateTrails,
    [switch]$ValidateEarthworks,
    [switch]$UniformWorkedSoil,
    [switch]$RequireVariedSoil,
    [switch]$RequireFallowRelief,
    [ValidateRange(1,2147483647)][int]$ExpectedWorkedEarthworks,
    [switch]$ValidateTrailCache,
    [switch]$TrailView,
    # Densities at the focus patch in a verified frozen save, in kg per hectare.
    [double[]]$ExpectedWildStocks,
    # Whole round-roof mesh instances in this view, including any fallen roof debris.
    [ValidateRange(0,2147483647)][int]$ExpectedRoundRoofs,
    [ValidateRange(0.001,1166400)][double]$ExpectedFieldArea,
    [ValidateRange(1,365)][int]$CropDays = 100,
    [ValidateRange(0,23)][int]$CropHour = 13,
    [switch]$RequireHarvest,
    [switch]$RequireHarvestReuse,
    [switch]$RequireCropMargin,
    [ValidateSet(10,60)][int]$HarvestRate = 60,
    [ValidateSet('Any','seedlings','leafy','headed','stubble')][string]$ExpectedCropStage = 'Any',
    [switch]$LocalAssets,
    [switch]$Trace,
    [int]$TimeoutSeconds = 240
)
$ErrorActionPreference = 'Stop'
if ($RequireCropMargin -and $Scenario -ne 'Crops') { throw 'Crop margins need the Crops scenario.' }
if ($RequireHarvestReuse) {
    if ($FullFieldRefresh) { throw 'Harvest reuse requires normal field updates.' }
    $RequireHarvest = $true
}
if ($RequireHarvest -and ($Scenario -ne 'Crops' -or $FreezeSnapshot -or $ExpectedCropStage -ne 'Any')) {
    throw 'Harvest checks require an advancing Crops world and automatic focus.'
}
if ($ExpectedActiveTrips -and ($Scenario -ne 'Village' -or !$FreezeSnapshot)) {
    throw 'An exact active trip count requires a frozen Village snapshot.'
}
if ($RequireWindowAdvance) {
    if (!$LiveSnapshot -or $Scenario -ne 'Actions') { throw 'RequireWindowAdvance needs live Actions.' }
    $RequireGrowingWindow = $true
}
if ($ExpectedWattle -or $RequireGrowingWindow -or $PSBoundParameters.ContainsKey('ExpectedCoatedWindows')) {
    $ValidateBuildingBatches = $true
}
if ($RequireCoverReuse -and ($Scenario -ne 'Village' -or $FreezeSnapshot -or $FullFieldRefresh -or !$ValidateFoliage)) {
    throw 'Cover reuse needs an advancing Village with -ValidateFoliage and normal field updates.'
}
if ($RequireWoodlandFloor) {
    if ($NoWoodlandFloor) { throw 'The woodland floor cannot be both disabled and required.' }
    $ValidateFoliage = $true
    $RequireUnderstory = $true
}
if ($RequireFittedGrass) { $RequireVerge = $true }
if ($RequireVerge -and $NoVerge) { throw 'A disabled verge cannot contribute grass.' }
if ($RequireCropParting -and ($Scenario -ne 'Actions' -or !$FocusPerson -or $NoCropParting)) {
    throw 'Crop parting needs Actions with a selected resident and contact enabled.'
}
if ($NoYards) { $CheckYards = $true }
if ($CheckYards -and ($Scenario -notin @('Actions','Village') -or $NoCoverMask -or !$GrassBudget)) {
    throw 'Yard checks need an Actions or Village view with the ground cover mask.'
}
if ($RequireVerge) { $RequireCoverMargin = $true }
if ($RequireSurveyWear -and $NoSurveyWear) { throw 'Cannot require and disable the wear survey.' }
if ($RequireTrailTaper -or $RequireSurveyWear -or $NoSurveyWear) {
    if ($Scenario -in @('Smoke','MissingSave','M3') -or
        ($PSBoundParameters.ContainsKey('GrassBudget') -and !$GrassBudget)) {
        throw 'Trail height and wear checks require a ground-cover scenario with plants.'
    }
    $ValidateTrails = $true
    $ValidateFoliage = $true
}
if ($RequireTrailStockClearance) {
    if ($Scenario -ne 'Village' -or !$FreezeSnapshot) { throw 'Stock clearance requires a frozen Village.' }
    $ValidateTrails = $true
}
if ($RequireCoverMargin) {
    if ($Scenario -in @('Smoke','MissingSave','M3') -or $NoCoverMask -or
        ($PSBoundParameters.ContainsKey('GrassBudget') -and !$GrassBudget)) {
        throw 'RequireCoverMargin needs a ground-cover scenario with plants and the mask enabled.'
    }
    $ValidateFoliage = $true
}
if ([bool]$CheckThatchBuilding -ne $PSBoundParameters.ContainsKey('ExpectedFolds')) {
    throw 'Supply both CheckThatchBuilding and ExpectedFolds for a saved roof stage.'
}
if ($RequireThatchCourses -and !$RequirePartialRoof) { throw 'Thatch courses need RequirePartialRoof with the building id.' }
if ($RequireSiteVerification) { $ValidateBuildingBatches = $true }
if ($RequirePartialRoof -or $CheckThatchBuilding) { $ValidateBuildingBatches = $true }
if ($RequireKneeling -and !$RequireWallContact) { throw 'Kneeling needs RequireWallContact with the building id.' }
if ($RequireContinuousWall -and !$RequireWallStroke) { throw 'Continuous contact needs RequireWallStroke.' }
if ($RequireWallStroke -and (!$RequireWallContact -or !$LiveSnapshot)) {
    throw 'RequireWallStroke needs a live snapshot and RequireWallContact with a building id.'
}
if ($RequireWallContact) {
    if ($WatchBuilder -ne 'Active' -or $RequireRoundStroke -or $RequireRoofContact -or
        $RequireRoofStroke -or $ExpectedBuilderSite -or $ExpectUnbracedSite -or $RequirePartialRoof) {
        throw 'Select WatchBuilder Active and only one type of builder contact.'
    }
    $ValidateBuildingBatches = $true
}
if ($ExpectUnbracedSite) {
    if ($WatchBuilder -ne 'Active' -or $RequireRoundStroke -or $RequireRoofContact -or
        $RequireRoofStroke -or $ExpectedBuilderSite) {
        throw 'ExpectUnbracedSite needs WatchBuilder Active without a contact requirement.'
    }
    $ValidateBuildingBatches = $true
}
if ($AdvanceBeforeActions -and ($Scenario -ne 'Actions' -or !$LiveSnapshot)) {
    throw 'AdvanceBeforeActions requires live Actions.'
}
if ($RequireYardShade -and (!$RequireReturnClearance -or !$RecordFrames -or !$Require1440p -or
    $AtmosphericLighting -or $FocusPerson -ne 20 -or $AdvanceBeforeActions -ne 213 -or
    $Zoom -ne 650 -or $Yaw -ne 0 -or $CaptureStart -ne 5 -or $LiveRate -ne 1)) {
    throw 'RequireYardShade needs the recorded 1440p return clearance replay of resident 20 at 1x, 213 minutes in, zoom 650 and yaw zero.'
}
if ($MaxNeighborhoodP99Ms -and !$MinimumOccupiedHomes) {
    throw 'MaxNeighborhoodP99Ms needs MinimumOccupiedHomes.'
}
if ($MinimumOccupiedHomes) {
    if ($Scenario -ne 'Actions' -or !$LiveSnapshot -or $LiveRate -ne 1 -or $RecordFrames -or
        !$PSBoundParameters.ContainsKey('FocusX') -or !$PSBoundParameters.ContainsKey('FocusY') -or
        $FocusPerson -or $Entrance -or $WatchBuilder -or $InspectSite) {
        throw 'MinimumOccupiedHomes needs unrecorded live Actions at 1x with a fixed FocusX and FocusY.'
    }
    $ValidateBuildingBatches = $true
    $Require1440p = $true
}
if ($RequireApproachView -and (!$RequireRepairApproach -or !$Require1440p -or $Zoom -gt 1800)) {
    throw 'RequireApproachView needs a close 1440p RequireRepairApproach replay.'
}
if ($RequireRepairApproach) {
    if ($Scenario -ne 'Actions' -or !$LiveSnapshot -or !$FocusPerson -or $LiveRate -gt 1 -or
        $RequireReturnHome -or $RequireGroundReturn) {
        throw 'RequireRepairApproach needs live Actions following a resident through a new repair at 1x or slower.'
    }
    $ValidateBuildingBatches = $true
}
if ($RequireGroundReturn) {
    if ($Scenario -ne 'Actions' -or !$LiveSnapshot -or !$FocusPerson -or $LiveRate -gt 1 -or
        $RequireReturnHome -or $RequireGroundRepair -or $RequireRoundStroke -or $RequireRoofStroke) {
        throw 'RequireGroundReturn needs live Actions following a ground helper at 1x or slower through the meal.'
    }
    $ValidateBuildingBatches = $true
}
if ($RequirePartialReturn) {
    if ($Scenario -ne 'Actions' -or !$LiveSnapshot -or !$FocusPerson -or $LiveRate -gt 1 -or
        $RequireReturnHome -or $RequireGroundReturn -or $RequireRepairApproach -or $RequireReturnSections) {
        throw 'RequirePartialReturn needs a separate live Actions run following a roof builder at 1x or slower.'
    }
    $ValidateBuildingBatches = $true
}
if ($RequireReturnSections -and !$RequireReturnHome -and !$RequireGroundReturn) {
    throw 'RequireReturnSections needs a platform or ground return.'
}
if ($RequireReturnClearance -and !$RequireReturnHome) {
    throw 'RequireReturnClearance needs RequireReturnHome.'
}
if ($RequireReturnHome -and ($Scenario -ne 'Actions' -or !$LiveSnapshot -or !$FocusPerson -or $LiveRate -gt 1)) {
    throw 'RequireReturnHome needs live Actions following a resident at 1x or slower.'
}
if ($PSBoundParameters.ContainsKey('CaptureSeconds') -and !$RecordFrames) {
    throw 'CaptureSeconds needs RecordFrames.'
}
if ($RequireGroundRepair) {
    if ($Scenario -ne 'Actions' -or !$LiveSnapshot -or !$FocusPerson -or $RequireRoofStroke -or $RequireRoundStroke) {
        throw 'RequireGroundRepair needs live Actions following a resident on the ground.'
    }
    $ValidateBuildingBatches = $true
}
if ($TraceRoofPair) {
    if ($Scenario -ne 'Actions' -or !$LiveSnapshot -or $TraceRepairPair -or $RequireGroundRepair -or
        ($RequireRoundStroke -and $TraceRoofPair -ne $RequireRoundStroke)) {
        throw 'TraceRoofPair needs live Actions at one unfinished covering.'
    }
    $ValidateBuildingBatches = $true
}
if ($RequireRepairDeparture -and !$TraceRepairPair) { throw 'RequireRepairDeparture needs TraceRepairPair.' }
if ($TraceRepairPair) {
    if ($Scenario -ne 'Actions' -or !$LiveSnapshot) { throw 'TraceRepairPair needs live Actions.' }
    $ValidateBuildingBatches = $true
}
if ($RequireRoundStroke) {
    if ($RequirePartialRoof -or $RequireRoofContact -or $RequireRoofStroke) {
        throw 'Select either the round or the rectangular roof contact check.'
    }
    $ValidateBuildingBatches = $true
    $RequireRoofStroke = $true
}
if ($RequireRoofStroke) {
    if (!$LiveSnapshot) { throw 'RequireRoofStroke needs a live builder snapshot.' }
    $RequireRoofContact = $true
}
$contactSite = if ($RequireRoundStroke) { $RequireRoundStroke } else { $RequirePartialRoof }
if ($RequireRoofContact -and (!$contactSite -or $Scenario -ne 'Actions' -or $WatchBuilder -ne 'Active')) {
    throw 'Roof contact needs Actions, WatchBuilder Active and a site id via RequirePartialRoof or RequireRoundStroke.'
}
if ($RequireFoldAdvance -and (!$RequireRoofAdvance -or $CheckThatchBuilding -ne $RequirePartialRoof)) {
    throw 'Fold advance needs RequireRoofAdvance and the same building for both checks.'
}
if ($RequireRoofAdvance -and (!$LiveSnapshot -or !$RequirePartialRoof)) {
    throw 'RequireRoofAdvance needs LiveSnapshot and RequirePartialRoof with the building id.'
}
if ($PSBoundParameters.ContainsKey('LiveRate') -and !$LiveSnapshot) { throw 'LiveRate needs LiveSnapshot.' }
if ($PSBoundParameters.ContainsKey('CaptureStart') -and (!$LiveSnapshot -or !($RecordFrames -or $RequireFloorAdvance))) {
    throw 'CaptureStart needs a live recording or a live floor progression check.'
}
if ($PSBoundParameters.ContainsKey('ExpectedBuilderSite') -and $WatchBuilder -ne 'Active') {
    throw 'ExpectedBuilderSite requires WatchBuilder Active.'
}
if ($PSBoundParameters.ContainsKey('ExpectedCrew') -and
    (!$ExpectedBuilderSite -or !$ExpectedCrew.Count -or $ExpectedCrew -contains 0 -or
     @($ExpectedCrew | Sort-Object -Unique).Count -ne $ExpectedCrew.Count)) {
    throw 'ExpectedCrew requires a nonzero ExpectedBuilderSite and distinct positive resident ids.'
}
if ($RequireRoundAccess -or $PSBoundParameters.ContainsKey('ExpectedPlatforms')) { $ValidateBuildingBatches = $true }
if ($RequireFramePrefix) {
    if ($Scenario -ne 'Village' -or $FreezeSnapshot -or $FullFrameOrder) {
        throw 'Frame prefix validation requires an advancing Village with normal construction ordering.'
    }
    $ValidateBuildingBatches = $true
}
if ($RequirePostGrowth) {
    if ($Scenario -ne 'Village' -or $FreezeSnapshot) { throw 'Post growth needs an advancing Village.' }
    $ValidateBuildingBatches = $true
}
if ($RequireTerrainReuse -and ($Scenario -ne 'Village' -or $FreezeSnapshot -or $FullFieldRefresh)) {
    throw 'Terrain reuse needs an advancing Village without forced refreshes.'
}
if ($LiveSnapshot -and ($Scenario -ne 'Actions' -or $FreezeSnapshot)) { throw '-LiveSnapshot needs Actions without -FreezeSnapshot.' }
if ($Scenario -eq 'Actions') { $ValidateCrowdActions = $true; $ValidateCrowdContact = $true }
if ($RequireFieldArrival) {
    if (!$ExpectedWorkField -or $ExpectedFarmOperation -eq 'Thresh' -or $LiveRate -gt 1) {
        throw 'Field arrival needs an expected plot and a live field task at 1x or slower.'
    }
    $RequireSharedPlot = $true
}
if ($RequireHomeThreshing -and ($RequireSharedPlot -or $ExpectedFarmOperation -notin 'Any','Thresh')) {
    throw 'Home threshing needs a threshing task away from the plot.'
}
if ($RequireHomeThreshing) { $ExpectedFarmOperation = 'Thresh' }
$checkFarmTask = $ExpectedFarmOperation -ne 'Any' -or $ExpectedWorkField -or $RequireSharedPlot
if ($checkFarmTask) { $RequireFarmReach = $true }
if ($RequireFarmReach -and ($Scenario -ne 'Actions' -or !$FocusPerson -or !$LiveSnapshot -or
    $ExpectedAction -ne 'farming')) {
    throw 'RequireFarmReach needs live Actions with FocusPerson and ExpectedAction farming.'
}
if ($RequireHearth -and ($Scenario -ne 'Actions' -or !$FocusPerson)) {
    throw 'RequireHearth needs Actions and a resident inside the selected building.'
}
if ($RequireLitHearth -and !$RequireHearth) { throw 'RequireLitHearth needs RequireHearth.' }
if ($RequireFollowMove -and ($Scenario -ne 'Actions' -or !$FocusPerson -or !$LiveSnapshot -or
    $PSBoundParameters.ContainsKey('FocusX') -or $PSBoundParameters.ContainsKey('FocusY'))) {
    throw 'RequireFollowMove needs a live Actions snapshot and FocusPerson without fixed coordinates.'
}
if ($WatchBuilder -and ($Scenario -ne 'Actions' -or $FocusPerson)) {
    throw 'WatchBuilder selects a resident in Actions and cannot be combined with FocusPerson.'
}
if ($Entrance -and ($Scenario -ne 'Actions' -or $FocusPerson -or $WatchBuilder)) {
    throw 'Entrance requires Actions without FocusPerson or WatchBuilder.'
}
if ($MinimumApproachCm -and !$Entrance) { throw 'MinimumApproachCm needs a frame building selected by Entrance.' }
if ($RequireLevelPlot -and !$Entrance) { throw 'RequireLevelPlot requires Entrance.' }
if ($RequireMapCoverage -and ($Entrance -or $Scenario -in 'Smoke','Spike','MissingSave','M3')) {
    throw 'RequireMapCoverage needs a measured overhead view.'
}
if ($ExpectedPlacedResidents -or $PSBoundParameters.ContainsKey('ExpectedPlacedSleepers')) {
    if (!$ExpectedPlacedResidents -or !$PSBoundParameters.ContainsKey('ExpectedPlacedSleepers') -or
        !$FreezeSnapshot -or $Scenario -notin 'Actions','Village' -or $ExpectedPlacedSleepers -gt $ExpectedPlacedResidents) {
        throw 'Provide both settlement counts for a frozen Actions or Village run, with sleepers included in residents.'
    }
    $ValidateCrowdActions = $true
}
if ($ExpectedHomeResidents -or $PSBoundParameters.ContainsKey('ExpectedHomeSleepers')) {
    if (!$Entrance -or !$FreezeSnapshot -or $Scenario -ne 'Actions') {
        throw 'Resident counts need a frozen Actions entrance view.'
    }
    if ($ExpectedHomeResidents -and $ExpectedHomeSleepers -gt $ExpectedHomeResidents) {
        throw 'More sleepers than residents requested.'
    }
}
if ($RequireSharedHome -and !$Entrance) { throw 'RequireSharedHome requires Entrance.' }
if ($RequireRise -and (!$LiveSnapshot -or !$ThresholdView)) { throw 'RequireRise needs LiveSnapshot and ThresholdView.' }
if ($RequireTurn) { $RequireFootPlants = $true }
if ($RequireFootPlants -and $RecordFrames -and $LiveRate -gt 0.25) { throw 'Use 0.25x or slower to sample foot plants while recording frames.' }
if ($RequireWaitingRoom -or $RequirePassing -or $ExpectedEave -or $RequireFootPlants -or $RequireDeliveryResident) { $RequireDoorTrips = $true }
if ($StallAtDoor) {
    if ($LiveRate -ne 1 -or $ExpectedEave -ne 'Duck' -or $RecordFrames) {
        throw 'StallAtDoor needs a 1x ducking crossing without frame recording.'
    }
    $RequireFootPlants = $true
}
if ($RequireDoorTrips -and (!$LiveSnapshot -or !$Entrance -or $LiveRate -gt 1)) { throw 'RequireDoorTrips needs LiveSnapshot at an entrance at 1x or slower.' }
if ($ThresholdView -and (!$Entrance -or $RequireDawnSky -or $MinimumApproachCm -or $RequireLevelPlot)) {
    throw 'ThresholdView needs an entrance and cannot measure the exterior approach, sky or grade.'
}
if ($RequireWetShade -and ($Scenario -ne 'Actions' -or !$FreezeSnapshot -or !$Require1440p -or
    $AtmosphericLighting -or $DryGroundOnly -or $FocusX -ne 800 -or $FocusY -ne 1980 -or
    $Zoom -ne 1050 -or $Yaw -ne 90 -or $Entrance -or $RecordFrames)) {
    throw 'RequireWetShade needs frozen 1440p Actions at (800,1980), zoom 1050, yaw 90 and default lighting.'
}
if ($RequireDawnSky -and (!$Entrance -or !$FreezeSnapshot -or !$Require1440p)) {
    throw 'RequireDawnSky needs a frozen 1440p entrance view with open sky at the upper left.'
}
$checkFirm = $PSBoundParameters.ContainsKey('ExpectedFirmHands') -or $PSBoundParameters.ContainsKey('ExpectedFixedToolKinds')
if ($checkFirm -and (!$InspectSite -or !$ExpectedFirm)) { throw 'Firm checks need InspectSite and ExpectedFirm.' }
if ($SiteZoom -and !$InspectSite) { throw 'SiteZoom needs InspectSite.' }
$checkStoneMass = $PSBoundParameters.ContainsKey('ExpectedToolstoneGrams')
if ($checkStoneMass -and $ExpectedToolstoneGrams -eq 0 -and $RequireToolstone) {
    throw 'Expected empty hands conflict with RequireToolstone.'
}
if (($RequireToolstone -or $checkStoneMass) -and !$TraceMaker) { throw 'Toolstone checks need TraceMaker.' }
if ($TraceMaker -and (!$InspectSite -or !$LiveSnapshot)) { throw 'TraceMaker needs live site inspection.' }
if ($RequireFloorAdvance) {
    if (!$InspectSite -or !$LiveSnapshot) { throw 'RequireFloorAdvance needs live inspection of a building.' }
    $RequireInteriorFloor = $true
}
if ($RequireOccupiedSeam -and !$RequireSectorAdvance) {
    throw 'RequireOccupiedSeam needs RequireSectorAdvance.'
}
if ($RequireSectorAdvance -and (!$InspectSite -or !$LiveSnapshot)) {
    throw 'RequireSectorAdvance needs live inspection of a building.'
}
if ($InspectSite) {
    if ($Scenario -ne 'Actions' -or !$PSBoundParameters.ContainsKey('FocusX') -or $WatchBuilder -or $FocusPerson) {
        throw 'InspectSite needs an Actions snapshot and fixed coordinates without a follow target.'
    }
    $ValidateBuildingBatches = $true
} elseif ($VisitRelatedSite -or $PSBoundParameters.ContainsKey('ExpectedFirm') -or
    $PSBoundParameters.ContainsKey('ExpectedRelatedSite') -or $PSBoundParameters.ContainsKey('ExpectedSiteStage') -or
    $PSBoundParameters.ContainsKey('ExpectedWorkPlaces')) { throw 'Site checks require InspectSite.' }
if ($ExpectOffsiteTarget -and ($WatchBuilder -ne 'Active' -or !$FreezeSnapshot -or
    $PSBoundParameters.ContainsKey('ExpectedBuilderSite') -or $RequireWallContact -or
    $RequireRoofContact -or $RequireRoundStroke -or $ExpectUnbracedSite)) {
    throw 'ExpectOffsiteTarget needs WatchBuilder Active on a frozen save without a contact requirement.'
}
if ($ValidateCutaway -and $WatchBuilder -ne 'Active') { throw 'Cutaway validation needs an active builder under a roof.' }
if ($PSBoundParameters.ContainsKey('BuilderRadiusM') -and
    ($WatchBuilder -ne 'Active' -or !$PSBoundParameters.ContainsKey('FocusX'))) {
    throw 'BuilderRadiusM requires WatchBuilder Active and a known site at FocusX and FocusY.'
}
if ($RequireInteriorFloor -and !$ValidateCutaway -and !$InspectSite) { throw 'Interior floor inspection requires ValidateCutaway or InspectSite.' }
if ($RequireFallowRelief) {
    if ($Scenario -ne 'Actions' -or !$FreezeSnapshot -or !$Require1440p -or $Zoom -ne 5200 -or
        $Yaw -ne 90 -or $FocusX -ne 796 -or $FocusY -ne 4740 -or $FocusPerson -or $Entrance) {
        throw 'RequireFallowRelief needs frozen 1440p Actions at 796,4740 with zoom 5200 and yaw 90.'
    }
    $ValidateFoliage = $true
}
if ($RequireVariedSoil -and $UniformWorkedSoil) { throw 'The uniform soil control cannot show variation.' }
if ($RequireVariedSoil -or $UniformWorkedSoil) { $ValidateEarthworks = $true }
if ($PSBoundParameters.ContainsKey('ExpectedWorkedEarthworks') -and (-not $ValidateEarthworks -or -not $FreezeSnapshot)) {
    throw 'Expected worked-earth counts require a frozen snapshot and -ValidateEarthworks.'
}
if ($RequireUnderstory -and ($Scenario -in @('Smoke','MissingSave','M3') -or $GrassBudget -eq 0 -or $UnderstoryShare -eq 0)) {
    throw 'RequireUnderstory needs an enabled ground-cover scenario that checks retained fern instances.'
}
if (($RequireLeafyPoles -or $ExpectedPoleRoots) -and (!$ValidateFoliage -or $Scenario -ne 'Village')) {
    throw 'Pole checks need Village and ValidateFoliage.'
}
if ($RequireBroadleaf -and ($Scenario -in @('Smoke','MissingSave','M3') -or $WoodlandBudget -eq 0 -or $BroadleafShare -eq 0)) {
    throw 'RequireBroadleaf needs enabled woodland and a scenario that checks its weather and retained instances.'
}
if ($ValidateTrailCache) {
    if ($Scenario -ne 'Village' -or -not $FreezeSnapshot -or $ValidateCrowdLod) {
        throw 'Trail cache validation requires a frozen Village and its own camera sequence.'
    }
    $ValidateTrails = $true
}
if ($TrailView -and ($Scenario -ne 'Village' -or $PSBoundParameters.ContainsKey('FocusX'))) {
    throw 'Trail view requires Village without an explicit camera focus.'
}
if ($ValidateCrowdLoads -and ($Scenario -ne 'Village' -or -not $FreezeSnapshot)) {
    throw 'Crowd load coverage validation needs a frozen Village snapshot with more than 64 nearby people.'
}
if ($ValidateCrowdLod -and ($Scenario -ne 'Village' -or -not $FreezeSnapshot)) {
    throw 'Crowd detail-transition validation needs a frozen Village snapshot.'
}
if ($ValidateCrowdLod) { $ValidateCrowdContact = $true }
if ($RequirePartialChannelUpdate -and !$ValidateCrowdSweep) {
    throw 'Partial channel updates require the live camera sweep.'
}
if ($ValidateCrowdSweep -and ($Scenario -ne 'Actions' -or !$LiveSnapshot -or $FocusPerson -or
    $LiveRate -gt 1 -or !$PSBoundParameters.ContainsKey('FocusX') -or !$PSBoundParameters.ContainsKey('FocusY'))) {
    throw 'Crowd sweep needs live Actions at up to 1x with an explicit focus point and no follow target.'
}
if ($RequireHarvestSpacing -and ($Scenario -ne 'Actions' -or !$LiveSnapshot)) {
    throw 'RequireHarvestSpacing needs live Actions with a shared patch, a joint haul and an empty dwelling plot.'
}
if ($RealTime -and (!$LiveSnapshot -or $PSBoundParameters.ContainsKey('LiveRate'))) {
    throw 'RealTime needs a live Actions snapshot with no relative LiveRate.'
}
if ($RealTime) {
    # Keep the live minute-advance check meaningful even at one second per second.
    if (!$PSBoundParameters.ContainsKey('CaptureStart')) {
        # Span the first minute boundary inside the sweep. The default
        # unrecorded timing window is ten seconds in ObserverMode.
        $CaptureStart = if ($ValidateCrowdSweep) {
            if ($RecordFrames) { 65 - [math]::Min(10,$CaptureSeconds) } else { 55 }
        } else { 65 }
    }
    $duration = if ($ValidateCrowdSweep -and !$RecordFrames) { 10 } else { $CaptureSeconds }
    if ($CaptureStart + $duration -lt 65) {
        throw 'RealTime needs at least 65 seconds through the end of capture for a full kernel minute.'
    }
}
if ($RequireCarryBalance) { $RequireThatchLoad=$true }
if ($RequireThatchLoad) { $RequireRouteRoll=$true }
if ($RequireRouteRoll) { $RequireRoutePlants=$true }
if ($RequireRoutePlants) {
    if (!$RealTime) { throw 'RequireRoutePlants needs RealTime and a followed walker.' }
    $MeasureRouteFeet = $true
}
if ($MeasureRouteFeet -and (!$FocusPerson -or !$LiveSnapshot)) {
    throw 'MeasureRouteFeet needs a followed walker in live Actions.'
}
if ($RequirePassingLook) { $RequireRoutePassing = $true }
if ($RequireRoutePassing) { $RequireRouteTurn = $true }
if ($RequireRouteTurn) {
    if (!$CloseFace -or !$RecordFrames -or $LiveRate -gt .1) {
        throw 'RequireRouteTurn needs a live 0.1x portrait recording across a bend.'
    }
    $RequireRouteGaze = $true
}
if ($RequireRouteGaze -and ($Scenario -ne 'Actions' -or !$LiveSnapshot)) {
    throw 'RequireRouteGaze needs live Actions with walkers in the detailed group.'
}
if ($RequireHairWind -and (!$CloseFace -or !$LiveSnapshot)) { throw 'Hair wind needs a live close portrait.' }
if ($RequireBite -and (!$CloseFace -or !$LiveSnapshot)) { throw 'RequireBite needs CloseFace and a live snapshot.' }
if ($CloseFace -and (!$FocusPerson -or $Scenario -ne 'Actions' -or $Entrance -or $WatchBuilder -or
    $PSBoundParameters.ContainsKey('FocusX'))) { throw 'CloseFace needs Actions on a specific resident.' }
if ($RequirePortraitMix -and $Scenario -ne 'Actions') {
    throw 'Portrait variation requires the Actions probe.'
}
if ($RequireCrowdReuse) {
    if (!$FreezeSnapshot -or $Scenario -notin @('Village','Actions')) {
        throw 'Crowd reuse requires a frozen Village or Actions snapshot.'
    }
    $ValidateCrowdContact = $true
    $ValidateCrowdActions = $true
}
if ($Scenario -eq 'Spike' -and $GrassBudget -eq 0) {
    throw 'Spike checks grass roots on the edited terrain and needs a positive grass budget. Use GroundCover to check disabled grass.'
}
if ($FreezeSnapshot -and $Scenario -notin @('Village','Crops','Actions')) { throw '-FreezeSnapshot requires Village, Crops or Actions.' }
if ($RecordFrames -and $Scenario -notin @('Village','Crops','Actions')) { throw '-RecordFrames requires Village, Crops or Actions.' }
if ($Scenario -eq 'Crops' -and !$RequireHarvest -and [bool]$Snapshot -ne [bool]$FreezeSnapshot) { throw 'For saved crops, select -FreezeSnapshot or -RequireHarvest.' }
if ($PSBoundParameters.ContainsKey('ExpectedRoundRoofs') -and (-not $FreezeSnapshot -or $Scenario -ne 'Village')) {
    throw 'Supply a frozen Village snapshot to compare whole round-roof counts.'
}
if ($PSBoundParameters.ContainsKey('ExpectedFieldArea') -and
    (-not $FreezeSnapshot -or -not $ValidateFoliage -or
     !(($Scenario -eq 'Village' -and $PSBoundParameters.ContainsKey('FocusX')) -or
       ($Scenario -eq 'Crops' -and $PSBoundParameters.ContainsKey('Zoom'))))) {
    throw 'Field area validation needs a frozen snapshot, -ValidateFoliage and either Village with focus or Crops with zoom.'
}
if ($PSBoundParameters.ContainsKey('ExpectedWildStocks') -and
    ($Scenario -ne 'Village' -or -not $FreezeSnapshot -or $ExpectedWildStocks.Count -notin @(2,3) -or -not $PSBoundParameters.ContainsKey('FocusX'))) {
    throw 'Supply a frozen Village snapshot, a focus and poles and deadwood densities, optionally followed by reeds.'
}
$root = Split-Path -Parent $PSScriptRoot
if (-not $PackageDirectory) { $PackageDirectory = Join-Path $root 'dist/Unreal/Windows' }
$exe = Join-Path $PackageDirectory 'TCE.exe'
$name = "M2$Scenario"
$log = Join-Path $PackageDirectory "TCE/Saved/Logs/$name.log"
if (-not (Test-Path $exe)) { throw 'Build the Windows package first with tools/build-unreal.ps1 -Package.' }
if (!$EvidenceRoot) { $EvidenceRoot = Join-Path $root 'recordings\m2-checks' }
if ($EvidenceRoot -notmatch '^[A-Za-z]:[\\/]') { throw 'EvidenceRoot requires an absolute directory.' }
$run = Join-Path $EvidenceRoot ([guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $run -ErrorAction Stop | Out-Null
Write-Host "Evidence directory: $run"
$arguments = @('-windowed','-ResX=2560','-ResY=1440','-unattended',"-log=$name.log","-TCESaves=$run\worlds")
if ($RequirePanelRetry) {
    if ($Scenario -ne 'Actions') { throw 'A panel bind retry needs an Actions inspector.' }
    $arguments += '-TCEProbePanelRetry'
}
if ($RecordFrames) {
    $frames = New-Item -ItemType Directory -Path (Join-Path $run 'frames')
    $arguments += @("-TCEDemoFrames=$($frames.FullName)","-TCEDemoCaptureSeconds=$CaptureSeconds","-TCEDemoCaptureStart=$CaptureStart")
}
if ($BlankPanelStart) {
    if (!$WatchDig) { throw 'BlankPanelStart needs WatchDig to verify restored selection.' }
    $arguments += '-TCEBlankPanelStart'
}
if ($WatchDig) {
    if (!$PSBoundParameters.ContainsKey('DigStage') -or $DigStage -ne 0 -or $FreezeSnapshot) {
        throw 'WatchDig requires an advancing Village and -DigStage 0.'
    }
    $arguments += '-TCEWatchDig'
    $ValidateCrowdActions = $true
    $ValidateCrowdContact = $true
}
if ($PSBoundParameters.ContainsKey('DigStage')) {
    if ($Scenario -ne 'Village' -or $Zoom -ge 3600 -or $PSBoundParameters.ContainsKey('FocusX') -or
        $PSBoundParameters.ContainsKey('FocusY')) { throw 'DigStage needs a close Village camera without a fixed focus.' }
    $arguments += "-TCEDigStage=$DigStage"
}
if ($FullFrameOrder) { $arguments += '-TCEFullFrameOrder' }
if ($MinimumOccupiedHomes) { $arguments += '-TCECheckNeighborhood' }
if ($ValidateBuildingBatches) { $arguments += '-TCEValidateBuildingBatches' }
if ($ValidateCrowdContact) { $arguments += '-TCEValidateCrowdContact' }
if ($RequireHarvestSpacing) { $arguments += '-TCEHarvestSpacing' }
if ($ValidateCrowdActions) { $arguments += '-TCEValidateCrowdActions' }
if ($RequireFarmReach) { $arguments += "-TCEFarmReach=$FocusPerson" }
if ($RequireWallStroke) { $arguments += '-TCEValidateWallStroke' }
if ($RequireRoofStroke) { $arguments += '-TCEValidateRoofStroke' }
if ($RequireReturnHome) { $arguments += "-TCEReturnHome=$FocusPerson" }
# Allow time for the approach and meal even when no frames are written.
if ($RequirePartialReturn) { $arguments += @("-TCEReturnHome=$FocusPerson","-TCEPartialReturn=$RequirePartialReturn") }
if (($RequireReturnHome -or $RequireGroundReturn -or $RequirePartialReturn) -and !$RecordFrames) {
    $arguments += '-TCEDemoCaptureSeconds=20'
}
if ($RequireRepairApproach) {
    $arguments += @("-TCEApproachPerson=$FocusPerson","-TCEApproachSite=$RequireRepairApproach")
    if (!$RecordFrames) { $arguments += '-TCEDemoCaptureSeconds=25' }
}
if ($RequireGroundReturn) { $arguments += @("-TCEReturnHome=$FocusPerson","-TCEGroundReturn=$RequireGroundReturn") }
if ($TraceRoofPair) { $arguments += "-TCERoofPair=$TraceRoofPair" }
if ($TraceRepairPair) { $arguments += "-TCERepairPair=$TraceRepairPair" }
if ($RequireGroundRepair) { $arguments += "-TCEGroundRepair=$RequireGroundRepair" }
if ($FocusPerson) { $arguments += "-TCEDemoPerson=$FocusPerson" }
if ($CloseFace) { $arguments += '-TCECloseFace' }
if ($RequireHearth) { $arguments += '-TCEProbeHearth' }
if ($RealTime) {
    $arguments += '-TCERealTime'
    if (!$RecordFrames -and !$RequireFloorAdvance) { $arguments += "-TCEDemoCaptureStart=$CaptureStart" }
}
if ($MeasureRouteFeet) { $arguments += '-TCEProbeRouteFeet' }
if ($RequireFollowMove) { $arguments += '-TCEProbeFollow' }
if ($Entrance) { $arguments += "-TCEDemoEntrance=$Entrance" }
if ($ThresholdView) { $arguments += '-TCEThreshold' }
if ($RequireRise) { $arguments += '-TCEProbeRise' }
if ($RequireDoorTrips) { $arguments += '-TCEProbeCrossings' }
if ($StallAtDoor) { $arguments += '-TCEStallAtDoor' }
if ($WatchBuilder) { $arguments += '-TCEWatchBuilder' }
if ($ValidateCutaway) { $arguments += '-TCEValidateCutaway' }
if ($InspectSite) { $arguments += @('-TCEInspectSite', "-TCEObserveBuilding=$InspectSite") }
if ($SiteZoom) { $arguments += "-TCESiteZoom=$SiteZoom" }
if ($TraceMaker) { $arguments += "-TCECraftTrace=$TraceMaker" }
if ($RequireFloorAdvance) {
    if (!$RecordFrames) { $arguments += "-TCEDemoCaptureStart=$CaptureStart" }
}
if ($VisitRelatedSite) { $arguments += '-TCERelatedSite' }
if ($ValidateCrowdLod) { $arguments += '-TCEValidateCrowdLod' }
if ($ValidateCrowdSweep) { $arguments += '-TCECrowdSweep' }
if ($ValidateCrowdLoads) { $arguments += '-TCEValidateCrowdLoads' }
if ($ValidateTrails) { $arguments += '-TCEValidateTrails' }
if ($CheckYards) { $arguments += '-TCECheckYards' }
if ($NoYards) { $arguments += '-TCENoYards' }
if ($NoSurveyWear) { $arguments += '-TCENoFootWear' }
if ($ValidateEarthworks) { $arguments += '-TCEValidateEarthworks' }
if ($UniformWorkedSoil) { $arguments += '-TCEUniformWorkedSoil' }
if ($ValidateTrailCache) { $arguments += '-TCEValidateTrailCache' }
if ($TrailView) { $arguments += '-TCEDemoTrails' }
if ($LocalAssets) { $arguments += '-TCELocalMaterials' }
if ($RegularGroundTiling) { $arguments += '-TCERegularGroundTiling' }
if ($DryGroundOnly) { $arguments += '-TCEDryGroundOnly' }
if ($Trace) { $arguments += '-TCEProbeTrace' }
if ($PSBoundParameters.ContainsKey('Yaw')) { $arguments += "-TCEDemoYaw=$Yaw" }
if ($WoodlandView) { $arguments += '-TCEDemoWoodland' }
if ($AtmosphericLighting) { $arguments += '-TCEAtmosphericLighting' }
if ($ValidateFoliage) { $arguments += '-TCEValidateFoliageExclusions' }
if ($NoCoverMask) { $arguments += '-TCENoCoverMask' }
if ($NoWoodlandFloor) { $arguments += '-TCENoWoodlandFloor' }
if ($NoVerge) { $arguments += '-TCENoVerge' }
if ($FullFieldRefresh) { $arguments += '-TCEFullFieldRefresh' }
if ($NoCropParting) { $arguments += '-TCENoCropParting' }
if ($PSBoundParameters.ContainsKey('FocusX') -ne $PSBoundParameters.ContainsKey('FocusY')) {
    throw 'Supply both -FocusX and -FocusY in world metres.'
}
if ($PSBoundParameters.ContainsKey('FocusX')) {
    if ($Scenario -in @('Upkeep','Rebuild')) { throw "$Scenario uses its verified building focus receipt." }
    $arguments += @("-TCEDemoFocusX=$($FocusX.ToString([Globalization.CultureInfo]::InvariantCulture))", "-TCEDemoFocusY=$($FocusY.ToString([Globalization.CultureInfo]::InvariantCulture))")
}
$renderOverrides = @()
if ($CrowdDistanceFields) { $arguments += '-TCECrowdDistanceFields' }
if ($ProfileFrames) {
    if ($Scenario -notin 'Actions','Village','Night','Woodland','Winter') {
        throw 'ProfileFrames requires a measured Actions, Village, Night, Woodland or Winter run.'
    }
    $arguments += @("-TCEProfileFolder=$run",'-csvCategories=GPUScene,VSM','-csvCompression=0')
    $renderOverrides += @('csv.trackWaitsRT 1','csv.trackWaitsGT 1')
}
if ($PSBoundParameters.ContainsKey('GrassBudget')) { $renderOverrides += "tce.GrassMaxInstances $GrassBudget" }
if ($PSBoundParameters.ContainsKey('UnderstoryShare')) { $renderOverrides += "tce.UnderstoryShare $($UnderstoryShare.ToString([Globalization.CultureInfo]::InvariantCulture))" }
if ($PSBoundParameters.ContainsKey('WoodlandBudget')) { $renderOverrides += "tce.WoodlandMaxInstances $WoodlandBudget" }
if ($PSBoundParameters.ContainsKey('BroadleafShare')) { $renderOverrides += "tce.WoodlandBroadleafShare $($BroadleafShare.ToString([Globalization.CultureInfo]::InvariantCulture))" }
if ($PSBoundParameters.ContainsKey('WoodlandRadius')) { $renderOverrides += "tce.WoodlandRadius $WoodlandRadius" }
if ($renderOverrides.Count) { $arguments += "-ExecCmds=$($renderOverrides -join ',')" }
$marker = 'TCE_SMOKE_OK'
if ($Scenario -eq 'Smoke') { $arguments += '-TCESmoke' }
if ($Scenario -eq 'MissingSave') {
    $arguments += @('-nullrhi','-TCEDemo','-TCEDemoLoad')
    $marker = 'TCE_DEMO_LOAD_FAILED no compatible save'
}
if ($Scenario -eq 'Spike') {
    Push-Location (Join-Path $root 'kernel')
    try {
        cargo run --locked --profile dll -p civ-sim --example m2_terrain_fixture --target-dir "$root\unreal\Intermediate\Kernel" -- $run
        if ($LASTEXITCODE -ne 0) { throw 'Kernel terrain fixture failed.' }
    } finally { Pop-Location }
    $arguments += @('-TCESpike',"-TCESpikeDir=$run")
    $marker = 'TCE_SPIKE_OK'
}
if ($Scenario -eq 'Night') {
    $arguments += @('-TCEDemo','-TCEDemoRun','-TCEDemoExit','-TCEDemoImage=M2Night.png')
    $marker = 'TCE_DEMO_FRAME_MS'
}
if ($Scenario -eq 'Woodland') {
    $arguments += @('-TCEDemo','-TCEDemoRun','-TCEDemoExit','-TCEDemoDays=100','-TCEDemoHour=13','-TCESeed=12','-TCEDemoWoodland','-TCEDemoImage=M3Woodland.png')
    if ($PSBoundParameters.ContainsKey('Zoom')) { $arguments += "-TCEDemoZoom=$Zoom" }
    $marker = 'TCE_DEMO_FRAME_MS'
}
if ($Scenario -eq 'Winter') {
    $arguments += @('-TCEDemo','-TCEDemoRun','-TCEDemoExit','-TCEDemoDays=300','-TCEDemoHour=13','-TCESeed=7','-TCEDemoOverview','-TCEDemoImage=M3Winter.png')
    if ($PSBoundParameters.ContainsKey('Zoom')) { $arguments += "-TCEDemoZoom=$Zoom" }
    $marker = 'TCE_DEMO_FRAME_MS'
}
if ($Scenario -eq 'Crops') {
    $arguments += @('-TCEDemo','-TCEDemoExit','-TCEDemoFields',"-TCEDemoCropStage=$ExpectedCropStage",'-TCEDemoImage=M3Crops.png')
    if ($RequireHarvest -and $Snapshot) { $arguments += @('-TCEDemoLoad','-TCEDemoSnapshot','-TCEDemoRun') }
    elseif ($FreezeSnapshot) { $arguments += @('-TCEDemoLoad','-TCEDemoSnapshot') }
    else { $arguments += @('-TCEDemoRun',"-TCEDemoDays=$CropDays","-TCEDemoHour=$CropHour",'-TCESeed=12') }
    if ($RequireHarvest) {
        $arguments += @('-TCEHarvest',"-TCEDemoRate=$HarvestRate")
        if (!$RecordFrames -and $HarvestRate -eq 10) { $arguments += '-TCEDemoCaptureSeconds=16' }
    }
    if ($PSBoundParameters.ContainsKey('Zoom')) { $arguments += "-TCEDemoZoom=$Zoom" }
    $marker = 'TCE_DEMO_FRAME_MS'
}
if ($Scenario -eq 'GroundCover') {
    $arguments += @('-TCEDemo','-TCEDemoRun','-TCEDemoExit','-TCEDemoDays=100','-TCEDemoHour=13','-TCESeed=12','-TCEDemoGroundCover','-TCEDemoImage=M3GroundCover.png')
    if ($PSBoundParameters.ContainsKey('Zoom')) { $arguments += "-TCEDemoZoom=$Zoom" }
    $marker = 'TCE_DEMO_FRAME_MS'
}
if ($Scenario -eq 'Upkeep') {
    if (-not $UpkeepEvidence) { throw 'Upkeep requires -UpkeepEvidence from m3_upkeep_world.' }
    $sourcePhase = if ($RepairPhase -eq 'resumed') { 'during' } else { $RepairPhase }
    $receiptPhase = if ($RepairPhase -eq 'resumed') { 'after' } else { $RepairPhase }
    $Snapshot = (Get-ChildItem -LiteralPath (Join-Path $UpkeepEvidence $sourcePhase) -Filter '*.tcesave' |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
    $focus = (Get-Content -LiteralPath (Join-Path $UpkeepEvidence 'focus.txt') -Raw).Trim() -split '\s+'
    $repairTarget = [uint64](Get-Content -LiteralPath (Join-Path $UpkeepEvidence 'target.txt') -Raw).Trim()
    if ($focus.Count -ne 2 -or -not $repairTarget) { throw 'Invalid upkeep focus or target.' }
    $repairEvidence = Get-Content -LiteralPath (Join-Path $UpkeepEvidence "$receiptPhase.json") -Raw | ConvertFrom-Json
    $workEvidence = Get-Content -LiteralPath (Join-Path $UpkeepEvidence 'during.json') -Raw | ConvertFrom-Json
    if ($repairEvidence.building -ne $repairTarget) { throw 'Upkeep receipt names a different building.' }
}
if ($Scenario -eq 'Rebuild') {
    if (-not $RebuildEvidence) { throw 'Rebuild requires -RebuildEvidence from m3_rebuild_world.' }
    $sourcePhase = if ($RebuildPhase -eq 'resumed') { 'collapsed' } else { $RebuildPhase }
    $receiptPhase = if ($RebuildPhase -eq 'resumed') { 'after' } else { $RebuildPhase }
    $sourceEvidence = Get-Content -LiteralPath (Join-Path $RebuildEvidence "$sourcePhase.json") -Raw | ConvertFrom-Json
    $rebuildReceipt = Get-Content -LiteralPath (Join-Path $RebuildEvidence "$receiptPhase.json") -Raw | ConvertFrom-Json
    $result = Get-Content -LiteralPath (Join-Path $RebuildEvidence 'result.json') -Raw | ConvertFrom-Json
    $Snapshot = [string]$sourceEvidence.save
    if (-not $result.snapshot_digests_exact -or -not $result.ruin_removed -or -not $result.sheltered -or
        $result.original -eq $result.replacement -or $rebuildReceipt.household -ne $result.household) {
        throw 'Rebuild evidence did not verify replacement, shelter and exact snapshot state.'
    }
}
if ($Scenario -in @('Village','Upkeep','Rebuild','Actions') -or $FreezeSnapshot -or ($RequireHarvest -and $Snapshot)) {
    if (-not $Snapshot -or -not (Test-Path -LiteralPath $Snapshot -PathType Leaf)) { throw "$Scenario requires a lived kernel save." }
    $hostExe = Join-Path $root 'unreal\Intermediate\Kernel\dll\civ-host.exe'
    if (-not (Test-Path -LiteralPath $hostExe)) { throw 'Build the current civ-host with the dll profile before validating a village save.' }
    & $hostExe save verify $Snapshot
    if ($LASTEXITCODE -ne 0) { throw 'Village source save failed verification.' }
    $info = & $hostExe save info $Snapshot
    if ($LASTEXITCODE -ne 0) { throw 'Could not inspect village source save.' }
    $worldLine = $info | Select-String '^world\s+.*\(([0-9a-f]{32})\)$' | Select-Object -First 1
    if (-not $worldLine) { throw 'Village source has no world identity.' }
    $worldId = $worldLine.Matches[0].Groups[1].Value
    $copyDirectory = Join-Path $run ('worlds\' + $worldId)
    New-Item -ItemType Directory -Force -Path $copyDirectory | Out-Null
    Copy-Item -LiteralPath $Snapshot -Destination $copyDirectory
    $info | Set-Content (Join-Path $run 'source-save-info.txt')
    if ($Scenario -eq 'Upkeep') {
        if (-not $PSBoundParameters.ContainsKey('Zoom')) { $Zoom=1000 }
        $arguments += @('-TCEDemo','-TCEDemoLoad','-TCEDemoExit',"-TCEDemoFocusX=$($focus[0])","-TCEDemoFocusY=$($focus[1])","-TCEDemoZoom=$Zoom","-TCEDemoImage=M3Upkeep-$RepairPhase.png","-TCEObserveBuilding=$repairTarget")
        if ($RepairPhase -eq 'resumed') { $arguments += "-TCEDemoUntil=$($repairEvidence.minute)" }
        else { $arguments += '-TCEDemoSnapshot' }
    } elseif ($Scenario -eq 'Rebuild') {
        if (-not $PSBoundParameters.ContainsKey('Zoom')) { $Zoom=1800 }
        $culture = [Globalization.CultureInfo]::InvariantCulture
        $arguments += @('-TCEDemo','-TCEDemoLoad','-TCEDemoExit',
            "-TCEDemoFocusX=$($rebuildReceipt.focus_x.ToString($culture))",
            "-TCEDemoFocusY=$($rebuildReceipt.focus_y.ToString($culture))",
            "-TCEDemoZoom=$Zoom","-TCEDemoImage=M3Rebuild-$RebuildPhase.png",
            "-TCEObserveBuilding=$($rebuildReceipt.building)")
        if ($RebuildPhase -eq 'resumed') { $arguments += "-TCEDemoUntil=$($rebuildReceipt.minute)" }
        else { $arguments += '-TCEDemoSnapshot' }
    } elseif ($Scenario -in @('Village','Actions')) {
        # Overview selects the first plot and cancels the tracked resident.
        # Explicit coordinates still give a fixed camera with a selected panel.
        if (!$FocusPerson) { $arguments += '-TCEDemoOverview' }
        $arguments += @('-TCEDemo','-TCEDemoLoad','-TCEDemoExit',"-TCEDemoZoom=$Zoom","-TCEDemoImage=M3$Scenario.png")
        if ($AdvanceBeforeActions) {
            $initial = [regex]::Match(($info -join "`n"),'sim time\s+.*\(minute (\d+)\)')
            if (!$initial.Success) { throw 'Missing start time for advance.' }
            $requestedMinute = [long]$initial.Groups[1].Value + $AdvanceBeforeActions
            $arguments += @('-TCEDemoDetailedAdvance',"-TCEDemoUntil=$requestedMinute",'-TCEDemoRun',"-TCEDemoRate=$LiveRate")
        }
        elseif ($LiveSnapshot) { $arguments += @('-TCEDemoSnapshot','-TCEDemoRun',"-TCEDemoRate=$LiveRate") }
        elseif ($FreezeSnapshot) { $arguments += '-TCEDemoSnapshot' }
        else {
            $arguments += @('-TCEDemoRun','-TCEDemoDays=1','-TCEDemoHour=13')
            if ($Scenario -eq 'Village') { $arguments += '-TCEDemoDetailedAdvance' }
        }
    }
    $marker = 'TCE_DEMO_FRAME_MS'
}
if ($Scenario -eq 'M3') {
    Push-Location (Join-Path $root 'kernel')
    try {
        cargo run --locked --profile dll -p civ-sim --example m3_visual_fixture --target-dir "$root\unreal\Intermediate\Kernel" -- $run
        if ($LASTEXITCODE -ne 0) { throw 'Kernel M3 fixture failed.' }
    } finally { Pop-Location }
    $arguments += @('-TCEM3','-TCEM3Daylight',"-TCEM3FixtureDir=$run")
    $marker = 'TCE_M3_OK'
}
if ($Require1440p) {
    if (-not ($arguments -like '-TCEDemoImage=*')) { throw 'Require1440p needs a scenario with a screenshot.' }
    # Windowed Unreal can silently clamp a requested size to the desktop work area.
    $arguments += '-ForceRes'
}
$started = Get-Date
$quotedArguments = $arguments | ForEach-Object { '"' + $_ + '"' }
$occupied = $null
try {
    if ($RequirePanelRetry) {
        $occupied = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 54080)
        $occupied.ExclusiveAddressUse = $true
        $occupied.Start()
    }
    $process = Start-Process -FilePath $exe -ArgumentList $quotedArguments -WindowStyle Hidden -PassThru
    try {
        Wait-Process -Id $process.Id -Timeout $TimeoutSeconds -ErrorAction Stop
    } catch {
        Stop-Process -Id $process.Id -ErrorAction SilentlyContinue
        throw "Unreal $Scenario exceeded $TimeoutSeconds seconds. Inspect $log."
    }
} finally {
    if ($occupied) { $occupied.Stop() }
}
$process.Refresh()
if ($RecordFrames -and @(Get-ChildItem -LiteralPath $frames.FullName -Filter 'frame*.jpg').Count -lt 2) {
    throw "The $Scenario run did not record two distinct frames."
}
if (Test-Path -LiteralPath $log) { Copy-Item -LiteralPath $log -Destination (Join-Path $run "$name.log") }
if ($process.ExitCode -ne 0 -or -not (Test-Path $log)) { throw "Unreal $Scenario failed. Inspect $log." }
if ((Get-Item $log).LastWriteTime -lt $started -or -not (Select-String -Path $log -Pattern $marker -Quiet)) {
    throw "Unreal did not confirm $Scenario. Inspect $log."
}
# UE's graceful Windows main loop can return zero after RequestExitWithStatus(false,1).
# A terminal failure in the log must therefore fail every positive scenario as well.
if ($Scenario -ne 'MissingSave' -and (Select-String -Path $log -Pattern 'TCE_DEMO_LOAD_FAILED' -Quiet)) { throw 'Unreal could not load the requested world.' }
if ($Scenario -ne 'MissingSave') {
    $lightingMode = if ($AtmosphericLighting) { 'atmospheric' } else { 'legacy' }
    if (-not (Select-String -Path $log -Pattern "TCE_LIGHTING mode=$lightingMode " -Quiet) -or
        -not (Select-String -Path $log -Pattern 'TCE_ATMOSPHERE registered=1 visible=1 render_state=1' -Quiet)) {
        throw 'Requested lighting rig or atmosphere was not initialized.'
    }
    if ($AtmosphericLighting -and -not (Select-String -Path $log -Pattern 'TCE_ATMOSPHERE .*realtime_sky=1' -Quiet)) {
        throw 'Atmospheric lighting requires real-time sky capture.'
    }
}
if ($Scenario -eq 'MissingSave' -and (Select-String -Path $log -Pattern 'TCE_DEMO_FRAME_MS|TCE_DEMO_SCENE' -Quiet)) { throw 'The missing-save check unexpectedly rendered a world.' }
if ($Scenario -eq 'M3' -and -not (Select-String -Path $log -Pattern 'TCE_BUILDING_GROUND_OK' -Quiet)) {
    throw 'The standing roof did not follow the test fill and the restored terrain.'
}
if ($Scenario -eq 'M3') {
    if (!(Select-String -Path $log -Pattern 'TCE_FOLDS_OK cutaway=8 failed=0 restored=8' -Quiet)) {
        throw 'Folded thatch did not follow cutaway, failure and repair.'
    }
    $rise = Select-String -Path $log -Pattern 'TCE_INFILL_GROUND_OK phase=6 checked=[1-9]\d* raised=[1-9]' | Select-Object -Last 1
    $restore = Select-String -Path $log -Pattern 'TCE_INFILL_GROUND_OK phase=7 checked=[1-9]\d* raised=0 ' | Select-Object -Last 1
    if (!$rise -or !$restore) { throw 'Earthen surfaces did not follow the test fill and restoration.' }
    Write-Host $rise.Line
    Write-Host $restore.Line
}
if ($InspectSite) {
    $view = Select-String -Path $log -Pattern "TCE_INSPECT_OK id=$InspectSite " | Select-Object -Last 1
    if (!$view -or (Select-String -Path $log -Pattern 'TCE_INSPECT_FAILED|TCE_INTERIOR_FLOOR_FAILED' -Quiet)) {
        throw "Could not verify site $InspectSite and surrounding roofs."
    }
    if ($checkFirm) {
        $firm = Select-String -Path $log -Pattern "TCE_FIRM_OK site=$InspectSite firm=$ExpectedFirm " | Select-Object -Last 1
        if (!$firm -or ($PSBoundParameters.ContainsKey('ExpectedFirmHands') -and $firm.Line -notmatch " hands=$ExpectedFirmHands ") -or
            ($PSBoundParameters.ContainsKey('ExpectedFixedToolKinds') -and $firm.Line -notmatch " equipment=$ExpectedFixedToolKinds ")) {
            throw "Unexpected activity for firm $ExpectedFirm at $InspectSite. $firm"
        }
        Write-Host $firm.Line
    }
    if ($TraceMaker) {
        $makerPanel = Select-String -Path $log -Pattern 'TCE_PANEL_PERSON id=(\d+) epoch=' | Select-Object -Last 1
        if (!$makerPanel -or [uint64]$makerPanel.Matches[0].Groups[1].Value -ne $TraceMaker) {
            throw "The workshop inspector did not select maker $TraceMaker. $makerPanel"
        }
        Write-Host $makerPanel.Line
        $stroke = Select-String -Path $log -Pattern "TCE_CRAFT_OK person=$TraceMaker site=$InspectSite " | Select-Object -Last 1
        if (!$stroke -or (Select-String -Path $log -Pattern 'TCE_CRAFT_FAILED' -Quiet)) {
            throw "No verified two-handed work at site $InspectSite by person $TraceMaker."
        }
        Write-Host $stroke.Line
        $core = Select-String -Path $log -Pattern "TCE_CORE_OK person=$TraceMaker " | Select-Object -Last 1
        if (($RequireToolstone -and !$core) -or (Select-String -Path $log -Pattern 'TCE_CORE_FAILED' -Quiet)) {
            throw "No verified flint contact for resident $TraceMaker."
        }
        if ($checkStoneMass) {
            $grams = 0
            if ($core) {
                if ($core.Line -notmatch ' kg=0\.(\d{3}) ') { throw 'Missing or invalid toolstone mass.' }
                $grams = [int]$Matches[1]
            }
            if ($grams -ne $ExpectedToolstoneGrams) {
                throw "Expected $ExpectedToolstoneGrams g of visible toolstone, saw $grams g."
            }
        }
        if ($core) { Write-Host $core.Line }
    }
    if ($RequireInteriorFloor -and !(Select-String -Path $log -Pattern "TCE_INTERIOR_FLOOR_OK building=$InspectSite " -Quiet)) {
        throw "No fitted floor for inspected site $InspectSite."
    }
    if ($RequireFloorAdvance) {
        $measurements = @(Select-String -Path $log -Pattern "TCE_INTERIOR_FLOOR_OK building=$InspectSite area_m2=([0-9.]+) ")
        $start = Select-String -Path $log -Pattern "TCE_BUILDING_STATE id=$InspectSite stage=[0-4] " | Select-Object -First 1
        $finish = Select-String -Path $log -Pattern "TCE_BUILDING_STATE id=$InspectSite stage=5 " | Select-Object -First 1
        if (!$start -or !$finish -or $measurements.Count -lt 2 -or
            $start.LineNumber -ge $measurements[0].LineNumber -or $measurements[0].LineNumber -ge $finish.LineNumber -or
            $measurements[-1].LineNumber -le $finish.LineNumber -or $view.Line -notmatch ' stage=5 .* roofed=1 ') {
            throw "Site $InspectSite did not progress from an unfinished floor to a finished cutaway."
        }
        $areas = @($measurements | ForEach-Object {
            [double]::Parse($_.Matches[0].Groups[1].Value,[Globalization.CultureInfo]::InvariantCulture)
        })
        if ($areas[0] -le 0 -or $areas[-1] -le $areas[0] + 0.001) {
            throw "Expected an increase in installed area at site $InspectSite. Found $areas."
        }
        Write-Host "Installed floor at site $InspectSite grew from $($areas[0]) to $($areas[-1]) m²."
    }
    if ($RequireSectorAdvance) {
        # A new board index or a larger village-wide wedge count can come
        # from another house. Pair each assigned roof with its own revision.
        $before = $null
        $after = $null
        $sector = $null
        $aligned = $false
        $accessOK = $false
        $pattern = "TCE_BUILDING_STATE id=$InspectSite |TCE_ROUND_WORK building=$InspectSite |TCE_ROUND_ACCESS_|TCE_BUILDING_BATCH_"
        foreach ($event in (Select-String -Path $log -Pattern $pattern)) {
            $line = $event.Line
            if ($line -match "TCE_BUILDING_STATE id=$InspectSite ") {
                $sector = $null
                $aligned = $false
                $accessOK = $false
                if ($line -match ' stage=3 state=0 progress=(\d+\.\d+)') {
                    $fraction = [double]::Parse($Matches[1],[cultureinfo]::InvariantCulture)
                    # Six decimal places in the log. Ignore ambiguous boundaries.
                    $count = $fraction * 16
                    if ([math]::Abs($count - [math]::Round($count)) -gt 0.00001) {
                        $sector = [math]::Floor($count)
                    }
                }
            } elseif ($line -match 'TCE_ROUND_WORK ') {
                $aligned = $line -match ' aligned=1 reachable=1 shared_cut=1'
            } elseif ($line -match 'TCE_ROUND_ACCESS_') {
                $accessOK = $line -match 'TCE_ROUND_ACCESS_OK bays=[1-9]'
            } elseif ($line -match 'TCE_BUILDING_BATCH_') {
                if ($line -match 'TCE_BUILDING_BATCH_OK ' -and $aligned -and $accessOK -and $sector -ge 2 -and $sector -lt 16) {
                    if ($null -eq $before) { $before = $sector }
                    if ($sector -gt $before) { $after = $sector }
                }
                $sector = $null
            }
        }
        if (!$after -or (Select-String -Path $log -Pattern 'TCE_ROUND_ACCESS_FAILED' -Quiet) -or
            !(Select-String -Path $log -Pattern 'TCE_SITE_SYNC paired=[1-9]\d* expired=0 matching=1' -Quiet)) {
            throw "No verified advance between reachable shared roof sectors at site $InspectSite."
        }
        Write-Host "Site $InspectSite advanced from $before to $after installed sectors with shared access."
    }
    if ($RequireOccupiedSeam) {
        # Consecutive engine frames only. The log frame prefix wraps at 1000.
        $stances = @{}
        $stable = 0
        $maxCm = 0.0
        foreach ($event in (Select-String -Path $log -Pattern 'TCE_SEAM_')) {
            if ($event.Line -notmatch "\]\[\s*(\d+)\].*TCE_SEAM_STANCE site=$InspectSite person=(\d+) paid=(\d+) cm=([0-9.,-]+)") {
                throw "Invalid occupied roof sample at $InspectSite"
            }
            $tick = [int]$Matches[1]
            $worker = $Matches[2]
            $paid = [int]$Matches[3]
            [double[]]$xyz = $Matches[4].Split(',')
            if ($xyz.Count -ne 9) { throw "Missing board or foot at $InspectSite" }
            $last = $stances[$worker]
            if ($last -and $tick -eq (($last.Tick + 1) % 1000) -and $paid -gt $last.Paid) {
                foreach ($offset in 0,3,6) {
                    $sum = 0.0
                    foreach ($axis in 0..2) {
                        $i = $offset + $axis
                        $sum += [math]::Pow($xyz[$i] - $last.Xyz[$i], 2)
                    }
                    $maxCm = [math]::Max($maxCm, [math]::Sqrt($sum))
                }
                $stable++
            }
            $stances[$worker] = @{ Tick=$tick; Paid=$paid; Xyz=$xyz }
        }
        if (!$stable -or $maxCm -gt 0.1) { throw "Occupied seam at $InspectSite had $stable transitions, drift $maxCm cm" }
        Write-Host "Occupied seam at $InspectSite held across $stable worker transitions, drift $maxCm cm."
    }
    $fields = @{ ExpectedFirm='firm'; ExpectedRelatedSite='related'; ExpectedSiteStage='stage'; ExpectedWorkPlaces='places' }
    foreach ($key in $fields.Keys) {
        if ($PSBoundParameters.ContainsKey($key) -and $view.Line -notmatch " $($fields[$key])=$($PSBoundParameters[$key]) ") {
            throw "$key differs from the observed site. $($view.Line)"
        }
    }
    Write-Host $view.Line
}
if ($Scenario -eq 'M3' -and -not (Select-String -Path $log -Pattern 'TCE_CROWN_OK cutaway=restored failed=absent repaired=exact' -Quiet)) {
    throw 'Round roof crown did not follow cutaway, failure and repair.'
}
if ($RequireSiteVerification) {
    $checkedSites = @(Select-String -Path $log -Pattern 'TCE_SITE_VERIFY bytes=(\d+) epoch=\d+ correlation=([1-9]\d*) buildings=1 ms=[\d.]+')
    $siteTotals = Select-String -Path $log -Pattern 'TCE_SITE_REPLIES received=(\d+) assembled=(\d+) skipped=(\d+) timed_out=0 overtaken=0' | Select-Object -Last 1
    if (!$checkedSites.Count -or !$siteTotals -or
        (Select-String -Path $log -Pattern 'TCE_SITE_VERIFY rejected|TCE_SITE_TIMEOUT' -Quiet) -or
        !(Select-String -Path $log -Pattern 'TCE_SITE_SYNC paired=\d+ expired=0 matching=1' -Quiet)) {
        throw 'Expected a verified large site refresh with no lost or expired geometry.'
    }
    $totals = $siteTotals.Matches[0].Groups
    $lastSite = [uint64]0
    foreach ($check in $checkedSites) {
        $fields = $check.Matches[0].Groups
        if ([int]$fields[1].Value -lt 1MB -or [uint64]$fields[2].Value -le $lastSite) {
            throw 'Unexpected packet size or out-of-order site refresh.'
        }
        $lastSite = [uint64]$fields[2].Value
        Write-Host $check.Line
    }
    if ([int]$totals[1].Value -ne ([int]$totals[2].Value + [int]$totals[3].Value) -or
        [int]$totals[1].Value -lt $checkedSites.Count) {
        throw 'Site responses did not reconcile with assembly and coalescing counts.'
    }
}
if ($ValidateBuildingBatches) {
    if ($RequireRoundAccess) {
        $access = Select-String -Path $log -Pattern 'TCE_ROUND_ACCESS_OK bays=[1-9]\d* diverted=[1-9]' | Select-Object -Last 1
        if (!$access -or (Select-String -Path $log -Pattern 'TCE_ROUND_ACCESS_FAILED' -Quiet)) {
            throw 'Expected round roof platforms including a diversion around a doorway.'
        }
        Write-Host $access.Line
    }
    $cones = Select-String -Path $log -Pattern 'TCE_CONES_OK whole=(\d+) profiles=(\d+) pitches=(\d+) eaves=(\d+)' | Select-Object -Last 1
    if (!$cones -or (Select-String -Path $log -Pattern 'TCE_CONES_FAILED' -Quiet)) {
        throw 'Round roof dimensions, apex cover or wear did not match the installed geometry.'
    }
    Write-Host $cones.Line
    if (Select-String -Path $log -Pattern 'TCE_BUILDING_BATCH_FAILED' -Quiet) {
        throw 'Building batch, frame order or surface values did not match the kernel assembly.'
    }
    if (!(Select-String -Path $log -Pattern 'TCE_BUILDING_BATCH_OK instances=[1-9]' -Quiet)) {
        throw 'No nonempty building batch was verified. Check for installed parts in the selected save.'
    }
}
if ($MinimumOccupiedHomes) {
    $district = Select-String -Path $log -Pattern 'TCE_NEIGHBORHOOD radius_m=40 x=([\d.]+) y=([\d.]+) covered=(\d+) occupied=(\d+) residents=(\d+)' | Select-Object -Last 1
    $start = Select-String -Path $log -Pattern 'TCE_DEMO_START target=\d+ minute=(\d+)' | Select-Object -Last 1
    $finish = Select-String -Path $log -Pattern 'TCE_DEMO_ENVIRONMENT .* minute=(\d+)' | Select-Object -Last 1
    $sample = Select-String -Path $log -Pattern 'TCE_DEMO_FRAME_MS mean=[\d.]+ p99=([\d.]+) samples=(\d+)' | Select-Object -Last 1
    if (!$district -or !$start -or !$finish -or !$sample -or
        [long]$finish.Matches[0].Groups[1].Value -le [long]$start.Matches[0].Groups[1].Value -or
        !(Select-String -Path $log -Pattern 'TCE_SITE_SYNC paired=\d+ expired=0 matching=1' -Quiet) -or
        !(Select-String -Path $log -Pattern 'TCE_HOME_SLEEP .* overflow=0 sleep_overflow=0 ' -Quiet)) {
        throw "Missing live, synchronized neighborhood evidence or residents without room. Inspect $log."
    }
    $xMetres,$yMetres,$covered,$occupied,$residents = $district.Matches[0].Groups[1..5] | ForEach-Object {
        [double]::Parse($_.Value,[Globalization.CultureInfo]::InvariantCulture)
    }
    $p99 = [double]::Parse($sample.Matches[0].Groups[1].Value,[Globalization.CultureInfo]::InvariantCulture)
    if ([math]::Abs($xMetres-$FocusX) -gt 0.1 -or [math]::Abs($yMetres-$FocusY) -gt 0.1 -or
        $occupied -lt $MinimumOccupiedHomes -or $occupied -gt $covered -or $residents -lt $occupied) {
        throw "Expected at least $MinimumOccupiedHomes occupied, roofed homes near $FocusX, $FocusY. $($district.Line)"
    }
    if ([int]$sample.Matches[0].Groups[2].Value -lt 100 -or ($MaxNeighborhoodP99Ms -and $p99 -gt $MaxNeighborhoodP99Ms)) {
        throw "Insufficient frames or neighborhood p99 budget exceeded. $($sample.Line)"
    }
    Write-Host $district.Line
}
if ($CheckThatchBuilding) {
    $ridges = @(Select-String -Path $log -Pattern "TCE_THATCH_FOLD id=$CheckThatchBuilding bays=(\d+) folds=(\d+) length_cm=([0-9.]+)")
    if (!$ridges.Count) { throw "No thatch at building $CheckThatchBuilding." }
    $ridge = $ridges[-1]
    if (!$ridge -or [int]$ridge.Matches[0].Groups[2].Value -ne $ExpectedFolds -or
        [int]$ridge.Matches[0].Groups[1].Value -lt $ExpectedFolds -or
        ([double]$ridge.Matches[0].Groups[3].Value -gt 0) -ne ($ExpectedFolds -gt 0)) {
        throw "Incorrect folded thatch at building $CheckThatchBuilding."
    }
    if ($RequireFoldAdvance) {
        $initial = [double]$ridges[0].Matches[0].Groups[3].Value
        $previous = $initial
        foreach ($step in $ridges) {
            $lengthCm = [double]$step.Matches[0].Groups[3].Value
            if ($lengthCm -lt $previous) { throw 'Installed fold shrank during construction.' }
            $previous = $lengthCm
        }
        if ($previous -le $initial) { throw 'Folded ridge did not advance.' }
    }
    Write-Host $ridge.Line
}
if ($RequirePartialRoof) {
    $strips = @(Select-String -Path $log -Pattern "TCE_ROOF_WORK_OK id=$RequirePartialRoof stage_fraction=([0-9.]+) area_m2=([0-9.]+) total_m2=([0-9.]+) active=[1-9]\d* partial=1")
    if (!$strips.Count) { throw 'No partial covering for the requested building.' }
    $firstArea = $null
    foreach ($strip in $strips) {
        $fraction, $area, $total = 1..3 | ForEach-Object { [double]$strip.Matches[0].Groups[$_].Value }
        if ($area -le 0 -or $area -ge $total -or [Math]::Abs($area/$total-$fraction) -gt 0.00001) {
            throw 'Presented roof area does not match the kernel labour share.'
        }
        if ($null -eq $firstArea) { $firstArea = $area; $firstTotal = $total; $previousArea = $area }
        if ($RequireRoofAdvance -and ($area -lt $previousArea -or $total -ne $firstTotal)) {
            throw 'Roof work regressed or the design changed during the measured build.'
        }
        $previousArea = $area
    }
    if ($RequireRoofAdvance -and $area -le $firstArea) { throw 'Roof work did not advance.' }
    Write-Host $strips[-1].Line
    if ($RequireThatchCourses) {
        $lifts = @(Select-String -Path $log -Pattern "TCE_THATCH_COURSES_OK id=$RequirePartialRoof part=(\d+) laid=([1-6]) width_cm=([0-9.]+) eave_cm=([0-9.]+) ridge_cm=([0-9.]+) area_m2=([0-9.]+)")
        if (!$lifts.Count -or (Select-String -Path $log -Pattern 'TCE_THATCH_COURSES_FAILED' -Quiet)) {
            throw 'Missing or invalid partial thatch geometry.'
        }
        $lastLift = @{}
        $advanced = $false
        foreach ($lift in $lifts) {
            $partId = $lift.Matches[0].Groups[1].Value
            $laid,$width,$eave,$ridge,$covered = 2..6 | ForEach-Object { [double]$lift.Matches[0].Groups[$_].Value }
            if ($eave -le $ridge -or $eave -gt $width -or $covered -le 0 -or (($laid -eq 6) -ne ($ridge -gt 0))) {
                throw "Invalid thatch front. $($lift.Line)"
            }
            if ($RequireRoofAdvance -and $lastLift.ContainsKey($partId)) {
                $old = $lastLift[$partId]
                if ($eave -lt $old.Eave -or $ridge -lt $old.Ridge -or $covered -lt $old.Area -or $laid -lt $old.Laid) {
                    throw "Thatch retreated. $($lift.Line)"
                }
                if ($covered -gt $old.Area -and ($eave -gt $old.Eave -or $ridge -gt $old.Ridge)) { $advanced = $true }
            }
            $lastLift[$partId] = @{Eave=$eave; Ridge=$ridge; Area=$covered; Laid=$laid}
        }
        if ($RequireRoofAdvance -and !$advanced) { throw 'No measured advance along a thatch course.' }
        Write-Host $lifts[-1].Line
    }
}
if ($PSBoundParameters.ContainsKey('ExpectedPlatforms')) {
    $platforms = Select-String -Path $log -Pattern 'TCE_WORK_PLATFORMS bays=(\d+) poles=(\d+) boards=(\d+)' | Select-Object -Last 1
    if (-not $platforms -or [int]$platforms.Matches[0].Groups[1].Value -ne $ExpectedPlatforms -or
        [int]$platforms.Matches[0].Groups[2].Value -ne 7*$ExpectedPlatforms -or
        [int]$platforms.Matches[0].Groups[3].Value -ne 2*$ExpectedPlatforms) {
        throw "Unexpected temporary work platforms. Expected $ExpectedPlatforms. $platforms"
    }
    Write-Host $platforms.Line
}
if ($ValidateBuildingBatches) {
    $windows = @(Select-String -Path $log -Pattern 'TCE_WINDOW_OK coated=(\d+) growing=(\d+) returns=(\d+) max_area_error_cm2=([0-9.]+)')
    if (!$windows.Count -or (Select-String -Path $log -Pattern 'TCE_WINDOW_FAILED' -Quiet)) {
        throw 'Missing or inaccurate wall opening geometry.'
    }
    $sawGrowth = $false
    foreach ($sample in $windows) {
        $count,$growing,$returns,$errorCm = 1..4 | ForEach-Object { [double]$sample.Matches[0].Groups[$_].Value }
        if ($growing -gt $count -or $returns -gt 4*$count -or $returns -lt 4*($count-$growing) -or $errorCm -ge .1) {
            throw "Invalid window coating. $($sample.Line)"
        }
        if ($growing) { $sawGrowth = $true }
    }
    if ($RequireGrowingWindow -and !$sawGrowth) { throw 'No partially coated window.' }
    if ($PSBoundParameters.ContainsKey('ExpectedCoatedWindows') -and $count -ne $ExpectedCoatedWindows) {
        throw "Expected $ExpectedCoatedWindows coated openings, saw $count."
    }
    if ($RequireWindowAdvance) {
        # Use a construction-only interval. Count complete coats, since
        # a rising skin may already include all four sides of a window.
        $interval = [regex]::Match((Get-Content -Raw -LiteralPath $log),'(?s)TCE_DEMO_START .*?TCE_DEMO_FRAME_MS ')
        $updates = [regex]::Matches($interval.Value,'TCE_WINDOW_OK coated=(\d+) growing=(\d+) returns=(\d+)')
        if ($updates.Count -lt 2) { throw 'Too few wall updates during measurement.' }
        $initial = [int]$updates[0].Groups[1].Value - [int]$updates[0].Groups[2].Value
        $previous = $initial
        foreach ($update in $updates) {
            $finished = [int]$update.Groups[1].Value - [int]$update.Groups[2].Value
            if ($finished -lt $previous) { throw 'A completed window coat disappeared during construction.' }
            $previous = $finished
        }
        if ($previous -le $initial) { throw 'No window coat finished during measurement.' }
        Write-Host "TCE_WINDOW_ADVANCE_OK complete=$initial..$previous updates=$($updates.Count)"
    }
    Write-Host $windows[-1].Line
}
if ($ExpectedWattle) {
    $weave = (Select-String -Path $log -Pattern 'TCE_WATTLE tiles=' | Select-Object -Last 1).Line
    $pattern = switch ($ExpectedWattle) {
        'Exposed'  { 'tiles=[1-9]\d* enclosed=\d+ coating=0\b' }
        'Coating'  { 'tiles=[1-9]\d* enclosed=\d+ coating=[1-9]' }
        'Enclosed' { 'tiles=0 enclosed=[1-9]\d* coating=0\b' }
    }
    if (!$weave -or $weave -notmatch $pattern) { throw "Expected $ExpectedWattle wattle in the last assembly. $weave" }
    if ($ExpectedWattle -ne 'Exposed' -and
        -not (Select-String -Path $log -Pattern 'TCE_DAUB_WEATHER_OK panels=[1-9]' -Quiet)) {
        throw 'Coated wattle requires actual earthen panels.'
    }
}
if ($RequirePostGrowth) {
    # Use on the early frame-building save. A mixed repair/removal run can
    # legitimately relocate survivors and is checked by batch readback alone.
    $sample = [regex]::Match((Get-Content -Raw -LiteralPath $log),'(?s)TCE_DEMO_START .*?TCE_DEMO_FRAME_MS ')
    $previous = -1
    $growing = 0
    foreach ($row in [regex]::Matches($sample.Value,'TCE_POST_SLOTS count=(\d+) kept=(\d+)')) {
        $count = [int]$row.Groups[1].Value
        $kept = [int]$row.Groups[2].Value
        if ($previous -gt 0 -and $count -gt $previous) {
            if ($kept -ne $previous) { throw "Retained $kept of $previous post slots during growth to $count." }
            ++$growing
        }
        $previous = $count
    }
    if (!$growing) { throw 'No post growth recorded during the measured interval.' }
    Write-Host "TCE_POST_GROWTH_OK steps=$growing final=$previous"
}
if ($PSBoundParameters.ContainsKey('DigStage')) {
    $dig = Select-String -Path $log -Pattern "TCE_DIG_OK stage=$DigStage open=(\d+) filled=(\d+) partial=(\d+) error_cm=([\d.]+)" | Select-Object -Last 1
    $focus = Select-String -Path $log -Pattern "TCE_DIG_FOCUS id=[1-9]\d* stage=$DigStage " | Select-Object -Last 1
    if (!$dig -or !$focus -or (Select-String -Path $log -Pattern 'TCE_DIG_FAILED|TCE_DIG_FOCUS_MISSING' -Quiet)) {
        throw 'No matching terrain-fitted excavation at the requested stage.'
    }
    $open,$filled,$partial,$gap = 1..4 | ForEach-Object { [double]$dig.Matches[0].Groups[$_].Value }
    if (!$open -or ($DigStage -and !$filled) -or (!$DigStage -and !$partial) -or
        $open+$filled -gt 320 -or $gap -gt .01) { throw "Incomplete socket readback. $($dig.Line)" }
    $spoil = Select-String -Path $log -Pattern 'TCE_DIG_SPOIL tips=(\d+) buried=(\d+) triangles=(\d+) detailed=(\d+) coarse=(\d+)' | Select-Object -Last 1
    if (!$spoil) { throw 'Missing uploaded spoil geometry.' }
    $tips,$buried,$triangles,$detailed,$coarse = 1..5 | ForEach-Object { [int]$spoil.Matches[0].Groups[$_].Value }
    if (!$detailed -or $detailed+$coarse -ne $open+$filled -or $triangles -ne 179*$detailed+40*$coarse -or
        !$tips -or $tips -gt 7*$detailed -or $buried -ne 35*$detailed) {
        throw "Excavation detail or soil contact is inconsistent. Inspect $log"
    }
    Write-Host $spoil.Line
    Write-Host $focus.Line
    if ($WatchDig) {
        $hand = Select-String -Path $log -Pattern 'TCE_DIG_HAND_OK person=[1-9]\d* site=[1-9]\d* samples=' | Select-Object -Last 1
        if (!$hand) { throw "Missing excavation stroke. Inspect $log" }
        $worker = [regex]::Match($hand.Line,'person=(\d+)').Groups[1].Value
        if (!(Select-String -Path $log -Pattern "TCE_PANEL_PERSON id=$worker epoch=" -Quiet)) {
            throw "Observer did not select excavator $worker. Inspect $log"
        }
        if ($BlankPanelStart) {
            $retry = @(Select-String -Path $log -Pattern 'TCE_PANEL_RETRY ')
            $ready = Select-String -Path $log -Pattern 'TCE_PANEL_READY retried=1' | Select-Object -First 1
            $selected = Select-String -Path $log -Pattern "TCE_PANEL_PERSON id=$worker epoch=" | Select-Object -Last 1
            if ($retry.Count -ne 1 -or !$ready -or $ready.LineNumber -le $retry[0].LineNumber -or
                $selected.LineNumber -le $ready.LineNumber) {
                throw "Inspector failed to restore the selected worker after one startup retry. Inspect $log"
            }
            Write-Host $ready.Line
        }
        $contact = Select-String -Path $log -Pattern 'TCE_DIG_CONTACT_OK touches=\d+ lifts=\d+ cycles=\d+' | Select-Object -Last 1
        if (!$contact -or (Select-String -Path $log -Pattern 'TCE_DIG_CONTACT_FAILED' -Quiet)) {
            throw "Missing fingertip contact and release. Inspect $log"
        }
        $track = Select-String -Path $log -Pattern 'TCE_DIG_TRACK gaps=0 eye_step_cm=([0-9.]+)' | Select-Object -Last 1
        if (!$track -or [double]::Parse($track.Matches[0].Groups[1].Value,[cultureinfo]::InvariantCulture) -gt 1) {
            throw "Excavation lost contact tracking or shifted the fixed camera. Inspect $log"
        }
        Write-Host $track.Line
        Write-Host $contact.Line
        Write-Host $hand.Line
    }
    Write-Host $dig.Line
}
if ($RequireFramePrefix -or ($FullFrameOrder -and $ValidateBuildingBatches)) {
    $sample = [regex]::Match((Get-Content -Raw -LiteralPath $log),'(?s)TCE_DEMO_START .*?TCE_DEMO_FRAME_MS ')
    $prefixes = [regex]::Matches($sample.Value,'TCE_FRAME_PREFIX frames=(\d+) posts=(\d+) checked=(\d+) matches=(\d+)')
    $assemblies = [regex]::Matches($sample.Value,'TCE_BUILDING_BATCH_OK instances=')
    if (!$prefixes.Count -or $prefixes.Count -ne $assemblies.Count) { throw 'Missing timed frame order checks.' }
    $checkedFrames = 0
    $checkedPosts = 0
    foreach ($row in $prefixes) {
        $frames,$posts,$checked,$ok = 1..4 | ForEach-Object { [int]$row.Groups[$_].Value }
        if (!$ok -or $checked -ne $frames -or ($FullFrameOrder -and ($frames -or $posts))) {
            throw "Frame order disagreement. $($row.Value)"
        }
        $checkedFrames += $frames
        $checkedPosts += $posts
    }
    if ($RequireFramePrefix -and (!$checkedPosts -or !$checkedFrames)) { throw 'No installed post prefix checked.' }
    Write-Host "TCE_FRAME_PREFIX_OK visits=$checkedFrames posts=$checkedPosts batches=$($prefixes.Count)"
}
if ($RequireCoverReuse) {
    $text = Get-Content -Raw -LiteralPath $log
    $sample = [regex]::Match($text,'(?s)TCE_DEMO_START .*?TCE_DEMO_FRAME_MS ')
    $reuses = [regex]::Matches($sample.Value,'TCE_COVER_REUSE plants=([1-9]\d*) plots=\d+ ms=[\d.]+')
    if (!$reuses.Count) { throw 'No remote plot update retained ground cover during the timed run.' }
    $builds = [regex]::Matches($text,'TCE_PCG_SURFACE points=\d+ foliage=(\d+)')
    foreach ($event in $reuses) {
        $prior = $builds | Where-Object { $_.Index -lt ($sample.Index + $event.Index) } | Select-Object -Last 1
        if (!$prior -or $prior.Groups[1].Value -ne $event.Groups[1].Value) { throw 'Ground cover changed during reuse.' }
        Write-Host $event.Value
    }
}
if ($RequireTerrainReuse) {
    $sample = [regex]::Match((Get-Content -Raw -LiteralPath $log),'(?s)TCE_DEMO_START .*?TCE_DEMO_FRAME_MS ')
    $reused = [regex]::Matches($sample.Value,'TCE_TERRAIN_REUSED samples=[1-9]\d*').Count
    $plants = [regex]::Matches($sample.Value,'TCE_PCG_SURFACE ').Count
    $crops = [regex]::Matches($sample.Value,'TCE_FIELDS fields=').Count
    if ($reused -lt 2 -or $plants -ge $reused -or $crops -ge $reused) {
        throw "Expected repeated identical elevations with fewer plant and crop rebuilds. Reused $reused, plants $plants, crops $crops."
    }
    $cache = Select-String -Path $log -Pattern 'TCE_HEIGHT_CACHE hits=[1-9]\d* decoded=[1-9]\d* bytes=[1-9]\d*' | Select-Object -Last 1
    if (!$cache) { throw "No repeated packed elevation was reused. Inspect $log" }
    Write-Host $cache.Line
    Write-Host "TCE_REUSE_OK elevations=$reused plants=$plants crops=$crops"
}
if ($marker -eq 'TCE_DEMO_FRAME_MS') {
    $paths = Select-String -Path $log -Pattern 'TCE_TRIP_PATHS active=(\d+) ready=(\d+) queries=(\d+) largest=(\d+) failed=(\d+)' | Select-Object -Last 1
    if (!$paths) { throw 'Missing observer trip coverage.' }
    $activeTrips, $readyTrips, $tripQueries, $largestQuery, $failedQueries = $paths.Matches[0].Groups[1..5] | ForEach-Object { [int]$_.Value }
    if ($largestQuery -gt 256 -or $failedQueries -or $readyTrips -gt $activeTrips -or
        ($FreezeSnapshot -and $readyTrips -ne $activeTrips) -or
        ($ExpectedActiveTrips -and ($activeTrips -ne $ExpectedActiveTrips -or $tripQueries -lt [Math]::Ceiling($ExpectedActiveTrips / 256.0)))) {
        throw "Invalid trip batching or missing snapshot paths. $($paths.Line)"
    }
    Write-Host $paths.Line
    if ($RequireHearth) {
        $lighting = if ($RequireLitHearth) { 'night=1 fuel=1 lit=1' } else { 'night=[01] fuel=[01] lit=[01]' }
        if ((Select-String -Path $log -Quiet -Pattern 'TCE_HEARTH_\w+_FAILED|Failed to compile Material.*(PackedEarth|HearthFinish)') -or
            !(Select-String -Path $log -Quiet -Pattern "TCE_HEARTH_FIT_OK building=$RequireHearth stones=[1-9]") -or
            !(Select-String -Path $log -Quiet -Pattern "TCE_HEARTH_SIGHT_OK building=$RequireHearth ") -or
            !(Select-String -Path $log -Quiet -Pattern "TCE_HEARTH_VIEW_OK building=$RequireHearth $lighting")) {
            throw "Expected a fitted hearth in building $RequireHearth with matching fuel and lighting."
        }
    }
    if ($RequireFollowMove) {
        $pattern = "TCE_FOLLOW_VIEW id=$FocusPerson moves=(\d+) samples=(\d+) peak_target_cm=([\d.]+) peak_eye_cm=([\d.]+) remaining_cm=([\d.]+) held=(\d+) released=1"
        $view = Select-String -Path $log -Pattern $pattern | Select-Object -Last 1
        if (!$view) { throw 'Missing follow camera measurement.' }
        $fields = $view.Matches[0].Groups
        if ([int]$fields[1].Value -lt 1 -or [int]$fields[2].Value -lt 6 -or
            [double]$fields[3].Value -lt 500 -or [double]$fields[4].Value -gt 180 -or
            [double]$fields[5].Value -gt 1 -or [int]$fields[6].Value -lt 6) {
            throw "Expected a large resident step, smooth travel, a temporary roof cutaway and a settled view. $($view.Line)"
        }
    }
    if ($FocusPerson -and $Scenario -in @('Actions','Village')) {
        if (!(Select-String -Path $log -Pattern "TCE_PANEL_PERSON id=$FocusPerson epoch=" -Quiet)) {
            throw "Resident $FocusPerson was not selected in the inspector."
        }
        if (!$PSBoundParameters.ContainsKey('FocusX') -and
            (Select-String -Path $log -Pattern 'LogInit: Command Line: .* -TCEDemoOverview\b' -Quiet)) {
            throw 'The overview cancelled the requested resident camera.'
        }
    }
    if ($RequireMapCoverage) {
        $edge = Select-String -Path $log -Pattern 'TCE_VIEW_EDGE .*exposed=0 rays=64 ' | Select-Object -Last 1
        if (!$edge) { throw 'Overhead camera could see beyond the rendered terrain.' }
        Write-Host $edge.Line
    }
    $fieldsMode = [int]$CrowdDistanceFields.IsPresent
    if (!(Select-String -Path $log -Pattern "TCE_CROWD_FIELDS enabled=$fieldsMode near_shadows=1" -Quiet)) {
        throw 'Unexpected crowd distance-field mode or missing near shadows.'
    }
    $solar = (Select-String -Path $log -Pattern 'TCE_SOLAR_OK' | Select-Object -Last 1).Line
    if (-not $solar -or (Select-String -Path $log -Pattern 'TCE_SOLAR_FAILED' -Quiet)) {
        throw 'The directional light did not follow the kernel solar day.'
    }
    Write-Host $solar
    $close = Select-String -Path $log -Pattern 'TCE_CLOSE_EXPOSURE zoom=([\d.]+) daylight=([\d.]+) shadow=([\d.]+) enabled=([01])' | Select-Object -Last 1
    if (!$close -or $solar -notmatch ' up=(-?[\d.]+) ') { throw 'Missing close exposure or sun direction.' }
    $up = [Math]::Max(0.0,[double]$Matches[1])
    $distance, $day, $contrast, $enabled = $close.Matches[0].Groups[1..4] | ForEach-Object { [double]$_.Value }
    $smooth = { param($x) $t = [Math]::Min(1.0,[Math]::Max(0.0,[double]$x)); $t*$t*(3-2*$t) }
    $weight = if ($AtmosphericLighting -or $Entrance) { 0.0 } else {
        (1.0 - (& $smooth (($distance - 600)/1200))) * (& $smooth (($up - 0.015)/0.105))
    }
    if ([Math]::Abs($day - $up) -gt 0.0001 -or [Math]::Abs($contrast - (1.0 - 0.36*$weight)) -gt 0.0003 -or
        (!$enabled -and $weight -gt 0.001) -or ($enabled -and ($AtmosphericLighting -or $Entrance -or $up -eq 0))) {
        throw "Unexpected daylight shadow contrast. $($close.Line)"
    }
    Write-Host $close.Line
    if (!$AtmosphericLighting) {
        # Compare the actual sky component to the reported sun and daily rain,
        # using the same frame as the existing solar-direction check.
        $skyPattern = 'TCE_SKY up=(-?[\d.]+) precipitation_mm=([\d.]+) direct=([\d.]+) .* angle=([\d.]+) fill=([\d.]+)'
        $skySample = Select-String -Path $log -Pattern $skyPattern | Select-Object -Last 1
        if (!$skySample) { throw 'Missing daylight and precipitation sample.' }
        $altitude, $rain, $beam, $diameter, $fill = $skySample.Matches[0].Groups[1..5] |
            ForEach-Object { [double]$_.Value }
        $skyCover = $rain/($rain+3.0)
        $openSky = (1.0-$skyCover)*(& $smooth (($up-.14)/.41))
        $expectedFill = 1.8 + .8*$openSky + 2.0*$skyCover*(& $smooth ($up/.32))
        $lowSun = 1.0-(& $smooth ($up/.45))
        $twilight = & $smooth (($altitude+.105)/.18)
        $clear = 5.0*$twilight*($up*(1.0-$lowSun)+.58*$lowSun)
        $expectedBeam = $clear*[math]::Pow(1.0-.88*$skyCover,2)*(1.0-.065*$openSky)
        if ([math]::Abs([math]::Max(0.,$altitude)-$up) -gt .0001 -or
            [math]::Abs($fill-$expectedFill) -gt .001 -or
            [math]::Abs($diameter-(.5357+5*$skyCover*$skyCover)) -gt .001 -or
            [math]::Abs($beam-$expectedBeam) -gt .002) {
            throw "Unexpected daylight or wet-weather lighting. $($skySample.Line)"
        }
        Write-Host $skySample.Line
    }
    if ($RequireDawnSky) {
        if ($solar -notmatch 'minute=([0-9.]+) .*elevation_deg=([-0-9.]+)' -or
            [double]$Matches[1] -ge 720 -or [double]$Matches[2] -le 0 -or [double]$Matches[2] -gt 6) {
            throw 'Dawn test needs a morning sun between 0 and 6 degrees above the horizon.'
        }
    }
}
if (Select-String -Path $log -Pattern 'TCE_PANEL_ERROR' -Quiet) { throw 'Embedded inspector failed. Check TCE_PANEL_ERROR in the session log.' }
if ($RequirePanelRetry) {
    $listen = Select-String -Path $log -Pattern 'TCE_PANEL_LISTEN port=(\d+) attempts=([2-8])\b' | Select-Object -Last 1
    if (!$listen -or !(Select-String -Path $log -Pattern 'TCE_PANEL_STATE:.*"connection":"open"' -Quiet)) {
        throw 'The inspector did not connect after a busy first port.'
    }
    $port = [int]$listen.Matches[0].Groups[1].Value
    if ($port -lt 49152 -or $port -gt 65535 -or $port -eq 54080) { throw 'Unexpected fallback port.' }
    Write-Host $listen.Line
}
if (Select-String -Path $log -Pattern 'invalid ShaderMap|uncooked shader map|Failed to compile Material|Failed to find object.*(/Game/Kit|/Game/LocalAssets|/Game/Vegetation|/Game/Terrain)' -Quiet) { throw 'Cooked materials or kit assets are invalid.' }
if (($Scenario -eq 'Woodland' -or $WoodlandView) -and $WoodlandBudget -gt 0) {
    if (-not (Select-String -Path $log -Pattern 'TCE_WOODLAND trees=[1-9][0-9]* habitat_cells=[1-9]' -Quiet)) { throw 'No kernel-grounded woodland was rendered.' }
    if (-not (Select-String -Path $log -Pattern 'TCE_PANEL_STATE:.*"connection":"open"' -Quiet)) { throw 'Embedded panels did not connect to the kernel.' }
}
if ($Scenario -eq 'Crops') {
    $focus = (Select-String -Path $log -Pattern 'TCE_DEMO_CROP_FOCUS id=' | Select-Object -Last 1).Line
    $revisions = [regex]::Match([string]$focus, 'field_rev=(\d+) snapshot_rev=(\d+)')
    if (-not $revisions.Success -or $revisions.Groups[1].Value -ne $revisions.Groups[2].Value) {
        throw "No field at the requested crop stage matched the paused snapshot. $focus"
    }
    if ($RequireHarvest) {
        $rows = @(Select-String -Path $log -Pattern 'TCE_HARVEST field=(\d+) rev=(\d+) minute=([\d.]+) done=(\d) ripe=(\d) work=([\d.]+) standing=(\d+) cut=(\d+) expected=(\d+) errors=(\d+) moved=(-?\d+)')
        # The simulation can keep advancing while the screenshot and save finish.
        $captureLine = (Select-String -Path $log -Pattern 'TCE_DEMO_FRAME_MS ' | Select-Object -First 1).LineNumber
        $initial = $null
        $advanced = $false
        $lastCut = 0
        $reusedHarvest = $false
        foreach ($row in $rows) {
            if ($row.LineNumber -ge $captureLine) { break }
            $observed = $row
            $g = $row.Matches[0].Groups
            if (!$initial) { $initial = $g }
            if ($g[1].Value -ne $initial[1].Value -or [int]$g[8].Value -lt $lastCut -or
                $g[9].Value -ne $initial[9].Value -or [int]$g[10].Value -or
                ([int]$g[7].Value + [int]$g[8].Value) -ne [int]$g[9].Value) {
                throw "Harvest patches disagree with the focused plot. $($row.Line)"
            }
            $deltaCut = [int]$g[8].Value - $lastCut
            $moved = [int]$g[11].Value
            if ($moved -ge 0 -and ($moved -lt $deltaCut -or $FullFieldRefresh)) {
                throw "Invalid number of moved patches. $($row.Line)"
            }
            if ($deltaCut -gt 0 -and $moved -ge $deltaCut) { $reusedHarvest = $true }
            $lastCut = [int]$g[8].Value
            if ($g[2].Value -ne $initial[2].Value -and [int]$g[8].Value -gt [int]$initial[8].Value -and
                [double]$g[3].Value -gt [double]$initial[3].Value) { $advanced = $true }
        }
        if (!$advanced -or $initial[5].Value -ne '1' -or ![int]$initial[7].Value) {
            throw "No advancing harvest in the focused ripe field. Inspect $log"
        }
        if ($RequireHarvestReuse -and !$reusedHarvest) { throw "No incremental cut. Inspect $log" }
        Write-Host $rows[0].Line
        Write-Host $observed.Line
    }
    $quadChecks = Select-String -Path $log -Pattern 'TCE_CROP_QUADS samples=(\d+) reused=(\d+) checked=(\d+) errors=(\d+)'
    $quadSamples = 0
    foreach ($row in $quadChecks) {
        $values = $row.Matches[0].Groups
        $used = [int]$values[2].Value
        if ([int]$values[4].Value -ne 0 -or [int]$values[3].Value -ne $used -or
            $used -gt [int]$values[1].Value) { throw "Invalid rendered ground reuse. $($row.Line)" }
        $quadSamples += [int]$values[1].Value
    }
    if (!$quadSamples) { throw "No crop terrain samples were checked." }
    Write-Host ($quadChecks | Select-Object -Last 1).Line
    $cropLine = (Select-String -Path $log -Pattern 'TCE_DEMO_CROPS' | Select-Object -Last 1).Line
    if (Select-String -Path $log -Pattern 'TCE_DEMO_CROP_FOCUS_MISSING' -Quiet) { throw "No field in the requested $ExpectedCropStage stage was available to inspect." }
    $counts = [regex]::Matches($cropLine,'(seedlings|leafy|headed|stubble)=(\d+)')
    $total = ($counts | ForEach-Object { [int]$_.Groups[2].Value } | Measure-Object -Sum).Sum
    if ($counts.Count -ne 4 -or $total -le 0 -or $total -gt 20000) { throw 'Crops must have four reported stages and 1-20000 total patches.' }
    $contact = Select-String -Path $log -Pattern 'TCE_CROP_CONTACT_OK patches=(\d+) tilted=(\d+) samples=(\d+) centre_cm=([\d.]+) flat_cm=([\d.]+) fitted_cm=([\d.]+)' | Select-Object -Last 1
    if (!$contact -or (Select-String -Path $log -Pattern 'TCE_CROP_CONTACT_FAILED' -Quiet)) {
        throw 'Missing or invalid crop root contact measurements.'
    }
    $rim = Select-String -Path $log -Pattern 'TCE_CROP_MARGIN_OK border=(\d+) inside=(\d+) cut=(\d+) error=([\d.]+)' | Select-Object -Last 1
    if (!$rim -or (Select-String -Path $log -Pattern 'TCE_CROP_MARGIN_FAILED' -Quiet)) {
        throw 'Missing or invalid crop margin measurements.'
    }
    $m = $rim.Matches[0].Groups
    $cutCount = [int]($counts | Where-Object { $_.Groups[1].Value -eq 'stubble' }).Groups[2].Value
    if ([int]$m[1].Value + [int]$m[2].Value + [int]$m[3].Value -ne $total -or
        [int]$m[3].Value -ne $cutCount -or [double]$m[4].Value -ge .001 -or
        ($RequireCropMargin -and (![int]$m[1].Value -or ![int]$m[2].Value))) {
        throw "Expected all standing and cut sites to match their plot margins. $($rim.Line)"
    }
    Write-Host $rim.Line
    $fit = $contact.Matches[0].Groups
    if ([int]$fit[1].Value -ne $total -or [int]$fit[3].Value -ne 9*$total -or
        ([double]$fit[5].Value -gt .05 -and ([int]$fit[2].Value -eq 0 -or [double]$fit[6].Value -ge [double]$fit[5].Value))) {
        throw "Expected all root planes to be checked and improved contact on uneven soil. $($contact.Line)"
    }
    $relief = Select-String -Path $log -Pattern 'TCE_CROP_RELIEF samples=(\d+) mean_cm=([\d.]+) peak_cm=([\d.]+)' | Select-Object -Last 1
    if (!$relief -or [int]$relief.Matches[0].Groups[1].Value -ne 25*$total) {
        throw "Missing within-patch soil measurements. Inspect $log."
    }
    Write-Host $relief.Line
    Write-Host $contact.Line
    $wind = (Select-String -Path $log -Pattern 'TCE_CROP_WIND_OK' | Select-Object -Last 1).Line
    if (-not $wind -or (Select-String -Path $log -Pattern 'TCE_CROP_WIND_FAILED' -Quiet)) {
        throw 'Crop material wind, cut stems or root heights disagree with the displayed field.'
    }
    Write-Host $wind
    if (-not (Select-String -Path $log -Pattern 'TCE_CROP_WATER_OK samples=[1-9]' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_CROP_WATER_FAILED' -Quiet)) {
        throw 'Planted height or material water supply differs from the kernel field.'
    }
    if ($ExpectedCropStage -ne 'Any' -and -not ($cropLine -match "$ExpectedCropStage=[1-9][0-9]*")) {
        throw "No $ExpectedCropStage patches in the lived $CropDays-day crop world: $cropLine"
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_PANEL_STATE:.*"connection":"open"' -Quiet)) { throw 'Crop inspector did not connect.' }
    if ($ValidateFoliage -and (-not (Select-String -Path $log -Pattern 'TCE_FIELD_WATER_OK vertices=[1-9]' -Quiet) -or
        -not (Select-String -Path $log -Pattern 'TCE_FIELD_CONTACT_OK fields=[1-9]' -Quiet) -or
        -not (Select-String -Path $log -Pattern 'TCE_FIELD_STAGE_OK .* (sown|reaped)=[1-9]' -Quiet) -or
        -not (Select-String -Path $log -Pattern 'TCE_FIELD_COVER_OK vertices=[1-9]' -Quiet) -or
        -not (Select-String -Path $log -Pattern 'TCE_FIELD_MARGIN_OK vertices=[1-9]' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_FIELD_(WATER|CONTACT|STAGE|COVER|MARGIN)_FAILED' -Quiet))) { throw 'Field geometry, stage or moisture differs from the terrain and kernel field data.' }
    if ($ValidateFoliage -and $PSBoundParameters.ContainsKey('Zoom')) {
        $extent = if ($Zoom -ge 24000) { 540 } elseif ($Zoom -ge 12000) { 360 } else { 180 }
        $view = Select-String -Path $log -Pattern 'TCE_FIELD_WINDOW radius_m=(\d+) outer_m2=([\d.]+) clusters=(\d+)' | Select-Object -Last 1
        if (!$view -or [int]$view.Matches[0].Groups[1].Value -ne $extent -or
            [int]$view.Matches[0].Groups[3].Value -ne $total) {
            throw "Field surface extent or local crop count disagrees with the camera. Inspect $log"
        }
        $outer = [double]::Parse($view.Matches[0].Groups[2].Value,[cultureinfo]::InvariantCulture)
        if ($outer -gt (4*$extent*$extent-129600)+.01) { throw "Field area exceeds the outer window. Inspect $log" }
        if ($PSBoundParameters.ContainsKey('ExpectedFieldArea')) {
            $surface = Select-String -Path $log -Pattern 'TCE_FIELD_CONTACT_OK .* area_m2=([\d.]+)' | Select-Object -Last 1
            if (!$surface -or [math]::Abs([double]::Parse($surface.Matches[0].Groups[1].Value,
                    [cultureinfo]::InvariantCulture) - $ExpectedFieldArea) -gt .01) {
                throw "Crop surface differs from the expected $ExpectedFieldArea square metres. Inspect $log"
            }
        }
        Write-Host $view.Line
    }
    Write-Host $cropLine
}
if ($Scenario -eq 'GroundCover' -or $PSBoundParameters.ContainsKey('GrassBudget')) {
    $cover = (Select-String -Path $log -Pattern 'TCE_PCG_SURFACE' | Select-Object -Last 1).Line
    $match = [regex]::Match($cover,'points=(\d+) foliage=(\d+).*budget=(\d+)')
    if (-not $match.Success -or [int]$match.Groups[1].Value -gt [int]$match.Groups[3].Value -or
        [int]$match.Groups[2].Value -gt [int]$match.Groups[3].Value) { throw 'Ground cover exceeded its candidate or instance budget.' }
    if ($GrassBudget -eq 0) {
        if ([int]$match.Groups[2].Value -ne 0) { throw 'Disabled ground cover still has instances.' }
    } elseif ([int]$match.Groups[2].Value -eq 0) { throw 'No ground cover was rendered.' }
    if ($PSBoundParameters.ContainsKey('GrassBudget') -and [int]$match.Groups[3].Value -ne $GrassBudget) { throw 'Requested grass budget was not applied.' }
    if (-not (Select-String -Path $log -Pattern 'TCE_PANEL_STATE:.*"connection":"open"' -Quiet)) { throw 'Ground-cover inspector did not connect.' }
    Write-Host $cover
}
if ($FreezeSnapshot -or $LiveSnapshot -or $Scenario -eq 'Village') {
    $sourceMinute = [regex]::Match(($info -join "`n"),'sim time\s+.*\(minute (\d+)\)').Groups[1].Value
    $environment = (Select-String -Path $log -Pattern 'TCE_DEMO_ENVIRONMENT' | Select-Object -Last 1).Line
    $renderedMinute = [regex]::Match([string]$environment,'minute=(\d+)').Groups[1].Value
    if (-not $sourceMinute -or -not $renderedMinute) { throw "Missing source or rendered time for $Scenario." }
    if ($FreezeSnapshot) {
        if ($renderedMinute -ne $sourceMinute) { throw "Frozen $Scenario advanced or loaded a different snapshot." }
    } elseif ($LiveSnapshot) {
        $start = Select-String -Path $log -Pattern 'TCE_DEMO_START target=(\d+) minute=(\d+)' | Select-Object -First 1
        $expectedStart = [long]$sourceMinute + $AdvanceBeforeActions
        if (-not $start -or [long]$start.Matches[0].Groups[1].Value -ne $expectedStart -or
            [long]$start.Matches[0].Groups[2].Value -ne $expectedStart -or [long]$renderedMinute -le $expectedStart) {
            throw "Live actions did not start at minute $expectedStart and advance."
        }
    } else {
        # The village run requests the next day at 13:00 and keeps playing.
        $targetMinute = [long]$sourceMinute - ([long]$sourceMinute % 1440) + 1440 + 13*60
        $start = (Select-String -Path $log -Pattern 'TCE_DEMO_START target=(\d+) minute=(\d+)' | Select-Object -First 1)
        if (-not $start -or [long]$start.Matches[0].Groups[1].Value -ne $targetMinute -or
            [long]$start.Matches[0].Groups[2].Value -ne $targetMinute) {
            throw "Village did not start at the requested minute $targetMinute. $start"
        }
        if ([long]$renderedMinute -le $targetMinute) { throw "Village did not advance beyond minute $targetMinute." }
        Write-Host "TCE_VILLAGE_ADVANCE source=$sourceMinute target=$targetMinute rendered=$renderedMinute"
    }
}
if ($Scenario -eq 'Village') {
    if ($FreezeSnapshot) {
        if ($PSBoundParameters.ContainsKey('ExpectedRoundRoofs')) {
            $presentation = (Select-String -Path $log -Pattern 'TCE_DEMO_PRESENTATION' | Select-Object -Last 1).Line
            $roofs = [regex]::Match([string]$presentation, ' roofs=(\d+)\b')
            if (-not $roofs.Success -or [int]$roofs.Groups[1].Value -ne $ExpectedRoundRoofs) {
                throw "Expected $ExpectedRoundRoofs whole round roofs at minute $sourceMinute. $presentation"
            }
            Write-Host $presentation
        }
        if ($PSBoundParameters.ContainsKey('ExpectedFieldArea')) {
            $contact = (Select-String -Path $log -Pattern 'TCE_FIELD_CONTACT_OK' | Select-Object -Last 1).Line
            $area = [regex]::Match([string]$contact, ' area_m2=([0-9.]+)')
            if (-not $area.Success -or [math]::Abs([double]::Parse($area.Groups[1].Value,
                [Globalization.CultureInfo]::InvariantCulture) - $ExpectedFieldArea) -gt 0.01 -or
                -not (Select-String -Path $log -Pattern 'TCE_FIELD_COVER_OK vertices=[1-9]' -Quiet) -or
                -not (Select-String -Path $log -Pattern 'TCE_FIELD_MARGIN_OK vertices=[1-9]' -Quiet) -or
                (Select-String -Path $log -Pattern 'TCE_FIELD_(WATER|CONTACT|STAGE|COVER|MARGIN)_FAILED' -Quiet)) {
                throw "Rendered ground differs from the saved field area. $contact"
            }
            Write-Host $contact
        }
        if ($PSBoundParameters.ContainsKey('ExpectedWildStocks')) {
            $stock = (Select-String -Path $log -Pattern 'TCE_WILD_STOCKS minute=' | Select-Object -Last 1).Line
            $sample = [regex]::Match([string]$stock,
                'minute=(\d+) patch=(\d+),(\d+) patch_m=([\d.]+) poles_kg_ha=([\d.]+) deadwood_kg_ha=([\d.]+)(?: reeds_kg_ha=([\d.]+))?')
            if (-not $sample.Success -or $sample.Groups[1].Value -ne $sourceMinute) {
                throw 'Missing wild stocks for the frozen minute.'
            }
            $culture = [Globalization.CultureInfo]::InvariantCulture
            $side = [double]::Parse($sample.Groups[4].Value, $culture)
            if ($side -le 0 -or [math]::Floor($FocusX / $side) -ne [int]$sample.Groups[2].Value -or
                [math]::Floor($FocusY / $side) -ne [int]$sample.Groups[3].Value) { throw 'Wild stocks came from a different patch.' }
            for ($layer = 0; $layer -lt $ExpectedWildStocks.Count; $layer++) {
                $density = [double]::Parse($sample.Groups[5 + $layer].Value, $culture)
                if ([math]::Abs($density - $ExpectedWildStocks[$layer]) -gt 0.001) { throw "Unexpected wild stock density. $stock" }
            }
            if ($ExpectedWildStocks.Count -eq 3 -and $ValidateFoliage) {
                $habitat = (Select-String -Path $log -Pattern 'TCE_THATCHING_HABITAT_OK' | Select-Object -Last 1).Line
                if (-not $habitat -or (Select-String -Path $log -Pattern 'TCE_THATCHING_HABITAT_FAILED' -Quiet)) {
                    throw 'Thatching grass failed the instance habitat or material check.'
                }
                Write-Host $habitat
            }
            Write-Host $stock
        }
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_DEMO_SOURCE saved_world' -Quiet)) { throw 'Village did not request a saved world.' }
    $scene = (Select-String -Path $log -Pattern 'TCE_DEMO_SCENE' | Select-Object -Last 1).Line
    $people = [regex]::Match($scene,'people=(\d+)').Groups[1].Value
    $buildings = [regex]::Match($scene,'buildings=(\d+)').Groups[1].Value
    if (-not $people -or [int]$people -lt 200 -or -not $buildings -or [int]$buildings -eq 0) { throw 'Village did not render a lived settlement of at least 200 people with buildings.' }
    if (-not (Select-String -Path $log -Pattern 'TCE_PANEL_STATE:.*"connection":"open"' -Quiet)) { throw 'Village inspector did not connect.' }
    Write-Host $scene
}
if ($marker -eq 'TCE_DEMO_FRAME_MS' -or $Scenario -eq 'Spike') {
    if (-not (Select-String -Path $log -Pattern 'TCE_CHANNEL_CONTACT_OK sections=\d+ hidden=0 ' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_CHANNEL_CONTACT_FAILED' -Quiet)) {
        throw 'The installed river mesh does not match the reported depth over the visible bed.'
    }
    if ($Scenario -eq 'Crops' -and $PSBoundParameters.ContainsKey('Zoom') -and
        !(Select-String -Path $log -Pattern 'TCE_CHANNEL_CONTACT_OK .*no_channels=1' -Quiet)) {
        $radius = if ($Zoom -ge 24000) { 540 } elseif ($Zoom -ge 12000) { 360 } else { 96 }
        $survey = Select-String -Path $log -Pattern "TCE_CHANNEL_VIEW radius_m=$radius outer=(\d+) source_hidden_outer=(\d+)" | Select-Object -Last 1
        if (!$survey -or [int]$survey.Matches[0].Groups[2].Value -gt [int]$survey.Matches[0].Groups[1].Value) {
            throw "Channel survey does not match zoom $Zoom. Inspect $log"
        }
        $pixels = if ($radius -eq 540) { 2560 } elseif ($radius -eq 360) { 1920 } else { 768 }
        $maskBuild = Select-String -Path $log -Pattern 'TCE_BANK_BUILD .* side=(\d+)' | Select-Object -Last 1
        if (!$maskBuild -or [int]$maskBuild.Matches[0].Groups[1].Value -ne $pixels) {
            throw "Expected a $pixels square riverbank mask at zoom $Zoom. Inspect $log"
        }
        Write-Host $maskBuild.Line
        Write-Host $survey.Line
    }
    $bank = Select-String -Path $log -Pattern 'TCE_BANK_MASK_OK bed=(\d+) wet=(\d+) margin=(\d+) centres=(\d+)' | Select-Object -Last 1
    if (!$bank -or (Select-String -Path $log -Pattern 'TCE_BANK_MASK_FAILED' -Quiet)) {
        throw 'Missing bank mask or inconsistent material and channel geometry.'
    }
    if ($Scenario -eq 'Woodland' -and (1..4 | Where-Object { [int]$bank.Matches[0].Groups[$_].Value -eq 0 })) {
        throw 'Woodland did not exercise the local wet channel, bank transition and centreline.'
    }
    Write-Host $bank.Line
}
if ($Scenario -in @('Spike','Woodland','Village')) {
    $woodland = (Select-String -Path $log -Pattern 'TCE_WOODLAND trees=' | Select-Object -Last 1).Line
    $match = [regex]::Match($woodland,'trees=(\d+).*candidates=(\d+) visited=(\d+) budget=(\d+)')
    if (-not $match.Success -or [int]$match.Groups[1].Value -gt [int]$match.Groups[4].Value -or
        [int]$match.Groups[2].Value -gt [int]$match.Groups[3].Value -or [int]$match.Groups[3].Value -gt 40804) {
        throw 'Woodland exceeded its candidate or instance bounds.'
    }
    if ($PSBoundParameters.ContainsKey('WoodlandBudget') -and [int]$match.Groups[4].Value -ne $WoodlandBudget) {
        throw 'Requested woodland budget was not applied.'
    }
    if ($WoodlandBudget -eq 0 -and [int]$match.Groups[1].Value -ne 0) { throw 'Disabled woodland still has instances.' }
    if ($Scenario -eq 'Spike' -and -not (Select-String -Path $log -Pattern 'TCE_WOODLAND_STABLE' -Quiet)) {
        throw 'Woodland camera/habitat/clearing check did not finish.'
    }
    Write-Host $woodland
}
if ($Scenario -eq 'Rebuild') {
    $observed = (Select-String -Path $log -Pattern "TCE_BUILDING_STATE id=$($rebuildReceipt.building) " | Select-Object -Last 1).Line
    $state = @{ Standing=0; Damaged=1; Ruin=2 }[[string]$rebuildReceipt.state]
    if ($null -eq $state -or -not $observed -or
        $observed -notmatch "stage=$($rebuildReceipt.stage) state=$state ") {
        throw "Unreal did not display the expected construction state. $observed"
    }
    $progressPattern = "TCE_BUILDING_STATE id=$($rebuildReceipt.building) stage=[0-3] state=[01] "
    if ($RebuildPhase -eq 'resumed' -and -not (Select-String -Path $log -Pattern $progressPattern -Quiet)) {
        throw 'The resumed run never displayed replacement construction before the roof was on.'
    }
    $environment = (Select-String -Path $log -Pattern 'TCE_DEMO_ENVIRONMENT' | Select-Object -Last 1).Line
    $minute = [regex]::Match($environment,'minute=([0-9]+)').Groups[1].Value
    if (-not $minute -or [int64]$minute -ne [int64]$rebuildReceipt.minute) { throw 'Rebuild did not reach the expected saved or resumed minute.' }
    if (-not (Select-String -Path $log -Pattern 'TCE_PANEL_STATE:.*"connection":"open"' -Quiet)) { throw 'Rebuild inspector did not connect.' }
    Write-Host $observed
}
if ($Scenario -eq 'Upkeep') {
    $fit = (Select-String -Path $log -Pattern "TCE_ROOF_FIT id=$repairTarget " | Select-Object -Last 1).Line
    $fitMatch = [regex]::Match($fit,'rafters=([0-9]+) max_outside_cm=([-0-9.]+)')
    if (-not $fitMatch.Success -or [int]$fitMatch.Groups[1].Value -le 0 -or
        [double]::Parse($fitMatch.Groups[2].Value,[Globalization.CultureInfo]::InvariantCulture) -ge 0) {
        throw 'Roof covering does not enclose the rendered rafter bounds.'
    }
    Write-Host $fit
    $repair = (Select-String -Path $log -Pattern "TCE_BUILDING_REPAIR id=$repairTarget " | Select-Object -Last 1).Line
    if ($RepairPhase -eq 'during') {
        # A round covering now uses a grounded seven-pole bay with two boards.
        # Keep the original check on the small scaffold for other components.
        $cover = $workEvidence.repair.group -eq 0x03000700
        $platform = if ($cover) { 'scaffolds=7 boards=2 board=\d+$' } else { 'scaffolds=3 boards=0 board=-1$' }
        $match = [regex]::Match($repair,('group=' + $workEvidence.repair.group +
            ' progress=([0-9.]+).*loss_before=([0-9.]+) loss_presented=([0-9.]+) parts=([0-9]+) ' + $platform))
        if ($cover -and $ValidateBuildingBatches -and
            (!(Select-String -Path $log -Pattern 'TCE_ROUND_ACCESS_OK bays=[1-9]' -Quiet) -or
             (Select-String -Path $log -Pattern 'TCE_ROUND_ACCESS_FAILED' -Quiet))) {
            throw 'The repair boards missed the covering or obstructed access.'
        }
        if (-not $match.Success) { throw 'No rendered repair work platform for the observed building.' }
        $progress = [double]::Parse($match.Groups[1].Value,[Globalization.CultureInfo]::InvariantCulture)
        if ($progress -lt .25 -or $progress -ge 1 -or
            [double]::Parse($match.Groups[3].Value,[Globalization.CultureInfo]::InvariantCulture) -ge
            [double]::Parse($match.Groups[2].Value,[Globalization.CultureInfo]::InvariantCulture) -or [int]$match.Groups[4].Value -le 0) {
            throw 'Repair presentation did not reflect paid progress and renewed surfaces.'
        }
        if ([Math]::Abs($progress - $repairEvidence.repair.progress) -gt 0.00001) { throw 'Rendered progress differs from authoritative work receipt.' }
        Write-Host $repair
    } else {
        if ($RepairPhase -eq 'resumed') {
            # The final authoritative component record is decisive, not an old repair log.
            $component = (Select-String -Path $log -Pattern "TCE_COMPONENT id=$repairTarget group=$($workEvidence.repair.group) " | Select-Object -Last 1).Line
            $repairedAt = [regex]::Match($component,'repaired=([0-9]+)').Groups[1].Value
            if (-not $repairedAt -or [int64]$repairedAt -le [int64]$workEvidence.minute -or $component -notmatch 'repair_group=0$') {
                throw 'The loaded repair did not finish through the running kernel.'
            }
            Write-Host $component
        } elseif ($repair) { throw 'Observed building still displays active upkeep outside its repair phase.' }
    }
    $environment = (Select-String -Path $log -Pattern 'TCE_DEMO_ENVIRONMENT' | Select-Object -Last 1).Line
    $minute = [regex]::Match($environment,'minute=([0-9]+)').Groups[1].Value
    if (-not $minute -or [int64]$minute -ne [int64]$repairEvidence.minute) { throw 'Snapshot capture advanced or loaded the wrong repair state.' }
    if (-not (Select-String -Path $log -Pattern 'TCE_PANEL_STATE:.*"connection":"open"' -Quiet)) { throw 'Upkeep inspector did not connect.' }
}
if ($Scenario -eq 'Winter') {
    $environment = (Select-String -Path $log -Pattern 'TCE_DEMO_ENVIRONMENT' | Select-Object -Last 1).Line
    $snow = [regex]::Match($environment,'snow_line_cm=([-0-9.]+)').Groups[1].Value
    $dormancy = [regex]::Match($environment,'dormancy=([0-9.]+)').Groups[1].Value
    if (-not $snow -or [double]::Parse($snow,[Globalization.CultureInfo]::InvariantCulture) -ge 1e9 -or
        -not $dormancy -or [double]::Parse($dormancy,[Globalization.CultureInfo]::InvariantCulture) -lt 0.5) {
        throw 'Winter did not receive a snow line and dormant season from the kernel.'
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_PANEL_STATE:.*"connection":"open"' -Quiet)) { throw 'Winter inspector did not connect.' }
    Write-Host $environment
}
if ($Scenario -notin @('Smoke','MissingSave')) {
    if (-not (Select-String -Path $log -Pattern 'TCE_DAUB_WEATHER_OK panels=' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_DAUB_WEATHER_FAILED' -Quiet)) {
        throw 'Earthen panel bindings or weather differ from the kernel.'
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_ROOF_WEATHER_OK fuel_moisture=' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_ROOF_WEATHER_FAILED' -Quiet)) {
        throw 'Thatch materials did not receive the kernel fuel moisture and snow line.'
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_SNOW_SURFACE_OK line_cm=[-0-9.]+ valley_mm=[0-9.]+ field_triangles=\d+' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_SNOW_SURFACE_FAILED' -Quiet)) {
        throw 'Terrain and cultivated soil must share the kernel snow line and valley snow water equivalent.'
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_GROUND_WEATHER_OK soil=' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_GROUND_WEATHER_FAILED' -Quiet)) {
        throw 'Terrain materials did not receive the kernel soil water and weather.'
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_TREE_WEATHER_OK slots=[1-9]' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_TREE_WEATHER_FAILED' -Quiet)) {
        throw 'Woodland materials did not receive the kernel snow line.'
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_TREE_WIND_OK' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_TREE_WIND_FAILED' -Quiet)) {
        throw 'Woodland wind, roots or deformation limits differ from their inputs.'
    }
}
if ($Scenario -notin @('Smoke','MissingSave','M3')) {
    $understory = (Select-String -Path $log -Pattern 'TCE_UNDERSTORY_OK instances=' | Select-Object -Last 1).Line
    $cover = Select-String -Path $log -Pattern 'TCE_COVER_MASK_OK roots=(\d+) hits=(\d+) side=(\d+)' | Select-Object -Last 1
    if (!$cover -or (Select-String -Path $log -Pattern 'TCE_COVER_MASK_FAILED' -Quiet)) {
        throw 'Terrain did not bind the accepted ground-cover footprints.'
    }
    $roots, $hits, $side = $cover.Matches[0].Groups[1..3] | ForEach-Object { [int]$_.Value }
    if ($NoCoverMask -or !$roots) {
        if ($hits -or $side) { throw 'Inactive cover retained a terrain mask.' }
    } elseif ($roots -ne $hits -or !$side -or $side -gt 1472) {
        throw 'Terrain cover mask missed roots or exceeded the 180 m view budget.'
    }
    Write-Host $cover.Line
    if ($CheckYards) {
        $yard = Select-String -Path $log -Pattern 'TCE_YARDS_OK disabled=(\d) panels=(\d+) doors=(\d+) worn=(\d+) peak=([\d.]+) wall_pixels=(\d+) door_pixels=(\d+)' | Select-Object -Last 1
        if (!$yard -or (Select-String -Path $log -Pattern 'TCE_YARDS_FAILED' -Quiet)) {
            throw 'Missing or invalid yard mask probe.'
        }
        $off,$panels,$doors,$worn,$peak,$walls,$aprons = $yard.Matches[0].Groups[1..7] | ForEach-Object {
            [double]::Parse($_.Value,[cultureinfo]::InvariantCulture)
        }
        if ($off -ne [int]$NoYards.IsPresent -or !$panels -or !$doors -or $worn -gt $doors -or
            ($NoSurveyWear -and ($worn -or $peak)) -or (!$NoSurveyWear -and (!$worn -or $peak -gt 1)) -or
            ($NoYards -and ($walls -or $aprons)) -or (!$NoYards -and (!$walls -or !$aprons))) {
            throw "Expected wall bases, entrances and matching survey controls. $($yard.Line)"
        }
        Write-Host $yard.Line
    }
    # Live worlds may rebuild grass after the probe, while the capture drains.
    # Compare the last build visible to the probe with both captured counts.
    $verge = Select-String -Path $log -Pattern 'TCE_VERGE enabled=(\d+) added=(\d+) total=(\d+) candidates=(\d+) budget=(\d+)' |
        Where-Object { $_.LineNumber -lt $cover.LineNumber } | Select-Object -Last 1
    if (!$verge) { throw 'Missing ground-cover candidate and verge counts.' }
    $enabled, $extra, $plants, $candidates, $limit = $verge.Matches[0].Groups[1..5] | ForEach-Object { [int]$_.Value }
    if ($enabled -ne [int](!$NoVerge) -or ($NoVerge -and $extra) -or ($RequireVerge -and !$extra) -or
        $extra -gt $plants -or $plants -gt $candidates -or $plants -gt $limit -or (!$NoCoverMask -and $plants -ne $roots)) {
        throw 'Verge mode, root count or shared foliage budget disagrees with the scene.'
    }
    if ($RequireWoodlandFloor -or $NoWoodlandFloor) {
        $floor = Select-String -Path $log -Pattern 'TCE_WOODLAND_FLOOR enabled=(\d+) recovered=(\d+) hollows=(\d+)' |
            Where-Object { $_.LineNumber -lt $cover.LineNumber } | Select-Object -Last 1
        $size = Select-String -Path $log -Pattern 'TCE_FERN_SIZE enabled=(\d+) large=(\d+) hollows=(\d+) ferns=(\d+)' | Select-Object -Last 1
        if (!$floor -or !$size) { throw 'Missing woodland floor or fern measurements.' }
        foreach ($result in @($floor,$size)) {
            $values = $result.Matches[0].Groups
            if ([int]$values[1].Value -ne [int](!$NoWoodlandFloor) -or
                ($NoWoodlandFloor -and [int]$values[2].Value) -or
                ($RequireWoodlandFloor -and (![int]$values[2].Value -or ![int]$values[3].Value))) {
                throw "Unexpected woodland floor. $($result.Line)"
            }
            Write-Host $result.Line
        }
    }
    Write-Host $verge.Line
    if ($ValidateFoliage) {
        $margin = Select-String -Path $log -Pattern 'TCE_COVER_MARGIN_OK samples=(\d+) roots=(\d+) short=(\d+)' | Select-Object -Last 1
        if (!$margin -or (Select-String -Path $log -Pattern 'TCE_COVER_MARGIN_FAILED' -Quiet)) {
            throw 'Ground-cover margins disagree with land use.'
        }
        $samples, $edgeRoots, $shortPlants = $margin.Matches[0].Groups[1..3] | ForEach-Object { [int]$_.Value }
        if ($RequireCoverMargin -and (!$samples -or !$edgeRoots -or !$shortPlants -or $shortPlants -gt $edgeRoots)) {
            throw 'The replay must exercise both the terrain transition and the shortened plants.'
        }
        Write-Host $margin.Line
        $placed = Select-String -Path $log -Pattern 'TCE_COVER_MARGIN tapered=(\d+) accepted=(\d+) fitted=(\d+)' |
            Where-Object { $_.LineNumber -gt $verge.LineNumber -and $_.LineNumber -lt $cover.LineNumber } | Select-Object -Last 1
        $observed = Select-String -Path $log -Pattern 'TCE_GRASS_FIT checked=(\d+) fitted=(\d+)' |
            Where-Object { $_.LineNumber -gt $verge.LineNumber -and $_.LineNumber -lt $cover.LineNumber } | Select-Object -Last 1
        if (!$placed -or !$observed) { throw 'Missing grass fit evidence from the measured build.' }
        $tapered, $accepted, $fitted = $placed.Matches[0].Groups[1..3] | ForEach-Object { [int]$_.Value }
        $inspected, $found = $observed.Matches[0].Groups[1..2] | ForEach-Object { [int]$_.Value }
        if ($inspected -ne $plants -or $accepted -ne $plants -or $fitted -ne $found -or
            $fitted -gt $tapered -or $tapered -gt $plants -or ($NoVerge -and $fitted) -or ($RequireFittedGrass -and !$fitted)) {
            throw 'Rendered grass does not match the expected fit at plot margins.'
        }
        Write-Host $observed.Line
        $heights = Select-String -Path $log -Pattern 'TCE_TRAIL_HEIGHT_OK checked=(\d+) shortened=(\d+) pressure=([\d.]+) scale_error=([\d.]+)' | Select-Object -Last 1
        if (!$heights -or (Select-String -Path $log -Pattern 'TCE_TRAIL_HEIGHT_FAILED' -Quiet)) {
            throw 'Rendered grass and fern heights disagree with plot clearance or surveyed trail wear.'
        }
        $h = $heights.Matches[0].Groups
        if ([int]$h[1].Value -ne $plants -or [int]$h[2].Value -gt $plants -or [double]$h[4].Value -ge .001 -or
            ($RequireTrailTaper -and ([int]$h[2].Value -eq 0 -or [double]$h[3].Value -lt .01))) {
            throw "Unexpected trail shoulder heights. Inspect $($heights.Line)"
        }
        Write-Host $heights.Line
        if ($RequireSurveyWear -or $NoSurveyWear) {
            $wear = Select-String -Path $log -Pattern 'TCE_WEAR_GRASS checked=(\d+) lowered=(\d+) beyond=(\d+) error=([\d.]+)' | Select-Object -Last 1
            if (!$wear) { throw 'Missing vegetation wear readback.' }
            $w = $wear.Matches[0].Groups
            if ([int]$w[1].Value -ne $plants -or [int]$w[2].Value -gt $plants -or
                [int]$w[3].Value -gt [int]$w[2].Value -or [double]$w[4].Value -ge .001 -or
                ($RequireSurveyWear -and ![int]$w[3].Value) -or ($NoSurveyWear -and [int]$w[2].Value)) {
                throw "Unexpected influence beyond the traced tread. $($wear.Line)"
            }
            Write-Host $wear.Line
        }
    }
    $fernCount = [regex]::Match([string]$understory,'instances=(\d+) total=(\d+)')
    if (-not $fernCount.Success -or [int]$fernCount.Groups[2].Value -ne $plants -or (Select-String -Path $log -Pattern 'TCE_UNDERSTORY_FAILED' -Quiet)) {
        throw 'Understory habitat, shared budget or weather bindings failed.'
    }
    if (($UnderstoryShare -eq 0 -or $GrassBudget -eq 0) -and [int]$fernCount.Groups[1].Value -ne 0) { throw 'Disabled understory still has instances.' }
    if ($RequireUnderstory -and [int]$fernCount.Groups[1].Value -le 0) { throw 'No understory instances exercised this check.' }
    Write-Host $understory
    if (-not (Select-String -Path $log -Pattern 'TCE_GRASS_BOUNDS_OK checked=' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_GRASS_BOUNDS_FAILED' -Quiet)) {
        throw 'Ground cover violates terrain, cleared plots or its instance budget.'
    }
}
if ($ThresholdView) {
    $view = Select-String -Path $log -Pattern "TCE_THRESHOLD_OK building=$Entrance inside_cm=42\.0 eye_cm=140\.0 " | Select-Object -Last 1
    if (!$view -or (Select-String -Path $log -Pattern 'TCE_THRESHOLD_FAILED' -Quiet)) {
        throw "Could not inspect dwelling $Entrance from its opening."
    }
    Write-Host $view.Line
} elseif ($Entrance) {
    $view = Select-String -Path $log -Pattern "TCE_ENTRANCE_OK building=$Entrance " | Select-Object -Last 1
    if (!$view -or (Select-String -Path $log -Pattern 'TCE_ENTRANCE_FAILED' -Quiet)) { throw "Entrance $Entrance did not resolve at eye level." }
    Write-Host $view.Line
    $grade = Select-String -Path $log -Pattern "TCE_PLOT_GRADE_OK building=$Entrance " | Select-Object -Last 1
    if (($RequireLevelPlot -and !$grade) -or (Select-String -Path $log -Pattern 'TCE_PLOT_GRADE_FAILED' -Quiet)) {
        throw "Entrance $Entrance did not match its completed leveling platform."
    }
    if ($grade) { Write-Host $grade.Line }
    $bounds = Select-String -Path $log -Pattern "TCE_ENTRANCE_BOUNDS building=$Entrance samples=341 threshold_cm=[0-9.]+ approach_cm=([0-9.]+) " | Select-Object -Last 1
    if ($bounds) { Write-Host $bounds.Line }
    if ($MinimumApproachCm -and (!$bounds -or [double]$bounds.Matches[0].Groups[1].Value -lt $MinimumApproachCm)) {
        throw "Entrance $Entrance did not clear $MinimumApproachCm along the approach."
    }
}
if ($RequireCropParting -or $NoCropParting) {
    $parting = Select-String -Path $log -Pattern 'TCE_CROP_PARTING_OK enabled=(\d+) bodies=(\d+) hands=(\d+) followed=(\d+)' | Select-Object -Last 1
    if (!$parting) { throw 'Missing verified standing crop and stubble parameters.' }
    $g = $parting.Matches[0].Groups
    $bodies = [int]$g[2].Value
    $hands = [int]$g[3].Value
    if ([int]$g[1].Value -ne [int](!$NoCropParting) -or $bodies + $hands -gt 8 -or
        ($RequireCropParting -and ($bodies -lt 1 -or $hands -lt 2 -or $g[4].Value -ne '1')) -or
        ($NoCropParting -and ($bodies + $hands -ne 0 -or $g[4].Value -ne '0'))) {
        throw "Unexpected crop contact. $($parting.Line)"
    }
    Write-Host $parting.Line
}
if ($ValidateCrowdActions) {
    if ($RequireDoorTrips) {
        if (Select-String -Path $log -Pattern 'TCE_WAIT_RETURN_FAILED' -Quiet) {
            throw "A returning walk lost its outdoor starting position at $Entrance."
        }
        if ($StallAtDoor) {
            $stall = Select-String -Path $log -Pattern 'TCE_DOOR_STALL trip=(\d+) delay_ms=80' | Select-Object -First 1
            if (!$stall) { throw 'The door stall was never exercised.' }
            $delayed = $stall.Matches[0].Groups[1].Value
            $cross = Select-String -Path $log -Pattern "TCE_CROSSING_OK building=$Entrance id=\d+ trip=$delayed outbound=1 .*peak_cm=([\d.]+)" | Select-Object -First 1
            if (!$cross -or [double]$cross.Matches[0].Groups[1].Value -gt 40 -or
                !(Select-String -Path $log -Pattern "TCE_HEADROOM_OK building=$Entrance trip=$delayed covered=1 samples=[1-9]" -Quiet)) {
                throw 'The delayed walk missed its clearance check or moved more than 40 cm between frames.'
            }
            Write-Host $stall.Line
        }
        if (Select-String -Path $log -Pattern 'TCE_HEM_FAILED' -Quiet) {
            throw "Tunic angles diverged from the rendered thighs. Inspect $log."
        }
        $walks = @(Select-String -Path $log -Pattern "TCE_CROSSING_OK building=$Entrance ")
        if (!($walks.Line -match 'outbound=0') -or !($walks.Line -match 'outbound=1') -or
            (Select-String -Path $log -Pattern 'TCE_CROSSING_FAILED' -Quiet)) {
            throw "Expected continuous arrivals and departures at $Entrance. Inspect $log."
        }
        $walks | ForEach-Object { Write-Host $_.Line }
        if ($RequireDeliveryResident) {
            $arrived = $false
            $departed = $false
            $loads = Select-String -Path $log -Pattern "TCE_WALK_LOAD building=$Entrance resident=$RequireDeliveryResident trip=(\d+) outbound=(\d) kg=([-\d.]+) rendered=(\d+) samples=(\d+) unknown=(\d+)"
            foreach ($load in $loads) {
                $g = $load.Matches[0].Groups
                $visible = [int]$g[4].Value
                $frames = [int]$g[5].Value
                if (!($walks.Line -match "trip=$($g[1].Value) ") -or $frames -lt 10 -or [int]$g[6].Value -gt 1) {
                    throw "Incomplete load coverage. Inspect $($load.Line)"
                }
                $cargo = @(Select-String -Path $log -Pattern "TCE_CARGO trip=$($g[1].Value) good=(-?\d+) water_l=([\d.]+) mesh=(\w+) palm_cm=([\d.]+)")
                if ($cargo.Count -ne 1) { throw "Missing cargo identity on $($load.Line)" }
                $parts = $cargo[0].Matches[0].Groups
                $gaze = @(Select-String -Path $log -Pattern "TCE_THRESHOLD_GAZE building=$Entrance trip=$($g[1].Value) early=(\d+) late=(\d+) dip_cm=([\d.]+) rest_cm=([\d.]+)")
                if ($gaze.Count -ne 1) { throw "Missing doorway gaze on $($load.Line)" }
                $eyes = $gaze[0].Matches[0].Groups
                if ([int]$eyes[1].Value -lt 2 -or [int]$eyes[2].Value -lt 2 -or
                    [double]$eyes[3].Value -lt .10 -or [double]$eyes[3].Value -gt .26 -or [double]$eyes[4].Value -gt .01) {
                    throw "Expected a glance before the sill and recovery on crossing. $($gaze[0].Line)"
                }
                Write-Host $gaze[0].Line
                $litres = [double]$parts[2].Value
                $mesh = $parts[3].Value
                if ([double]$parts[4].Value -gt 0.1 -or ($visible -eq 0 -and $mesh -ne 'none') -or
                    ($visible -gt 0 -and $mesh -notin 'WaterSkin','WrappedLoad','SplitWood','ReedBundle') -or
                    ($visible -gt 0 -and (($litres -gt [double]$g[3].Value/2) -ne ($mesh -eq 'WaterSkin')))) {
                    throw "Load or hand contact mismatch. $($cargo[0].Line)"
                }
                if ($mesh -eq 'WaterSkin') {
                    $hide = @(Select-String -Path $log -Pattern "TCE_HIDE_OK trip=$($g[1].Value) litres=([\d.]+) shown=([\d.]+)")
                    if (!$hide.Count -or [Math]::Abs([double]$hide[0].Matches[0].Groups[1].Value-$litres) -gt .006) {
                        throw "Missing waterskin volume check. $($cargo[0].Line)"
                    }
                    Write-Host $hide[0].Line
                }
                Write-Host $cargo[0].Line
                if ($g[2].Value -eq '0' -and [double]$g[3].Value -gt 0 -and $visible -ge $frames - 1) { $arrived = $true }
                if ($arrived -and $g[2].Value -eq '1' -and [double]$g[3].Value -eq 0 -and $visible -eq 0) { $departed = $true }
                Write-Host $load.Line
            }
            if (!$departed) { throw "Expected a loaded arrival then an empty departure for $RequireDeliveryResident. Inspect $log." }
        }
        if (Select-String -Path $log -Pattern 'TCE_TURN_FAILED' -Quiet) {
            throw "Rendered heading or hip position diverged during the turn at $Entrance."
        }
        if ($RequireTurn) {
            foreach ($walk in $walks) {
                if ($walk.Line -notmatch 'trip=(\d+) outbound=\d samples=(\d+)') {
                    throw "Missing trip or sample count on $($walk.Line)"
                }
                $tripId = $Matches[1]
                $framesChecked = [int]$Matches[2] - 1
                $history = @(Select-String -Path $log -Pattern "TCE_RIG_HISTORY building=$Entrance trip=$tripId checked=$framesChecked moving=[1-9]\d*$")
                if ($history.Count -ne 1) { throw "Missing previous poses on trip $tripId. Inspect $log." }
                Write-Host $history[0].Line
            }
            $turns = @(Select-String -Path $log -Pattern "TCE_TURN_OK building=$Entrance trip=(\d+) angle_deg=(-?[\d.]+) samples=(\d+) support=(\d+),(\d+) sweep_deg=(-?[\d.]+) jump_deg=([\d.]+) error_deg=([\d.]+) root_cm=([\d.]+)")
            $seenTurn = $false
            foreach ($sample in $turns) {
                $t = $sample.Matches[0].Groups
                $angle = [double]$t[2].Value
                if ([Math]::Abs($angle) -lt 45 -or [int]$t[3].Value -lt 6) { continue }
                if (!($walks.Line -match "trip=$($t[1].Value) ") -or
                    [int]$t[4].Value -lt 2 -or [int]$t[5].Value -lt 2 -or
                    [Math]::Abs($angle - [double]$t[6].Value) -gt 0.02 -or
                    [double]$t[7].Value -gt 0.4 * [Math]::Abs($angle) -or
                    [double]$t[8].Value -gt 0.1 -or [double]$t[9].Value -gt 0.5) {
                    throw "Stepping turn failed at $Entrance. Inspect $($sample.Line)"
                }
                $eyes = Select-String -Path $log -Pattern "TCE_TURN_EYES building=$Entrance trip=$($t[1].Value) early=(\d+) late=(\d+) lead_cm=([\d.]+) rest_cm=([\d.]+) reversed=0" | Select-Object -Last 1
                if (!$eyes) { throw "Missing or reversed turn gaze for trip $($t[1].Value)" }
                $read = $eyes.Matches[0].Groups
                if ([int]$read[1].Value -lt 1 -or [int]$read[2].Value -lt 1 -or
                    [double]$read[3].Value -lt .1 -or [double]$read[3].Value -gt .27 -or
                    [double]$read[4].Value -gt .001) {
                    throw "The eyes did not lead the turn and settle. Inspect $($eyes.Line)"
                }
                Write-Host $eyes.Line
                $seenTurn = $true
                Write-Host $sample.Line
            }
            if (!$seenTurn) { throw "No well-sampled turn of at least 45 degrees at $Entrance. Inspect $log." }
        }
        if (Select-String -Path $log -Pattern 'TCE_BALANCE_FAILED' -Quiet) {
            throw "Shoulder, hand-side opposition or gaze exceeded its limits at $Entrance."
        }
        if ($RequireFootPlants) {
            $hems = @(Select-String -Path $log -Pattern "TCE_HEM_OK building=$Entrance trip=(\d+) peak_rad=([\d.]+),([\d.]+) error_rad=([\d.]+)")
            if ($hems.Count -ne $walks.Count) { throw "Missing tunic checks at $Entrance. Inspect $log." }
            foreach ($sample in $hems) {
                $bend = $sample.Matches[0].Groups
                if (!($walks.Line -match "trip=$($bend[1].Value) ") -or
                    [double]$bend[2].Value -lt 0.1 -or [double]$bend[3].Value -lt 0.1) {
                    throw "Expected both sides of the tunic to move. Inspect $($sample.Line)"
                }
                Write-Host $sample.Line
            }
            $balance = @(Select-String -Path $log -Pattern "TCE_BALANCE_OK building=$Entrance trip=(\d+) opposed=(\d+) reversed=0 twist_deg=(-?[\d.]+),([\d.]+) gaze_deg=([\d.]+) socket_cm=([\d.]+)")
            if ($balance.Count -ne $walks.Count) { throw "Missing shoulder checks at $Entrance." }
            foreach ($sample in $balance) {
                $angles = $sample.Matches[0].Groups
                if (!($walks.Line -match "trip=$($angles[1].Value) ") -or [int]$angles[2].Value -lt 4 -or
                    [double]$angles[3].Value -gt -0.25 -or [double]$angles[4].Value -lt 0.25) {
                    throw "Expected alternating shoulder movement. Inspect $($sample.Line)"
                }
                Write-Host $sample.Line
            }
            $plants = @(Select-String -Path $log -Pattern "TCE_FOOTFALL building=$Entrance trip=(\d+) samples=(\d+) contacts=(\d+),(\d+) held=(\d+),(\d+) lift_cm=([\d.]+),([\d.]+) slip_cm=([\d.]+) error_cm=([\d.]+)")
            if ($plants.Count -ne $walks.Count) { throw "Missing foot samples at $Entrance. Inspect $log." }
            foreach ($plant in $plants) {
                $g = $plant.Matches[0].Groups
                if (!($walks.Line -match "trip=$($g[1].Value) ") -or [int]$g[2].Value -lt 20 -or
                    [int]$g[3].Value -lt 3 -or [int]$g[4].Value -lt 3 -or
                    [int]$g[5].Value -lt 2 -or [int]$g[6].Value -lt 2 -or
                    [double]$g[7].Value -lt 3 -or [double]$g[8].Value -lt 3 -or
                    [double]$g[9].Value -gt 0.5 -or [double]$g[10].Value -gt 0.15) {
                    throw "Foot support failed at $Entrance. Inspect $($plant.Line)"
                }
                Write-Host $plant.Line
            }
        }
        if ($ExpectedEave) {
            $fits = @(Select-String -Path $log -Pattern "TCE_HEADROOM_OK building=$Entrance trip=(\d+) covered=(\d) samples=(\d+) upright_cm=(-?[\d.]+) clear_cm=(-?[\d.]+) drop_cm=([\d.]+)")
            if ($fits.Count -ne $walks.Count -or (Select-String -Path $log -Pattern 'TCE_HEADROOM_FAILED' -Quiet)) {
                throw "Missing or failed head clearance at $Entrance. Inspect $log."
            }
            foreach ($fit in $fits) {
                $g = $fit.Matches[0].Groups
                if (!($walks.Line -match "trip=$($g[1].Value) ") -or
                    ($ExpectedEave -eq 'Open' -and ($g[2].Value -ne '0' -or [double]$g[6].Value -ge 3)) -or
                    ($ExpectedEave -eq 'Duck' -and ($g[2].Value -ne '1' -or [int]$g[3].Value -lt 2 -or
                        [double]$g[4].Value -ge 0 -or [double]$g[5].Value -le 0 -or [double]$g[6].Value -le 3))) {
                    throw "Expected $ExpectedEave at $Entrance. Inspect $($fit.Line)"
                }
                Write-Host $fit.Line
            }
        }
        if ($RequireWaitingRoom) {
            $waits = @(Select-String -Path $log -Pattern "TCE_WAIT_OK building=$Entrance trip=(\d+) ")
            if (!$waits.Count -or (Select-String -Path $log -Pattern 'TCE_WAIT_FAILED' -Quiet)) {
                throw "Missing or invalid outdoor waiting movement at $Entrance."
            }
            foreach ($wait in $waits) {
                $tripId = $wait.Matches[0].Groups[1].Value
                if (!(Select-String -Path $log -Pattern "TCE_CROSSING_OK building=$Entrance id=\d+ trip=$tripId outbound=1 " -Quiet)) {
                    throw "The waiting resident had no completed outbound partner at $Entrance."
                }
                Write-Host $wait.Line
            }
        }
        if ($RequirePassing) {
            $pairs = @(Select-String -Path $log -Pattern "TCE_PASS_OK building=$Entrance trip=(\d+) partner=(\d+) ")
            if (!$pairs.Count -or (Select-String -Path $log -Pattern 'TCE_PASS_FAILED' -Quiet)) {
                throw "Expected residents to pass outside $Entrance. Inspect $log."
            }
            foreach ($pair in $pairs) {
                $ids = $pair.Matches[0].Groups
                $bounds = @(Select-String -Path $log -Pattern "TCE_PASS_BOUNDS trip=$($ids[1].Value) arms=(\d+) loads=(\d+) arm_cm=(-?[\d.]+) load_cm=(-?[\d.]+)")
                $frames = [int][regex]::Match($pair.Line,'samples=(\d+)').Groups[1].Value
                if ($bounds.Count -ne 1 -or $frames -lt 5) { throw "Missing swept arm checks at $Entrance." }
                $sweep = $bounds[0].Matches[0].Groups
                $hasLoad = Select-String -Path $log -Pattern "TCE_WALK_LOAD .* trip=($($ids[1].Value)|$($ids[2].Value)) .* rendered=[1-9]" -Quiet
                if ([int]$sweep[1].Value -ne 100*$frames -or [double]$sweep[3].Value -le 0 -or
                    ($hasLoad -and ![int]$sweep[2].Value) -or ([int]$sweep[2].Value -and [double]$sweep[4].Value -le 0)) {
                    throw "Passing bodies need room for their arms and loads. Inspect $($bounds[0].Line)"
                }
                Write-Host $bounds[0].Line
                if (!($walks.Line -match "trip=$($ids[1].Value) outbound=1") -or
                    !($walks.Line -match "trip=$($ids[2].Value) outbound=0")) {
                    throw "Incomplete passing pair at $Entrance. Inspect $log."
                }
                Write-Host $pair.Line
            }
        }
    }
    if ($RequireRise) {
        $rises = @(Select-String -Path $log -Pattern "TCE_RISE_OK building=$Entrance ")
        if (!$rises.Count -or (Select-String -Path $log -Pattern 'TCE_RISE_FAILED' -Quiet)) {
            throw "No continuous rise or an invalid rise in dwelling $Entrance. Inspect $log."
        }
        $rises | ForEach-Object { Write-Host $_.Line }
    }
    if ($RequireRepairApproach) {
        if (!(Select-String -Path $log -Pattern "TCE_APPROACH_OK id=$FocusPerson building=$RequireRepairApproach " -Quiet) -or
            !(Select-String -Path $log -Pattern "TCE_BUILDING_REPAIR id=$RequireRepairApproach .*scaffolds=7 boards=2 " -Quiet)) {
            throw "No verified approach to repair by resident $FocusPerson at building $RequireRepairApproach."
        }
    }
    if ($RequireApproachView) {
        $view = Select-String -Path $log -Pattern "TCE_OUTLOOK id=$FocusPerson views=(\d+) hidden=(\d+) restored=(\d+) blocked=0 trunks=0 neighbours=0 missed=0 steep=([\d.]+) pitch_step=([\d.]+) eye_step_cm=([\d.]+) frame_y=([\d.]+) handoff_cm=([\d.]+) wall=0 opening=(\d+)" | Select-Object -Last 1
        if (!$view) { throw "Missing or obstructed camera evidence for resident $FocusPerson. Inspect TCE_OUTLOOK in $log." }
        $samples,$hidden,$restored,$pitch,$tilt,$eye,$height,$handoff,$opening = $view.Matches[0].Groups[1..9] | ForEach-Object {
            [double]::Parse($_.Value,[Globalization.CultureInfo]::InvariantCulture)
        }
        if ($samples -lt 60 -or $hidden -lt 3 -or $restored -lt 30 -or $hidden+$restored -ne $samples -or
            $opening -lt 1 -or $pitch -gt 65 -or $tilt -gt 5 -or $eye -gt 110 -or $height -gt .8 -or $handoff -gt 18) {
            throw "Unstable approach camera or incomplete cutaway. $($view.Line)"
        }
        Write-Host $view.Line
        $section = Select-String -Path $log -Pattern "TCE_SECTION id=$FocusPerson frames=(\d+) peak=(\d+) step=(\d+) errors=0 remaining=0" | Select-Object -Last 1
        if (!$section -or [int]$section.Matches[0].Groups[1].Value -lt 7 -or
            [int]$section.Matches[0].Groups[2].Value -lt 14 -or [int]$section.Matches[0].Groups[3].Value -gt 2) {
            throw "Missing or discontinuous thatch cutaway on the repair walk. Inspect TCE_SECTION in $log."
        }
        Write-Host $section.Line
    }
    if ($RequireGroundReturn) {
        if (!(Select-String -Path $log -Pattern "TCE_GROUND_RETURN_OK id=$FocusPerson building=$RequireGroundReturn " -Quiet) -or
            !(Select-String -Path $log -Pattern "TCE_RETURN_HOME_OK id=$FocusPerson building=$RequireGroundReturn board=0 " -Quiet) -or
            !(Select-String -Path $log -Pattern "TCE_BUILDING_REPAIR id=$RequireGroundReturn .*scaffolds=7 boards=2 " -Quiet) -or
            (Select-String -Path $log -Pattern 'TCE_(GROUND_RETURN|RETURN_HOME)_FAILED' -Quiet)) {
            throw "No verified walk home from ground repair by resident $FocusPerson at building $RequireGroundReturn."
        }
    }
    if ($RequirePartialReturn) {
        if (!(Select-String -Path $log -Pattern "TCE_BOARD_VIEW id=$FocusPerson views=[1-9]\d* screened=0 missed=0 " -Quiet) -or
            !(Select-String -Path $log -Pattern "TCE_PARTIAL_RETURN_OK id=$FocusPerson building=$RequirePartialReturn " -Quiet) -or
            !(Select-String -Path $log -Pattern "TCE_RETURN_HOME_OK id=$FocusPerson building=$RequirePartialReturn " -Quiet)) {
            throw "No verified return from the unfinished roof at $RequirePartialReturn."
        }
    }
    if ($RequireReturnHome -and !(Select-String -Path $log -Pattern "TCE_RETURN_HOME_OK id=$FocusPerson " -Quiet)) {
        throw "No verified platform to meal transition for resident $FocusPerson."
    }
    if ($RequireReturnSections) {
        $opening = Select-String -Path $log -Pattern "TCE_RETURN_SECTIONS id=$FocusPerson frames=(\d+) peak=(\d+) step=(\d+) errors=0 residual=0" | Select-Object -Last 1
        if (!$opening) { throw "Missing clean roof section readback for resident $FocusPerson." }
        $cover = $opening.Matches[0].Groups
        # A bounded 16.1 cm recording step crosses up to six of the 16 intervals in 44 cm.
        if ([int]$cover[1].Value -lt 2 -or [int]$cover[2].Value -lt 10 -or
            [int]$cover[3].Value -gt 6 -or [int]$cover[3].Value -lt 1) {
            throw "Roof did not open progressively on return. $($opening.Line)"
        }
        Write-Host $opening.Line
    }
    if ($RequireReturnClearance) {
        $view = Select-String -Path $log -Pattern "TCE_RETURN_VIEW id=$FocusPerson samples=(\d+) raw_roof=(\d+) raw_tree=(\d+) blocked=(\d+) eye_step_cm=([\d.]+) crown_overlap=(\d+) detour_cm=([\d.]+) stem_gap_cm=([-\d.]+)" | Select-Object -Last 1
        if (!$view) { throw "Missing return camera trace for resident $FocusPerson." }
        $metrics = $view.Matches[0].Groups
        if ([int]$metrics[1].Value -lt 30 -or [int]$metrics[2].Value -lt 1 -or
            [int]$metrics[3].Value -lt 1 -or [int]$metrics[4].Value -ne 0 -or [double]$metrics[5].Value -gt 100 -or
            [double]$metrics[7].Value -lt 10 -or [double]$metrics[8].Value -lt 35) {
            throw "Expected continuous framing past a neighbouring roof and tree, with a detour clear of stems. $($view.Line)"
        }
        Write-Host $view.Line
    }
    if ($RequireYardShade) {
        # Fixed crop on the scaffold before the walk. Check rendered pixels
        # as well as the camera setting, so a disabled post pass cannot pass.
        if (!(Select-String -Path $log -Pattern 'TCE_RETURN_HOME_OK id=20 building=77 ' -Quiet) -or
            !(Select-String -Path $log -Pattern 'TCE_DEMO_CAPTURE frame=10 .*kernel_minute=148990[12]\.' -Quiet)) {
            throw 'The low-sun yard check needs the seed 7 upkeep replay at house 77.'
        }
        Add-Type -AssemblyName System.Drawing
        $yard = [Drawing.Bitmap]::new((Join-Path $run 'frames/frame0010.jpg'))
        try {
            if ($yard.Width -ne 2560 -or $yard.Height -ne 1440) { throw 'Unexpected yard frame size.' }
            $dark = 0
            $sum = 0
            for ($x = 1160; $x -lt 1310; $x += 3) {
                for ($y = 560; $y -lt 840; $y += 4) {
                    $pixel = $yard.GetPixel($x,$y)
                    $grey = [Math]::Round(0.299*$pixel.R + 0.587*$pixel.G + 0.114*$pixel.B)
                    $sum += $grey
                    if ($grey -lt 16) { ++$dark }
                }
            }
            Write-Host "TCE_YARD_SHADE samples=3500 dark=$dark mean=$($sum/3500)"
            if ($dark -gt 525 -or $sum/3500 -lt 42 -or $sum/3500 -gt 75) {
                throw 'Expected detail in the shaded worker without washing out the yard.'
            }
        } finally { $yard.Dispose() }
    }
    if ($RequireGroundRepair) {
        $ground = Select-String -Path $log -Pattern "TCE_GROUND_STROKE_OK id=$FocusPerson building=$RequireGroundRepair " | Select-Object -Last 1
        if (!$ground -or (Select-String -Path $log -Pattern 'TCE_GROUND_(STROKE|REPAIR)_FAILED' -Quiet) -or
            !(Select-String -Path $log -Pattern "TCE_GROUND_REPAIR_OK id=$FocusPerson building=$RequireGroundRepair " -Quiet) -or
            !(Select-String -Path $log -Pattern "TCE_BUILDING_REPAIR id=$RequireGroundRepair .*scaffolds=7 boards=2 " -Quiet)) {
            throw "No verified ground repair by resident $FocusPerson at building $RequireGroundRepair."
        }
        Write-Host $ground.Line
    }
    if ($RequireGroundRepair -or $RequireRoundStroke) {
        $cover = if ($RequireGroundRepair) { $RequireGroundRepair } else { $RequireRoundStroke }
        $fingers = Select-String -Path $log -Pattern "TCE_REED_GRIP_OK id=\d+ building=$cover " | Select-Object -Last 1
        if (!$fingers -or (Select-String -Path $log -Pattern 'TCE_REED_GRIP_FAILED' -Quiet)) {
            throw "Missing finger contact and release on the eave of building $cover."
        }
        Write-Host $fingers.Line
    }
    if ($TraceRoofPair -or $TraceRepairPair) {
        $kind = if ($TraceRoofPair) { 'ROOF' } else { 'REPAIR' }
        $siteId = if ($TraceRoofPair) { $TraceRoofPair } else { $TraceRepairPair }
        $arms = Select-String -Path $log -Pattern "TCE_${kind}_PAIR_OK building=$siteId .* arm_margin_cm=([\d.]+)" | Select-Object -Last 1
        if (!$arms -or [double]$arms.Matches[0].Groups[1].Value -le 0) {
            throw "No measured clearance between the builders' arms at $siteId."
        }
    }
    if ($TraceRoofPair) {
        $paired = Select-String -Path $log -Pattern "TCE_ROOF_PAIR_OK building=$TraceRoofPair first=(\d+) second=(\d+) " | Select-Object -Last 1
        if (!$paired -or (Select-String -Path $log -Pattern 'TCE_ROOF_PAIR_FAILED' -Quiet) -or
            !(Select-String -Path $log -Pattern "TCE_ROUND_WORK building=$TraceRoofPair .* aligned=1 reachable=1 shared_cut=1" -Quiet)) {
            throw "No shared work on installed sectors at $TraceRoofPair."
        }
        $board = @()
        foreach ($worker in $paired.Matches[0].Groups[1,2]) {
            $contact = Select-String -Path $log -Pattern "TCE_ROUND_CONTACT_OK id=$($worker.Value) building=$TraceRoofPair board=(\d+) " | Select-Object -Last 1
            if (!$contact) { throw "Missing board contact for worker $($worker.Value)." }
            $board += $contact.Matches[0].Groups[1].Value
        }
        if ($board.Count -ne 2 -or $board[0] -ne $board[1]) { throw 'Builders did not share a board.' }
        Write-Host $paired.Line
    }
    if ($TraceRepairPair) {
        $paired = Select-String -Path $log -Pattern "TCE_REPAIR_PAIR_OK building=$TraceRepairPair " | Select-Object -Last 1
        if (!$paired -or (Select-String -Path $log -Pattern 'TCE_REPAIR_PAIR_FAILED' -Quiet) -or
            !(Select-String -Path $log -Pattern "TCE_BUILDING_REPAIR id=$TraceRepairPair .*scaffolds=7 boards=2 " -Quiet)) {
            throw "No verified two-person repair at building $TraceRepairPair."
        }
        if ($RequireRepairDeparture -and [int]([regex]::Match($paired.Line,' remaining=(\d+) ').Groups[1].Value) -lt 30) {
            throw 'The second worker did not remain in place through a departure.'
        }
        Write-Host $paired.Line
    }
    $actions = (Select-String -Path $log -Pattern 'TCE_CROWD_ACTIONS_OK ' | Select-Object -Last 1).Line
    if (-not $actions -or (Select-String -Path $log -Pattern 'TCE_CROWD_ACTIONS_FAILED' -Quiet)) { throw 'Crowd poses failed physical-action validation.' }
    $portrait = Select-String -Path $log -Pattern 'TCE_PORTRAITS_OK count=(\d+) pigments=(\d+) greying=(\d+) closed=(\d+)' | Select-Object -Last 1
    if (!$portrait -or (Select-String -Path $log -Pattern 'TCE_PORTRAITS_FAILED' -Quiet) -or $actions -notmatch 'detailed=(\d+)') {
        throw 'Missing or invalid per-resident head transforms and material channels.'
    }
    $detailedHeads = [int]$Matches[1]
    $selection = Select-String -Path $log -Pattern 'TCE_RIG_SELECTION_OK nearby=(\d+) selected=(\d+) watched=(\d+)' | Select-Object -Last 1
    if (!$selection -or (Select-String -Path $log -Pattern 'TCE_RIG_SELECTION_FAILED' -Quiet) -or
        [int]$selection.Matches[0].Groups[2].Value -ne [math]::Min(128,[int]$selection.Matches[0].Groups[1].Value)) {
        throw "Detailed residents did not match the nearest group. $($selection.Line)"
    }
    Write-Host $selection.Line
    if ($MeasureRouteFeet) {
        $soles = Select-String -Path $log -Pattern "TCE_ROUTE_FEET id=$FocusPerson trip=(\d+) samples=(\d+) " | Select-Object -Last 1
        if (!$soles -or [int]$soles.Matches[0].Groups[2].Value -lt 20 -or
            ($RealTime -and !$soles.Line.Contains('speed=1.000')) -or
            (Select-String -Path $log -Pattern 'TCE_ROUTE_FOOT_MISSING' -Quiet)) {
            throw "Missing live route foot samples for $FocusPerson. $($soles.Line)"
        }
        if ($RequireRoutePlants) {
            $metrics = 'samples=(\d+) holds=(\d+) plants=(\d+),(\d+) lift_cm=([\d.]+),([\d.]+) ' +
                'slip_cm=([\d.]+) support_cm=([\d.]+) penetration_cm=([\d.]+) travel_cm=([\d.]+) '
            $contact = [regex]::Match($soles.Line,$metrics)
            if (!$contact.Success -or [int]$contact.Groups[1].Value -lt 100 -or [int]$contact.Groups[2].Value -lt 50 -or
                [int]$contact.Groups[3].Value -lt 4 -or [int]$contact.Groups[4].Value -lt 4 -or
                [double]$contact.Groups[5].Value -lt 3 -or [double]$contact.Groups[6].Value -lt 3 -or
                [double]$contact.Groups[7].Value -gt .15 -or [double]$contact.Groups[8].Value -gt .15 -or
                [double]$contact.Groups[9].Value -gt .15 -or [double]$contact.Groups[10].Value -lt 500) {
                throw "Failed real-time foot contact for $FocusPerson. $($soles.Line)"
            }
        }
        if ($RequireRouteRoll) {
            $tripId = $soles.Matches[0].Groups[1].Value
            $pattern = "TCE_ROUTE_ROLL id=$FocusPerson trip=$tripId " +
                'cycles=(\d+),(\d+) push_deg=([\d.]+),([\d.]+) strike_deg=([\d.]+),([\d.]+) edge_depth_cm=([\d.]+)'
            $roll = Select-String -Path $log -Pattern $pattern | Select-Object -Last 1
            if (!$roll) { throw "Missing rendered heel and toe measurements for $FocusPerson." }
            $values = $roll.Matches[0].Groups
            if ([int]$values[1].Value -lt 3 -or [int]$values[2].Value -lt 3 -or
                [double]$values[3].Value -lt 14 -or [double]$values[4].Value -lt 14 -or
                [double]$values[5].Value -lt 8 -or [double]$values[6].Value -lt 8 -or
                [double]$values[7].Value -gt .5) {
                throw "Failed toe release, swing and heel strike for $FocusPerson. $($roll.Line)"
            }
            Write-Host $roll.Line
        }
        if ($RequireThatchLoad) {
            $pattern = "TCE_ROUTE_SHEAF id=$FocusPerson trip=$tripId " +
                'samples=(\d+) kg=([\d.]+) height_cm=([\d.]+) grip_cm=([\d.]+)'
            $sheaf = Select-String -Path $log -Pattern $pattern | Select-Object -Last 1
            if (!$sheaf -or (Select-String -Path $log -Pattern 'TCE_ROUTE_SHEAF_MISSING' -Quiet)) {
                throw "Missing thatch or hand transforms for $FocusPerson."
            }
            $measure = $sheaf.Matches[0].Groups
            if ([int]$measure[1].Value -lt 100 -or [double]$measure[2].Value -le 0 -or
                [double]$measure[3].Value -lt 30 -or [double]$measure[3].Value -gt 100 -or
                [double]$measure[4].Value -gt .15) {
                throw "Failed bound thatch contact for $FocusPerson. $($sheaf.Line)"
            }
            $pattern = "TCE_ROUTE_PADS id=$FocusPerson trip=$tripId " +
                'near_cm=([-\d.]+) far_cm=([\d.]+) before_cm=([\d.]+) spread=([\d.]+)'
            $pads = Select-String -Path $log -Pattern $pattern | Select-Object -Last 1
            if (!$pads) { throw "Missing finger fit for $FocusPerson." }
            $gap = $pads.Matches[0].Groups
            $span = [Math]::Pow([double]$measure[2].Value,.333)*12.
            if ([double]$gap[1].Value -lt .10 -or [double]$gap[2].Value -gt 2.55 -or
                ($span -ge 30. -and ([double]$gap[2].Value -gt .25 -or
                 [double]$gap[3].Value -lt 1. -or [double]$gap[4].Value -lt .05))) {
                throw "Unexpected thatch fingertip gap. $($pads.Line)"
            }
            Write-Host $pads.Line
            if ($RequireCarryBalance) {
                $posture = 'lean_deg=([-\d.]+),([-\d.]+) bank_deg=([-\d.]+),([-\d.]+) tilt_deg=([\d.]+)'
                if ($sheaf.Line -notmatch $posture) { throw 'Missing loaded posture measurements.' }
                $lean = 7*[math]::Min(1.0,[double]$measure[2].Value/24)
                if ([math]::Abs([double]$Matches[1]-$lean) -gt .2 -or
                    [math]::Abs([double]$Matches[2]-$lean) -gt .2 -or
                    [double]$Matches[3] -gt -.75 -or [double]$Matches[4] -lt .75 -or
                    [double]$Matches[5] -lt .25 -or [double]$Matches[5] -gt 1.1) {
                    throw "Invalid posture or unstable load. $($sheaf.Line)"
                }
            }
            if ($RequireCarryBalance) {
                $pattern = "TCE_ROUTE_ARMS id=$FocusPerson trip=$tripId " +
                    'error_cm=([\d.]+) left_cm=([\d.]+),([\d.]+) right_cm=([\d.]+),([\d.]+)'
                $arms = Select-String -Path $log -Pattern $pattern | Select-Object -Last 1
                if (!$arms) { throw "Missing load-bearing arms for $FocusPerson." }
                $values = $arms.Matches[0].Groups
                if ([double]$values[1].Value -gt .15) { throw "Broken arm joint. $($arms.Line)" }
                foreach ($side in 2,4) {
                    $low = [double]$values[$side].Value
                    $high = [double]$values[$side+1].Value
                    if ($low -lt 4 -or $high -gt 16 -or $high-$low -lt 2) {
                        throw "Invalid elbow sweep. $($arms.Line)"
                    }
                }
                Write-Host $arms.Line
            }
            Write-Host $sheaf.Line
        }
        Write-Host $soles.Line
    }
    if ($RequireRouteGaze) {
        $route = Select-String -Path $log -Pattern 'TCE_ROUTE_GAZE walkers=(\d+) down=(\d+) across=(\d+) error_cm=([\d.]+)' | Select-Object -Last 1
        if (!$route -or [int]$route.Matches[0].Groups[2].Value -lt 1 -or
            [double]$route.Matches[0].Groups[4].Value -ge .001) {
            throw "Expected a detailed walker looking along a timed route. $($route.Line)"
        }
        Write-Host $route.Line
        if ($RequireRouteTurn) {
            $bend = Select-String -Path $log -Pattern "TCE_ROUTE_TURN id=$FocusPerson samples=(\d+) arc_deg=([\d.]+) max_step_deg=([\d.]+) lead_deg=([\d.]+) drift_cm=([\d.]+)" | Select-Object -Last 1
            if (!$bend -or [int]$bend.Matches[0].Groups[1].Value -lt 20 -or
                [double]$bend.Matches[0].Groups[2].Value -lt 30 -or
                [double]$bend.Matches[0].Groups[3].Value -gt 25 -or
                [double]$bend.Matches[0].Groups[4].Value -lt 5 -or
                [double]$bend.Matches[0].Groups[4].Value -gt 18.4 -or
                [double]$bend.Matches[0].Groups[5].Value -gt .1) {
                throw "Expected a gradual turn with head lead on the timed path. $($bend.Line)"
            }
            Write-Host $bend.Line
            if ($RequireRoutePassing) {
                $pair = Select-String -Path $log -Pattern "TCE_ROUTE_SPACE id=$FocusPerson pairs=(\d+) within40=(\d+) gap_cm=([\d.]+) opposed=(\d+) opposed_cm=([\d.]+)" | Select-Object -Last 1
                if (!$pair -or [int]$pair.Matches[0].Groups[4].Value -lt 1 -or
                    [int]$pair.Matches[0].Groups[2].Value -ne 0 -or
                    [double]$pair.Matches[0].Groups[3].Value -lt 40 -or
                    [double]$pair.Matches[0].Groups[5].Value -lt 55) {
                    throw "Expected a close pass with clearance between opposing walkers. $($pair.Line)"
                }
                Write-Host $pair.Line
                if ($RequirePassingLook) {
                    $look = Select-String -Path $log -Pattern "TCE_PASSING_LOOK id=$FocusPerson samples=(\d+) peak_cm=([\d.]+) returns=(\d+) errors=(\d+)" | Select-Object -Last 1
                    if (!$look -or [int]$look.Matches[0].Groups[1].Value -lt 3 -or
                        [double]$look.Matches[0].Groups[2].Value -lt .06 -or
                        [int]$look.Matches[0].Groups[3].Value -lt 3 -or
                        [int]$look.Matches[0].Groups[4].Value -ne 0) {
                        throw "Expected a glance at an oncoming walker and return to the path. $($look.Line)"
                    }
                    Write-Host $look.Line
                }
            }
        }
    }
    $heads, $pigments, $grey, $closed = $portrait.Matches[0].Groups[1..4] | ForEach-Object { [int]$_.Value }
    if ($heads -ne $detailedHeads -or $pigments -gt $heads -or $grey -gt $heads -or $closed -gt $heads -or
        ($RequirePortraitMix -and ($pigments -lt 2 -or !$grey -or !$closed -or $closed -eq $heads))) {
        throw "Unexpected resident appearance and sleep counts. $($portrait.Line)"
    }
    if ($RequireHairWind) {
        $strands = Select-String -Path $log -Pattern 'TCE_STRANDS count=(\d+) attached=(\d+) wind_ms=([\d.]+) bend_cm=([\d.]+)' | Select-Object -Last 1
        if (!$strands) { throw 'No fine hair probe in this package.' }
        $hair = $strands.Matches[0].Groups
        if ($heads -lt 1 -or [int]$hair[1].Value -ne $heads -or [int]$hair[2].Value -ne $heads -or
            [double]$hair[3].Value -le 0 -or [double]$hair[4].Value -le 0 -or [double]$hair[4].Value -gt .09001) {
            throw "Expected wind-driven hair on every detailed portrait. $($strands.Line)"
        }
        Write-Host $strands.Line
    }
    Write-Host $portrait.Line
    $colour = Select-String -Path $log -Pattern 'TCE_CROWD_COLOUR_OK bodies=(\d+) heads=(\d+) limbs=(\d+)' | Select-Object -Last 1
    if (!$colour -or (Select-String -Path $log -Pattern 'TCE_CROWD_COLOUR_FAILED' -Quiet)) {
        throw 'Crowd appearance did not match resident dye, pigment and greying.'
    }
    $bodies, $simple, $segments = $colour.Matches[0].Groups[1..3] | ForEach-Object { [int]$_.Value }
    if ($bodies -lt ($simple + $heads) -or $segments -ne (4 * $simple) -or
        $actions -notmatch 'limbs=(\d+)' -or [int]$Matches[1] -ne ($segments + 8 * $heads)) {
        throw "Unexpected crowd appearance coverage. $($colour.Line)"
    }
    Write-Host $colour.Line
    $traits = Select-String -Path $log -Pattern 'TCE_FACE_KEYS count=(\d+) shapes=(\d+) pairs=(\d+) age_error=([0-9.]+)' | Select-Object -Last 1
    if (!$traits) { throw 'No face shape and age readback.' }
    $seenFaces, $shapeCount, $pairCount = $traits.Matches[0].Groups[1..3] | ForEach-Object { [int]$_.Value }
    if ($seenFaces -ne $heads -or $shapeCount -gt $pairCount -or $pigments -gt $pairCount -or
        $pairCount -gt $heads -or ($heads -and !$shapeCount) -or
        [double]$traits.Matches[0].Groups[4].Value -ge 1e-6 -or
        ($RequirePortraitMix -and ($shapeCount -lt 2 -or ($heads -gt $pigments -and $pairCount -le $pigments)))) {
        throw "Unexpected face shapes or age. $($traits.Line)"
    }
    Write-Host $traits.Line
    $sleeves = Select-String -Path $log -Pattern 'TCE_SLEEVES_OK count=(\d+) error_cm=([0-9.]+) seam_cm=([0-9.]+) pull_cm=([0-9.]+)' | Select-Object -Last 1
    if (!$sleeves -or (Select-String -Path $log -Pattern 'TCE_SLEEVES_FAILED' -Quiet) -or
        [int]$sleeves.Matches[0].Groups[1].Value -ne 2*$heads -or
        [double]$sleeves.Matches[0].Groups[2].Value -gt .15 -or
        [double]$sleeves.Matches[0].Groups[3].Value -gt .015 -or
        [double]$sleeves.Matches[0].Groups[4].Value -gt 1.401 -or
        ($RequirePortraitMix -and [double]$sleeves.Matches[0].Groups[4].Value -le 0)) {
        throw "Unexpected shoulder, cuff or sleeve fit. $($sleeves.Line)"
    }
    Write-Host $sleeves.Line
    $yoke = Select-String -Path $log -Pattern 'TCE_YOKE_OK count=(\d+) error_cm=([0-9.]+) lift_cm=([0-9.]+)' | Select-Object -Last 1
    if (!$yoke -or (Select-String -Path $log -Pattern 'TCE_YOKE_FAILED' -Quiet) -or
        [int]$yoke.Matches[0].Groups[1].Value -ne 2*$heads -or
        [double]$yoke.Matches[0].Groups[2].Value -ge .001 -or
        [double]$yoke.Matches[0].Groups[3].Value -gt 3.201 -or
        ($RequirePortraitMix -and [double]$yoke.Matches[0].Groups[3].Value -le 0)) {
        throw "Unexpected armhole movement. $($yoke.Line)"
    }
    Write-Host $yoke.Line
    $wrists = Select-String -Path $log -Pattern 'TCE_WRIST_OK count=(\d+) error_cm=([0-9.]+) pull_cm=([0-9.]+)' | Select-Object -Last 1
    if (!$wrists -or (Select-String -Path $log -Pattern 'TCE_WRIST_FAILED' -Quiet) -or
        [int]$wrists.Matches[0].Groups[1].Value -ne 2*$heads -or
        [double]$wrists.Matches[0].Groups[2].Value -gt .01 -or
        [double]$wrists.Matches[0].Groups[3].Value -gt 1.751 -or
        ($RequirePortraitMix -and [double]$wrists.Matches[0].Groups[3].Value -le 0)) {
        throw "Unexpected wrist alignment. $($wrists.Line)"
    }
    Write-Host $wrists.Line
    if ($RequireHarvestSpacing) {
        $space = Select-String -Path $log -Pattern 'TCE_HARVEST_SPACE_OK ' | Select-Object -Last 1
        $plot = Select-String -Path $log -Pattern 'TCE_PLOT_SPACE pairs=(\d+) arrival=(\d+) departure=(\d+) gap_cm=([\d.]+)' | Select-Object -Last 1
        if (!$space -or !$plot -or (Select-String -Path $log -Pattern 'TCE_HARVEST_SPACE_FAILED|TCE_PLOT_OVERLAP' -Quiet)) {
            throw "Shared patch, return trip or plot has overlapping residents or insufficient samples. Inspect $log."
        }
        Write-Host $plot.Line
        Write-Host $space.Line
    }
    if ($CloseFace) {
        $framed = Select-String -Path $log -Pattern "TCE_CLOSE_FACE_OK id=$FocusPerson slot=(\d+) " | Select-Object -Last 1
        if (!$framed -or [int]$framed.Matches[0].Groups[1].Value -ge $heads -or
            (Select-String -Path $log -Pattern 'TCE_CLOSE_FACE_FAILED' -Quiet)) {
            throw "Could not frame the head of resident $FocusPerson."
        }
        if ($RecordFrames) {
            # Check every requested view. A blocked orbit can cut to the
            # overhead camera for one tick and pass a final-frame check.
            $captures = @(Select-String -Path $log -Pattern 'TCE_DEMO_CAPTURE frame=(\d+) ')
            $views = @(Select-String -Path $log -Pattern "TCE_PORTRAIT_VIEW frame=(\d+) id=$FocusPerson ")
            $poses = @(Select-String -Path $log -Pattern "TCE_FACE_MOTION frame=(\d+) id=$FocusPerson ")
            if ($captures.Count -lt 2 -or $captures.Count -ne $views.Count -or $captures.Count -ne $poses.Count) {
                throw "Incomplete portrait of $FocusPerson. $($captures.Count) captures, $($views.Count) views and $($poses.Count) poses."
            }
            for ($index = 0; $index -lt $captures.Count; $index++) {
                foreach ($sample in @($captures[$index], $views[$index], $poses[$index])) {
                    if ([int]$sample.Matches[0].Groups[1].Value -ne $index) {
                        throw "Mismatched portrait at frame $index. $($sample.Line)"
                    }
                }
            }
        }
        Write-Host $framed.Line
        if ($RequireBite) {
            $bite = Select-String -Path $log -Pattern "TCE_MEAL id=$FocusPerson contacts=(\d+) lowered=(\d+) gap_cm=([0-9.]+) open=([0-9.]+) rest=([0-9.]+) gaze_z=(-?[0-9.]+) thumb=([0-9.]+) relaxed=([0-9.]+)" | Select-Object -Last 1
            if (!$bite -or [int]$bite.Matches[0].Groups[1].Value -lt 2 -or
                [int]$bite.Matches[0].Groups[2].Value -lt 2 -or [double]$bite.Matches[0].Groups[3].Value -gt 1.8 -or
                [double]$bite.Matches[0].Groups[4].Value -lt .9 -or [double]$bite.Matches[0].Groups[5].Value -gt .30 -or
                [double]$bite.Matches[0].Groups[6].Value -gt -.16 -or
                [double]$bite.Matches[0].Groups[7].Value -lt .98 -or [double]$bite.Matches[0].Groups[8].Value -gt .02) {
                throw "Expected fingertip contact with an opening jaw, then a lowered hand and downward gaze for resident $FocusPerson."
            }
            $look = Select-String -Path $log -Pattern "TCE_MEAL_GAZE id=$FocusPerson returns=(\d+) contact_z=([0-9.]+) return_z=(-?[0-9.]+)" | Select-Object -Last 1
            if (!$look -or [int]$look.Matches[0].Groups[1].Value -lt 1 -or
                [double]$look.Matches[0].Groups[2].Value -gt .06 -or
                [double]$look.Matches[0].Groups[3].Value -gt -.16) {
                throw "Expected gaze to release at lip contact and return to the lowering hand. $($look.Line)"
            }
            $nearEye = Select-String -Path $log -Pattern "TCE_MEAL_FOCUS id=$FocusPerson contact_cm=([\d.]+) return_cm=([\d.]+)" | Select-Object -Last 1
            if (!$nearEye -or [double]$nearEye.Matches[0].Groups[1].Value -gt .020 -or
                [double]$nearEye.Matches[0].Groups[2].Value -lt .025 -or
                [double]$nearEye.Matches[0].Groups[2].Value -gt .110) {
                throw "Expected the eyes to converge on the returning hands and relax at the lips. $($nearEye.Line)"
            }
            Write-Host $nearEye.Line
            $pose = Select-String -Path $log -Pattern "TCE_MEAL_POSE id=$FocusPerson reach_cm=([0-9.]+) lift_cm=([0-9.]+) nod_cm=([0-9.]+)" | Select-Object -Last 1
            if (!$pose -or [math]::Abs([double]$pose.Matches[0].Groups[1].Value - 2.2) -gt .15 -or
                [math]::Abs([double]$pose.Matches[0].Groups[2].Value - 1.4) -gt .15 -or
                [math]::Abs([double]$pose.Matches[0].Groups[3].Value - 2.3) -gt .25) {
                throw "Expected a forward shoulder lift and nod between release and contact. $($pose.Line)"
            }
            $lip = Select-String -Path $log -Pattern "TCE_MEAL_LIP id=$FocusPerson error_cm=([0-9.]+)" | Select-Object -Last 1
            if (!$lip -or [double]$lip.Matches[0].Groups[1].Value -gt .02) {
                throw "Expected the leading fingertip within 0.2 mm of the individual lip target. $($lip.Line)"
            }
            $rim = Select-String -Path $log -Pattern "TCE_MEAL_WRIST id=$FocusPerson samples=(\d+) inset_cm=(-?[\d.]+)" | Select-Object -Last 1
            if (!$rim -or [int]$rim.Matches[0].Groups[1].Value -le
                ([int]$bite.Matches[0].Groups[1].Value + [int]$bite.Matches[0].Groups[2].Value) -or
                [double]$rim.Matches[0].Groups[2].Value -lt .10) {
                throw "Expected the wrist rim inside the forearm through the reach. $($rim.Line)"
            }
            Write-Host $rim.Line
            Write-Host $lip.Line
            Write-Host $pose.Line
            Write-Host $look.Line
            Write-Host $bite.Line
        }
    }
    $sleep = Select-String -Path $log -Pattern 'TCE_HOME_SLEEP assigned=(\d+) entrance=(\d+) overflow=(\d+) sleep_overflow=(\d+) retained=(\d+)' | Select-Object -Last 1
    if (!$sleep) { throw 'Missing shared floor occupancy counts.' }
    $lying,$insideSleep,$overflow,$sleepOverflow,$retained = $sleep.Matches[0].Groups[1..5] | ForEach-Object { [int]$_.Value }
    if ($insideSleep -gt $lying -or $sleepOverflow -gt $overflow -or
        ($PSBoundParameters.ContainsKey('ExpectedHomeSleepers') -and $ExpectedHomeSleepers -ne $insideSleep)) {
        throw "Unexpected sleeping placements. $($sleep.Line)"
    }
    Write-Host $sleep.Line
    if ($ExpectedPlacedResidents) {
        $placed = Select-String -Path $log -Pattern 'TCE_HOME_PLACES assigned=(\d+) ' | Select-Object -Last 1
        if (!$placed -or [int]$placed.Matches[0].Groups[1].Value -ne $ExpectedPlacedResidents -or
            $lying -ne $ExpectedPlacedSleepers -or $overflow -ne 0 -or $retained -ne $ExpectedPlacedResidents) {
            throw "Expected $ExpectedPlacedResidents stable placements including $ExpectedPlacedSleepers sleepers. $($placed.Line) $($sleep.Line)"
        }
    }
    if ($ExpectedHomeResidents) {
        $room = Select-String -Path $log -Pattern 'TCE_HOME_PLACES assigned=\d+ entrance=(\d+)' | Select-Object -Last 1
        if (!$room -or [int]$room.Matches[0].Groups[1].Value -ne $ExpectedHomeResidents) {
            throw "Expected $ExpectedHomeResidents separate places in dwelling $Entrance. $($room.Line)"
        }
        Write-Host $room.Line
    }
    if ($RequireSharedHome) {
        $places = Select-String -Path $log -Pattern 'TCE_HOME_PLACES assigned=\d+ entrance=(\d+) min_gap_cm=([0-9.]+)' | Select-Object -Last 1
        if (!$places -or [int]$places.Matches[0].Groups[1].Value -lt 2 -or [double]$places.Matches[0].Groups[2].Value -lt 89) {
            throw "Expected separate resident poses in dwelling $Entrance."
        }
        Write-Host $places.Line
    }
    if ($ExpectedAction -ne 'Any') {
        if ($RequireFarmReach) {
            $reach = Select-String -Path $log -Pattern "TCE_FARM_REACH_OK id=$FocusPerson " | Select-Object -Last 1
            if (!$reach -or (Select-String -Path $log -Pattern 'TCE_FARM_REACH_FAILED' -Quiet)) {
                throw "Missing a continuous two-handed reach by farmer $FocusPerson."
            }
            Write-Host $reach.Line
            if ($checkFarmTask) {
                $op = Select-String -Path $log -Pattern "TCE_FARM_OPERATION id=$FocusPerson field=([1-9]\d*) task=(\w+) at_plot=(\d+) at_home=(\d+)" | Select-Object -Last 1
                if (!$op) { throw "No individual operation for farmer $FocusPerson." }
                $detail = $op.Matches[0].Groups
                $samples = [int][regex]::Match($reach.Line, 'samples=(\d+)').Groups[1].Value
                $threshing = $detail[2].Value -eq 'Thresh'
                if (($ExpectedWorkField -and [uint64]$detail[1].Value -ne $ExpectedWorkField) -or
                    ($ExpectedFarmOperation -ne 'Any' -and $detail[2].Value -ne $ExpectedFarmOperation) -or
                    $samples -lt 60 -or [int]$detail[3].Value -ne $(if ($threshing) { 0 } else { $samples }) -or
                    ($RequireHomeThreshing -and [int]$detail[4].Value -ne $samples)) {
                    throw "Farm task, plot or position mismatch. $($op.Line)"
                }
                if ($RequireSharedPlot) {
                    $crew = Select-String -Path $log -Pattern 'TCE_FARM_PLACES .*min_gap_cm=([\d.]+) .*focus_crew=(\d+)' | Select-Object -Last 1
                    if ($threshing -or !$crew -or [int]$crew.Matches[0].Groups[2].Value -lt 2 -or
                        [double]$crew.Matches[0].Groups[1].Value -lt 159) {
                        throw 'Expected separate positions for workers sharing a plot.'
                    }
                    Write-Host $crew.Line
                }
                if ($RequireFieldArrival) {
                    $arrival = Select-String -Path $log -Pattern "TCE_FIELD_ARRIVAL_OK id=(\d+) field=$ExpectedWorkField " |
                        Where-Object { [uint64]$_.Matches[0].Groups[1].Value -ne $FocusPerson } | Select-Object -First 1
                    if (!$arrival -or (Select-String -Path $log -Pattern 'TCE_FIELD_ARRIVAL_FAILED' -Quiet)) {
                        throw "Expected a coworker to walk into field $ExpectedWorkField and take up work."
                    }
                    Write-Host $arrival.Line
                }
                Write-Host $op.Line
            }
        }
        $count = [regex]::Match($actions, "\b$ExpectedAction=(\d+)")
        if (-not $count.Success -or [int]$count.Groups[1].Value -eq 0) { throw "No $ExpectedAction pose exercised the capture." }
    }
    if ($WatchBuilder -eq 'Active') {
        $choice = (Select-String -Path $log -Pattern 'TCE_WATCH_BUILDER id=' | Select-Object -Last 1).Line
        $id = [regex]::Match([string]$choice,'id=([1-9]\d*)').Groups[1].Value
        if (!$id -or -not (Select-String -Path $log -Pattern "TCE_BUILDER_CONTACT_OK id=$id " -Quiet) -or
            (Select-String -Path $log -Pattern 'TCE_BUILDER_CONTACT_FAILED' -Quiet)) {
            throw 'The followed worker did not match a building pose at the camera focus.'
        }
        Write-Host $choice
        if ($ExpectOffsiteTarget) {
            $away = Select-String -Path $log -Pattern "TCE_OFFSITE_OK id=$id building=$ExpectOffsiteTarget distance_m=([0-9.]+) home=(\d+) wrist_cm=([0-9.]+)" | Select-Object -Last 1
            if (!$away -or $choice -notmatch "source=individual building=$ExpectOffsiteTarget\b" -or
                [double]$away.Matches[0].Groups[1].Value -le 0.1 -or
                ($ValidateCutaway -and [uint64]$away.Matches[0].Groups[2].Value -eq 0) -or
                (Select-String -Path $log -Pattern "TCE_(POST|ROUND|ROOF|WALL)_CONTACT_\w+ id=$id " -Quiet)) {
                throw "Missing neutral pose for resident $id away from target $ExpectOffsiteTarget."
            }
            Write-Host $away.Line
        }
        if ($ExpectUnbracedSite) {
            if ($choice -notmatch "source=individual building=$ExpectUnbracedSite\b" -or
                !(Select-String -Path $log -Pattern "TCE_ROUND_WORK building=$ExpectUnbracedSite " -Quiet) -or
                (Select-String -Path $log -Pattern "TCE_(POST|ROUND|ROOF|WALL)_CONTACT_\w+ id=$id " -Quiet)) {
                throw "Expected builder $id at site $ExpectUnbracedSite without a contact pose."
            }
        }
        if ($RequireWallContact) {
            $checks = @('CONTACT')
            if ($RequireWallStroke) { $checks += 'STROKE' }
            foreach ($check in $checks) {
                $marker = "TCE_WALL_${check}"
                $hit = Select-String -Path $log -Pattern "${marker}_OK id=$id building=$RequireWallContact " | Select-Object -Last 1
                if (!$hit -or $choice -notmatch "building=$RequireWallContact\b" -or
                    (Select-String -Path $log -Pattern "${marker}_FAILED" -Quiet)) {
                    throw "Missing $check on the rising wall for builder $id on building $RequireWallContact."
                }
                if ($check -eq 'STROKE' -and ($hit.Line -notmatch 'returns=([1-9]\d*) seconds=([\d.]+)' -or
                    [int]$Matches[1] -gt 1.001 + 0.612*[double]$Matches[2])) {
                    throw "Expected complete wall strokes at human speed. $($hit.Line)"
                }
                if ($RequireContinuousWall -and $check -eq 'STROKE') {
                    $sync = Select-String -Path $log -Pattern 'TCE_SITE_SYNC paired=[1-9]\d* expired=0 matching=1' | Select-Object -Last 1
                    if (!$sync -or $hit.Line -notmatch 'interruptions=0\b') {
                        throw "Expected uninterrupted contact across a building revision. $($hit.Line)"
                    }
                    Write-Host $sync.Line
                }
                if ($RequireKneeling -and $check -eq 'CONTACT') {
                    if ($hit.Line -notmatch 'height_cm=([0-9.]+) .*kneeling=1\b' -or
                        [double]$Matches[1] -lt 21 -or [double]$Matches[1] -ge 55) {
                        throw "Builder $id did not kneel for a low wall pass."
                    }
                }
                Write-Host $hit.Line
            }
        }
        if ($RequireRoofContact) {
            $form = if ($RequireRoundStroke) { 'ROUND' } else { 'ROOF' }
            $touch = Select-String -Path $log -Pattern "TCE_${form}_CONTACT_OK id=$id building=$contactSite " | Select-Object -Last 1
            if (!$touch -or $choice -notmatch "building=$contactSite\b" -or
                (Select-String -Path $log -Pattern 'TCE_(ROUND|ROOF)_CONTACT_FAILED' -Quiet)) {
                throw "No verified scaffold and roof contact for builder $id on building $contactSite."
            }
            Write-Host $touch.Line
            if ($RequireRoundStroke) {
                $board = [regex]::Match($touch.Line,'board=(\d+) ').Groups[1].Value
                $access = Select-String -Path $log -Pattern "TCE_ROUND_WORK building=$contactSite board=$board reach_cm=[\d.]+ aligned=1 reachable=1" | Select-Object -Last 1
                if (!$board -or !$access) { throw 'The brace did not match an accessible board on the assigned sector.' }
                $mending = Select-String -Path $log -Pattern "TCE_BUILDING_REPAIR id=$contactSite " | Select-Object -Last 1
                if ($mending -and $mending.Line -notmatch "scaffolds=7 boards=2 board=$board$") {
                    throw 'The resident is working on a different platform from the active repair.'
                }
                Write-Host $access.Line
            }
            if ($RequireRoofStroke) {
                $stroke = Select-String -Path $log -Pattern "TCE_ROOF_STROKE_OK id=$id building=$contactSite " | Select-Object -Last 1
                if (!$stroke -or (Select-String -Path $log -Pattern 'TCE_ROOF_STROKE_FAILED' -Quiet)) {
                    throw 'No complete two-hand stroke on the installed roof.'
                }
                Write-Host $stroke.Line
            }
            if (!$PSBoundParameters.ContainsKey('Yaw')) {
                $view = Select-String -Path $log -Pattern "TCE_ROOF_VIEW id=$id inward=([0-9.-]+) aim_cm=100\.0" | Select-Object -Last 1
                if (!$view -or [double]$view.Matches[0].Groups[1].Value -lt 0.5) {
                    throw 'The automatic camera did not face in from outside the eave at torso height.'
                }
                Write-Host $view.Line
            }
        }
        if ($PSBoundParameters.ContainsKey('ExpectedBuilderSite')) {
            if ($choice -notmatch "building=$ExpectedBuilderSite\b") { throw "Wrong kernel work target. $choice" }
            $touch = Select-String -Path $log -Pattern "TCE_POST_CONTACT_OK id=$id building=$ExpectedBuilderSite " | Select-Object -Last 1
            if ($ExpectedBuilderSite -and !$touch) { throw "No measured hand contact for builder $id on building $ExpectedBuilderSite." }
            if ($touch) { Write-Host $touch.Line }
            if ($ExpectedCrew) {
                # Compare one probe frame. Contacts from different moments cannot prove shared work.
                if (!$touch -or $touch.Line -notmatch '\[(\s*\d+)\]LogTemp: Display: TCE_POST_CONTACT_OK ') { throw 'Missing contact frame.' }
                $frame = $Matches[1]
                $contacts = Select-String -Path $log -Pattern "\[$frame\]LogTemp: Display: TCE_POST_CONTACT_OK id=(\d+) building=$ExpectedBuilderSite part=(\d+) "
                $parts = @{}
                foreach ($worker in $ExpectedCrew) {
                    $hits = @($contacts | Where-Object { [uint64]$_.Matches[0].Groups[1].Value -eq $worker })
                    if ($hits.Count -ne 1) { throw "Expected one hand contact for resident $worker on building $ExpectedBuilderSite." }
                    $part = $hits[0].Matches[0].Groups[2].Value
                    if ($parts.ContainsKey($part)) { throw "Residents $worker and $($parts[$part]) share post $part." }
                    $parts[$part] = $worker
                }
                Write-Host "Crew verified on building $ExpectedBuilderSite ($($parts.Count) distinct posts)."
            }
        }
        if (!(Select-String -Path $log -Pattern "TCE_PANEL_PERSON id=$id epoch=" -Quiet)) {
            throw 'The resident inspector did not load the followed builder.'
        }
        if ($PSBoundParameters.ContainsKey('BuilderRadiusM')) {
            $where = [regex]::Match($choice,'x_m=(-?[0-9.]+) y_m=(-?[0-9.]+) ')
            if (!$where.Success) { throw 'Missing worker coordinates.' }
            $x = [double]::Parse($where.Groups[1].Value,[Globalization.CultureInfo]::InvariantCulture)
            $y = [double]::Parse($where.Groups[2].Value,[Globalization.CultureInfo]::InvariantCulture)
            $distance = [math]::Sqrt(($x-$FocusX)*($x-$FocusX) + ($y-$FocusY)*($y-$FocusY))
            if ($distance -gt $BuilderRadiusM) { throw "Builder $id is $distance m from the expected site." }
        }
        if ($ValidateCutaway) {
            $changes = @(Select-String -Path $log -Pattern 'TCE_CUTAWAY_OK (building=\d+ members=[1-9]\d*) visible=(\d)')
            if ($changes.Count -lt 3 -or (Select-String -Path $log -Pattern 'TCE_CUTAWAY_FAILED' -Quiet)) {
                throw 'Expected a roof to open, restore exactly and open again.'
            }
            $roof = $changes[0].Matches[0].Groups[1].Value
            for ($i=0; $i -lt 3; $i++) {
                if (!$changes[$i].Line.EndsWith("$roof visible=$($i % 2)")) { throw 'Roof or visibility changed unexpectedly.' }
            }
            Write-Host "Restored $roof"
            if ((Select-String -Path $log -Pattern 'TCE_INTERIOR_FLOOR_FAILED' -Quiet) -or
                ($RequireInteriorFloor -and !(Select-String -Path $log -Pattern 'TCE_INTERIOR_FLOOR_OK ' -Quiet))) {
                throw 'The inspected floor must cover the built area and follow terrain.'
            }
        }
    } elseif ($WatchBuilder -eq 'Empty') {
        $empty = (Select-String -Path $log -Pattern 'TCE_WATCH_BUILDER_EMPTY' | Select-Object -Last 1).Line
        $prior = [regex]::Match([string]$empty,'follow=(\d+)').Groups[1].Value
        if (!$prior -or $actions -notmatch '\bbuilding=0\b' -or
            -not (Select-String -Path $log -Pattern "TCE_DEMO_PRESENTATION .*follow=$prior\b" -Quiet)) {
            throw 'Expected no construction action and an unchanged camera selection.'
        }
    }
    Write-Host $actions
}
if ($RequireCrowdReuse) {
    $retained = Select-String -Path $log -Pattern 'TCE_CROWD_POSES builds=[1-9]\d* reused=[1-9]\d*' | Select-Object -Last 1
    if (!$retained) { throw 'No paused crowd frame reused the retained poses.' }
    Write-Host $retained.Line
}
if ($RequirePartialChannelUpdate) {
    $mesh = Select-String -Path $log -Pattern 'TCE_WATER_MESH reaches=\d+ vertices=(\d+) .* batches=(\d+)' | Select-Object -Last 1
    if (!$mesh -or [int]$mesh.Matches[0].Groups[2].Value -lt 2) { throw 'Expected multiple river batches.' }
    $total = [int]$mesh.Matches[0].Groups[1].Value
    $updates = @(Select-String -Path $log -Pattern 'TCE_CHANNEL_FIT local=\d+ changed=([1-9]\d*) ms=[\d.]+ updated=(\d+) vertices=(\d+)')
    if ($updates.Count -lt 3) { throw 'Expected river fits across the camera sweep.' }
    foreach ($update in $updates) {
        $fit = $update.Matches[0].Groups
        $sent = [int]$fit[3].Value
        if ([int]$fit[2].Value -le 0 -or $sent -lt 2*[int]$fit[1].Value -or $sent -ge $total) {
            throw "Missing or full water upload. $($update.Line)"
        }
        Write-Host $update.Line
    }
}
if ($ValidateCrowdSweep) {
    $pattern = 'TCE_CROWD_SWEEP frames=(\d+) minutes=([\d.]+) out_m=([\d.]+) back_m=([\d.]+) checks=(\d+) entered=(\d+) shifted=(\d+) moved=(\d+) changes=(\d+) head_delta=(\d+) rebuilt=(\d+) errors=(\d+)'
    $sweep = Select-String -Path $log -Pattern $pattern | Select-Object -Last 1
    if (!$sweep) { throw 'Missing camera sweep.' }
    $samples,$advance,$outbound,$returned,$checks,$entered,$shifted,$moving,$changes,$headDelta,$rebuilt,$invalid =
        $sweep.Matches[0].Groups[1..12] | ForEach-Object { [double]$_.Value }
    if ($samples -lt 60 -or $advance -le 0 -or $outbound -lt 59.9 -or $returned -gt .01 -or
        $checks -ne 5 -or $entered -lt 128 -or $shifted -lt 128 -or $moving -lt 128 -or
        $invalid -ne 0 -or $changes -lt 1 -or $headDelta -lt $changes -or $rebuilt -ne 0) {
        throw "Incomplete live transitions or incorrect motion history. $($sweep.Line)"
    }
    $history = Select-String -Path $log -Pattern 'TCE_YOKE_HISTORY changes=(\d+)' | Select-Object -Last 1
    if (!$history -or [int]$history.Matches[0].Groups[1].Value -le 0) {
        throw 'No movement in either shoulder during the live crowd sweep.'
    }
    Write-Host $history.Line
    Write-Host $sweep.Line
}
if ($ValidateCrowdLod) {
    if (-not (Select-String -Path $log -Pattern 'TCE_CROWD_LOD_SUMMARY_OK steps=3' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_CROWD_LOD_.*FAILED' -Quiet) -or
        @(Select-String -Path $log -Pattern 'TCE_RIG_SELECTION_OK').Count -lt 3 -or
        (Select-String -Path $log -Pattern 'TCE_RIG_SELECTION_FAILED' -Quiet) -or
        @(Select-String -Path $log -Pattern 'TCE_CROWD_LOD_STEP_OK').Count -ne 3) {
        throw 'Citizens lost terrain contact during a camera detail transition.'
    }
    if ($PSBoundParameters.ContainsKey('ExpectedFieldArea')) {
        # The probe flies away twice and returns to a frozen field. A check of
        # only the last contact can silently accept stale pre-flight geometry.
        $flight = (Get-Content -Raw -LiteralPath $log) -split 'TCE_CROWD_LOD_STEP_OK phase=[123]\b'
        if ($flight.Count -ne 4) { throw 'Missing camera transition boundaries.' }
        $views = foreach ($leg in $flight) {
            $counts = [regex]::Matches($leg,'TCE_FIELDS fields=\d+ crop_clusters=\d+ seedlings=\d+ leafy=\d+ headed=\d+ stubble=\d+')
            if (-not $counts.Count) { throw 'Field instances were not refreshed on a camera transition.' }
            $counts[-1].Value
        }
        foreach ($view in @(0,3)) {
            $lastBuild = $flight[$view].Substring($flight[$view].LastIndexOf('TCE_FIELDS fields='))
            $parts = foreach ($check in @('STAGE','COVER','MARGIN','WATER','CONTACT')) {
                $record = [regex]::Match($lastBuild,"TCE_FIELD_${check}_OK [^\r\n]+")
                if (-not $record.Success) { throw "Missing field $check at camera stop $view." }
                $record.Value -replace ' ms=[0-9.]+$',''
            }
            $state = $views[$view] + ($parts -join '|')
            if ($view -eq 0) { $original = $state }
            elseif ($state -ne $original) { throw "Frozen field changed on return. Before $original. After $state." }
        }
        Write-Host "TCE_FIELD_RETURN_OK $($views[3])"
    }
}
if ($ValidateCrowdLoads) {
    if (-not (Select-String -Path $log -Pattern 'TCE_CROWD_LOADS_OK' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_CROWD_LOADS_FAILED' -Quiet)) {
        throw 'Nearby residents beyond the first query batch lack load observations.'
    }
}
if ($TrailView -and (-not (Select-String -Path $log -Pattern 'TCE_DEMO_TRAIL_FOCUS x_m=' -Quiet) -or
    (Select-String -Path $log -Pattern 'TCE_DEMO_TRAIL_FOCUS_MISSING' -Quiet))) {
    throw 'No surveyed trail was available for the requested view.'
}
if ($ValidateTrailCache -and @(Select-String -Path $log -Pattern 'TCE_TRAIL_CACHE_OK overlap=[1-9][0-9]* differences=0').Count -lt 3) {
    throw 'Trail coverage did not remain stable across three overlapping camera windows.'
}
if ($ValidateTrails) {
    $trails = (Select-String -Path $log -Pattern 'TCE_TRAILS_OK' | Select-Object -Last 1).Line
    if (-not $trails -or (Select-String -Path $log -Pattern 'TCE_TRAILS_FAILED|TCE_TRAIL_MASK_FAILED|TCE_TRAIL_CACHE_FAILED' -Quiet)) {
        throw 'Surveyed trails, terrain material binding or grass clearance did not validate.'
    }
    Write-Host $trails
    if ($RequireSurveyWear -or $NoSurveyWear) {
        $survey = @(Select-String -Path $log -Pattern 'TCE_WEAR_WINDOW rev=\d+ tiles=(\d+) cells=(\d+) worn=(\d+) overlap=(\d+) changed=(\d+)')
        if (!$survey.Count -or (Select-String -Path $log -Pattern 'TCE_WEAR_WINDOW .* changed=[1-9]' -Quiet)) {
            throw 'Missing wear samples or unstable values in the shared map window.'
        }
        if ($ValidateTrailCache -and @($survey | Where-Object { [int]$_.Matches[0].Groups[4].Value -gt 0 }).Count -lt 3) {
            throw 'Missing overlap checks across all three wear windows.'
        }
        if ($RequireSurveyWear -and $Scenario -eq 'Winter') {
            # A new valley begins untrodden. A valid final texture alone
            # cannot show that the observer followed later monthly surveys.
            $previous = -1L
            $updates = 0
            foreach ($window in $survey) {
                $rev = [long]([regex]::Match($window.Line,'rev=(\d+)').Groups[1].Value)
                if ($rev -lt $previous) { throw 'Wear revision went backwards during the winter run.' }
                if ($rev -gt $previous -and [int]$window.Matches[0].Groups[3].Value) { ++$updates }
                $previous = $rev
            }
            if ([int]$survey[0].Matches[0].Groups[3].Value -or $updates -lt 2) {
                throw 'The winter run needs an empty opening survey and multiple populated revisions.'
            }
            Write-Host "TCE_WEAR_SEASON populated_revisions=$updates"
        }
        $last = $survey[-1].Matches[0].Groups
        if (($NoSurveyWear -and ([int]$last[1].Value -or [int]$last[3].Value)) -or
            ($RequireSurveyWear -and ![int]$last[3].Value) -or [int]$last[3].Value -gt [int]$last[2].Value) {
            throw 'Unexpected number of worn cells in the current view.'
        }
        Write-Host $survey[-1].Line
    }
    if ($RequireTrailStockClearance) {
        $retained = 0
        foreach ($pool in 'BuildingPoles','GatherableDeadwood','ThatchingGrass') {
            $row = Select-String -Path $log -Pattern "TCE_STOCK_CLEARANCE pool=$pool on_trail=(\d+) retained=(\d+)" | Select-Object -Last 1
            if (!$row -or ![int]$row.Matches[0].Groups[1].Value -or ![int]$row.Matches[0].Groups[2].Value) {
                throw "The replay must both exclude and retain samples of $pool."
            }
            $retained += [int]$row.Matches[0].Groups[2].Value
            Write-Host $row.Line
        }
        if ($trails -notmatch " stocks=$retained stock_overlap=0\b") {
            throw 'The trail check must inspect every retained wild stock sample.'
        }
    }
}
if ($RequireBroadleaf) {
    if (-not (Select-String -Path $log -Pattern 'TCE_BROADLEAF_WEATHER_OK count=[1-9][0-9]* dormancy=' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_BROADLEAF_WEATHER_FAILED' -Quiet)) {
        throw 'The broadleaf trees did not pass their retained-instance and seasonal material check.'
    }
    if ($ValidateFoliage -and -not (Select-String -Path $log -Pattern 'TCE_PLANT_CONTACT_OK pool=WoodlandBroadleaf count=[1-9]' -Quiet)) {
        throw 'No retained broadleaf tree passed the native terrain contact check.'
    }
}
if ($PSBoundParameters.ContainsKey('BroadleafShare') -and $BroadleafShare -eq 0 -and
    (Select-String -Path $log -Pattern 'TCE_BROADLEAF count=[1-9]' -Quiet)) {
    throw 'Disabled broadleaf presentation retained instances.'
}
if ($ValidateEarthworks) {
    $earthworks = (Select-String -Path $log -Pattern 'TCE_EARTHWORKS_OK' | Select-Object -Last 1).Line
    if (-not $earthworks -or (Select-String -Path $log -Pattern 'TCE_EARTHWORKS_FAILED|TCE_EARTHWORK_MASK_FAILED|TCE_EARTHWORK_CACHE_FAILED' -Quiet)) {
        throw 'Worked-earth coverage, terrain material binding or vegetation clearance did not validate.'
    }
    if ($PSBoundParameters.ContainsKey('ExpectedWorkedEarthworks') -and
        ($earthworks -notmatch 'worked=(\d+)' -or [int]$Matches[1] -ne $ExpectedWorkedEarthworks)) {
        throw 'The visible worked-earth count differs from the independent kernel inventory.'
    }
    Write-Host $earthworks
    $soil = Select-String -Path $log -Pattern 'TCE_WORKED_SOIL detail=(\d) interior=(\d+) mix=(\d+):(\d+) bytes=2097152\b' | Select-Object -Last 1
    if (!$soil -or [int]$soil.Matches[0].Groups[1].Value -ne [int](!$UniformWorkedSoil)) {
        throw 'Worked-earth texture or detail setting is missing.'
    }
    $samples = $soil.Matches[0].Groups
    if ($RequireVariedSoil -and ([int]$samples[2].Value -lt 2 -or [int]$samples[3].Value -ge [int]$samples[4].Value)) {
        throw 'No distinct disturbance values on fully worked texels.'
    }
    Write-Host $soil.Line
    if ($ValidateTrailCache -and @(Select-String -Path $log -Pattern 'TCE_EARTHWORK_CACHE_OK overlap=[1-9][0-9]* differences=0').Count -lt 3) {
        throw 'Worked-earth coverage did not remain stable across three overlapping camera windows.'
    }
}
if ($ValidateCrowdContact) {
    $contact=(Select-String -Path $log -Pattern 'TCE_CROWD_CONTACT_OK' | Select-Object -Last 1).Line
    if (-not $contact -or (Select-String -Path $log -Pattern 'TCE_CROWD_CONTACT_FAILED' -Quiet)) {
        throw 'Citizens did not pass the rendered terrain and collision checks.'
    }
    Write-Host $contact
}
if ($ValidateFoliage) {
    $poles = Select-String -Path $log -Pattern 'TCE_POLE_HABITAT_OK total=(\d+) leafy=(\d+) roots=([a-f0-9]{8})' | Select-Object -Last 1
    if ((Select-String -Path $log -Pattern 'TCE_POLE_HABITAT_FAILED' -Quiet) -or !$poles) {
        throw 'The rendered pole samples did not pass habitat, material and clearance checks.'
    }
    $poleData = $poles.Matches[0].Groups
    if (($RequireLeafyPoles -and (![int]$poleData[2].Value -or
         !(Select-String -Path $log -Pattern 'TCE_PLANT_CONTACT_OK pool=LeafyPoles count=[1-9].* traces=[1-9]' -Quiet))) -or
        ($BroadleafShare -eq 0 -and [int]$poleData[2].Value) -or
        ($ExpectedPoleRoots -and $poleData[3].Value -ne $ExpectedPoleRoots)) {
        throw "Unexpected pole roots or broadleaf presentation. $($poles.Line)"
    }
    Write-Host $poles.Line
    if (Select-String -Path $log -Pattern 'TCE_FIELD_(WATER|CONTACT|STAGE|COVER|MARGIN)_FAILED' -Quiet) {
        throw 'A rendered field failed its geometry, moisture, stage or cover check.'
    }
    foreach ($variant in @('A','B','C','D')) {
        if (-not (Select-String -Path $log -Pattern "TCE_PLANT_CONTACT_OK pool=Fern$variant count=" -Quiet)) {
            throw "Fern $variant did not run its terrain/contact check."
        }
    }
    if ((Select-String -Path $log -Pattern 'TCE_PLANT_CONTACT_FAILED' -Quiet) -or
        (($Scenario -in @('Crops','Village','Spike')) -and
         ((Select-String -Path $log -Pattern 'TCE_PLANT_CONTACT_OK pool=' | Measure-Object).Count -lt 5))) {
        throw 'Plant roots did not pass the terrain mesh and collision checks.'
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_TREE_EXCLUSION_CHECK tested=\d+ mismatches=0' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_TREE_EXCLUSION_CHECK .*mismatches=[1-9]' -Quiet)) {
        throw 'Woodland plot exclusions differ from the full scan.'
    }
    $canopies = @(Select-String -Path $log -Pattern 'TCE_CANOPY_EDGE total=(\d+) exposed=(\d+) short=(\d+) errors=(\d+)')
    if (!$canopies.Count) { throw 'Missing woodland scale readback.' }
    foreach ($view in $canopies) {
        $tree = $view.Matches[0].Groups
        if ([int]$tree[4].Value -or [int]$tree[3].Value -gt [int]$tree[2].Value -or
            [int]$tree[2].Value -gt [int]$tree[1].Value -or [int]$tree[1].Value -gt $WoodlandBudget) {
            throw "Invalid installed woodland canopy. $($view.Line)"
        }
    }
    Write-Host $canopies[-1].Line
    if ($WoodlandBudget -gt 0 -and -not (Select-String -Path $log -Pattern 'TCE_TREE_EXCLUSION_CHECK tested=[1-9]' -Quiet)) {
        throw 'No tree candidates reached the exclusion comparison.'
    }
    if (-not (Select-String -Path $log -Pattern 'TCE_GRASS_EXCLUSION_CHECK tested=\d+ mismatches=0' -Quiet) -or
        (Select-String -Path $log -Pattern 'TCE_GRASS_EXCLUSION_CHECK .*mismatches=[1-9]' -Quiet)) {
        throw 'Nearby grass exclusions differ from the full plot scan.'
    }
    # Check all comparisons and require a sample for active cover. An empty
    # scene or disabled channel may have no texture to compare.
    if (Select-String -Path $log -Pattern 'TCE_COVER_ROWS .*matches=0' -Quiet) {
        throw 'Parallel ground cover differs from the full serial raster.'
    }
    if (!$NoCoverMask -and (Select-String -Path $log -Pattern 'TCE_COVER_MASK_OK roots=[1-9]' -Quiet)) {
        $rows = Select-String -Path $log -Pattern 'TCE_COVER_ROWS bands=[1-9]\d* roots=[1-9]\d* plots=\d+ bytes=[1-9]\d* matches=1' |
            Select-Object -Last 1
        if (!$rows) { throw 'Missing active ground cover raster comparison.' }
        Write-Host $rows.Line
    }
    if ($GrassBudget -gt 0 -and -not (Select-String -Path $log -Pattern 'TCE_GRASS_EXCLUSION_CHECK tested=[1-9]' -Quiet)) {
        throw 'No grass candidates reached the exclusion comparison.'
    }
}
if ($LocalAssets -and (Select-String -Path $log -Pattern 'TCE_LOCAL_MATERIAL ' | Measure-Object).Count -ne 3) { throw 'Local materials did not load.' }
if ($Scenario -eq 'Night') {
    if (-not (Select-String -Path $log -Pattern 'TCE_PANEL_STATE:.*"connection":"open"' -Quiet)) { throw 'Embedded panels did not connect to the kernel.' }
    $timing = (Select-String -Path $log -Pattern 'TCE_DEMO_FRAME_MS' | Select-Object -Last 1).Line
    $value = [regex]::Match($timing,'p99=([0-9.]+)').Groups[1].Value
    if (-not $value -or [double]::Parse($value,[Globalization.CultureInfo]::InvariantCulture) -gt 16.667) {
        throw "Night village exceeded the 60 fps p99 budget. Inspect $log."
    }
}
if (Test-Path (Join-Path $run 'worlds\.session.json')) { throw 'Unreal left an active session marker after closing.' }
$imageArgument = $arguments | Where-Object { $_.StartsWith('-TCEDemoImage=') } | Select-Object -First 1
if ($imageArgument) {
    $imageName = [IO.Path]::GetFileName($imageArgument.Substring('-TCEDemoImage='.Length))
    $image = Join-Path $PackageDirectory "TCE/Saved/Screenshots/Windows/$imageName"
    if (-not (Test-Path -LiteralPath $image) -or (Get-Item -LiteralPath $image).LastWriteTime -lt $started) {
        throw "Unreal did not produce a fresh $imageName capture."
    }
    Copy-Item -LiteralPath $image -Destination (Join-Path $run $imageName)
    # PNG IHDR dimensions are unsigned, big-endian values. Read only the header.
    $header = New-Object byte[] 24
    $stream = [IO.File]::OpenRead($image)
    try {
        if ($stream.Read($header,0,24) -ne 24 -or
            [BitConverter]::ToString($header,0,16) -ne '89-50-4E-47-0D-0A-1A-0A-00-00-00-0D-49-48-44-52') {
            throw "Invalid PNG header in $imageName."
        }
    } finally { $stream.Dispose() }
    $width = [Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($header,16))
    $height = [Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($header,20))
    Write-Host "TCE_CAPTURE width=$width height=$height requested=2560x1440"
    if ($Require1440p -and ($width -ne 2560 -or $height -ne 1440)) {
        throw "Expected 2560x1440 but Unreal captured ${width}x${height}. Inspect $run."
    }
    if ($RequireFallowRelief) {
        if (!(Select-String -Path $log -Pattern 'TCE_DEMO_START target=870480 minute=870480' -Quiet) -or
            !(Select-String -Path $log -Pattern 'TCE_FIELD_STAGE_OK fallow=2980 prepared=0 sown=0 reaped=0' -Quiet) -or
            !(Select-String -Path $log -Pattern 'TCE_FIELD_CONTACT_OK fields=8 .*area_m2=15441\.000 ' -Quiet) -or
            !(Select-String -Path $log -Pattern 'TCE_DEMO_CROPS seedlings=0 leafy=0 headed=0 stubble=0' -Quiet) -or
            (Select-String -Path $log -Pattern 'TCE_FIELD_\w+_FAILED' -Quiet)) {
            throw 'Expected the eight fallow plots at noon on the day 545 bench save.'
        }
        # World and framing above fix a patch inside the nearest field,
        # clear of the lone resident, the path and the inspection panel.
        Add-Type -AssemblyName System.Drawing
        $soilFrame = [Drawing.Bitmap]::new($image)
        try {
            $sum = $squares = 0.0
            $count = 0
            for ($x = 540; $x -lt 836; $x += 2) {
                for ($y = 525; $y -lt 646; $y += 2) {
                    $pixel = $soilFrame.GetPixel($x,$y)
                    $grey = [Math]::Round(.299*$pixel.R + .587*$pixel.G + .114*$pixel.B)
                    $sum += $grey
                    $squares += $grey*$grey
                    ++$count
                }
            }
            $mean = $sum/$count
            $spread = [Math]::Sqrt([Math]::Max(0.0,$squares/$count - $mean*$mean))
            Write-Host "TCE_FALLOW_RELIEF samples=$count mean=$mean deviation=$spread"
            if ($mean -lt 121 -or $mean -gt 135 -or $spread -lt 4.9 -or $spread -gt 9) {
                throw 'Expected shaded clods in fallow soil at the reference brightness.'
            }
        } finally { $soilFrame.Dispose() }
    }
    if ($RequireWetShade) {
        if (!(Select-String -Path $log -Pattern 'TCE_DEMO_START target=431280 minute=431280' -Quiet) -or
            !(Select-String -Path $log -Pattern 'TCE_GROUND_WEATHER_OK soil=1\.0000 precip_mm=20\.997 ' -Quiet) -or
            !(Select-String -Path $log -Pattern 'TCE_VIEW_EDGE .*focus_m=800\.0,1980\.0' -Quiet)) {
            throw 'Wet shade needs the day 240 seed 7 noon trail and its original camera.'
        }
        # Sample the diagonal trunk shadow before it crosses the path.
        # Both neighbouring strips lie on the same wet ground.
        Add-Type -AssemblyName System.Drawing
        $wetFrame = [Drawing.Bitmap]::new($image)
        try {
            $bands = foreach ($offset in -18,0,18) {
                $sum = 0.0
                $count = 0
                for ($x=1050; $x -le 1200; $x+=2) {
                    $y = [int][Math]::Round(459 + ($x-970)*0.52) + $offset - 3
                    foreach ($j in -2..2) {
                        $pixel = $wetFrame.GetPixel($x,$y+$j)
                        $sum += 0.2126*$pixel.R + 0.7152*$pixel.G + 0.0722*$pixel.B
                        $count++
                    }
                }
                [Math]::Round($sum/$count,2)
            }
        } finally { $wetFrame.Dispose() }
        $groundLuma = ($bands[0]+$bands[2])/2
        $gap = [Math]::Abs($groundLuma-$bands[1])
        Write-Host "TCE_WET_SHADE left=$($bands[0]) shadow=$($bands[1]) right=$($bands[2]) gap=$gap"
        if ($groundLuma -lt 45 -or $groundLuma -gt 145 -or $gap -gt 0.14*$groundLuma) {
            throw 'Heavy precipitation should leave a readable surface without a sharp solar shadow.'
        }
    }
    if ($RequireDawnSky) {
        # A clear patch to the left of the treetops in the spring entrance view.
        # Validate actual pixels, including a brighter horizon below the upper sky.
        Add-Type -AssemblyName System.Drawing
        $bitmap = [Drawing.Bitmap]::new($image)
        try {
            $bands = foreach ($y0 in 0.12,0.35) {
                $sum = 0.0
                foreach ($i in 0..15) {
                    foreach ($j in 0..7) {
                        $c = $bitmap.GetPixel([int]($width*(0.08+0.015*$i)),[int]($height*($y0+0.006*$j)))
                        $sum += 0.2126*$c.R + 0.7152*$c.G + 0.0722*$c.B
                    }
                }
                [math]::Round($sum/128, 2)
            }
        } finally { $bitmap.Dispose() }
        Write-Host "TCE_DAWN_LUMA upper=$($bands[0]) lower=$($bands[1])"
        if ($bands[0] -lt 45 -or $bands[1] -gt 245 -or ($bands[1]-$bands[0]) -lt 8) {
            throw 'Dawn sky is too dark, clipped or missing the horizon gradient.'
        }
    }
}
Select-String -Path $log -Pattern 'TCE_(SMOKE_OK|SPIKE_RESULT|DEMO_FRAME_MS|DEMO_TIMING|DEMO_LOAD_FAILED|M3_OK)' | ForEach-Object { Write-Host $_.Line }
if ($ProfileFrames) {
    $csv = Join-Path $run 'TCEFrames.csv'
    if (!(Test-Path -LiteralPath $csv)) { throw "Missing Unreal frame profile in $run." }
    $timed = Select-String -Path $log -Pattern 'TCE_DEMO_FRAME_MS .*samples=(\d+)' | Select-Object -Last 1
    if (!$timed) { throw 'No measured frame count to compare with the CSV.' }
    $expected = [int]$timed.Matches[0].Groups[1].Value
    # Unreal repeats the header at the end with late counters appended.
    # Some unrelated counter names repeat, so use positional fields.
    $header = (Get-Content -LiteralPath $csv -Tail 2)[0].Split(',')
    $stats = @('FrameTime','RHI/DrawCalls','RHI/PrimitivesDrawn','RenderThreadTime',
               'Exclusive/RenderThread/PrepareDistanceFieldScene','Exclusive/RenderThread/EventWait',
               'GameThread/TCEObserver','GameThread/TCECrowd','GameThread/TCEHomePlaces','GameThread/TCEBuildings',
               'GameThread/TCESnapshot','GameThread/TCEReplies','GameThread/TCEContacts',
               'GameThread/TCETerrainLod','GameThread/TCEGroundMasks','GameThread/TCEFoliage','GameThread/TCEFieldView')
    $values = @{}
    $columns = @{}
    foreach ($stat in $stats) {
        $index = [array]::IndexOf($header,$stat)
        if ($index -ge 0) {
            $columns[$stat] = $index
            $values[$stat] = [Collections.Generic.List[double]]::new()
        }
    }
    foreach ($required in 'FrameTime','GameThread/TCEObserver','GameThread/TCECrowd','RHI/DrawCalls') {
        if (!$columns.ContainsKey($required)) { throw "Unreal profile lacks $required." }
    }
    Add-Type -AssemblyName Microsoft.VisualBasic
    $parser = [Microsoft.VisualBasic.FileIO.TextFieldParser]::new($csv)
    $parser.SetDelimiters(',')
    try {
        $null = $parser.ReadFields()
        while (!$parser.EndOfData) {
            $fields = $parser.ReadFields()
            if ($fields[0] -eq 'EVENTS') { break }
            foreach ($name in $columns.Keys) {
                $i = $columns[$name]
                # Counters absent before their first use have value zero.
                $v = if ($i -lt $fields.Count) { [double]::Parse($fields[$i],[Globalization.CultureInfo]::InvariantCulture) } else { 0.0 }
                $values[$name].Add($v)
            }
        }
    } finally { $parser.Dispose() }
    $n = $values['FrameTime'].Count
    if ($n -lt 2 -or [math]::Abs($expected-$n) -gt 2) { throw "Profile has $n frames for $expected measured samples." }
    # Preserve frame alignment before sorting each series for percentiles.
    $observerTimings = {
        param([int]$row)
        foreach ($name in $stats) {
            if ($name.StartsWith('GameThread/TCE') -and $values.ContainsKey($name)) {
                "$($name.Substring(11))=$($values[$name][$row])"
            }
        }
    }
    # FrameTime records the interval ending at the start of that row.
    # Pair each complete interval with the observer work inside it. The
    # first interval predates capture and the last row has no end sample.
    $aligned = 0..($n-2)
    $slow = @($aligned | Where-Object { $values['FrameTime'][$_+1] -gt (1000.0/60) })
    $worst = $aligned | Sort-Object { $values['FrameTime'][$_+1] } -Descending | Select-Object -First 3
    Write-Host "TCE_FRAME_BUDGET target_fps=60 paired=$($n-1) over=$($slow.Count)"
    foreach ($frame in $worst) {
        $timings = & $observerTimings $frame
        Write-Host "TCE_SLOW_FRAME index=$frame elapsed_ms=$($values['FrameTime'][$frame+1]) $timings"
    }
    $peaks = 0..($n-1) | Sort-Object { $values['GameThread/TCEObserver'][$_] } -Descending | Select-Object -First 3
    foreach ($frame in $peaks) {
        $timings = & $observerTimings $frame
        Write-Host "TCE_OBSERVER_PEAK index=$frame previous_frame_ms=$($values['FrameTime'][$frame]) $timings"
    }
    foreach ($stat in $stats) {
        if (!$values.ContainsKey($stat)) { continue }
        $series = $values[$stat]
        $series.Sort()
        $mean = [math]::Round(($series | Measure-Object -Average).Average,4)
        $p99 = $series[[int][math]::Floor(0.99*$n)]
        Write-Host "TCE_PROFILE stat=$stat mean=$mean p99=$p99 frames=$n"
    }
}
Write-Host "Packaged $Scenario passed. Evidence: $run"
exit 0
