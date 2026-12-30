// How buildings look on the map (M1 slice D; M3b slices O and P; M6b slice BC): what each stage
// of a building's construction shows from above, how its condition shows (a leaking roof darkens,
// a ruin is bare posts, a burning roof glows and a burnt one is charred), how the readout names it, and which building lies under a point. A hut is round under a cone of thatch; a frame building is a rectangle of bays under a
// gabled roof with its ridge. The shape comes from the kernel, which expands each building's
// saved design; these are pure functions, so they can be tested without a renderer. A building's
// page (plan §2, core loop 3) splits the readout's words into labelled parts.

import { formatSimMinute } from "./format.js";
import type { BuildingInfo, HouseholdWealth, PersonBrief } from "./net/messages.js";

/** The stages a building is drawn in, in the order the legend lists them. */
export const BUILDING_LEGEND: { key: string; label: string; fill: number }[] = [
  { key: "marked", label: "ground marked out", fill: 0x4a3b2a },
  { key: "frame", label: "frame going up", fill: 0x8a6440 },
  { key: "walls", label: "walls going up", fill: 0xb89466 },
  { key: "roofed", label: "thatched roof", fill: 0xd6b25e },
  { key: "leaking", label: "leaking roof", fill: 0x7d6a3c },
  { key: "burning", label: "burning", fill: 0xe0532b },
  { key: "burnt", label: "burnt out", fill: 0x2e2722 },
  { key: "ruin", label: "ruin", fill: 0x5e564c },
];

/**
 * What a sound roof is coloured by: the walls under it, by the kernel's words for them (wire
 * 1.124). From above a roof is most of what shows, so it stands for the building. Thatch over
 * wattle keeps the roof's own colour; walls the observer has no colour for do too.
 */
export const WALL_LEGEND: { walls: string; fill: number }[] = [
  { walls: "wattle and daub", fill: 0xd6b25e },
  { walls: "rubble", fill: 0xaaa899 },
  { walls: "mud brick", fill: 0xc08a5a },
  { walls: "fired brick", fill: 0xb4523c },
  { walls: "steel frame", fill: 0x7f9db3 },
];

/** The mark over a building a works machine stands in: a wheel, a dynamo, a blast furnace. */
export const WORKS_MARK = 0x35c2c9;

/**
 * The later buildings ringed on the map under a roof of their own (slice B21), by their programs'
 * names in the kernel's content, with what the legend says of each. The colours are none of the
 * walls' or the stages'.
 */
export const PROGRAM_LEGEND: { program: string; label: string; fill: number }[] = [
  { program: "Works hall", label: "works hall: a wide floor for many hands", fill: 0xe58bd3 },
  { program: "Rooms", label: "rooms: storeys to live in and let", fill: 0x6fc46a },
  { program: "Power house", label: "power house: a floor for engines and dynamos", fill: 0x7a68e8 },
];

/** The colour of a sound roof over walls of `walls`. */
export function wallFill(walls: string): number {
  const by = (words: string) => WALL_LEGEND.find((w) => w.walls === words)?.fill;
  // A steel frame shows whatever its walls are of ("fired brick on a steel frame").
  return (walls.endsWith("steel frame") ? by("steel frame") : by(walls)) ?? FILLS.roofed!;
}

/** Height at which a building starts to be drawn darker, and at which it is darkest, metres. */
const SHADE_FROM_M = 5;
const SHADE_TO_M = 20;

/** How much darker than its colour a building `apexM` high is drawn, 0–0.45. */
export function heightShade(apexM: number): number {
  return 0.45 * Math.min(1, Math.max(0, (apexM - SHADE_FROM_M) / (SHADE_TO_M - SHADE_FROM_M)));
}

const FILLS: Record<string, number> = Object.fromEntries(
  BUILDING_LEGEND.map((e) => [e.key, e.fill]),
);

/** Stage indexes (civ-grammar `Stage`). */
const FRAME = 1;
const WALLS = 2;
const ROOF = 3;

/** Bits set in `n`. */
function bitCount(n: number): number {
  let c = 0;
  for (let v = n; v > 0; v >>>= 1) c += v & 1;
  return c;
}

