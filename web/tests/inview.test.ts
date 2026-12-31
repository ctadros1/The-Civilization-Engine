import { describe, expect, it } from "vitest";

import {
  LISTED,
  ViewReader,
  briefOf,
  drawnFrom,
  drawnWords,
  eldestOf,
  livingOf,
  manyLive,
  reaches,
  widened,
  type InView,
  type Wish,
} from "../src/inview.js";
import type { Box, PeopleAsk, PeopleInView, PersonBrief } from "../src/net/messages.js";

function person(id: number, household = id, ageYears = 30): PersonBrief {
  return {
    id,
    x: id,
    y: 0,
    activity: 0,
    trip: 0,
    tripRev: 0,
    sex: "female",
    ageYears,
    household,
    asleep: false,
    blockUntilMinute: 0,
  };
}

function told(ids: number[], more: Partial<PeopleInView> = {}): PeopleInView {
  return {
    people: ids.map((id) => person(id)),
    inView: ids.length,
    shown: ids.length,
    living: 60_000,
    minute: 1440,
    epoch: 1,
    worldId: "w",
    homes: [],
    ...more,
  };
}

const HERE: Box = { x0: 0, y0: 0, x1: 100, y1: 100 };
const FAR: Box = { x0: 5000, y0: 5000, x1: 5100, y1: 5100 };

/** A page: what it would know, the asks it made, and the answers it was told of. */
function page(view: Box | null = HERE) {
  let answer: { ok: (a: PeopleInView) => void; fail: (e: unknown) => void } | null = null;
  const p = {
    wish: { world: "1:w", moment: 1, view, ids: [], households: [] } as Wish | null,
    asks: [] as PeopleAsk[],
    told: [] as InView[],
    now: 0,
    timers: [] as { at: number; call: () => void }[],
    refuse: false,
    /** The answer to the ask on its way comes. */
    async answer(a: PeopleInView): Promise<void> {
      answer!.ok(a);
      await settle();
    },
    async fail(e: unknown): Promise<void> {
      answer!.fail(e);
      await settle();
    },
    /** Time goes by, and what waited for it is done. */
    pass(ms: number): void {
      p.now += ms;
      const due = p.timers.filter((t) => t.at <= p.now);
      p.timers = p.timers.filter((t) => t.at > p.now);
      for (const t of due) t.call();
    },
  };
  const reader = new ViewReader({
    wish: () => p.wish,
    ask: (ask) => {
      p.asks.push(ask);
      return new Promise((ok, fail) => (answer = { ok, fail }));
    },
    told: (a) => p.told.push(a),
    failed: () => p.refuse,
    now: () => p.now,
    later: (call, ms) => p.timers.push({ at: p.now + ms, call }),
  });
  return { p, reader };
}

async function settle(): Promise<void> {
  for (let i = 0; i < 5; i++) await Promise.resolve();
}

describe("asking for the people in view", () => {
  it("asks for the view with a margin and draws what is answered", async () => {
    const { p, reader } = page();
    reader.look();
    expect(p.asks).toEqual([{ view: { x0: -25, y0: -25, x1: 125, y1: 125 }, ids: [], households: [] }]);
    // One on its way at a time.
    reader.look();
    expect(p.asks).toHaveLength(1);
    await p.answer(told([1, 2]));
    expect(p.told.map((a) => a.told.people.map((x) => x.id))).toEqual([[1, 2]]);
    // Nothing changed: nothing more is asked, now or later.
    reader.look();
    p.pass(10_000);
    expect(p.asks).toHaveLength(1);
  });

  it("drops an answer that comes late, for a view left behind, and asks for the present one", async () => {
    const { p, reader } = page();
    reader.look();
    p.wish = { ...p.wish!, view: FAR };
    reader.look();
    await p.answer(told([1, 2]));
    expect(p.told).toEqual([]);
    p.pass(100);
    expect(p.asks).toHaveLength(2);
    expect(p.asks[1]!.view).toEqual(widened(FAR));
    await p.answer(told([8]));
    expect(p.told.map((a) => a.told.people.map((x) => x.id))).toEqual([[8]]);
  });

  it("drops an answer of another world", async () => {
    const { p, reader } = page();
    reader.look();
    await p.answer(told([1], { epoch: 2 }));
    expect(p.told).toEqual([]);
    p.pass(100);
    p.wish = { ...p.wish!, world: "2:w" };
    await p.answer(told([1]));
    expect(p.told).toEqual([]);
  });

  it("pans on through a midnight: no snapshot comes, and each new view is asked for", async () => {
    const { p, reader } = page();
    reader.look();
    await p.answer(told([1]));
    // Within the margin: what is held will do.
    p.wish = { ...p.wish!, view: { x0: 20, y0: 0, x1: 120, y1: 100 } };
    reader.look();
    p.pass(100);
    expect(p.asks).toHaveLength(1);
    // Beyond it.
    p.wish = { ...p.wish!, view: { x0: 60, y0: 0, x1: 160, y1: 100 } };
    reader.look();
    expect(p.asks).toHaveLength(2);
    await p.answer(told([1, 3]));
    expect(p.told).toHaveLength(2);
    expect(p.told[1]!.told.minute).toBe(1440);
  });

  it("asks again after a snapshot, for a person chosen, and for a nearer view of a sample", async () => {
    const { p, reader } = page();
    reader.look();
    await p.answer(told([1]));
    p.pass(100);
    p.wish = { ...p.wish!, moment: 2 };
    reader.look();
    expect(p.asks).toHaveLength(2);
    await p.answer(told([1]));
    p.pass(100);
    p.wish = { ...p.wish!, ids: [99] };
    reader.look();
    expect(p.asks[2]!.ids).toEqual([99]);
    await p.answer(told([1, 99], { inView: 20_000 }));
    p.pass(100);
    p.wish = { ...p.wish!, view: { x0: 40, y0: 40, x1: 60, y1: 60 } };
    reader.look();
    expect(p.asks).toHaveLength(4);
  });

  it("asks again once zoomed well into what was told, so the count is of what is on screen", async () => {
    const { p, reader } = page();
    reader.look();
    await p.answer(told([1, 2]));
    p.pass(100);
    // A little nearer: what is held will do.
    p.wish = { ...p.wish!, view: { x0: 20, y0: 20, x1: 80, y1: 80 } };
    reader.look();
    expect(p.asks).toHaveLength(1);
    const near = { x0: 40, y0: 40, x1: 60, y1: 60 };
    p.wish = { ...p.wish!, view: near };
    reader.look();
    expect(p.asks).toHaveLength(2);
    expect(p.asks[1]!.view).toEqual(widened(near));
    await p.answer(told([1]));
    p.pass(1000);
    reader.look();
    expect(p.asks).toHaveLength(2);
  });

  it("waits its turn: no oftener than a tenth of a second, or twice what an answer takes", async () => {
    const { p, reader } = page();
    reader.look();
    p.now += 400;
    await p.answer(told([1]));
    p.wish = { ...p.wish!, moment: 2 };
    reader.look();
    expect(p.asks).toHaveLength(1);
    p.pass(399);
    expect(p.asks).toHaveLength(1);
    p.pass(1);
    expect(p.asks).toHaveLength(2);
  });

  it("asks nothing where it need not, and no more of a host that knows no such question", async () => {
    const { p, reader } = page();
    const wish = p.wish;
    p.wish = null;
    reader.look();
    expect(p.asks).toEqual([]);
    p.wish = wish;
    p.refuse = true;
    reader.look();
    await p.fail(new Error("unknown query"));
    p.pass(1000);
    p.wish = { ...wish!, moment: 2 };
    reader.look();
    expect(p.asks).toHaveLength(1);
    // Another connection may be to another host.
    reader.restart();
    reader.look();
    expect(p.asks).toHaveLength(2);
  });

  it("asks once more only after the next snapshot when an ask fails", async () => {
    const { p, reader } = page();
    reader.look();
    await p.fail(new Error("timeout"));
    p.pass(1000);
    reader.look();
    expect(p.asks).toHaveLength(1);
    p.wish = { ...p.wish!, moment: 2 };
    reader.look();
    expect(p.asks).toHaveLength(2);
  });
});

