// People on the map, however many there are: who stands apart from whom, who is in view, who is
// under the pointer, and their dots.
//
// The map shows a town in one frame, so nothing here compares every person with every other:
// places near a point are found by grid. The rules are the plain ones the map always had
// (`spread` in ../people.ts, a full scan for the nearest); the tests hold the two alike.

import { Container, Rectangle, Sprite, Texture } from "pixi.js";

export type Point = [number, number];

/** Where the world's corner stands on the screen, pixels, and pixels a metre. */
export interface Camera {
  x: number;
  y: number;
  scale: number;
}

/** Margin on every reach looked through, so that rounding loses nobody at a cell's edge: whoever
 * is found is measured again by the exact rule. */
const SLACK = 1.001;

/** Numbered points in square cells. Cells share chains by hash, so a search may meet points from
 * elsewhere, or one twice: whoever searches measures each. */
class Grid {
  private readonly first: Int32Array;
  private readonly next: Int32Array;
  private readonly mask: number;

  constructor(
    points: number,
    private readonly cellM: number,
  ) {
    const chains = 2 ** Math.ceil(Math.log2(Math.max(2, 2 * points)));
    this.first = new Int32Array(chains).fill(-1);
    this.next = new Int32Array(points);
    this.mask = chains - 1;
  }

  private chain(cx: number, cy: number): number {
    return (Math.imul(cx, 73856093) ^ Math.imul(cy, 19349663)) & this.mask;
  }

  add(i: number, x: number, y: number): void {
    const c = this.chain(Math.floor(x / this.cellM), Math.floor(y / this.cellM));
    this.next[i] = this.first[c]!;
    this.first[c] = i;
  }

  /** Calls `visit` with every point at most `reach` metres east, west, north or south of a place,
   * and perhaps some others, in no order. */
  around(x: number, y: number, reach: number, visit: (i: number) => void): void {
    const cx = Math.floor((x - reach) / this.cellM);
    const cy = Math.floor((y - reach) / this.cellM);
    const across = Math.floor((x + reach) / this.cellM) - cx;
    const down = Math.floor((y + reach) / this.cellM) - cy;
    for (let j = 0; j <= down; j++) {
      for (let k = 0; k <= across; k++) {
        for (let i = this.first[this.chain(cx + k, cy + j)]!; i >= 0; i = this.next[i]!) visit(i);
      }
    }
  }
}

/**
 * The same places as `spread` in ../people.ts gives, found by grid: each person joins the
 * earliest spot whose first person stands closer than `near` metres, and the people of one spot
 * stand in a ring of `radius` metres around it, in the order given.
 */
export function spreadByGrid(points: readonly Point[], radius: number, near: number): Point[] {
  const n = points.length;
  // Each spot is numbered by its first person, so the earliest spot is the lowest number.
  const spotOf = new Int32Array(n);
  const members = new Int32Array(n);
  // Cells wider than the reach: most people then look in one or two of them.
  const grid = new Grid(n, 4 * near);
  let x = 0;
  let y = 0;
  let spot = 0;
  const join = (s: number) => {
    if (s < spot && Math.hypot(points[s]![0] - x, points[s]![1] - y) < near) spot = s;
  };
  for (let i = 0; i < n; i++) {
    [x, y] = points[i]!;
    spot = i;
    grid.around(x, y, near * SLACK, join);
    if (spot === i) grid.add(i, x, y);
    spotOf[i] = spot;
    members[spot]!++;
  }
  const placed = new Int32Array(n);
  return points.map((p, i): Point => {
    const s = spotOf[i]!;
    const together = members[s]!;
    if (together < 2) return [p[0], p[1]];
    const angle = (2 * Math.PI * placed[s]!++) / together;
    return [points[s]![0] + radius * Math.cos(angle), points[s]![1] + radius * Math.sin(angle)];
  });
}

/** The numbers, in order, of the places on a screen of `width` by `height` pixels or within
 * `margin` pixels of its edge. */
export function inView(places: readonly Point[], camera: Camera, width: number, height: number, margin: number): number[] {
  const x0 = (-margin - camera.x) / camera.scale;
  const y0 = (-margin - camera.y) / camera.scale;
  const x1 = (width + margin - camera.x) / camera.scale;
  const y1 = (height + margin - camera.y) / camera.scale;
  const out: number[] = [];
  for (let i = 0; i < places.length; i++) {
    const [x, y] = places[i]!;
    if (x >= x0 && x <= x1 && y >= y0 && y <= y1) out.push(i);
  }
  return out;
}

/** Finds who is under a point on the screen, for one zoom. */
export class Picker {
  private readonly grid: Grid;
  private readonly reach: number;