/** "1 bay", "3 bays". */
function bays(n: number): string {
  return `${n} ${n === 1 ? "bay" : "bays"}`;
}

/**
 * A building in the map's readout: "hut of 38 m², room for 7: walls going up, 40% done", or for
 * a frame building its bays, a raised floor, storeys and lofts and its floor by use: "longhouse
 * of 3 bays, a loft over 1 bay, 50 m², room for 6, 13 m² to store: finished", "granary of 2
 * bays, raised on posts, 15 m², 15 m² to store", then what it shows of its condition and the
 * upkeep under way ("the thatch leaks; mending the covering, 40% done"), then what its
 * household keeps in it ("loft over 1 bay: 1.2 t of 1.9 t, mostly grain"), then how it was built
 * and what its builders' taste followed ("roof pitched 49°, walls 1.9 m to the eaves, after Bo's
 * hut"; M3b slice R). Its size shows whether its household built for more than live there (M3a
 * slice L: house size by wealth).
 */
export function buildingWords(b: BuildingInfo): string {
  // Wire 1.68: its fire first, while it burns or since it burnt out.
  const fire = b.fireWords ? `; ${b.fireWords}` : "";
  const shows = b.symptoms && b.state !== "ruin" ? `; ${b.symptoms}` : "";
  const upkeep = b.upkeep ? `; ${b.upkeep}` : "";
  const kept = b.stored ? `; ${b.stored}` : "";
  const style = b.style ? `; ${b.style}` : "";
  // Wire 1.87: why its household built it there.
  const site = b.site ? `; ${b.site}` : "";
  // Wire 1.103: its gas, connected to a main or a gasworks.
  const gas = b.gas ? `; ${b.gas}` : "";
  // Wire 1.106: the records kept in it.
  const records = b.records ? `; ${b.records}` : "";
  // Wire 1.107: its current, hooked up to a line or a station.
  const current = b.wire ? `; ${b.wire}` : "";
  // Wire 1.109: the road line its household keeps.
  const road = b.road ? `; ${b.road}` : "";
  return `${shapeWords(b)}: ${b.status}${fire}${shows}${upkeep}${kept}${style}${site}${gas}${records}${current}${road}`;
}

/** A building's program and shape: "hut of 30 m², room for 5", or a frame building's bays,
 * storeys, lofts and floor by use; a workshop's under its firm's name, "Wren's sickle workshop of
 * 2 bays", and with what the firm works in where that is no workshop, "Wren's sickle workshop, in
 * a works hall of 8 bays". */
export function shapeWords(b: BuildingInfo): string {
  const program = b.program.toLowerCase();
  const housed = program && program !== "workshop" ? `, in a ${program}` : "";
  const name = b.firmName ? `${b.firmName}${housed}` : program;
  if (b.grammar !== "frame") {
    const size = b.floorM2 > 0 ? ` of ${Math.round(b.floorM2)} m², room for ${b.sleeps}` : "";
    return `${name}${size}`;
  }
  const shape = [bays(b.bays)];
  if ((b.storageKg[0] ?? 0) > 0) shape.push("raised on posts");
  if (b.storeys > 1) shape.push(`${b.storeys} storeys`);
  const lofts = bitCount(b.loftBays);
  if (lofts > 0) shape.push(lofts === b.bays ? "a loft over every bay" : `a loft over ${bays(lofts)}`);
  const [living = 0, store = 0, work = 0] = b.floorByUse;
  const uses: string[] = [`${Math.round(b.floorM2)} m²`];
  if (living > 0) uses.push(`room for ${b.sleeps}`);
  if (store > 0) uses.push(`${Math.round(store)} m² to store`);
  if (work > 0) uses.push(`${b.workPlaces} ${b.workPlaces === 1 ? "place" : "places"} to work`);
  return `${name} of ${shape.join(", ")}, ${uses.join(", ")}`;
}

/** Whether `(x, y)` lies inside the polygon `poly` (even-odd rule). */
function inside(poly: readonly [number, number][], x: number, y: number): boolean {
  let hit = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i]!;
    const [xj, yj] = poly[j]!;
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) hit = !hit;
  }
  return hit;
}

