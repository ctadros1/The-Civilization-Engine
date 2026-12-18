// Settlements side by side (plan §2's "Comparison" pillar; §8 33, ninth): one column a
// settlement, joining what the observer already reads: the snapshot's settlements, each polity,
// the wealth measures, the markets and the workshops; and (§8 34, first item) each home's water
// and help at a fire from the lens query, and the polity a settlement taken in lives under. Pure
// functions; the kernel measures and words everything, and this only lines the pieces up and
// counts homes. Nothing here is a new figure.

import { REACH_BANDS, reachBand } from "./coverage.js";
import { formatDays, formatPercent, formatSimMinute } from "./format.js";
import { labelText, membersText } from "./government.js";
import { paymentsText } from "./market.js";
import { travelCompareText } from "./settlement-page.js";
import type {
  CoverageHome,
  CoverageInfo,
  FirmBrief,
  GoodInfo,
  GovernmentInfo,
  MarketInfo,
  PolityLine,
  SettlementBrief,
  WealthInfo,
} from "./net/messages.js";
import { measureRows } from "./wealth.js";

/** A settlement's column. */
export interface CompareColumn {
  id: number;
  name: string;
  abandoned: boolean;
}

/** One measure across the settlements: a cell a column, in the columns' order. */
export interface CompareRow {
  label: string;
  cells: string[];
}

/** The rows of one source, under its heading. */
export interface CompareGroup {
  heading: string;
  rows: CompareRow[];
}

export interface Comparison {
  columns: CompareColumn[];
  groups: CompareGroup[];
  /** The sources not read yet, whose rows are left out: "the government", "the markets". */
  missing: string[];
}

export interface CompareSources {
  settlements: SettlementBrief[];
  government: GovernmentInfo | null;
  wealth: WealthInfo | null;
  markets: MarketInfo[] | null;
  firms: FirmBrief[] | null;
  goods: GoodInfo[];
  /** Every settlement's homes under the help-at-a-fire lens (lens 2, settlement 0), which carries
   * each home's water too (null = not read yet). */
  services: CoverageInfo | null;
  /** The year the clock is in: a settlement's travel this year is "so far". */
  thisYear: number;
}

/** The polity seated at `settlement`: the one still deciding, else the latest to end. */
export function polityAt(government: GovernmentInfo, settlement: number): PolityLine | null {
  const seated = government.polities.filter((p) => p.settlement === settlement);
  return seated.find((p) => !p.ended) ?? seated[seated.length - 1] ?? null;
}

/** The polity still deciding that took `settlement` in, with its words for it ("Ashford, taken in
 * on 9 June of year 12 from Ashford's polity, by annexation"): null when none did (wire 1.120). */
export function heldBy(
  government: GovernmentInfo,
  settlement: number,
): { polity: PolityLine; words: string } | null {
  for (const p of government.polities) {
    if (p.ended || p.settlement === settlement) continue;
    const i = p.held.indexOf(settlement);
    if (i >= 0) return { polity: p, words: p.settlements[i + 1] ?? "" };
  }
  return null;
}

/** The polity `settlement` lives under: "its own", "no polity", or, taken in by another,
 * "Oakholt's polity (Council community): taken in on 9 June of year 12 from Ashford's polity, by
 * annexation", the kernel's words without the settlement's own name before them. */
export function livesUnderText(government: GovernmentInfo, settlement: number, name: string): string {
  const held = heldBy(government, settlement);
  if (held) {
    const label = held.polity.label ? ` (${held.polity.label})` : "";
    const prefix = `${name}, `;
    const how = held.words.startsWith(prefix) ? held.words.slice(prefix.length) : held.words;
    return `${held.polity.name}'s polity${label}${how ? `: ${how}` : ""}`;
  }
  const own = polityAt(government, settlement);
  return own && !own.ended ? "its own" : "no polity";
}

function homesWords(n: number): string {
  return n === 1 ? "1 home" : `${n} homes`;
}

/** Could reach, in the Water lens's bands: "of 20 homes: 12 within a minute's walk, 6 within 5
 * minutes, 2 none within 60 minutes' walk"; "no homes". */