describe("what the page tells of people it may not have been told of", () => {
  const whole = { people: [person(1, 5, 40), person(2, 5, 50)], peopleSampled: false, living: 2 };
  const cut = { people: [person(1, 5, 40)], peopleSampled: true, living: 60_000 };
  const held: InView = {
    world: "1:w",
    ask: { view: HERE, ids: [7, 8], households: [5, 6] },
    told: told([3, 7], {
      inView: 30_000,
      homes: [
        { household: 5, living: 2, eldest: 2 },
        { household: 6, living: 0, eldest: 0 },
      ],
    }),
  };

  it("asks only where many live", () => {
    expect(manyLive(whole)).toBe(false);
    expect(manyLive(cut)).toBe(true);
    const many = Array.from({ length: LISTED + 1 }, (_, i) => person(i + 1));
    expect(manyLive({ people: many, peopleSampled: false })).toBe(true);
    expect(manyLive({ people: many.slice(1), peopleSampled: false })).toBe(false);
  });

  it("says somebody is gone only when the host has said so", () => {
    expect(briefOf(whole, null, 1)?.id).toBe(1);
    expect(briefOf(whole, null, 9)).toBeNull();
    expect(briefOf(cut, held, 1)?.id).toBe(1);
    expect(briefOf(cut, held, 7)?.id).toBe(7);
    expect(briefOf(cut, held, 8)).toBeNull();
    expect(briefOf(cut, held, 9)).toBeUndefined();
    expect(briefOf(cut, null, 7)).toBeUndefined();
    expect(briefOf(null, null, 1)).toBeUndefined();
  });

  it("says nobody of a household lives only when it knows", () => {
    expect(eldestOf(whole, null, 5)).toBe(2);
    expect(eldestOf(whole, null, 6)).toBeNull();
    expect(eldestOf(cut, held, 5)).toBe(2);
    expect(eldestOf(cut, held, 6)).toBeNull();
    expect(eldestOf(cut, held, 4)).toBeUndefined();
    expect(livingOf(cut, held, [5, 6])).toEqual(new Set([5]));
    expect(livingOf(cut, held, [5, 4])).toBeNull();
    expect(livingOf(whole, null, [5, 0])).toEqual(new Set([5]));
  });

  it("draws the answer while it reaches the view, and says how many of how many", () => {
    expect(drawnFrom(held, HERE)).toBe(held);
    expect(drawnFrom(held, FAR)).toBeNull();
    expect(drawnFrom(null, HERE)).toBeNull();
    // Asked without a map, for some by name alone: they are not the people in view.
    expect(drawnFrom({ ...held, ask: { ...held.ask, view: null } }, HERE)).toBeNull();
    expect(drawnWords(cut, held)).toBe("2 of the 30,000 people in and around view drawn");
    expect(drawnWords(cut, { ...held, told: told([3]) })).toBe("1 person in and around view");
    expect(drawnWords(cut, null)).toBe("1 of the 60,000 people drawn");
    expect(drawnWords(whole, null)).toBe("");
    expect(reaches(HERE, { x0: 100, y0: 0, x1: 200, y1: 100 })).toBe(false);
  });
});
