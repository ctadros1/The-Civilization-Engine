import { describe, expect, it } from "vitest";

import {
  formatBytes,
  formatDays,
  formatDistance,
  formatKg,
  formatSimMinute,
  formatSpeed,
  litHomesText,
  keepingUpText,
  saveLineText,
  simDate,
} from "../src/format.js";
import {
  WATER_LAKE,
  WATER_LAND,
  WATER_OCEAN,
  baseLevel,
  classes,
  contourInterval,
  elevations,
  seasonKey,
  seasonal,
  shade,
} from "../src/map/shade.js";
import {
  RasterFormat,
  RasterLayer,
  type EventItem,
  type RasterTile,
} from "../src/net/messages.js";
import { MAX_EVENTS, mergeEvents } from "../src/state.js";

describe("calendar", () => {
  it("matches civ-core's 365-day calendar", () => {
    // civ-core DEFAULT_WORLD_START: year 1, March 1, 06:00.
    expect(simDate(85_320)).toEqual({ year: 1, month: 3, day: 1, hour: 6, minute: 0 });
    expect(formatSimMinute(85_320)).toBe("Year 1 · Mar 1 · 06:00");
    expect(simDate(0)).toEqual({ year: 1, month: 1, day: 1, hour: 0, minute: 0 });
    // The last minute of February and of the year.
    expect(simDate(59 * 1440 - 1)).toEqual({ year: 1, month: 2, day: 28, hour: 23, minute: 59 });
    expect(simDate(365 * 1440 - 1)).toEqual({
      year: 1,
      month: 12,
      day: 31,
      hour: 23,
      minute: 59,
    });
    expect(simDate(365 * 1440)).toEqual({ year: 2, month: 1, day: 1, hour: 0, minute: 0 });
  });

  it("says how the world keeps up with the speed chosen (wire 1.126)", () => {
    const pace = (words: string, achievedSpeed: number | null, owedSeconds: number) =>
      keepingUpText({ words, achievedSpeed, owedSeconds }, 96);
    // Nothing told: paused, an Accelerated speed, Max or an older host.
    expect(keepingUpText(null, 96)).toBe("");
    // The achieved speed and what is owed are told in every state, keeping pace too.
    expect(pace("keeping pace", 96, 0.4)).toBe("keeping pace · 1.0× · 0 s owed");
    expect(pace("keeping pace", 120, 1.8)).toBe("keeping pace · 1.3× · 2 s owed");
    expect(pace("behind", 38.4, 12.4)).toBe("behind · 0.4× · 12 s owed");
    expect(pace("behind", 4.8, 30)).toBe("behind · 0.05× · 30 s owed");
    expect(pace("catching up", 120, 3)).toBe("catching up · 1.3× · 3 s owed");
    // The speed is not known yet.
    expect(pace("behind", null, 15)).toBe("behind · 15 s owed");
  });

  it("formats speeds, distances and sizes", () => {
    expect(formatSpeed(96, 96)).toBe("1×");
    expect(formatSpeed(960, 96)).toBe("10×");
    expect(formatSpeed(57_600, 96)).toBe("600×");
    expect(formatSpeed(Infinity, 96)).toBe("Max");
    expect(formatDistance(850)).toBe("850 m");
    expect(formatDistance(16_384)).toBe("16.4 km");
    expect(formatBytes(15_121_098)).toBe("14.4 MB");
    expect(formatBytes(900)).toBe("900 B");
  });

  it("notes homes lit by lamps, and nothing when none is", () => {
    expect(litHomesText(0)).toBe("");
    expect(litHomesText(1)).toBe(" · 1 home lit");
    expect(litHomesText(4)).toBe(" · 4 homes lit");
  });
});

function tile(format: RasterFormat, width: number, height: number, data: number[]): RasterTile {
  return {
    layer: RasterLayer.Elevation,
    level: 0,
    x0: 0,
    y0: 0,
    width,
    height,
    format,
    scale: 0.5,
    offset: 10,
    data: new Uint8Array(data),
    fullWidth: width,
    fullHeight: height,
  };
}

describe("save lines", () => {
  it("names a branch from its folder and leaves the first line plain", () => {
    expect(saveLineText("old-river-valley-3f9a12c0/g0000000004-auto.tcesave")).toBe("");
    expect(saveLineText("old-river-valley-3f9a12c0-b1/g0000000001-auto.tcesave")).toBe("branch 1");
    expect(saveLineText("world-abababab-b12/g0000000003-manual.tcesave")).toBe("branch 12");
  });

  it("does not take a world's own name for a branch", () => {
    // A world named "Plan B" has the folder plan-b-<id8>; only a suffix after the id is a branch.
    expect(saveLineText("plan-b-3f9a12c0/g0000000001-auto.tcesave")).toBe("");
    expect(saveLineText("side-b2-3f9a12c0/g0000000001-auto.tcesave")).toBe("");
    expect(saveLineText("g0000000001-manual.tcesave")).toBe("");
    // Only as the kernel names a branch folder: a whole id of eight lower-case hex digits, then
    // a number from 1 with no leading 0, ending the folder's name.
    for (const folder of [
      "w-3f9a12c0-b0",
      "w-3f9a12c0-b01",
      "w-3F9A12C0-b1",
      "w-3f9a12c-b1",
      "w-3f9a12c0-b",
      "w-3f9a12c0-b1x",
    ]) {
      expect(saveLineText(`${folder}/g0000000001-auto.tcesave`), folder).toBe("");
    }
  });
});

