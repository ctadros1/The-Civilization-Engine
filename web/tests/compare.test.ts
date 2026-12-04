import { describe, expect, it } from "vitest";

import {
  comparison,
  goodsOfferedText,
  lawsInForceText,
  moneyText,
  polityAt,
  workshopsText,
  type Comparison,
} from "../src/compare.js";
import type {
  FirmBrief,
  GoodInfo,
  GovernmentInfo,
  LawLine,
  MarketInfo,
  PolityLine,
  SettlementBrief,
  SettlementWealth,
  WealthInfo,
  WealthSpread,
} from "../src/net/messages.js";

const DAY = 24 * 60;

const GOODS: GoodInfo[] = [
  { id: "core:grain", name: "Grain", purpose: "food", kcalPerKg: 3400, eaten: "cooked", toolLifeH: 0 },
  { id: "core:sickle", name: "Sickle", purpose: "tool", kcalPerKg: 0, eaten: "never", toolLifeH: 400 },
];

function settlement(over: Partial<SettlementBrief> = {}): SettlementBrief {
  return {
    id: 1,
    name: "Oakholt",
    x: 0,
    y: 0,
    foundedMinute: 0,
    population: 30,
    foodDays: 212.4,
    foodShort: false,
    harvestKg: 0,
    founding: "one of the groups the world began with",
    year: "",
    abandonedMinute: -1,
    contacts: "",
    coalitions: [],
    style: "founded to build 45° roofs",
    householdResolved: false,
    ...over,
  };
}

function law(status: LawLine["status"]): LawLine {
  return { status } as LawLine;
}

function polity(over: Partial<PolityLine> = {}): PolityLine {
  return {
    polity: 1,
    settlement: 1,
    name: "Oakholt",
    foundedMinute: 0,
    custom: "The adults who come to the hearth decide by acclamation.",
    members: 18,
    store: "grain 322 kg",
    storeKg: 322,
    laws: [law("in force"), law("rejected"), law("in force")],
    gatheringLaw: 0,
    gatheringMinute: 0,
    gatheringPresent: 0,
    offices: [],
    label: "Council community",
    labelModifiers: [],
    labelWhy: [],
    labelConfidence: 0.5,
    gatheringCases: [],
    customHistory: [],
    bodyMembers: 18,
    factions: [],
    petitions: [],
    refusals: [],
    revolts: [],
    coups: [],
    relations: [],
    settlements: [],
    ended: "",
    elections: [],
    capture: [],
    projects: [],
    ...over,
  };
}

function spread(over: Partial<WealthSpread> = {}): WealthSpread {
  return {
    year: 2,
    households: 6,
    people: 24,
    giniGoods: 0.21,
    giniHeld: 0.3,
    giniWorked: 0.12,
    giniFloor: 0.05,
    topTenthGoods: 0.18,
    holdingNone: 1 / 3,
    workingNone: 0,
    goodsHPerHead: 58.4,
    workedHaPerHead: 0.15,
    floorM2PerHouse: 13.2,
    commonHa: 0,
    roofedM2PerHouse: 13.2,
    storageKgPerHouse: 1320,
    ...over,
  };
}

function wealthOf(settlement: number, now: WealthSpread | null): SettlementWealth {
  return { settlement, name: "", now, households: [], history: [], loans: [], coin: [], peopleYears: [] };
}

function market(over: Partial<MarketInfo> = {}): MarketInfo {
  return {
    settlement: 1,
    settlementName: "Oakholt",
    money: -1,
    summary: "",
    trades: 0,
    memoryDays: 30,
    goods: [],
    offers: [],
    recent: [],
    history: [],
    outsiders: "",
    between: [],
    onTheWay: "",
    ...over,
  };
}

function firm(settlement: number, open: boolean): FirmBrief {
  return { settlement, open } as FirmBrief;
}

function cells(c: Comparison, label: string): string[] {
  for (const g of c.groups) {
    const r = g.rows.find((x) => x.label === label);
    if (r) return r.cells;
  }
  throw new Error(`no row ${label}`);
}

