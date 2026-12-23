// Incidents in words (wire 1.64, M6a slice BB, ADR-0015 §8): every kind in one shape, its three
// layers kept apart. The kernel renders what happened, what people know and what the polity did;
// the observer only labels the layers, counts and draws.

import { lawDayText } from "./government.js";
import type { ChronicleEntry, FloodRow, IncidentStep, IncidentTotal, OutbreakInfo } from "./net/messages.js";

/** The kinds the panel can show, by their wire code (0: every kind). */
export const INCIDENT_KINDS: { code: number; label: string }[] = [
  { code: 0, label: "Every kind" },
  { code: 1, label: "Takings" },
  { code: 2, label: "Illness" },
  { code: 4, label: "Fires" },
  { code: 6, label: "High water" },
  { code: 8, label: "Storm damage" },
  { code: 10, label: "Waits at crossings and gates" },
  { code: 11, label: "Shaken buildings" },
];

/**
 * What the chronicle can be kept to, by the incident an entry tells of (wire 1.65's link; plan
 * §2: "filterable", over what is loaded, with no wire change). Each choice keeps the link codes
 * listed; `null` keeps every entry, and code 0 is an entry that tells of no incident. A choice
 * with a topic keeps the entries the kernel says are about it (wire 1.124).
 */
export const CHRONICLE_KINDS: { label: string; codes: number[] | null; topic?: string }[] = [
  { label: "Every entry", codes: null },
  { label: "Takings", codes: [1] },
  { label: "Illness and outbreaks", codes: [2, 3] },
  { label: "Fires", codes: [4, 5] },
  { label: "High water and floods", codes: [6, 7] },
  { label: "Storms", codes: [8, 9] },
  { label: "Waits at crossings and gates", codes: [10] },
  { label: "Earthquakes", codes: [11, 12] },
  { label: "Not an incident", codes: [0] },
  { label: "Finds, lessons and losses", codes: null, topic: "knowledge" },
];

/**
 * Whether the chronicle keeps entry `e` under choice `kind` (an index into `CHRONICLE_KINDS`)
 * and settlement `settlement` (0: any; else only an entry that names it).
 */
export function chronicleKeeps(
  e: Pick<ChronicleEntry, "link" | "spans"> & Partial<Pick<ChronicleEntry, "topic">>,
  kind: number,
  settlement: number,
): boolean {
  const codes = CHRONICLE_KINDS[kind]?.codes ?? null;
  if (codes !== null && !codes.includes(e.link?.kind ?? 0)) return false;
  const topic = CHRONICLE_KINDS[kind]?.topic;
  if (topic !== undefined && e.topic !== topic) return false;
  if (settlement !== 0 && !e.spans.some((s) => s.kind === "settlement" && s.id === settlement)) {
    return false;
  }
  return true;
}

/**
 * How far the chronicle is read: entries loaded, whether the host holds newer ones than the last
 * loaded (`behind`: a read is on its way, or failed), and why the last read failed (null: it did
 * not).
 */
export interface ChronicleRead {
  loaded: number;
  behind: boolean;
  error: string | null;
}

/** The chronicle as read, from the entries loaded, the host's head (the newest entry's sequence
 * number, 0 with none) and the last read's error. */
export function chronicleRead(
  entries: readonly Pick<ChronicleEntry, "seq">[],
  head: number,
  error: string | null,
): ChronicleRead {
  return { loaded: entries.length, behind: head > (entries.at(-1)?.seq ?? 0), error };
}

/**
 * What a list drawn from the chronicle says when it shows no entry (the chronicle panel, a
 * person's history): with nothing loaded, that the read failed, or is on its way, or that nothing
 * has been recorded; with entries loaded, `none` ("No entry loaded matches."). A chronicle not
 * read yet is never told as empty.
 */
export function chronicleEmptyText(read: ChronicleRead, none: string): string {
  if (read.loaded > 0) return none;
  if (read.error) return `The chronicle could not be read: ${read.error}`;
  if (read.behind) return "Asking the host…";
  return "Nothing has been recorded yet.";
}

/** Under entries shown: that newer ones could not be read ("" when the chronicle is read, or
 * nothing was loaded, which `chronicleEmptyText` tells). */
export function chronicleNote(read: ChronicleRead): string {
  return read.loaded > 0 && read.error ? `Not up to date: newer entries could not be read: ${read.error}` : "";
}

/** How many of a person's chronicle entries their inspector lists (the rest are counted). */
export const PERSON_CHRONICLE_CAP = 20;

/**
 * A person's history in the chronicle (plan §2: "every entity has a history"), over the entries
 * loaded: those with a person span naming `person`, newest first, the latest `cap` of them, and
 * how many older ones were left out. A settlement or workshop sharing the id does not count.
 */
export function personChronicle<E extends Pick<ChronicleEntry, "seq" | "spans">>(
  entries: readonly E[],
  person: number,
  cap: number = PERSON_CHRONICLE_CAP,
): { shown: E[]; more: number } {
  const named = entries
    .filter((e) => e.spans.some((s) => s.kind === "person" && s.id === person))
    .sort((a, b) => b.seq - a.seq);
  const keep = Math.max(0, cap);
  return { shown: named.slice(0, keep), more: Math.max(0, named.length - keep) };
}

