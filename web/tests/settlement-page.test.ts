import { describe, expect, it } from "vitest";

import type { PeopleYear, TravelYear } from "../src/net/messages.js";
import {
  formatMinutes,
  fromFounding,
  peopleChartLabel,
  peopleLine,
  peopleSummary,
  peopleYearRows,
  travelCompareText,
  travelGroupRows,
  travelModesText,
  travelPurposeRows,
  travelSummary,
  travelYearName,
  yearOf,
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
    // One person is one.
    const one = { ...years[1]!, start: 1, born: 0, died: 0, came: 1, went: 0, end: 2 };
    expect(peopleSummary([one])).toBe("Over 1 year: 0 born, 0 died, 1 came and 0 went; 1 person became 2.");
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

/** Year 3 so far of a farming village's travel, as the kernel words it (wire 1.121). */
const travel: TravelYear = {
  year: 3,
  days: 1240,
  minutesADay: 41.66,
  groups: [
    { name: "farming households", days: 900, minutesADay: 52.4, median: "45–60 min" },
    { name: "the young", days: 340, minutesADay: 6.2, median: "under 15 min" },
  ],
  purposes: [
    { name: "farm", trips: 610, minutes: 24800, minutesADay: 20 },
    { name: "fetch water", trips: 1500, minutes: 9920, minutesADay: 8 },
    { name: "gather", trips: 90, minutes: 3720, minutesADay: 3 },
  ],
  modes: [
    { name: "on foot", trips: 2180, minutes: 37000, minutesADay: 29.8 },
    { name: "by boat", trips: 20, minutes: 1440, minutesADay: 1.2 },
  ],
  waits: 3,
  waitedMin: 12.4,
};

describe("a settlement's travel", () => {
  it("names its year, so far while the clock is in it", () => {
    expect(yearOf(0)).toBe(1);
    expect(yearOf(YEAR - 1)).toBe(1);
    expect(yearOf(2 * YEAR + 5)).toBe(3);
    expect(travelYearName(travel, 3)).toBe("Year 3 so far");
    expect(travelYearName(travel, 4)).toBe("Year 3");
  });

  it("says its minutes a day by group, by purpose and by mode, in the kernel's order", () => {
    expect(formatMinutes(4.25)).toBe("4.3 min");
    expect(formatMinutes(1204.4)).toBe("1,204 min");
    expect(travelSummary(travel)).toBe("42 min a day on average, over 1,240 days its people lived there.");
    expect(travelGroupRows(travel)).toEqual([
      { group: "farming households", days: "900", minutes: "52 min", median: "45–60 min" },
      { group: "the young", days: "340", minutes: "6.2 min", median: "under 15 min" },
    ]);
    expect(travelPurposeRows(travel).map((r) => [r.purpose, r.trips, r.minutes])).toEqual([
      ["farm", "610", "20 min"],
      ["fetch water", "1,500", "8.0 min"],
      ["gather", "90", "3.0 min"],
    ]);
    expect(travelPurposeRows(travel, 1)).toHaveLength(1);
    expect(travelModesText(travel)).toBe(
      "Trips on foot 99% (2,180), by boat 1% (20); 3 waits at bottlenecks, 12 min in all.",
    );
    expect(travelModesText({ ...travel, modes: [], waits: 0 })).toBe("");
  });

  it("words its edges: ten minutes whole, nothing below none, one day, one wait, a group with no median", () => {
    expect(formatMinutes(9.96)).toBe("10.0 min");
    expect(formatMinutes(10)).toBe("10 min");
    expect(formatMinutes(-3)).toBe("0.0 min");
    expect(travelSummary({ ...travel, days: 1 })).toBe("42 min a day on average, over 1 day its people lived there.");
    expect(travelModesText({ ...travel, modes: [], waits: 1, waitedMin: 4 })).toBe(
      "1 wait at bottlenecks, 4.0 min in all.",
    );
    const groups = [{ name: "the old", days: 3, minutesADay: 0, median: "" }];
    expect(travelGroupRows({ ...travel, groups })).toEqual([
      { group: "the old", days: "3", minutes: "0.0 min", median: "–" },
    ]);
  });

  it("gives the comparison its latest year", () => {
    expect(travelCompareText([{ ...travel, year: 2, minutesADay: 30 }, travel], 3)).toBe(
      "42 min a day, year 3 so far; most for farm, 20 min",
    );
    expect(travelCompareText([{ ...travel, purposes: [] }], 4)).toBe("42 min a day, year 3");
    expect(travelCompareText([], 3)).toBe("");
  });
});
