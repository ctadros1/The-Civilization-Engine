// Payloads of the observer protocol (ADR-0001), as plain TypeScript values. Builders produce the
// FlatBuffers bytes of commands and queries; decoders turn the host's payloads into objects the UI
// can keep. Generated code (src/schema/generated) never leaks past this module.

import * as flatbuffers from "flatbuffers";
import * as W from "../schema/generated/tce/wire.js";

export interface PresetInfo {
  id: string;
  name: string;
  description: string;
  isDefault: boolean;
}

export interface ActivityInfo {
  id: string;
  /** "Gather plants" */
  name: string;
  /** "gathering wild plants" */
  doing: string;
}

export interface GoodInfo {
  id: string;
  /** "Meat" */
  name: string;
  /** "food", "fuel", "material" or "tool" */
  purpose: string;
  /** Food energy, kcal per kilogram (0 for fuel). */
  kcalPerKg: number;
  /** How it is eaten: "raw", "cooked" or "never" (a recipe makes it food first). */
  eaten: string;
  /** For a tool, hours of use a standard tool lasts; stores count tools in standard tools. 0 for
   * other goods, counted in kilograms. */
  toolLifeH: number;
}

export interface SkillInfo {
  id: string;
  /** "Milling" */
  name: string;
}

/** A person's level in a skill. */
export interface SkillLine {
  /** An index into Welcome.skills. */
  skill: number;
  /** 0–1. */
  level: number;
}

/** A technique people know, learn and can lose (M3b slice M; ADR-0008). */
export interface TechniqueInfo {
  id: string;
  /** "Shaping stone" */
  name: string;
  /** What a competent person can do, completing "A competent person can ...". */
  can: string;
  /** An index into Welcome.skills of the skill whose practice it is, or -1. */
  domain: number;
  /** Its prerequisites in words; empty for none. */
  requires: string;
  /** Hours of work beside someone who knows it that teach it. */
  learnH: number;
  /** Children brought up in a household that knows it learn it at the work's age. */
  upbringing: boolean;
}

/** What a person knows of a technique (M3b slice M). */
export interface KnowLine {
  /** An index into Welcome.techniques. */
  technique: number;
  state: "heard" | "learning" | "known";
  /** Hours learnt beside someone who knows it, and the hours that teach it. */
  hours: number;
  learnH: number;
  sinceMinute: number;
  /** How it came, in words rendered by the kernel ("taught by Wren"). */
  source: string;
  /** Who it came from (0 = nobody). */
  sourcePerson: number;
  usedMinute: number;
}

export interface CropInfo {
  id: string;
  /** "Emmer wheat" */
  name: string;
  /** Indexes into Welcome.goods: the grain it yields and the seed it is sown from. */
  good: number;
  seedGood: number;
}

/** A property regime a new world can be made under (M3a slice K; ADR-0007). */
export interface RegimeInfo {
  id: string;
  /** "Household fields" */
  name: string;
  description: string;
  isDefault: boolean;
  /** Its rules, rendered by the kernel, one sentence each. */
  rules: string[];
}

/** A start a new world may be created with (wire 1.123; brief start-technology.md): techniques
 * its founders bring besides the people profile's. A set people carry, never an era. */
export interface StartInfo {
  id: string;
  /** "Kilns and copper" */
  name: string;
  description: string;
  /** Indexes into Welcome.techniques of the techniques it adds. */
  techniques: number[];
  /** What it adds, in the kernel's words, one sentence each. */
  adds: string[];
  /** Wire 1.128: what a world made with it says of itself, for a labelled scenario (machines or
   * homes in place on the first day); empty for a start that is knowledge alone. */
  scenarioMark: string;
  /** Wire 1.128: the founding bands a scenario is meant for; 0 for none. */
  bands: number;
}

/** A culture a founding group may be created under (wire 1.123; brief culture-priors.md): a
 * prior on how its founders are drawn, never a trait of the group. */
export interface CultureInfo {
  id: string;
  /** "Households first" */
  name: string;
  description: string;
  /** What it shifts, in the kernel's words, one sentence each. */
  shifts: string[];
}

export interface Welcome {
  host: string;
  version: string;
  presets: PresetInfo[];
  mapSizes: number[];
  cellSizeM: number;
  contentFingerprint: string;
  defaultMapSize: number;
  speed1x: number;
  speedMultipliers: number[];
  /** The Accelerated speeds as multiples of 1x: 60, 600 and Max (Infinity). Wire 1.23. */
  acceleratedMultipliers: number[];
  /** The activity catalogue, in the order people's activity indices refer to. */
  activities: ActivityInfo[];
  /** Labels of decision-receipt reasons, by code. */
  reasons: Record<number, string>;
  bandSizeMin: number;
  bandSizeMax: number;
  bandSizeDefault: number;
  /** The goods catalogue, in the order stores and loads refer to. */
  goods: GoodInfo[];
  /** The crops catalogue, in the order fields refer to. */
  crops: CropInfo[];
  /** The skills catalogue, in the order people's skills refer to. */
  skills: SkillInfo[];
  /** The property regimes a new world can be made under. */
  regimes: RegimeInfo[];
  /** The techniques, in the order people's knowledge refers to. */
  techniques: TechniqueInfo[];
  /** Wire 1.47 (M4c slice AJ): the ideologies, which the observer may tell someone of. */
  ideologies: IdeologyInfo[];
  /** Wire 1.62 (M6a slice AZ): the diseases, which the observer may bring to someone. */
  diseases: DiseaseInfo[];
  /** Wire 1.123: the starts a new world may be created with; empty from an older host. */
  starts: StartInfo[];
  /** Wire 1.123: the cultures a founding group may be created under; empty from an older host. */
  cultures: CultureInfo[];
  /** Wire 1.125: the fewest years in which worlds of some sizes would find out all there is, at a
   * pace of 1; empty from an older host. */
  finding: FindingYears[];
}

/** The fewest years in which `people` people would find out every technique founders lack. */
export interface FindingYears {
  people: number;
  years: number;
}

/** A disease content names (wire 1.62): how it passes, in words ("by water and between those
 * who share a home"). */
export interface DiseaseInfo {
  id: string;
  name: string;
  routes: string;
}

/** An ideology content names (wire 1.47). */
export interface IdeologyInfo {
  id: string;
  name: string;
  legitimacy: string;
}

export interface WorldInfo {
  worldId: string;
  name: string;
  seed: bigint;
  presetId: string;
  width: number;
  height: number;
  cellSizeM: number;
  seaLevelM: number;
  minElevationM: number;
  maxElevationM: number;
  generatorVersion: number;
  lakes: number;
  reaches: number;
  riverLengthKm: number;
  maxDischargeM3s: number;
  gentleLandFraction: number;
  landFraction: number;
  oceanFraction: number;
  generation: number;
  contentChanged: boolean;
  createdUnixMs: number;
  /** The property regime it lives under, fixed when it was made (M3a slice K). */
  regimeId: string;
  regimeName: string;
  /** Wire 1.123: the start it was created with, by content id and name; both empty for a world
   * whose founders brought the people profile's techniques alone, or from an older host. */
  startId: string;
  startName: string;
  /** Wire 1.125: how fast things are found out there, in thousandths of the content's pace. */
  findingPace: number;
  /** Wire 1.128: what a world made from a labelled scenario says of itself, in the kernel's words;
   * empty for any other. */
  scenarioMark: string;
}

export interface Clock {
  minute: number;
  year: number;
  month: number;
  day: number;
  hour: number;
  minuteOfHour: number;
  season: string;
  paused: boolean;
  /** Simulated seconds per real second; Infinity for Max. */
  speed: number;
  /** How the kernel advances: by the minute, or a day at a time with frames only at midnight
   * (ADR-0011). Wire 1.23. */
  mode: "detailed" | "accelerated";
  /** Today's weather on the valley floor (wire 1.24, ADR-0012); null from an older host. */
  weather: DayWeather | null;
  /** Settlements away from the observer's focus are lived by household (wire 1.93, ADR-0032
   * §6), as the observer chose; false: every settlement in detail. */
  resolutionByFocus: boolean;
  /** Homes where a lamp burns for work now (wire 1.99, M10b slice DU); 0 from an older host. */
  litHomes: number;
  /** The minute the world's first lamp was lit for work, or null before (wire 1.99). */
  firstLampMinute: number | null;
}

/** A day's weather on the valley floor (wire 1.24, M3c slice U). */
export interface DayWeather {
  /** Rain and snow, mm of water. */
  precipMm: number;
  meanC: number;
  minC: number;
  maxC: number;
  /** Snow lying, mm of water. */
  snowMm: number;
  /** The soil water under the wild cover, as a share of what the soil holds. */
  soil: number;
  /** Rendered by the kernel: "6 °C, light rain; snow lying". */
  words: string;
  /** The lowest height at which snow lies, metres; Infinity when it lies nowhere, or from a
   * host before wire 1.25. */
  snowLineM: number;
  /** The day's mean wind, m/s, the direction it blows from (degrees clockwise from north), and
   * its strongest gust, m/s (wire 1.67, M6b slice BC); 0 from an older host. */
  windMs: number;
  windFromDeg: number;
  gustMs: number;
  /** The water exposed thatch holds as a share of its dry mass, and that share on an average
   * day (wire 1.67). */
  fuelMoisture: number;
  fuelUsual: number;
  /** Rendered by the kernel: "a gentle breeze from the west-south-west, gusts to 7 m/s; thatch
   * drier than usual"; empty from an older host. */
  windWords: string;
  /** The moisture at and above which exposed fuel does not catch at all, the people's fire rule
   * (wire 1.122; ADR-0022 §14); 0 from an older host. */
  fuelExtinction: number;
  /** Whether today's fuel is too damp to catch, by the kernel's own rule: no covering catches
   * from a neighbour's fire today (wire 1.122); false from an older host. */
  fuelTooDamp: boolean;
}

/** One month's weather on the valley floor, beside what the month usually brings (wire 1.24). */
export interface WeatherMonth {
  /** The world's first year is 1. */
  year: number;
  /** 0 for January. */
  month: number;
  /** Days recorded: fewer than the month has while it is under way. */
  days: number;
  precipMm: number;
  usualMm: number;
  wetDays: number;
  meanC: number;
  usualC: number;
  minC: number;
  maxC: number;
  frostDays: number;
  snowDays: number;
  /** The soil water under the wild cover, on average, as a share of what the soil holds. */
  soil: number;
  /** Whether the observer's drought held the weather on any of its days (wire 1.63). */
  held: boolean;
}

/** Every month's weather (wire 1.24). */
export interface WeatherReport {
  rev: number;
  /** The height the weather is for, metres. */
  heightM: number;
  /** The landscape's mean annual precipitation, mm. */
  annualMm: number;
  today: DayWeather | null;
  /** Oldest first; the last is the month under way. */
  months: WeatherMonth[];
  /** Today's month, 0 for January. */
  month: number;
  /** The observer's drought while it holds, in words; empty when none holds (wire 1.63). */
  drought: string;
  /** The observer's forcing on the climate, in words; empty when none was set (wire 1.96). */
  climate: string;
}

export interface Task {
  name: string;
  stage: string;
  fraction: number;
  cancellable: boolean;
}

export interface Recovery {
  reason: string;
  saveFile: string;
  saveLabel: string;
  simMinute: number;
  worldName: string;
}

export type Sex = "female" | "male";

/** One living person as the snapshot carries them (ADR-0003 §2.3). */
export interface PersonBrief {
  id: number;
  /** Where they are at the snapshot's minute, metres from the north-west corner. */
  x: number;
  y: number;
  /** Index into Welcome.activities. */
  activity: number;
  /** The walk they are on (0 = none) and its revision. */
  trip: number;
  tripRev: number;
  sex: Sex;
  ageYears: number;
  household: number;
  asleep: boolean;
  /** Wire 1.94 (M9b slice DK, ADR-0032 §6): for someone whose settlement is lived by household,
   * the minute the block of their day they are in ends, drawn where it is done; 0 when not. */
  blockUntilMinute: number;
}

/** Wire 1.74 (M6c slice BJ): a band not yet home or dispersed: who of it are going, the home it
 * goes to, metres, and in words. */
export interface BandBrief {
  id: number;
  from: number;
  /** False while it is called and not yet out. */
  out: boolean;
  members: number[];
  x: number;
  y: number;
  words: string;
}

export interface SettlementBrief {
  id: number;
  name: string;
  x: number;
  y: number;
  foundedMinute: number;
  population: number;
  /** Days of food in its households' stores at its people's needs. */
  foodDays: number;
  /** Its food has run short and not yet recovered. */
  foodShort: boolean;
  /** Grain threshed from its fields this harvest, kilograms. */
  harvestKg: number;
  /** How it was founded, in the kernel's words (wire 1.49, ADR-0018 §1). */
  founding: string;
  /** Its accounts over the past year, in the kernel's words; empty when nothing changed. */
  year: string;
  /** When its last resident died or left; -1 while it is lived in. */
  abandonedMinute: number;
  /** Wire 1.51 (M5a slice AM): visits and marriages between it and other settlements last
   * year and this year so far, in the kernel's words; empty when there were none. */
  contacts: string;
  /** Wire 1.53 (M5a slice AO): households of it gathered to found a settlement, still gathering
   * or ended in the past year, each in the kernel's words. */
  coalitions: string[];
  /** Wire 1.56 (M5b slice AR): its way of building on the three clocks (how it was founded to
   * build, its households' taste now, the year's new buildings and its standing ones), in the
   * kernel's words; empty with nothing to say. */
  style: string;
  /** Wire 1.93 (M9b slice DK, ADR-0032 §1): its day is lived household by household at
   * midnight, its people at home between; false when it is lived in detail. */
  householdResolved: boolean;
  /** Wire 1.123: the culture its founding group was created under, by content id and name (a
   * prior on how its founders were drawn, kept as provenance); both empty for none. */
  foundingCulture: string;
  foundingCultureName: string;
}

/** How the world keeps up with the speed chosen for it (wire 1.126, live scale L02). */
export interface WorldPace {
  /** Simulated seconds really lived a second of real time; null until the host can tell. */
  achievedSpeed: number | null;
  /** Real seconds the world is owed, 30 at most. */
  owedSeconds: number;
  /** The host's words: "keeping pace", "catching up" or "behind". */
  words: string;
}

export interface Snapshot {
  world: WorldInfo | null;
  clock: Clock | null;
  /** Told while the clock runs at a Detailed speed; null at others, paused, while running ahead,
   * and from a host before wire 1.126. */
  pace: WorldPace | null;
  task: Task | null;
  recovery: Recovery | null;
  lastError: string | null;
  lastAutosaveUnixMs: number;
  people: PersonBrief[];
  /** Everybody living, listed in `people` or not (wire 1.127). */
  living: number;
  /** `people` is a sample of them: only where many live, and only on a connection that has asked
   * for the people in its view (`getPeople`). */
  peopleSampled: boolean;
  settlements: SettlementBrief[];
  /** The newest chronicle entry's sequence number (0 = none). */
  chronicleHead: number;
  /** Changes whenever a field is marked out or changes stage (0 = no fields). */
  fieldsRev: number;
  /** Changes whenever ground is claimed for a building or work on one moves on (0 = none). */
  buildingsRev: number;
  /** Changes whenever the paths are surveyed: monthly, and when a world is made or loaded. */
  pathsRev: number;
  /**
   * Changes whenever a household posts terms, a trade is made or a want goes unmet (0 = nothing
   * offered or traded yet).
   */
  marketsRev: number;
  /** Changes whenever a workshop opens, closes, makes, sells, pays or is reviewed (0 = none yet). */
  firmsRev: number;
  /**
   * Changes at the start of each month, when households form or end, and when a year's wealth
   * measures are recorded (0 = no households).
   */
  wealthRev: number;
  /**
   * Changes whenever someone comes to know, learns toward, hears of or loses a technique, and when
   * people arrive, leave or die (0 = no people).
   */
  knowledgeRev: number;
  /** Wire 1.19: changes whenever a deposit is laid down, found or dug from (0 = no deposits). */
  depositsRev: number;
  /** Wire 1.20: changes whenever an earthwork is begun or advanced (0 = none). */
  earthworksRev: number;
  /** Wire 1.24: changes each day lived (0 = no world). Fetch the weather with GetWeather. */
  weatherRev: number;
  /** Wire 1.60: changes whenever a crossing is begun, worked on, opens, rots or gives way (0 =
   * none). Fetch the crossings with GetCrossings. */
  crossingsRev: number;
  /** Wire 1.84: changes whenever a way is begun or changed, and at each month's survey while there
   * are any (0 = none). Fetch the ways with GetWays. */
  waysRev: number;
  /** Wire 1.86: changes whenever a boat or a cart is begun, worked on, made, moved or gone, taken
   * out or brought in, or the goods aboard one change (0 = none yet). Fetch them with GetVehicles. */
  vehiclesRev: number;
  /** Wire 1.88: changes whenever a plan is put forward, passed or ended, a building is begun on
   * ground one reserves or one there falls, and with the ways while any plan was laid (0 = none
   * yet). Fetch them with GetPlans. */
  plansRev: number;
  /** Wire 1.89: changes whenever a plot is laid or given up, or its receipt or the parcel it was
   * given changes (0 = no plot yet). Fetch the land map with GetLand. */
  landRev: number;
  /** Wire 1.61: changes whenever a well is begun, dug deeper, opens, rots, is relined, given up or
   * falls in, and with each day lived while the world has wells or springs (0 = neither). Fetch
   * them with GetWater. */
  waterRev: number;
  /** Wire 1.64: changes whenever an incident or an outbreak opens, moves on or ends, or what
   * people know of one or what a polity did about one changes (0 = no incident yet). Fetch them
   * with GetIncidents. */
  incidentsRev: number;
  /** Wire 1.74: the bands not yet home or dispersed (none from older hosts). */
  bands: BandBrief[];
}

export type FieldStage = "fallow" | "prepared" | "sown" | "reaped";

/** A field people work (M1 slice C). */
export interface FieldInfo {
  id: number;
  household: number;
  settlement: number;
  /** North-west corner and size, metres. */
  x: number;
  y: number;
  w: number;
  h: number;
  /** An index into Welcome.crops. */
  crop: number;
  stage: FieldStage;
  stageSinceMinute: number;
  /** Share of the work of the stage under way that is done, 0–1. */
  progress: number;
  /** Ground not yet broken for a first crop, and whether it is woodland to clear first. */
  newGround: boolean;
  woodland: boolean;
  /** Sown and ripe, waiting to be reaped. */
  ripe: boolean;
  expectedKg: number;
  /** Reaped and not yet threshed, kilograms: at the field and at home together. */
  sheavesKg: number;
  harvests: number;
  /** Rendered by the kernel: "growing; ripe in about 20 days". */
  status: string;
  /** Who holds it (M3a slice K): a household's id, or else a settlement's; `household` works it. */
  holder: number;
  holderSettlement: number;
  /** When it is let: when the lease's term ends (-1 = not let), and the holder's share of the grain. */
  leaseUntilMinute: number;
  leaseShare: number;
  /** Wire 1.24: the share of the water its growing crop needed that it has had (-1 before it has
   * needed any), and its root zone's water as a share of what the soil holds. */
  waterHad: number;
  soilWater: number;
  /** Wire 1.115: the field work the household that works it would hire now for this field (0
   * none, 1 reaping, 2 threshing, 3 preparing ground, 4 preparing and sowing, 5 carrying the
   * sheaves home since wire 1.116), the hours of a
   * capable adult's work wanted, and the pay for an hour in kilograms of `hireGood` (an index into
   * Welcome.goods; -1 for none). None, 0 and -1 from an older kernel. */
  hireTask: number;
  hireHours: number;
  hireKgPerHour: number;
  hireGood: number;
  /** Wire 1.116: of `sheavesKg`, the grain carried home and not yet threshed; the rest lies at
   * the field. 0 from an older kernel. */
  homeKg: number;
}

/** Ground worn by walking in one tile of cells (M1 slice F), as last surveyed. */
export interface WornTile {
  /** Tile row × tiles per row + tile column. */
  index: number;
  /** Wear of each cell, row by row, 0–255 for 0–1. */
  wear: Uint8Array;
  /** 1 where the cell is trail, row by row. */
  trail: Uint8Array;
}

/** A trail traced through trail cells (M1 slice F). */
export interface TrailInfo {
  /** Vertices, metres. */
  points: [number, number][];
  /** Mean wear of its cells, 0–1. */
  wear: number;
  lengthM: number;
}

/** The worn ground and the trails, as last surveyed. */
export interface PathsInfo {
  rev: number;
  /** Tiles per row, and cells per tile side. */
  tilesX: number;
  tileCells: number;
  worn: WornTile[];
  trails: TrailInfo[];
}

/** How one component group of a building stands (wire 1.17). */
export type GroupState = "sound" | "symptom" | "failed";

/** How a building stands as a whole (wire 1.17). */
export type BuildingState = "standing" | "damaged" | "ruin";

/** The condition of one component group of a building (wire 1.17, ADR-0009 §4). */
export interface GroupInfo {
  /** Its semantic id in the building's expansion, and its kind in words: "posts", "covering". */
  id: number;
  kind: string;
  /** A share of what sound members of its sizes carry, drawn once from its builders' skill. */
  quality: number;
  /** The share of its members' section lost, or of a covering worn, 0–1. */
  loss: number;
  state: GroupState;
  installedMinute: number;
  repairedMinute: number;
}

/** A building and the ground it stands on (M1 slice D), as the kernel expands its design. */
export interface BuildingInfo {
  id: number;
  household: number;
  settlement: number;
  /** The program's name: "Hut". */
  program: string;
  /** Centre, metres; radius of the wall line and of the roof's edge, metres. */
  x: number;
  y: number;
  radiusM: number;
  roofRadiusM: number;
  /** The doorway's middle, metres, and the direction it faces, radians from east toward south. */
  door: [number, number];
  doorDir: number;
  /** The stage under way (0 foundation … 4 finish; 5 once finished) and its name. */
  stage: number;
  stageName: string;
  /** Share of the stage's work done, 0–1. */
  progress: number;
  roofed: boolean;
  /** The outer face of the walls, metres, round from the door. */
  outline: [number, number][];
  /** Where the posts stand, metres. */
  posts: [number, number][];
  /** The plot it stands on: north-west corner and size, metres. */
  plot: { x: number; y: number; w: number; h: number } | null;
  floorM2: number;
  sleeps: number;
  startedMinute: number;
  /** Rendered by the kernel: "walls going up, 40% done; waiting for timber". */
  status: string;
  /** Wire 1.14 (M3b slice O): the grammar that expands it, "hut" or "frame" ("" from an older
   * host), and what it is for: "dwelling", "store", "work", "hall", "tower" or "sickhouse". */
  grammar: string;
  purpose: string;
  /** Length and width between the wall lines, metres (a hut: its diameter both ways), and the
   * direction the length runs, radians from east toward south. */
  size: [number, number];
  angle: number;
  storeys: number;
  bays: number;
  /** The bays floored as a loft, a bit each. */
  loftBays: number;
  /** A gabled roof's corners and its ridge's two ends, metres; both empty for a hut. */
  roofOutline: [number, number][];
  ridge: [number, number][];
  /** Height of the roof's apex or ridge, metres. */
  apexM: number;
  /** Floor by use, square metres: living, store and work. */
  floorByUse: number[];
  /** Goods it can hold under its roof, kilograms: on a raised floor, in lofts, on other floors. */
  storageKg: number[];
  workPlaces: number;
  /** Wire 1.15: what its household keeps in it now, kilograms by kind of room, and in words
   * rendered by the kernel: "loft over 1 bay: 1.2 t of 1.9 t, mostly grain". */
  storedKg: number[];
  stored: string;
  /** Wire 1.16: the firm it is the workshop of (0 for none), and its name: "Wren's sickle
   * workshop". */
  firm: number;
  firmName: string;
  /** Wire 1.17 (M3b slice P): how it stands; what it shows in words, worst first ("the thatch
   * leaks; rot at the posts' foot"; "" while nothing shows); the share of its roof that leaks,
   * 0–1; each of its component groups in place; and the upkeep under way in words ("mending the
   * covering, 40% done"; "" for none). */
  state: BuildingState;
  symptoms: string;
  leak: number;
  groups: GroupInfo[];
  upkeep: string;
  /** Wire 1.22 (M3b slice R): how it was built, in words rendered by the kernel, with the
   * building its household's taste followed ("roof pitched 49°, walls 1.9 m to the eaves, after
   * Bo's hut"); and that building (0 for none; it may since be gone). */
  style: string;
  styleFrom: number;
  /** Wire 1.68 (M6b slice BC): its latest fire, as it stands (none, covering alight, fully
   * involved, burnt out); that fire's number (0 for none); and in words ("fully involved since
   * 02:15, caught from the hut of Bo's household…", "burnt out at 02:45 on 3 May of year 2"). */
  fire: BuildingFire;
  fireId: number;
  fireWords: string;
  /** Wire 1.87 (M8c slice CS): why its household chose its plot, in words rendered by the kernel
   * ("chosen over 5 others: 34 hours less walking and levelling over 5 years than the next best");
   * empty where nothing was weighed. */
  site: string;
  /** Wire 1.103 (M10b slice DY): its gas in the kernel's words: connected to a main, its burners
   * and how its last evening went ("Gas: 1 burner on Ada's main; lit until 22:40"), or the
   * gasworks its household keeps; empty for neither. */
  gas: string;
  /** Wire 1.106 (M10c slice EC): the records kept in it, each with its writer ("Records: laying
   * out by cord and stake, by Nell"); empty for none. */
  records: string;
  /** Wire 1.107 (M11a): its current in the kernel's words: hooked up to a line, what it asks and how
   * its last evening went ("Current: 0.2 kW from Ada's station; lit until 22:40"), or the station
   * its household keeps; empty for neither. */
  wire: string;
  /** Wire 1.109 (M11b): the road line its household keeps, in the kernel's words ("Motor cart runs
   * to Elmhollow: 1 a day, leaving at 06:00, back at 07:12; fare 210 kcal; 4 rides since day
   * 120"), on its first building; empty for none. */
  road: string;
  /** Wire 1.124: what its walls are of by its design ("fired brick"), the machines that stand in
   * it ("1 water wheel, 2 kilns"; empty for none), and whether one of them is a works machine (it
   * gives or takes power, holds gas, sends messages or wants a crew), which the map marks. */
  walls: string;
  machines: string;
  works: boolean;
}

/** How a building stands to its latest fire (wire 1.68). */
export type BuildingFire = "none" | "alight" | "involved" | "burnt";

export type EventKind =
  | "info"
  | "world-created"
  | "saved"
  | "loaded"
  | "autosaved"
  | "warning"
  | "failure";

export interface EventItem {
  id: number;
  simMinute: number;
  unixMs: number;
  kind: EventKind;
  text: string;
}

