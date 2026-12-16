import { describe, expect, it } from "vitest";

import type { Clock, WeatherMonth, WeatherReport } from "../src/net/messages.js";
import {
  fuelText,
  fuelWord,
  monthRows,
  monthText,
  rainText,
  rainWord,
  seasonOf,
  tempText,
  yearRows,
  years,
} from "../src/weather.js";

function month(over: Partial<WeatherMonth> = {}): WeatherMonth {
  return {
    year: 2,
    month: 4,
    days: 31,
    precipMm: 80,
    usualMm: 80,
    wetDays: 13,
    meanC: 13.5,
    usualC: 13.5,
    minC: 2,
    maxC: 25,
    frostDays: 0,
    snowDays: 0,
    soil: 0.8,
    held: false,
    ...over,
  };
}

function report(months: WeatherMonth[]): WeatherReport {
  return { rev: 7, heightM: 150, annualMm: 800, today: null, months, month: 0, drought: "", climate: "" };
}

describe("the weather panel's words", () => {
  it("names months and compares rain and warmth with the usual", () => {
    expect(monthText({ year: 3, month: 4 })).toBe("May 3");
    expect(rainText(91.6, 80.4)).toBe("92 (80)");
    expect(tempText(13.9, 13.5)).toBe("13.9 (+0.4)");
    expect(tempText(12.0, 13.5)).toBe("12.0 (−1.5)");
    expect(tempText(13.5, 13.5)).toBe("13.5 (±0.0)");
    expect(rainWord(30, 80)).toBe("very dry");
    expect(rainWord(60, 80)).toBe("dry");
    expect(rainWord(80, 80)).toBe("");
    expect(rainWord(110, 80)).toBe("wet");
    expect(rainWord(200, 80)).toBe("very wet");
  });

  it("lists the newest months first, the month under way against its usual so far", () => {
    const rows = monthRows(
      report([month({ month: 3, days: 30, precipMm: 30 }), month({ month: 4, days: 10, precipMm: 10, usualMm: 93 })]),
    );
    expect(rows.map((r) => r.month)).toEqual(["May 2", "Apr 2"]);
    // Ten days of May usually bring 30 mm of its 93.
    expect(rows[0]).toMatchObject({ rain: "10 (30)", rainWord: "", partial: true });
    expect(rows[1]).toMatchObject({ rainWord: "very dry", partial: false, soil: "80%" });
  });

  it("marks the months the observer's drought held", () => {
    const rows = monthRows(report([month({ month: 3, held: true }), month({ month: 4 })]));
    expect(rows.map((r) => [r.month, r.held])).toEqual([
      ["May 2", false],
      ["Apr 2", true],
    ]);
  });

  it("sums calendar years from their months, a year not lived whole saying how much was", () => {
    const all: WeatherMonth[] = [];
    for (let m = 2; m < 12; m++) all.push(month({ year: 0, month: m, days: [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m] }));
    for (let m = 0; m < 12; m++) all.push(month({ year: 1, month: m, days: [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m], precipMm: 40, usualMm: 80 }));
    const ys = years(all);
    expect(ys.map((y) => y.year)).toEqual([0, 1]);
    expect(ys[1]).toMatchObject({ months: 12, days: 365, precipMm: 480, usualMm: 960 });
    const rows = yearRows(report(all));
    // Half the usual is dry; under half, very dry.
    expect(rows[0]).toMatchObject({ year: "1", rainWord: "dry", partial: false });
    expect(rows[1]).toMatchObject({ year: "0 (306 days)", rainWord: "", partial: true });
  });
});

describe("the season on the map", () => {
  it("comes from the clock's month and today's weather", () => {
    const clock = {
      month: 2,
      weather: {
        precipMm: 0,
        meanC: -2,
        minC: -6,
        maxC: 1,
        snowMm: 20,
        soil: 0.95,
        words: "-2 °C, dry; snow lying",
        snowLineM: 150,
      },
    } as Clock;
    expect(seasonOf(clock)).toEqual({ month: 1, soil: 0.95, snowLineM: 150 });
    expect(seasonOf({ ...clock, weather: null })).toBeNull();
    expect(seasonOf(null)).toBeNull();
  });
});

