import { describe, expect, it } from "vitest";

import type { PeopleYear } from "../src/net/messages.js";
import {
  fromFounding,
  peopleChartLabel,
  peopleLine,
  peopleSummary,
  peopleYearRows,
} from "../src/settlement-page.js";
import { polylinePoints } from "../src/wealth.js";

const YEAR = 365 * 24 * 60;

/** Three years of a settlement founded on 1 March of year 1 at 06:00, counted from the minute
 * after. */
const years: PeopleYear[] = [
  { year: 1, fromMinute: 59 * 1440 + 361, start: 30, born: 2, died: 1, came: 0, went: 0, end: 31 },
  { year: 2, fromMinute: YEAR, start: 31, born: 3, died: 2, came: 4, went: 1, end: 35 },
  { year: 3, fromMinute: 2 * YEAR, start: 35, born: 0, died: 3, came: 0, went: 2, end: 30 },
];

describe("a settlement's people a year", () => {
  it("each year's start, less and more, is its end and the next year's start", () => {
    for (const [k, y] of years.entries()) {
      expect(y.start + y.born - y.died + y.came - y.went).toBe(y.end);
      if (k + 1 < years.length) expect(years[k + 1]!.start).toBe(y.end);
    }
  });

  it("knows the year counted from the founding", () => {
    expect(years.map(fromFounding)).toEqual([true, false, false]);
  });

  it("lists the latest years newest first, nothing as a dash", () => {
    const rows = peopleYearRows(years);
    expect(rows.map((r) => r.year)).toEqual(["3", "2", "1 (from its founding)"]);
    expect(rows[0]).toEqual({ year: "3", start: "35", born: "–", died: "3", came: "–", went: "2", end: "30" });
    expect(peopleYearRows(years, 2).map((r) => r.year)).toEqual(["3", "2"]);
    expect(peopleYearRows([])).toEqual([]);
  });

  it("draws the people at each year's start and the last year's end, up to the most it had", () => {
    const { points, top } = peopleLine(years, 90, 35);
    expect(top).toBe(35);
    expect(points).toBe("0.0,5.0 30.0,4.0 60.0,0.0 90.0,5.0");
    expect(peopleLine([], 90, 35)).toEqual({ points: "", top: 0 });
    // One year: its start and its end.
    expect(peopleLine(years.slice(0, 1), 100, 31).points).toBe("0.0,1.0 100.0,0.0");
    // A settlement with nobody: a line along the bottom, not a division by nothing.
    const empty = { ...years[1]!, start: 0, born: 0, died: 0, came: 0, went: 0, end: 0 };
    expect(peopleLine([empty], 10, 10)).toEqual({ points: "0.0,10.0 10.0,10.0", top: 1 });
  });

  it("says what the chart shows and sums the years", () => {
    expect(peopleChartLabel(years)).toBe(
      "People at each year's start from year 1 to year 3: 30, 31, 35, and 30 at its end",
    );
    expect(peopleSummary(years)).toBe("Over 3 years: 5 born, 6 died, 4 came and 3 went; 30 people became 30.");
    expect(peopleSummary(years.slice(0, 1))).toBe(
      "Over 1 year: 2 born, 1 died, 0 came and 0 went; 30 people became 31.",
    );
    expect(peopleChartLabel([])).toBe("");
    expect(peopleSummary([])).toBe("");
  });
});

describe("polyline points", () => {
  it("spaces values across the box, 0 at the bottom, clamped, one value drawn level", () => {
    expect(polylinePoints([0, 0.5, 1], 100, 50)).toBe("0.0,50.0 50.0,25.0 100.0,0.0");
    expect(polylinePoints([-1, 2], 10, 10)).toBe("0.0,10.0 10.0,0.0");
    expect(polylinePoints([0.5], 10, 10)).toBe("0.0,5.0 10.0,5.0");
    expect(polylinePoints([], 10, 10)).toBe("");
  });
});
