// What the world has found, uses and lost (wire 1.124; breadth first, slice B04), and the rows of
// facts any page shows. Pure functions: the kernel keeps the histories and words every fact, and
// the observer only orders and lays them out. No age or era is named here or by the kernel.

import type {
  Fact,
  InstallationRow,
  ProgressInfo,
  TechniqueInfo,
  TechniqueProgress,
} from "./net/messages.js";
import { formatSimMinute } from "./format.js";
import { techniqueName } from "./knowledge.js";

/** How the Progress page can order the techniques. */
export const PROGRESS_ORDERS = [
  { key: "time", label: "Time first known" },
  { key: "domain", label: "Kind of work" },
] as const;

export type ProgressOrder = (typeof PROGRESS_ORDERS)[number]["key"];

/** One technique on the page. */
export interface ProgressRow {
  technique: number;
  name: string;
  /** "worked out", "brought by founders", ... */
  origin: string;
  /** "known by 12" or "lost". */
  status: string;
  lost: boolean;
  /** The kernel's words for how it came and how it stands. */
  words: string;
}

/** Techniques under one heading. */
export interface ProgressGroup {
  heading: string;
  rows: ProgressRow[];
}

const ORIGINS: Record<TechniqueProgress["origin"], string> = {
  unrecorded: "not recorded",
  brought: "brought by founders",
  found: "worked out",
  observer: "taught by the observer",
  learnt: "learnt",
};

function row(t: TechniqueProgress, techniques: TechniqueInfo[]): ProgressRow {
  const lost = t.knownBy === 0;
  return {
    technique: t.technique,
    name: techniqueName(techniques, t.technique),
    origin: ORIGINS[t.origin],
    status: lost ? "lost" : `known by ${t.knownBy}`,
    lost,
    words: t.words,
  };
}

/** The year a simulation minute is in, as every page words it: "Year 3". */
function yearHeading(minute: number): string {
  if (minute < 0) return "Not recorded";
  return /^Year \d+/.exec(formatSimMinute(minute))?.[0] ?? formatSimMinute(minute);
}

/**
 * The techniques under headings: by the year each was first known, the earliest first and those no
 * record tells of before them, or by the kind of work each is, the kinds by name, each kind's in
 * the order found. `skills` are the welcome's, which a technique's domain refers to.
 */
export function progressGroups(
  list: TechniqueProgress[],
  techniques: TechniqueInfo[],
  skills: string[],
  order: ProgressOrder,
): ProgressGroup[] {
  const sorted = [...list].sort((a, b) => a.minute - b.minute || a.technique - b.technique);
  const groups = new Map<string, ProgressRow[]>();
  for (const t of sorted) {
    const heading =
      order === "time"
        ? yearHeading(t.minute)
        : (skills[techniques[t.technique]?.domain ?? -1] ?? "Other work");
    const rows = groups.get(heading) ?? [];
    rows.push(row(t, techniques));
    groups.set(heading, rows);
  }
  const out = [...groups].map(([heading, rows]) => ({ heading, rows }));
  return order === "domain" ? out.sort((a, b) => a.heading.localeCompare(b.heading)) : out;
}

/** "14 techniques known; 2 lost." */
export function progressSummary(p: ProgressInfo): string {
  const known = p.techniques.filter((t) => t.knownBy > 0).length;
  const lost = p.techniques.length - known;
  const word = `${known} ${known === 1 ? "technique" : "techniques"} known`;
  return lost > 0 ? `${word}; ${lost} lost.` : `${word}.`;
}

/** "3 water wheels, 2 in use", "12 ovens" where the kernel keeps no count of use. */
export function installationText(r: InstallationRow): string {
  const stands = `${r.standing} ${r.name}`;
  return r.inUse < 0 ? stands : `${stands}, ${r.inUse} in use`;
}

/** A fact's value with its unit: "34 h", "wattle and daub". */
export function factValue(f: Fact): string {
  return f.unit ? `${f.value} ${f.unit}` : f.value;
}

/** Whose facts are asked for. */
export interface FactAsk {
  subject: "person" | "household" | "firm" | "settlement";
  id: number;
}

/** The name a subject's facts are held under: "firm:12". */
export function factKey(ask: FactAsk): string {
  return `${ask.subject}:${ask.id}`;
}

/**
 * The moment of the world's clock `ask`'s facts were read at, as far as they are kept fresh: the
 * minute, or for a settlement the day, since telling what stands there passes over the world.
 */
export function factMoment(ask: FactAsk, minute: number): number {
  return ask.subject === "settlement" ? Math.floor(minute / 1440) : minute;
}