export enum RasterLayer {
  Elevation = W.RasterLayer.Elevation,
  Water = W.RasterLayer.Water,
  DrainageArea = W.RasterLayer.DrainageArea,
  LakeId = W.RasterLayer.LakeId,
}

export enum RasterFormat {
  U8 = W.RasterFormat.U8,
  U16 = W.RasterFormat.U16,
  U32 = W.RasterFormat.U32,
  F32 = W.RasterFormat.F32,
}

export interface RasterQuery {
  layer: RasterLayer;
  level: number;
  x0: number;
  y0: number;
  width: number;
  height: number;
}

export interface RasterTile extends RasterQuery {
  format: RasterFormat;
  scale: number;
  offset: number;
  /** Little-endian samples, row-major (a copy, safe to keep). */
  data: Uint8Array;
  fullWidth: number;
  fullHeight: number;
}

export interface Reach {
  id: number;
  order: number;
  dischargeM3s: number;
  widthM: number;
  downstream: number;
  /** x, y pairs in metres from the north-west corner, downstream order. */
  points: Float32Array;
}

export interface LakeInfo {
  id: number;
  levelM: number;
  areaM2: number;
  closed: boolean;
  centroidX: number;
  centroidY: number;
}

export interface Hydrography {
  reaches: Reach[];
  lakes: LakeInfo[];
}

export interface SaveEntry {
  file: string;
  worldName: string;
  worldId: string;
  label: string;
  kind: "manual" | "auto" | "crash" | string;
  generation: number;
  createdUnixMs: number;
  simMinute: number;
  sizeBytes: number;
  compatible: boolean;
  contentChanged: boolean;
  note: string;
  /** Wire 1.119: the line the save is on, 0 for the line its world began, n for branch n (0 from
   * an older kernel). */
  branch: number;
  /** Wire 1.119: the folder of the line its branch left ("" on a first line, for a branch made
   * before 1.119, or from an older kernel). */
  parentFolder: string;
  /** Wire 1.119: the generation of the save its branch was loaded from (0 when unknown). */
  fromGeneration: number;
  /** Wire 1.119: that save's simulation minute (0 when unknown). */
  fromSimMinute: number;
  /** Wire 1.128: its world's mark, if a labelled scenario made it; empty for any other. */
  scenarioMark: string;
}

/** A walk: a route with the minutes after departure at each vertex (ADR-0003 §2). */
export interface TripInfo {
  id: number;
  rev: number;
  person: number;
  departMinute: number;
  /** x, y pairs in metres. */
  points: Float32Array;
  minutes: Float32Array;
}

export interface Span {
  kind: "text" | "person" | "settlement" | "firm";
  text: string;
  id: number;
}

export interface ChronicleEntry {
  seq: number;
  minute: number;
  spans: Span[];
  /** Wire 1.65: the incident or outbreak the entry tells of, for its page (kind 1 a taking, 2 a
   * case of illness, 3 an outbreak), and where it happened, metres. */
  link: { kind: number; id: number } | null;
  at: [number, number] | null;
  /** Wire 1.124: what it is about, for a filter: "knowledge", or empty. */
  topic: string;
}

export interface Term {
  reason: number;
  points: number;
}

export interface ScoredOption {
  /** Index into Welcome.activities; 65535 = an activity the content no longer has. */
  activity: number;
  /** Rendered by the kernel: "home", "the hearth", "woodland 600 m east of home". */
  target: string;
  total: number;
  terms: Term[];
}

/** Why a person chose what they did, recorded when they chose it. */
export interface Decision {
  minute: number;
  chosen: ScoredOption | null;
  runnerUp: ScoredOption | null;
  others: ScoredOption[];
  excluded: { activity: number; reason: number }[];
  probability: number;
  temperature: number;
  /** Hunger, sleep drive, loneliness (0–1), days of food, days of water. */
  needs: number[];
}

export interface StoreLine {
  /** An index into Welcome.goods. */
  good: number;
  kg: number;
}

export interface KinLink {
  id: number;
  name: string;
  relation: string;
  alive: boolean;
  /** They left the valley alive. */
  left: boolean;
}

export interface PersonInfo {
  id: number;
  name: string;
  sex: Sex;
  bornMinute: number;
  ageYears: number;
  alive: boolean;
  diedMinute: number;
  cause: string;
  origin: string;
  household: number;
  settlement: number;
  settlementName: string;
  kin: KinLink[];
  activity: number;
  /** Rendered by the kernel: "walking to woodland 600 m east of home (gathering wild plants)". */
  doing: string;
  sinceMinute: number;
  untilMinute: number;
  hunger: number;
  sleepPressure: number;
  loneliness: number;
  energyKcal: number;
  /** Food energy of what they carry, kcal. */
  carryFoodKcal: number;
  /** The good carried (an index into Welcome.goods), or -1. */
  carryGood: number;
  carryKg: number;
  carryWaterL: number;
  /** All the household's food, grain and flour included, in days of its needs. */
  householdFoodDays: number;
  /** Its food ready to eat, in days. */
  householdReadyDays: number;
  householdWaterDays: number;
  householdFuelDays: number;
  /** The household's goods in store. */
  stores: StoreLine[];
  /** Their skills. */
  skills: SkillLine[];
  /** What they know, are learning or have heard of. */
  knows: KnowLine[];
  /** Newest first. */
  decisions: Decision[];
  traits: number[];
  x: number;
  y: number;
  /** Their partner (0 = none). */
  partner: number;
  /** Their family life in sentences rendered by the kernel ("Nursing Wren."). */
  family: string[];
  /** When they left the valley alive (0 = they did not). */
  leftMinute: number;
  /** Wire 1.22 (M3b slice R): how their household would build, in words rendered by the kernel
   * ("roofs pitched 48°, walls 1.9 m to the eaves, eaves 0.5 m out; admiring Bo's hut"; "" for
   * the dead), and the building that moved its taste most (0 for none). */
  householdTaste: string;
  householdAdmired: number;
  /** Wire 1.26 (M4a slice Y): their strongest ties, the most salient first (the living only). */
  ties: TieLine[];
  /** Their standing in their settlement as last worked out (null before the first time). */
  standing: StandingLine | null;
  /** Wire 1.34 (M4c slice AE, ADR-0016): the grievances they hold, the most keenly felt first,
   * and what they have heard that is still news, the latest first (the living only). */
  grievances: GrievanceLine[];
  heard: HeardLine[];
  /** Wire 1.36 (M4c slice AG): where they stand on each question content names. */
  positions: PositionLine[];
  /** Wire 1.37 (M4c slice AG): what they hold of each norm content names. */
  norms: NormLine[];
  /** Wire 1.38 (M4c slice AG): what they hold of each value content names. */
  values: ValueLine[];
  /** Wire 1.39 (M4c slice AG): the ideologies they hold. */
  ideologies: IdeologyLine[];
  /** Wire 1.40 (M4c slice AH): the faction they belong to, if any. */
  faction: FactionLine | null;
  /** Wire 1.47 (M4c slice AJ, ADR-0016 §5): true claims their settlement's word holds that they
   * have not heard, which the observer may whisper to them, newest first. */
  news: NewsLine[];
  /** Wire 1.47: the observer's interventions that reached them, newest first, with what came of
   * each, in the kernel's words. */
  influences: InfluenceLine[];
  /** Wire 1.49 (ADR-0018 §2): where they have lived, oldest first, in the kernel's words. */
  residence: string[];
  /** Wire 1.50 (ADR-0018 §4): the other settlements their household knows, and how, in the
   * kernel's words ("Ashford: told of it by Wren in spring of year 2"). */
  places: string[];
  /** Wire 1.54 (M5b slice AP, ADR-0019 §1): what their household believes other settlements'
   * sellers offer, a line a seller and good, in the kernel's words ("At Elmhollow, Bran's
   * household: a sickle for 2.3 kg of grain, 8.5 sickles to be had; seen 3 days ago"). */
  reports: string[];
  /** Wire 1.55 (M5b slice AQ, ADR-0019 §6): the errand their household means to run, in the
   * kernel's words ("Their household means to fetch 3.6 sickles from Bran's household at
   * Elmhollow to sell at home; planned 2 days ago"); empty when it means none. */
  errand: string;
  /** Wire 1.56 (M5b slice AR): the buildings of other settlements they have seen since their
   * household's last taste review, in the kernel's words ("At Westford: Cal's hut"); empty when
   * none. */
  seenAway: string;
  /** Wire 1.61 (M6a slice AY, ADR-0021 §1): where their household went for water today, in the
   * kernel's words ("Their household went for water 6 times today: 4 times to its own well, twice
   * to the water's edge; each of them uses 20 L a day, and it holds 85 L"). */
  water: string;
  /** Wire 1.62 (M6a slice AZ, ADR-0021 §5): their infections in the kernel's words, the latest
   * first, at most five ("Ill with cholera since yesterday, day 2 of 4; took it in water drawn at
   * Bo's household's well; ..."). The kernel's truth, which no one in the world knows. */
  sickness: string[];
  /** Wire 1.63 (M6a slice BA): the sources of water they hold sicken, with the counts of their
   * latest tally ("Holds since 3 May of year 2 that the water at Bo's household's well sickens:
   * of 5 households they know that draw there, 3 had sickness lately, against 0 of 6 that draw
   * elsewhere"). What they believe, which may be wrong. */
  suspicions: string[];
  /** Wire 1.99 (M10b slice DU): their light ("Working by lamplight at home; their household's
   * fat lamp has tallow for 12 hours"); empty when their household holds no lamp. Their
   * household's hearth first, as a sentence of its own ("Their household's fire is kept in, burning
   * 1.3 kg of wood a day; its next day of meals takes 0.9 kg of wood"), in the same field (the
   * cooking-fuel slice, no wire change). */
  light: string;
  /** Wire 1.104 (M10c slice DZ): their care of other homes ("First to tend 3 of the sick of other
   * homes: 2 lived, 1 died; Their household is called to tend the sick at Ada's household, for
   * 2100 kcal of food a day"); empty for none. */
  care: string;
  /** Wire 1.105 (M10c slice EB): their teaching and study ("Teaches pottery to Ada (asking
   * nothing); 2 hours today"; "Studies pottery with Bo, 40 of 300 hours, for 2100 kcal of food a
   * day"); empty for neither. */
  teaching: string;
  /** Wire 1.106 (M10c slice EC): their letters, the records they wrote and who keeps each, a
   * record they are writing, and what they read toward from a record; empty for none. */
  letters: string;
  /** Wire 1.114: the field work they are at for hire, by what the field needs now (0 none, 1
   * reaping, 2 threshing, 3 preparing ground, 4 sowing, 5 carrying the sheaves home since wire
   * 1.116); 0 from an older kernel. */
  hiredTask: number;
}

/** A claim the observer may whisper (wire 1.47). */
export interface NewsLine {
  claim: number;
  what: string;
}

/** One recorded influence and what came of it (wire 1.47, research 15-05 §6). */
export interface InfluenceLine {
  id: number;
  /** 0 a whisper, 1 an ideology told of, 2 an agitator, 3 a blessing, 4 a curse, 5 a migration
   * wave they came with (wire 1.52). */
  kind: number;
  minute: number;
  what: string;
}

/** The faction someone belongs to (wire 1.40, ADR-0017 §2, §6). */
export interface FactionLine {
  faction: number;
  /** "Mira's faction", and what it stands against ("the gathering"). */
  name: string;
  against: string;
  organizer: number;
  organizerName: string;
  /** The start of the day they joined. */
  sinceMinute: number;
  /** Why they belong, as they last reviewed it, in the kernel's words. */
  why: string;
}

/** An ideology someone holds (wire 1.39, ADR-0016 §4). */
export interface IdeologyLine {
  /** What it is called and its legitimacy story, in the kernel's words. */
  name: string;
  legitimacy: string;
  /** When they took it up, and from whom (0 and "": they brought it with them). */
  sinceMinute: number;
  from: number;
  fromName: string;
  /** Wire 1.47: the observer's intervention they took it up by (0: none). */
  influence: number;
}

/** What someone holds of a value (wire 1.38, ADR-0016 §4). */
export interface ValueLine {
  /** The value, and what they hold of it, in the kernel's words. */
  name: string;
  words: string;
  /** -1 (less than most) to 1 (more than most). */
  v: number;
}

/** What someone holds of a norm (wire 1.37, ADR-0016 §4). */
export interface NormLine {
  /** What it says, how far they hold it and what they believe others do, in the kernel's words. */
  statement: string;
  holds: string;
  believes: string;
  /** 0-1: their endorsement; the share of households they believe abide; where others' doing it
   * starts to move them; how far it moves them now. */
  endorse: number;
  expect: number;
  threshold: number;
  activation: number;
  /** Accounts of what households did that they have taken in. */
  heard: number;
}

/** Where someone stands on a question (wire 1.36, ADR-0016 §4). */
export interface PositionLine {
  /** The question and where they stand, in the kernel's words. */
  question: string;
  lean: string;
  /** 0 against to 1 for; what their household's own lot makes of it; how much it matters now. */
  x: number;
  anchor: number;
  salience: number;
  /** What they have heard said of it at the hearth and taken in. */
  heard: number;
}

/** A grievance someone holds (wire 1.34, ADR-0016 §2). */
export interface GrievanceLine {
  /** 0 subsistence, 1 extraction, 2 treatment, 3 a collective claim. */
  issue: number;
  /** What it is over and whom it is held against, in words rendered by the kernel ("food when
   * their household was short"; "the gathering"). */
  over: string;
  blamed: string;
  /** The law whose terms it broke (0 = none). */
  law: number;
  /** The harm, and what of it nothing has yet made good, days of their household's food. */
  harmDays: number;
  unresolvedDays: number;
  /** How keenly it is felt now, 0-1: it fades, and only a reminder raises it. */
  activation: number;
  madeMinute: number;
  raisedMinute: number;
  /** What last raised it, in words rendered by the kernel. */
  reason: string;
}

/** A claim someone has heard (wire 1.34, ADR-0016 §3). */
export interface HeardLine {
  /** 0 a gathering called, 1 a grievance told. */
  kind: number;
  /** What it says, in words rendered by the kernel. */
  what: string;
  /** Who told them (0 = nobody: it began with them), and the one the account began with. */
  from: number;
  fromName: string;
  origin: number;
  firstMinute: number;
  lastMinute: number;
  /** Wire 1.47: the observer's intervention that placed it in their hearing (0: none). */
  influence: number;
}

/** One person's view of another (wire 1.26, ADR-0014). */
export interface TieLine {
  person: number;
  name: string;
  /** 0-1 each. */
  familiarity: number;
  warmth: number;
  /** Esteem by domain, in StandingInfo.domains' order: good acts remembered less bad ones. */
  esteem: number[];
  /** Hours of help received from them less help given to them. */
  helpH: number;
  /** Why, in words rendered by the kernel ("gave their household food 3 times, last in May of
   * year 4"). */
  reason: string;
  /** Whether they hold a tie back. */
  mutual: boolean;
}

/** An adult's standing in their settlement (wire 1.26). */
export interface StandingLine {
  person: number;
  name: string;
  household: number;
  /** The esteem the settlement's other adults hold for them, summed, by domain. */
  esteem: number[];
  /** How many of the settlement's adults count them among those they esteem most. */
  influence: number;
  /** Considers the settlement's affairs weekly; it grants nothing. */
  notable: boolean;
}

/** A settlement's standing: its notables first, then those most esteemed. */
export interface SettlementStanding {
  settlement: number;
  name: string;
  adults: number;
  rows: StandingLine[];
}

/** Every settlement's standing as worked out on `minute` (0 before the first time). */
export interface StandingInfo {
  minute: number;
  /** The domains' names, in the order of every `esteem`. */
  domains: string[];
  settlements: SettlementStanding[];
  /** Ties kept across the world, and how many were let go for want of room. */
  ties: number;
  letGo: number;
}

/** Where a member stood at a gathering (wire 1.27, ADR-0013 §3). */
export type StanceKind = "for" | "against" | "abstained";

/** One member's stance at a gathering, with what moved it and why in the kernel's words. */
export interface StanceLine {
  person: number;
  name: string;
  stance: StanceKind;
  /** Their household's forecast of the law, and what their regard for its sponsor added, points. */
  gain: number;
  regard: number;
  why: string;
  /** Wire 1.36: what talk at the hearth had moved them from their household's lot, points. */
  opinion: number;
  /** Wire 1.38: what the law does to what they hold dear, points. */
  values: number;
}

/**
 * Where a law stands ("lapsed", wire 1.28: the one it named died or left; "carried", wire 1.44: a
 * repeal that passed, ending the law it named).
 */
export type LawStatus =
  | "proposed"
  | "in force"
  | "rejected"
  | "lapsed"
  | "superseded"
  | "carried"
  | "struck down";

/** How a gathering decided. */
export type LawOutcome = "passed" | "failed" | "tied" | "no quorum";

/** A law and its whole history (wire 1.27, ADR-0013 §3). Sentences are the kernel's. */
export interface LawLine {
  id: number;
  /** "a common store, taking a tenth of each harvest". */
  what: string;
  policy: string;
  levyShare: number;
  reliefDays: number;
  status: LawStatus;
  sponsor: number;
  sponsorName: string;
  proposedMinute: number;
  /** The issue it answered: "food would not last until the harvest". */
  issue: string;
  /** The start of the day the gathering meets. */
  meetsMinute: number;
  /** 0 before it was decided. */
  decidedMinute: number;
  outcome: LawOutcome | null;
  /** "agreed: 20 for, 3 against; 23 of 24 adults came, 6 needed" ("" before). */
  decision: string;
  eligible: number;
  quorum: number;
  stances: StanceLine[];
  /** Living people who know it. */
  known: number;
  complied: number;
  couldNot: number;
  /** Levies kept back unannounced; `refused` (wire 1.42) counts those kept back openly in a
   * faction's refusal. */
  evaded: number;
  refused: number;
  unaware: number;
  leviedKg: number;
  withheldKg: number;
  relieved: number;
  reliefKg: number;
  unanswered: number;
  /** Wire 1.28: the one it names (who keeps the store; 0 for none), and their name. */
  holder: number;
  holderName: string;
  /** Wire 1.33: for a curfew, the times someone broke it knowing of it, and not. */
  broken: number;
  brokenUnaware: number;
  /**
   * Wire 1.80 (M7c slice BY): how its keeper, collector or sponsor acted, in the kernel's words;
   * "" when there is nothing to tell.
   */
  conduct: string;
}

/** A settlement's polity (wire 1.27): its custom, members, store, gathering called and laws. */
export interface PolityLine {
  polity: number;
  settlement: number;
  name: string;
  foundedMinute: number;
  /** The body in the kernel's words. */
  custom: string;
  members: number;
  /** What the store holds in words ("grain 322 kg", "nothing"), and its food in kilograms. */
  store: string;
  storeKg: number;
  /** Every law proposed there, newest first. */
  laws: LawLine[];
  /** The gathering called: its law (0 for none), the day it meets and those come so far. */
  gatheringLaw: number;
  gatheringMinute: number;
  gatheringPresent: number;
  /** Wire 1.28: its offices and who holds them, in the kernel's words. */
  offices: string[];
  /**
   * Wire 1.29: what it would be called, worked out afterwards from its history and read by
   * nothing in the world (ADR-0013 §6): a name, what qualifies it, why, and how much evidence
   * stands behind it (0-1, uncalibrated).
   */
  label: string;
  labelModifiers: string[];
  labelWhy: string[];
  labelConfidence: number;
  /** Wire 1.31: the cases the gathering called is to hear, in the kernel's words. */
  gatheringCases: string[];
  /** Wire 1.35 (M4c slice AF): every version of its custom, oldest first, in the kernel's
   * words, and how many its body admits now (`members` counts every adult). */
  customHistory: string[];
  bodyMembers: number;
  /** Wire 1.40 (M4c slice AH): its factions, those with members first, in the kernel's words. */
  factions: string[];
  /** Wire 1.41 (M4c slice AH): its petitions, newest first, in the kernel's words. */
  petitions: string[];
  /** Wire 1.42 (M4c slice AH): its refusals of a levy, newest first, in the kernel's words. */
  refusals: string[];
  /** Wire 1.43 (M4c slice AI): its revolts, newest first, in the kernel's words. */
  revolts: string[];
  /** Wire 1.45 (M4c slice AI, step three): its coups, newest first, in the kernel's words. */
  coups: string[];
  /**
   * Wire 1.57 (M5c slice AT, ADR-0020 §1): how it stands toward each other lived-in polity, from
   * its own people's side, worked out afterwards and read by nothing in the world.
   */
  relations: RelationLine[];
  /**
   * Wire 1.76 (M6c slice BM, ADR-0023 §9): its settlements with how and when, its seat first, in
   * the kernel's words; and how its deciding closed ("taken in by Oakholt's polity on …"), or
   * empty while it still decides.
   */
  settlements: string[];
  ended: string;
  /** Wire 1.77 (M7a slice BQ, ADR-0024 §3): its council's elections, newest first. */
  elections: ElectionLine[];
  /**
   * Wire 1.81 (M7c slice BZ, ADR-0026 §5): who each organization by stake has come to hold, in the
   * kernel's sentences.
   */
  capture: string[];
  /**
   * Wire 1.92 (M8d slice DC, ADR-0031 §6): each building its laws raise together, newest first, in
   * the kernel's sentences: its dates, the hours given, and a stall kept visible ([] from an older
   * host).
   */
  projects: string[];
  /**
   * Wire 1.120 (plan §8 34, first item): the settlements it took in, by id, in the order taken;
   * `held[i]` is the one `settlements[i + 1]` words ([] for none, and from an older host).
   */
  held: number[];
}

/** One election of a council (wire 1.77), in the kernel's words. */
export interface ElectionLine {
  id: number;
  heading: string;
  stage: string;
  turnout: string;
  districts: string[];
  alliances: string[];
  candidates: CandidateLine[];
}

/** One who stood (wire 1.77). */
export interface CandidateLine {
  person: number;
  name: string;
  district: string;
  told: string;
  backed: string;
  votes: number;
  seated: boolean;
}

/**
 * A siege (wire 1.76, ADR-0023 §7): a band camped by a shut line or holding a settlement, with
 * each side's food at current use and what comes and goes by the line, in the kernel's words.
 * Worked out afterwards and read by nothing in the world; never a measure of progress.
 */
export interface SiegeLine {
  band: number;
  from: number;
  at: number;
  /** "camped" or "holding". */
  stage: "camped" | "holding";
  words: string;
  inside: string;
  insideDays: number;
  comesIn: string;
  bandFood: string;
  bandDays: number;
}

/** One polity's standing toward another (wire 1.57): a label and the reasons, in the kernel's words. */
export interface RelationLine {
  polity: number;
  name: string;
  /** "unknown", "known", "under agreement", "tributary", "friendly" or "wary". */
  label: string;
  why: string[];
  /** Wire 1.58 (M5c slice AU, ADR-0020 §6): the agreements between the two, newest first. */
  agreements: AgreementLine[];
}

/**
 * One agreement between two polities (wire 1.58), in the kernel's words: its terms, where it
 * stands, and each side's law history, this polity's first.
 */
export interface AgreementLine {
  id: number;
  terms: string;
  state: string;
  ours: string;
  theirs: string;
  /**
   * Wire 1.59 (M5c slice AV): each payment it owed, oldest first ("400 kg of grain from
   * Oakholt's store, owed from 3 May of year 12: 400 kg set aside, 398 kg arrived; met on ...").
   */
  payments: string[];
}

/** Every settlement's polity at `minute` (wire 1.27). */
export interface GovernmentInfo {
  minute: number;
  polities: PolityLine[];
  /** Wire 1.76: every band camped by a shut line or holding a settlement. */
  sieges: SiegeLine[];
}

/** How an attempt to take ended (wire 1.30). */
export type TakingOutcome = "taken" | "turned back" | "fled";

/**
 * What happened (the truth layer, ADR-0015 §1): one attempt to take from a household's store.
 * Kept apart from what anyone believes of it, which is a {@link KnownLine} with the same number.
 */
export interface IncidentLine {
  id: number;
  minute: number;
  /** 0 when the household taken from has none. */
  settlement: number;
  actor: number;
  actorName: string;
  /** The household taken from, and its name for the one who stands for it. */
  target: number;
  targetName: string;
  outcome: TakingOutcome;
  /** What was carried off ("12 kg of grain"), or how it ended, in the kernel's words. */
  what: string;
  kcal: number;
  /** Who saw the taker at it. */
  seenBy: string[];
  /**
   * Wire 1.32: what the one who keeps the watch did with it, if they saw it, in the kernel's
   * words, or "". The truth: nobody in the world reads it.
   */
  watch: string;
}

/** What the living believe of one incident, and what was chosen (the knowledge layer). */
export interface KnownLine {
  incident: number;
  /** People who believe they know who took, and people who know only of a loss. */
  knowTaker: number;
  knowLoss: number;
  /** Distinct first-hand accounts behind what they believe. */
  sources: number;
  /** Someone of the household taken from knows who took. */
  victimKnows: boolean;
  /** What the household taken from chose, in words, or "". */
  response: string;
  /** Where what is owed stands, in words, or "". */
  owed: string;
  /** Wire 1.31: the case brought for it and how the gathering decided, in words, or "". */
  case: string;
}

/** Takings at `minute` (wire 1.30): the most recent, newest first, and totals over all. */
export interface OrderInfo {
  minute: number;
  incidents: IncidentLine[];
  known: KnownLine[];
  attempts: number;
  takings: number;
  seen: number;
  knownToVictims: number;
  demands: number;
  met: number;
  refused: number;
  /** Asks refused because the giver believed the asker took, since the world was loaded. */
  refusals: number;
  /** Wire 1.31: cases brought before the gathering, and how they ended. */
  cases: number;
  found: number;
  notFound: number;
  unheard: number;
  /**
   * Wire 1.46 (M4c slice AI, step four): watchers come to take what a refused finding owed,
   * newest first, in the kernel's words.
   */
  encounters: string[];
  /** Wire 1.79 (M7b slice BU): cases settled and withdrawn, challenges and laws struck down. */
  settled: number;
  withdrawn: number;
  challenges: number;
  struckDown: number;
  /** Wire 1.79: the latest cases and challenges in the kernel's words, newest first. */
  caseLines: string[];
}

/** One good in a settlement's market (M3a slice I). Tallies fade by half every memory. */
export interface MarketGood {
  /** An index into Welcome.goods. */
  good: number;
  /** Units offered, and by how many sellers (households and workshops). */
  offered: number;
  sellers: number;
  /** How many of the sellers are workshops. */
  workshops: number;
  sold: number;
  /** Units wanted that found no offer, and what a unit was worth to those buyers, hours. */
  unmet: number;
  unmetWorthH: number;
  /** Its share of the worth of the payments made, 0–1. */
  acceptance: number;
  /** The last trade's payment good (-1 = not sold yet) and units of it for a unit. */
  lastPayment: number;
  lastPrice: number;
}

