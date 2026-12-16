import { describe, expect, it } from "vitest";

import type { SpringInfo, TipInfo, WellInfo } from "../src/net/messages.js";
import {
  DIGGING_COLOUR,
  DRY_COLOUR,
  FALLEN_COLOUR,
  TIP_COVERED_COLOUR,
  TIP_OPEN_COLOUR,
  WELL_WATER_COLOUR,
  bankAt,
  bankWords,
  flowWords,
  springAt,
  springWords,
  tipAt,
  tipFillText,
  tipLook,
  wellAt,
  wellLook,
} from "../src/water.js";

function well(over: Partial<WellInfo> = {}): WellInfo {
  return {
    id: 1,
    system: "Timber-lined well",
    x: 100,
    y: 200,
    radiusM: 0.75,
    state: 1,
    depthM: 4,
    targetM: 4,
    waterM: 1,
    belowM: 3,
    quality: 0.6,
    loss: 0,
    household: 7,
    words: "Ada's household's timber-lined well, open since year 2: 4.0 m deep",
    fouled: "",
    ...over,
  };
}

function spring(over: Partial<SpringInfo> = {}): SpringInfo {
  return { x: 300, y: 300, flowM3Day: 2.5, drawnL: 0, ...over };
}

describe("water", () => {
  it("draws a shaft being dug fainter the shallower it is, an open one blue, and the rest dark", () => {
    const begun = wellLook(well({ state: 0, depthM: 0, waterM: 0 }));
    const half = wellLook(well({ state: 0, depthM: 2, waterM: 0 }));
    expect(begun.colour).toBe(DIGGING_COLOUR);
    expect(half.alpha).toBeGreaterThan(begun.alpha);
    const open = wellLook(well());
    expect(open.colour).toBe(WELL_WATER_COLOUR);
    expect(open.alpha).toBeGreaterThan(wellLook(well({ waterM: 0 })).alpha);
    expect(open.radiusM).toBe(0.75);
    expect(wellLook(well({ state: 2 })).colour).toBe(DRY_COLOUR);
    expect(wellLook(well({ state: 3 })).colour).toBe(FALLEN_COLOUR);
  });

  it("finds the well, spring or place drawn at under a point, the nearer when two are close", () => {
    const a = well({ id: 1 });
    const b = well({ id: 2, x: 102 });
    expect(wellAt([a, b], 100.2, 200, 0.1)?.id).toBe(1);
    expect(wellAt([a, b], 101.8, 200, 0.1)?.id).toBe(2);
    expect(wellAt([a, b], 100, 201, 0.1)).toBeNull();
    expect(springAt([spring()], 302, 300, 3)).not.toBeNull();
    expect(springAt([spring()], 305, 300, 3)).toBeNull();
    expect(bankAt([{ x: 10, y: 10, trips: 3 }], 11, 10, 2)?.trips).toBe(3);
    expect(bankAt([], 11, 10, 2)).toBeNull();
  });

  it("tells a spring, a place drawn at and the rivers' flow in words", () => {
    expect(springWords(spring())).toBe("a spring: 2.5 m³ flows to it a day, none drawn today");
    expect(springWords(spring({ flowM3Day: 12.4, drawnL: 450.2 }))).toBe(
      "a spring: 12 m³ flows to it a day, 450 L drawn today",
    );
    expect(bankWords({ x: 0, y: 0, trips: 1 })).toBe("people came for water here once today");
    expect(bankWords({ x: 0, y: 0, trips: 6 })).toBe("people came for water here 6 times today");
    expect(flowWords(1.02)).toBe("flowing at its mean today");
    expect(flowWords(0.4)).toBe("flowing at 40% of its mean today");
    expect(flowWords(2.24)).toBe("flowing at 2.2 times its mean today");
  });
});

describe("a tip's ground", () => {
  const tip = (over: Partial<TipInfo> = {}): TipInfo => ({
    id: 1,
    x: 100,
    y: 100,
    wM: 14,
    hM: 10,
    covered: false,
    tippedKg: 50,
    openKg: 50,
    words: "The tip by the hearth",
    filledM3: 12,
    capacityM3: 280,
    ...over,
  });

  it("is found under the pointer anywhere on its rectangle, the smallest of two", () => {
    expect(tipAt([tip()], 106.9, 104.9)?.id).toBe(1);
    expect(tipAt([tip()], 107.1, 100)).toBeNull();
    expect(tipAt([tip()], 100, 105.1)).toBeNull();
    const small = tip({ id: 2, wM: 4, hM: 4 });
    expect(tipAt([tip(), small], 101, 101)?.id).toBe(2);
    expect(tipAt([], 100, 100)).toBeNull();
  });

  it("is drawn stronger while refuse lies open on it than once it is covered", () => {
    const open = tipLook(tip());
    const covered = tipLook(tip({ covered: true, openKg: 0 }));
    expect(open.colour).toBe(TIP_OPEN_COLOUR);
    expect(covered.colour).toBe(TIP_COVERED_COLOUR);
    expect(open.fill).toBeGreaterThan(covered.fill);
    expect(tipLook(tip({ tippedKg: 0, openKg: 0 })).colour).toBe(TIP_COVERED_COLOUR);
  });

  it("says how full it is in cubic metres (wire 1.116), and nothing for a tip that holds nothing", () => {
    expect(tipFillText(tip())).toBe("12 of 280 m³ filled");
    expect(tipFillText(tip({ filledM3: 279.6 }))).toBe("280 of 280 m³ filled");
    expect(tipFillText(tip({ filledM3: 280 }))).toBe("full, 280 of 280 m³");
    expect(tipFillText(tip({ filledM3: 0, capacityM3: 0 }))).toBe("");
  });
});