export function waterReachText(homes: CoverageHome[], limitMin: number): string {
  if (homes.length === 0) return "no homes";
  const bands = new Array<number>(REACH_BANDS.length).fill(0);
  let none = 0;
  for (const h of homes) {
    const b = reachBand(h.nearest?.minutes ?? null);
    if (b < 0) none += 1;
    else bands[b]! += 1;
  }
  const parts = REACH_BANDS.map((b, i) => (bands[i]! > 0 ? `${bands[i]} ${b.label}` : "")).filter((x) => x);
  if (none > 0) parts.push(`${none} none within ${Math.round(limitMin)} minutes' walk`);
  return `of ${homesWords(homes.length)}: ${parts.join(", ")}`;
}

/** Did come, by right: "5 of 20 homes drew at a well by right in the past 30 days"; "" with no
 * homes. A well by right is their polity's or their kin's (wire code 2). */
export function drewByRightText(homes: CoverageHome[], days: number): string {
  if (homes.length === 0) return "";
  const n = homes.filter((h) => h.drew.some((s) => s.kind === 2)).length;
  return `${n === 0 ? "none" : n} of ${homesWords(homes.length)} drew at a well by right in the past ${days} days`;
}

/** Help at a fire now, from the kernel's probe: "18 of 20 homes have an adult within five
 * minutes; 15 have water by right or a stored load"; "" with no homes or no probe. */
export function fireHelpNowText(homes: CoverageHome[]): string {
  const probed = homes.filter((h) => h.fireHelp);
  if (probed.length === 0) return "";
  const adults = probed.filter((h) => h.fireHelp!.adultsNow > 0).length;
  const water = probed.filter((h) => h.fireHelp!.waterAvailable).length;
  return `${adults} of ${homesWords(probed.length)} have an adult within five minutes; ${water} have water by right or a stored load`;
}

/** Help at a fire that did come: "3 of 4 times a fire reached a home, someone worked at it, in the
 * past 30 days"; "no fire reached a home in the past 30 days"; "" with no homes or no probe. */
export function fireHelpedText(homes: CoverageHome[], days: number): string {
  const probed = homes.filter((h) => h.fireHelp);
  if (probed.length === 0) return "";
  const fires = probed.reduce((n, h) => n + h.fireHelp!.fireEpisodes, 0);
  const helped = probed.reduce((n, h) => n + h.fireHelp!.helpedEpisodes, 0);
  if (fires === 0) return `no fire reached a home in the past ${days} days`;
  return `${helped} of ${fires} time${fires === 1 ? "" : "s"} a fire reached a home, someone worked at it, in the past ${days} days`;
}

/** Laws in force: "none", "1 law", "3 laws". */
export function lawsInForceText(p: Pick<PolityLine, "laws">): string {
  const n = p.laws.filter((l) => l.status === "in force").length;
  return n === 0 ? "none" : `${n} law${n === 1 ? "" : "s"}`;
}

/** How a market settles: "money: grain", or "barter". */
export function moneyText(goods: GoodInfo[], m: Pick<MarketInfo, "money">): string {
  if (m.money < 0) return "barter";
  return `money: ${(goods[m.money]?.name ?? "a good no longer known").toLowerCase()}`;
}

/** Goods someone offers there: "none", "1 good", "4 goods". */
export function goodsOfferedText(m: Pick<MarketInfo, "goods">): string {
  const n = m.goods.filter((g) => g.sellers > 0).length;
  return n === 0 ? "none" : `${n} good${n === 1 ? "" : "s"}`;
}

/** Workshops open there and closed: "2 open", "1 open, 3 closed", "none". */
export function workshopsText(firms: FirmBrief[], settlement: number): string {
  const here = firms.filter((f) => f.settlement === settlement);
  const open = here.filter((f) => f.open).length;
  const closed = here.length - open;
  if (here.length === 0) return "none";
  return closed > 0 ? `${open} open, ${closed} closed` : `${open} open`;
}

function row(label: string, columns: CompareColumn[], cell: (c: CompareColumn) => string): CompareRow {
  return { label, cells: columns.map(cell) };
}