/** A household's or workshop's posted terms for a good: so much of a payment good for a unit. */
export interface OfferInfo {
  /** The household's id, or the workshop's when `firm` is set. */
  household: number;
  /** "Ada's household", "Wren's sickle workshop". */
  householdName: string;
  good: number;
  payment: number;
  price: number;
  units: number;
  /** The terms are a workshop's. */
  firm: boolean;
}

/** A trade a settlement's market remembers. */
export interface TradeInfo {
  minute: number;
  seller: number;
  buyer: number;
  good: number;
  units: number;
  payment: number;
  paid: number;
  /** Paid in the settlement's money, not goods for goods. */
  sale: boolean;
  /** Rendered by the kernel: "Ada's household sold a sickle to Bran's household for …". */
  text: string;
  /** The seller was a workshop (`seller` is its id). */
  sellerFirm: boolean;
  /** Wire 1.54 (M5b slice AP): the buyer's settlement when it is not this market's own (0: one
   * of its own). */
  from: number;
}

/** A month of trade in one good: a line of the price history. */
export interface MonthOfTrade {
  /** Months since the calendar's origin: (year − 1) × 12 + month − 1. */
  month: number;
  good: number;
  trades: number;
  units: number;
  /** What the payments were worth to the sellers, hours of their own work. */
  paidH: number;
}

/** A settlement's market (M3a slice I). */
export interface MarketInfo {
  settlement: number;
  settlementName: string;
  /** Its money, an index into Welcome.goods, or -1 while it trades by barter. */
  money: number;
  /** Rendered by the kernel: "Barter: no good settles most of what is paid; …". */
  summary: string;
  /** Trades remembered, and the half-life of what the market remembers, days. */
  trades: number;
  memoryDays: number;
  goods: MarketGood[];
  offers: OfferInfo[];
  /** Newest first. */
  recent: TradeInfo[];
  /** Oldest first. */
  history: MonthOfTrade[];
  /** Wire 1.54 (M5b slice AP): what people of other settlements bought here last year and this
   * year so far, in the kernel's words; empty when none did. */
  outsiders: string;
  /** Wire 1.55 (M5b slice AQ, ADR-0019 §7): trade with each other settlement, a line each, in the
   * kernel's words ("With Elmhollow last month: a sickle 4.2 hours here and 3.1 there (30 points
   * apart); people of here carried home 3.0 sickles from there in 4 trips"). */
  between: string[];
  /** Wire 1.55: who is on the road to buy here today, by settlement ("On the road to buy here
   * today: 3 people of Oakholt, together"); empty when nobody is. */
  onTheWay: string;
}

/** What a line of a workshop's books records (M3a slice J). */
export type BookKind =
  | "put-in"
  | "drawn"
  | "made"
  | "used"
  | "sold"
  | "paid"
  | "wages"
  | "lost"
  | "unknown";

/** A workshop in brief (M3a slice J): in M3a, every firm is a household's workshop. */
export interface FirmBrief {
  id: number;
  /** "Wren's sickle workshop". */
  name: string;
  /** The household that owns it. */
  owner: number;
  ownerName: string;
  settlement: number;
  settlementName: string;
  foundedMinute: number;
  open: boolean;
  /** When it closed, and why: "it sold nothing for months" (closed workshops only). */
  closedMinute: number;
  closedWhy: string;
  /** What it makes to sell: indexes into Welcome.goods. */
  lines: number[];
  /** Hours of work it would hire before its next review (0 = it hires no one now). */
  hiringH: number;
  /** Rendered by the kernel: "Made 3.0 sickles and sold a sickle." */
  record: string;
}

/** What a workshop pays for work. */
export interface WageInfo {
  /** The work (an index into Welcome.activities) and what it pays in (into Welcome.goods). */
  activity: number;
  pay: number;
  /** Units of the pay good for an hour's work, and what that is worth to its owners, hours. */
  perHour: number;
  hourH: number;
  /** Hours of work it wants before its next review, and the hours taken of those. */
  hours: number;
  taken: number;
  /** Rendered by the kernel: "Pays 0.90 kg of grain an hour; wants 6 more hours of work …". */
  text: string;
  /**
   * Its bell (wire 1.98, M10a slice DT): the minute of the day it rings and the minutes of the
   * shift that follows; a shift of 0 is no bell.
   */
  bellMinute: number;
  shiftMinutes: number;
}

/** A machine a works holds (wire 1.98, M10a slice DT). */
export interface MachineLine {
  /** The good, an index into Welcome.goods; how much of it the works holds. */
  good: number;
  units: number;
  /** The fewest hands it wants at it together. */
  crew: number;
}

/** A line of a workshop's books. */
export interface BookEntry {
  minute: number;
  kind: BookKind;
  /** An index into Welcome.goods, and how much of it, in its unit. */
  good: number;
  amount: number;
  /** The household on the other side (0 = none). */
  other: number;
  /** Rendered by the kernel: "Sold a sickle to Bran's household." */
  text: string;
}

/** How much of a good a workshop's books moved in a month, by kind. */
export interface BookLine {
  kind: BookKind;
  good: number;
  amount: number;
}

/** A month of a workshop's books. Worth is in hours of its owners' own work. */
export interface MonthStatement {
  /** Months since the calendar's origin: (year − 1) × 12 + month − 1. */
  month: number;
  lines: BookLine[];
  /** Hours worked for it by its owners' household, and by people it hired. */
  ownerH: number;
  hiredH: number;
  /** What its payments were worth, and its inputs and wages. */
  incomeH: number;
  costsH: number;
  /** Its stock as the month ended (as it stands, for the month under way). */
  stockH: number;
}

/** A workshop's page (M3a slice J). */
export interface FirmInfo {
  brief: FirmBrief;
  founder: number;
  founderName: string;
  ownerSinceMinute: number;
  /** When it last sold anything (-1 = never). */
  lastSaleMinute: number;
  /** What it holds: its stock and what it was paid. */
  stores: StoreLine[];
  offers: OfferInfo[];
  /** What it pays for work (null if it never hired). */
  wage: WageInfo | null;
  /** The latest lines of its books, newest first. */
  entries: BookEntry[];
  /** Every month of its life, oldest first. */
  months: MonthStatement[];
  /** Its machines and fixed tools (wire 1.98). */
  machines: MachineLine[];
  /** The people at work for it now, owners and hired hands (wire 1.98). */
  atWork: number;
}

/**
 * How a settlement's wealth measures spread over its people (M3a slice K; ADR-0007 §4). Ginis of
 * goods and land are person-weighted per head; floor area is compared house by house. Goods are
 * valued in hours of work at the settlement's prices.
 */
export interface WealthSpread {
  /** The year that ended (a year's record), or the year under way (as they stand). */
  year: number;
  households: number;
  people: number;
  giniGoods: number;
  giniHeld: number;
  giniWorked: number;
  giniFloor: number;
  /** The share of all goods the richest tenth of people have. */
  topTenthGoods: number;
  /** The shares of households that hold no land, and that work none. */
  holdingNone: number;
  workingNone: number;
  goodsHPerHead: number;
  workedHaPerHead: number;
  floorM2PerHouse: number;
  /** Land the settlement itself holds, hectares. */
  commonHa: number;
  /** Wire 1.16: floor under all a household's roofs (homes, stores, workshops), square metres,
   * and room for goods under them, kilograms, a household with a roof. */
  roofedM2PerHouse: number;
  storageKgPerHouse: number;
}

/** A household's wealth measures (M3a slice K). */
export interface HouseholdWealth {
  household: number;
  /** "Wren's household" */
  name: string;
  members: number;
  heldHa: number;
  workedHa: number;
  letHa: number;
  rentedHa: number;
  /** Its goods and its workshops' stock, hours of work at the settlement's prices. */
  goodsH: number;
  /** Floor area of its home. */
  floorM2: number;
  /** Wire 1.16: floor under all its roofs, square metres, and room for goods under them,
   * kilograms. */
  roofedM2: number;
  storageKg: number;
}

export interface SettlementWealth {
  settlement: number;
  name: string;
  /** As they stand (null for a settlement with nobody left). */
  now: WealthSpread | null;
  /** Its households, the most goods per head first. */
  households: HouseholdWealth[];
  /** At the end of each year, oldest first. */
  history: WealthSpread[];
  /**
   * Wire 1.82 (M7d slice CA): loans its households owe, open ones first then those closed within
   * a year, newest first, in the kernel's words.
   */
  loans: string[];
  /**
   * Wire 1.83 (M7d slice CE): its coin in the kernel's words: the mint where it is a polity's
   * seat, each kind of piece struck there, metal waiting and the store's pieces, then what its
   * households hold by whose issue. Empty where there is no coin.
   */
  coin: string[];
  /**
   * Wire 1.118 (plan §8 34): its people a year, oldest first, for each year ended since its
   * founding, the latest hundred at most. Empty from an older host.
   */
  peopleYears: PeopleYear[];
  /**
   * Wire 1.121 (plan §8 34, eighth item; M8b slice CR): its travel as the kernel's tally holds
   * it, the year before this one and this year so far, oldest first; a year with no day counted
   * is left out. Empty from an older host.
   */
  travel: TravelYear[];
}

/**
 * Wire 1.121: a settlement's year of travel as the kernel's tally holds it: its residents' days
 * counted at midnight and the minutes a day they travelled, by what their household lives by and
 * by purpose; trips by mode; waits at bottlenecks.
 */
export interface TravelYear {
  /** The calendar year. */
  year: number;
  /** Residents' days counted, and the minutes a day they travelled on average. */
  days: number;
  minutesADay: number;
  /** By what their household lives by ("farming households", "the young"), those with a day. */
  groups: TravelGroup[];
  /** By purpose ("farm", "fetch water"), the most minutes first. */
  purposes: TravelTally[];
  /** By mode ("on foot", "by boat", "by cart"), those with a trip. */
  modes: TravelTally[];
  /** Waits at bottlenecks of a minute or more, and their minutes. */
  waits: number;
  waitedMin: number;
}

/** Wire 1.121: residents of one kind in a year of travel. */
export interface TravelGroup {
  name: string;
  days: number;
  minutesADay: number;
  /** The band their median day fell in, in the kernel's words ("15–30 min"; "" with no day). */
  median: string;
}

/** Wire 1.121: trips of one purpose or mode in a year of travel. */
export interface TravelTally {
  name: string;
  trips: number;
  minutes: number;
  /** Its minutes over every resident's day counted that year. */
  minutesADay: number;
}

/**
 * Wire 1.118 (plan §8 34, ADR-0018 §3): a settlement's people over one year, from its residents'
 * histories. `start + born - died + came - went = end`, and a year's end is the next one's start.
 */
export interface PeopleYear {
  /** The calendar year. */
  year: number;
  /** The minute the count begins: the year's first, or just after its founding. */
  fromMinute: number;
  start: number;
  born: number;
  died: number;
  came: number;
  went: number;
  end: number;
}

export interface WealthInfo {
  rev: number;
  /** The world's property regime, by name. */
  regimeName: string;
  settlements: SettlementWealth[];
}

/** Someone named in a knowledge listing. */
export interface PersonRef {
  id: number;
  name: string;
  ageYears: number;
}

/** A technique in one settlement (M3b slice M). */
export interface TechniqueHere {
  /** An index into Welcome.techniques. */
  technique: number;
  /** Known there now. */
  known: boolean;
  /** Who knows it, eldest first; who is learning it; who has only heard of it. */
  knowers: PersonRef[];
  learners: PersonRef[];
  heard: PersonRef[];
  /** Knowers who did its work in the last year. */
  practisedLastYear: number;
  /** Its state in words, rendered by the kernel. */
  status: string;
  /** Its history there, oldest first, in sentences. */
  history: string[];
  /**
   * Wire 1.18 (M3b slice P): how many times their usual strength builders there make its frame
   * buildings' joists and posts after the failures they have seen (1 as usual; ADR-0009 §6), and
   * what they have seen in words, rendered by the kernel ("" when nothing is built by it there).
   */
  caution: number;
  trust: string;
}

export interface SettlementKnowledge {
  settlement: number;
  name: string;
  techniques: TechniqueHere[];
}

export interface KnowledgeInfo {
  rev: number;
  settlements: SettlementKnowledge[];
}

/** A deposit in the ground (wire 1.19, M3b slice Q; ADR-0010 §1). */
export interface DepositInfo {
  id: number;
  /** An index into Welcome.goods. */
  good: number;
  /** Its centre, metres from the map's north-west corner, and its radius. */
  x: number;
  y: number;
  radiusM: number;
  /** It shows at the surface; otherwise it lies under `coverM` of ground. */
  exposed: boolean;
  coverM: number;
  thicknessM: number;
  /** How much of what is dug is fit for use, 0 to 1. */
  quality: number;
  leftKg: number;
  takenKg: number;
  /** Wire 1.117: the kilograms the observer took out of the ground (0: none; from an older
   * kernel, 0). */
  removedKg: number;
  /** The settlements that know it, and how each came to, in the kernel's words. */
  knownBy: number[];
  finds: string[];
}

export interface DepositsInfo {
  rev: number;
  deposits: DepositInfo[];
}

/** An earthwork (wire 1.20, M3b slice Q; ADR-0010 §2): a platform levelling a plot, a pit dug for
 * a deposit's goods, or the spoil heap beside a pit. */
export interface EarthworkInfo {
  id: number;
  /** What it is: 0 a platform; wire 1.21: 1 a pit, 2 a spoil heap. */
  kind: number;
  /** The rectangle it levels, metres from the map's north-west corner. */
  x: number;
  y: number;
  w: number;
  h: number;
  /** The level it is cut and filled to, metres of height, and its sides' run across per metre. */
  levelM: number;
  sideRun: number;
  /** Earth it cuts when done, cubic metres as it lay in the ground, and the share done, 0 to 1. */
  cutM3: number;
  done: number;
  household: number;
  /** The plot it levels and the building on it (0 for none). */
  plot: number;
  building: number;
  /** In the kernel's words: "the plot of Ada's hut, being levelled: 40% of 6.4 m³ cut and filled". */
  words: string;
  /** Wire 1.21: for a pit or its heap, the deposit the pit is dug for (0 for none). */
  deposit: number;
  /** Wire 1.72: the kernel's bank centre-line and current condition. */
  bank?: { ax: number; ay: number; bx: number; by: number; heightM: number; breached: boolean };
  /** Wire 1.73: an irrigation ditch's line from its intake to its field, and whether it is open. */
  ditch?: { ax: number; ay: number; bx: number; by: number; open: boolean };
  /** Wire 1.75 (kind 5, M6c slice BK): a stretch of an enclosure's palisade — its ends, its place
   * round the line, its state (0 to be built, 1 standing, 2 rotted through) and its gate (0 none,
   * 1 open, 2 shut). */
  sector?: { ax: number; ay: number; bx: number; by: number; index: number; state: number; gate: number };
}

/** A crossing over water (wire 1.60, M5c slice AW; ADR-0004 §7, ADR-0009 §9). */
export interface CrossingInfo {
  id: number;
  /** Its bridge system's name: "Log footbridge". */
  system: string;
  /** Its banks' centres, metres: where it is drawn from and to. */
  ax: number;
  ay: number;
  bx: number;
  by: number;
  /** Clear span, metres; its members side by side and their diameter, centimetres. */
  spanM: number;
  members: number;
  diameterCm: number;
  /** 0 being built, 1 open, 2 failed. */
  state: number;
  /** Labour it takes and done so far, hours. */
  labourH: number;
  workH: number;
  /** Its members' quality (0 while being built) and the share of their section rot has taken. */
  quality: number;
  loss: number;
  /** Its margin over one walker now (0 while being built or failed): below 1 it gives way under the
   * next to step onto it. */
  margin: number;
  /** Who it belongs to: 0 a household, 1 a polity; and which. */
  ownerKind: number;
  owner: number;
  /** In the kernel's words: "Ada's household's log footbridge, open since year 2: ...". */
  words: string;
  /** Its members' length, metres (the span and a bearing on either bank): drawn this long, centred
   * between the banks. */
  lengthM: number;
}

export interface CrossingsInfo {
  rev: number;
  crossings: CrossingInfo[];
}

/** One stretch of a way (wire 1.84, M8b slice CM; ADR-0029 §1). */
export interface WaySegmentInfo {
  /** Its centre line, metres from the map's north-west corner. */
  points: [number, number][];
  /** The corridor reserved for it, the width built and the width usable today, metres. */
  corridorM: number;
  builtM: number;
  usableM: number;
  /** Its surface in words: "cleared ground", "gravel". */
  surface: string;
  /** Its condition today, 0–1, and its steepest grade, rise over run. */
  condition: number;
  grade: number;
  /** Who keeps it, in words ("" for nobody). */
  keeper: string;
}

/** A way people have worked on (wire 1.84). */
export interface WayInfo {
  id: number;
  /** 0 a lane, 1 a street, 2 a main way, 3 a way between settlements: derived, shown only. */
  rank: number;
  rankName: string;
  /** Bits: 1 walking, 2 handcarts, 4 wagons on track. */
  modes: number;
  tripsADay: number;
  segments: WaySegmentInfo[];
  /** In the kernel's words: "Street of 240 m, 3.0 m wide at most; begun in year 2." */
  words: string;
  /** Wire 1.100 (M10b slice DV): a line of track's gauge, metres (0 for a way with none), its
   * bed's steepest grade, rise over run, and the share of it laid, 0–1 (1 for a way with no
   * track). */
  gaugeM: number;
  ruling: number;
  laid: number;
  /** Wire 1.102 (M10b slice DX): for a line, whether its ends are stations, the runs a day its
   * timetable sets, the fare a ride costs (kg of its engines' fuel), and since its last review the
   * rides taken and the goods its trains brought a day, kg. */
  stations: boolean;
  runsADay: number;
  fareKg: number;
  riders: number;
  freightKgDay: number;
}

/** A gas main (wire 1.103, M10b slice DY; ADR-0034 §8). */
export interface GasMainInfo {
  id: number;
  /** The household whose works feeds it. */
  works: number;
  /** Its centre line from the works, metres from the map's north-west corner. */
  points: [number, number][];
  lengthM: number;
  /** The share of it laid, 0–1; it carries gas only once whole. */
  laid: number;
  capacityKgH: number;
  broken: boolean;
  /** The buildings connected to it, and those whose burners are lit now. */
  homes: number;
  lit: number;
  /** In the kernel's words: "Gas main of 120 m from Ada's gasworks, 40% laid." */
  words: string;
}

/** A street lamp a polity set by law (wire 1.103). */
export interface StreetLampInfo {
  x: number;
  y: number;
  /** Whether it burns now. */
  lit: boolean;
  /** In the kernel's words: "Street lamp of Ashford, set by its law to light the streets; dark now." */
  words: string;
}

export interface WaysInfo {
  rev: number;
  ways: WayInfo[];
  /** Wire 1.103 (M10b slice DY): every gas main and street lamp, in the order made. */
  mains: GasMainInfo[];
  lamps: StreetLampInfo[];
  /** Wire 1.107 (M11a): every line of current, in the order made. */
  currents: CurrentLineInfo[];
}

/** A line of current (wire 1.107, M11a; ADR-0036 §3). */
export interface CurrentLineInfo {
  id: number;
  /** The household whose station feeds it. */
  station: number;
  /** Its centre line from the station, metres from the map's north-west corner. */
  points: [number, number][];
  lengthM: number;
  /** The share of it strung, 0–1; it carries current only once whole. */
  laid: number;
  ratingKw: number;
  broken: boolean;
  /** The buildings hooked up to it, and those lit now. */
  homes: number;
  lit: number;
  /** In the kernel's words: "Line of current of 120 m from Ada's station, 40% strung." */
  words: string;
  /** Wire 1.108 (M11c): a telegraph wire between two offices, carrying messages, not current;
   * `station` is the office that strings it. */
  telegraph: boolean;
}

/** One fact on a page, in the kernel's words (wire 1.124): a page shows any it is given. */
export interface Fact {
  /** Names the fact for tests and styling: "trying.hours". */
  key: string;
  label: string;
  value: string;
  /** "h"; empty for a value in words. */
  unit: string;
  /** How it was reckoned, or why it is so; empty for nothing to add. */
  why: string;
}

/** One technique the world knows or has known (wire 1.124). */
export interface TechniqueProgress {
  /** An index into Welcome.techniques. */
  technique: number;
  origin: "unrecorded" | "brought" | "found" | "observer" | "learnt";
  /** When it first came to be known, minutes (-1 unrecorded), by whom and where (0 and empty). */
  minute: number;
  person: number;
  personName: string;
  settlement: number;
  settlementName: string;
  /** How many know it now, and in how many settlements. */
  knownBy: number;
  knownIn: number;
  /** When it was lost, minutes; -1 while anyone knows it. */
  lostMinute: number;
  /** In the kernel's words. */
  words: string;
}

/** A find or a loss in one settlement (wire 1.124). */
export interface ProgressEvent {
  technique: number;
  minute: number;
  lost: boolean;
  settlement: number;
  words: string;
}

/** A kind of machine, line or engine-driven vehicle (wire 1.124). */
export interface InstallationRow {
  key: string;
  name: string;
  standing: number;
  /** How many are in use now; -1 where the kernel keeps no count of use. */
  inUse: number;
  why: string;
}

/** What the world has found, uses and lost (wire 1.124). */
export interface ProgressInfo {
  techniques: TechniqueProgress[];
  /** The latest finds and losses, newest first. */
  latest: ProgressEvent[];
  installations: InstallationRow[];
  /** Each settlement described by what stands there. */
  places: { settlement: number; name: string; words: string }[];
  facts: Fact[];
  /** The pace of finding, once a world has one to set. */
  pace: Fact | null;
  /** The labelled scenario it was begun as; empty for none. */
  scenario: string;
}

/** A boat or a cart (wire 1.86, M8b slices CO and CP; ADR-0029 §3), a wagon on its line (wire
 * 1.100, M10b slice DV) or an engine on rails (wire 1.101, M10b slice DW). */
export interface VehicleInfo {
  id: number;
  /** 0 a boat, 1 a cart, 2 a wagon, 3 an engine on rails. */
  mode: number;
  /** Its content name: "Dugout". */
  name: string;
  /** The household it is of, and that household in words: "Ada's household". */
  owner: number;
  ownerName: string;
  /** Where it stands, metres from the map's north-west corner. */
  x: number;
  y: number;
  /** How far it is made, 0–1 (1 made), and its wear, 0–1. */
  made: number;
  wear: number;
  /** Who of its household has it out now (0 for nobody), and the goods aboard, kg. */
  outWith: number;
  loadKg: number;
  /** In the kernel's words: "Ada's household's dugout, made in year 2; out with Bo, 40 kg aboard". */
  words: string;
  /** Wire 1.101: an engine's or wagon's run along its line: 0 on none, 1 waiting at a loop or end,
   * 2 running, 3 arrived; on a run, where it stands is where the run has it now. */
  run: number;
  /** Wire 1.124: an engine drives it: a road engine, a locomotive. */
  powered: boolean;
}

export interface VehiclesInfo {
  rev: number;
  vehicles: VehicleInfo[];
}

/** A rectangle of a plan's ground, metres from the map's north-west corner (wire 1.88). */
export interface PlanRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** A plan put forward or in force (wire 1.88, M8c slice CT; ADR-0030 §3), in three layers kept
 * apart: the streets and square it reserves and the parcels it lays out; the reserved ground a way
 * already runs over; and the plots of the buildings standing on reserved ground. */
export interface PlanInfo {
  law: number;
  version: number;
  inForce: boolean;
  streets: PlanRect[];
  sites: PlanRect[];
  parcels: PlanRect[];
  built: PlanRect[];
  occupied: PlanRect[];
  /** In the kernel's words: "Ashford: a plan (version 1) of …, in force; 1 building stands on its
   * reserved ground". */
  words: string;
}

export interface PlansInfo {
  rev: number;
  plans: PlanInfo[];
}

/** A plot on the land map (wire 1.89, M8c slice CX; ADR-0030 §1): drawn from what is recorded of
 * it, never from a land value the kernel keeps: what was paid for it, kcal (0 for none), and what
 * its household reckoned it worth, the hours a year it saved over the next best of `weighed`
 * plots (0 weighed for none). Neither is "nothing recorded". */
export interface LandPlot {
  rect: PlanRect;
  paidKcal: number;
  reckonedH: number;
  weighed: number;
}

export interface LandInfo {
  rev: number;
  plots: LandPlot[];
}

/** A well (wire 1.61, M6a slice AY; ADR-0021 §3). */
export interface WellInfo {
  id: number;
  /** Its well system's name: "Timber-lined well". */
  system: string;
  /** Its centre and the radius dug, metres. */
  x: number;
  y: number;
  radiusM: number;
  /** 0 being dug, 1 open, 2 given up, 3 fallen in. */
  state: number;
  /** How deep it is dug and lined, and how deep its diggers now mean to take it, metres. */
  depthM: number;
  targetM: number;
  /** While open: the water standing in its shaft and how far below the ground its surface is,
   * metres (0 otherwise). */
  waterM: number;
  belowM: number;
  /** Its lining's quality (0 until it opens) and the share rot has taken. */
  quality: number;
  loss: number;
  /** The household it is the well of. */
  household: number;
  /** In the kernel's words: "Ada's household's timber-lined well, open since year 2: ...". */
  words: string;
  /** Wire 1.62 (M6a slice AZ): what fouls its water, in the kernel's words ("Its water holds
   * cholera: about 120 doses, a dose in every 14 L"); empty when nothing does. */
  fouled: string;
}

/** A spring flowing today (wire 1.61): where it rises, what flows to it in a day (m³) and what was
 * drawn there today (L). */
export interface SpringInfo {
  x: number;
  y: number;
  flowM3Day: number;
  drawnL: number;
}

/** Where people stood at a river's or lake's edge to draw water today, and how many times they
 * came for it there (wire 1.61). */
export interface BankDrawInfo {
  x: number;
  y: number;
  trips: number;
}

export interface FloodCellInfo {
  cell: number;
  depthM: number;
}

/** A water mill (wire 1.97, M10a slice DR): its wheel, the fall it takes, its power today and
 * its wheel's rating (kW), whether its headrace is dug, whose it is, and all of it in words. */
export interface MillInfo {
  id: number;
  x: number;
  y: number;
  headM: number;
  kw: number;
  ratedKw: number;
  dug: boolean;
  household: number;
  words: string;
}

/** A tip's ground (wire 1.113, ADR-0038's amendment of 2026-11-18): its centre and size, metres,
 * whether all that was tipped there lies under earth, the kilograms tipped and lying open, and
 * all of it in words. */
