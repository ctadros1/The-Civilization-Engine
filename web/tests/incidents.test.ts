import { describe, expect, it } from "vitest";

import {
  CHRONICLE_KINDS,
  INCIDENT_KINDS,
  chronicleKeeps,
  curveBars,
  floodDepthLine,
  kindClass,
  stepText,
  stepWhen,
  totalsLine,
} from "../src/incidents.js";
import type { ChronicleEntry } from "../src/net/messages.js";

const DAY = 1440;

describe("the Incidents panel's words", () => {
  it("counts each kind before anything else, and the observer's share", () => {
    expect(totalsLine({ kind: 1, all: 0, known: 0, polity: 0, observer: 0 })).toBe("Takings: none");
    expect(totalsLine({ kind: 1, all: 12, known: 5, polity: 2, observer: 0 })).toBe(
      "Takings: 12 in all; 5 known to someone; 2 before a gathering",
    );
    expect(totalsLine({ kind: 2, all: 1, known: 0, polity: 0, observer: 0 })).toBe(
      "Illness: 1 case; 0 known to someone now; none named by a law",
    );
    expect(totalsLine({ kind: 2, all: 9, known: 3, polity: 2, observer: 9 })).toBe(
      "Illness: 9 cases; 3 known to someone now; 2 named by a law; 9 the observer's",
    );
    expect(kindClass(1)).toBe("taking");
    expect(kindClass(2)).toBe("illness");
    // Wire 1.68: fires, counted by the truth alone while nobody in the world tells of one.
    expect(totalsLine({ kind: 4, all: 0, known: 0, polity: 0, observer: 0 })).toBe("Fires: none");
    expect(totalsLine({ kind: 4, all: 1, known: 0, polity: 0, observer: 0 })).toBe("Fires: 1 building burned");
    expect(totalsLine({ kind: 4, all: 7, known: 0, polity: 0, observer: 7 })).toBe(
      "Fires: 7 buildings burned; 7 the observer's",
    );
    expect(kindClass(4)).toBe("fire");
    // Wire 1.91: buildings that fell or cracked when the ground shook, counted by the truth alone.
    expect(totalsLine({ kind: 11, all: 0, known: 0, polity: 0, observer: 0 })).toBe(
      "Shaken buildings: none fell or cracked",
    );
    expect(totalsLine({ kind: 11, all: 3, known: 0, polity: 0, observer: 3 })).toBe(
      "Shaken buildings: 3 fell or cracked; 3 the observer's",
    );
    expect(kindClass(11)).toBe("shaken");
    // Wire 1.69: high water and storm damage, counted by the truth alone, never "other".
    expect(totalsLine({ kind: 6, all: 0, known: 0, polity: 0, observer: 0 })).toBe("High water: none");
    expect(totalsLine({ kind: 6, all: 1, known: 0, polity: 0, observer: 1 })).toBe(
      "High water: 1 time a reach rose above its banks; 1 the observer's",
    );
    expect(totalsLine({ kind: 6, all: 3, known: 1, polity: 0, observer: 0 })).toBe(
      "High water: 3 times a reach rose above its banks",
    );
    expect(totalsLine({ kind: 8, all: 0, known: 0, polity: 0, observer: 0 })).toBe("Storm damage: none");
    expect(totalsLine({ kind: 8, all: 4, known: 4, polity: 0, observer: 4 })).toBe(
      "Storm damage: 4 coverings torn; 4 the observer's",
    );
    expect(kindClass(6)).toBe("high-water");
    expect(kindClass(8)).toBe("storm-damage");
    expect(INCIDENT_KINDS.map((k) => k.code)).toEqual([0, 1, 2, 4, 6, 8, 10, 11]);
  });

  it("tells a step as precisely as it is known, and never invents an hour", () => {
    const day = { label: "Fell ill", minute: 400 * DAY, state: "reached" as const, byDay: true, words: "for 4 days" };
    expect(stepWhen(day)).not.toContain(":");
    expect(stepText(day)).toMatch(/^Fell ill: \d+ \w+ of year \d+ — for 4 days$/);
    const minute = { ...day, label: "Went to take", minute: 400 * DAY + 14 * 60 + 5, byDay: false, words: "" };
    expect(stepWhen(minute)).toMatch(/, 14:05$/);
    expect(stepText(minute)).not.toContain("—");
    const never = { ...day, label: "Seen", minute: -1, state: "not reached" as const, words: "nobody saw them abed" };
    expect(stepText(never)).toBe("Seen: not reached — nobody saw them abed");
    expect(stepWhen({ ...never, state: "not recorded" })).toBe("not recorded");
  });

  it("draws an outbreak's days to the tallest, a day with none keeping its place", () => {
    expect(curveBars({ took: [2, 0, 4], onset: [0, 1, 2] })).toEqual([
      { took: 0.5, onset: 0 },
      { took: 0, onset: 0.25 },
      { took: 1, onset: 0.5 },
    ]);
    expect(curveBars({ took: [], onset: [] })).toEqual([]);
  });
});

