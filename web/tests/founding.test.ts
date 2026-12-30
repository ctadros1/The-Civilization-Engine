import { describe, expect, it } from "vitest";

import {
  chosenCultures,
  cultureById,
  cultureHint,
  cultureLabel,
  foundedBy,
  foundersBrought,
  groupCount,
  paceHint,
  paceText,
  scenarioNeighbours,
  startById,
  startGroups,
  startHint,
} from "../src/founding.js";
import type { SettlementBrief, Welcome, WorldInfo } from "../src/net/messages.js";
import { MAX_FOUNDING_GROUPS } from "../src/settlements.js";

const START = {
  id: "core:start/kilns_and_copper",
  name: "Kilns and copper",
  description: "A few founders also know firing brick and tile and smelting copper.",
  techniques: [1, 2],
  adds: ["One founder in ten also knows firing brick and tile"],
  scenarioMark: "",
  bands: 0,
};
const MILL_TOWN = {
  id: "later:start/mill_town",
  name: "Mill town",
  description: "Three bands who know the water mill.",
  techniques: [],
  adds: ["Each band finds a mill dug and a water wheel in it"],
  scenarioMark: "This world was started with machines and buildings already in place.",
  bands: 3,
};
const CULTURE = {
  id: "core:culture/households_first",
  name: "Households first",
  description: "Its founders tend to hold a household's say over what is its own a little dearer.",
  shifts: ["Its founders tend to hold a household's say over what is its own dearer (+0.40)"],
};
const technique = (name: string) => ({
  id: name,
  name,
  can: "",
  domain: -1,
  requires: "",
  learnH: 1,
  upbringing: false,
});
const WELCOME = {
  techniques: [technique("Knapping"), technique("Firing brick and tile"), technique("Smelting copper")],
  starts: [START],
  cultures: [CULTURE],
} as unknown as Welcome;

function world(over: Partial<WorldInfo> = {}): WorldInfo {
  return { startId: "", startName: "", regimeId: "", regimeName: "", ...over } as WorldInfo;
}

describe("the start and cultures a new world is created with (wire 1.123)", () => {
  it("counts a culture for each founding group typed, the first band first", () => {
    expect(groupCount("")).toBe(1);
    expect(groupCount("  ")).toBe(1);
    expect(groupCount("40, 30")).toBe(3);
    expect(groupCount("40 30,")).toBe(3);
    // A size still being corrected still counts as a group.
    expect(groupCount("40, x")).toBe(3);
    expect(groupCount(Array(40).fill("30").join(","))).toBe(MAX_FOUNDING_GROUPS);
    expect(cultureLabel(0)).toBe("Culture of the first band");
    expect(cultureLabel(2)).toBe("Culture of group 3");
  });

  it("sends no culture when none is chosen, and none past the last chosen", () => {
    expect(chosenCultures([])).toEqual([]);
    expect(chosenCultures(["", "", ""])).toEqual([]);
    expect(chosenCultures(["", CULTURE.id, ""])).toEqual(["", CULTURE.id]);
    expect(chosenCultures([CULTURE.id])).toEqual([CULTURE.id]);
  });

  it("finds only what the kernel offered, and none for none", () => {
    expect(startById(WELCOME, START.id)).toBe(START);
    expect(startById(WELCOME, "")).toBeNull();
    expect(startById(WELCOME, "core:start/nowhere")).toBeNull();
    expect(startById(null, START.id)).toBeNull();
    expect(cultureById(WELCOME, CULTURE.id)).toBe(CULTURE);
    expect(cultureById(WELCOME, "")).toBeNull();
  });

  it("sets labelled scenarios apart and fills in the bands they are meant for (wire 1.128)", () => {
    expect(startGroups([MILL_TOWN, START])).toEqual({ knowledge: [START], scenarios: [MILL_TOWN] });
    expect(startGroups([START]).scenarios).toEqual([]);
    expect(scenarioNeighbours(MILL_TOWN, 30)).toBe("30, 30");
    expect(scenarioNeighbours({ ...MILL_TOWN, bands: 1 }, 30)).toBe("");
    // As many groups as the field itself would count, and never more than a world takes.
    expect(groupCount(scenarioNeighbours(MILL_TOWN, 30))).toBe(3);
    expect(groupCount(scenarioNeighbours({ ...MILL_TOWN, bands: 99 }, 30))).toBe(MAX_FOUNDING_GROUPS);
  });

  it("says what a start and a culture bring, in the kernel's words", () => {
    expect(startHint(null)).toContain("what the people profile gives");
    expect(startHint(START)).toBe(START.description);
    expect(cultureHint(null)).toBe("Its founders are drawn as the content's people are.");
    const hint = cultureHint(CULTURE);
    expect(hint).toContain(CULTURE.description);
    expect(hint).toContain(CULTURE.shifts[0]);
    expect(hint).toContain("let go once they are");
  });

  it("names what founders brought in the world panel", () => {
    expect(foundersBrought(world(), WELCOME)).toBe("the people profile's techniques alone");
    expect(foundersBrought(world({ startId: START.id, startName: START.name }), WELCOME)).toBe(
      "Kilns and copper: also firing brick and tile, smelting copper",
    );
    // Without the welcome's list, the kernel's name alone; without a name, the id.
    expect(foundersBrought(world({ startId: START.id, startName: START.name }), null)).toBe(
      "Kilns and copper",
    );
    expect(foundersBrought(world({ startId: "mod:start/x" }), WELCOME)).toBe("mod:start/x");
  });

  it("names the culture a settlement's founding group was created under", () => {
    const s = { foundingCulture: "", foundingCultureName: "" } as SettlementBrief;
    expect(foundedBy(s)).toBeNull();
    const line = foundedBy({ ...s, foundingCulture: CULTURE.id, foundingCultureName: CULTURE.name });
    expect(line).toContain("Founded by");
    expect(line).toContain("“Households first”");
    expect(line).toContain("not a trait");
  });
});

describe("the pace of finding (wire 1.125)", () => {
  it("is said as a number of times", () => {
    expect([100, 1000, 2500, 100_000].map(paceText)).toEqual(["0.1 ×", "1 ×", "2.5 ×", "100 ×"]);
  });

  it("tells the fewest years at each pace, from what the kernel reckons at 1", () => {
    const welcome = {
      finding: [
        { people: 150, years: 1234 },
        { people: 1000, years: 185.1 },
        { people: 5000, years: 37 },
      ],
    } as unknown as Welcome;
    expect(paceHint(welcome, 1000)).toContain(
      "150 people about 1,200 years; 1,000 people about 190 years; 5,000 people about 37 years.",
    );
    expect(paceHint(welcome, 100_000)).toContain(
      "150 people about 12 years; 1,000 people about 2 years; 5,000 people under 1 year.",
    );
    // From a host that does not say, only what it does.
    expect(paceHint(null, 1000)).toBe("Scales the chance that work or trying finds something, and nothing else.");
  });
});