export interface TipInfo {
  id: number;
  x: number;
  y: number;
  wM: number;
  hM: number;
  covered: boolean;
  tippedKg: number;
  openKg: number;
  words: string;
  /** Wire 1.116: how full it is, cubic metres filled of those it holds (capacity 0 for a tip with
   * no ground, which never fills, and from an older kernel). */
  filledM3: number;
  capacityM3: number;
}

export interface WaterInfo {
  rev: number;
  wells: WellInfo[];
  springs: SpringInfo[];
  /** The rivers' flow today against their mean (1 is the mean). */
  flow: number;
  banks: BankDrawInfo[];
  /** Flooded cells today with water depth, metres. */
  flooded: FloodCellInfo[];
  /** Every water mill (wire 1.97). */
  mills: MillInfo[];
  /** Every tip's ground (wire 1.113). */
  tips: TipInfo[];
}

/** A source of water as one home stands to it (wire 1.66): `kind` 1 its own well, 2 a well by
 * right (its polity's or its kin's), 3 another's well, 4 a spring, 5 the water's edge. */
export interface CoverageSource {
  name: string;
  x: number;
  y: number;
  kind: number;
  /** Walking minutes from the home on the walking grid; null when not within the search. */
  minutes: number | null;
  /** For *did come*: the days of the period its people drew there. */
  days: number;
}

/** One kernel probe and realized fire work (wire 1.70). */
export interface FireHelp {
  adultsNow: number;
  nearestWalkMin: number | null;
  unknownRoutes: number;
  waterAvailable: boolean;
  fireEpisodes: number;
  helpedEpisodes: number;
  helpers: number;
  waterL: number;
  firstWorkMin: number | null;
  observerEpisodes: number;
}

/** One home under a lens (wire 1.66): the water it could reach and where its people did come. */
export interface CoverageHome {
  household: number;
  name: string;
  x: number;
  y: number;
  settlement: number;
  /** Could reach: the nearest source of any kind; null when none is within the search. */
  nearest: CoverageSource | null;
  /** The nearest its people may draw at by right, when that is not the nearest. */
  byRight: CoverageSource | null;
  /** Did come: where its people drew water in the period, most days first. */
  drew: CoverageSource[];
  words: string[];
  fireHelp?: FireHelp;
}

/** A lens's homes with its legend's parts (15-01 §3.1): title, scope, period, denominator. */
/** A bottleneck on the Traffic lens (wire 1.85, M8b slice CN; ADR-0029 §9). */
export interface CoveragePlace {
  /** In words: "Ada's household's log footbridge", "a gate of Ashford's palisade". */
  name: string;
  x: number;
  y: number;
  settlement: number;
  /** Its passages and minutes waited over about the last 30 days, each fading; those who stood
   * short of its approach; its longest wait remembered, minutes. */
  passages: number;
  waitedMin: number;
  heldShort: number;
  longestMin: number;
  /** By hour of the day (24 each): passages, and seconds waited a passage. */
  hourPassages: number[];
  hourWaitS: number[];
  words: string[];
}

export interface CoverageInfo {
  lens: number;
  title: string;
  scope: string;
  /** Each layer's period: *could reach*'s, then *did come*'s. */
  periods: string[];
  denominator: string;
  homes: CoverageHome[];
  /** The search's furthest walk, minutes. */
  limitMin: number;
  /** The period of *did come*, days. */
  days: number;
  summary: string[];
  /** The Traffic lens's bottlenecks (lens 3), busiest first. */
  places: CoveragePlace[];
}

export interface EarthworksInfo {
  rev: number;
  works: EarthworkInfo[];
  /** Cells a side of a tile of the ground's changes, tiles across the map, and each changed tile's
   * index (row by row) and revision. */
  tileCells: number;
  tilesX: number;
  tiles: { index: number; rev: number }[];
}

/** A rectangle of the map, metres from the north-west corner. */
export interface Box {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}

/** Wire 1.127 (live scale, slice L08): whom the page asks for. */
export interface PeopleAsk {
  /** Everybody in it; null asks for nobody by where they are. */
  view: Box | null;
  /** These, wherever they are; at most 256. */
  ids: number[];
  /** Households asked after; at most 256. */
  households: number[];
}

/** The answer, from the rows of one snapshot of the host. */
export interface PeopleInView {
  /** Those of the rectangle, or a sample of them, and those asked for by id who live. */
  people: PersonBrief[];
  /** Everybody in the rectangle, and how many of them are in `people`. */
  inView: number;
  shown: number;
  /** Everybody living, wherever they are. */
  living: number;
  /** The minute the rows are of. */
  minute: number;
  epoch: number;
  worldId: string;
  /** Each household asked after: how many of it live, and the eldest of them (0 = nobody). */
  homes: { household: number; living: number; eldest: number }[];
}

export type ResponseBody =
  | { kind: "ack"; message: string }
  | { kind: "raster"; tile: RasterTile }
  | { kind: "hydrography"; hydrography: Hydrography }
  | { kind: "saves"; saves: SaveEntry[] }
  | { kind: "trips"; trips: TripInfo[] }
  | { kind: "people"; people: PeopleInView }
  | { kind: "person"; person: PersonInfo }
  | { kind: "chronicle"; entries: ChronicleEntry[]; head: number }
  | { kind: "fields"; rev: number; fields: FieldInfo[] }
  | { kind: "buildings"; rev: number; buildings: BuildingInfo[] }
  | { kind: "paths"; paths: PathsInfo }
  | { kind: "markets"; rev: number; markets: MarketInfo[] }
  | { kind: "firms"; rev: number; firms: FirmBrief[] }
  | { kind: "firm"; firm: FirmInfo }
  | { kind: "wealth"; wealth: WealthInfo }
  | { kind: "knowledge"; knowledge: KnowledgeInfo }
  | { kind: "facts"; facts: Fact[] }
  | { kind: "progress"; progress: ProgressInfo }
  | { kind: "deposits"; deposits: DepositsInfo }
  | { kind: "earthworks"; earthworks: EarthworksInfo }
  | { kind: "crossings"; crossings: CrossingsInfo }
  | { kind: "ways"; ways: WaysInfo }
  | { kind: "vehicles"; vehicles: VehiclesInfo }
  | { kind: "plans"; plans: PlansInfo }
  | { kind: "land"; land: LandInfo }
  | { kind: "water"; water: WaterInfo }
  | { kind: "weather"; weather: WeatherReport }
  | { kind: "standing"; standing: StandingInfo }
  | { kind: "government"; government: GovernmentInfo }
  | { kind: "order"; order: OrderInfo }
  | { kind: "incidents"; incidents: IncidentsInfo }
  | { kind: "incident"; incident: IncidentInfo }
  | { kind: "outbreak"; outbreak: OutbreakInfo }
  | { kind: "conflagration"; conflagration: ConflagrationInfo }
  | { kind: "quake"; quake: QuakeInfo }
  | { kind: "flood"; flood: FloodInfo }
  | { kind: "storm"; storm: StormInfo }
  | { kind: "coverage"; coverage: CoverageInfo };

// ---- Viewers (wire 1.110, M12b, ADR-0039 §6) ------------------------------------------------

/** A connection's role: the driver commands the world and its time; a spectator watches. */
export type ViewerRole = "driver" | "spectator";

/** One connection to the observer socket. */
export interface ViewerInfo {
  id: number;
  /** The client's name from its hello. */
  name: string;
  /** Connects from the host's own machine; otherwise from the local network. */
  local: boolean;
  role: ViewerRole;
}

/** Who watches and who drives, as this connection sees it; the host sends it in an events frame
 * after the welcome and whenever a role changes. */
export interface Viewers {
  you: number;
  role: ViewerRole;
  /** The connection that drives; 0 when none does. */
  driver: number;
  /** Every connection, oldest first. */
  viewers: ViewerInfo[];
}

// ---- Incidents (wire 1.64, M6a slice BB, ADR-0015 §8) --------------------------------------

/** 1 a taking, 2 a case of illness, 4 a building's fire (wire 1.68), 6 high water at a river
 * reach and 8 storm damage to a building (wire 1.69), 10 a wait (wire 1.85), 11 a building that
 * fell or cracked when the ground shook (wire 1.91). */
export type IncidentKind = 1 | 2 | 4 | 6 | 8 | 10 | 11;

/** Where a list of incidents goes on from. */
export interface IncidentKey {
  minute: number;
  kind: number;
  id: number;
}

/** One incident of any kind, its three layers in the kernel's words and kept apart. */
export interface IncidentRow {
  kind: number;
  id: number;
  /** When it began: a taking to the minute, an infection to the day. */
  minute: number;
  settlement: number;
  at: [number, number];
  /** Whom the words begin with: the one who went to take, or the one who took ill; for a fire,
   * the building that burned (its id), named "The hut of Wren's household". */
  who: number;
  whoName: string;
  /** What happened, after the name: the kernel's truth, which nobody in the world reads. */
  happened: string;
  /** What people know. */
  known: string;
  /** What the polity knows and did. */
  polity: string;
  /** The observer's influence that started it (0: none). */
  observer: number;
  /** The outbreak it is part of (0: none). */
  outbreak: number;
  open: boolean;
  /** Wire 1.68: the conflagration a fire is part of (0: none). */
  conflagration: number;
  /** Wire 1.69: the flood high water (kind 6) is part of, and the storm damage (kind 8) is part
   * of (0: none). */
  flood: number;
  storm: number;
  /** Wire 1.91: the shaking a building that fell or cracked (kind 11) is part of (0: none). */
  quake: number;
}

/** How many incidents of a kind there are, in the scope asked. */
export interface IncidentTotal {
  kind: number;
  all: number;
  known: number;
  polity: number;
  observer: number;
}

/** An outbreak: the episode its cases are part of. */
export interface OutbreakRow {
  id: number;
  disease: string;
  settlement: number;
  /** Minutes; ended -1 while it runs. */
  began: number;
  ended: number;
  took: number;
  ill: number;
  died: number;
  observer: number;
  words: string;
}

/** A conflagration (wire 1.68): fires caught from one another. */
export interface ConflagrationRow {
  id: number;
  settlement: number;
  /** Minutes; ended -1 while it burns. */
  began: number;
  ended: number;
  burned: number;
  died: number;
  goodsKg: number;
  observer: number;
  words: string;
}

/** A flood (wire 1.69): reaches above bankfull, one high water after another. */
export interface FloodRow {
  id: number;
  /** The reach it began on. */
  reach: number;
  settlement: number;
  /** Minutes; ended -1 while it runs. */
  began: number;
  ended: number;
  peakDischargeM3s: number;
  peakDepthM: number;
  buildingsFlooded: number;
  fieldsSubmerged: number;
  spoiledKg: number;
  observer: number;
  words: string;
}

/** A storm (wire 1.69): a day of wind that tore coverings. */
export interface StormRow {
  id: number;
  settlement: number;
  /** Minutes; ended -1 while it runs. */
  began: number;
  ended: number;
  peakWindSpeedMs: number;
  buildingsDamaged: number;
  observer: number;
  words: string;
}

/** A shaking (wire 1.91): the ground shaken by the observer, and what the buildings it reached
 * did. */
export interface QuakeRow {
  id: number;
  /** The settlement it was sent to (0: the whole map). */
  settlement: number;
  /** When it shook, as a minute. */
  at: number;
  /** The share of a building's weight it put on each sideways. */
  strength: number;
  reached: number;
  fell: number;
  cracked: number;
  deaths: number;
  observer: number;
  words: string;
}

export interface IncidentsInfo {
  minute: number;
  rows: IncidentRow[];
  next: IncidentKey | null;
  totals: IncidentTotal[];
  outbreaks: OutbreakRow[];
  /** Wire 1.68: every conflagration in scope, newest first. */
  conflagrations: ConflagrationRow[];
  /** Wire 1.69: every flood and every storm in scope, newest first. */
  floods: FloodRow[];
  storms: StormRow[];
  /** Wire 1.91: every shaking in scope, newest first. */
  quakes: QuakeRow[];
}

/** A step in an incident's chain. */
export interface IncidentStep {
  label: string;
  /** -1 when not reached or not recorded. */
  minute: number;
  state: "reached" | "not reached" | "not recorded";
  byDay: boolean;
  words: string;
}

export type LinkRelation = "caused_by" | "part_of" | "responded_to";
export type LinkTarget =
  | "influence"
  | "person"
  | "household"
  | "source"
  | "outbreak"
  | "taking"
  | "illness"
  | "fire"
  | "conflagration"
  | "building"
  | "flood"
  | "storm"
  | "quake";

/** A typed link, recorded when it happened. */
export interface IncidentLink {
  relation: LinkRelation;
  target: LinkTarget;
  id: number;
  words: string;
}

export interface IncidentInfo {
  row: IncidentRow;
  steps: IncidentStep[];
  links: IncidentLink[];
  truth: string[];
  knowledge: string[];
  polity: string[];
}

/** A source of water an outbreak's cases drank from, or one people suspect. */
export interface OutbreakSource {
  name: string;
  cases: number;
  truth: string[];
  knowledge: string[];
  polity: string[];
}

export interface OutbreakInfo {
  row: OutbreakRow;
  cause: string;
  causeLink: IncidentLink | null;
  /** The first day of the curve, as a minute. */
  start: number;
  /** Cases by day from `start`: those who took it, and those who fell ill. */
  took: number[];
  onset: number[];
  routes: string[];
  sources: OutbreakSource[];
  members: IncidentRow[];
  membersTotal: number;
}

/** A conflagration's page (wire 1.68): how it began, the wind and dryness when it first spread,
 * its fires in the order they caught, and the buildings its heat reached that held. */
export interface ConflagrationInfo {
  row: ConflagrationRow;
  cause: string;
  causeLink: IncidentLink | null;
  weather: string;
  fires: IncidentRow[];
  held: string[];
}

/** A flood's page (wire 1.69): how it began, the weather, its high waters (incidents of kind 6)
 * and what it did. */
export interface FloodInfo {
  row: FloodRow;
  cause: string;
  causeLink: IncidentLink | null;
  weather: string;
  incidents: IncidentRow[];
  summary: string[];
}

/** A storm's page (wire 1.69): how it began, its wind, the coverings it tore (incidents of kind
 * 8) and what it did. */
export interface StormInfo {
  row: StormRow;
  cause: string;
  causeLink: IncidentLink | null;
  weather: string;
  incidents: IncidentRow[];
  summary: string[];
}

/** A shaking's page (wire 1.91): who sent it, what it reached, and each building that fell or
 * cracked. */
export interface QuakeInfo {
  row: QuakeRow;
  cause: string;
  causeLink: IncidentLink | null;
  /** Its buildings that fell or cracked, as incidents of kind 11. */
  incidents: IncidentRow[];
  summary: string[];
}

export type ErrorCode =
  | "unknown"
  | "bad-request"
  | "busy"
  | "no-world"
  | "not-found"
  | "incompatible"
  | "internal"
  /** Wire 1.110: a spectator's command (ADR-0039 §6). */
  | "not-driver";

export interface ErrorInfo {
  code: ErrorCode;
  message: string;
}

// ---- Builders ---------------------------------------------------------------------------------

function finish(builder: flatbuffers.Builder, root: flatbuffers.Offset): Uint8Array {
  builder.finish(root);
  return builder.asUint8Array().slice();
}

export function hello(client: string): Uint8Array {
  const b = new flatbuffers.Builder(64);
  const name = b.createString(client);
  return finish(b, W.Hello.createHello(b, name));
}

function command(
  b: flatbuffers.Builder,
  type: W.CommandBody,
  body: flatbuffers.Offset,
): Uint8Array {
  return finish(b, W.Command.createCommand(b, type, body));
}

function query(b: flatbuffers.Builder, type: W.QueryBody, body: flatbuffers.Offset): Uint8Array {
  return finish(b, W.Query.createQuery(b, type, body));
}

export function newWorld(args: {
  seed: bigint;
  presetId: string;
  sizeCells: number;
  name: string;
  /** People in the founding band; 0 = the content's default. */
  bandSize?: number;
  /** The property regime, by content id; empty or absent = the content's default. */
  regimeId?: string;
  /** People in each further founding group (wire 1.49); 0 = the content's default. */
  neighbours?: number[];
  /** The founding groups know where each other camped (wire 1.50, ADR-0018 §6). */
  neighboursKnown?: boolean;
  /** The start, by content id (wire 1.123); empty or absent = none, the people profile's alone. */
  startId?: string;
  /** Each founding group's culture, by content id, the first band's first (wire 1.123); an empty
   * entry, or none past the end, is a group drawn as the content's people are. */
  cultures?: string[];
  /** How fast things are found out, in thousandths of the content's pace (wire 1.125); absent =
   * 1000, which is not written either. */
  findingPace?: number;
}): Uint8Array {
  const b = new flatbuffers.Builder(128);
  const preset = b.createString(args.presetId);
  const name = b.createString(args.name);
  const regime = b.createString(args.regimeId ?? "");
  const neighbours = W.NewWorld.createNeighboursVector(b, args.neighbours ?? []);
  // Neither field is written when none is chosen, so a default world's command is as before.
  const start = args.startId ? b.createString(args.startId) : 0;
  const cultureIds = args.cultures ?? [];
  const cultures =
    cultureIds.length > 0
      ? W.NewWorld.createCulturesVector(
          b,
          cultureIds.map((id) => b.createString(id)),
        )
      : 0;
  const body = W.NewWorld.createNewWorld(
    b,
    args.seed,
    preset,
    args.sizeCells,
    name,
    args.bandSize ?? 0,
    regime,
    neighbours,
    args.neighboursKnown ?? false,
    start,
    cultures,
    args.findingPace ?? 1000,
  );
  return command(b, W.CommandBody.NewWorld, body);
}

export function saveWorld(label: string): Uint8Array {
  const b = new flatbuffers.Builder(64);
  const text = b.createString(label);
  return command(b, W.CommandBody.SaveWorld, W.SaveWorld.createSaveWorld(b, text));
}

export function loadWorld(file: string): Uint8Array {
  const b = new flatbuffers.Builder(128);
  const text = b.createString(file);
  return command(b, W.CommandBody.LoadWorld, W.LoadWorld.createLoadWorld(b, text));
}

export function setClock(paused: boolean, speed: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return command(b, W.CommandBody.SetClock, W.SetClock.createSetClock(b, paused, speed));
}

/** Settlements away from the observer's focus lived by household, or not (wire 1.93, M9b slice
 * DK, ADR-0032 §6): `focus` the settlement it centres (0: none), `pins` those it holds in detail,
 * and `follow` the person it follows (wire 1.94; 0: none), whose settlement is held as the focus
 * is. */
export function setResolution(
  byFocus: boolean,
  focus: number,
  pins: number[],
  follow = 0,
): Uint8Array {
  const b = new flatbuffers.Builder(64);
  const pinned = W.SetResolution.createPinsVector(
    b,
    pins.map((p) => BigInt(p)),
  );
  const body = W.SetResolution.createSetResolution(
    b,
    byFocus,
    BigInt(focus),
    pinned,
    BigInt(follow),
  );
  return command(b, W.CommandBody.SetResolution, body);
}

export function cancelTask(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.CancelTask.startCancelTask(b);
  return command(b, W.CommandBody.CancelTask, W.CancelTask.endCancelTask(b));
}

/**
 * Sends `families` families (1 to 20; the host refuses more) to a point on the map, metres
 * (god tool). They arrive together and settle side by side.
 */
export function spawnFamily(x: number, y: number, families = 1): Uint8Array {
  const b = new flatbuffers.Builder(32);
  W.SpawnFamily.startSpawnFamily(b);
  W.SpawnFamily.addAt(b, W.Vec2.createVec2(b, x, y));
  W.SpawnFamily.addFamilies(b, families);
  return command(b, W.CommandBody.SpawnFamily, W.SpawnFamily.endSpawnFamily(b));
}

/**
 * The observer introduces a technique (god tool, ADR-0008 §6): a living person comes to know it,
 * or with `awareOnly` only hears of it. `technique` is an index into Welcome.techniques.
 */
export function introduceTechnique(person: number, technique: number, awareOnly: boolean): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.IntroduceTechnique.createIntroduceTechnique(
    b,
    BigInt(person),
    technique,
    awareOnly,
  );
  return command(b, W.CommandBody.IntroduceTechnique, body);
}

/**
 * The observer whispers a true claim to a living adult (god tool, M4c slice AJ, ADR-0016 §5):
 * `claim` is a number from their PersonInfo.news. A repeat refreshes it and adds nothing.
 */
export function whisper(person: number, claim: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.Whisper.createWhisper(b, BigInt(person), claim);
  return command(b, W.CommandBody.Whisper, body);
}

/**
 * The observer tells a living adult of an ideology (god tool, M4c slice AJ, ADR-0016 §5):
 * `ideology` is an index into Welcome.ideologies. They weigh it as one heard of from no one.
 */
export function tellOfIdeology(person: number, ideology: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.TellOfIdeology.createTellOfIdeology(b, BigInt(person), ideology);
  return command(b, W.CommandBody.TellOfIdeology, body);
}

/**
 * The observer brings a disease to someone (god tool, M6a slice AZ, ADR-0021 §8): `disease` is an
 * index into Welcome.diseases. They have it as if they took it elsewhere; whether it goes further
 * is the disease's and people's. Refused for someone who already has it.
 */
/** Shakes the ground under settlement `settlement`, or the whole map when it is 0, with a sideways
 * share `strength` of every building's weight (god tool, wire 1.90). */
export function shake(strength: number, settlement: bigint): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.Shake.createShake(b, strength, settlement);
  return command(b, W.CommandBody.Shake, body);
}

/** Holds back the rain for `months` months, `depth` standard deviations dry (god tool, wire 1.63). */
/** Changes the climate (wire 1.96, M9c slice DM, ADR-0032 §9): every temperature normal
 * `offsetC` °C warmer or cooler and every wet day's rain times `wetFactor`, over `rampYears`. */
export function forceClimate(offsetC: number, wetFactor: number, rampYears: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.ForceClimate.createForceClimate(b, offsetC, wetFactor, rampYears);
  return command(b, W.CommandBody.ForceClimate, body);
}

/** Hands the driving to the connection `to` (wire 1.110, ADR-0039 §6); only the driver may. */
export function handOver(to: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return command(b, W.CommandBody.HandOver, W.HandOver.createHandOver(b, BigInt(to)));
}

export function drought(months: number, depth: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.Drought.createDrought(b, months, depth);
  return command(b, W.CommandBody.Drought, body);
}

export function plague(person: number, disease: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.Plague.createPlague(b, BigInt(person), disease);
  return command(b, W.CommandBody.Plague, body);
}

/** The observer sets how fast things are found out from now on (wire 1.125), in thousandths. */
export function setFindingPace(thousandths: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return command(b, W.CommandBody.SetFindingPace, W.SetFindingPace.createSetFindingPace(b, thousandths));
}

/**
 * The observer sets a building's covering alight (god tool, wire 1.68, ADR-0022 §14): it burns as
 * any fire does. Refused for a building with no roof, one already burning, or one whose covering
 * is gone.
 */
export function setFire(building: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.SetFire.createSetFire(b, BigInt(building));
  return command(b, W.CommandBody.SetFire, body);
}

/**
 * The observer raises river reach `reach` (its index in the hydrography) to `dischargeM3s` for
 * `days` days, 1 to 365 (god tool, wire 1.69, ADR-0022 §14). Routing decides what floods.
 */
export function raiseRiver(reach: number, dischargeM3s: number, days: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.RaiseRiver.createRaiseRiver(b, reach, dischargeM3s, days);
  return command(b, W.CommandBody.RaiseRiver, body);
}

/**
 * The observer sends a storm today of `windSpeedMs` from `directionDeg`, clockwise from north, 0
 * to 360 (god tool, wire 1.69, ADR-0022 §14). What it tears is the roofs'.
 */
export function sendStorm(windSpeedMs: number, directionDeg: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.SendStorm.createSendStorm(b, windSpeedMs, directionDeg);
  return command(b, W.CommandBody.SendStorm, body);
}

/**
 * The observer sends an agitator (god tool, M4c slice AJ, ADR-0016 §5): one adult newcomer
 * holding an ideology (an index into Welcome.ideologies) arrives where a family would.
 */
export function sendAgitator(xM: number, yM: number, ideology: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  W.SendAgitator.startSendAgitator(b);
  W.SendAgitator.addAt(b, W.Vec2.createVec2(b, xM, yM));
  W.SendAgitator.addIdeology(b, ideology);
  return command(b, W.CommandBody.SendAgitator, W.SendAgitator.endSendAgitator(b));
}

/**
 * The observer sends a migration wave (god tool, M5a slice AN, ADR-0016 §5): `households`
 * households (5–50) of one band come to where the map was clicked from its nearest edge over `days`
 * days (1–7), each carrying `months` months of food (0–12).
 */
export function sendWave(xM: number, yM: number, households: number, days: number, months: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  W.SendWave.startSendWave(b);
  W.SendWave.addAt(b, W.Vec2.createVec2(b, xM, yM));
  W.SendWave.addHouseholds(b, households);
  W.SendWave.addDays(b, days);
  W.SendWave.addMonths(b, months);
  return command(b, W.CommandBody.SendWave, W.SendWave.endSendWave(b));
}

/**
 * The observer blesses a living person, or with `curse` curses them, for `days` days, moving
 * their own draws for illness or accident and for finding things out by `share` of their way
 * (god tool, M4c slice AJ, ADR-0016 §5).
 */
export function bless(person: number, curse: boolean, days: number, share: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.Bless.createBless(b, BigInt(person), curse, days, share);
  return command(b, W.CommandBody.Bless, body);
}

/** Kinds of chronicle entry that stop a skip (wire 1.95, M9c slice DL): bits of `stopOn`. */
export const SkipStop = {
  settlements: 1,
  hunger: 2,
  disasters: 4,
  politics: 8,
  discoveries: 16,
  all: 31,
} as const;

/** Runs ahead to a simulation minute, unpaced at the speed set; or skips there, at the fastest
 * speed with every settlement lived by household, stopping too at the first chronicle entry of a
 * kind marked in `stopOn` (wire 1.95, ADR-0032 §7). */
export function runUntil(minute: number, skip = false, stopOn = 0): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.RunUntil.createRunUntil(b, BigInt(minute), skip, stopOn);
  return command(b, W.CommandBody.RunUntil, body);
}

export function recoverWorld(accept: boolean): Uint8Array {
  const b = new flatbuffers.Builder(16);
  return command(b, W.CommandBody.RecoverWorld, W.RecoverWorld.createRecoverWorld(b, accept));
}

export function getRaster(q: RasterQuery): Uint8Array {
  const b = new flatbuffers.Builder(64);
  const body = W.GetRaster.createGetRaster(
    b,
    q.layer as number as W.RasterLayer,
    q.level,
    q.x0,
    q.y0,
    q.width,
    q.height,
  );
  return query(b, W.QueryBody.GetRaster, body);
}