/** Whether a point in metres lies under a building's roof: a frame's gabled roof, or within the
 * reach of a hut's cone. */
export function underRoof(b: BuildingInfo, x: number, y: number): boolean {
  if (b.roofOutline.length >= 3) return inside(b.roofOutline, x, y);
  return Math.hypot(x - b.x, y - b.y) <= b.roofRadiusM;
}

/** Share of a roof that leaks at which it is drawn as leaking. */
const LEAKING = 0.05;

/** Which legend entry a building is drawn as. */
export function buildingKey(b: BuildingInfo): string {
  if (b.state === "ruin") return "ruin";
  if (b.fire === "alight" || b.fire === "involved") return "burning";
  if (b.fire === "burnt") return "burnt";
  if (b.roofed) return b.leak >= LEAKING ? "leaking" : "roofed";
  if (b.stage >= WALLS) return "walls";
  if (b.stage === FRAME) return "frame";
  return "marked";
}

/** How a building is drawn: what of it stands, and how strongly each part shows. */
export interface BuildingLook {
  key: string;
  /** How many of its posts (or, while the foundation is dug, postholes) show. */
  posts: number;
  /** Colour of the posts or holes. */
  postFill: number;
  /** Opacity of the walls (0 = none yet). */
  wallAlpha: number;
  wallFill: number;
  /** Opacity of the thatch (0 = none yet). */
  roofAlpha: number;
  roofFill: number;
}

/** `a` moved toward `b` by `t` (0–1), channel by channel. */
function mix(a: number, b: number, t: number): number {
  const k = Math.min(1, Math.max(0, t));
  let out = 0;
  for (const shift of [16, 8, 0]) {
    const [x, y] = [(a >> shift) & 0xff, (b >> shift) & 0xff];
    out |= Math.round(x + (y - x) * k) << shift;
  }
  return out;
}

/** What a building's construction shows: holes dug as the foundation goes, posts once the frame
 * is up, walls as they are woven and daubed, and the thatch as it goes on. A roof darkens as it
 * leaks; a ruin is its posts and the trace of its walls. */
export function buildingLook(b: BuildingInfo): BuildingLook {
  const key = buildingKey(b);
  if (key === "ruin") {
    return {
      key,
      posts: b.posts.length,
      postFill: FILLS.ruin!,
      wallAlpha: 0.3,
      wallFill: FILLS.ruin!,
      roofAlpha: 0,
      roofFill: FILLS.ruin!,
    };
  }
  if (key === "burning") {
    // Its covering alight glows over the roof; fully involved, the whole of it burns.
    return {
      key,
      posts: b.posts.length,
      postFill: FILLS.burnt!,
      wallAlpha: 0.95,
      wallFill: FILLS.walls!,
      roofAlpha: 0.95,
      roofFill: b.fire === "involved" ? FILLS.burning! : mix(FILLS.roofed!, FILLS.burning!, 0.6),
    };
  }
  if (key === "burnt") {
    // The covering is gone: charred posts and what is left of the walls show.
    return {
      key,
      posts: b.posts.length,
      postFill: FILLS.burnt!,
      wallAlpha: 0.6,
      wallFill: FILLS.burnt!,
      roofAlpha: 0,
      roofFill: FILLS.burnt!,
    };
  }
  const all = b.posts.length;
  const done = Math.min(1, Math.max(0, b.progress));
  const posts = b.stage === 0 ? Math.round(all * done) : all;
  const wallAlpha = b.stage < WALLS ? 0 : b.stage === WALLS ? 0.35 + 0.6 * done : 0.95;
  const roofAlpha = b.roofed ? 0.95 : b.stage === ROOF ? 0.25 + 0.6 * done : 0;
  return {
    key,
    posts,
    postFill: b.stage === 0 ? FILLS.marked! : FILLS.frame!,
    wallAlpha,
    wallFill: FILLS.walls!,
    roofAlpha,
    roofFill: mix(mix(wallFill(b.walls), 0x1a1510, heightShade(b.apexM)), FILLS.leaking!, b.leak),
  };
}

/** How a mark is filled: colour and opacity. */
export interface Fill {
  color: number;
  alpha: number;
}

