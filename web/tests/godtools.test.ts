import { describe, expect, it } from "vitest";

import { compassFrom, firePreview, nearestReach, riverPreview, stormPreview } from "../src/godtools.js";
import type { DayWeather, Reach } from "../src/net/messages.js";

const reach = (id: number, points: number[], dischargeM3s = 3.4): Reach => ({
  id,
  order: 2,
  dischargeM3s,
  widthM: 14,
  downstream: -1,
  points: new Float32Array(points),
});

describe("the observer's flood and storm", () => {
  it("finds the reach whose line passes nearest a click, within reach of it", () => {
    const reaches = [reach(0, [0, 0, 100, 0, 200, 0]), reach(1, [0, 50, 200, 50])];
    expect(nearestReach(reaches, 150, 10, 30)?.id).toBe(0);
    expect(nearestReach(reaches, 150, 40, 30)?.id).toBe(1);
    // Beyond the ends of a line, the nearest end counts.
    expect(nearestReach(reaches, 220, -5, 30)?.id).toBe(0);
    expect(nearestReach(reaches, 150, 200, 30)).toBeNull();
    expect(nearestReach([], 0, 0, 30)).toBeNull();
    // A reach of one point is found at that point.
    expect(nearestReach([reach(4, [10, 10])], 12, 10, 5)?.id).toBe(4);
  });

  it("names where a wind blows from, to eight points", () => {
    expect(compassFrom(0)).toBe("the north");
    expect(compassFrom(270)).toBe("the west");
    expect(compassFrom(215)).toBe("the south-west");
    expect(compassFrom(359)).toBe("the north");
    expect(compassFrom(-90)).toBe("the west");
  });

  it("says only what is certain of a river's rise: the reach, its flow, what it will run at", () => {
    const r = reach(12, [], 3.4);
    expect(riverPreview(r, 34, 3, 1.3)).toBe(
      "Reach 12, about 14 m wide, carries 3.4 m³/s in the mean; the rivers are flowing at 130% of their mean today. " +
        "It will run at 34 m³/s for 3 days; where the water goes is the land's.",
    );
    expect(riverPreview(r, 170, 1, 2.4)).toContain("flowing at 2.4 times their mean today");
    expect(riverPreview(r, 170, 1, 1.01)).toContain("flowing at their mean today");
    expect(riverPreview(r, 170, 1, null)).toBe(
      "Reach 12, about 14 m wide, carries 3.4 m³/s in the mean. It will run at 170 m³/s for a day; where the water goes is the land's.",
    );
    // Never a forecast of what floods or is lost.
    expect(riverPreview(r, 170, 1, 1)).not.toMatch(/flood|lost|damage|spoil/i);
  });

  it("says only what is certain of a storm: its wind, the day's wind, and that the world's own storms stay", () => {
    const today = { windMs: 4, windFromDeg: 250, windWords: "a gentle breeze from the west-south-west" } as DayWeather;
    expect(stormPreview(45, 270, today)).toBe(
      "Today's wind will blow at 45 m/s from the west on every building; the world's own storms are unchanged. " +
        "Today so far: a gentle breeze from the west-south-west.",
    );
    expect(stormPreview(28, 0, { ...today, windWords: "" })).toContain("Today so far: 4 m/s from the west.");
    expect(stormPreview(28, 0, null)).toBe(
      "Today's wind will blow at 28 m/s from the north on every building; the world's own storms are unchanged.",
    );
    expect(stormPreview(45, 270, today)).not.toMatch(/torn|damage|lost/i);
  });
});

describe("the Set-alight tool's preview", () => {
  const today = {
    windMs: 3.2,
    windFromDeg: 268,
    gustMs: 6.8,
    fuelMoisture: 0.09,
    fuelUsual: 0.14,
    windWords: "a gentle breeze from the west; thatch drier than usual",
    fuelExtinction: 0.35,
    fuelTooDamp: false,
  } as DayWeather;
  const head =
    "Click a building to set it alight: its covering catches, and whether the fire spreads is the wind's, " +
    "the dryness's and the gaps'.";

  it("says what a click does, and today's wind and fuel dryness, as facts of today", () => {
    expect(firePreview(today)).toBe(
      `${head} Today: 3 m/s from the west, gusts to 7 m/s. ` +
        "Thatch and dry fuel: drier than usual (moisture 9% against 14%); " +
        "the damper the fuel, the more heat a neighbour's covering needs to catch.",
    );
    expect(firePreview({ ...today, windMs: 0.2 })).toContain("Today: calm.");
    // Half a metre a second is wind, not calm.
    expect(firePreview({ ...today, windMs: 0.5 })).toContain(" m/s from the west, gusts to 7 m/s.");
    expect(firePreview(today)).not.toMatch(/will spread|will burn|lost|forecast/i);
  });

  it("says the fuel cannot catch, and what that means, when the kernel says it is too damp", () => {
    const damp = { ...today, fuelMoisture: 0.38, fuelTooDamp: true };
    expect(firePreview(damp)).toBe(
      `${head} Today: 3 m/s from the west, gusts to 7 m/s. ` +
        "Thatch and dry fuel: too damp to catch (moisture 38% against 14%; fuel at 35% or more does not catch); " +
        "the building clicked still catches, but no neighbour's covering can catch from it today.",
    );
    // The page goes by the kernel's verdict, not by the figures.
    expect(firePreview({ ...today, fuelMoisture: 0.38 })).not.toMatch(/too damp|cannot catch/);
    expect(firePreview(damp)).not.toMatch(/will spread|will burn|lost|forecast/i);
  });

  it("leaves out what the host did not send", () => {
    expect(firePreview(null)).toBe(head);
    // A host before wire 1.67: no wind, no fuel.
    expect(firePreview({ ...today, windMs: 0, gustMs: 0, fuelMoisture: 0, fuelUsual: 0 })).toBe(head);
    // Wind but no fuel figure.
    expect(firePreview({ ...today, fuelMoisture: 0 })).toBe(`${head} Today: 3 m/s from the west, gusts to 7 m/s.`);
  });
});
