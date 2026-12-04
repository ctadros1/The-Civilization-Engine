// A settlement's page (plan §2, "History: every entity has a timeline"; §8 34, fourth item): what
// the page says about its people a year. Pure functions. The kernel counts each year from its
// residents' histories (wire 1.118); the observer only shows the counts.

import { polylinePoints } from "./wealth.js";
import type { PeopleYear } from "./net/messages.js";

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