/** How a mark is outlined: colour, opacity and width in metres. */
export interface Stroke extends Fill {
  width: number;
}

/** One shape drawn for a building, in metres from the map's north-west corner. */
export type Mark =
  | { kind: "rect"; x: number; y: number; w: number; h: number; fill?: Fill; stroke?: Stroke }
  | { kind: "poly"; points: number[]; fill?: Fill; stroke?: Stroke }
  | { kind: "line"; from: [number, number]; to: [number, number]; fill?: Fill; stroke?: Stroke }
  | { kind: "circle"; x: number; y: number; r: number; fill?: Fill; stroke?: Stroke };

const PLOT_EDGE = 0xe8dcc0;
const EAVES = 0x6b5426;
const DOORWAY = 0x2b2117;

/**
 * What is drawn for a building, bottom first: its plot's edge; its roof once thatching starts, a
 * frame building's gabled roof with its ridge or a hut's cone; its walls' outline and its posts
 * until the thatch hides them; once roofed, the doorway as a dark notch at the eaves; and over the
 * middle of the roof a later building's ring and a works machine's diamond.
 */
export function buildingMarks(b: BuildingInfo): Mark[] {
  const look = buildingLook(b);
  const marks: Mark[] = [];
  if (b.plot) {
    const { x, y, w, h } = b.plot;
    marks.push({ kind: "rect", x, y, w, h, stroke: { width: 0.25, color: PLOT_EDGE, alpha: 0.5 } });
  }
  const gabled = b.roofOutline.length >= 3;
  if (look.roofAlpha > 0) {
    const fill = { color: look.roofFill, alpha: look.roofAlpha };
    const stroke = { width: 0.2, color: EAVES, alpha: look.roofAlpha };
    if (gabled) {
      // A gabled roof, its two slopes meeting at the ridge.
      marks.push({ kind: "poly", points: b.roofOutline.flat(), fill, stroke });
      const [r0, r1] = b.ridge;
      if (r0 && r1) {
        marks.push({ kind: "line", from: r0, to: r1, stroke: { ...stroke, width: 0.25 } });
      }
    } else {
      marks.push({ kind: "circle", x: b.x, y: b.y, r: b.roofRadiusM, fill, stroke });
    }
  }
  if (look.wallAlpha > 0 && b.outline.length > 2 && look.roofAlpha < 0.9) {
    marks.push({
      kind: "poly",
      points: b.outline.flat(),
      stroke: { width: 0.3, color: look.wallFill, alpha: look.wallAlpha },
    });
  }
  if (look.roofAlpha < 0.9) {
    for (const [x, y] of b.posts.slice(0, look.posts)) {
      marks.push({ kind: "circle", x, y, r: 0.15, fill: { color: look.postFill, alpha: 0.9 } });
    }
  }
  if (b.roofed) {
    // The doorway: just outside a frame building's door, at the eaves of a hut's cone.
    const [dx, dy] = [Math.cos(b.doorDir), Math.sin(b.doorDir)];
    const [x, y] = gabled
      ? [b.door[0] + dx * 0.3, b.door[1] + dy * 0.3]
      : [b.x + dx * b.roofRadiusM * 0.92, b.y + dy * b.roofRadiusM * 0.92];
    marks.push({ kind: "circle", x, y, r: 0.35, fill: { color: DOORWAY, alpha: 0.9 } });
  }
  // The middle of its roof tells what it is: a ring for a later building, a diamond for a machine.
  const r = Math.max(1, Math.min(2, b.roofRadiusM * 0.3));
  const later = PROGRAM_LEGEND.find((p) => p.program === b.program);
  if (later && b.roofed && b.state !== "ruin") {
    // Wide enough that a diamond stands inside it.
    marks.push({
      kind: "circle",
      x: b.x,
      y: b.y,
      r: r * 1.4,
      stroke: { width: 0.5, color: later.fill, alpha: 0.95 },
    });
  }
  if (b.works && b.state !== "ruin") {
    // A works machine stands in it (wire 1.124): a diamond over the middle of its roof.
    marks.push({
      kind: "poly",
      points: [b.x, b.y - r, b.x + r, b.y, b.x, b.y + r, b.x - r, b.y],
      fill: { color: WORKS_MARK, alpha: 0.95 },
      stroke: { width: 0.25, color: DOORWAY, alpha: 0.9 },
    });
  }
  return marks;
}