describe("map shading", () => {
  it("chooses a base level that fits 1024 samples a side", () => {
    expect(baseLevel(256, 256)).toBe(0);
    expect(baseLevel(1024, 1024)).toBe(0);
    expect(baseLevel(2048, 2048)).toBe(1);
    expect(baseLevel(4096, 1024)).toBe(2);
  });

  it("dequantises elevation and reads water classes", () => {
    // U16 little-endian: 4 and 258.
    expect(Array.from(elevations(tile(RasterFormat.U16, 2, 1, [4, 0, 2, 1])))).toEqual([12, 139]);
    expect(() => elevations(tile(RasterFormat.U8, 2, 1, [1, 2]))).toThrow();
    expect(Array.from(classes(tile(RasterFormat.U8, 2, 1, [0, 3])))).toEqual([0, 3]);
  });

  it("picks round contour intervals", () => {
    expect(contourInterval(550)).toBe(50);
    expect(contourInterval(160)).toBe(10);
    expect(contourInterval(0)).toBe(0);
  });

  it("colours water by class and lights slopes facing the north-west", () => {
    const w = 5;
    const h = 1;
    const opts = { cellM: 8, seaLevelM: 0, minM: -20, maxM: 100 };
    const water = new Uint8Array([WATER_OCEAN, WATER_LAKE, WATER_LAND, WATER_LAND, WATER_LAND]);
    const flat = shade(new Float32Array([-10, 50, 50, 50, 50]), water, w, h, opts);
    expect(flat.length).toBe(w * h * 4);
    // Ocean and lake are blue-dominant; land is not.
    expect(flat[2]!).toBeGreaterThan(flat[0]!);
    expect(flat[6]!).toBeGreaterThan(flat[4]!);
    expect(flat[13]!).toBeGreaterThanOrEqual(flat[14]!);
    // Ground rising to the east faces west and is lit more than ground falling to the east.
    const rising = shade(new Float32Array([0, 0, 40, 80, 120]), new Uint8Array(5), w, h, opts);
    const falling = shade(new Float32Array([120, 80, 40, 0, 0]), new Uint8Array(5), w, h, opts);
    expect(rising[12]! / falling[12]!).toBeGreaterThan(1);
  });

  it("tints the land by the season and whitens it above the snow line", () => {
    const green: [number, number, number] = [104, 133, 88];
    const may = { month: 4, soil: 0.9, snowLineM: Infinity };
    // A moist May is the land as drawn; without a season, too.
    expect(seasonal(green, 100, may)).toEqual(green);
    expect(seasonal(green, 100, undefined)).toEqual(green);
    // January's land is duller and browner: less green against red.
    const jan = seasonal(green, 100, { ...may, month: 0 });
    expect(jan[1] / jan[0]).toBeLessThan(green[1] / green[0]);
    // A dry July yellows it.
    const july = seasonal(green, 100, { ...may, month: 6, soil: 0.1 });
    expect(july[0]).toBeGreaterThan(green[0] + 20);
    // Snow lies above its line: near white, and whiter higher up; below, nothing changes.
    const snowy = { ...may, month: 1, snowLineM: 300 };
    const below = seasonal(green, 290, snowy);
    const at = seasonal(green, 300, snowy);
    const above = seasonal(green, 400, snowy);
    expect(below).toEqual(seasonal(green, 290, { ...snowy, snowLineM: Infinity }));
    expect(at[2]).toBeGreaterThan(180);
    expect(above[0]).toBeGreaterThan(at[0]);
    expect(Math.min(...above)).toBeGreaterThan(230);
    // The map is shaded again only when what shows changes.
    expect(seasonKey(may)).toBe(seasonKey({ ...may, soil: 0.91 }));
    expect(seasonKey(may)).not.toBe(seasonKey({ ...may, month: 5 }));
    expect(seasonKey(snowy)).not.toBe(seasonKey({ ...snowy, snowLineM: 400 }));
    expect(seasonKey(null)).toBe("");
  });
});

describe("event log", () => {
  const event = (id: number): EventItem => ({
    id,
    simMinute: 0,
    unixMs: 0,
    kind: "info",
    text: `${id}`,
  });

  it("skips events it already has and keeps the newest", () => {
    const merged = mergeEvents([event(1), event(2)], [event(2), event(3)]);
    expect(merged.map((e) => e.id)).toEqual([1, 2, 3]);
    const many = Array.from({ length: MAX_EVENTS + 10 }, (_, i) => event(i + 1));
    const capped = mergeEvents([], many);
    expect(capped.length).toBe(MAX_EVENTS);
    expect(capped[0]!.id).toBe(11);
  });
});

describe("supplies", () => {
  it("read as days and kilograms", () => {
    expect(formatDays(4.24)).toBe("4.2 days");
    expect(formatDays(1)).toBe("1.0 day");
    expect(formatDays(212.4)).toBe("212 days");
    expect(formatDays(1234.6)).toBe("1,235 days");
    expect(formatDays(-3)).toBe("0.0 days");
    expect(formatKg(3.44)).toBe("3.4 kg");
    expect(formatKg(6354.2)).toBe("6,354 kg");
  });
});
