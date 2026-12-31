// What a new world may be created with besides its land (wire 1.123; the owner's decisions of
// 2026-12-10, item 10): a start, techniques its founders bring besides the people profile's
// (brief start-technology.md), and a culture per founding group, a prior on how its founders are
// drawn (brief culture-priors.md). Pure functions. The kernel says what each adds or shifts and
// refuses one it lacks; the page only offers what the kernel offered and shows what it says.

import { MAX_FOUNDING_GROUPS } from "./settlements.js";
import type { CultureInfo, SettlementBrief, StartInfo, Welcome, WorldInfo } from "./net/messages.js";

/** The founding groups the sizes typed as `text` make ("40, 30" is three: the first band and
 * two more), at most MAX_FOUNDING_GROUPS. Counted even when a size is wrong, so the page offers
 * a culture for each group typed while the size is being corrected. */
export function groupCount(text: string): number {
  const parts = text
    .split(/[,\s]+/)
    .map((p) => p.trim())
    .filter((p) => p.length > 0).length;
  return 1 + Math.min(parts, MAX_FOUNDING_GROUPS - 1);
}

/** A pace of finding held in thousandths, as a number of times (wire 1.125): "0.1 ×", "10 ×". */
export function paceText(thousandths: number): string {
  return `${thousandths / 1000} ×`;
}

/** Years as a reader takes them in: to the ten above a hundred, "about 40", "under 1". */
function roughYears(years: number): string {
  if (years < 1) return "under 1 year";
  const n = years >= 1000 ? Math.round(years / 100) * 100 : years >= 100 ? Math.round(years / 10) * 10 : Math.round(years);
  return `about ${n.toLocaleString("en-US")} ${n === 1 ? "year" : "years"}`;
}

/** The hint under the pace select (wire 1.125): what the pace does, and the fewest years in which
 * worlds of some sizes would find out all there is at it, by the kernel's own reckoning. */
export function paceHint(welcome: Welcome | null, thousandths: number): string {
  const what = "Scales the chance that work or trying finds something, and nothing else.";
  const sizes = (welcome?.finding ?? []).map(
    (f) => `${f.people.toLocaleString("en-US")} people ${roughYears((f.years * 1000) / thousandths)}`,
  );
  if (sizes.length === 0) return what;
  return `${what} To find out all there is takes at the least: ${sizes.join("; ")}. It can be changed later.`;
}

/** The label of founding group `k`'s culture select: the first band, then the others by number. */
export function cultureLabel(k: number): string {
  return k === 0 ? "Culture of the first band" : `Culture of group ${k + 1}`;
}

/**
 * The cultures to send for the groups' selections, the first band's first: trailing groups with
 * none are left off, and a world with none chosen sends none at all, so its command is as a
 * world's made before cultures.
 */
export function chosenCultures(selected: string[]): string[] {
  let end = selected.length;
  while (end > 0 && !selected[end - 1]) end--;
  return selected.slice(0, end);
}

/** The start with `id` among those the kernel offered, or null for none (or one not offered). */
export function startById(welcome: Welcome | null, id: string): StartInfo | null {
  if (!id) return null;
  return welcome?.starts.find((s) => s.id === id) ?? null;
}

/** The starts the kernel offered, those that are knowledge alone apart from the labelled scenarios
 * (wire 1.128), each kind in the order offered. */
export function startGroups(starts: readonly StartInfo[]): { knowledge: StartInfo[]; scenarios: StartInfo[] } {
  return {
    knowledge: starts.filter((s) => !s.scenarioMark),
    scenarios: starts.filter((s) => s.scenarioMark),
  };
}

/** The "Neighbouring groups" text a scenario fills in (wire 1.128): the bands it is meant for less
 * the first, each of `band` people; empty for a scenario of one band. */
export function scenarioNeighbours(start: StartInfo, band: number): string {
  const more = Math.min(start.bands, MAX_FOUNDING_GROUPS) - 1;
  return Array<number>(Math.max(0, more)).fill(band).join(", ");
}

/** The culture with `id` among those the kernel offered, or null for none. */
export function cultureById(welcome: Welcome | null, id: string): CultureInfo | null {
  if (!id) return null;
  return welcome?.cultures.find((c) => c.id === id) ?? null;
}

/** The hint under the start select: what founders bring with none, else the start's own words. */
export function startHint(start: StartInfo | null): string {
  if (!start) return "Founders bring what the people profile gives them to know, as every world before.";
  return start.description;
}

/** The hint under a group's culture select: as the content draws people with none, else the
 * culture's words and what it shifts. */
export function cultureHint(culture: CultureInfo | null): string {
  if (!culture) return "Its founders are drawn as the content's people are.";
  const shifts = culture.shifts.length > 0 ? ` ${culture.shifts.join(". ")}.` : "";
  return `${culture.description}${shifts} A prior on how its founders are drawn, let go once they are; those born later draw as everyone does.`;
}

/**
 * The world panel's "Founders brought" row (wire 1.123): the start's name, as the kernel names
 * it, with the techniques it adds; the people profile's techniques alone for a world created
 * without one.
 */
export function foundersBrought(world: WorldInfo, welcome: Welcome | null): string {
  if (!world.startId) return "the people profile's techniques alone";
  const name = world.startName || world.startId;
  const start = startById(welcome, world.startId);
  const techniques = (start?.techniques ?? [])
    .map((t) => welcome?.techniques[t]?.name)
    .filter((n): n is string => !!n);
  if (techniques.length === 0) return name;
  return `${name}: also ${techniques.map((t) => t.toLowerCase()).join(", ")}`;
}

/**
 * The settlement page's "Founded by" line (wire 1.123): the culture its founding group was
 * created under, as the kernel names it; null for a settlement founded otherwise.
 */
export function foundedBy(s: SettlementBrief): string | null {
  if (!s.foundingCulture) return null;
  const name = s.foundingCultureName || s.foundingCulture;
  return `Founded by a group whose founders were drawn under the culture “${name}” (a prior on how they were drawn, not a trait anyone carries).`;
}