export function getHydrography(toleranceM: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(
    b,
    W.QueryBody.GetHydrography,
    W.GetHydrography.createGetHydrography(b, toleranceM),
  );
}

export function listSaves(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.ListSaves.startListSaves(b);
  return query(b, W.QueryBody.ListSaves, W.ListSaves.endListSaves(b));
}

export function getTrips(ids: number[]): Uint8Array {
  const b = new flatbuffers.Builder(32 + ids.length * 8);
  const vector = W.GetTrips.createIdsVector(b, ids.map((id) => BigInt(id)));
  return query(b, W.QueryBody.GetTrips, W.GetTrips.createGetTrips(b, vector));
}

/** Wire 1.127: the people of a rectangle and those named, as the host's last snapshot has them. */
export function getPeople(ask: PeopleAsk): Uint8Array {
  const b = new flatbuffers.Builder(64 + (ask.ids.length + ask.households.length) * 8);
  const ids = W.GetPeople.createIdsVector(b, ask.ids.map((id) => BigInt(id)));
  const households = W.GetPeople.createHouseholdsVector(b, ask.households.map((id) => BigInt(id)));
  W.GetPeople.startGetPeople(b);
  if (ask.view) {
    W.GetPeople.addFrom(b, W.Vec2.createVec2(b, ask.view.x0, ask.view.y0));
    W.GetPeople.addTo(b, W.Vec2.createVec2(b, ask.view.x1, ask.view.y1));
  }
  W.GetPeople.addIds(b, ids);
  W.GetPeople.addHouseholds(b, households);
  return query(b, W.QueryBody.GetPeople, W.GetPeople.endGetPeople(b));
}

export function getPerson(id: number, decisions: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(b, W.QueryBody.GetPerson, W.GetPerson.createGetPerson(b, BigInt(id), decisions));
}

export function getFields(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetFields.startGetFields(b);
  return query(b, W.QueryBody.GetFields, W.GetFields.endGetFields(b));
}

export function getBuildings(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetBuildings.startGetBuildings(b);
  return query(b, W.QueryBody.GetBuildings, W.GetBuildings.endGetBuildings(b));
}

export function getPaths(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetPaths.startGetPaths(b);
  return query(b, W.QueryBody.GetPaths, W.GetPaths.endGetPaths(b));
}

export function getMarkets(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetMarkets.startGetMarkets(b);
  return query(b, W.QueryBody.GetMarkets, W.GetMarkets.endGetMarkets(b));
}

export function getFirms(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetFirms.startGetFirms(b);
  return query(b, W.QueryBody.GetFirms, W.GetFirms.endGetFirms(b));
}

export function getFirm(id: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(b, W.QueryBody.GetFirm, W.GetFirm.createGetFirm(b, BigInt(id)));
}

export function getDeposits(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetDeposits.startGetDeposits(b);
  return query(b, W.QueryBody.GetDeposits, W.GetDeposits.endGetDeposits(b));
}

export function getEarthworks(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetEarthworks.startGetEarthworks(b);
  return query(b, W.QueryBody.GetEarthworks, W.GetEarthworks.endGetEarthworks(b));
}

export function getCrossings(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetCrossings.startGetCrossings(b);
  return query(b, W.QueryBody.GetCrossings, W.GetCrossings.endGetCrossings(b));
}

export function getWays(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetWays.startGetWays(b);
  return query(b, W.QueryBody.GetWays, W.GetWays.endGetWays(b));
}

export function getVehicles(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetVehicles.startGetVehicles(b);
  return query(b, W.QueryBody.GetVehicles, W.GetVehicles.endGetVehicles(b));
}

export function getPlans(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetPlans.startGetPlans(b);
  return query(b, W.QueryBody.GetPlans, W.GetPlans.endGetPlans(b));
}

export function getLand(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetLand.startGetLand(b);
  return query(b, W.QueryBody.GetLand, W.GetLand.endGetLand(b));
}

/** A page of incidents (wire 1.64): `settlement` 0 for every one, `kind` 0 for every kind. */
export function getIncidents(settlement: number, kind: number, before: IncidentKey | null, limit: number): Uint8Array {
  const b = new flatbuffers.Builder(64);
  W.GetIncidents.startGetIncidents(b);
  W.GetIncidents.addSettlement(b, BigInt(settlement));
  W.GetIncidents.addKind(b, kind);
  if (before) {
    W.GetIncidents.addBefore(b, W.IncidentKey.createIncidentKey(b, BigInt(before.minute), before.kind, before.id));
  }
  W.GetIncidents.addLimit(b, limit);
  return query(b, W.QueryBody.GetIncidents, W.GetIncidents.endGetIncidents(b));
}

/** One incident's page (wire 1.64). */
export function getIncident(kind: number, id: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(b, W.QueryBody.GetIncident, W.GetIncident.createGetIncident(b, kind, id));
}

/** One outbreak's page (wire 1.64): `limit` cases listed, 0 for the default. */
export function getOutbreak(id: number, limit: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(b, W.QueryBody.GetOutbreak, W.GetOutbreak.createGetOutbreak(b, id, limit));
}

/** One conflagration's page (wire 1.68). */
export function getConflagration(id: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(b, W.QueryBody.GetConflagration, W.GetConflagration.createGetConflagration(b, id));
}

/** One flood's page (wire 1.69). */
export function getFlood(id: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(b, W.QueryBody.GetFlood, W.GetFlood.createGetFlood(b, id));
}

/** One storm's page (wire 1.69). */
export function getStorm(id: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(b, W.QueryBody.GetStorm, W.GetStorm.createGetStorm(b, id));
}

/** One shaking's page (wire 1.91). */
export function getQuake(id: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(b, W.QueryBody.GetQuake, W.GetQuake.createGetQuake(b, id));
}

/** A lens over the homes of `settlement` (0: every settlement); lens 1 is water (wire 1.66). */
export function getCoverage(settlement: number, lens: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(b, W.QueryBody.GetCoverage, W.GetCoverage.createGetCoverage(b, BigInt(settlement), lens));
}

export function getWater(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetWater.startGetWater(b);
  return query(b, W.QueryBody.GetWater, W.GetWater.endGetWater(b));
}

/** The observer lays down a deposit of `good` (a content id) at a point, metres (god tool). */
export function placeDeposit(x: number, y: number, good: string, radiusM: number, exposed: boolean): Uint8Array {
  const b = new flatbuffers.Builder(64);
  const id = b.createString(good);
  W.PlaceDeposit.startPlaceDeposit(b);
  W.PlaceDeposit.addAt(b, W.Vec2.createVec2(b, x, y));
  W.PlaceDeposit.addGood(b, id);
  W.PlaceDeposit.addRadiusM(b, radiusM);
  W.PlaceDeposit.addExposed(b, exposed);
  return command(b, W.CommandBody.PlaceDeposit, W.PlaceDeposit.endPlaceDeposit(b));
}

/** The observer takes what is left in deposit `id` out of the ground (god tool, wire 1.117). */
export function removeDeposit(id: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const body = W.RemoveDeposit.createRemoveDeposit(b, BigInt(id));
  return command(b, W.CommandBody.RemoveDeposit, body);
}

/** The rows of facts of one person, household, workshop or settlement (wire 1.124). */
export function getFacts(subject: "person" | "household" | "firm" | "settlement", id: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  const code = {
    person: W.FactSubject.Person,
    household: W.FactSubject.Household,
    firm: W.FactSubject.Firm,
    settlement: W.FactSubject.Settlement,
  }[subject];
  return query(b, W.QueryBody.GetFacts, W.GetFacts.createGetFacts(b, code, BigInt(id)));
}

/** What the world has found, uses and lost (wire 1.124). */
export function getProgress(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetProgress.startGetProgress(b);
  return query(b, W.QueryBody.GetProgress, W.GetProgress.endGetProgress(b));
}

export function getKnowledge(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetKnowledge.startGetKnowledge(b);
  return query(b, W.QueryBody.GetKnowledge, W.GetKnowledge.endGetKnowledge(b));
}

export function getStanding(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetStanding.startGetStanding(b);
  return query(b, W.QueryBody.GetStanding, W.GetStanding.endGetStanding(b));
}

export function getGovernment(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetGovernment.startGetGovernment(b);
  return query(b, W.QueryBody.GetGovernment, W.GetGovernment.endGetGovernment(b));
}

export function getOrder(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetOrder.startGetOrder(b);
  return query(b, W.QueryBody.GetOrder, W.GetOrder.endGetOrder(b));
}

export function getWeather(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetWeather.startGetWeather(b);
  return query(b, W.QueryBody.GetWeather, W.GetWeather.endGetWeather(b));
}

export function getWealth(): Uint8Array {
  const b = new flatbuffers.Builder(16);
  W.GetWealth.startGetWealth(b);
  return query(b, W.QueryBody.GetWealth, W.GetWealth.endGetWealth(b));
}

export function getChronicle(afterSeq: number, limit: number): Uint8Array {
  const b = new flatbuffers.Builder(32);
  return query(
    b,
    W.QueryBody.GetChronicle,
    W.GetChronicle.createGetChronicle(b, BigInt(afterSeq), limit),
  );
}

// ---- Decoders ---------------------------------------------------------------------------------

function bb(payload: Uint8Array): flatbuffers.ByteBuffer {
  return new flatbuffers.ByteBuffer(payload);
}

export function decodeWelcome(payload: Uint8Array): Welcome {
  const w = W.Welcome.getRootAsWelcome(bb(payload));
  const presets: PresetInfo[] = [];
  for (let i = 0; i < w.presetsLength(); i++) {
    const p = w.presets(i);
    if (!p) continue;
    presets.push({
      id: p.id() ?? "",
      name: p.name() ?? "",
      description: p.description() ?? "",
      isDefault: p.isDefault(),
    });
  }
  const activities: ActivityInfo[] = [];
  for (let i = 0; i < w.activitiesLength(); i++) {
    const a = w.activities(i);
    if (!a) continue;
    activities.push({ id: a.id() ?? "", name: a.name() ?? "", doing: a.doing() ?? "" });
  }
  const goods: GoodInfo[] = [];
  for (let i = 0; i < w.goodsLength(); i++) {
    const g = w.goods(i);
    if (!g) continue;
    goods.push({
      id: g.id() ?? "",
      name: g.name() ?? "",
      purpose: g.purpose() ?? "",
      kcalPerKg: g.kcalPerKg(),
      eaten: g.eaten() ?? "",
      toolLifeH: g.toolLifeH(),
    });
  }
  const skills: SkillInfo[] = [];
  for (let i = 0; i < w.skillsLength(); i++) {
    const k = w.skills(i);
    if (k) skills.push({ id: k.id() ?? "", name: k.name() ?? "" });
  }
  const crops: CropInfo[] = [];
  for (let i = 0; i < w.cropsLength(); i++) {
    const c = w.crops(i);
    if (!c) continue;
    crops.push({ id: c.id() ?? "", name: c.name() ?? "", good: c.good(), seedGood: c.seedGood() });
  }
  const regimes: RegimeInfo[] = [];
  for (let i = 0; i < w.regimesLength(); i++) {
    const r = w.regimes(i);
    if (!r) continue;
    regimes.push({
      id: r.id() ?? "",
      name: r.name() ?? "",
      description: r.description() ?? "",
      isDefault: r.isDefault(),
      rules: Array.from({ length: r.rulesLength() }, (_, k) => r.rules(k) ?? ""),
    });
  }
  const techniques: TechniqueInfo[] = [];
  for (let i = 0; i < w.techniquesLength(); i++) {
    const t = w.techniques(i);
    if (!t) continue;
    techniques.push({
      id: t.id() ?? "",
      name: t.name() ?? "",
      can: t.can() ?? "",
      domain: t.domain(),
      requires: t.requires() ?? "",
      learnH: t.learnH(),
      upbringing: t.upbringing(),
    });
  }
  const ideologies: IdeologyInfo[] = [];
  for (let i = 0; i < w.ideologiesLength(); i++) {
    const d = w.ideologies(i);
    if (!d) continue;
    ideologies.push({ id: d.id() ?? "", name: d.name() ?? "", legitimacy: d.legitimacy() ?? "" });
  }
  const diseases: DiseaseInfo[] = [];
  for (let i = 0; i < w.diseasesLength(); i++) {
    const d = w.diseases(i);
    if (!d) continue;
    diseases.push({ id: d.id() ?? "", name: d.name() ?? "", routes: d.routes() ?? "" });
  }
  const starts: StartInfo[] = [];
  for (let i = 0; i < w.startsLength(); i++) {
    const t = w.starts(i);
    if (!t) continue;
    starts.push({
      id: t.id() ?? "",
      name: t.name() ?? "",
      description: t.description() ?? "",
      techniques: Array.from(t.techniquesArray() ?? []),
      adds: Array.from({ length: t.addsLength() }, (_, k) => t.adds(k) ?? ""),
      scenarioMark: t.scenarioMark() ?? "",
      bands: t.bands(),
    });
  }
  const cultures: CultureInfo[] = [];
  for (let i = 0; i < w.culturesLength(); i++) {
    const c = w.cultures(i);
    if (!c) continue;
    cultures.push({
      id: c.id() ?? "",
      name: c.name() ?? "",
      description: c.description() ?? "",
      shifts: Array.from({ length: c.shiftsLength() }, (_, k) => c.shifts(k) ?? ""),
    });
  }
  const finding: FindingYears[] = [];
  for (let i = 0; i < w.findingLength(); i++) {
    const f = w.finding(i);
    if (f) finding.push({ people: f.people(), years: f.years() });
  }
  const reasons: Record<number, string> = {};
  for (let i = 0; i < w.reasonsLength(); i++) {
    const r = w.reasons(i);
    if (r) reasons[r.code()] = r.label() ?? "";
  }
  return {
    host: w.host() ?? "",
    version: w.version() ?? "",
    presets,
    mapSizes: Array.from(w.mapSizesArray() ?? []),
    cellSizeM: w.cellSizeM(),
    contentFingerprint: w.contentFingerprint() ?? "",
    defaultMapSize: w.defaultMapSize(),
    speed1x: w.speed1x(),
    speedMultipliers: Array.from(w.speedMultipliersArray() ?? []),
    acceleratedMultipliers: Array.from(w.acceleratedMultipliersArray() ?? []),
    activities,
    reasons,
    bandSizeMin: w.bandSizeMin(),
    bandSizeMax: w.bandSizeMax(),
    bandSizeDefault: w.bandSizeDefault(),
    goods,
    crops,
    skills,
    regimes,
    techniques,
    ideologies,
    diseases,
    starts,
    cultures,
    finding,
  };
}

const sexOf = (s: W.Sex): Sex => (s === W.Sex.Male ? "male" : "female");

function worldInfo(w: W.WorldInfo): WorldInfo {
  return {
    worldId: w.worldId() ?? "",
    name: w.name() ?? "",
    seed: w.seed(),
    presetId: w.presetId() ?? "",
    width: w.width(),
    height: w.height(),
    cellSizeM: w.cellSizeM(),
    seaLevelM: w.seaLevelM(),
    minElevationM: w.minElevationM(),
    maxElevationM: w.maxElevationM(),
    generatorVersion: w.generatorVersion(),
    lakes: w.lakes(),
    reaches: w.reaches(),
    riverLengthKm: w.riverLengthKm(),
    maxDischargeM3s: w.maxDischargeM3s(),
    gentleLandFraction: w.gentleLandFraction(),
    landFraction: w.landFraction(),
    oceanFraction: w.oceanFraction(),
    generation: Number(w.generation()),
    contentChanged: w.contentChanged(),
    createdUnixMs: Number(w.createdUnixMs()),
    regimeId: w.regimeId() ?? "",
    regimeName: w.regimeName() ?? "",
    startId: w.startId() ?? "",
    startName: w.startName() ?? "",
    findingPace: w.findingPace(),
    scenarioMark: w.scenarioMark() ?? "",
  };
}

export function decodeSnapshot(payload: Uint8Array): Snapshot {
  const s = W.Snapshot.getRootAsSnapshot(bb(payload));
  const world = s.world();
  const clock = s.clock();
  const pace = s.pace();
  const task = s.task();
  const recovery = s.recovery();
  return {
    world: world ? worldInfo(world) : null,
    clock: clock
      ? {
          minute: Number(clock.minute()),
          year: Number(clock.year()),
          month: clock.month(),
          day: clock.day(),
          hour: clock.hour(),
          minuteOfHour: clock.minuteOfHour(),
          season: clock.season() ?? "",
          paused: clock.paused(),
          speed: clock.speed(),
          mode: clock.mode() === W.ClockMode.Accelerated ? "accelerated" : "detailed",
          weather: dayWeather(clock.weather()),
          resolutionByFocus: clock.resolutionByFocus(),
          litHomes: clock.litHomes(),
          firstLampMinute:
            Number(clock.firstLampMinute()) >= 0 ? Number(clock.firstLampMinute()) : null,
        }
      : null,
    pace: pace
      ? {
          achievedSpeed: pace.achievedSpeed() > 0 ? pace.achievedSpeed() : null,
          owedSeconds: pace.owedSeconds(),
          words: pace.words() ?? "",
        }
      : null,
    task: task
      ? {
          name: task.name() ?? "",
          stage: task.stage() ?? "",
          fraction: task.fraction(),
          cancellable: task.cancellable(),
        }
      : null,
    recovery: recovery
      ? {
          reason: recovery.reason() ?? "",
          saveFile: recovery.saveFile() ?? "",
          saveLabel: recovery.saveLabel() ?? "",
          simMinute: Number(recovery.simMinute()),
          worldName: recovery.worldName() ?? "",
        }
      : null,
    lastError: s.lastError() || null,
    lastAutosaveUnixMs: Number(s.lastAutosaveUnixMs()),
    people: personBriefs(s),
    // Not told by a host before wire 1.127, which lists everybody.
    living: s.living() || s.peopleLength(),
    peopleSampled: s.peopleSampled(),
    settlements: settlementBriefs(s),
    chronicleHead: Number(s.chronicleHead()),
    fieldsRev: Number(s.fieldsRev()),
    buildingsRev: Number(s.buildingsRev()),
    pathsRev: Number(s.pathsRev()),
    marketsRev: Number(s.marketsRev()),
    firmsRev: Number(s.firmsRev()),
    wealthRev: Number(s.wealthRev()),
    knowledgeRev: Number(s.knowledgeRev()),
    depositsRev: Number(s.depositsRev()),
    earthworksRev: Number(s.earthworksRev()),
    weatherRev: Number(s.weatherRev()),
    crossingsRev: Number(s.crossingsRev()),
    waysRev: Number(s.waysRev()),
    vehiclesRev: Number(s.vehiclesRev()),
    plansRev: Number(s.plansRev()),
    landRev: Number(s.landRev()),
    waterRev: Number(s.waterRev()),
    incidentsRev: Number(s.incidentsRev()),
    bands: bandBriefs(s),
  };
}

function bandBriefs(s: W.Snapshot): BandBrief[] {
  const out: BandBrief[] = [];
  for (let i = 0; i < s.bandsLength(); i++) {
    const b = s.bands(i);
    if (!b) continue;
    const target = b.target();
    const members: number[] = [];
    for (let k = 0; k < b.membersLength(); k++) members.push(Number(b.members(k)));
    out.push({
      id: b.id(),
      from: Number(b.from()),
      out: b.stage() !== 0,
      members,
      x: target?.x() ?? 0,
      y: target?.y() ?? 0,
      words: b.words() ?? "",
    });
  }
  return out;
}

function deposits(w: W.Deposits): DepositsInfo {
  const list: DepositInfo[] = [];
  for (let i = 0; i < w.depositsLength(); i++) {
    const d = w.deposits(i);
    if (!d) continue;
    list.push({
      id: Number(d.id()),
      good: d.good(),
      x: d.x(),
      y: d.y(),
      radiusM: d.radiusM(),
      exposed: d.exposed(),
      coverM: d.coverM(),
      thicknessM: d.thicknessM(),
      quality: d.quality(),
      leftKg: d.leftKg(),
      takenKg: d.takenKg(),
      removedKg: d.removedKg(),
      knownBy: Array.from({ length: d.knownByLength() }, (_, j) => Number(d.knownBy(j) ?? 0n)),
      finds: Array.from({ length: d.findsLength() }, (_, j) => d.finds(j) ?? ""),
    });
  }
  return { rev: Number(w.rev()), deposits: list };
}

function crossings(w: W.Crossings): CrossingsInfo {
  const list: CrossingInfo[] = [];
  for (let i = 0; i < w.crossingsLength(); i++) {
    const c = w.crossings(i);
    if (!c) continue;
    list.push({
      id: Number(c.id()),
      system: c.system() ?? "",
      ax: c.ax(),
      ay: c.ay(),
      bx: c.bx(),
      by: c.by(),
      spanM: c.spanM(),
      members: c.members(),
      diameterCm: c.diameterCm(),
      state: c.state(),
      labourH: c.labourH(),
      workH: c.workH(),
      quality: c.quality(),
      loss: c.loss(),
      margin: c.margin(),
      ownerKind: c.ownerKind(),
      owner: Number(c.owner()),
      words: c.words() ?? "",
      lengthM: c.lengthM(),
    });
  }
  return { rev: Number(w.rev()), crossings: list };
}

function ways(w: W.Ways): WaysInfo {
  const list: WayInfo[] = [];
  for (let i = 0; i < w.waysLength(); i++) {
    const v = w.ways(i);
    if (!v) continue;
    const segments: WaySegmentInfo[] = [];
    for (let j = 0; j < v.segmentsLength(); j++) {
      const s = v.segments(j);
      if (!s) continue;
      const points: [number, number][] = [];
      for (let k = 0; k + 1 < s.pointsLength(); k += 2) points.push([s.points(k) ?? 0, s.points(k + 1) ?? 0]);
      segments.push({
        points,
        corridorM: s.corridorM(),
        builtM: s.builtM(),
        usableM: s.usableM(),
        surface: s.surface() ?? "",
        condition: s.condition(),
        grade: s.grade(),
        keeper: s.keeper() ?? "",
      });
    }
    list.push({
      id: Number(v.id()),
      rank: v.rank(),
      rankName: v.rankName() ?? "",
      modes: v.modes(),
      tripsADay: v.tripsADay(),
      segments,
      words: v.words() ?? "",
      gaugeM: v.gaugeM(),
      ruling: v.ruling(),
      laid: v.laid(),
      stations: v.stations(),
      runsADay: v.runsADay(),
      fareKg: v.fareKg(),
      riders: v.riders(),
      freightKgDay: v.freightKgDay(),
    });
  }
  const mains: GasMainInfo[] = [];
  for (let i = 0; i < w.mainsLength(); i++) {
    const m = w.mains(i);
    if (!m) continue;
    const points: [number, number][] = [];
    for (let k = 0; k + 1 < m.pointsLength(); k += 2) points.push([m.points(k) ?? 0, m.points(k + 1) ?? 0]);
    mains.push({
      id: Number(m.id()),
      works: Number(m.works()),
      points,
      lengthM: m.lengthM(),
      laid: m.laid(),
      capacityKgH: m.capacityKgH(),
      broken: m.broken(),
      homes: m.homes(),
      lit: m.lit(),
      words: m.words() ?? "",
    });
  }
  const lamps: StreetLampInfo[] = [];
  for (let i = 0; i < w.lampsLength(); i++) {
    const l = w.lamps(i);
    if (!l) continue;
    lamps.push({ x: l.x(), y: l.y(), lit: l.lit(), words: l.words() ?? "" });
  }
  const currents: CurrentLineInfo[] = [];
  for (let i = 0; i < w.currentsLength(); i++) {
    const c = w.currents(i);
    if (!c) continue;
    const points: [number, number][] = [];
    for (let k = 0; k + 1 < c.pointsLength(); k += 2) points.push([c.points(k) ?? 0, c.points(k + 1) ?? 0]);
    currents.push({
      id: Number(c.id()),
      station: Number(c.station()),
      points,
      lengthM: c.lengthM(),
      laid: c.laid(),
      ratingKw: c.ratingKw(),
      broken: c.broken(),
      homes: c.homes(),
      lit: c.lit(),
      words: c.words() ?? "",
      telegraph: c.telegraph(),
    });
  }
  return { rev: Number(w.rev()), ways: list, mains, lamps, currents };
}

function vehicles(w: W.Vehicles): VehiclesInfo {
  const list: VehicleInfo[] = [];
  for (let i = 0; i < w.vehiclesLength(); i++) {
    const v = w.vehicles(i);
    if (!v) continue;
    list.push({
      id: Number(v.id()),
      mode: v.mode(),
      name: v.name() ?? "",
      owner: Number(v.owner()),
      ownerName: v.ownerName() ?? "",
      x: v.x(),
      y: v.y(),
      made: v.made(),
      wear: v.wear(),
      outWith: Number(v.outWith()),
      loadKg: v.loadKg(),
      words: v.words() ?? "",
      run: v.run(),
      powered: v.powered(),
    });
  }
  return { rev: Number(w.rev()), vehicles: list };
}

function planRects(n: number, at: (i: number) => W.PlanRect | null): PlanRect[] {
  const out: PlanRect[] = [];
  for (let i = 0; i < n; i++) {
    const r = at(i);
    if (r) out.push({ x: r.x(), y: r.y(), w: r.w(), h: r.h() });
  }
  return out;
}

function land(w: W.Land): LandInfo {
  const plots: LandPlot[] = [];
  for (let i = 0; i < w.plotsLength(); i++) {
    const p = w.plots(i);
    const r = p?.rect();
    if (!p || !r) continue;
    plots.push({
      rect: { x: r.x(), y: r.y(), w: r.w(), h: r.h() },
      paidKcal: p.paidKcal(),
      reckonedH: p.reckonedH(),
      weighed: p.weighed(),
    });
  }
  return { rev: Number(w.rev()), plots };
}

function plans(w: W.Plans): PlansInfo {
  const list: PlanInfo[] = [];
  for (let i = 0; i < w.plansLength(); i++) {
    const p = w.plans(i);
    if (!p) continue;
    list.push({
      law: Number(p.law()),
      version: p.version(),
      inForce: p.inForce(),
      streets: planRects(p.streetsLength(), (k) => p.streets(k)),
      sites: planRects(p.sitesLength(), (k) => p.sites(k)),
      parcels: planRects(p.parcelsLength(), (k) => p.parcels(k)),
      built: planRects(p.builtLength(), (k) => p.built(k)),
      occupied: planRects(p.occupiedLength(), (k) => p.occupied(k)),
      words: p.words() ?? "",
    });
  }
  return { rev: Number(w.rev()), plans: list };
}

function coverageSource(v: W.CoverageSource): CoverageSource {
  const at = v.at();
  const minutes = v.minutes();
  return {
    name: v.name() ?? "",
    x: at?.x() ?? 0,
    y: at?.y() ?? 0,
    kind: v.kind(),
    minutes: minutes < 0 ? null : minutes,
    days: v.days(),
  };
}

