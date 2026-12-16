// A settlement's page (plan §2, "History: every entity has a timeline"; §8 34, fourth item): what
// the page says about its people a year and its travel. Pure functions. The kernel counts each
// year from its residents' histories (wire 1.118) and its travel in its tally (wire 1.121); the
// observer only shows the counts.

import { polylinePoints } from "./wealth.js";
import type { PeopleYear, TravelYear } from "./net/messages.js";

/** Minutes in the kernel's 365-day year. */
const MINUTES_PER_YEAR = 365 * 24 * 60;

/** Years of its people a year the page's table lists, newest first. */
export const PEOPLE_YEARS_SHOWN = 10;

/** A row of the people-a-year table. */
export interface PeopleYearRow {
  /** "2", or "1 (from its founding)" for the year it was founded. */
  year: string;
  start: string;
  born: string;
  died: string;
  came: string;
  went: string;
  end: string;
}

/** Whether year `y` was counted from the settlement's founding rather than the year's start. */
export function fromFounding(y: PeopleYear): boolean {
  return y.fromMinute !== (y.year - 1) * MINUTES_PER_YEAR;
}

/** The latest `shown` years, newest first. A count of nothing reads as a dash. */
export function peopleYearRows(years: PeopleYear[], shown = PEOPLE_YEARS_SHOWN): PeopleYearRow[] {
  const n = (v: number) => (v === 0 ? "–" : String(v));
  return years
    .slice(-shown)
    .reverse()
    .map((y) => ({
      year: fromFounding(y) ? `${y.year} (from its founding)` : String(y.year),
      start: String(y.start),
      born: n(y.born),
      died: n(y.died),
      came: n(y.came),
      went: n(y.went),
      end: String(y.end),
    }));
}

/**
 * Its people at each year's start and at the last year's end as SVG polyline points in a
 * `width` × `height` box, from none at the bottom to `top`, the most it had, at the top. Empty
 * with no year.
 */
export function peopleLine(
  years: PeopleYear[],
  width: number,
  height: number,
): { points: string; top: number } {
  if (years.length === 0) return { points: "", top: 0 };
  const counts = [...years.map((y) => y.start), years.at(-1)!.end];
  const top = Math.max(1, ...counts);
  return { points: polylinePoints(counts.map((c) => c / top), width, height), top };
}

/** What the chart shows, for those who cannot see it: "People at each year's start from year 1
 * to year 4: 30, 31, 35 and 34 at its end". */
export function peopleChartLabel(years: PeopleYear[]): string {
  if (years.length === 0) return "";
  const first = years[0]!;
  const last = years.at(-1)!;
  const counts = years.map((y) => y.start).join(", ");
  return `People at each year's start from year ${first.year} to year ${last.year}: ${counts}, and ${last.end} at its end`;
}

// ---- Its travel (§8 34, eighth item; M8b slice CR; wire 1.121) ----------------------------

/** The calendar year a simulation minute falls in (year 1 begins at minute 0). */
export function yearOf(minute: number): number {
  return Math.floor(minute / MINUTES_PER_YEAR) + 1;
}

/** "4.2 min", "32 min", "1,204 min". */
export function formatMinutes(m: number): string {
  const v = Math.max(0, m);
  return `${v < 10 ? v.toFixed(1) : Math.round(v).toLocaleString("en-US")} min`;
}

/** A year of travel's name: "Year 3 so far" for the year the clock is in, else "Year 2". */
export function travelYearName(y: TravelYear, thisYear: number): string {
  return y.year === thisYear ? `Year ${y.year} so far` : `Year ${y.year}`;
}

/** The year in a sentence: "32 min a day on average, over 1,240 days its people lived there." */
export function travelSummary(y: TravelYear): string {
  const days = `${y.days.toLocaleString("en-US")} day${y.days === 1 ? "" : "s"}`;
  return `${formatMinutes(y.minutesADay)} a day on average, over ${days} its people lived there.`;
}

/** A row of the travel-by-group table. */
export interface TravelGroupRow {
  group: string;
  days: string;
  minutes: string;
  median: string;
}

/** Its residents by what their household lives by, in the kernel's order. */
export function travelGroupRows(y: TravelYear): TravelGroupRow[] {
  return y.groups.map((g) => ({
    group: g.name,
    days: g.days.toLocaleString("en-US"),
    minutes: formatMinutes(g.minutesADay),
    median: g.median || "–",
  }));
}

/** Purposes of travel the page's table lists, the most minutes first. */
export const TRAVEL_PURPOSES_SHOWN = 8;

/** A row of the travel-by-purpose table. */
export interface TravelPurposeRow {
  purpose: string;
  trips: string;
  minutes: string;
}

/** Its purposes, the most minutes first, as the kernel orders them, the first `shown`. */
export function travelPurposeRows(y: TravelYear, shown = TRAVEL_PURPOSES_SHOWN): TravelPurposeRow[] {
  return y.purposes.slice(0, shown).map((p) => ({
    purpose: p.name,
    trips: p.trips.toLocaleString("en-US"),
    minutes: formatMinutes(p.minutesADay),
  }));
}

/** Its modes and waits in a sentence: "Trips on foot 98% (1,203), by boat 2% (20); 3 waits at
 * bottlenecks, 12 min in all." "" with no trip and no wait. */
export function travelModesText(y: TravelYear): string {
  const trips = y.modes.reduce((n, m) => n + m.trips, 0);
  const parts: string[] = [];
  if (trips > 0) {
    const shares = y.modes.map(
      (m) => `${m.name} ${Math.round((100 * m.trips) / trips)}% (${m.trips.toLocaleString("en-US")})`,
    );
    parts.push(`Trips ${shares.join(", ")}`);
  }
  if (y.waits > 0) {
    parts.push(`${y.waits} wait${y.waits === 1 ? "" : "s"} at bottlenecks, ${formatMinutes(y.waitedMin)} in all`);
  }
  return parts.length > 0 ? `${parts.join("; ")}.` : "";
}

/** The latest year in a cell of the comparison: "32 min a day, year 3 so far; most for farm,
 * 12 min"; "" with no year. */
export function travelCompareText(years: TravelYear[], thisYear: number): string {
  const y = years.at(-1);
  if (!y) return "";
  const top = y.purposes[0];
  const most = top ? `; most for ${top.name}, ${formatMinutes(top.minutesADay)}` : "";
  return `${formatMinutes(y.minutesADay)} a day, ${travelYearName(y, thisYear).toLowerCase()}${most}`;
}

/** The years in a sentence: "Over 3 years: 9 born, 4 died, 6 came and 2 went; 30 people became
 * 39." */
export function peopleSummary(years: PeopleYear[]): string {
  if (years.length === 0) return "";
  const sum = (pick: (y: PeopleYear) => number) => years.reduce((a, y) => a + pick(y), 0);
  const first = years[0]!;
  const last = years.at(-1)!;
  const span = years.length === 1 ? "Over 1 year" : `Over ${years.length} years`;
  return (
    `${span}: ${sum((y) => y.born)} born, ${sum((y) => y.died)} died, ` +
    `${sum((y) => y.came)} came and ${sum((y) => y.went)} went; ` +
    `${first.start} ${first.start === 1 ? "person" : "people"} became ${last.end}.`
  );
}
