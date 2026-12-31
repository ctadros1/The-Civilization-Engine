// The people in view (live-scale slice L08). Where many live, the page asks the host for the
// people of the rectangle it shows, and for those it names, and draws the answer: real people, a
// sample of them only where more are there than an answer holds, with their true count. The host
// answers from its last snapshot, so panning goes on through a long midnight. Where few live, a
// snapshot lists everybody, nothing is asked, and the page works as it always has.

import { householdMember } from "./buildings.js";
import type { Box, PeopleAsk, PeopleInView, PersonBrief, Snapshot } from "./net/messages.js";
import { Pace } from "./pace.js";

/** People above whom the page asks: as many as the host lists for one who asks (its `SAMPLE`). */
export const LISTED = 5_000;
/** People, and households, the host lets one ask name. */
export const MOST_NAMED = 256;
/** How much further than the view an ask reaches on each side, in widths and heights of it, so a
 * short pan needs no ask. NUDGE: a quarter (2026-12-30). */
const MARGIN = 0.25;
/** How many times as wide as the view what was asked for may be, before a view zoomed into is asked
 * for by itself: the count said would else be of far more than is on screen, in a world that stands
 * still. NUDGE: three, twice as near as when it was asked (2026-12-30). */
const LOOSE = 3;
/** Least time between two asks, milliseconds: as often as snapshots come at most. */
const LEAST_MS = 100;

/** An answer, what was asked for it and the world (`epoch:worldId`) it is of. */
export interface InView {
  world: string;
  ask: PeopleAsk;
  told: PeopleInView;
}

/** What the page would know now. `moment` changes with every snapshot. */
export interface Wish {
  world: string;
  moment: number;
  /** The rectangle the map shows; null without a map. */
  view: Box | null;
  ids: number[];
  households: number[];
}

/** `epoch:worldId`, as the page names a world everywhere. */
export function worldKey(epoch: number, worldId: string): string {
  return `${epoch}:${worldId}`;
}

/** Whether more live than a snapshot should list, so the page asks for the people in its view. */
export function manyLive(s: Pick<Snapshot, "people" | "peopleSampled">): boolean {
  return s.peopleSampled || s.people.length > LISTED;
}

/** A view with a margin on every side. */
export function widened(view: Box): Box {
  const dx = (view.x1 - view.x0) * MARGIN;
  const dy = (view.y1 - view.y0) * MARGIN;
  return { x0: view.x0 - dx, y0: view.y0 - dy, x1: view.x1 + dx, y1: view.y1 + dy };
}

/** Whether any of `view` lies in what was asked for. */
export function reaches(asked: Box | null, view: Box | null): boolean {
  if (!asked || !view) return true;
  return asked.x0 < view.x1 && view.x0 < asked.x1 && asked.y0 < view.y1 && view.y0 < asked.y1;
}

/** Whether all of `view` lies in what was asked for. */
function covers(asked: Box | null, view: Box | null): boolean {
  if (!view) return true;
  if (!asked) return false;
  return asked.x0 <= view.x0 && asked.y0 <= view.y0 && asked.x1 >= view.x1 && asked.y1 >= view.y1;
}

/** Whether what was asked for is so much wider than `view` that its count says little of it. */
function loose(asked: Box | null, view: Box | null): boolean {
  return !!asked && !!view && asked.x1 - asked.x0 > LOOSE * (view.x1 - view.x0);
}

/** The answer to draw from: the one held, if it is of any of the present view. */
export function drawnFrom(held: InView | null, view: Box | null): InView | null {
  return held?.ask.view && reaches(held.ask.view, view) ? held : null;
}

/** Who the map draws, of how many, in words; empty while everybody is drawn from the snapshot. */
export function drawnWords(s: Pick<Snapshot, "people" | "peopleSampled" | "living">, from: InView | null): string {
  const n = (x: number) => x.toLocaleString("en-US");
  if (from) {
    const { shown, inView } = from.told;
    return shown < inView
      ? `${n(shown)} of the ${n(inView)} people in and around view drawn`
      : `${n(inView)} ${inView === 1 ? "person" : "people"} in and around view`;
  }
  return s.peopleSampled ? `${n(s.people.length)} of the ${n(s.living)} people drawn` : "";
}

/** Person `id` as last told: null when they live no more, undefined while the page cannot know,
 * since the snapshot lists only some and the host has not yet been asked for them. */
export function briefOf(
  s: Pick<Snapshot, "people" | "peopleSampled"> | null,
  held: InView | null,
  id: number,
): PersonBrief | null | undefined {
  if (!s) return undefined;
  const listed = s.people.find((p) => p.id === id);
  if (listed) return listed;
  if (!s.peopleSampled) return null;
  const told = held?.told.people.find((p) => p.id === id);
  if (told) return told;
  return held?.ask.ids.includes(id) ? null : undefined;
}

