// How long to wait before asking again for something the host sends whole each time.

/**
 * The least time between two asks: `leastMs`, or `times` what an answer costs if that is longer.
 * An answer costs what the cheaper of the last two took, so one the host held up (while it saved
 * or settled a midnight) does not count as a dear one. The caller gives the time, milliseconds.
 */
export class Pace {
  private askedAt = -Infinity;
  /** What the last two answers took, the latest first. */
  private last: { ms: number }[] = [];

  constructor(
    private readonly leastMs: number,
    private readonly times: number,
  ) {}

  /** How long still to wait at `now`; nothing when it is time. */
  left(now: number): number {
    const cost = this.last.length > 0 ? Math.min(...this.last.map((a) => a.ms)) : 0;
    return Math.max(0, this.askedAt + Math.max(this.leastMs, this.times * cost) - now);
  }

  asked(now: number): void {
    this.askedAt = now;
  }

  /** The ask came to an end at `now`. What is returned may grow, by the time to draw the answer. */
  answered(now: number): { ms: number } {
    const answer = { ms: now - this.askedAt };
    this.last = [answer, ...this.last.slice(0, 1)];
    return answer;
  }

  /** Nothing is known: the next ask is made at once. */
  restart(): void {
    this.askedAt = -Infinity;
    this.last = [];
  }
}