describe("today's fire danger", () => {
  it("says how dry thatch is against an average day, by the kernel's bands", () => {
    expect(fuelText(0.09, 0.14)).toBe("Thatch and dry fuel: drier than usual (moisture 9% against 14%)");
    expect(fuelText(0.14, 0.14)).toBe("Thatch and dry fuel: about as dry as usual (moisture 14% against 14%)");
    expect(fuelText(0.05, 0.14)).toBe(
      "Thatch and dry fuel: tinder-dry, far drier than usual (moisture 5% against 14%)",
    );
    expect(fuelText(0.2, 0.14)).toBe("Thatch and dry fuel: damper than usual (moisture 20% against 14%)");
    expect(fuelText(0.6, 0.14)).toBe("Thatch and dry fuel: far damper than usual (moisture 60% against 14%)");
    // Whole per cents, to the nearest.
    expect(fuelText(0.146, 0.137)).toBe("Thatch and dry fuel: about as dry as usual (moisture 15% against 14%)");
  });

  it("puts each band's edge where the kernel does", () => {
    expect(fuelWord(0.5, 1)).toBe("tinder-dry, far drier than usual");
    expect(fuelWord(0.51, 1)).toBe("drier than usual");
    expect(fuelWord(0.8, 1)).toBe("drier than usual");
    expect(fuelWord(0.81, 1)).toBe("about as dry as usual");
    expect(fuelWord(1.24, 1)).toBe("about as dry as usual");
    expect(fuelWord(1.25, 1)).toBe("damper than usual");
    expect(fuelWord(1.99, 1)).toBe("damper than usual");
    expect(fuelWord(2, 1)).toBe("far damper than usual");
  });

  it("never says fuel cannot catch unless the kernel says so: the page compares no figures", () => {
    for (const m of [0.3, 0.35, 0.5, 0.6, 1]) {
      expect(fuelText(m, 0.13)).not.toMatch(/catch|wet through|cannot/i);
      // The moisture of extinction alone, without the kernel's verdict, says nothing more.
      expect(fuelText(m, 0.13, false, 0.35)).not.toMatch(/catch|wet through|cannot/i);
    }
  });

  it("says fuel is too damp to catch when the kernel says so (wire 1.122)", () => {
    expect(fuelText(0.38, 0.14, true, 0.35)).toBe(
      "Thatch and dry fuel: too damp to catch (moisture 38% against 14%; fuel at 35% or more does not catch)",
    );
    // Without a usual, the figure for today; without the moisture of extinction, no rule.
    expect(fuelText(0.38, 0, true, 0.35)).toBe(
      "Thatch and dry fuel: too damp to catch (moisture 38% today; fuel at 35% or more does not catch)",
    );
    expect(fuelText(0.38, 0.14, true, 0)).toBe("Thatch and dry fuel: too damp to catch (moisture 38% against 14%)");
    expect(fuelText(0.38, 0.14, true, Number.NaN)).toBe(
      "Thatch and dry fuel: too damp to catch (moisture 38% against 14%)",
    );
    // Still nothing without a moisture.
    expect(fuelText(0, 0.14, true, 0.35)).toBe("");
  });

  it("says nothing without a moisture, and only the figure without a usual", () => {
    // A host before wire 1.67 sends 0.
    expect(fuelText(0, 0)).toBe("");
    expect(fuelText(0, 0.14)).toBe("");
    expect(fuelText(Number.NaN, 0.14)).toBe("");
    expect(fuelText(-0.1, 0.14)).toBe("");
    expect(fuelText(Number.POSITIVE_INFINITY, 0.14)).toBe("");
    expect(fuelText(0.09, 0)).toBe("Thatch and dry fuel: moisture 9% today");
    expect(fuelText(0.09, Number.NaN)).toBe("Thatch and dry fuel: moisture 9% today");
    expect(fuelText(0.09, Number.POSITIVE_INFINITY)).toBe("Thatch and dry fuel: moisture 9% today");
  });
});
