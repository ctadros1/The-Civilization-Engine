import { describe, expect, it } from "vitest";

import {
  compareNotes,
  comparison,
  drewByRightText,
  fireHelpedText,
  fireHelpNowText,
  goodsOfferedText,
  heldBy,
  livesUnderText,
  lawsInForceText,
  moneyText,
  polityAt,
  waterReachText,
  workshopsText,
  type Comparison,
} from "../src/compare.js";
import type {
  CoverageHome,
  CoverageInfo,
  CoverageSource,
  FireHelp,
  FirmBrief,
  GoodInfo,
  GovernmentInfo,
  LawLine,
  MarketInfo,
  PolityLine,
  SettlementBrief,
  SettlementWealth,
  TravelYear,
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
    foundingCulture: "",
    foundingCultureName: "",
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
    held: [],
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
  return { settlement, name: "", now, households: [], history: [], loans: [], coin: [], peopleYears: [], travel: [] };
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

function source(kind: number, minutes: number | null, days = 0): CoverageSource {
  return { name: "a source", x: 0, y: 0, kind, minutes, days };
}

function help(over: Partial<FireHelp> = {}): FireHelp {
  return {
    adultsNow: 2,
    nearestWalkMin: 1,
    unknownRoutes: 0,
    waterAvailable: true,
    fireEpisodes: 0,
    helpedEpisodes: 0,
    helpers: 0,
    waterL: 0,
    firstWorkMin: null,
    observerEpisodes: 0,
    ...over,
  };
}

function home(settlement: number, over: Partial<CoverageHome> = {}): CoverageHome {
  return {
    household: 1,
    name: "Bo's household",
    x: 0,
    y: 0,
    settlement,
    nearest: source(5, 0.5),
    byRight: null,
    drew: [source(5, 0.5, 30)],
    words: [],
    fireHelp: help(),
    ...over,
  };
}

function coverage(homes: CoverageHome[]): CoverageInfo {
  return {
    lens: 2,
    title: "Help at a fire",
    scope: "Every settlement",
    periods: ["", "the past 30 days, today included"],
    denominator: "",
    homes,
    limitMin: 60,
    days: 30,
    summary: [],
    places: [],
  };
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

  const services = coverage([home(1), home(1, { nearest: source(1, 3), drew: [source(2, 3, 12)] }), home(2)]);

  it("has a column a settlement, in the snapshot's order", () => {
    const c = comparison({ settlements: two, government, wealth, markets, firms: [], goods: GOODS, services, thisYear: 3 });
    expect(c.columns.map((x) => x.name)).toEqual(["Oakholt", "Elmhollow"]);
    expect(c.missing).toEqual([]);
    for (const g of c.groups) for (const r of g.rows) expect(r.cells).toHaveLength(2);
    expect(c.groups.map((g) => g.heading)).toEqual([
      "People",
      "Government",
      "Wealth, under customary fields",
      "Travel",
      "Economy",
      "Services",
      "Building",
    ]);
  });

  it("counts each settlement's homes for its services, from the lens's homes", () => {
    const fire = home(2, { fireHelp: help({ adultsNow: 0, waterAvailable: false, fireEpisodes: 2, helpedEpisodes: 1 }) });
    const away = home(9);
    const c = comparison({
      settlements: two,
      government,
      wealth,
      markets,
      firms: [],
      goods: GOODS,
      services: coverage([...services.homes, fire, away]),
      thisYear: 3,
    });
    expect(cells(c, "Water within reach")).toEqual([
      "of 2 homes: 1 within a minute's walk, 1 within 5 minutes",
      "of 2 homes: 2 within a minute's walk",
    ]);
    expect(cells(c, "Drew by right")).toEqual([
      "1 of 2 homes drew at a well by right in the past 30 days",
      "none of 2 homes drew at a well by right in the past 30 days",
    ]);
    expect(cells(c, "Help at a fire now")).toEqual([
      "2 of 2 homes have an adult within five minutes; 2 have water by right or a stored load",
      "1 of 2 homes have an adult within five minutes; 1 have water by right or a stored load",
    ]);
    expect(cells(c, "Fires helped")).toEqual([
      "no fire reached a home in the past 30 days",
      "1 of 2 times a fire reached a home, someone worked at it, in the past 30 days",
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
      services: null,
      thisYear: 3,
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
    const c = comparison({ settlements: two, government: null, wealth: null, markets: null, firms: null, goods: GOODS, services: null, thisYear: 3 });
    expect(c.groups.map((g) => g.heading)).toEqual(["People", "Building"]);
    expect(c.missing).toEqual([
      "the government",
      "the wealth measures",
      "the travel tally",
      "the markets",
      "the workshops",
      "the services",
    ]);
    const markets = comparison({ settlements: two, government, wealth, markets: null, firms: [], goods: GOODS, services, thisYear: 3 });
    expect(markets.missing).toEqual(["the markets"]);
    expect(markets.groups.find((g) => g.heading === "Economy")!.rows.map((r) => r.label)).toEqual(["Workshops"]);
  });

  it("tells a source whose read failed as failed, never as on its way", () => {
    const none = { government: null, wealth: null, markets: null, firms: null, services: null };
    const unread = comparison({ settlements: two, government: null, wealth: null, markets: null, firms: null, goods: GOODS, services: null, thisYear: 3 });
    // Nothing read yet, nothing failed: all on its way.
    expect(compareNotes(unread, none)).toEqual({
      asking:
        "Asking the host for the government, the wealth measures, the travel tally, the markets, the workshops, the services; their rows follow.",
      failed: "",
      stale: "",
    });
    // Reads that failed before anything came: said so, and no longer asked for.
    expect(
      compareNotes(unread, { ...none, wealth: "the host did not answer in time", services: "lost" }),
    ).toEqual({
      asking: "Asking the host for the government, the markets, the workshops; their rows follow.",
      failed:
        "The wealth measures and the travel tally could not be read: the host did not answer in time. The services could not be read: lost.",
      stale: "",
    });
    // Read once, then not read again: its rows are the last read's.
    const read = comparison({ settlements: two, government, wealth, markets: [], firms: [], goods: GOODS, services, thisYear: 3 });
    expect(compareNotes(read, { ...none, markets: "lost", services: "gone" })).toEqual({
      asking: "",
      failed: "",
      stale: "Not up to date: the markets: lost; the services: gone.",
    });
    expect(compareNotes(read, none)).toEqual({ asking: "", failed: "", stale: "" });
  });

  it("gives each settlement's latest day of travel, from the wealth reply", () => {
    const year: TravelYear = {
      year: 3,
      days: 600,
      minutesADay: 41.7,
      groups: [],
      purposes: [
        { name: "farm", trips: 300, minutes: 7200, minutesADay: 12 },
        { name: "fetch water", trips: 900, minutes: 3000, minutesADay: 5 },
      ],
      modes: [],
      waits: 0,
      waitedMin: 0,
    };
    const travelled: WealthInfo = {
      ...wealth,
      settlements: [{ ...wealthOf(1, spread()), travel: [{ ...year, year: 2, minutesADay: 30 }, year] }, wealthOf(2, null)],
    };
    const c = comparison({ settlements: two, government, wealth: travelled, markets, firms: [], goods: GOODS, services, thisYear: 3 });
    expect(cells(c, "A day's travel")).toEqual(["42 min a day, year 3 so far; most for farm, 12 min", "none counted"]);
    const later = comparison({ settlements: two, government, wealth: travelled, markets, firms: [], goods: GOODS, services, thisYear: 4 });
    expect(cells(later, "A day's travel")[0]).toBe("42 min a day, year 3; most for farm, 12 min");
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
      services: null,
      thisYear: 3,
    });
    expect(c.columns[0]!.abandoned).toBe(true);
    expect(cells(c, "People")[0]).toBe("none: abandoned Year 1 · Feb 10 · 00:00");
    expect(cells(c, "Food in store")[0]).toBe("none");
    expect(cells(c, "Decides by")[0]).toBe(
      "decides no more: taken in by Oakholt's polity on 9 June of year 12, by annexation",
    );
    // Taken in, it lives under the polity that holds it (wire 1.120); without the taker's line it
    // has no polity of its own.
    expect(cells(c, "Lives under")[0]).toBe("no polity");
    const taker = polity({
      settlements: [
        "Oakholt, its seat, since 1 January of year 1",
        "Ashford, taken in on 9 June of year 12 from Ashford's polity, by annexation",
      ],
      held: [3],
    });
    const under = comparison({
      settlements: [settlement(), left],
      government: { minute: 0, polities: [taker, taken], sieges: [] },
      wealth: null,
      markets: null,
      firms: null,
      goods: GOODS,
      services: null,
      thisYear: 3,
    });
    expect(cells(under, "Lives under")).toEqual([
      "its own",
      "Oakholt's polity (Council community): taken in on 9 June of year 12 from Ashford's polity, by annexation",
    ]);
  });

  it("says a settlement has no polity before its first midnight", () => {
    const c = comparison({
      settlements: two,
      government: { minute: 0, polities: [], sieges: [] },
      wealth: null,
      markets: null,
      firms: null,
      goods: GOODS,
      services: null,
      thisYear: 3,
    });
    expect(cells(c, "Called")).toEqual(["no polity", "no polity"]);
    expect(cells(c, "Lives under")).toEqual(["no polity", "no polity"]);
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

  it("find who took a settlement in, and say whom it lives under", () => {
    const taker = polity({ settlements: ["Oakholt, its seat, since …", "Bree, taken in on 3 May of year 4, by annexation"], held: [5] });
    const gone = polity({ polity: 7, settlement: 8, ended: "taken in by …", held: [5] });
    const g = { minute: 0, polities: [gone, taker], sieges: [] };
    expect(heldBy(g, 5)).toEqual({ polity: taker, words: "Bree, taken in on 3 May of year 4, by annexation" });
    expect(heldBy(g, 1)).toBeNull();
    expect(heldBy({ ...g, polities: [gone] }, 5)).toBeNull();
    expect(livesUnderText(g, 5, "Bree")).toBe("Oakholt's polity (Council community): taken in on 3 May of year 4, by annexation");
    // The words kept whole when they do not begin with the settlement's name.
    expect(livesUnderText(g, 5, "Brea")).toBe(
      "Oakholt's polity (Council community): Bree, taken in on 3 May of year 4, by annexation",
    );
    expect(livesUnderText(g, 1, "Oakholt")).toBe("its own");
    expect(livesUnderText(g, 8, "Ashford")).toBe("no polity");
    // A taker not yet named is named alone; words the kernel did not send are not promised.
    const unnamed = { ...g, polities: [{ ...taker, label: "" }] };
    expect(livesUnderText(unnamed, 5, "Bree")).toBe("Oakholt's polity: taken in on 3 May of year 4, by annexation");
    const unworded = { ...g, polities: [{ ...taker, settlements: ["Oakholt, its seat, since …"] }] };
    expect(livesUnderText(unworded, 5, "Bree")).toBe("Oakholt's polity (Council community)");
  });

  it("count homes by water and help at a fire", () => {
    expect(waterReachText([], 60)).toBe("no homes");
    expect(waterReachText([home(1, { nearest: null }), home(1, { nearest: source(4, 20) })], 60)).toBe(
      "of 2 homes: 1 farther, within an hour, 1 none within 60 minutes' walk",
    );
    // The walk searched is said in whole minutes.
    expect(waterReachText([home(1, { nearest: null })], 59.6)).toBe("of 1 home: 1 none within 60 minutes' walk");
    expect(drewByRightText([], 30)).toBe("");
    expect(drewByRightText([home(1, { drew: [source(1, 0.1, 30), source(2, 2, 3)] })], 30)).toBe(
      "1 of 1 home drew at a well by right in the past 30 days",
    );
    expect(fireHelpNowText([home(1, { fireHelp: undefined })])).toBe("");
    expect(fireHelpedText([home(1, { fireHelp: undefined })], 30)).toBe("");
    expect(fireHelpedText([home(1, { fireHelp: help({ fireEpisodes: 1, helpedEpisodes: 1 }) })], 30)).toBe(
      "1 of 1 time a fire reached a home, someone worked at it, in the past 30 days",
    );
  });
});
