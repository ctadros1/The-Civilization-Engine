// The world map: a PixiJS scene in metres from the map's north-west corner.
//
// - A base texture covers the whole map at the finest level that fits in 1024² samples.
// - Zoomed in past the base texture's resolution, 256-cell detail tiles at full resolution are
//   fetched for the visible area and cached.
// - Rivers are vector polylines from the hydrography, drawn at their channel width but never
//   thinner than about a pixel.
// - Drag or arrow keys pan, the wheel or +/- zoom, 0 fits the map.
// - People are dots coloured by what they are doing, moved along their trips between snapshots;
//   a click selects one. Settlements show their hearth and name.
// - Fields are rectangles coloured by where they are in their year; the pointer readout names the
//   field under it.
// - Buildings show what their construction has reached: the plot, postholes and posts, the walls'
//   outline, and the thatch, from the shape the kernel expands; the readout names the one under
//   the pointer.
// - Worn ground shows as trodden earth, one texture a 64-cell tile, and the trails the kernel
//   traced through it as lines; the readout names a trail under the pointer.
// - Crossings over water show as their members laid from bank to bank, faint while being built
//   and dark once they gave way; the readout names the one under the pointer.
// - Wells show as their shafts, blue while water stands in them; springs flowing today as small
//   blue dots, and the places at the water's edge people drew at today as pale ones; the readout
//   names the one under the pointer, and the rivers' flow today over a river or lake.

import { Application, Container, Graphics, Sprite, Text, Texture } from "pixi.js";

import { buildingAt, buildingMarks, type Mark } from "../buildings.js";
import { homeAt, lensMarks, placeAt, type LensLayer } from "../coverage.js";
import { crossingAt, crossingEnds, crossingLook } from "../crossings.js";
import {
  currentAt,
  currentLook,
  lampAt,
  lampLook,
  lineLook,
  mainAt,
  mainLook,
  STATION_COLOUR,
  stationEnds,
  wayAt,
  wayLook,
} from "../ways.js";
import { vehicleAt, vehicleLook, vehiclePosition } from "../vehicles.js";
import {
  BUILT_COLOUR,
  OCCUPIED_COLOUR,
  PARCEL_COLOUR,
  RESERVED_COLOUR,
  planAt,
  planLook,
  type PlanLayer,
} from "../plans.js";
import { depositAt, depositLook } from "../deposits.js";
import { landAt, landKind, landLook } from "../land.js";
import { DITCH_COLOUR, PALISADE_COLOUR, changedTiles, detailTilesOver, earthworkAt, earthworkLook, sectorLook } from "../earthworks.js";
import { fieldAt, fieldLook } from "../fields.js";
import { nearestReach } from "../godtools.js";
import type { HostClient } from "../net/client.js";
import { TRAIL_COLOUR, pathAt, smoothed, trailLook, wornPixels } from "../paths.js";
import {
  BANK_COLOUR,
  MILL_COLOUR,
  SPRING_COLOUR,
  bankAt,
  millAt,
  springAt,
  tipAt,
  tipLook,
  wellAt,
  wellLook,
} from "../water.js";
import {
  RasterLayer,
  type ActivityInfo,
  type BankDrawInfo,
  type BuildingInfo,
  type Clock,
  type CoverageHome,
  type CoveragePlace,
  type CoverageInfo,
  type CrossingInfo,
  type CrossingsInfo,
  type CurrentLineInfo,
  type GasMainInfo,
  type StreetLampInfo,
  type WayInfo,
  type WaySegmentInfo,
  type WaysInfo,
  type VehicleInfo,
  type VehiclesInfo,
  type PlanInfo,
  type PlansInfo,
  type LandInfo,
  type LandPlot,
  type MillInfo,
  type TipInfo,
  type DepositInfo,
  type EarthworkInfo,
  type EarthworksInfo,
  type FieldInfo,
  type GoodInfo,
  type Hydrography,
  type PathsInfo,
  type Reach,
  type BandBrief,
  type Box,
  type PersonBrief,
  type SettlementBrief,
  type SpringInfo,
  type TripInfo,
  type WaterInfo,
  type WellInfo,
  type WorldInfo,
} from "../net/messages.js";
import {
  activityColour,
  estimateMinute,
  minuteArrivedAt,
  missingTrips,
  personPosition,
  pruneTrips,
} from "../people.js";
import { Dots, Picker, inView, spreadByGrid, type Point } from "./crowd.js";
import {
  WATER_LAKE,
  WATER_LAND,
  WATER_OCEAN,
  WATER_RIVER,
  baseLevel,
  classes,
  contourInterval,
  elevations,
  seasonKey,
  shade,
  type Season,
  type ShadeOptions,
} from "./shade.js";

export type MapState = "empty" | "loading" | "ready" | "error";

export interface MapStatus {
  state: MapState;
  message: string;
}

export interface PointerInfo {
  xM: number;
  yM: number;
  cellX: number;
  cellY: number;
  elevationM: number | null;
  water: "land" | "river" | "lake" | "ocean" | null;
  /** The field under the pointer, if any. */
  field: FieldInfo | null;
  /** The building under the pointer, if any. */
  building: BuildingInfo | null;
  /** The deposit under the pointer, if any (M3b slice Q). */
  deposit: DepositInfo | null;
  /** The earthwork under the pointer, if any (M3b slice Q). */
  earthwork: EarthworkInfo | null;
  /** The crossing under the pointer, if any (M5c slice AW). */
  crossing: CrossingInfo | null;
  /** The way under the pointer and the stretch of it, if any (M8b slice CM). */
  way: { way: WayInfo; segment: WaySegmentInfo } | null;
  /** The gas main and the street lamp under the pointer, if any (M10b slice DY). */
  main: GasMainInfo | null;
  lamp: StreetLampInfo | null;
  /** The line of current under the pointer, if any (M11a). */
  current: CurrentLineInfo | null;
  /** The boat or cart under the pointer, if any (M8b slice CP). */
  vehicle: VehicleInfo | null;
  /** The plan under the pointer and which of its layers, if any (M8c slice CT). */
  plan: { plan: PlanInfo; layer: PlanLayer } | null;
  /** The plot under the pointer on the land map, while it is shown (M8c slice CX). */
  land: LandPlot | null;
  /** The well, spring or place at the water's edge drawn at today under the pointer, if any, and
   * the rivers' flow today against their mean (null before the water is read; M6a slice AY). */
  well: WellInfo | null;
  spring: SpringInfo | null;
  bank: BankDrawInfo | null;
  flow: number | null;
  /** The water mill under the pointer, if any (M10a slice DR). */
  mill: MillInfo | null;
  /** The tip whose ground is under the pointer, if any (wire 1.113). */
  tip: TipInfo | null;
  /** The home under the pointer while a lens is shown, with what the lens reads of it (M6a slice
   * BB, step three). */
  home: CoverageHome | null;
  /** The crossing or gate under the pointer on the Traffic lens, if any (M8b slice CN). */
  place: CoveragePlace | null;
  /** The worn ground under the pointer, if any. */
  path: { wear: number; trail: boolean } | null;
}

/** A shaded raster region with the samples behind it. */
interface Patch {
  /** Sample grid origin, in level-0 cells. */
  cellX0: number;
  cellY0: number;
  level: number;
  sw: number;
  sh: number;
  elev: Float32Array;
  water: Uint8Array;
  sprite: Sprite;
  /** Metres per sample, for shading it again. */
  cellM: number;
  /** The samples the sprite shows, inside a margin kept for slopes; null for all of them. */
  crop: { x: number; y: number; w: number; h: number } | null;
}

interface TileSlot {
  patch: Patch | null;
  used: number;
}

/** Least time between shading the map again for a change of season, milliseconds. */
const RESHADE_MS = 2000;

/** The `crop` of `w`-wide RGBA pixels. */
function cropPixels(
  rgba: Uint8ClampedArray,
  w: number,
  crop: { x: number; y: number; w: number; h: number },
): Uint8ClampedArray {
  const out = new Uint8ClampedArray(crop.w * crop.h * 4);
  for (let y = 0; y < crop.h; y++) {
    const from = ((y + crop.y) * w + crop.x) * 4;
    out.set(rgba.subarray(from, from + crop.w * 4), y * crop.w * 4);
  }
  return out;
}

/** Closest zoom, screen pixels per metre. */
const MAX_PX_PER_M = 8;

const DETAIL_TILE = 256;
const MAX_DETAIL_TILES = 96;
const MAX_IN_FLIGHT = 4;
const RIVER_COLOUR = 0x3a74ad;
const HEARTH_COLOUR = 0xd9653b;
/** Screen radius of an adult's dot, pixels. */
const PERSON_PX = 4.5;
/** How close a click must be to a person to select them, pixels. */
const PICK_PX = 12;
/** People this far outside the view are still drawn, pixels: more than a dot with the ring round
 * the one selected. */
const VIEW_MARGIN_PX = 12;