function coverage(c: W.Coverage): CoverageInfo {
  const homes: CoverageHome[] = [];
  for (let i = 0; i < c.homesLength(); i++) {
    const h = c.homes(i);
    if (!h) continue;
    const at = h.at();
    const nearest = h.nearest();
    const byRight = h.byRight();
    const drew: CoverageSource[] = [];
    for (let j = 0; j < h.drewLength(); j++) {
      const d = h.drew(j);
      if (d) drew.push(coverageSource(d));
    }
    const words: string[] = [];
    for (let j = 0; j < h.wordsLength(); j++) words.push(h.words(j));
    homes.push({
      household: Number(h.household()),
      name: h.name() ?? "",
      x: at?.x() ?? 0,
      y: at?.y() ?? 0,
      settlement: Number(h.settlement()),
      nearest: nearest ? coverageSource(nearest) : null,
      byRight: byRight ? coverageSource(byRight) : null,
      drew,
      words,
      fireHelp: (() => {
        const f = h.fireHelp();
        return f ? {
          adultsNow: f.adultsNow(), nearestWalkMin: f.nearestWalkMin() < 0 ? null : f.nearestWalkMin(),
          unknownRoutes: f.unknownRoutes(), waterAvailable: f.waterAvailable(),
          fireEpisodes: f.fireEpisodes(), helpedEpisodes: f.helpedEpisodes(), helpers: f.helpers(),
          waterL: f.waterL(), firstWorkMin: f.firstWorkMin() < 0 ? null : f.firstWorkMin(),
          observerEpisodes: f.observerEpisodes(),
        } : undefined;
      })(),
    });
  }
  const summary: string[] = [];
  for (let i = 0; i < c.summaryLength(); i++) summary.push(c.summary(i));
  const places: CoveragePlace[] = [];
  for (let i = 0; i < c.placesLength(); i++) {
    const p = c.places(i);
    if (!p) continue;
    const at = p.at();
    const hourPassages: number[] = [];
    for (let j = 0; j < p.hourPassagesLength(); j++) hourPassages.push(p.hourPassages(j) ?? 0);
    const hourWaitS: number[] = [];
    for (let j = 0; j < p.hourWaitSLength(); j++) hourWaitS.push(p.hourWaitS(j) ?? 0);
    const words: string[] = [];
    for (let j = 0; j < p.wordsLength(); j++) words.push(p.words(j));
    places.push({
      name: p.name() ?? "",
      x: at?.x() ?? 0,
      y: at?.y() ?? 0,
      settlement: Number(p.settlement()),
      passages: p.passages(),
      waitedMin: p.waitedMin(),
      heldShort: p.heldShort(),
      longestMin: p.longestMin(),
      hourPassages,
      hourWaitS,
      words,
    });
  }
  const periods: string[] = [];
  for (let i = 0; i < c.periodsLength(); i++) periods.push(c.periods(i));
  return {
    lens: c.lens(),
    title: c.title() ?? "",
    scope: c.scope() ?? "",
    periods,
    denominator: c.denominator() ?? "",
    homes,
    limitMin: c.limitMin(),
    days: c.days(),
    summary,
    places,
  };
}

function water(w: W.Water): WaterInfo {
  const wells: WellInfo[] = [];
  for (let i = 0; i < w.wellsLength(); i++) {
    const v = w.wells(i);
    if (!v) continue;
    wells.push({
      id: Number(v.id()),
      system: v.system() ?? "",
      x: v.x(),
      y: v.y(),
      radiusM: v.radiusM(),
      state: v.state(),
      depthM: v.depthM(),
      targetM: v.targetM(),
      waterM: v.waterM(),
      belowM: v.belowM(),
      quality: v.quality(),
      loss: v.loss(),
      household: Number(v.household()),
      words: v.words() ?? "",
      fouled: v.fouled() ?? "",
    });
  }
  const springs: SpringInfo[] = [];
  for (let i = 0; i < w.springsLength(); i++) {
    const v = w.springs(i);
    if (v) springs.push({ x: v.x(), y: v.y(), flowM3Day: v.flowM3Day(), drawnL: v.drawnL() });
  }
  const banks: BankDrawInfo[] = [];
  for (let i = 0; i < w.banksLength(); i++) {
    const v = w.banks(i);
    if (v) banks.push({ x: v.x(), y: v.y(), trips: v.trips() });
  }
  const flooded: FloodCellInfo[] = [];
  for (let i = 0; i < w.floodedLength(); i++) {
    const v = w.flooded(i);
    if (v) flooded.push({ cell: v.cell(), depthM: v.depthM() });
  }
  const mills: MillInfo[] = [];
  for (let i = 0; i < w.millsLength(); i++) {
    const v = w.mills(i);
    if (!v) continue;
    mills.push({
      id: Number(v.id()),
      x: v.x(),
      y: v.y(),
      headM: v.headM(),
      kw: v.kw(),
      ratedKw: v.ratedKw(),
      dug: v.dug(),
      household: Number(v.household()),
      words: v.words() ?? "",
    });
  }
  const tips: TipInfo[] = [];
  for (let i = 0; i < w.tipsLength(); i++) {
    const v = w.tips(i);
    if (!v) continue;
    tips.push({
      id: Number(v.id()),
      x: v.x(),
      y: v.y(),
      wM: v.wM(),
      hM: v.hM(),
      covered: v.covered(),
      tippedKg: v.tippedKg(),
      openKg: v.openKg(),
      words: v.words() ?? "",
      filledM3: v.filledM3(),
      capacityM3: v.capacityM3(),
    });
  }
  return { rev: Number(w.rev()), wells, springs, flow: w.flow(), banks, flooded, mills, tips };
}

function earthworks(w: W.Earthworks): EarthworksInfo {
  const works: EarthworkInfo[] = [];
  for (let i = 0; i < w.worksLength(); i++) {
    const e = w.works(i);
    if (!e) continue;
    works.push({
      id: Number(e.id()),
      kind: e.kind(),
      x: e.x(),
      y: e.y(),
      w: e.w(),
      h: e.h(),
      levelM: e.levelM(),
      sideRun: e.sideRun(),
      cutM3: e.cutM3(),
      done: e.done(),
      household: Number(e.household()),
      plot: Number(e.plot()),
      building: Number(e.building()),
      words: e.words() ?? "",
      deposit: Number(e.deposit()),
      bank: e.bankA() && e.bankB() ? {
        ax: e.bankA()!.x(), ay: e.bankA()!.y(), bx: e.bankB()!.x(), by: e.bankB()!.y(),
        heightM: e.bankHeightM(), breached: e.bankBreached(),
      } : undefined,
      ditch: e.ditchA() && e.ditchB() ? {
        ax: e.ditchA()!.x(), ay: e.ditchA()!.y(), bx: e.ditchB()!.x(), by: e.ditchB()!.y(),
        open: e.ditchOpen(),
      } : undefined,
      sector: e.sectorA() && e.sectorB() ? {
        ax: e.sectorA()!.x(), ay: e.sectorA()!.y(), bx: e.sectorB()!.x(), by: e.sectorB()!.y(),
        index: e.sectorIndex(), state: e.sectorState(), gate: e.sectorGate(),
      } : undefined,
    });
  }
  const tiles: { index: number; rev: number }[] = [];
  const t = new W.GroundTileRev();
  for (let i = 0; i < w.tilesLength(); i++) {
    const tile = w.tiles(i, t);
    if (tile) tiles.push({ index: tile.index(), rev: tile.rev() });
  }
  return { rev: Number(w.rev()), works, tileCells: w.tileCells(), tilesX: w.tilesX(), tiles };
}

function peopleInView(a: W.PeopleInView): PeopleInView {
  const homes: PeopleInView["homes"] = [];
  for (let i = 0; i < a.homesLength(); i++) {
    const h = a.homes(i);
    if (!h) continue;
    homes.push({ household: Number(h.household()), living: h.living(), eldest: Number(h.eldest()) });
  }
  return {
    people: personBriefs(a),
    inView: a.inView(),
    shown: a.shown(),
    living: a.living(),
    minute: Number(a.minute()),
    epoch: a.epoch(),
    worldId: a.worldId() ?? "",
    homes,
  };
}

function personBriefs(s: Pick<W.Snapshot, "people" | "peopleLength">): PersonBrief[] {
  const out: PersonBrief[] = [];
  const brief = new W.PersonBrief();
  const v = new W.Vec2();
  for (let i = 0; i < s.peopleLength(); i++) {
    const p = s.people(i, brief);
    if (!p) continue;
    const pos = p.pos(v);
    out.push({
      id: Number(p.id()),
      x: pos?.x() ?? 0,
      y: pos?.y() ?? 0,
      activity: p.activity(),
      trip: Number(p.trip()),
      tripRev: p.tripRev(),
      sex: sexOf(p.sex()),
      ageYears: p.ageYears(),
      household: Number(p.household()),
      asleep: p.asleep(),
      blockUntilMinute: Number(p.blockUntilMinute()),
    });
  }
  return out;
}

function settlementBriefs(s: W.Snapshot): SettlementBrief[] {
  const out: SettlementBrief[] = [];
  for (let i = 0; i < s.settlementsLength(); i++) {
    const t = s.settlements(i);
    if (!t) continue;
    const hearth = t.hearth();
    out.push({
      id: Number(t.id()),
      name: t.name() ?? "",
      x: hearth?.x() ?? 0,
      y: hearth?.y() ?? 0,
      foundedMinute: Number(t.foundedMinute()),
      population: t.population(),
      foodDays: t.foodDays(),
      foodShort: t.foodShort(),
      harvestKg: t.harvestKg(),
      founding: t.founding() ?? "",
      year: t.year() ?? "",
      abandonedMinute: Number(t.abandonedMinute()),
      contacts: t.contacts() ?? "",
      coalitions: Array.from({ length: t.coalitionsLength() }, (_, k) => t.coalitions(k) ?? ""),
      style: t.style() ?? "",
      householdResolved: t.householdResolved(),
      foundingCulture: t.foundingCulture() ?? "",
      foundingCultureName: t.foundingCultureName() ?? "",
    });
  }
  return out;
}

const EVENT_KINDS: Record<number, EventKind> = {
  [W.EventKind.Info]: "info",
  [W.EventKind.WorldCreated]: "world-created",
  [W.EventKind.Saved]: "saved",
  [W.EventKind.Loaded]: "loaded",
  [W.EventKind.Autosaved]: "autosaved",
  [W.EventKind.Warning]: "warning",
  [W.EventKind.Failure]: "failure",
};

/** The viewers an events frame carries (wire 1.110), or null when it carries none. */
export function decodeEventsViewers(payload: Uint8Array): Viewers | null {
  const v = W.Events.getRootAsEvents(bb(payload)).viewers();
  return v ? viewersInfo(v) : null;
}

export function decodeEvents(payload: Uint8Array): EventItem[] {
  const e = W.Events.getRootAsEvents(bb(payload));
  const out: EventItem[] = [];
  for (let i = 0; i < e.eventsLength(); i++) {
    const item = e.events(i);
    if (!item) continue;
    out.push({
      id: Number(item.id()),
      simMinute: Number(item.simMinute()),
      unixMs: Number(item.unixMs()),
      kind: EVENT_KINDS[item.kind()] ?? "info",
      text: item.text() ?? "",
    });
  }
  return out;
}

const ERROR_CODES: Record<number, ErrorCode> = {
  [W.ErrorCode.Unknown]: "unknown",
  [W.ErrorCode.BadRequest]: "bad-request",
  [W.ErrorCode.Busy]: "busy",
  [W.ErrorCode.NoWorld]: "no-world",
  [W.ErrorCode.NotFound]: "not-found",
  [W.ErrorCode.Incompatible]: "incompatible",
  [W.ErrorCode.Internal]: "internal",
  [W.ErrorCode.NotDriver]: "not-driver",
};

export function decodeError(payload: Uint8Array): ErrorInfo {
  const e = W.ErrorInfo.getRootAsErrorInfo(bb(payload));
  return { code: ERROR_CODES[e.code()] ?? "unknown", message: e.message() ?? "" };
}

function viewerRole(role: W.ViewerRole): ViewerRole {
  return role === W.ViewerRole.Driver ? "driver" : "spectator";
}

function viewersInfo(v: W.Viewers): Viewers {
  const viewers: ViewerInfo[] = [];
  for (let i = 0; i < v.viewersLength(); i++) {
    const c = v.viewers(i);
    if (!c) continue;
    viewers.push({ id: Number(c.id()), name: c.name() ?? "", local: c.local(), role: viewerRole(c.role()) });
  }
  return { you: Number(v.you()), role: viewerRole(v.role()), driver: Number(v.driver()), viewers };
}

function rasterTile(t: W.RasterTile): RasterTile {
  return {
    layer: t.layer() as number as RasterLayer,
    level: t.level(),
    x0: t.x0(),
    y0: t.y0(),
    width: t.width(),
    height: t.height(),
    format: t.format() as number as RasterFormat,
    scale: t.scale(),
    offset: t.offset(),
    data: (t.dataArray() ?? new Uint8Array()).slice(),
    fullWidth: t.fullWidth(),
    fullHeight: t.fullHeight(),
  };
}

function hydrography(h: W.Hydrography): Hydrography {
  const reaches: Reach[] = [];
  for (let i = 0; i < h.reachesLength(); i++) {
    const r = h.reaches(i);
    if (!r) continue;
    const n = r.pointsLength();
    const points = new Float32Array(n * 2);
    const v = new W.Vec2();
    for (let k = 0; k < n; k++) {
      const p = r.points(k, v);
      if (!p) continue;
      points[2 * k] = p.x();
      points[2 * k + 1] = p.y();
    }
    reaches.push({
      id: r.id(),
      order: r.order(),
      dischargeM3s: r.dischargeM3s(),
      widthM: r.widthM(),
      downstream: r.downstream(),
      points,
    });
  }
  const lakes: LakeInfo[] = [];
  for (let i = 0; i < h.lakesLength(); i++) {
    const l = h.lakes(i);
    if (!l) continue;
    const c = l.centroid();
    lakes.push({
      id: l.id(),
      levelM: l.levelM(),
      areaM2: l.areaM2(),
      closed: l.closed(),
      centroidX: c?.x() ?? 0,
      centroidY: c?.y() ?? 0,
    });
  }
  return { reaches, lakes };
}

function saveEntries(list: W.SaveList): SaveEntry[] {
  const out: SaveEntry[] = [];
  for (let i = 0; i < list.savesLength(); i++) {
    const s = list.saves(i);
    if (!s) continue;
    out.push({
      file: s.file() ?? "",
      worldName: s.worldName() ?? "",
      worldId: s.worldId() ?? "",
      label: s.label() ?? "",
      kind: s.kind() ?? "",
      generation: Number(s.generation()),
      createdUnixMs: Number(s.createdUnixMs()),
      simMinute: Number(s.simMinute()),
      sizeBytes: Number(s.sizeBytes()),
      compatible: s.compatible(),
      contentChanged: s.contentChanged(),
      note: s.note() ?? "",
      branch: s.branch(),
      parentFolder: s.parentFolder() ?? "",
      fromGeneration: Number(s.fromGeneration()),
      fromSimMinute: Number(s.fromSimMinute()),
      scenarioMark: s.scenarioMark() ?? "",
    });
  }
  return out;
}

function points(n: number, at: (k: number, v: W.Vec2) => W.Vec2 | null): Float32Array {
  const out = new Float32Array(n * 2);
  const v = new W.Vec2();
  for (let k = 0; k < n; k++) {
    const p = at(k, v);
    if (!p) continue;
    out[2 * k] = p.x();
    out[2 * k + 1] = p.y();
  }
  return out;
}

function trips(t: W.Trips): TripInfo[] {
  const out: TripInfo[] = [];
  for (let i = 0; i < t.tripsLength(); i++) {
    const trip = t.trips(i);
    if (!trip) continue;
    out.push({
      id: Number(trip.id()),
      rev: trip.rev(),
      person: Number(trip.person()),
      departMinute: Number(trip.departMinute()),
      points: points(trip.pointsLength(), (k, v) => trip.points(k, v)),
      minutes: (trip.minutesArray() ?? new Float32Array()).slice(),
    });
  }
  return out;
}

const SPAN_KINDS: Record<number, Span["kind"]> = {
  [W.SpanKind.Text]: "text",
  [W.SpanKind.Person]: "person",
  [W.SpanKind.Settlement]: "settlement",
  [W.SpanKind.Firm]: "firm",
};

function chronicle(c: W.Chronicle): { entries: ChronicleEntry[]; head: number } {
  const entries: ChronicleEntry[] = [];
  for (let i = 0; i < c.entriesLength(); i++) {
    const e = c.entries(i);
    if (!e) continue;
    const spans: Span[] = [];
    for (let k = 0; k < e.spansLength(); k++) {
      const s = e.spans(k);
      if (!s) continue;
      spans.push({ kind: SPAN_KINDS[s.kind()] ?? "text", text: s.text() ?? "", id: Number(s.id()) });
    }
    const at = e.at();
    entries.push({
      seq: Number(e.seq()),
      minute: Number(e.minute()),
      spans,
      link: e.incidentKind() !== 0 ? { kind: e.incidentKind(), id: e.incident() } : null,
      at: at ? [at.x(), at.y()] : null,
      topic: e.topic() ?? "",
    });
  }
  return { entries, head: Number(c.head()) };
}

const FIELD_STAGES: Record<number, FieldStage> = {
  [W.FieldStage.Fallow]: "fallow",
  [W.FieldStage.Prepared]: "prepared",
  [W.FieldStage.Sown]: "sown",
  [W.FieldStage.Reaped]: "reaped",
};

function fields(f: W.Fields): { rev: number; fields: FieldInfo[] } {
  const out: FieldInfo[] = [];
  const info = new W.FieldInfo();
  const v = new W.Vec2();
  for (let i = 0; i < f.fieldsLength(); i++) {
    const x = f.fields(i, info);
    if (!x) continue;
    const min = x.min(v);
    const [mx, my] = [min?.x() ?? 0, min?.y() ?? 0];
    const size = x.size(v);
    out.push({
      id: Number(x.id()),
      household: Number(x.household()),
      settlement: Number(x.settlement()),
      x: mx,
      y: my,
      w: size?.x() ?? 0,
      h: size?.y() ?? 0,
      crop: x.crop(),
      stage: FIELD_STAGES[x.stage()] ?? "fallow",
      stageSinceMinute: Number(x.stageSinceMinute()),
      progress: x.progress(),
      newGround: x.newGround(),
      woodland: x.woodland(),
      ripe: x.ripe(),
      expectedKg: x.expectedKg(),
      sheavesKg: x.sheavesKg(),
      harvests: x.harvests(),
      status: x.status() ?? "",
      holder: Number(x.holder()),
      holderSettlement: Number(x.holderSettlement()),
      leaseUntilMinute: Number(x.leaseUntilMinute()),
      leaseShare: x.leaseShare(),
      waterHad: x.waterHad(),
      soilWater: x.soilWater(),
      hireTask: x.hireTask(),
      hireHours: x.hireHours(),
      hireKgPerHour: x.hireKgPerHour(),
      hireGood: x.hireGood(),
      homeKg: x.homeKg(),
    });
  }
  return { rev: Number(f.rev()), fields: out };
}

function dayWeather(w: W.DayWeather | null): DayWeather | null {
  if (!w) return null;
  return {
    precipMm: w.precipMm(),
    meanC: w.meanC(),
    minC: w.minC(),
    maxC: w.maxC(),
    snowMm: w.snowMm(),
    soil: w.soil(),
    words: w.words() ?? "",
    snowLineM: w.snowLineM(),
    windMs: w.windMs(),
    windFromDeg: w.windFromDeg(),
    gustMs: w.gustMs(),
    fuelMoisture: w.fuelMoisture(),
    fuelUsual: w.fuelUsual(),
    windWords: w.windWords() ?? "",
    fuelExtinction: w.fuelExtinction(),
    fuelTooDamp: w.fuelTooDamp(),
  };
}

function strings(n: number, at: (i: number) => string | null): string[] {
  return Array.from({ length: n }, (_, i) => at(i) ?? "");
}

function incidentRow(r: W.IncidentRow): IncidentRow {
  const at = r.at();
  return {
    kind: r.kind(),
    id: r.id(),
    minute: Number(r.minute()),
    settlement: Number(r.settlement()),
    at: [at?.x() ?? 0, at?.y() ?? 0],
    who: Number(r.who()),
    whoName: r.whoName() ?? "",
    happened: r.happened() ?? "",
    known: r.known() ?? "",
    polity: r.polity() ?? "",
    observer: r.observer(),
    outbreak: r.outbreak(),
    open: r.open(),
    conflagration: r.conflagration(),
    flood: r.flood(),
    storm: r.storm(),
    quake: r.quake(),
  };
}

function floodRow(f: W.FloodRow): FloodRow {
  return {
    id: f.id(),
    reach: f.reach(),
    settlement: Number(f.settlement()),
    began: Number(f.began()),
    ended: Number(f.ended()),
    peakDischargeM3s: f.peakDischargeM3s(),
    peakDepthM: f.peakDepthM(),
    buildingsFlooded: f.buildingsFlooded(),
    fieldsSubmerged: f.fieldsSubmerged(),
    spoiledKg: f.spoiledKg(),
    observer: f.observer(),
    words: f.words() ?? "",
  };
}

function stormRow(s: W.StormRow): StormRow {
  return {
    id: s.id(),
    settlement: Number(s.settlement()),
    began: Number(s.began()),
    ended: Number(s.ended()),
    peakWindSpeedMs: s.peakWindSpeedMs(),
    buildingsDamaged: s.buildingsDamaged(),
    observer: s.observer(),
    words: s.words() ?? "",
  };
}

function quakeRow(q: W.QuakeRow): QuakeRow {
  return {
    id: q.id(),
    settlement: Number(q.settlement()),
    at: Number(q.at()),
    strength: q.strength(),
    reached: q.reached(),
    fell: q.fell(),
    cracked: q.cracked(),
    deaths: q.deaths(),
    observer: q.observer(),
    words: q.words() ?? "",
  };
}

function conflagrationRow(c: W.ConflagrationRow): ConflagrationRow {
  return {
    id: c.id(),
    settlement: Number(c.settlement()),
    began: Number(c.began()),
    ended: Number(c.ended()),
    burned: c.burned(),
    died: c.died(),
    goodsKg: c.goodsKg(),
    observer: c.observer(),
    words: c.words() ?? "",
  };
}

function outbreakRow(o: W.OutbreakRow): OutbreakRow {
  return {
    id: o.id(),
    disease: o.disease() ?? "",
    settlement: Number(o.settlement()),
    began: Number(o.began()),
    ended: Number(o.ended()),
    took: o.took(),
    ill: o.ill(),
    died: o.died(),
    observer: o.observer(),
    words: o.words() ?? "",
  };
}

const LINK_RELATIONS: LinkRelation[] = ["caused_by", "part_of", "responded_to"];
const LINK_TARGETS: LinkTarget[] = [
  "influence",
  "person",
  "household",
  "source",
  "outbreak",
  "taking",
  "illness",
  "fire",
  "conflagration",
  "building",
  "flood",
  "storm",
  "quake",
];

function incidentLink(l: W.IncidentLink): IncidentLink {
  return {
    relation: LINK_RELATIONS[l.relation()] ?? "caused_by",
    target: LINK_TARGETS[l.target()] ?? "influence",
    id: Number(l.id()),
    words: l.words() ?? "",
  };
}

const STEP_STATES: IncidentStep["state"][] = ["reached", "not reached", "not recorded"];

function incidentsInfo(f: W.Incidents): IncidentsInfo {
  const rows: IncidentRow[] = [];
  for (let i = 0; i < f.rowsLength(); i++) {
    const r = f.rows(i);
    if (r) rows.push(incidentRow(r));
  }
  const totals: IncidentTotal[] = [];
  for (let i = 0; i < f.totalsLength(); i++) {
    const t = f.totals(i);
    if (t) totals.push({ kind: t.kind(), all: t.all(), known: t.known(), polity: t.polity(), observer: t.observer() });
  }
  const outbreaks: OutbreakRow[] = [];
  for (let i = 0; i < f.outbreaksLength(); i++) {
    const o = f.outbreaks(i);
    if (o) outbreaks.push(outbreakRow(o));
  }
  const conflagrations: ConflagrationRow[] = [];
  for (let i = 0; i < f.conflagrationsLength(); i++) {
    const c = f.conflagrations(i);
    if (c) conflagrations.push(conflagrationRow(c));
  }
  const floods: FloodRow[] = [];
  for (let i = 0; i < f.floodsLength(); i++) {
    const x = f.floods(i);
    if (x) floods.push(floodRow(x));
  }
  const storms: StormRow[] = [];
  for (let i = 0; i < f.stormsLength(); i++) {
    const x = f.storms(i);
    if (x) storms.push(stormRow(x));
  }
  const quakes: QuakeRow[] = [];
  for (let i = 0; i < f.quakesLength(); i++) {
    const q = f.quakes(i);
    if (q) quakes.push(quakeRow(q));
  }
  const n = f.next();
  return {
    minute: Number(f.minute()),
    rows,
    next: n ? { minute: Number(n.minute()), kind: n.kind(), id: n.id() } : null,
    totals,
    outbreaks,
    conflagrations,
    floods,
    storms,
    quakes,
  };
}

function incidentInfo(f: W.IncidentInfo): IncidentInfo {
  const row = f.row();
  const steps: IncidentStep[] = [];
  for (let i = 0; i < f.stepsLength(); i++) {
    const s = f.steps(i);
    if (!s) continue;
    steps.push({
      label: s.label() ?? "",
      minute: Number(s.minute()),
      state: STEP_STATES[s.state()] ?? "not recorded",
      byDay: s.byDay(),
      words: s.words() ?? "",
    });
  }
  const links: IncidentLink[] = [];
  for (let i = 0; i < f.linksLength(); i++) {
    const l = f.links(i);
    if (l) links.push(incidentLink(l));
  }
  return {
    row: row ? incidentRow(row) : incidentRow(new W.IncidentRow()),
    steps,
    links,
    truth: strings(f.truthLength(), (i) => f.truth(i)),
    knowledge: strings(f.knowledgeLength(), (i) => f.knowledge(i)),
    polity: strings(f.polityLength(), (i) => f.polity(i)),
  };
}