  /** For picks at most `px` pixels away at `scale` pixels a metre. */
  constructor(
    private readonly places: readonly Point[],
    private readonly px: number,
    scale: number,
  ) {
    this.reach = (px / scale) * SLACK;
    this.grid = new Grid(places.length, this.reach);
    places.forEach(([x, y], i) => this.grid.add(i, x, y));
  }

  /** The number of the place nearest a screen point and within reach of it, the last of those
   * equally near; -1 for none. */
  at(sx: number, sy: number, camera: Camera): number {
    let best = -1;
    let bestD = this.px;
    this.grid.around((sx - camera.x) / camera.scale, (sy - camera.y) / camera.scale, this.reach, (i) => {
      const [x, y] = this.places[i]!;
      const d = Math.hypot(camera.x + x * camera.scale - sx, camera.y + y * camera.scale - sy);
      if (d < bestD || (d === bestD && i > best)) {
        best = i;
        bestD = d;
      }
    });
    return best;
  }
}

/** Most looks on the sheet, a side: far more than the activities' colours, three sizes, awake and
 * asleep, need. */
const SHEET_SIDE = 40;
/** The sheet is drawn this much finer than the screen, so a dot between two pixels stays round. */
const FINER = 2;

/**
 * The people's dots: one sprite each, kept from frame to frame, showing one of a few looks (size,
 * colour, awake or asleep) drawn once on a sheet they all share.
 */
export class Dots {
  readonly layer = new Container({ eventMode: "none" });
  private readonly pool: Sprite[] = [];
  private shown = 0;
  private used = 0;
  /** A look was added to the sheet since the graphics card last had it. */
  private drawn = false;
  private sheet: { ctx: CanvasRenderingContext2D; texture: Texture; cell: number; fine: number } | null = null;
  private readonly looks = new Map<number, Texture>();

  /** `resolution`: the renderer's, device pixels a pixel. `largest`: the largest dot's radius,
   * pixels. */
  constructor(
    private readonly resolution: () => number,
    private readonly largest: number,
  ) {}

  /** Starts a frame's dots. */
  begin(): void {
    this.used = 0;
  }

  /** Draws the next dot, over those before it: at `x`, `y` metres, `r` pixels in radius, where a
   * pixel is `pxM` metres. */
  put(x: number, y: number, r: number, colour: number, asleep: boolean, pxM: number): void {
    const look = this.look(r, colour, asleep);
    let dot = this.pool[this.used];
    if (!dot) {
      dot = new Sprite({ texture: look, anchor: 0.5 });
      this.pool.push(dot);
      this.layer.addChild(dot);
    }
    this.used++;
    dot.visible = true;
    dot.texture = look;
    dot.position.set(x, y);
    dot.scale.set(pxM / this.sheet!.fine);
  }

  /** Ends the frame: dots it did not need are hidden until one does, and new looks go to the
   * graphics card, all at once, since the whole sheet is sent each time. */
  end(): void {
    if (this.drawn) this.sheet!.texture.source.update();
    this.drawn = false;
    for (let i = this.used; i < this.shown; i++) this.pool[i]!.visible = false;
    this.shown = this.used;
  }

  private look(r: number, colour: number, asleep: boolean): Texture {
    const key = (colour * 1024 + Math.round(r * 100)) * 2 + (asleep ? 1 : 0);
    const known = this.looks.get(key);
    if (known) return known;
    const sheet = (this.sheet ??= this.newSheet());
    if (this.looks.size === SHEET_SIDE * SHEET_SIDE) this.looks.clear();
    const { ctx, cell, fine } = sheet;
    const k = this.looks.size;
    const x = (k % SHEET_SIDE) * cell;
    const y = Math.floor(k / SHEET_SIDE) * cell;
    ctx.clearRect(x, y, cell, cell);
    ctx.beginPath();
    ctx.arc(x + cell / 2, y + cell / 2, r * fine, 0, 2 * Math.PI);
    ctx.globalAlpha = asleep ? 0.6 : 1;
    ctx.fillStyle = `#${colour.toString(16).padStart(6, "0")}`;
    ctx.fill();
    // Outlined, a pixel wide, so it shows on ground of its own colour.
    ctx.globalAlpha = 0.9;
    ctx.lineWidth = fine;
    ctx.strokeStyle = "#14181b";
    ctx.stroke();
    this.drawn = true;
    const look = new Texture({ source: sheet.texture.source, frame: new Rectangle(x, y, cell, cell) });
    this.looks.set(key, look);
    return look;
  }

  private newSheet() {
    const fine = FINER * this.resolution();
    // Half the outline outside the dot, and a clear pixel, on either side.
    const cell = Math.ceil(2 * (this.largest + 1.5) * fine);
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = SHEET_SIDE * cell;
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("no 2D canvas");
    const texture = Texture.from(canvas, true);
    texture.source.scaleMode = "linear";
    return { ctx, texture, cell, fine };
  }
}
