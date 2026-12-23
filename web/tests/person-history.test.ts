import { describe, expect, it } from "vitest";

import {
  PERSON_CHRONICLE_CAP,
  chronicleEmptyText,
  chronicleNote,
  chronicleRead,
  personChronicle,
} from "../src/incidents.js";
import type { ChronicleEntry, Span } from "../src/net/messages.js";

const DAY = 1440;

/** An entry at sequence `seq` whose spans are those given. */
function entry(seq: number, ...spans: Span[]): ChronicleEntry {
  return { seq, minute: seq * DAY, spans, link: null, at: null, topic: "" };
}

const person = (id: number, text = `P${id}`): Span => ({ kind: "person", text, id });
const settlement = (id: number): Span => ({ kind: "settlement", text: `S${id}`, id });
const firm = (id: number): Span => ({ kind: "firm", text: `F${id}`, id });
const words = (text: string): Span => ({ kind: "text", text, id: 0 });

describe("a person's history in the chronicle", () => {
  it("keeps the entries that name them, newest first", () => {
    const entries = [
      entry(1, words("A band arrived.")),
      entry(2, person(7, "Wren"), words(" was born to "), person(3, "Ash"), words(".")),
      entry(3, person(4), words(" and "), person(5), words(" became partners.")),
      entry(4, person(3, "Ash"), words(" died.")),
      entry(5, words("Born to "), person(7), words(": "), person(9), words(".")),
    ];
    const { shown, more } = personChronicle(entries, 7);
    expect(shown.map((e) => e.seq)).toEqual([5, 2]);
    expect(more).toBe(0);
    expect(personChronicle(entries, 3).shown.map((e) => e.seq)).toEqual([4, 2]);
    // Somebody named nowhere has no history; nor does anyone in an empty chronicle.
    expect(personChronicle(entries, 42)).toEqual({ shown: [], more: 0 });
    expect(personChronicle([], 7)).toEqual({ shown: [], more: 0 });
  });

  it("does not count a settlement or a workshop sharing their id", () => {
    const entries = [
      entry(1, words("They made camp at "), settlement(7), words(".")),
      entry(2, firm(7), words(" opened.")),
      entry(3, person(7), words(" fell ill.")),
    ];
    expect(personChronicle(entries, 7).shown.map((e) => e.seq)).toEqual([3]);
  });

  it("lists an entry once, however often it names them", () => {
    const entries = [entry(1, person(7), words(" taught "), person(7), words("."))];
    expect(personChronicle(entries, 7).shown).toHaveLength(1);
  });

  it("orders by sequence, whatever order the entries are held in", () => {
    const entries = [entry(9, person(1)), entry(2, person(1)), entry(5, person(1))];
    expect(personChronicle(entries, 1).shown.map((e) => e.seq)).toEqual([9, 5, 2]);
    // The entries held are left as they were.
    expect(entries.map((e) => e.seq)).toEqual([9, 2, 5]);
  });

  it("keeps the latest few and counts the rest", () => {
    const entries = Array.from({ length: PERSON_CHRONICLE_CAP + 5 }, (_, i) => entry(i + 1, person(1)));
    const { shown, more } = personChronicle(entries, 1);
    expect(shown).toHaveLength(PERSON_CHRONICLE_CAP);
    expect(shown[0]?.seq).toBe(PERSON_CHRONICLE_CAP + 5);
    expect(shown.at(-1)?.seq).toBe(6);
    expect(more).toBe(5);
    expect(personChronicle(entries, 1, 3)).toEqual({
      shown: [entries[24], entries[23], entries[22]],
      more: 22,
    });
    expect(personChronicle(entries, 1, 0)).toEqual({ shown: [], more: PERSON_CHRONICLE_CAP + 5 });
    // A cap below none shows none, never all but the last few.
    expect(personChronicle(entries, 1, -2)).toEqual({ shown: [], more: PERSON_CHRONICLE_CAP + 5 });
  });
});

describe("how far the chronicle is read, where it is shown", () => {
  const NONE = "The chronicle loaded does not name them.";

  it("is behind while the host holds newer entries than the last loaded", () => {
    expect(chronicleRead([], 0, null)).toEqual({ loaded: 0, behind: false, error: null });
    expect(chronicleRead([], 12, null)).toEqual({ loaded: 0, behind: true, error: null });
    expect(chronicleRead([entry(3), entry(12)], 12, null)).toEqual({ loaded: 2, behind: false, error: null });
    expect(chronicleRead([entry(3)], 12, "lost")).toEqual({ loaded: 1, behind: true, error: "lost" });
  });

  it("tells a read on its way, or one that failed, never as an empty chronicle", () => {
    // Nothing recorded: the host's head is 0.
    expect(chronicleEmptyText(chronicleRead([], 0, null), NONE)).toBe("Nothing has been recorded yet.");
    // Entries the host holds that are not loaded yet.
    expect(chronicleEmptyText(chronicleRead([], 40, null), NONE)).toBe("Asking the host…");
    // Their read failed.
    expect(chronicleEmptyText(chronicleRead([], 40, "the host did not answer in time"), NONE)).toBe(
      "The chronicle could not be read: the host did not answer in time",
    );
    // Loaded, and none of it names them, whether or not a later read failed.
    expect(chronicleEmptyText(chronicleRead([entry(1)], 1, null), NONE)).toBe(NONE);
    expect(chronicleEmptyText(chronicleRead([entry(1)], 9, "lost"), NONE)).toBe(NONE);
  });

  it("notes entries shown that newer ones could not be read", () => {
    expect(chronicleNote(chronicleRead([entry(1)], 9, "lost"))).toBe(
      "Not up to date: newer entries could not be read: lost",
    );
    expect(chronicleNote(chronicleRead([entry(1)], 9, null))).toBe("");
    // With nothing loaded the empty text tells the failure; it is not said twice.
    expect(chronicleNote(chronicleRead([], 9, "lost"))).toBe("");
  });
});