/** The building under a point in metres, if any: within its roof's reach, or on its plot while it
 * has no roof yet (the last drawn wins where they touch). */
export function buildingAt(
  buildings: readonly BuildingInfo[],
  x: number,
  y: number,
): BuildingInfo | null {
  for (let i = buildings.length - 1; i >= 0; i--) {
    const b = buildings[i]!;
    if (underRoof(b, x, y)) return b;
    const p = b.plot;
    if (p && x >= p.x && x < p.x + p.w && y >= p.y && y < p.y + p.h) return b;
  }
  return null;
}

/** What each labelled part of a building's page holds (plan §2, core loop 3). */
export type BuildingRowKey =
  | "status"
  | "begun"
  | "fire"
  | "condition"
  | "upkeep"
  | "stored"
  | "style"
  | "site"
  | "records"
  | "gas"
  | "current"
  | "road"
  | "walls"
  | "machines";

/** One labelled part of a building's page: the kernel's words under a label. */
export interface BuildingRow {
  key: BuildingRowKey;
  label: string;
  text: string;
}

/** `text` without a leading "Label: " the kernel already wrote, its first letter raised. */
function underLabel(text: string, label: string): string {
  const prefix = `${label}: `;
  const rest = text.startsWith(prefix) ? text.slice(prefix.length) : text;
  return rest.charAt(0).toUpperCase() + rest.slice(1);
}

/** A building's page title: its workshop's name, or its program ("Hut"). */
export function buildingTitle(b: BuildingInfo): string {
  const name = b.firmName || b.program || "Building";
  return name.charAt(0).toUpperCase() + name.slice(1);
}

/**
 * A building's readout split into labelled parts for its page (plan §2: "why this house is
 * stone"): how it stands, when it was begun, its fire, what shows of its condition, the upkeep
 * under way, what is kept in it, how it was built and whose taste it followed, why its household
 * built it there, the records kept in it, its gas, its current, the road line its household
 * keeps, what its walls are of and the machines that stand in it. Every text is the kernel's;
 * parts it leaves empty are left out. Nothing is decided here.
 */
export function buildingRows(b: BuildingInfo): BuildingRow[] {
  const rows: BuildingRow[] = [];
  const add = (key: BuildingRowKey, label: string, text: string) => {
    if (text) rows.push({ key, label, text: underLabel(text, label) });
  };
  add("status", "Status", b.state === "ruin" ? `a ruin; ${b.status}` : b.status);
  add("begun", "Begun", formatSimMinute(b.startedMinute));
  add("fire", "Fire", b.fireWords);
  add("condition", "Condition", b.state === "ruin" ? "" : b.symptoms);
  add("upkeep", "Upkeep", b.upkeep);
  add("stored", "Stored", b.stored);
  add("style", "Style", b.style);
  add("site", "Why here", b.site);
  add("records", "Records", b.records);
  add("gas", "Gas", b.gas);
  add("current", "Current", b.wire);
  add("road", "Road line", b.road);
  add("walls", "Walls", b.walls);
  add("machines", "Machines", b.machines);
  return rows;
}

/** A household's name as the wealth measures give it ("Wren's household"), or null where they do
 * not list it. */
export function householdName(
  households: readonly Pick<HouseholdWealth, "household" | "name">[],
  id: number,
): string | null {
  return households.find((h) => h.household === id)?.name || null;
}

/** Whom a household's link selects: its eldest member living on the map (the lowest id among
 * equals); null when nobody of it lives. */
export function householdMember(
  people: readonly Pick<PersonBrief, "id" | "household" | "ageYears">[],
  household: number,
): number | null {
  let best: { id: number; ageYears: number } | null = null;
  for (const p of people) {
    if (p.household !== household) continue;
    if (!best || p.ageYears > best.ageYears || (p.ageYears === best.ageYears && p.id < best.id)) {
      best = p;
    }
  }
  return best?.id ?? null;
}