describe("the chronicle's filter", () => {
  const entry = (link: number, ...towns: number[]): Pick<ChronicleEntry, "link" | "spans"> => ({
    link: link === 0 ? null : { kind: link, id: 7 },
    spans: [
      { kind: "text", text: "A fire at ", id: 0 },
      ...towns.map((id) => ({ kind: "settlement" as const, text: `town ${id}`, id })),
    ],
  });
  const kind = (label: string) => CHRONICLE_KINDS.findIndex((k) => k.label === label);

  it("keeps every entry when nothing is chosen", () => {
    expect(chronicleKeeps(entry(0), 0, 0)).toBe(true);
    expect(chronicleKeeps(entry(5, 3), 0, 0)).toBe(true);
  });

  it("keeps an incident's kind, a building's fire and a conflagration alike", () => {
    expect(chronicleKeeps(entry(4), kind("Fires"), 0)).toBe(true);
    expect(chronicleKeeps(entry(5), kind("Fires"), 0)).toBe(true);
    expect(chronicleKeeps(entry(1), kind("Fires"), 0)).toBe(false);
    expect(chronicleKeeps(entry(0), kind("Fires"), 0)).toBe(false);
    expect(chronicleKeeps(entry(0), kind("Not an incident"), 0)).toBe(true);
    expect(chronicleKeeps(entry(12), kind("Earthquakes"), 0)).toBe(true);
  });

  it("keeps a settlement's entries only where they name it", () => {
    expect(chronicleKeeps(entry(4, 3, 9), 0, 9)).toBe(true);
    expect(chronicleKeeps(entry(4, 3), 0, 9)).toBe(false);
    expect(chronicleKeeps(entry(0), 0, 9)).toBe(false);
    expect(chronicleKeeps(entry(4, 9), kind("Takings"), 9)).toBe(false);
    // A person who shares the settlement's id does not name the settlement.
    const person = entry(4, 3);
    person.spans.push({ kind: "person", text: "Wren", id: 9 });
    expect(chronicleKeeps(person, 0, 9)).toBe(false);
  });

  it("keeps what the kernel says is about knowledge (wire 1.124)", () => {
    const finds = kind("Finds, lessons and losses");
    expect(finds).toBeGreaterThan(0);
    expect(chronicleKeeps({ ...entry(0, 9), topic: "knowledge" }, finds, 0)).toBe(true);
    expect(chronicleKeeps({ ...entry(0, 9), topic: "knowledge" }, finds, 8)).toBe(false);
    expect(chronicleKeeps({ ...entry(0), topic: "" }, finds, 0)).toBe(false);
    // An older host sends no topic: nothing is claimed to be a find.
    expect(chronicleKeeps(entry(0), finds, 0)).toBe(false);
  });

  it("covers every link code the kernel sends, once", () => {
    const codes = CHRONICLE_KINDS.flatMap((k) => k.codes ?? []).sort((a, b) => a - b);
    expect(codes).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
  });
});

describe("a flood's page", () => {
  it("says the deepest water over a building or a field, and nothing when it reads 0", () => {
    expect(floodDepthLine({ peakDepthM: 0.6234 })).toBe("Deepest water over a building or a field: 0.62 m");
    expect(floodDepthLine({ peakDepthM: 1.5 })).toBe("Deepest water over a building or a field: 1.50 m");
    expect(floodDepthLine({ peakDepthM: 0.001 })).toBe("Deepest water over a building or a field: under 0.01 m");
    // None came over one, or the flood was saved before its depth was kept.
    expect(floodDepthLine({ peakDepthM: 0 })).toBeNull();
    expect(floodDepthLine({ peakDepthM: Number.NaN })).toBeNull();
  });
});