function outbreakInfo(f: W.OutbreakInfo): OutbreakInfo {
  const row = f.row();
  const sources: OutbreakSource[] = [];
  for (let i = 0; i < f.sourcesLength(); i++) {
    const s = f.sources(i);
    if (!s) continue;
    sources.push({
      name: s.name() ?? "",
      cases: s.cases(),
      truth: strings(s.truthLength(), (k) => s.truth(k)),
      knowledge: strings(s.knowledgeLength(), (k) => s.knowledge(k)),
      polity: strings(s.polityLength(), (k) => s.polity(k)),
    });
  }
  const members: IncidentRow[] = [];
  for (let i = 0; i < f.membersLength(); i++) {
    const m = f.members(i);
    if (m) members.push(incidentRow(m));
  }
  const link = f.causeLink();
  return {
    row: row
      ? outbreakRow(row)
      : { id: 0, disease: "", settlement: 0, began: 0, ended: -1, took: 0, ill: 0, died: 0, observer: 0, words: "" },
    cause: f.cause() ?? "",
    causeLink: link ? incidentLink(link) : null,
    start: Number(f.start()),
    took: Array.from(f.tookArray() ?? []),
    onset: Array.from(f.onsetArray() ?? []),
    routes: strings(f.routesLength(), (i) => f.routes(i)),
    sources,
    members,
    membersTotal: f.membersTotal(),
  };
}

function conflagrationInfo(f: W.ConflagrationInfo): ConflagrationInfo {
  const row = f.row();
  const fires: IncidentRow[] = [];
  for (let i = 0; i < f.firesLength(); i++) {
    const x = f.fires(i);
    if (x) fires.push(incidentRow(x));
  }
  const link = f.causeLink();
  return {
    row: row
      ? conflagrationRow(row)
      : { id: 0, settlement: 0, began: 0, ended: -1, burned: 0, died: 0, goodsKg: 0, observer: 0, words: "" },
    cause: f.cause() ?? "",
    causeLink: link ? incidentLink(link) : null,
    weather: f.weather() ?? "",
    fires,
    held: strings(f.heldLength(), (i) => f.held(i)),
  };
}

function floodInfo(f: W.FloodInfo): FloodInfo {
  const row = f.row();
  const incidents: IncidentRow[] = [];
  for (let i = 0; i < f.incidentsLength(); i++) {
    const x = f.incidents(i);
    if (x) incidents.push(incidentRow(x));
  }
  const link = f.causeLink();
  return {
    row: row
      ? floodRow(row)
      : {
          id: 0,
          reach: 0,
          settlement: 0,
          began: 0,
          ended: -1,
          peakDischargeM3s: 0,
          peakDepthM: 0,
          buildingsFlooded: 0,
          fieldsSubmerged: 0,
          spoiledKg: 0,
          observer: 0,
          words: "",
        },
    cause: f.cause() ?? "",
    causeLink: link ? incidentLink(link) : null,
    weather: f.weather() ?? "",
    incidents,
    summary: strings(f.summaryLength(), (i) => f.summary(i)),
  };
}

function stormInfo(f: W.StormInfo): StormInfo {
  const row = f.row();
  const incidents: IncidentRow[] = [];
  for (let i = 0; i < f.incidentsLength(); i++) {
    const x = f.incidents(i);
    if (x) incidents.push(incidentRow(x));
  }
  const link = f.causeLink();
  return {
    row: row
      ? stormRow(row)
      : { id: 0, settlement: 0, began: 0, ended: -1, peakWindSpeedMs: 0, buildingsDamaged: 0, observer: 0, words: "" },
    cause: f.cause() ?? "",
    causeLink: link ? incidentLink(link) : null,
    weather: f.weather() ?? "",
    incidents,
    summary: strings(f.summaryLength(), (i) => f.summary(i)),
  };
}

function quakeInfo(f: W.QuakeInfo): QuakeInfo {
  const row = f.row();
  const incidents: IncidentRow[] = [];
  for (let i = 0; i < f.incidentsLength(); i++) {
    const x = f.incidents(i);
    if (x) incidents.push(incidentRow(x));
  }
  const link = f.causeLink();
  return {
    row: row
      ? quakeRow(row)
      : { id: 0, settlement: 0, at: 0, strength: 0, reached: 0, fell: 0, cracked: 0, deaths: 0, observer: 0, words: "" },
    cause: f.cause() ?? "",
    causeLink: link ? incidentLink(link) : null,
    incidents,
    summary: strings(f.summaryLength(), (i) => f.summary(i)),
  };
}

function weatherReport(r: W.WeatherReport): WeatherReport {
  const months: WeatherMonth[] = [];
  const m = new W.WeatherMonthInfo();
  for (let i = 0; i < r.monthsLength(); i++) {
    const x = r.months(i, m);
    if (!x) continue;
    months.push({
      year: Number(x.year()),
      month: x.month(),
      days: x.days(),
      precipMm: x.precipMm(),
      usualMm: x.usualMm(),
      wetDays: x.wetDays(),
      meanC: x.meanC(),
      usualC: x.usualC(),
      minC: x.minC(),
      maxC: x.maxC(),
      frostDays: x.frostDays(),
      snowDays: x.snowDays(),
      soil: x.soil(),
      held: x.held(),
    });
  }
  return {
    rev: Number(r.rev()),
    heightM: r.heightM(),
    annualMm: r.annualMm(),
    today: dayWeather(r.today()),
    months,
    month: r.month(),
    drought: r.drought() ?? "",
    climate: r.climate() ?? "",
  };
}

function vec2List(n: number, at: (i: number, v: W.Vec2) => W.Vec2 | null): [number, number][] {
  const out: [number, number][] = [];
  const v = new W.Vec2();
  for (let i = 0; i < n; i++) {
    const p = at(i, v);
    if (p) out.push([p.x(), p.y()]);
  }
  return out;
}

const GROUP_STATES: Record<number, GroupState> = {
  [W.GroupState.Sound]: "sound",
  [W.GroupState.Symptom]: "symptom",
  [W.GroupState.Failed]: "failed",
};

const BUILDING_STATES: Record<number, BuildingState> = {
  [W.BuildingState.Standing]: "standing",
  [W.BuildingState.Damaged]: "damaged",
  [W.BuildingState.Ruin]: "ruin",
};

/** A building's latest fire by its wire code (wire 1.68). */
const BUILDING_FIRES: BuildingFire[] = ["none", "alight", "involved", "burnt"];

function groups(x: W.BuildingInfo): GroupInfo[] {
  const out: GroupInfo[] = [];
  const g = new W.GroupInfo();
  for (let k = 0; k < x.groupsLength(); k++) {
    const y = x.groups(k, g);
    if (!y) continue;
    out.push({
      id: y.id(),
      kind: y.kind() ?? "",
      quality: y.quality(),
      loss: y.loss(),
      state: GROUP_STATES[y.state()] ?? "sound",
      installedMinute: Number(y.installedMinute()),
      repairedMinute: Number(y.repairedMinute()),
    });
  }
  return out;
}

function buildings(f: W.Buildings): { rev: number; buildings: BuildingInfo[] } {
  const out: BuildingInfo[] = [];
  const info = new W.BuildingInfo();
  const v = new W.Vec2();
  for (let i = 0; i < f.buildingsLength(); i++) {
    const x = f.buildings(i, info);
    if (!x) continue;
    const centre = x.centre(v);
    const [cx, cy] = [centre?.x() ?? 0, centre?.y() ?? 0];
    const door = x.door(v);
    const doorAt: [number, number] = [door?.x() ?? cx, door?.y() ?? cy];
    const min = x.plotMin(v);
    const minAt = min ? [min.x(), min.y()] : null;
    const size = x.plotSize(v);
    const plot =
      minAt && size ? { x: minAt[0]!, y: minAt[1]!, w: size.x(), h: size.y() } : null;
    out.push({
      id: Number(x.id()),
      household: Number(x.household()),
      settlement: Number(x.settlement()),
      program: x.program() ?? "",
      x: cx,
      y: cy,
      radiusM: x.radiusM(),
      roofRadiusM: x.roofRadiusM(),
      door: doorAt,
      doorDir: x.doorDir(),
      stage: x.stage(),
      stageName: x.stageName() ?? "",
      progress: x.progress(),
      roofed: x.roofed(),
      outline: vec2List(x.outlineLength(), (k, p) => x.outline(k, p)),
      posts: vec2List(x.postsLength(), (k, p) => x.posts(k, p)),
      plot,
      floorM2: x.floorM2(),
      sleeps: x.sleeps(),
      startedMinute: Number(x.startedMinute()),
      status: x.status() ?? "",
      grammar: x.grammar() ?? "",
      purpose: x.purpose() ?? "",
      size: [x.size(v)?.x() ?? 0, x.size(v)?.y() ?? 0],
      angle: x.angle(),
      storeys: x.storeys(),
      bays: x.bays(),
      loftBays: x.loftBays(),
      roofOutline: vec2List(x.roofOutlineLength(), (k, p) => x.roofOutline(k, p)),
      ridge: vec2List(x.ridgeLength(), (k, p) => x.ridge(k, p)),
      apexM: x.apexM(),
      floorByUse: Array.from(x.floorByUseArray() ?? []),
      storageKg: Array.from(x.storageKgArray() ?? []),
      workPlaces: x.workPlaces(),
      storedKg: Array.from(x.storedKgArray() ?? []),
      stored: x.stored() ?? "",
      firm: Number(x.firm()),
      firmName: x.firmName() ?? "",
      state: BUILDING_STATES[x.state()] ?? "standing",
      symptoms: x.symptoms() ?? "",
      leak: x.leak(),
      groups: groups(x),
      upkeep: x.upkeep() ?? "",
      style: x.style() ?? "",
      styleFrom: Number(x.styleFrom()),
      fire: BUILDING_FIRES[x.fire()] ?? "none",
      fireId: x.fireId(),
      fireWords: x.fireWords() ?? "",
      site: x.site() ?? "",
      gas: x.gas() ?? "",
      records: x.records() ?? "",
      wire: x.wire() ?? "",
      road: x.road() ?? "",
      walls: x.walls() ?? "",
      machines: x.machines() ?? "",
      works: x.works(),
    });
  }
  return { rev: Number(f.rev()), buildings: out };
}

/** Trail bits, 64 cells a word, as one byte a cell (1 = trail). */
function trailMask(t: W.WornTile, cells: number): Uint8Array {
  const out = new Uint8Array(cells);
  for (let k = 0; k < t.trailLength(); k++) {
    const word = t.trail(k) ?? 0n;
    const lo = Number(word & 0xffffffffn);
    const hi = Number(word >> 32n);
    for (let b = 0; b < 32; b++) {
      if ((lo >>> b) & 1) out[k * 64 + b] = 1;
      if ((hi >>> b) & 1) out[k * 64 + 32 + b] = 1;
    }
  }
  return out;
}

function paths(f: W.Paths): PathsInfo {
  const tileCells = f.tileCells();
  const cells = tileCells * tileCells;
  const worn: WornTile[] = [];
  const tile = new W.WornTile();
  for (let i = 0; i < f.wornLength(); i++) {
    const t = f.worn(i, tile);
    if (!t) continue;
    // Copied: the view points into a buffer the client reuses.
    const wear = new Uint8Array(t.wearArray() ?? new Uint8Array(cells));
    worn.push({ index: t.index(), wear, trail: trailMask(t, cells) });
  }
  const trails: TrailInfo[] = [];
  const info = new W.TrailInfo();
  for (let i = 0; i < f.trailsLength(); i++) {
    const t = f.trails(i, info);
    if (!t) continue;
    trails.push({
      points: vec2List(t.pointsLength(), (k, p) => t.points(k, p)),
      wear: t.wear(),
      lengthM: t.lengthM(),
    });
  }
  return { rev: Number(f.rev()), tilesX: f.tilesX(), tileCells, worn, trails };
}

function offerList(n: number, at: (i: number, o: W.OfferInfo) => W.OfferInfo | null): OfferInfo[] {
  const out: OfferInfo[] = [];
  const offer = new W.OfferInfo();
  for (let i = 0; i < n; i++) {
    const o = at(i, offer);
    if (!o) continue;
    out.push({
      household: Number(o.household()),
      householdName: o.householdName() ?? "",
      good: o.good(),
      payment: o.payment(),
      price: o.price(),
      units: o.units(),
      firm: o.firm(),
    });
  }
  return out;
}

function marketInfo(m: W.MarketInfo): MarketInfo {
  const goods: MarketGood[] = [];
  const line = new W.MarketGood();
  for (let i = 0; i < m.goodsLength(); i++) {
    const g = m.goods(i, line);
    if (!g) continue;
    goods.push({
      good: g.good(),
      offered: g.offered(),
      sellers: g.sellers(),
      sold: g.sold(),
      unmet: g.unmet(),
      unmetWorthH: g.unmetWorthH(),
      acceptance: g.acceptance(),
      lastPayment: g.lastPayment(),
      lastPrice: g.lastPrice(),
      workshops: g.workshops(),
    });
  }
  const offers = offerList(m.offersLength(), (i, o) => m.offers(i, o));
  const recent: TradeInfo[] = [];
  const trade = new W.TradeInfo();
  for (let i = 0; i < m.recentLength(); i++) {
    const t = m.recent(i, trade);
    if (!t) continue;
    recent.push({
      minute: Number(t.minute()),
      seller: Number(t.seller()),
      buyer: Number(t.buyer()),
      good: t.good(),
      units: t.units(),
      payment: t.payment(),
      paid: t.paid(),
      sale: t.sale(),
      text: t.text() ?? "",
      sellerFirm: t.sellerFirm(),
      from: Number(t.from()),
    });
  }
  const history: MonthOfTrade[] = [];
  const month = new W.MonthOfTrade();
  for (let i = 0; i < m.historyLength(); i++) {
    const h = m.history(i, month);
    if (!h) continue;
    history.push({
      month: h.month(),
      good: h.good(),
      trades: h.trades(),
      units: h.units(),
      paidH: h.paidH(),
    });
  }
  return {
    settlement: Number(m.settlement()),
    settlementName: m.settlementName() ?? "",
    money: m.money(),
    summary: m.summary() ?? "",
    trades: m.trades(),
    memoryDays: m.memoryDays(),
    goods,
    offers,
    recent,
    history,
    outsiders: m.outsiders() ?? "",
    between: Array.from({ length: m.betweenLength() }, (_, k) => m.between(k) ?? ""),
    onTheWay: m.onTheWay() ?? "",
  };
}

function markets(f: W.Markets): { rev: number; markets: MarketInfo[] } {
  const out: MarketInfo[] = [];
  const info = new W.MarketInfo();
  for (let i = 0; i < f.marketsLength(); i++) {
    const m = f.markets(i, info);
    if (m) out.push(marketInfo(m));
  }
  return { rev: Number(f.rev()), markets: out };
}

const BOOK_KINDS: Record<number, BookKind> = {
  [W.BookKind.PutIn]: "put-in",
  [W.BookKind.Drawn]: "drawn",
  [W.BookKind.Made]: "made",
  [W.BookKind.Used]: "used",
  [W.BookKind.Sold]: "sold",
  [W.BookKind.Paid]: "paid",
  [W.BookKind.Wages]: "wages",
  [W.BookKind.Lost]: "lost",
};

function firmBrief(f: W.FirmBrief): FirmBrief {
  return {
    id: Number(f.id()),
    name: f.name() ?? "",
    owner: Number(f.owner()),
    ownerName: f.ownerName() ?? "",
    settlement: Number(f.settlement()),
    settlementName: f.settlementName() ?? "",
    foundedMinute: Number(f.foundedMinute()),
    open: f.open(),
    closedMinute: Number(f.closedMinute()),
    closedWhy: f.closedWhy() ?? "",
    lines: Array.from(f.linesArray() ?? []),
    hiringH: f.hiringH(),
    record: f.record() ?? "",
  };
}

function firms(f: W.Firms): { rev: number; firms: FirmBrief[] } {
  const out: FirmBrief[] = [];
  const brief = new W.FirmBrief();
  for (let i = 0; i < f.firmsLength(); i++) {
    const b = f.firms(i, brief);
    if (b) out.push(firmBrief(b));
  }
  return { rev: Number(f.rev()), firms: out };
}

function firmInfo(f: W.FirmInfo): FirmInfo {
  const brief = f.brief();
  if (!brief) throw new Error("a workshop's page came without the workshop");
  const stores: StoreLine[] = [];
  for (let k = 0; k < f.storesLength(); k++) {
    const line = f.stores(k);
    if (line) stores.push({ good: line.good(), kg: line.kg() });
  }
  const w = f.wage();
  const entries: BookEntry[] = [];
  const entry = new W.BookEntryInfo();
  for (let k = 0; k < f.entriesLength(); k++) {
    const e = f.entries(k, entry);
    if (!e) continue;
    entries.push({
      minute: Number(e.minute()),
      kind: BOOK_KINDS[e.kind()] ?? "unknown",
      good: e.good(),
      amount: e.amount(),
      other: Number(e.other()),
      text: e.text() ?? "",
    });
  }
  const machines: MachineLine[] = [];
  const machine = new W.MachineLine();
  for (let k = 0; k < f.machinesLength(); k++) {
    const m = f.machines(k, machine);
    if (m) machines.push({ good: m.good(), units: m.units(), crew: m.crew() });
  }
  const months: MonthStatement[] = [];
  const month = new W.MonthStatement();
  const line = new W.BookLine();
  for (let k = 0; k < f.monthsLength(); k++) {
    const m = f.months(k, month);
    if (!m) continue;
    const lines: BookLine[] = [];
    for (let i = 0; i < m.linesLength(); i++) {
      const l = m.lines(i, line);
      if (l) lines.push({ kind: BOOK_KINDS[l.kind()] ?? "unknown", good: l.good(), amount: l.amount() });
    }
    months.push({
      month: m.month(),
      lines,
      ownerH: m.ownerH(),
      hiredH: m.hiredH(),
      incomeH: m.incomeH(),
      costsH: m.costsH(),
      stockH: m.stockH(),
    });
  }
  return {
    brief: firmBrief(brief),
    founder: Number(f.founder()),
    founderName: f.founderName() ?? "",
    ownerSinceMinute: Number(f.ownerSinceMinute()),
    lastSaleMinute: Number(f.lastSaleMinute()),
    stores,
    offers: offerList(f.offersLength(), (i, o) => f.offers(i, o)),
    wage: w
      ? {
          activity: w.activity(),
          pay: w.pay(),
          perHour: w.perHour(),
          hourH: w.hourH(),
          hours: w.hours(),
          taken: w.taken(),
          text: w.text() ?? "",
          bellMinute: w.bellMinute(),
          shiftMinutes: w.shiftMinutes(),
        }
      : null,
    entries,
    months,
    machines,
    atWork: f.atWork(),
  };
}

function wealthSpread(s: W.WealthSpread): WealthSpread {
  return {
    year: Number(s.year()),
    households: s.households(),
    people: s.people(),
    giniGoods: s.giniGoods(),
    giniHeld: s.giniHeld(),
    giniWorked: s.giniWorked(),
    giniFloor: s.giniFloor(),
    topTenthGoods: s.topTenthGoods(),
    holdingNone: s.holdingNone(),
    workingNone: s.workingNone(),
    goodsHPerHead: s.goodsHPerHead(),
    workedHaPerHead: s.workedHaPerHead(),
    floorM2PerHouse: s.floorM2PerHouse(),
    commonHa: s.commonHa(),
    roofedM2PerHouse: s.roofedM2PerHouse(),
    storageKgPerHouse: s.storageKgPerHouse(),
  };
}

function peopleYears(s: W.SettlementWealth): PeopleYear[] {
  const out: PeopleYear[] = [];
  for (let k = 0; k < s.peopleYearsLength(); k++) {
    const y = s.peopleYears(k);
    if (!y) continue;
    out.push({
      year: Number(y.year()),
      fromMinute: Number(y.fromMinute()),
      start: y.peopleStart(),
      born: y.born(),
      died: y.died(),
      came: y.came(),
      went: y.went(),
      end: y.peopleEnd(),
    });
  }
  return out;
}

function travelTally(t: W.TravelTally): TravelTally {
  return { name: t.name() ?? "", trips: t.trips(), minutes: t.minutes(), minutesADay: t.minutesADay() };
}

function travelYears(s: W.SettlementWealth): TravelYear[] {
  const out: TravelYear[] = [];
  for (let k = 0; k < s.travelLength(); k++) {
    const y = s.travel(k);
    if (!y) continue;
    const groups: TravelGroup[] = [];
    for (let j = 0; j < y.groupsLength(); j++) {
      const g = y.groups(j);
      if (g) groups.push({ name: g.name() ?? "", days: g.days(), minutesADay: g.minutesADay(), median: g.median() ?? "" });
    }
    const purposes: TravelTally[] = [];
    for (let j = 0; j < y.purposesLength(); j++) {
      const t = y.purposes(j);
      if (t) purposes.push(travelTally(t));
    }
    const modes: TravelTally[] = [];
    for (let j = 0; j < y.modesLength(); j++) {
      const t = y.modes(j);
      if (t) modes.push(travelTally(t));
    }
    out.push({
      year: Number(y.year()),
      days: y.days(),
      minutesADay: y.minutesADay(),
      groups,
      purposes,
      modes,
      waits: y.waits(),
      waitedMin: y.waitedMin(),
    });
  }
  return out;
}

function wealth(w: W.Wealth): WealthInfo {
  const settlements: SettlementWealth[] = [];
  for (let i = 0; i < w.settlementsLength(); i++) {
    const s = w.settlements(i);
    if (!s) continue;
    const households: HouseholdWealth[] = [];
    for (let k = 0; k < s.householdsLength(); k++) {
      const h = s.households(k);
      if (!h) continue;
      households.push({
        household: Number(h.household()),
        name: h.name() ?? "",
        members: h.members(),
        heldHa: h.heldHa(),
        workedHa: h.workedHa(),
        letHa: h.letHa(),
        rentedHa: h.rentedHa(),
        goodsH: h.goodsH(),
        floorM2: h.floorM2(),
        roofedM2: h.roofedM2(),
        storageKg: h.storageKg(),
      });
    }
    const history: WealthSpread[] = [];
    for (let k = 0; k < s.historyLength(); k++) {
      const y = s.history(k);
      if (y) history.push(wealthSpread(y));
    }
    const now = s.now();
    settlements.push({
      settlement: Number(s.settlement()),
      name: s.name() ?? "",
      now: now ? wealthSpread(now) : null,
      households,
      history,
      loans: Array.from({ length: s.loansLength() }, (_, k) => s.loans(k) ?? ""),
      coin: Array.from({ length: s.coinLength() }, (_, k) => s.coin(k) ?? ""),
      peopleYears: peopleYears(s),
      travel: travelYears(s),
    });
  }
  return { rev: Number(w.rev()), regimeName: w.regimeName() ?? "", settlements };
}

function personRefs(n: number, at: (k: number) => W.PersonRef | null): PersonRef[] {
  const out: PersonRef[] = [];
  for (let k = 0; k < n; k++) {
    const r = at(k);
    if (r) out.push({ id: Number(r.id()), name: r.name() ?? "", ageYears: r.ageYears() });
  }
  return out;
}

function fact(f: W.Fact): Fact {
  return {
    key: f.key() ?? "",
    label: f.label() ?? "",
    value: f.value() ?? "",
    unit: f.unit() ?? "",
    why: f.why() ?? "",
  };
}

/** The rows `at` gives, without any the wire left out. */
function present<T>(length: number, at: (i: number) => T | null): T[] {
  return Array.from({ length }, (_, i) => at(i)).filter((x): x is T => x !== null);
}

const ORIGINS: Record<number, TechniqueProgress["origin"]> = {
  [W.Origin.Brought]: "brought",
  [W.Origin.Found]: "found",
  [W.Origin.Observer]: "observer",
  [W.Origin.Learnt]: "learnt",
};

function progress(w: W.Progress): ProgressInfo {
  const pace = w.pace();
  return {
    techniques: present(w.techniquesLength(), (i) => w.techniques(i)).map((t) => ({
      technique: t.technique(),
      origin: ORIGINS[t.origin()] ?? "unrecorded",
      minute: Number(t.minute()),
      person: Number(t.person()),
      personName: t.personName() ?? "",
      settlement: Number(t.settlement()),
      settlementName: t.settlementName() ?? "",
      knownBy: t.knownBy(),
      knownIn: t.knownIn(),
      lostMinute: Number(t.lostMinute()),
      words: t.words() ?? "",
    })),
    latest: present(w.latestLength(), (i) => w.latest(i)).map((e) => ({
      technique: e.technique(),
      minute: Number(e.minute()),
      lost: e.lost(),
      settlement: Number(e.settlement()),
      words: e.words() ?? "",
    })),
    installations: present(w.installationsLength(), (i) => w.installations(i)).map((r) => ({
      key: r.key() ?? "",
      name: r.name() ?? "",
      standing: r.standing(),
      inUse: r.inUse(),
      why: r.why() ?? "",
    })),
    places: present(w.placesLength(), (i) => w.places(i)).map((p) => ({
      settlement: Number(p.settlement()),
      name: p.name() ?? "",
      words: p.words() ?? "",
    })),
    facts: present(w.factsLength(), (i) => w.facts(i)).map(fact),
    pace: pace ? fact(pace) : null,
    scenario: w.scenario() ?? "",
  };
}

function knowledge(w: W.Knowledge): KnowledgeInfo {
  const settlements: SettlementKnowledge[] = [];
  for (let i = 0; i < w.settlementsLength(); i++) {
    const s = w.settlements(i);
    if (!s) continue;
    const techniques: TechniqueHere[] = [];
    for (let k = 0; k < s.techniquesLength(); k++) {
      const t = s.techniques(k);
      if (!t) continue;
      techniques.push({
        technique: t.technique(),
        known: t.known(),
        knowers: personRefs(t.knowersLength(), (j) => t.knowers(j)),
        learners: personRefs(t.learnersLength(), (j) => t.learners(j)),
        heard: personRefs(t.heardLength(), (j) => t.heard(j)),
        practisedLastYear: t.practisedLastYear(),
        status: t.status() ?? "",
        history: Array.from({ length: t.historyLength() }, (_, j) => t.history(j) ?? ""),
        caution: t.caution(),
        trust: t.trust() ?? "",
      });
    }
    settlements.push({ settlement: Number(s.settlement()), name: s.name() ?? "", techniques });
  }
  return { rev: Number(w.rev()), settlements };
}

function scoredOption(o: W.ScoredOption): ScoredOption {
  const terms: Term[] = [];
  for (let k = 0; k < o.termsLength(); k++) {
    const t = o.terms(k);
    if (t) terms.push({ reason: t.reason(), points: t.points() });
  }
  return { activity: o.activity(), target: o.target() ?? "", total: o.total(), terms };
}

function decision(d: W.Decision): Decision {
  const others: ScoredOption[] = [];
  for (let k = 0; k < d.othersLength(); k++) {
    const o = d.others(k);
    if (o) others.push(scoredOption(o));
  }
  const excluded: Decision["excluded"] = [];
  for (let k = 0; k < d.excludedLength(); k++) {
    const x = d.excluded(k);
    if (x) excluded.push({ activity: x.activity(), reason: x.reason() });
  }
  const chosen = d.chosen();
  const runnerUp = d.runnerUp();
  return {
    minute: Number(d.minute()),
    chosen: chosen ? scoredOption(chosen) : null,
    runnerUp: runnerUp ? scoredOption(runnerUp) : null,
    others,
    excluded,
    probability: d.probability(),
    temperature: d.temperature(),
    needs: Array.from(d.needsArray() ?? []),
  };
}

