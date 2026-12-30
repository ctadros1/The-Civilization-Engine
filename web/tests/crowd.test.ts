import { describe, expect, it } from "vitest";

import { Picker, inView, spreadByGrid, type Camera, type Point } from "../src/map/crowd.js";
import { spread } from "../src/people.js";

/** Numbers in [0, 1), the same each run (mulberry32). */
function numbers(seed: number): () => number {
  let a = seed;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t = (t + Math.imul(t ^ (t >>> 7), t | 61)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
  };
}

const NEAR = 0.75;

/** People however a map may hold them. */
const crowds: Record<string, (next: () => number) => Point[]> = {
  // Anywhere over a few hundred metres, west and north of the corner too.
  scattered: (next) => many(next, 200, () => [(next() - 0.5) * 400, (next() - 0.5) * 400]),
  // Households of up to 40 on the very same spot.
  households: (next) =>
    many(next, 12, (): Point => [next() * 60, next() * 60]).flatMap((home) =>
      many(next, 40, (): Point => [home[0], home[1]]),
    ),
  // So close that spots overlap, and who is first decides who joins whom.
  crowded: (next) => many(next, 200, () => [next() * 6, next() * 6]),
  // On a lattice a spot's reach apart, or a hair more or less: every cell's edge is met.
  lattice: (next) =>
    many(next, 200, () => {
      const hair = () => (next() < 0.5 ? 0 : (next() - 0.5) * 1e-12);
      return [Math.floor(next() * 12) * NEAR + hair(), Math.floor(next() * 12) * NEAR + hair()];
    }),
  // Far from the corner, where a number holds fewer decimals.
  far: (next) => many(next, 100, () => [3e6 + next() * 8, 7e6 + next() * 8]),
};

function many(next: () => number, most: number, one: () => Point): Point[] {
  return Array.from({ length: Math.floor(next() * (most + 1)) }, one);
}

/** Every kind of crowd, `times` of each. */
function* each(times: number): Generator<{ points: Point[]; next: () => number }> {
  for (const [k, make] of Object.values(crowds).entries()) {
    for (let i = 0; i < times; i++) {
      const next = numbers(1000 * k + i);
      yield { points: make(next), next };
    }
  }
}

describe("spreading by grid", () => {
  it("gives exactly the places of the plain rule, whoever stands where", () => {
    let together = 0;
    for (const { points, next } of each(1000)) {
      const radius = next() * 20;
      const plain = spread(points, radius, NEAR);
      const bad = spreadByGrid(points, radius, NEAR).findIndex(
        ([x, y], i) => !Object.is(x, plain[i]![0]) || !Object.is(y, plain[i]![1]),
      );
      if (bad >= 0) throw new Error(`person ${bad} of ${JSON.stringify(points)} stands elsewhere`);
      together += plain.filter(([x], i) => x !== points[i]![0]).length;
    }
    // The crowds do hold people who stand together.
    expect(together).toBeGreaterThan(100_000);
  }, 120_000); // Seconds of plain work: a busy machine must not fail it for time.

  it("leaves nobody out, and gives nothing for nobody", () => {
    expect(spreadByGrid([], 2, NEAR)).toEqual([]);
    expect(spreadByGrid([[1, 2]], 2, NEAR)).toEqual([[1, 2]]);
    expect(spreadByGrid(Array(500).fill([5, 5]), 2, NEAR)).toEqual(spread(Array(500).fill([5, 5]), 2, NEAR));
  });
});

/** A camera somewhere over the points, from far off to close by. */
function camera(points: Point[], next: () => number): Camera {
  const scale = 0.05 * 200 ** next();
  const [x, y] = points[Math.floor(next() * points.length)] ?? [0, 0];
  return { x: next() * 800 - x * scale, y: next() * 600 - y * scale, scale };
}

describe("the cut to the view", () => {
  it("keeps everybody on the screen and its margin, in order, and nobody far outside", () => {
    let kept = 0;
    let cut = 0;
    for (const { points, next } of each(300)) {
      const cam = camera(points, next);
      const shown = inView(points, cam, 800, 600, 12);
      const on = (margin: number) =>
        [...points.keys()].filter((i) => {
          const sx = cam.x + points[i]![0] * cam.scale;
          const sy = cam.y + points[i]![1] * cam.scale;
          return sx >= -margin && sx <= 800 + margin && sy >= -margin && sy <= 600 + margin;
        });
      const seen = new Set(shown);
      expect(on(11.99).filter((i) => !seen.has(i))).toEqual([]);
      const near = new Set(on(12.01));
      expect(shown.filter((i) => !near.has(i))).toEqual([]);
      expect(shown).toEqual([...shown].sort((a, b) => a - b));
      kept += shown.length;
      cut += points.length - shown.length;
    }
    expect(kept).toBeGreaterThan(1000);
    expect(cut).toBeGreaterThan(1000);
  });
});

describe("picking by grid", () => {
  /** The rule it keeps to: everybody measured, the last of those equally near. */
  function scan(points: Point[], sx: number, sy: number, cam: Camera): number {
    let best = -1;
    let bestD = 12;
    for (const [i, [x, y]] of points.entries()) {
      const d = Math.hypot(cam.x + x * cam.scale - sx, cam.y + y * cam.scale - sy);
      if (d <= bestD) {
        best = i;
        bestD = d;
      }
    }
    return best;
  }

  it("finds whom a scan of everybody finds", () => {
    let hits = 0;
    let misses = 0;
    for (const { points, next } of each(300)) {
      const cam = camera(points, next);
      const picker = new Picker(points, 12, cam.scale);
      for (let k = 0; k < 10; k++) {
        // Near somebody, exactly on them, or exactly at arm's length.
        const [x, y] = points[Math.floor(next() * points.length)] ?? [0, 0];
        const off = k === 0 ? 0 : k === 1 ? 12 : (next() - 0.5) * 60;
        const sx = cam.x + x * cam.scale + off;
        const sy = cam.y + y * cam.scale + (k < 2 ? 0 : (next() - 0.5) * 60);
        const found = picker.at(sx, sy, cam);
        expect(found).toBe(scan(points, sx, sy, cam));
        if (found >= 0) hits++;
        else misses++;
      }
    }
    expect(hits).toBeGreaterThan(1000);
    expect(misses).toBeGreaterThan(1000);
  });

  it("takes the last of those equally near, and nobody out of reach", () => {
    const picker = new Picker([[0, 0], [0, 0], [40, 0]], 12, 1);
    const cam = { x: 0, y: 0, scale: 1 };
    expect(picker.at(0, 0, cam)).toBe(1);
    expect(picker.at(12, 0, cam)).toBe(1);
    expect(picker.at(20, 0, cam)).toBe(-1);
  });
});
