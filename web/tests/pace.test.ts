import { describe, expect, it } from "vitest";

import { Pace } from "../src/pace.js";

/** Asks at `now` for an answer that takes `ms`; the time it came. */
function ask(pace: Pace, now: number, ms: number): number {
  pace.asked(now);
  pace.answered(now + ms);
  return now + ms;
}

describe("the wait between two asks", () => {
  it("is none at first, and the least while answers are cheap", () => {
    const pace = new Pace(500, 4);
    expect(pace.left(0)).toBe(0);
    ask(pace, 1000, 5);
    expect(pace.left(1005)).toBe(495);
    expect(pace.left(1500)).toBe(0);
    expect(pace.left(9000)).toBe(0);
  });

  it("is a multiple of what answers take, counted from the ask, when they are dear", () => {
    const pace = new Pace(500, 4);
    ask(pace, 0, 1000);
    expect(pace.left(1000)).toBe(3000);
    ask(pace, 4000, 1200);
    expect(pace.left(5200)).toBe(2800);
  });

  it("does not grow for one answer the host held up, but does when the next is slow too", () => {
    const pace = new Pace(500, 4);
    ask(pace, 0, 5);
    ask(pace, 500, 3000);
    expect(pace.left(3500)).toBe(0);
    ask(pace, 3500, 3000);
    expect(pace.left(6500)).toBe(9000);
    ask(pace, 15500, 5);
    expect(pace.left(15505)).toBe(495);
  });

  it("counts the drawing of an answer, even when told late", () => {
    const pace = new Pace(500, 4);
    pace.asked(0);
    const answer = pace.answered(100);
    answer.ms += 400;
    expect(pace.left(100)).toBe(1900);
  });

  it("starts again for another world", () => {
    const pace = new Pace(500, 4);
    ask(pace, 0, 1000);
    pace.restart();
    expect(pace.left(1000)).toBe(0);
    ask(pace, 1000, 5);
    expect(pace.left(1005)).toBe(495);
  });
});