function personInfo(p: W.PersonInfo): PersonInfo {
  const kin: KinLink[] = [];
  for (let k = 0; k < p.kinLength(); k++) {
    const l = p.kin(k);
    if (l) {
      kin.push({
        id: Number(l.id()),
        name: l.name() ?? "",
        relation: l.relation() ?? "",
        alive: l.alive(),
        left: l.left(),
      });
    }
  }
  const decisions: Decision[] = [];
  for (let k = 0; k < p.decisionsLength(); k++) {
    const d = p.decisions(k);
    if (d) decisions.push(decision(d));
  }
  const stores: StoreLine[] = [];
  for (let k = 0; k < p.storesLength(); k++) {
    const line = p.stores(k);
    if (line) stores.push({ good: line.good(), kg: line.kg() });
  }
  const skills: SkillLine[] = [];
  for (let k = 0; k < p.skillsLength(); k++) {
    const line = p.skills(k);
    if (line) skills.push({ skill: line.skill(), level: line.level() });
  }
  const knows: KnowLine[] = [];
  for (let k = 0; k < p.knowsLength(); k++) {
    const line = p.knows(k);
    if (!line) continue;
    const state = line.state();
    knows.push({
      technique: line.technique(),
      state: state === 2 ? "known" : state === 1 ? "learning" : "heard",
      hours: line.hours(),
      learnH: line.learnH(),
      sinceMinute: Number(line.sinceMinute()),
      source: line.source() ?? "",
      sourcePerson: Number(line.sourcePerson()),
      usedMinute: Number(line.usedMinute()),
    });
  }
  const ties: TieLine[] = [];
  for (let k = 0; k < p.tiesLength(); k++) {
    const t = p.ties(k);
    if (!t) continue;
    ties.push({
      person: Number(t.person()),
      name: t.name() ?? "",
      familiarity: t.familiarity(),
      warmth: t.warmth(),
      esteem: Array.from(t.esteemArray() ?? []),
      helpH: t.helpH(),
      reason: t.reason() ?? "",
      mutual: t.mutual(),
    });
  }
  const grievances: GrievanceLine[] = [];
  for (let k = 0; k < p.grievancesLength(); k++) {
    const g = p.grievances(k);
    if (!g) continue;
    grievances.push({
      issue: g.issue(),
      over: g.over() ?? "",
      blamed: g.blamed() ?? "",
      law: Number(g.law()),
      harmDays: g.harmDays(),
      unresolvedDays: g.unresolvedDays(),
      activation: g.activation(),
      madeMinute: Number(g.madeMinute()),
      raisedMinute: Number(g.raisedMinute()),
      reason: g.reason() ?? "",
    });
  }
  const heard: HeardLine[] = [];
  for (let k = 0; k < p.heardLength(); k++) {
    const h = p.heard(k);
    if (!h) continue;
    heard.push({
      kind: h.kind(),
      what: h.what() ?? "",
      from: Number(h.from()),
      fromName: h.fromName() ?? "",
      origin: Number(h.origin()),
      firstMinute: Number(h.firstMinute()),
      lastMinute: Number(h.lastMinute()),
      influence: h.influence(),
    });
  }
  const positions: PositionLine[] = [];
  for (let k = 0; k < p.positionsLength(); k++) {
    const q = p.positions(k);
    if (!q) continue;
    positions.push({
      question: q.question() ?? "",
      lean: q.lean() ?? "",
      x: q.x(),
      anchor: q.anchor(),
      salience: q.salience(),
      heard: q.heard(),
    });
  }
  const norms: NormLine[] = [];
  for (let k = 0; k < p.normsLength(); k++) {
    const n = p.norms(k);
    if (!n) continue;
    norms.push({
      statement: n.statement() ?? "",
      holds: n.holds() ?? "",
      believes: n.believes() ?? "",
      endorse: n.endorse(),
      expect: n.expect(),
      threshold: n.threshold(),
      activation: n.activation(),
      heard: n.heard(),
    });
  }
  const values: ValueLine[] = [];
  for (let k = 0; k < p.valuesLength(); k++) {
    const v = p.values(k);
    if (!v) continue;
    values.push({ name: v.name() ?? "", words: v.words() ?? "", v: v.v() });
  }
  const ideologies: IdeologyLine[] = [];
  for (let k = 0; k < p.ideologiesLength(); k++) {
    const d = p.ideologies(k);
    if (!d) continue;
    ideologies.push({
      name: d.name() ?? "",
      legitimacy: d.legitimacy() ?? "",
      sinceMinute: Number(d.sinceMinute()),
      from: Number(d.from()),
      fromName: d.fromName() ?? "",
      influence: d.influence(),
    });
  }
  const news: NewsLine[] = [];
  for (let k = 0; k < p.newsLength(); k++) {
    const n = p.news(k);
    if (!n) continue;
    news.push({ claim: n.claim(), what: n.what() ?? "" });
  }
  const influences: InfluenceLine[] = [];
  for (let k = 0; k < p.influencesLength(); k++) {
    const i = p.influences(k);
    if (!i) continue;
    influences.push({
      id: i.id(),
      kind: i.kind(),
      minute: Number(i.minute()),
      what: i.what() ?? "",
    });
  }
  const residence: string[] = [];
  for (let k = 0; k < p.residenceLength(); k++) {
    residence.push(p.residence(k) ?? "");
  }
  const places: string[] = [];
  for (let k = 0; k < p.placesLength(); k++) {
    places.push(p.places(k) ?? "");
  }
  const reports: string[] = [];
  for (let k = 0; k < p.reportsLength(); k++) {
    reports.push(p.reports(k) ?? "");
  }
  const f = p.faction();
  const faction: FactionLine | null = f
    ? {
        faction: Number(f.faction()),
        name: f.name() ?? "",
        against: f.against() ?? "",
        organizer: Number(f.organizer()),
        organizerName: f.organizerName() ?? "",
        sinceMinute: Number(f.sinceMinute()),
        why: f.why() ?? "",
      }
    : null;
  const standing = p.standing();
  const pos = p.pos();
  return {
    id: Number(p.id()),
    name: p.name() ?? "",
    sex: sexOf(p.sex()),
    bornMinute: Number(p.bornMinute()),
    ageYears: p.ageYears(),
    alive: p.alive(),
    diedMinute: Number(p.diedMinute()),
    cause: p.cause() ?? "",
    origin: p.origin() ?? "",
    household: Number(p.household()),
    settlement: Number(p.settlement()),
    settlementName: p.settlementName() ?? "",
    kin,
    activity: p.activity(),
    doing: p.doing() ?? "",
    sinceMinute: Number(p.sinceMinute()),
    untilMinute: Number(p.untilMinute()),
    hunger: p.hunger(),
    sleepPressure: p.sleepPressure(),
    loneliness: p.loneliness(),
    energyKcal: p.energyKcal(),
    carryFoodKcal: p.carryFoodKcal(),
    carryGood: p.carryGood(),
    carryKg: p.carryKg(),
    carryWaterL: p.carryWaterL(),
    householdFoodDays: p.householdFoodDays(),
    householdReadyDays: p.householdReadyDays(),
    householdWaterDays: p.householdWaterDays(),
    householdFuelDays: p.householdFuelDays(),
    stores,
    skills,
    knows,
    decisions,
    traits: Array.from(p.traitsArray() ?? []),
    x: pos?.x() ?? 0,
    y: pos?.y() ?? 0,
    partner: Number(p.partner()),
    family: Array.from({ length: p.familyLength() }, (_, k) => p.family(k) ?? ""),
    leftMinute: Number(p.leftMinute()),
    householdTaste: p.householdTaste() ?? "",
    householdAdmired: Number(p.householdAdmired()),
    ties,
    standing: standing ? standingLine(standing) : null,
    grievances,
    heard,
    positions,
    norms,
    values,
    ideologies,
    faction,
    news,
    influences,
    residence,
    places,
    reports,
    errand: p.errand() ?? "",
    seenAway: p.seenAway() ?? "",
    water: p.water() ?? "",
    sickness: Array.from({ length: p.sicknessLength() }, (_, k) => p.sickness(k) ?? ""),
    suspicions: Array.from({ length: p.suspicionsLength() }, (_, k) => p.suspicions(k) ?? ""),
    light: p.light() ?? "",
    care: p.care() ?? "",
    teaching: p.teaching() ?? "",
    letters: p.letters() ?? "",
    hiredTask: p.hiredTask(),
  };
}

function standingLine(l: W.StandingLine): StandingLine {
  return {
    person: Number(l.person()),
    name: l.name() ?? "",
    household: Number(l.household()),
    esteem: Array.from(l.esteemArray() ?? []),
    influence: l.influence(),
    notable: l.notable(),
  };
}

const STANCES: StanceKind[] = ["for", "against", "abstained"];
const LAW_STATUSES: LawStatus[] = [
  "proposed",
  "in force",
  "rejected",
  "lapsed",
  "superseded",
  "carried",
  // Wire 1.78 (M7b slice BT): a forum with review found it breaks a limit.
  "struck down",
];
const OUTCOMES: LawOutcome[] = ["passed", "failed", "tied", "no quorum"];

function lawLine(l: W.LawLine): LawLine {
  const stances: StanceLine[] = [];
  for (let k = 0; k < l.stancesLength(); k++) {
    const r = l.stances(k);
    if (!r) continue;
    stances.push({
      person: Number(r.person()),
      name: r.name() ?? "",
      stance: STANCES[r.stance()] ?? "abstained",
      gain: r.gain(),
      regard: r.regard(),
      why: r.why() ?? "",
      opinion: r.opinion(),
      values: r.values(),
    });
  }
  return {
    id: Number(l.id()),
    what: l.what() ?? "",
    policy: l.policy() ?? "",
    levyShare: l.levyShare(),
    reliefDays: l.reliefDays(),
    status: LAW_STATUSES[l.status()] ?? "proposed",
    sponsor: Number(l.sponsor()),
    sponsorName: l.sponsorName() ?? "",
    proposedMinute: Number(l.proposedMinute()),
    issue: l.issue() ?? "",
    meetsMinute: Number(l.meetsMinute()),
    decidedMinute: Number(l.decidedMinute()),
    outcome: OUTCOMES[l.outcome()] ?? null,
    decision: l.decision() ?? "",
    eligible: l.eligible(),
    quorum: l.quorum(),
    stances,
    known: l.known(),
    complied: l.complied(),
    couldNot: l.couldNot(),
    evaded: l.evaded(),
    refused: l.refused(),
    unaware: l.unaware(),
    leviedKg: l.leviedKg(),
    withheldKg: l.withheldKg(),
    relieved: l.relieved(),
    reliefKg: l.reliefKg(),
    unanswered: l.unanswered(),
    holder: Number(l.holder()),
    holderName: l.holderName() ?? "",
    broken: l.broken(),
    brokenUnaware: l.brokenUnaware(),
    conduct: l.conduct() ?? "",
  };
}

function governmentInfo(w: W.Government): GovernmentInfo {
  const polities: PolityLine[] = [];
  for (let k = 0; k < w.politiesLength(); k++) {
    const p = w.polities(k);
    if (!p) continue;
    const laws: LawLine[] = [];
    for (let j = 0; j < p.lawsLength(); j++) {
      const l = p.laws(j);
      if (l) laws.push(lawLine(l));
    }
    polities.push({
      polity: Number(p.polity()),
      settlement: Number(p.settlement()),
      name: p.name() ?? "",
      foundedMinute: Number(p.foundedMinute()),
      custom: p.custom() ?? "",
      members: p.members(),
      store: p.store() ?? "",
      storeKg: p.storeKg(),
      laws,
      gatheringLaw: Number(p.gatheringLaw()),
      gatheringMinute: Number(p.gatheringMinute()),
      gatheringPresent: p.gatheringPresent(),
      offices: Array.from({ length: p.officesLength() }, (_, k) => p.offices(k) ?? ""),
      label: p.label() ?? "",
      labelModifiers: Array.from(
        { length: p.labelModifiersLength() },
        (_, k) => p.labelModifiers(k) ?? "",
      ),
      labelWhy: Array.from({ length: p.labelWhyLength() }, (_, k) => p.labelWhy(k) ?? ""),
      labelConfidence: p.labelConfidence(),
      gatheringCases: Array.from(
        { length: p.gatheringCasesLength() },
        (_, k) => p.gatheringCases(k) ?? "",
      ),
      customHistory: Array.from(
        { length: p.customHistoryLength() },
        (_, k) => p.customHistory(k) ?? "",
      ),
      bodyMembers: p.bodyMembers(),
      factions: Array.from({ length: p.factionsLength() }, (_, k) => p.factions(k) ?? ""),
      petitions: Array.from({ length: p.petitionsLength() }, (_, k) => p.petitions(k) ?? ""),
      refusals: Array.from({ length: p.refusalsLength() }, (_, k) => p.refusals(k) ?? ""),
      revolts: Array.from({ length: p.revoltsLength() }, (_, k) => p.revolts(k) ?? ""),
      coups: Array.from({ length: p.coupsLength() }, (_, k) => p.coups(k) ?? ""),
      relations: Array.from({ length: p.relationsLength() }, (_, k) => {
        const r = p.relations(k)!;
        return {
          polity: Number(r.polity()),
          name: r.name() ?? "",
          label: r.label() ?? "",
          why: Array.from({ length: r.whyLength() }, (_, j) => r.why(j) ?? ""),
          agreements: Array.from({ length: r.agreementsLength() }, (_, j) => {
            const a = r.agreements(j)!;
            return {
              id: Number(a.id()),
              terms: a.terms() ?? "",
              state: a.state() ?? "",
              ours: a.ours() ?? "",
              theirs: a.theirs() ?? "",
              payments: Array.from({ length: a.paymentsLength() }, (_, k) => a.payments(k) ?? ""),
            };
          }),
        };
      }),
      settlements: Array.from({ length: p.settlementsLength() }, (_, k) => p.settlements(k) ?? ""),
      ended: p.ended() ?? "",
      elections: Array.from({ length: p.electionsLength() }, (_, k) => {
        const e = p.elections(k)!;
        return {
          id: e.id(),
          heading: e.heading() ?? "",
          stage: e.stage() ?? "",
          turnout: e.turnout() ?? "",
          districts: Array.from({ length: e.districtsLength() }, (_, j) => e.districts(j) ?? ""),
          alliances: Array.from({ length: e.alliancesLength() }, (_, j) => e.alliances(j) ?? ""),
          candidates: Array.from({ length: e.candidatesLength() }, (_, j) => {
            const c = e.candidates(j)!;
            return {
              person: Number(c.person()),
              name: c.name() ?? "",
              district: c.district() ?? "",
              told: c.told() ?? "",
              backed: c.backed() ?? "",
              votes: c.votes(),
              seated: c.seated(),
            };
          }),
        };
      }),
      capture: Array.from({ length: p.captureLength() }, (_, k) => p.capture(k) ?? ""),
      projects: Array.from({ length: p.projectsLength() }, (_, k) => p.projects(k) ?? ""),
      held: Array.from({ length: p.heldLength() }, (_, k) => Number(p.held(k) ?? 0n)),
    });
  }
  const sieges: SiegeLine[] = [];
  for (let k = 0; k < w.siegesLength(); k++) {
    const x = w.sieges(k);
    if (!x) continue;
    sieges.push({
      band: x.band(),
      from: Number(x.from()),
      at: Number(x.at()),
      stage: x.stage() === 5 ? "holding" : "camped",
      words: x.words() ?? "",
      inside: x.inside() ?? "",
      insideDays: x.insideDays(),
      comesIn: x.comesIn() ?? "",
      bandFood: x.bandFood() ?? "",
      bandDays: x.bandDays(),
    });
  }
  return { minute: Number(w.minute()), polities, sieges };
}

const TAKING_OUTCOMES: TakingOutcome[] = ["taken", "turned back", "fled"];

/** Takings, the truth and what is believed kept in their own lists (wire 1.30). */
export function orderInfo(w: W.Order): OrderInfo {
  const incidents: IncidentLine[] = [];
  for (let k = 0; k < w.incidentsLength(); k++) {
    const i = w.incidents(k);
    if (!i) continue;
    incidents.push({
      id: i.id(),
      minute: Number(i.minute()),
      settlement: Number(i.settlement()),
      actor: Number(i.actor()),
      actorName: i.actorName() ?? "",
      target: Number(i.target()),
      targetName: i.targetName() ?? "",
      outcome: TAKING_OUTCOMES[i.outcome()] ?? "taken",
      what: i.what() ?? "",
      kcal: i.kcal(),
      seenBy: Array.from({ length: i.seenByLength() }, (_, j) => i.seenBy(j) ?? ""),
      watch: i.watch() ?? "",
    });
  }
  const known: KnownLine[] = [];
  for (let k = 0; k < w.knownLength(); k++) {
    const l = w.known(k);
    if (!l) continue;
    known.push({
      incident: l.incident(),
      knowTaker: l.knowTaker(),
      knowLoss: l.knowLoss(),
      sources: l.sources(),
      victimKnows: l.victimKnows(),
      response: l.response() ?? "",
      owed: l.owed() ?? "",
      case: l.case_() ?? "",
    });
  }
  return {
    minute: Number(w.minute()),
    incidents,
    known,
    attempts: w.attempts(),
    takings: w.takings(),
    seen: w.seen(),
    knownToVictims: w.knownToVictims(),
    demands: w.demands(),
    met: w.met(),
    refused: w.refused(),
    refusals: Number(w.refusals()),
    cases: w.cases(),
    found: w.found(),
    notFound: w.notFound(),
    unheard: w.unheard(),
    encounters: Array.from({ length: w.encountersLength() }, (_, k) => w.encounters(k) ?? ""),
    settled: w.settled(),
    withdrawn: w.withdrawn(),
    challenges: w.challenges(),
    struckDown: w.struckDown(),
    caseLines: Array.from({ length: w.caseLinesLength() }, (_, k) => w.caseLines(k) ?? ""),
  };
}

function standingInfo(w: W.Standing): StandingInfo {
  const settlements: SettlementStanding[] = [];
  for (let k = 0; k < w.settlementsLength(); k++) {
    const s = w.settlements(k);
    if (!s) continue;
    const rows: StandingLine[] = [];
    for (let j = 0; j < s.rowsLength(); j++) {
      const l = s.rows(j);
      if (l) rows.push(standingLine(l));
    }
    settlements.push({
      settlement: Number(s.settlement()),
      name: s.name() ?? "",
      adults: s.adults(),
      rows,
    });
  }
  return {
    minute: Number(w.minute()),
    domains: Array.from({ length: w.domainsLength() }, (_, k) => w.domains(k) ?? ""),
    settlements,
    ties: w.ties(),
    letGo: Number(w.letGo()),
  };
}

export function decodeResponse(payload: Uint8Array): ResponseBody {
  const r = W.Response.getRootAsResponse(bb(payload));
  switch (r.bodyType()) {
    case W.ResponseBody.Ack:
      return { kind: "ack", message: (r.body(new W.Ack()) as W.Ack | null)?.message() ?? "" };
    case W.ResponseBody.RasterTile: {
      const t = r.body(new W.RasterTile()) as W.RasterTile | null;
      if (!t) break;
      return { kind: "raster", tile: rasterTile(t) };
    }
    case W.ResponseBody.Hydrography: {
      const h = r.body(new W.Hydrography()) as W.Hydrography | null;
      if (!h) break;
      return { kind: "hydrography", hydrography: hydrography(h) };
    }
    case W.ResponseBody.SaveList: {
      const l = r.body(new W.SaveList()) as W.SaveList | null;
      if (!l) break;
      return { kind: "saves", saves: saveEntries(l) };
    }
    case W.ResponseBody.Trips: {
      const t = r.body(new W.Trips()) as W.Trips | null;
      if (!t) break;
      return { kind: "trips", trips: trips(t) };
    }
    case W.ResponseBody.PeopleInView: {
      const p = r.body(new W.PeopleInView()) as W.PeopleInView | null;
      if (!p) break;
      return { kind: "people", people: peopleInView(p) };
    }
    case W.ResponseBody.PersonInfo: {
      const p = r.body(new W.PersonInfo()) as W.PersonInfo | null;
      if (!p) break;
      return { kind: "person", person: personInfo(p) };
    }
    case W.ResponseBody.Chronicle: {
      const c = r.body(new W.Chronicle()) as W.Chronicle | null;
      if (!c) break;
      return { kind: "chronicle", ...chronicle(c) };
    }
    case W.ResponseBody.Fields: {
      const f = r.body(new W.Fields()) as W.Fields | null;
      if (!f) break;
      return { kind: "fields", ...fields(f) };
    }
    case W.ResponseBody.Buildings: {
      const f = r.body(new W.Buildings()) as W.Buildings | null;
      if (!f) break;
      return { kind: "buildings", ...buildings(f) };
    }
    case W.ResponseBody.Paths: {
      const f = r.body(new W.Paths()) as W.Paths | null;
      if (!f) break;
      return { kind: "paths", paths: paths(f) };
    }
    case W.ResponseBody.Markets: {
      const f = r.body(new W.Markets()) as W.Markets | null;
      if (!f) break;
      return { kind: "markets", ...markets(f) };
    }
    case W.ResponseBody.Firms: {
      const f = r.body(new W.Firms()) as W.Firms | null;
      if (!f) break;
      return { kind: "firms", ...firms(f) };
    }
    case W.ResponseBody.FirmInfo: {
      const f = r.body(new W.FirmInfo()) as W.FirmInfo | null;
      if (!f) break;
      return { kind: "firm", firm: firmInfo(f) };
    }
    case W.ResponseBody.Wealth: {
      const f = r.body(new W.Wealth()) as W.Wealth | null;
      if (!f) break;
      return { kind: "wealth", wealth: wealth(f) };
    }
    case W.ResponseBody.Facts: {
      const f = r.body(new W.Facts()) as W.Facts | null;
      if (!f) break;
      return { kind: "facts", facts: present(f.factsLength(), (i) => f.facts(i)).map(fact) };
    }
    case W.ResponseBody.Progress: {
      const f = r.body(new W.Progress()) as W.Progress | null;
      if (!f) break;
      return { kind: "progress", progress: progress(f) };
    }
    case W.ResponseBody.Knowledge: {
      const f = r.body(new W.Knowledge()) as W.Knowledge | null;
      if (!f) break;
      return { kind: "knowledge", knowledge: knowledge(f) };
    }
    case W.ResponseBody.Deposits: {
      const f = r.body(new W.Deposits()) as W.Deposits | null;
      if (!f) break;
      return { kind: "deposits", deposits: deposits(f) };
    }
    case W.ResponseBody.Earthworks: {
      const f = r.body(new W.Earthworks()) as W.Earthworks | null;
      if (!f) break;
      return { kind: "earthworks", earthworks: earthworks(f) };
    }
    case W.ResponseBody.Crossings: {
      const f = r.body(new W.Crossings()) as W.Crossings | null;
      if (!f) break;
      return { kind: "crossings", crossings: crossings(f) };
    }
    case W.ResponseBody.Ways: {
      const f = r.body(new W.Ways()) as W.Ways | null;
      if (!f) break;
      return { kind: "ways", ways: ways(f) };
    }
    case W.ResponseBody.Vehicles: {
      const f = r.body(new W.Vehicles()) as W.Vehicles | null;
      if (!f) break;
      return { kind: "vehicles", vehicles: vehicles(f) };
    }
    case W.ResponseBody.Plans: {
      const f = r.body(new W.Plans()) as W.Plans | null;
      if (!f) break;
      return { kind: "plans", plans: plans(f) };
    }
    case W.ResponseBody.Land: {
      const f = r.body(new W.Land()) as W.Land | null;
      if (!f) break;
      return { kind: "land", land: land(f) };
    }
    case W.ResponseBody.Incidents: {
      const f = r.body(new W.Incidents()) as W.Incidents | null;
      if (!f) break;
      return { kind: "incidents", incidents: incidentsInfo(f) };
    }
    case W.ResponseBody.IncidentInfo: {
      const f = r.body(new W.IncidentInfo()) as W.IncidentInfo | null;
      if (!f) break;
      return { kind: "incident", incident: incidentInfo(f) };
    }
    case W.ResponseBody.OutbreakInfo: {
      const f = r.body(new W.OutbreakInfo()) as W.OutbreakInfo | null;
      if (!f) break;
      return { kind: "outbreak", outbreak: outbreakInfo(f) };
    }
    case W.ResponseBody.ConflagrationInfo: {
      const f = r.body(new W.ConflagrationInfo()) as W.ConflagrationInfo | null;
      if (!f) break;
      return { kind: "conflagration", conflagration: conflagrationInfo(f) };
    }
    case W.ResponseBody.QuakeInfo: {
      const f = r.body(new W.QuakeInfo()) as W.QuakeInfo | null;
      if (!f) break;
      return { kind: "quake", quake: quakeInfo(f) };
    }
    case W.ResponseBody.FloodInfo: {
      const f = r.body(new W.FloodInfo()) as W.FloodInfo | null;
      if (!f) break;
      return { kind: "flood", flood: floodInfo(f) };
    }
    case W.ResponseBody.StormInfo: {
      const f = r.body(new W.StormInfo()) as W.StormInfo | null;
      if (!f) break;
      return { kind: "storm", storm: stormInfo(f) };
    }
    case W.ResponseBody.Coverage: {
      const f = r.body(new W.Coverage()) as W.Coverage | null;
      if (!f) break;
      return { kind: "coverage", coverage: coverage(f) };
    }
    case W.ResponseBody.Water: {
      const f = r.body(new W.Water()) as W.Water | null;
      if (!f) break;
      return { kind: "water", water: water(f) };
    }
    case W.ResponseBody.WeatherReport: {
      const f = r.body(new W.WeatherReport()) as W.WeatherReport | null;
      if (!f) break;
      return { kind: "weather", weather: weatherReport(f) };
    }
    case W.ResponseBody.Standing: {
      const f = r.body(new W.Standing()) as W.Standing | null;
      if (!f) break;
      return { kind: "standing", standing: standingInfo(f) };
    }
    case W.ResponseBody.Government: {
      const f = r.body(new W.Government()) as W.Government | null;
      if (!f) break;
      return { kind: "government", government: governmentInfo(f) };
    }
    case W.ResponseBody.Order: {
      const f = r.body(new W.Order()) as W.Order | null;
      if (!f) break;
      return { kind: "order", order: orderInfo(f) };
    }
    default:
      break;
  }
  throw new Error(`unexpected response body ${r.bodyType()}`);
}
