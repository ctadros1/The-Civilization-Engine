// Plain-words formatting for the panels. The calendar mirrors civ-core's: 365-day years numbered
// from 1, no leap years, one tick per minute.

import type { WorldPace } from "./net/messages.js";

const MINUTES_PER_DAY = 24 * 60;
const MINUTES_PER_YEAR = 365 * MINUTES_PER_DAY;
const MONTH_STARTS = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

export interface SimDate {
  year: number;
  month: number;
  day: number;
  hour: number;
  minute: number;
}

/** The calendar date of a simulation minute. */
export function simDate(minutes: number): SimDate {
  const year = Math.floor(minutes / MINUTES_PER_YEAR) + 1;
  const inYear = minutes - (year - 1) * MINUTES_PER_YEAR;
  const dayOfYear = Math.floor(inYear / MINUTES_PER_DAY);
  let month = 0;
  while (month < 11 && dayOfYear >= MONTH_STARTS[month + 1]!) month++;
  const minuteOfDay = inYear - dayOfYear * MINUTES_PER_DAY;
  return {
    year,
    month: month + 1,
    day: dayOfYear - MONTH_STARTS[month]! + 1,
    hour: Math.floor(minuteOfDay / 60),
    minute: minuteOfDay % 60,
  };
}

const two = (n: number) => String(n).padStart(2, "0");

/** "Year 1 · Mar 4 · 06:24" */
export function formatSimDate(d: SimDate): string {
  return `Year ${d.year} · ${MONTHS[d.month - 1] ?? "?"} ${d.day} · ${two(d.hour)}:${two(d.minute)}`;
}

export function formatSimMinute(minutes: number): string {
  return formatSimDate(simDate(minutes));
}

/** The clock's note of homes lit by lamps for work now (wire 1.99): " · 3 homes lit", or nothing. */
export function litHomesText(lit: number): string {
  if (lit <= 0) return "";
  return lit === 1 ? " · 1 home lit" : ` · ${lit} homes lit`;
}

/** "1×", "3×", "10×" for a speed in simulated seconds per real second; "Max" for Max. */
export function formatSpeed(speed: number, speed1x: number): string {
  if (speed === Infinity) return "Max";
  const multiple = speed / speed1x;
  const text = Number.isInteger(multiple) ? String(multiple) : multiple.toFixed(1);
  return `${text}×`;
}

/**
 * How the world keeps up with the speed chosen (wire 1.126): "keeping pace", or with what it is
 * really lived at and the real time it is owed, "behind · 0.4× · 12 s owed". Nothing where the host
 * tells nothing.
 */
export function keepingUpText(pace: WorldPace | null, speed1x: number): string {
  if (!pace) return "";
  if (pace.words === "keeping pace") return pace.words;
  const parts = [pace.words];
  if (pace.achievedSpeed !== null) {
    const multiple = pace.achievedSpeed / speed1x;
    parts.push(`${multiple.toFixed(multiple < 0.1 ? 2 : 1)}×`);
  }
  parts.push(`${Math.round(pace.owedSeconds)} s owed`);
  return parts.join(" · ");
}

export function formatDistance(metres: number): string {
  if (Math.abs(metres) >= 1000) {
    const km = metres / 1000;
    return `${km >= 100 ? km.toFixed(0) : km.toFixed(1)} km`;
  }
  return `${Math.round(metres)} m`;
}

export function formatBytes(bytes: number): string {
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  if (bytes >= 1024) return `${Math.round(bytes / 1024)} kB`;
  return `${bytes} B`;
}

/**
 * The line a save belongs to, from its file's folder as the kernel names it
 * (`<world>-<id8>/...` for the line a world began, `<world>-<id8>-b<n>/...` for branch n, begun by
 * loading a save that was not its line's newest): "branch 2", or "" for the first line.
 */
export function saveLineText(file: string): string {
  const folder = file.split("/")[0] ?? "";
  const branch = /-[0-9a-f]{8}-b([1-9][0-9]*)$/.exec(folder);
  return branch ? `branch ${branch[1]}` : "";
}

export function formatPercent(fraction: number): string {
  return `${Math.round(fraction * 100)}%`;
}

/** Local wall-clock time of Unix milliseconds. */
export function formatWhen(unixMs: number): string {
  if (!unixMs) return "never";
  return new Date(unixMs).toLocaleString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

/** "2 min ago" style age of Unix milliseconds relative to `now`. */
export function formatAge(unixMs: number, now = Date.now()): string {
  if (!unixMs) return "never";
  const seconds = Math.max(0, Math.round((now - unixMs) / 1000));
  if (seconds < 45) return "just now";
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.round(minutes / 60);
  if (hours < 48) return `${hours} h ago`;
  return formatWhen(unixMs);
}

/** A size label for a map side: "2048 cells · 16 km". */
export function formatMapSize(cells: number, cellSizeM: number): string {
  return `${cells} cells · ${formatDistance(cells * cellSizeM)}`;
}

/** "07:12" for a simulation minute, with the date when it is not on `today`'s day. */
export function formatClockTime(minute: number, today?: number): string {
  const d = simDate(minute);
  const time = `${two(d.hour)}:${two(d.minute)}`;
  if (today === undefined || Math.floor(minute / MINUTES_PER_DAY) === Math.floor(today / MINUTES_PER_DAY)) {
    return time;
  }
  return `${MONTHS[d.month - 1] ?? "?"} ${d.day}, ${time}`;
}

/** "34", or "8 months" under two years. */
export function formatPersonAge(years: number): string {
  if (years < 2) {
    const months = Math.max(0, Math.floor(years * 12));
    return `${months} month${months === 1 ? "" : "s"}`;
  }
  return String(Math.floor(years));
}

/** "+4.2" / "−1.0" utility points. */
export function formatPoints(points: number): string {
  const text = Math.abs(points).toFixed(1);
  return points < 0 ? `\u2212${text}` : `+${text}`;
}

/** "4.2 days", "212 days", "1 day": a supply measured in days of use. */
export function formatDays(days: number): string {
  const d = Math.max(0, days);
  const text = d < 10 ? d.toFixed(1) : Math.round(d).toLocaleString("en-US");
  return `${text} day${text === "1.0" || text === "1" ? "" : "s"}`;
}

/** "×2.4", "×0.3": tools, counted in standard tools (a worn one is a part of one). */
export function formatTools(units: number): string {
  return `×${Math.max(0, units).toFixed(1)}`;
}

/** "3.4 kg", "6,354 kg". */
export function formatKg(kg: number): string {
  const k = Math.max(0, kg);
  return `${k < 10 ? k.toFixed(1) : Math.round(k).toLocaleString("en-US")} kg`;
}