/** Where everybody is drawn, worked out once and used by all that asks. */
interface Places {
  /** In the order of the people. */
  at: Point[];
  /** The minute and the zoom they were worked out for, and whether anybody is on a walk, so that
   * another minute moves them. */
  minute: number;
  scale: number;
  walking: boolean;
  /** Made when first asked for. */
  picker: Picker | null;
  byId: Map<number, Point> | null;
}

const WATER_NAMES: Record<number, PointerInfo["water"]> = {
  [WATER_LAND]: "land",
  [WATER_RIVER]: "river",
  [WATER_LAKE]: "lake",
  [WATER_OCEAN]: "ocean",
};

function texture(rgba: Uint8ClampedArray, w: number, h: number): Texture {
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("no 2D canvas");
  ctx.putImageData(new ImageData(rgba as Uint8ClampedArray<ArrayBuffer>, w, h), 0, 0);
  const tex = Texture.from(canvas, true);
  tex.source.scaleMode = "linear";
  return tex;
}

/** Draws one of a building's marks: its shape, then its fill and its outline. */
function drawMark(g: Graphics, m: Mark): void {
  switch (m.kind) {
    case "rect":
      g.rect(m.x, m.y, m.w, m.h);
      break;
    case "poly":
      g.poly(m.points, true);
      break;
    case "line":
      g.moveTo(m.from[0], m.from[1]).lineTo(m.to[0], m.to[1]);
      break;
    case "circle":
      g.circle(m.x, m.y, m.r);
      break;
  }
  if (m.fill) g.fill(m.fill);
  if (m.stroke) g.stroke(m.stroke);
}

/** The colour bands are drawn in (wire 1.74). */
const BAND_COLOUR = 0xd9534f;

export class MapView {
  private app: Application | null = null;
  private readonly world = new Container();
  private readonly terrain = new Container();
  private readonly detail = new Container();
  private readonly rivers = new Graphics();
  private client: HostClient | null = null;
  private info: WorldInfo | null = null;
  private base: Patch | null = null;
  private hydro: Hydrography | null = null;
  private tiles = new Map<string, TileSlot>();
  private inFlight = 0;
  private generation = 0;
  private cameraChanged = true;
  private riverScale = 0;
  private riversVisible = true;
  private lastPointer: { x: number; y: number } | null = null;
  private shadeOptions: ShadeOptions | null = null;
  private season: Season | null = null;
  /** The season the map was last shaded for, and when. */
  private seasonShown = "";
  private seasonShownAt = -Infinity;
  private seasonTimer: ReturnType<typeof setTimeout> | null = null;
  private readonly fieldsLayer = new Graphics();
  private fields: FieldInfo[] = [];
  private readonly buildingsLayer = new Graphics();
  private buildings: BuildingInfo[] = [];
  private readonly depositsLayer = new Graphics();
  private deposits: DepositInfo[] = [];
  private readonly earthworksLayer = new Graphics();
  private earthworks: EarthworkInfo[] = [];
  private readonly waysLayer = new Graphics();
  private ways: WayInfo[] = [];
  private mains: GasMainInfo[] = [];
  private lamps: StreetLampInfo[] = [];
  private currents: CurrentLineInfo[] = [];
  private vehicles: VehicleInfo[] = [];
  private wayScale = 0;
  private readonly plansLayer = new Graphics();
  private plans: PlanInfo[] = [];
  private planScale = 0;
  private readonly landLayer = new Graphics();
  private land: LandPlot[] = [];
  private landScale = 0;
  private readonly crossingsLayer = new Graphics();
  private crossings: CrossingInfo[] = [];
  private crossingScale = 0;
  private readonly waterLayer = new Graphics();
  private water: WaterInfo | null = null;
  private waterScale = 0;
  private readonly lensLayer = new Graphics();
  private lens: CoverageInfo | null = null;
  private lensLayerShown: LensLayer = "";
  private lensScale = 0;
  /** Each changed ground tile's revision as last drawn, by index. */
  private groundSeen = new Map<number, number>();
  private readonly wornLayer = new Container();
  private readonly trailsLayer = new Graphics();
  private paths: PathsInfo | null = null;
  private trailScale = 0;
  private readonly settlementLayer = new Container();
  /** Boats, carts and bands, beneath the people's dots; and the ring round the one selected. */
  private readonly peopleLayer = new Graphics();
  private readonly dots = new Dots(() => this.app?.renderer.resolution ?? 1, PERSON_PX);
  private readonly selectionLayer = new Graphics();
  private places: Places | null = null;
  private people: PersonBrief[] = [];
  private bands: BandBrief[] = [];
  private settlements: SettlementBrief[] = [];
  private settlementsKey = "";
  private clock: Clock | null = null;
  private clockAt = 0;
  /** The speed the world is really lived at, where the host tells it. */
  private achievedSpeed: number | null = null;
  private trips = new Map<number, TripInfo>();
  private tripsInFlight = false;
  private colours: number[] = [];
  private selected: number | null = null;
  private followId: number | null = null;

  status: MapStatus = { state: "empty", message: "" };
  onStatus: (status: MapStatus) => void = () => {};
  onPointer: (info: PointerInfo | null) => void = () => {};
  onCamera: () => void = () => {};
  /** A click on the map: the person under it, or null for empty ground. */
  onSelect: (id: number | null) => void = () => {};
  /** A click on a building with nobody under the pointer (plan §2, core loop 3). */
  onBuilding: (building: BuildingInfo) => void = () => {};
  /** The viewer moved the camera themselves: dragged, panned with a key or fitted the map. */
  onUserMove: () => void = () => {};
  /** A click on the map while placing (see `setPlacing`): where, metres. */
  onPlace: (xM: number, yM: number) => void = () => {};
  private placing = false;

  /** Creates the renderer inside `el`. Throws when the browser cannot render (no WebGL). */
  async mount(el: HTMLElement): Promise<void> {
    const app = new Application();
    await app.init({
      resizeTo: el,
      background: "#1a1e22",
      antialias: true,
      autoDensity: true,
      resolution: Math.min(window.devicePixelRatio || 1, 2),
    });
    this.app = app;
    el.appendChild(app.canvas);
    this.world.addChild(
      this.terrain,
      this.detail,
      this.wornLayer,
      this.trailsLayer,
      this.waysLayer,
      this.landLayer,
      this.plansLayer,
      this.rivers,
      this.fieldsLayer,
      this.depositsLayer,
      this.earthworksLayer,
      this.crossingsLayer,
      this.waterLayer,
      this.buildingsLayer,
      this.settlementLayer,
      this.peopleLayer,
      this.dots.layer,
      this.selectionLayer,
      this.lensLayer,
    );
    app.stage.addChild(this.world);
    this.attachInput(app.canvas);
    app.renderer.on("resize", () => {
      this.cameraChanged = true;
    });
    app.ticker.add(() => this.frame());
  }

  get scale(): number {
    return this.world.scale.x;
  }

  private setStatus(state: MapState, message = ""): void {
    this.status = { state, message };
    this.onStatus(this.status);
  }

  private cellM(): number {
    return this.info?.cellSizeM ?? 8;
  }

  /** Removes the current world from the map. */
  clear(): void {
    this.generation++;
    for (const child of [...this.terrain.children, ...this.detail.children]) {
      child.destroy({ texture: true, textureSource: true });
    }
    this.terrain.removeChildren();
    this.detail.removeChildren();
    this.rivers.clear();
    this.tiles.clear();
    this.base = null;
    this.hydro = null;
    this.info = null;
    this.inFlight = 0;
    this.people = [];
    this.places = null;
    this.bands = [];
    this.settlements = [];
    this.settlementsKey = "";
    for (const child of this.settlementLayer.removeChildren()) child.destroy();
    this.fields = [];
    this.fieldsLayer.clear();
    this.buildings = [];
    this.buildingsLayer.clear();
    this.earthworks = [];
    this.earthworksLayer.clear();
    this.crossings = [];
    this.crossingsLayer.clear();
    this.ways = [];
    this.mains = [];
    this.lamps = [];
    this.currents = [];
    this.waysLayer.clear();
    this.plans = [];
    this.plansLayer.clear();
    this.land = [];
    this.landLayer.clear();
    this.vehicles = [];
    this.water = null;
    this.waterLayer.clear();
    this.lens = null;
    this.lensLayer.clear();
    this.groundSeen.clear();
    this.setPaths(null);
    this.trips.clear();
    this.drawPeople();
    this.clock = null;
    this.setStatus("empty");
  }

  /** The activity catalogue, for dot colours. */
  setActivities(activities: ActivityInfo[]): void {
    this.colours = activities.map((a) => activityColour(a));
  }

  /** The people, settlements and clock of the latest snapshot, and the speed really achieved. */
  setPeople(
    people: PersonBrief[],
    settlements: SettlementBrief[],
    clock: Clock | null,
    bands: BandBrief[] = [],
    achievedSpeed: number | null = null,
  ): void {
    this.bands = bands;
    this.clockAt = minuteArrivedAt(this.clock, this.clockAt, clock, performance.now());
    this.clock = clock;
    this.achievedSpeed = achievedSpeed;
    this.showPeople(people);
    const key = JSON.stringify(settlements.map((s) => [s.id, s.name, s.population]));
    if (key !== this.settlementsKey) {
      this.settlementsKey = key;
      this.settlements = settlements;
      this.drawSettlements();
    }
  }