/** "taking", "illness", "fire": the class a row carries. */
export function kindClass(kind: number): string {
  return kind === 1
    ? "taking"
    : kind === 2
      ? "illness"
      : kind === 4
        ? "fire"
        : kind === 6
          ? "high-water"
          : kind === 8
            ? "storm-damage"
            : kind === 10
              ? "wait"
              : kind === 11
                ? "shaken"
                : "other";
}

function count(n: number, one: string, many: string): string {
  return n === 1 ? `1 ${one}` : `${n} ${many}`;
}

/**
 * A kind's totals in a sentence, counts before anything else (ADR-0015 §8): "Takings: 12 in all;
 * 5 known to someone; 2 before a gathering", "Illness: 9 cases; 3 known to someone now; none named by a
 * law; 9 the observer's", "Fires: 7 buildings burned; 7 the observer's".
 */
export function totalsLine(t: IncidentTotal): string {
  if (t.kind === 1) {
    if (t.all === 0) return "Takings: none";
    return `Takings: ${t.all} in all; ${t.known} known to someone; ${t.polity} before a gathering`;
  }
  if (t.kind === 2) {
    if (t.all === 0) return "Illness: no case";
    const observer = t.observer > 0 ? `; ${t.observer} the observer's` : "";
    const law = t.polity === 0 ? "none named by a law" : `${t.polity} named by a law`;
    // Word of sickness fades as news does, so what is known of past cases is what is known now.
    return `Illness: ${count(t.all, "case", "cases")}; ${t.known} known to someone now; ${law}${observer}`;
  }
  if (t.kind === 4) {
    // Nobody in the world sees or tells of a fire yet (M6b slice BD), so only the truth is counted.
    if (t.all === 0) return "Fires: none";
    const observer = t.observer > 0 ? `; ${t.observer} the observer's` : "";
    return `Fires: ${count(t.all, "building burned", "buildings burned")}${observer}`;
  }
  if (t.kind === 6) {
    // A reach above its banks (wire 1.69); nobody in the world tells of high water as such yet,
    // so only the truth is counted.
    if (t.all === 0) return "High water: none";
    const observer = t.observer > 0 ? `; ${t.observer} the observer's` : "";
    return `High water: ${count(t.all, "time a reach rose above its banks", "times a reach rose above its banks")}${observer}`;
  }
  if (t.kind === 8) {
    // A building's covering torn by the wind (wire 1.69).
    if (t.all === 0) return "Storm damage: none";
    const observer = t.observer > 0 ? `; ${t.observer} the observer's` : "";
    return `Storm damage: ${count(t.all, "covering torn", "coverings torn")}${observer}`;
  }
  if (t.kind === 10) {
    // A wait of a quarter of an hour or more at a crossing or a gate (wire 1.85).
    if (t.all === 0) return "Waits: none of a quarter of an hour";
    return `Waits: ${count(t.all, "of a quarter of an hour or more", "of a quarter of an hour or more")}`;
  }
  if (t.kind === 11) {
    // Buildings that fell or cracked when the ground shook (wire 1.91); nobody in the world tells
    // of them as such yet, so only the truth is counted.
    if (t.all === 0) return "Shaken buildings: none fell or cracked";
    const observer = t.observer > 0 ? `; ${t.observer} the observer's` : "";
    return `Shaken buildings: ${count(t.all, "fell or cracked", "fell or cracked")}${observer}`;
  }
  return `${t.all} in all`;
}

/**
 * A flood's deepest water over a building or a field on any of its days (wire 1.69's
 * `peak_depth_m`, kept by the kernel since plan §8 34's twelfth item): "Deepest water over a
 * building or a field: 0.62 m". Null when it reads 0: none came over one, or the flood was saved
 * before the depth was kept.
 */
export function floodDepthLine(r: Pick<FloodRow, "peakDepthM">): string | null {
  if (!(r.peakDepthM > 0)) return null;
  const metres = r.peakDepthM < 0.005 ? "under 0.01" : r.peakDepthM.toFixed(2);
  return `Deepest water over a building or a field: ${metres} m`;
}

/** "14:05", a minute's time of day. */
function clock(minute: number): string {
  const m = ((minute % 1440) + 1440) % 1440;
  return `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
}

/**
 * When a step was reached, as precisely as it is known: "3 May of year 2" for a day, "3 May of
 * year 2, 14:05" for a minute, "not reached" or "not recorded" otherwise (15-02 §1.9).
 */
export function stepWhen(s: IncidentStep): string {
  if (s.state !== "reached") return s.state;
  return s.byDay ? lawDayText(s.minute) : `${lawDayText(s.minute)}, ${clock(s.minute)}`;
}

/** A step in a line: "Fell ill: 3 May of year 2 — for 4 days, severely". */
export function stepText(s: IncidentStep): string {
  const words = s.words ? ` — ${s.words}` : "";
  return `${s.label}: ${stepWhen(s)}${words}`;
}

/**
 * The outbreak's curve as bars, one a day: each day's height for those who fell ill and for those
 * who took it, scaled to the tallest day. Days with none keep their place.
 */
export function curveBars(o: Pick<OutbreakInfo, "took" | "onset">): { took: number; onset: number }[] {
  const days = Math.max(o.took.length, o.onset.length);
  const tallest = Math.max(1, ...o.took, ...o.onset);
  return Array.from({ length: days }, (_, d) => ({
    took: (o.took[d] ?? 0) / tallest,
    onset: (o.onset[d] ?? 0) / tallest,
  }));
}