/** Every settlement side by side, in the snapshot's order, from what the observer holds. */
export function comparison(src: CompareSources): Comparison {
  const columns: CompareColumn[] = src.settlements.map((s) => ({
    id: s.id,
    name: s.name || "A settlement",
    abandoned: s.abandonedMinute >= 0,
  }));
  const brief = new Map(src.settlements.map((s) => [s.id, s]));
  const at = (c: CompareColumn) => brief.get(c.id)!;
  const groups: CompareGroup[] = [];
  const missing: string[] = [];

  groups.push({
    heading: "People",
    rows: [
      row("People", columns, (c) => {
        const s = at(c);
        return s.abandonedMinute >= 0
          ? `none: abandoned ${formatSimMinute(s.abandonedMinute)}`
          : `${s.population}`;
      }),
      row("Food in store", columns, (c) => {
        const s = at(c);
        if (s.abandonedMinute >= 0) return "none";
        return `${formatDays(s.foodDays)}${s.foodShort ? ", short of food" : ""}`;
      }),
      row("Founded", columns, (c) => {
        const s = at(c);
        return `${formatSimMinute(s.foundedMinute)}${s.founding ? `, ${s.founding}` : ""}`;
      }),
    ],
  });

  const government = src.government;
  if (government) {
    const polity = new Map(columns.map((c) => [c.id, polityAt(government, c.id)]));
    const of = (c: CompareColumn, f: (p: PolityLine) => string, none = "no polity") => {
      const p = polity.get(c.id);
      return p ? f(p) : none;
    };
    groups.push({
      heading: "Government",
      rows: [
        row("Called", columns, (c) => of(c, (p) => labelText(p) || "not yet named")),
        row("Lives under", columns, (c) => livesUnderText(government, c.id, c.name)),
        row("Decides by", columns, (c) =>
          of(c, (p) => (p.ended ? `decides no more: ${p.ended}` : p.custom)),
        ),
        row("Members", columns, (c) => of(c, (p) => membersText(p), "")),
        row("Laws in force", columns, (c) => of(c, (p) => lawsInForceText(p), "")),
        row("Common store", columns, (c) => of(c, (p) => p.store, "")),
      ],
    });
  } else {
    missing.push("the government");
  }

  const wealth = src.wealth;
  if (wealth) {
    const measures = new Map(
      wealth.settlements.map((w) => [
        w.settlement,
        w.now ? { now: w.now, rows: measureRows(w.now, w.households) } : null,
      ]),
    );
    const measure = (c: CompareColumn, name: string) => {
      const m = measures.get(c.id);
      if (!m) return "nobody lives here now";
      const r = m.rows.find((x) => x.measure === name);
      if (!r) return "";
      return r.gini ? `${r.level} (Gini ${r.gini})` : r.level;
    };
    groups.push({
      heading: `Wealth, under ${wealth.regimeName.toLowerCase()}`,
      rows: [
        row("Households", columns, (c) => {
          const m = measures.get(c.id);
          return m ? `${m.now.households}` : "none";
        }),
        row("Goods", columns, (c) => measure(c, "Goods")),
        row("Richest tenth's goods", columns, (c) => {
          const m = measures.get(c.id);
          return m ? formatPercent(m.now.topTenthGoods) : "";
        }),
        row("Land worked", columns, (c) => measure(c, "Land worked")),
        row("Land held", columns, (c) => measure(c, "Land held")),
        row("Floor area", columns, (c) => measure(c, "Floor area")),
      ],
    });
    // Its travel rides on the wealth reply (wire 1.121).
    const travel = new Map(wealth.settlements.map((w) => [w.settlement, w.travel]));
    groups.push({
      heading: "Travel",
      rows: [
        row("A day's travel", columns, (c) => travelCompareText(travel.get(c.id) ?? [], src.thisYear) || "none counted"),
      ],
    });
  } else {
    missing.push("the wealth measures", "the travel tally");
  }

  const markets = src.markets;
  const firms = src.firms;
  if (markets || firms) {
    const market = new Map((markets ?? []).map((m) => [m.settlement, m]));
    const rows: CompareRow[] = [];
    if (markets) {
      const none = "no market yet";
      rows.push(
        row("Trades by", columns, (c) => {
          const m = market.get(c.id);
          return m ? moneyText(src.goods, m) : none;
        }),
        row("Paid in", columns, (c) => {
          const m = market.get(c.id);
          return m ? paymentsText(src.goods, m) || "nothing paid yet" : "";
        }),
        row("Goods offered", columns, (c) => {
          const m = market.get(c.id);
          return m ? goodsOfferedText(m) : "";
        }),
      );
    } else {
      missing.push("the markets");
    }
    if (firms) {
      rows.push(row("Workshops", columns, (c) => workshopsText(firms, c.id)));
    } else {
      missing.push("the workshops");
    }
    groups.push({ heading: "Economy", rows });
  } else {
    missing.push("the markets", "the workshops");
  }

  const services = src.services;
  if (services) {
    const homes = new Map<number, CoverageHome[]>(columns.map((c) => [c.id, []]));
    for (const h of services.homes) homes.get(h.settlement)?.push(h);
    const of = (c: CompareColumn) => homes.get(c.id) ?? [];
    groups.push({
      heading: "Services",
      rows: [
        row("Water within reach", columns, (c) => waterReachText(of(c), services.limitMin)),
        row("Drew by right", columns, (c) => drewByRightText(of(c), services.days)),
        row("Help at a fire now", columns, (c) => fireHelpNowText(of(c))),
        row("Fires helped", columns, (c) => fireHelpedText(of(c), services.days)),
      ],
    });
  } else {
    missing.push("the services");
  }

  groups.push({
    heading: "Building",
    rows: [row("Style", columns, (c) => at(c).style || "nothing to say yet")],
  });

  return { columns, groups, missing };
}