  /** The people alone, where the viewer's own ask brings them between two snapshots. */
  showPeople(people: PersonBrief[]): void {
    this.people = people;
    this.places = null;
    pruneTrips(people, this.trips);
    void this.fetchTrips();
  }

  /** The rectangle of the map on screen, metres; null while no map is shown. */
  viewBox(): Box | null {
    const { app, scale } = this;
    if (!app || !this.info || !(scale > 0)) return null;
    const { x, y } = this.camera();
    const [x0, y0] = [-x / scale, -y / scale];
    return { x0, y0, x1: x0 + app.screen.width / scale, y1: y0 + app.screen.height / scale };
  }

  /** Tells again what is under the pointer, if it is on the map. */
  readPointer(): void {
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** The fields, as the host last listed them. */
  setFields(fields: FieldInfo[]): void {
    this.fields = fields;
    const g = this.fieldsLayer;
    g.clear();
    for (const f of fields) {
      const look = fieldLook(f);
      g.rect(f.x, f.y, f.w, f.h).fill({ color: look.fill, alpha: look.alpha });
    }
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** The deposits, as the host last listed them: known ones solid, unfound ones faint. */
  setDeposits(deposits: DepositInfo[], goods: GoodInfo[]): void {
    this.deposits = deposits;
    const g = this.depositsLayer;
    g.clear();
    for (const d of deposits) {
      const look = depositLook(d, goods);
      g.circle(d.x, d.y, d.radiusM).fill({ color: look.colour, alpha: look.alpha });
      if (look.outline) g.circle(d.x, d.y, d.radiusM).stroke({ width: 1, color: look.colour, alpha: 0.6 });
    }
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** The earthworks, as the host last listed them (null for none): each platform drawn as bare
   * earth over its plot, and the map read again where the ground under it has changed. */
  setEarthworks(info: EarthworksInfo | null): void {
    this.earthworks = info?.works ?? [];
    const g = this.earthworksLayer;
    g.clear();
    for (const w of this.earthworks) {
      const look = earthworkLook(w);
      if (w.bank) {
        g.moveTo(w.bank.ax, w.bank.ay).lineTo(w.bank.bx, w.bank.by).stroke({ width: 1.5, color: look.colour, alpha: w.bank.breached ? 0.3 : 0.9 });
        continue;
      }
      // An irrigation ditch (wire 1.73): its line, solid while its intake is open, faint while
      // it is shut or still being dug.
      if (w.ditch) {
        const shown = w.ditch.open ? 0.9 : 0.25 + 0.35 * Math.min(1, Math.max(0, w.done));
        g.moveTo(w.ditch.ax, w.ditch.ay).lineTo(w.ditch.bx, w.ditch.by).stroke({ width: 1, color: DITCH_COLOUR, alpha: shown });
        continue;
      }
      // A stretch of an enclosure's palisade (wire 1.75): its line, by its state and gate.
      if (w.sector) {
        const s = sectorLook(w.sector);
        g.moveTo(w.sector.ax, w.sector.ay).lineTo(w.sector.bx, w.sector.by).stroke({ width: s.width, color: PALISADE_COLOUR, alpha: s.alpha });
        continue;
      }
      g.rect(w.x, w.y, w.w, w.h).fill({ color: look.colour, alpha: look.alpha });
      g.rect(w.x, w.y, w.w, w.h).stroke({ width: 0.3, color: look.colour, alpha: look.outlineAlpha });
    }
    if (info) {
      for (const index of changedTiles(this.groundSeen, info)) {
        for (const key of detailTilesOver(index, info.tileCells, info.tilesX, DETAIL_TILE)) {
          const slot = this.tiles.get(key);
          if (!slot) continue;
          slot.patch?.sprite.destroy({ texture: true, textureSource: true });
          this.tiles.delete(key);
          this.cameraChanged = true;
        }
      }
      this.groundSeen = new Map(info.tiles.map((t) => [t.index, t.rev]));
    } else {
      this.groundSeen.clear();
    }
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** The boats and carts, as the host last listed them (null for none). They are drawn with the
   * people, each frame, so one out moves with whoever has it. */
  setVehicles(info: VehiclesInfo | null): void {
    this.vehicles = info?.vehicles ?? [];
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** Where each person is drawn now, metres, by their id. */
  private positionsById(): Map<number, Point> {
    const places = this.drawnPlaces();
    return (places.byId ??= new Map(this.people.map((p, i) => [p.id, places.at[i]!])));
  }

  /** Each boat as a hull about 6 m long, each cart as a box on two wheels about 2 m long, each
   * wagon as a box on four wheels about 3 m long, and each engine, on rails or on the road, as an
   * iron box on four wheels with its chimney, never smaller than a few pixels, where it stands,
   * beside whoever has it out, or where its run has it along the line. */
  private drawVehicles(g: Graphics, positions: Map<number, [number, number]>, pxM: number): void {
    for (const v of this.vehicles) {
      const [x, y] = vehiclePosition(v, positions);
      const look = vehicleLook(v);
      if (look.boat) {
        const half = Math.max(3, 5 * pxM);
        const beam = Math.max(0.5, 1.6 * pxM);
        g.poly([x - half, y, x - half * 0.6, y - beam, x + half * 0.6, y - beam, x + half, y, x + half * 0.6, y + beam, x - half * 0.6, y + beam])
          .fill({ color: look.colour, alpha: look.alpha })
          .stroke({ width: pxM, color: 0x14181b, alpha: 0.8 * look.alpha });
      } else if (look.engine) {
        const half = Math.max(1.5, 5 * pxM);
        const tall = Math.max(0.6, 2.4 * pxM);
        g.rect(x - half, y - tall, 2 * half, 2 * tall)
          .fill({ color: look.colour, alpha: look.alpha })
          .stroke({ width: pxM, color: 0x14181b, alpha: 0.8 * look.alpha });
        for (const dx of [-half * 0.6, half * 0.6]) {
          for (const dy of [-tall, tall]) {
            g.circle(x + dx, y + dy, Math.max(0.3, 1.2 * pxM)).fill({ color: 0x14181b, alpha: look.alpha });
          }
        }
        // Its chimney at the front, and a wisp of steam while it runs.
        g.circle(x + half * 0.55, y, Math.max(0.4, 0.9 * pxM)).fill({ color: 0x0b0d0e, alpha: look.alpha });
        if (v.run === 2 || (v.mode === 1 && v.outWith !== 0)) {
          g.circle(x + half * 0.55, y - 2.5 * tall, Math.max(0.6, 1.6 * pxM)).fill({ color: 0xe8ecef, alpha: 0.6 });
        }
      } else if (look.wagon) {
        const half = Math.max(1.5, 4.5 * pxM);
        const tall = Math.max(0.6, 2.6 * pxM);
        g.rect(x - half, y - tall, 2 * half, 2 * tall)
          .fill({ color: look.colour, alpha: look.alpha })
          .stroke({ width: pxM, color: 0x14181b, alpha: 0.8 * look.alpha });
        for (const dx of [-half * 0.6, half * 0.6]) {
          for (const dy of [-tall, tall]) {
            g.circle(x + dx, y + dy, Math.max(0.3, 1.1 * pxM)).fill({ color: 0x2b2118, alpha: look.alpha });
          }
        }
      } else {
        const half = Math.max(1, 3.5 * pxM);
        const tall = Math.max(0.5, 2.2 * pxM);
        g.rect(x - half, y - tall, 2 * half, 2 * tall)
          .fill({ color: look.colour, alpha: look.alpha })
          .stroke({ width: pxM, color: 0x14181b, alpha: 0.8 * look.alpha });
        for (const dx of [-half * 0.55, half * 0.55]) {
          g.circle(x + dx, y + tall, Math.max(0.3, 1.2 * pxM)).fill({ color: 0x2b2118, alpha: look.alpha });
        }
      }
    }
  }

  /** The ways people have worked on, as the host last listed them (null for none). */
  setWays(info: WaysInfo | null): void {
    this.ways = info?.ways ?? [];
    this.mains = info?.mains ?? [];
    this.lamps = info?.lamps ?? [];
    this.currents = info?.currents ?? [];
    this.drawWays();
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** Each stretch of a way along its centre line at its usable width, never thinner than about two
   * pixels, so a lane shows at any zoom. A line of track is drawn as its bed, with two rails at its
   * gauge once it is all laid. Over them, each gas main along its route, never thinner than a pixel,
   * and each street lamp as a dot, haloed while it burns (M10b slice DY); and each line of current
   * along its route (M11a). */
  private drawWays(): void {
    const g = this.waysLayer;
    g.clear();
    this.wayScale = this.scale;
    const pxM = 1 / Math.max(this.scale, 1e-6);
    for (const w of this.ways) {
      for (const s of w.segments) {
        const [first, ...rest] = s.points;
        if (!first) continue;
        const trace = (): void => {
          g.moveTo(first[0], first[1]);
          if (rest.length === 0) g.lineTo(first[0] + 0.01, first[1]);
          for (const [x, y] of rest) g.lineTo(x, y);
        };
        if (w.gaugeM > 0) {
          const line = lineLook(w, s);
          trace();
          g.stroke({ width: Math.max(line.widthM, 2 * pxM), color: line.colour, alpha: line.alpha, cap: "round", join: "round" });
          if (line.gaugeM !== null) {
            // The rails: a stroke at the gauge's outer edges, its middle drawn over in the bed's
            // colour, leaving two lines at least a pixel wide.
            const rail = Math.max(0.12, pxM);
            const outer = Math.max(line.gaugeM + rail, 3 * pxM);
            trace();
            g.stroke({ width: outer, color: line.railColour, alpha: 0.9, cap: "butt", join: "round" });
            trace();
            g.stroke({ width: Math.max(outer - 2 * rail, pxM), color: line.colour, alpha: 1, cap: "butt", join: "round" });
          }
          continue;
        }
        const look = wayLook(s, w.rank);
        trace();
        g.stroke({ width: Math.max(look.widthM, 2 * pxM), color: look.colour, alpha: look.alpha, cap: "round", join: "round" });
      }
      // A line's stations, once open (M10b slice DX): a square at each end, never smaller than a
      // few pixels.
      const side = Math.max(3, 6 * pxM);
      for (const [x, y] of stationEnds(w)) {
        g.rect(x - side / 2, y - side / 2, side, side);
        g.fill({ color: STATION_COLOUR, alpha: 0.95 });
      }
    }
    for (const m of this.mains) {
      const [first, ...rest] = m.points;
      if (!first) continue;
      const look = mainLook(m);
      g.moveTo(first[0], first[1]);
      if (rest.length === 0) g.lineTo(first[0] + 0.01, first[1]);
      for (const [x, y] of rest) g.lineTo(x, y);
      g.stroke({ width: Math.max(look.widthM, pxM), color: look.colour, alpha: look.alpha, cap: "round", join: "round" });
    }
    for (const c of this.currents) {
      const [first, ...rest] = c.points;
      if (!first || rest.length === 0) continue;
      const look = currentLook(c);
      g.moveTo(first[0], first[1]);
      for (const [x, y] of rest) g.lineTo(x, y);
      g.stroke({ width: Math.max(look.widthM, pxM), color: look.colour, alpha: look.alpha, cap: "round", join: "round" });
    }
    for (const l of this.lamps) {
      const look = lampLook(l);
      if (look.haloM > 0) {
        g.circle(l.x, l.y, Math.max(look.haloM, 4 * pxM));
        g.fill({ color: look.colour, alpha: 0.18 });
      }
      g.circle(l.x, l.y, Math.max(0.4, 1.5 * pxM));
      g.fill({ color: look.colour, alpha: 0.95 });
    }
  }

  /** The plans put forward or in force, as the host last listed them (null for none). */
  setPlans(info: PlansInfo | null): void {
    this.plans = info?.plans ?? [];
    this.drawPlans();
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** Each plan in its three layers (research 10-04 §6.1): its parcels outlined and its streets and
   * square tinted; the reserved ground a way already runs over outlined in grey; and the plot of
   * each building on reserved ground ringed in red. One put forward is drawn fainter than one in
   * force; lines are never thinner than about a pixel. */
  private drawPlans(): void {
    const g = this.plansLayer;
    g.clear();
    this.planScale = this.scale;
    const pxM = 1 / Math.max(this.scale, 1e-6);
    for (const p of this.plans) {
      const look = planLook(p);
      for (const r of p.parcels) {
        g.rect(r.x, r.y, r.w, r.h).stroke({ width: Math.max(0.3, pxM), color: PARCEL_COLOUR, alpha: look.parcelAlpha });
      }
      for (const r of [...p.streets, ...p.sites]) {
        g.rect(r.x, r.y, r.w, r.h).fill({ color: RESERVED_COLOUR, alpha: look.reservedAlpha });
      }
      for (const r of p.built) {
        g.rect(r.x, r.y, r.w, r.h).stroke({ width: Math.max(0.6, 1.5 * pxM), color: BUILT_COLOUR, alpha: look.lineAlpha });
      }
      for (const r of p.occupied) {
        const pad = 2 * pxM;
        g.rect(r.x - pad, r.y - pad, r.w + 2 * pad, r.h + 2 * pad).stroke({
          width: Math.max(0.8, 2 * pxM),
          color: OCCUPIED_COLOUR,
          alpha: look.lineAlpha,
        });
      }
    }
  }

  /** The land map, as the host last listed it (null to hide it: M8c slice CX). */
  setLand(info: LandInfo | null): void {
    this.land = info?.plots ?? [];
    this.drawLand();
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** Each plot labelled by what is recorded of it (ADR-0030 §1): paid for in brown, reckoned in
   * green deeper as it saved more, nothing recorded only outlined; lines never thinner than about
   * a pixel. */
  private drawLand(): void {
    const g = this.landLayer;
    g.clear();
    this.landScale = this.scale;
    const pxM = 1 / Math.max(this.scale, 1e-6);
    const most = this.land.reduce((m, p) => Math.max(m, p.reckonedH), 0);
    for (const p of this.land) {
      const look = landLook(p, most);
      const r = p.rect;
      if (look.fill > 0) g.rect(r.x, r.y, r.w, r.h).fill({ color: look.colour, alpha: look.fill });
      g.rect(r.x, r.y, r.w, r.h).stroke({ width: Math.max(0.3, pxM), color: look.colour, alpha: 0.8 });
    }
  }

  /** The crossings over water, as the host last listed them (null for none). */
  setCrossings(info: CrossingsInfo | null): void {
    this.crossings = info?.crossings ?? [];
    this.drawCrossings();
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** Each crossing's members as a bar from bank to bank, never thinner than about two pixels so a
   * log over a brook shows at any zoom. */
  private drawCrossings(): void {
    const g = this.crossingsLayer;
    g.clear();
    this.crossingScale = this.scale;
    const pxM = 1 / Math.max(this.scale, 1e-6);
    for (const c of this.crossings) {
      const look = crossingLook(c);
      const [x0, y0, x1, y1] = crossingEnds(c);
      g.moveTo(x0, y0);
      g.lineTo(x1, y1);
      g.stroke({ width: Math.max(look.widthM, 2.2 * pxM), color: look.colour, alpha: look.alpha, cap: "butt" });
    }
  }

  /** The wells, springs and places drawn at today, as the host last listed them (null for none). */
  setWater(info: WaterInfo | null): void {
    this.water = info;
    this.drawWater();
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** Each well as its shaft, never smaller than about two pixels across; each spring and each
   * place drawn at as a dot about three pixels across, those drawn at more widely. */
  private drawWater(): void {
    const g = this.waterLayer;
    g.clear();
    this.waterScale = this.scale;
    const water = this.water;
    if (!water) return;
    const pxM = 1 / Math.max(this.scale, 1e-6);
    // A tip's ground (wire 1.113): a faint square under everything else drawn here, stronger
    // while refuse lies open on it, with its edge a pixel wide.
    for (const t of water.tips) {
      const look = tipLook(t);
      g.rect(t.x - t.wM / 2, t.y - t.hM / 2, t.wM, t.hM);
      g.fill({ color: look.colour, alpha: look.fill });
      g.rect(t.x - t.wM / 2, t.y - t.hM / 2, t.wM, t.hM).stroke({ width: pxM, color: look.colour, alpha: look.edge });
    }
    for (const b of water.banks) {
      g.circle(b.x, b.y, (1.2 + Math.min(2, Math.sqrt(b.trips) / 4)) * pxM);
      g.fill({ color: BANK_COLOUR, alpha: 0.7 });
    }
    for (const s of water.springs) {
      g.circle(s.x, s.y, 1.6 * pxM);
      g.fill({ color: SPRING_COLOUR, alpha: s.drawnL > 0 ? 0.95 : 0.6 });
    }
    for (const w of water.wells) {
      const look = wellLook(w);
      g.circle(w.x, w.y, Math.max(look.radiusM, 1.1 * pxM));
      g.fill({ color: look.colour, alpha: look.alpha });
    }
    // A water mill's wheel (M10a slice DR): a square about four pixels across, faint while its
    // headrace is still being dug.
    for (const m of water.mills) {
      const half = Math.max(2, 2 * pxM);
      g.rect(m.x - half, m.y - half, 2 * half, 2 * half);
      g.fill({ color: MILL_COLOUR, alpha: m.dug ? 0.95 : 0.45 });
    }
  }

  /** The lens shown over the homes (the Water lens's `layer`), or none (M6a slice BB, step three). */
  setLens(info: CoverageInfo | null, layer: LensLayer): void {
    this.lens = layer ? info : null;
    this.lensLayerShown = layer;
    this.drawLens();
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** Each home as a disc about eight pixels across, over the people (hollow where the lens has
   * nothing for it), and
   * each line from a home to a source at least a pixel wide. */
  private drawLens(): void {
    const g = this.lensLayer;
    g.clear();
    this.lensScale = this.scale;
    if (!this.lens) return;
    const pxM = 1 / Math.max(this.scale, 1e-6);
    const marks = lensMarks(this.lens, this.lensLayerShown);
    for (const m of marks) {
      if (m.type !== "line") continue;
      g.moveTo(m.x0, m.y0);
      g.lineTo(m.x1, m.y1);
      g.stroke({ width: m.weight * pxM, color: m.colour, alpha: m.alpha });
    }
    for (const m of marks) {
      if (m.type !== "home") continue;
      g.circle(m.x, m.y, 4 * pxM);
      if (m.hollow) {
        g.stroke({ width: 1.5 * pxM, color: m.colour, alpha: 0.95 });
      } else {
        g.fill({ color: m.colour, alpha: 0.95 });
        g.stroke({ width: 0.75 * pxM, color: 0x1a1e22, alpha: 0.8 });
      }
    }
  }

  /** The building under a point in metres, if any (the fire tool's target, M6b slice BC). */
  buildingUnder(xM: number, yM: number): BuildingInfo | null {
    return buildingAt(this.buildings, xM, yM);
  }

  /** The deposit under a point in metres, if any (the removal tool's target, wire 1.117). */
  depositUnder(xM: number, yM: number): DepositInfo | null {
    return depositAt(this.deposits, xM, yM);
  }

  /** Whether a pit is dug on deposit `id`, as the host last listed the earthworks (wire 1.21). */
  pitOn(id: number): boolean {
    return this.earthworks.some((w) => w.kind === 1 && w.deposit === id);
  }

  /** The river reach whose line passes nearest a point in metres, within a dozen pixels or 50 m
   * (the river tool's target, wire 1.69). */
  reachNear(xM: number, yM: number): Reach | null {
    if (!this.hydro) return null;
    return nearestReach(this.hydro.reaches, xM, yM, Math.max(50, 12 / this.scale));
  }

  /** The rivers' flow today against their mean, null when not read. */
  riverFlow(): number | null {
    return this.water?.flow ?? null;
  }

  /** The buildings, as the host last listed them. */
  setBuildings(buildings: BuildingInfo[]): void {
    this.buildings = buildings;
    const g = this.buildingsLayer;
    g.clear();
    for (const b of buildings) {
      for (const m of buildingMarks(b)) drawMark(g, m);
    }
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  /** The worn ground and the trails, as the host last surveyed them (null for none). */
  setPaths(paths: PathsInfo | null): void {
    this.paths = paths;
    for (const child of this.wornLayer.removeChildren()) {
      child.destroy({ texture: true, textureSource: true });
    }
    if (paths && paths.tileCells > 0) {
      const tc = paths.tileCells;
      const sideM = tc * this.cellM();
      for (const tile of paths.worn) {
        const sprite = new Sprite(texture(wornPixels(tile, tc), tc, tc));
        sprite.x = (tile.index % paths.tilesX) * sideM;
        sprite.y = Math.floor(tile.index / paths.tilesX) * sideM;
        sprite.width = sideM;
        sprite.height = sideM;
        this.wornLayer.addChild(sprite);
      }
    }
    this.drawTrails();
    if (this.lastPointer) this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
  }

  private drawTrails(): void {
    const g = this.trailsLayer;
    g.clear();
    this.trailScale = this.scale;
    if (!this.paths) return;
    const pxM = 1 / Math.max(this.scale, 1e-6);
    for (const t of this.paths.trails) {
      const p = smoothed(t.points);
      if (p.length < 2) continue;
      const look = trailLook(t);
      g.moveTo(p[0]![0], p[0]![1]);
      for (let k = 1; k < p.length; k++) g.lineTo(p[k]![0], p[k]![1]);
      g.stroke({
        width: Math.max(look.widthM, 1.6 * pxM),
        color: TRAIL_COLOUR,
        alpha: look.alpha,
        cap: "round",
        join: "round",
      });
    }
  }

  /** While placing, a click on the map is a place (`onPlace`) rather than a selection. */
  setPlacing(on: boolean): void {
    this.placing = on;
    this.app?.canvas.classList.toggle("placing", on);
  }

  /** Marks a person as selected (or nobody). */
  setSelected(id: number | null): void {
    this.selected = id;
  }

  /** Keeps person `id` at the centre of the view, where they are drawn each frame, at the zoom
   * the viewer chose; null stops. */
  setFollowing(id: number | null): void {
    this.followId = id;
    this.cameraChanged = true;
  }

  /** Centres the view on the person followed, where they are drawn now. */
  private keepFollowed(): void {
    const app = this.app;
    if (this.followId === null || !app) return;
    const i = this.people.findIndex((p) => p.id === this.followId);
    if (i < 0) return;
    const [x, y] = this.drawnPlaces().at[i]!;
    const s = this.scale;
    const wx = app.screen.width / 2 - x * s;
    const wy = app.screen.height / 2 - y * s;
    if (Math.abs(wx - this.world.x) < 0.25 && Math.abs(wy - this.world.y) < 0.25) return;
    this.world.position.set(wx, wy);
    this.clampPosition();
    this.cameraChanged = true;
  }

  private async fetchTrips(): Promise<void> {
    const client = this.client;
    if (this.tripsInFlight || !client) return;
    const wanted = missingTrips(this.people, this.trips).slice(0, 256);
    if (wanted.length === 0) return;
    const generation = this.generation;
    this.tripsInFlight = true;
    try {
      const trips = await client.trips(wanted);
      if (generation !== this.generation) return;
      for (const trip of trips) this.trips.set(trip.id, trip);
      this.places = null;
    } catch (e) {
      console.warn(`tce: trips could not be loaded: ${String(e)}`);
    } finally {
      this.tripsInFlight = false;
    }
  }

  /** The simulation minute being drawn. */
  private minuteNow(): number {
    return this.clock
      ? estimateMinute(this.clock, this.clockAt, performance.now(), this.achievedSpeed)
      : 0;
  }

  private drawSettlements(): void {
    for (const child of this.settlementLayer.removeChildren()) child.destroy();
    for (const s of this.settlements) {
      const marker = new Container();
      marker.position.set(s.x, s.y);
      const hearth = new Graphics();
      hearth.circle(0, 0, 5).fill({ color: HEARTH_COLOUR }).stroke({ width: 1.5, color: 0x1a1e22 });
      const label = new Text({
        text: `${s.name} · ${s.population}`,
        style: {
          fontFamily: "system-ui, sans-serif",
          fontSize: 13,
          fill: 0xf3eee6,
          stroke: { color: 0x1a1e22, width: 3 },
        },
      });
      label.anchor.set(0.5, 1.6);
      marker.addChild(hearth, label);
      this.settlementLayer.addChild(marker);
    }
    this.scaleSettlements();
  }

  /** Keeps settlement markers the same size on screen at any zoom. */
  private scaleSettlements(): void {
    const s = 1 / this.scale;
    for (const marker of this.settlementLayer.children) marker.scale.set(s);
  }

  /** Where each person is drawn, metres: on their trips at `minute`, with people at one spot
   * spread apart by a few pixels. Without a minute, where they were last drawn. Worked out again
   * only when somebody may have moved. */
  private drawnPlaces(minute = this.places?.minute ?? this.minuteNow()): Places {
    const { scale, places } = this;
    if (places && places.scale === scale && (places.minute === minute || !places.walking)) return places;
    const at = this.people.map((p) => personPosition(p, this.trips, minute));
    this.places = {
      at: spreadByGrid(at, (2.2 * PERSON_PX) / scale, 0.75),
      minute,
      scale,
      walking: this.people.some((p) => p.trip !== 0),
      picker: null,
      byId: null,
    };
    return this.places;
  }

  private drawPeople(): void {
    const g = this.peopleLayer;
    g.clear();
    this.selectionLayer.clear();
    this.dots.begin();
    if (this.app && (this.people.length > 0 || this.vehicles.length > 0)) {
      const pxM = 1 / this.scale;
      // Boats and carts (M8b slice CP) beneath the people, so whoever has one out is drawn over it.
      if (this.vehicles.length > 0) this.drawVehicles(g, this.positionsById(), pxM);
      if (this.bands.length > 0) this.drawBands(g, this.positionsById(), pxM);
      const { at } = this.drawnPlaces();
      const { width, height } = this.app.screen;
      for (const i of inView(at, this.camera(), width, height, VIEW_MARGIN_PX)) {
        const p = this.people[i]!;
        const [x, y] = at[i]!;
        const r = (p.ageYears < 3 ? 0.55 : p.ageYears < 12 ? 0.72 : 1) * PERSON_PX;
        this.dots.put(x, y, r, this.colours[p.activity] ?? 0xffffff, p.asleep, pxM);
        if (p.id === this.selected) {
          this.selectionLayer.circle(x, y, (r + 3) * pxM).stroke({ width: 2 * pxM, color: 0xffffff });
        }
      }
    }
    this.dots.end();
  }

  /** Each band out (wire 1.74): a line from each who goes with it to the home it goes to, and a
   * ring there; a band still to muster is drawn faint. */
  private drawBands(g: Graphics, positions: Map<number, Point>, pxM: number): void {
    for (const b of this.bands) {
      const alpha = b.out ? 0.7 : 0.25;
      for (const m of b.members) {
        const at = positions.get(m);
        if (at) g.moveTo(at[0], at[1]).lineTo(b.x, b.y).stroke({ width: pxM, color: BAND_COLOUR, alpha });
      }
      g.circle(b.x, b.y, 6 * pxM).stroke({ width: 2 * pxM, color: BAND_COLOUR, alpha });
    }
  }

  private camera(): { x: number; y: number; scale: number } {
    return { x: this.world.x, y: this.world.y, scale: this.scale };
  }

  /** Screen positions of everybody as last drawn, in view or not, for tests. */
  peopleOnScreen(): { id: number; sx: number; sy: number }[] {
    const { at } = this.drawnPlaces();
    const { x, y, scale } = this.camera();
    return this.people.map((p, i) => ({ id: p.id, sx: x + at[i]![0] * scale, sy: y + at[i]![1] * scale }));
  }

  /** The person nearest a screen point, within picking distance. */
  personAt(sx: number, sy: number): number | null {
    const places = this.drawnPlaces();
    places.picker ??= new Picker(places.at, PICK_PX, places.scale);
    return this.people[places.picker.at(sx, sy, this.camera())]?.id ?? null;
  }

  /** Centres the view on a point, zooming in to at least `minScale` pixels per metre. */
  centreOn(x: number, y: number, minScale = 1): void {
    const app = this.app;
    if (!app || !this.info) return;
    const { max } = this.limits();
    const s = Math.min(max, Math.max(this.scale, minScale));
    this.world.scale.set(s);
    this.world.position.set(app.screen.width / 2 - x * s, app.screen.height / 2 - y * s);
    this.clampPosition();
    this.cameraChanged = true;
  }

  /** Loads and shows a world. */
  async show(info: WorldInfo, client: HostClient): Promise<void> {
    this.clear();
    const generation = this.generation;
    this.info = info;
    this.client = client;
    this.setStatus("loading", "Drawing the map…");
    try {
      const level = baseLevel(info.width, info.height);
      const lw = Math.ceil(info.width / 2 ** level);
      const lh = Math.ceil(info.height / 2 ** level);
      const region = { level, x0: 0, y0: 0, width: lw, height: lh };
      const [elevTile, waterTile, hydro] = await Promise.all([
        client.raster({ layer: RasterLayer.Elevation, ...region }),
        client.raster({ layer: RasterLayer.Water, ...region }),
        client.hydrography(info.cellSizeM),
      ]);
      if (generation !== this.generation) return;
      const range = info.maxElevationM - Math.max(info.minElevationM, info.seaLevelM);
      this.shadeOptions = {
        cellM: info.cellSizeM,
        seaLevelM: info.seaLevelM,
        minM: info.minElevationM,
        maxM: info.maxElevationM,
        contourM: contourInterval(range),
      };
      const elev = elevations(elevTile);
      const water = classes(waterTile);
      const cellM = info.cellSizeM * 2 ** level;
      const rgba = shade(elev, water, elevTile.width, elevTile.height, {
        ...this.shadeOptions,
        cellM,
        season: this.season ?? undefined,
      });
      const sprite = new Sprite(texture(rgba, elevTile.width, elevTile.height));
      const sampleM = info.cellSizeM * 2 ** level;
      sprite.width = elevTile.width * sampleM;
      sprite.height = elevTile.height * sampleM;
      this.terrain.addChild(sprite);
      this.base = {
        cellX0: 0,
        cellY0: 0,
        level,
        sw: elevTile.width,
        sh: elevTile.height,
        elev,
        water,
        sprite,
        cellM,
        crop: null,
      };
      this.seasonShown = seasonKey(this.season);
      this.hydro = hydro;
      this.riverScale = 0;
      this.fit();
      this.setStatus("ready");
    } catch (e) {
      if (generation !== this.generation) return;
      this.setStatus("error", e instanceof Error ? e.message : String(e));
    }
  }

  /** The season the clock tells (null for none): the land is tinted by it and whitened above the
   * snow line. The map is shaded again when what shows has changed, at most every two seconds. */
  setSeason(season: Season | null): void {
    this.season = season;
    const key = seasonKey(season);
    if (key === this.seasonShown) return;
    const wait = this.seasonShownAt + RESHADE_MS - performance.now();
    if (wait > 0) {
      // Too soon: shade for whatever the season is then.
      this.seasonTimer ??= setTimeout(() => {
        this.seasonTimer = null;
        this.setSeason(this.season);
      }, wait);
      return;
    }
    this.seasonShown = key;
    this.seasonShownAt = performance.now();
    this.reshade();
  }

  /** Shades the base map and every detail tile again from the samples they keep. */
  private reshade(): void {
    const opts = this.shadeOptions;
    if (!opts) return;
    const season = this.season ?? undefined;
    const patches = [this.base, ...[...this.tiles.values()].map((t) => t.patch)];
    for (const p of patches) {
      if (!p) continue;
      const full = shade(p.elev, p.water, p.sw, p.sh, { ...opts, cellM: p.cellM, season });
      const rgba = p.crop ? cropPixels(full, p.sw, p.crop) : full;
      const old = p.sprite.texture;
      p.sprite.texture = texture(rgba, p.crop?.w ?? p.sw, p.crop?.h ?? p.sh);
      old.destroy(true);
    }
  }

  /** Fits the whole map in the view. */
  fit(): void {
    const app = this.app;
    const info = this.info;
    if (!app || !info) return;
    const wM = info.width * info.cellSizeM;
    const hM = info.height * info.cellSizeM;
    const s = Math.min(app.screen.width / wM, app.screen.height / hM) * 0.94;
    this.world.scale.set(s);
    this.world.position.set((app.screen.width - wM * s) / 2, (app.screen.height - hM * s) / 2);
    this.cameraChanged = true;
  }

  private limits(): { min: number; max: number } {
    const app = this.app;
    const info = this.info;
    if (!app || !info) return { min: 1e-4, max: 1 };
    const fit = Math.min(
      app.screen.width / (info.width * info.cellSizeM),
      app.screen.height / (info.height * info.cellSizeM),
    );
    // Close enough to see a hut's posts: eight pixels a metre.
    return { min: fit * 0.5, max: MAX_PX_PER_M };
  }

  /** Zooms by `factor` around a screen point (the centre by default). */
  zoomBy(factor: number, sx?: number, sy?: number): void {
    const app = this.app;
    if (!app || !this.info) return;
    const px = sx ?? app.screen.width / 2;
    const py = sy ?? app.screen.height / 2;
    const { min, max } = this.limits();
    const s0 = this.scale;
    const s1 = Math.min(max, Math.max(min, s0 * factor));
    const wx = (px - this.world.x) / s0;
    const wy = (py - this.world.y) / s0;
    this.world.scale.set(s1);
    this.world.position.set(px - wx * s1, py - wy * s1);
    this.clampPosition();
    this.cameraChanged = true;
  }

  panBy(dx: number, dy: number): void {
    this.world.position.set(this.world.x + dx, this.world.y + dy);
    this.clampPosition();
    this.cameraChanged = true;
  }

  /** Keeps part of the map on screen. */
  private clampPosition(): void {
    const app = this.app;
    const info = this.info;
    if (!app || !info) return;
    const wPx = info.width * info.cellSizeM * this.scale;
    const hPx = info.height * info.cellSizeM * this.scale;
    const keep = 80;
    this.world.x = Math.min(app.screen.width - keep, Math.max(keep - wPx, this.world.x));
    this.world.y = Math.min(app.screen.height - keep, Math.max(keep - hPx, this.world.y));
  }

  setRiversVisible(visible: boolean): void {
    this.riversVisible = visible;
    this.rivers.visible = visible;
  }

  private attachInput(canvas: HTMLCanvasElement): void {
    canvas.tabIndex = 0;
    canvas.setAttribute("role", "img");
    canvas.setAttribute(
      "aria-label",
      "World map. Drag or use the arrow keys to pan; scroll or press + and - to zoom; 0 fits the map.",
    );
    let drag: { x: number; y: number; wx: number; wy: number } | null = null;
    let moved = 0;
    canvas.addEventListener("pointerdown", (e) => {
      canvas.setPointerCapture(e.pointerId);
      canvas.focus();
      drag = { x: e.clientX, y: e.clientY, wx: this.world.x, wy: this.world.y };
      moved = 0;
      canvas.classList.add("dragging");
    });
    canvas.addEventListener("pointermove", (e) => {
      if (drag) {
        moved = Math.max(moved, Math.hypot(e.clientX - drag.x, e.clientY - drag.y));
        if (moved >= 5) this.onUserMove();
        this.world.position.set(drag.wx + e.clientX - drag.x, drag.wy + e.clientY - drag.y);
        this.clampPosition();
        this.cameraChanged = true;
      }
      this.lastPointer = { x: e.offsetX, y: e.offsetY };
      this.onPointer(this.pointerInfo(e.offsetX, e.offsetY));
    });
    const end = (e: PointerEvent) => {
      if (canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
      drag = null;
      canvas.classList.remove("dragging");
    };
    canvas.addEventListener("pointerup", (e) => {
      const click = drag !== null && moved < 5;
      end(e);
      if (!click || !this.info) return;
      if (this.placing) {
        this.onPlace((e.offsetX - this.world.x) / this.scale, (e.offsetY - this.world.y) / this.scale);
      } else {
        // People keep priority; with nobody under the pointer, a building opens its page.
        const person = this.personAt(e.offsetX, e.offsetY);
        const building =
          person === null
            ? buildingAt(
                this.buildings,
                (e.offsetX - this.world.x) / this.scale,
                (e.offsetY - this.world.y) / this.scale,
              )
            : null;
        if (building) this.onBuilding(building);
        else this.onSelect(person);
      }
    });
    canvas.addEventListener("pointercancel", end);
    canvas.addEventListener("pointerleave", () => {
      this.lastPointer = null;
      this.onPointer(null);
    });
    canvas.addEventListener(
      "wheel",
      (e) => {
        e.preventDefault();
        this.zoomBy(Math.exp(-e.deltaY * 0.0015), e.offsetX, e.offsetY);
      },
      { passive: false },
    );
    canvas.addEventListener("keydown", (e) => {
      const step = 80;
      const keys: Record<string, () => void> = {
        ArrowLeft: () => this.panBy(step, 0),
        ArrowRight: () => this.panBy(-step, 0),
        ArrowUp: () => this.panBy(0, step),
        ArrowDown: () => this.panBy(0, -step),
        "+": () => this.zoomBy(1.25),
        "=": () => this.zoomBy(1.25),
        "-": () => this.zoomBy(0.8),
        "0": () => this.fit(),
      };
      const action = keys[e.key];
      if (action) {
        e.preventDefault();
        if (!"+=-".includes(e.key)) this.onUserMove();
        action();
      }
    });
  }

  /** What is under a screen point. */
  pointerInfo(sx: number, sy: number): PointerInfo | null {
    const info = this.info;
    if (!info || !this.base) return null;
    const xM = (sx - this.world.x) / this.scale;
    const yM = (sy - this.world.y) / this.scale;
    const cellX = Math.floor(xM / info.cellSizeM);
    const cellY = Math.floor(yM / info.cellSizeM);
    if (cellX < 0 || cellY < 0 || cellX >= info.width || cellY >= info.height) return null;
    const key = `${Math.floor(cellX / DETAIL_TILE)},${Math.floor(cellY / DETAIL_TILE)}`;
    const patch = this.tiles.get(key)?.patch ?? this.base;
    const scale = 2 ** patch.level;
    const px = Math.min(patch.sw - 1, Math.floor((cellX - patch.cellX0) / scale));
    const py = Math.min(patch.sh - 1, Math.floor((cellY - patch.cellY0) / scale));
    const i = py * patch.sw + px;
    return {
      xM,
      yM,
      cellX,
      cellY,
      elevationM: patch.elev[i] ?? null,
      water: WATER_NAMES[patch.water[i] ?? -1] ?? null,
      field: fieldAt(this.fields, xM, yM),
      building: buildingAt(this.buildings, xM, yM),
      deposit: depositAt(this.deposits, xM, yM),
      earthwork: earthworkAt(this.earthworks, xM, yM),
      crossing: crossingAt(this.crossings, xM, yM, 4 / this.scale),
      way: wayAt(this.ways, xM, yM, 3 / this.scale),
      main: mainAt(this.mains, xM, yM, 3 / this.scale),
      lamp: lampAt(this.lamps, xM, yM, 4 / this.scale),
      current: currentAt(this.currents, xM, yM, 3 / this.scale),
      vehicle:
        this.vehicles.length > 0 ? vehicleAt(this.vehicles, this.positionsById(), xM, yM, 6 / this.scale) : null,
      plan: planAt(this.plans, xM, yM),
      land: landAt(this.land, xM, yM),
      well: wellAt(this.water?.wells ?? [], xM, yM, 3 / this.scale),
      spring: springAt(this.water?.springs ?? [], xM, yM, 4 / this.scale),
      bank: bankAt(this.water?.banks ?? [], xM, yM, 4 / this.scale),
      flow: this.water?.flow ?? null,
      mill: millAt(this.water?.mills ?? [], xM, yM, 5 / this.scale),
      tip: tipAt(this.water?.tips ?? [], xM, yM),
      home: homeAt(this.lens, xM, yM, 5 / this.scale),
      place: placeAt(this.lens, xM, yM, 5 / this.scale),
      path: pathAt(this.paths, cellX, cellY),
    };
  }

  private frame(): void {
    if (!this.info || !this.base) return;
    this.drawnPlaces(this.minuteNow());
    this.keepFollowed();
    if (this.cameraChanged) {
      this.cameraChanged = false;
      const scale = this.scale;
      if (this.riverScale === 0 || Math.abs(Math.log(scale / this.riverScale)) > 0.15) {
        this.drawRivers();
      }
      if (this.trailScale === 0 || Math.abs(Math.log(scale / this.trailScale)) > 0.15) {
        this.drawTrails();
      }
      if (
        (this.ways.length > 0 || this.mains.length > 0 || this.lamps.length > 0 || this.currents.length > 0) &&
        Math.abs(Math.log(scale / this.wayScale)) > 0.15
      ) {
        this.drawWays();
      }
      if (this.plans.length > 0 && Math.abs(Math.log(scale / this.planScale)) > 0.15) {
        this.drawPlans();
      }
      if (this.land.length > 0 && Math.abs(Math.log(scale / this.landScale)) > 0.15) {
        this.drawLand();
      }
      if (this.crossings.length > 0 && Math.abs(Math.log(scale / this.crossingScale)) > 0.15) {
        this.drawCrossings();
      }
      if (this.water && Math.abs(Math.log(scale / this.waterScale)) > 0.15) {
        this.drawWater();
      }
      if (this.lens && Math.abs(Math.log(scale / this.lensScale)) > 0.15) {
        this.drawLens();
      }
      this.updateDetail();
      this.scaleSettlements();
      if (this.lastPointer) {
        this.onPointer(this.pointerInfo(this.lastPointer.x, this.lastPointer.y));
      }
      this.onCamera();
    }
    this.drawPeople();
  }

  private drawRivers(): void {
    const g = this.rivers;
    g.clear();
    this.riverScale = this.scale;
    if (!this.hydro) return;
    const pxM = 1 / this.scale;
    for (const reach of this.hydro.reaches) {
      const p = reach.points;
      if (p.length < 4) continue;
      g.moveTo(p[0]!, p[1]!);
      for (let k = 2; k < p.length; k += 2) g.lineTo(p[k]!, p[k + 1]!);
      const minWidth = pxM * Math.min(3, 0.8 + 0.45 * reach.order);
      g.stroke({
        width: Math.max(reach.widthM, minWidth),
        color: RIVER_COLOUR,
        alpha: 0.95,
        cap: "round",
        join: "round",
      });
    }
    g.visible = this.riversVisible;
  }

  private wantsDetail(): boolean {
    if (!this.base || this.base.level === 0) return false;
    return this.scale * this.cellM() * 2 ** this.base.level > 1.5;
  }

  private updateDetail(): void {
    const app = this.app;
    const info = this.info;
    if (!app || !info) return;
    if (!this.wantsDetail()) {
      this.detail.visible = false;
      return;
    }
    this.detail.visible = true;
    const cell = info.cellSizeM * this.scale;
    const x0 = Math.max(0, Math.floor(-this.world.x / cell / DETAIL_TILE));
    const y0 = Math.max(0, Math.floor(-this.world.y / cell / DETAIL_TILE));
    const x1 = Math.min(
      Math.ceil(info.width / DETAIL_TILE) - 1,
      Math.floor((app.screen.width - this.world.x) / cell / DETAIL_TILE),
    );
    const y1 = Math.min(
      Math.ceil(info.height / DETAIL_TILE) - 1,
      Math.floor((app.screen.height - this.world.y) / cell / DETAIL_TILE),
    );
    const now = performance.now();
    for (let ty = y0; ty <= y1; ty++) {
      for (let tx = x0; tx <= x1; tx++) {
        const key = `${tx},${ty}`;
        const slot = this.tiles.get(key);
        if (slot) {
          slot.used = now;
        } else if (this.inFlight < MAX_IN_FLIGHT) {
          const fresh: TileSlot = { patch: null, used: now };
          this.tiles.set(key, fresh);
          void this.fetchTile(tx, ty, key, fresh);
        } else {
          this.cameraChanged = true; // try again next frame
        }
      }
    }
    this.evictTiles();
  }

  private evictTiles(): void {
    if (this.tiles.size <= MAX_DETAIL_TILES) return;
    const loaded = [...this.tiles.entries()]
      .filter(([, slot]) => slot.patch)
      .sort((a, b) => a[1].used - b[1].used);
    for (const [key, slot] of loaded.slice(0, this.tiles.size - MAX_DETAIL_TILES)) {
      slot.patch?.sprite.destroy({ texture: true, textureSource: true });
      this.tiles.delete(key);
    }
  }

  /** Reads detail tile `key` for `slot`, filling it only while it is still that key's slot: one
   * dropped (evicted, or read again since the ground changed) meanwhile gets nothing stale. */
  private async fetchTile(tx: number, ty: number, key: string, slot: TileSlot): Promise<void> {
    const info = this.info;
    const client = this.client;
    const opts = this.shadeOptions;
    if (!info || !client || !opts) return;
    const generation = this.generation;
    this.inFlight++;
    try {
      const x0 = tx * DETAIL_TILE;
      const y0 = ty * DETAIL_TILE;
      const w = Math.min(DETAIL_TILE, info.width - x0);
      const h = Math.min(DETAIL_TILE, info.height - y0);
      // One cell of margin so slopes are continuous across tile edges.
      const mx0 = Math.max(0, x0 - 1);
      const my0 = Math.max(0, y0 - 1);
      const mx1 = Math.min(info.width, x0 + w + 1);
      const my1 = Math.min(info.height, y0 + h + 1);
      const region = { level: 0, x0: mx0, y0: my0, width: mx1 - mx0, height: my1 - my0 };
      const [elevTile, waterTile] = await Promise.all([
        client.raster({ layer: RasterLayer.Elevation, ...region }),
        client.raster({ layer: RasterLayer.Water, ...region }),
      ]);
      if (generation !== this.generation) return;
      const elev = elevations(elevTile);
      const water = classes(waterTile);
      const full = shade(elev, water, elevTile.width, elevTile.height, {
        ...opts,
        season: this.season ?? undefined,
      });
      const ox = x0 - mx0;
      const oy = y0 - my0;
      const rgba = cropPixels(full, elevTile.width, { x: ox, y: oy, w, h });
      const sprite = new Sprite(texture(rgba, w, h));
      sprite.position.set(x0 * info.cellSizeM, y0 * info.cellSizeM);
      sprite.width = w * info.cellSizeM;
      sprite.height = h * info.cellSizeM;
      this.detail.addChild(sprite);
      if (this.tiles.get(key) === slot) {
        slot.patch = {
          cellX0: mx0,
          cellY0: my0,
          level: 0,
          sw: elevTile.width,
          sh: elevTile.height,
          elev,
          water,
          sprite,
          cellM: opts.cellM,
          crop: { x: ox, y: oy, w, h },
        };
      } else {
        sprite.destroy({ texture: true, textureSource: true });
      }
    } catch (e) {
      if (generation === this.generation && this.tiles.get(key) === slot) {
        this.tiles.delete(key);
        console.warn(`tce: a map tile could not be loaded: ${String(e)}`);
      }
    } finally {
      if (generation === this.generation) {
        this.inFlight--;
        this.cameraChanged = true;
      }
    }
  }

  /** Map facts for tests and the debug hook. */
  debugState() {
    return {
      state: this.status.state,
      message: this.status.message,
      baseLevel: this.base?.level ?? null,
      baseSamples: this.base ? [this.base.sw, this.base.sh] : null,
      detailTiles: [...this.tiles.values()].filter((t) => t.patch).length,
      detailVisible: this.detail.visible && this.wantsDetail(),
      reaches: this.hydro?.reaches.length ?? 0,
      // Wire 1.69: each reach's number, mean flow and the middle of its line, for the river tool.
      rivers: (this.hydro?.reaches ?? []).map((r) => {
        const k = 2 * Math.floor(r.points.length / 4);
        return { id: r.id, dischargeM3s: r.dischargeM3s, x: r.points[k] ?? 0, y: r.points[k + 1] ?? 0 };
      }),
      people: this.people.length,
      tripsCached: this.trips.size,
      settlements: this.settlements.map((s) => s.name),
      fields: this.fields.length,
      buildings: this.buildings.length,
      roofed: this.buildings.filter((b) => b.roofed).length,
      // M6b slice BC: roofed buildings, where each stands and how it stands to its latest fire.
      roofs: this.buildings
        .filter((b) => b.roofed)
        .map((b) => ({ id: b.id, x: b.x, y: b.y, fire: b.fire, words: b.fireWords })),
      // M3b slice R: buildings that followed an admired one, and frame buildings, where they stand.
      followed: this.buildings
        .filter((b) => b.styleFrom !== 0)
        .map((b) => ({ x: b.x, y: b.y, style: b.style })),
      frames: this.buildings
        .filter((b) => b.grammar === "frame")
        .map((b) => ({ x: b.x, y: b.y, program: b.program })),
      deposits: this.deposits.length,
      earthworks: this.earthworks.length,
      bankSegments: this.earthworks.filter((w) => w.bank).map((w) => ({ id: w.id, ...w.bank!, words: w.words })),
      platforms: this.earthworks.map((w) => ({ x: w.x + w.w / 2, y: w.y + w.h / 2, done: w.done })),
      // M8b slice CP: boats and carts, where each is drawn, how far made and who has it out.
      vehicles: (() => {
        const positions = this.positionsById();
        return this.vehicles.map((v) => {
          const [x, y] = vehiclePosition(v, positions);
          return {
            id: v.id,
            mode: v.mode,
            x,
            y,
            made: v.made,
            outWith: v.outWith,
            loadKg: v.loadKg,
            words: v.words,
            run: v.run,
          };
        });
      })(),
      // M8c slice CX: the land map's plots, by what is recorded of each.
      land: {
        plots: this.land.length,
        paid: this.land.filter((p) => landKind(p) === "paid").length,
        reckoned: this.land.filter((p) => landKind(p) === "reckoned").length,
        nothing: this.land.filter((p) => landKind(p) === "nothing").length,
      },
      // M8c slice CT: plans, each by its law and version, its layers' counts and its words.
      plans: this.plans.map((p) => ({
        law: p.law,
        version: p.version,
        inForce: p.inForce,
        streets: p.streets.length,
        sites: p.sites.length,
        parcels: p.parcels.length,
        built: p.built.length,
        occupied: p.occupied.length,
        words: p.words,
      })),
      // M8b slice CM: ways, where each runs, its rank and its stretches' condition.
      ways: this.ways.map((w) => ({
        id: w.id,
        rank: w.rank,
        rankName: w.rankName,
        x: w.segments[0]?.points[0]?.[0] ?? 0,
        y: w.segments[0]?.points[0]?.[1] ?? 0,
        segments: w.segments.length,
        words: w.words,
        gaugeM: w.gaugeM,
        laid: w.laid,
      })),
      // M10b slice DY: gas mains, their share laid and homes lit, and street lamps burning.
      mains: this.mains.map((m) => ({ id: m.id, laid: m.laid, homes: m.homes, lit: m.lit, words: m.words })),
      lamps: this.lamps.map((l) => ({ x: l.x, y: l.y, lit: l.lit, words: l.words })),
      // M11a: lines of current, their share strung and homes lit.
      currents: this.currents.map((c) => ({ id: c.id, laid: c.laid, homes: c.homes, lit: c.lit, words: c.words })),
      // M5c slice AW: crossings over water, where each lies and how far along it is.
      crossings: this.crossings.map((c) => ({
        x: (c.ax + c.bx) / 2,
        y: (c.ay + c.by) / 2,
        state: c.state,
        words: c.words,
      })),
      // M6a slice AY: wells, where each is and what has become of it; springs and places drawn at.
      wells: (this.water?.wells ?? []).map((w) => ({
        x: w.x,
        y: w.y,
        state: w.state,
        words: w.words,
        fouled: w.fouled,
      })),
      springs: this.water?.springs.length ?? 0,
      // M10a slice DR: water mills, where each wheel stands and what it gives today.
      mills: (this.water?.mills ?? []).map((m) => ({ x: m.x, y: m.y, kw: m.kw, dug: m.dug, words: m.words })),
      // Wire 1.113: each tip's ground, whether it is covered, and its words.
      tips: (this.water?.tips ?? []).map((t) => ({ x: t.x, y: t.y, wM: t.wM, hM: t.hM, covered: t.covered, words: t.words })),
      banks: this.water?.banks.length ?? 0,
      flow: this.water?.flow ?? null,
      groundTiles: this.groundSeen.size,
      wornTiles: this.paths?.worn.length ?? 0,
      trails: this.paths?.trails.length ?? 0,
      selected: this.selected,
      camera: this.camera(),
      screen: this.app ? [this.app.screen.width, this.app.screen.height] : null,
      // M3c slice U: the season the land was last shaded for ("" for none).
      season: this.seasonShown,
    };
  }
}