/** Whom a household's link selects, its eldest member living (the lowest id among equals): null
 * when nobody of it lives, undefined while the page cannot know. */
export function eldestOf(
  s: Pick<Snapshot, "people" | "peopleSampled"> | null,
  held: InView | null,
  household: number,
): number | null | undefined {
  if (!s) return undefined;
  if (!s.peopleSampled) return householdMember(s.people, household);
  const home = held?.told.homes.find((h) => h.household === household);
  if (!home) return undefined;
  return home.living > 0 ? home.eldest : null;
}

/** Those of `households` somebody lives in; null while the page cannot know of one of them. */
export function livingOf(
  s: Pick<Snapshot, "people" | "peopleSampled"> | null,
  held: InView | null,
  households: readonly number[],
): Set<number> | null {
  const living = new Set<number>();
  for (const h of households) {
    if (h === 0) continue;
    const eldest = eldestOf(s, held, h);
    if (eldest === undefined) return null;
    if (eldest !== null) living.add(h);
  }
  return living;
}

/** What a `ViewReader` needs of the page. */
export interface ViewHost {
  /** What the page would know now; null while it need not ask. */
  wish(): Wish | null;
  ask(ask: PeopleAsk): Promise<PeopleInView>;
  /** An answer of the present world that reaches the present view. */
  told(answer: InView): void;
  /** An ask failed; true when no other should be made on this connection. */
  failed(error: unknown): boolean;
  /** The time, milliseconds. */
  now(): number;
  later(call: () => void, ms: number): void;
}

/** What the last answer was asked for. */
interface Done {
  /** The wish but its view. */
  rest: string;
  view: string;
  asked: Box | null;
  /** More were there than it holds: a nearer view would tell of more of them. */
  part: boolean;
}

/**
 * Asks for the people in view whenever what the page would know has changed: one ask on its way at
 * a time, and no oftener than `LEAST_MS` or twice what an answer takes. An answer that comes when
 * the page shows another world, or a place it does not reach, is dropped and the present view asked
 * for.
 */
export class ViewReader {
  private readonly pace = new Pace(LEAST_MS, 2);
  private busy = false;
  private waiting = false;
  private refused = false;
  private done: Done | null = null;
  /** The connection's number: an answer to another's ask is nobody's. */
  private life = 0;

  constructor(private readonly host: ViewHost) {}

  /** A new connection: nothing is known, and the host may answer now. */
  restart(): void {
    this.life++;
    this.refused = false;
    this.done = null;
    this.pace.restart();
  }

  /** Asks, now or in its turn, if there is anything to ask. */
  look(): void {
    if (this.busy || this.waiting || this.refused) return;
    const wish = this.host.wish();
    if (!wish || this.answered(wish)) return;
    const left = this.pace.left(this.host.now());
    if (left > 0) {
      this.waiting = true;
      this.host.later(() => {
        this.waiting = false;
        this.look();
      }, left);
      return;
    }
    void this.read(wish);
  }

  private answered(wish: Wish): boolean {
    const { done } = this;
    if (!done || done.rest !== rest(wish) || !covers(done.asked, wish.view)) return false;
    if (loose(done.asked, wish.view)) return false;
    return !done.part || done.view === JSON.stringify(wish.view);
  }

  private async read(wish: Wish): Promise<void> {
    const { life } = this;
    const ask: PeopleAsk = {
      view: wish.view && widened(wish.view),
      ids: wish.ids,
      households: wish.households,
    };
    const done = { rest: rest(wish), view: JSON.stringify(wish.view), asked: ask.view };
    this.busy = true;
    this.pace.asked(this.host.now());
    try {
      const told = await this.host.ask(ask);
      const now = this.host.wish();
      const present = now?.world === wish.world && worldKey(told.epoch, told.worldId) === wish.world;
      if (life === this.life && now && present && reaches(ask.view, now.view)) {
        this.done = { ...done, part: told.shown < told.inView };
        this.host.told({ world: wish.world, ask, told });
      }
    } catch (e) {
      if (life === this.life) {
        this.refused = this.host.failed(e);
        // Not asked again for the same: the next snapshot or pan asks.
        this.done = { ...done, part: false };
      }
    } finally {
      this.pace.answered(this.host.now());
      this.busy = false;
    }
    this.look();
  }
}

function rest(wish: Wish): string {
  return JSON.stringify([wish.world, wish.moment, wish.ids, wish.households]);
}