describe("settlements side by side", () => {
  const two = [
    settlement(),
    settlement({ id: 2, name: "Elmhollow", population: 25, foodDays: 4.2, foodShort: true, style: "" }),
  ];
  const government: GovernmentInfo = {
    minute: 0,
    polities: [polity(), polity({ polity: 2, settlement: 2, name: "Elmhollow", label: "", laws: [] })],
    sieges: [],
  };
  const wealth: WealthInfo = {
    rev: 1,
    regimeName: "Customary fields",
    settlements: [wealthOf(1, spread()), wealthOf(2, null)],
  };
  const markets = [
    market({
      money: 0,
      goods: [
        { good: 0, offered: 40, sellers: 2, workshops: 0, sold: 5, unmet: 0, unmetWorthH: 0, acceptance: 0.61, lastPayment: 0, lastPrice: 1 },
        { good: 1, offered: 1, sellers: 1, workshops: 1, sold: 0, unmet: 0, unmetWorthH: 0, acceptance: 0.25, lastPayment: 0, lastPrice: 12 },
      ],
    }),
  ];

  it("has a column a settlement, in the snapshot's order", () => {
    const c = comparison({ settlements: two, government, wealth, markets, firms: [], goods: GOODS });
    expect(c.columns.map((x) => x.name)).toEqual(["Oakholt", "Elmhollow"]);
    expect(c.missing).toEqual([]);
    for (const g of c.groups) for (const r of g.rows) expect(r.cells).toHaveLength(2);
    expect(c.groups.map((g) => g.heading)).toEqual([
      "People",
      "Government",
      "Wealth, under customary fields",
      "Economy",
      "Building",
    ]);
  });

  it("joins people, polity, wealth, market and style by settlement", () => {
    const c = comparison({
      settlements: two,
      government,
      wealth,
      markets,
      firms: [firm(1, true), firm(1, false), firm(2, true)],
      goods: GOODS,
    });
    expect(cells(c, "People")).toEqual(["30", "25"]);
    expect(cells(c, "Food in store")).toEqual(["212 days", "4.2 days, short of food"]);
    expect(cells(c, "Called")).toEqual(["Council community (confidence 0.50)", "not yet named"]);
    expect(cells(c, "Decides by")[0]).toBe("The adults who come to the hearth decide by acclamation.");
    expect(cells(c, "Members")).toEqual(["18 adults", "18 adults"]);
    expect(cells(c, "Laws in force")).toEqual(["2 laws", "none"]);
    expect(cells(c, "Common store")[0]).toBe("grain 322 kg");
    expect(cells(c, "Households")).toEqual(["6", "none"]);
    expect(cells(c, "Goods")).toEqual(["58 h a head (Gini 0.21)", "nobody lives here now"]);
    expect(cells(c, "Richest tenth's goods")).toEqual(["18%", ""]);
    expect(cells(c, "Land worked")[0]).toBe("0.15 ha a head (Gini 0.12)");
    expect(cells(c, "Floor area")[0]).toBe("13 m² a house (Gini 0.05)");
    expect(cells(c, "Trades by")).toEqual(["money: grain", "no market yet"]);
    expect(cells(c, "Paid in")).toEqual(["grain 61% · sickle 25%", ""]);
    expect(cells(c, "Goods offered")).toEqual(["2 goods", ""]);
    expect(cells(c, "Workshops")).toEqual(["1 open, 1 closed", "1 open"]);
    expect(cells(c, "Style")).toEqual(["founded to build 45° roofs", "nothing to say yet"]);
  });

  it("leaves out the rows of what is not read yet, and says so", () => {
    const c = comparison({ settlements: two, government: null, wealth: null, markets: null, firms: null, goods: GOODS });
    expect(c.groups.map((g) => g.heading)).toEqual(["People", "Building"]);
    expect(c.missing).toEqual(["the government", "the wealth measures", "the markets", "the workshops"]);
    const markets = comparison({ settlements: two, government, wealth, markets: null, firms: [], goods: GOODS });
    expect(markets.missing).toEqual(["the markets"]);
    expect(markets.groups.find((g) => g.heading === "Economy")!.rows.map((r) => r.label)).toEqual(["Workshops"]);
  });

  it("tells an abandoned settlement and one whose polity was taken in", () => {
    const left = settlement({ id: 3, name: "Ashford", abandonedMinute: 40 * DAY, population: 0 });
    const taken = polity({ polity: 3, settlement: 3, ended: "taken in by Oakholt's polity on 9 June of year 12, by annexation" });
    const c = comparison({
      settlements: [left],
      government: { minute: 0, polities: [taken], sieges: [] },
      wealth: null,
      markets: null,
      firms: null,
      goods: GOODS,
    });
    expect(c.columns[0]!.abandoned).toBe(true);
    expect(cells(c, "People")[0]).toBe("none: abandoned Year 1 · Feb 10 · 00:00");
    expect(cells(c, "Food in store")[0]).toBe("none");
    expect(cells(c, "Decides by")[0]).toBe(
      "decides no more: taken in by Oakholt's polity on 9 June of year 12, by annexation",
    );
  });

  it("says a settlement has no polity before its first midnight", () => {
    const c = comparison({
      settlements: two,
      government: { minute: 0, polities: [], sieges: [] },
      wealth: null,
      markets: null,
      firms: null,
      goods: GOODS,
    });
    expect(cells(c, "Called")).toEqual(["no polity", "no polity"]);
    expect(cells(c, "Laws in force")).toEqual(["", ""]);
  });
});

describe("the comparison's words", () => {
  it("pick the polity still deciding at a seat", () => {
    const ended = polity({ polity: 1, ended: "taken in" });
    const live = polity({ polity: 4 });
    const g = { minute: 0, polities: [ended, live], sieges: [] };
    expect(polityAt(g, 1)).toBe(live);
    expect(polityAt({ ...g, polities: [ended] }, 1)).toBe(ended);
    expect(polityAt(g, 9)).toBeNull();
  });

  it("count laws, goods offered and workshops", () => {
    expect(lawsInForceText({ laws: [] })).toBe("none");
    expect(lawsInForceText({ laws: [law("in force")] })).toBe("1 law");
    expect(lawsInForceText({ laws: [law("in force"), law("lapsed"), law("in force")] })).toBe("2 laws");
    expect(goodsOfferedText({ goods: [] })).toBe("none");
    expect(moneyText(GOODS, { money: -1 })).toBe("barter");
    expect(moneyText(GOODS, { money: 1 })).toBe("money: sickle");
    expect(moneyText(GOODS, { money: 7 })).toBe("money: a good no longer known");
    expect(workshopsText([], 1)).toBe("none");
    expect(workshopsText([firm(1, false)], 1)).toBe("0 open, 1 closed");
    expect(workshopsText([firm(2, true)], 1)).toBe("none");
  });
});