/** The host's error for each source the comparison reads, as its last read left it (null: read,
 * or still being asked for). */
export interface CompareErrors {
  government: string | null;
  wealth: string | null;
  markets: string | null;
  firms: string | null;
  services: string | null;
}

/** The source each of `Comparison.missing`'s names is read from. */
const MISSING_SOURCE: Record<string, keyof CompareErrors> = {
  "the government": "government",
  "the wealth measures": "wealth",
  "the travel tally": "wealth",
  "the markets": "markets",
  "the workshops": "firms",
  "the services": "services",
};

/** A source's name where it was read and its next read failed. */
const STALE_NAME: Record<keyof CompareErrors, string> = {
  government: "the government",
  wealth: "the wealth measures",
  markets: "the markets",
  firms: "the workshops",
  services: "the services",
};

/** What the comparison says under its table, each "" when there is nothing to say: what it is
 * still asking the host for (`asking`), what was never read because its read failed (`failed`:
 * those rows stay out until a read succeeds), and what was read but not read again
 * (`stale`: its rows show the last read). A read that failed is never told as one on its way. */
export function compareNotes(
  c: Pick<Comparison, "missing">,
  errors: CompareErrors,
): { asking: string; failed: string; stale: string } {
  const asking: string[] = [];
  const failed = new Map<keyof CompareErrors, string[]>();
  for (const name of c.missing) {
    const source = MISSING_SOURCE[name];
    const error = source ? errors[source] : null;
    if (source && error) failed.set(source, [...(failed.get(source) ?? []), name]);
    else asking.push(name);
  }
  const stale = (Object.keys(STALE_NAME) as (keyof CompareErrors)[])
    .filter((s) => errors[s] && !c.missing.some((m) => MISSING_SOURCE[m] === s))
    .map((s) => `${STALE_NAME[s]}: ${errors[s]}`);
  const sentence = (names: string[]) => {
    const list = names.length > 1 ? `${names.slice(0, -1).join(", ")} and ${names.at(-1)}` : names[0]!;
    return `${list.charAt(0).toUpperCase()}${list.slice(1)}`;
  };
  return {
    asking: asking.length > 0 ? `Asking the host for ${asking.join(", ")}; their rows follow.` : "",
    failed: [...failed.entries()]
      .map(([s, names]) => `${sentence(names)} could not be read: ${errors[s]}.`)
      .join(" "),
    stale: stale.length > 0 ? `Not up to date: ${stale.join("; ")}.` : "",
  };
}
