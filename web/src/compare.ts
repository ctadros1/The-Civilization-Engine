// Settlements side by side (plan §2's "Comparison" pillar; §8 33, ninth): one column a
// settlement, joining what the observer already reads: the snapshot's settlements, each polity,
// the wealth measures, the markets and the workshops. Pure functions; the kernel measures and
// words everything, and this only lines the pieces up. Nothing here is a new figure.

import { formatDays, formatPercent, formatSimMinute } from "./format.js";
import { labelText, membersText } from "./government.js";
import { paymentsText } from "./market.js";
import type {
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
}

/** The polity seated at `settlement`: the one still deciding, else the latest to end. */
export function polityAt(government: GovernmentInfo, settlement: number): PolityLine | null {
  const seated = government.polities.filter((p) => p.settlement === settlement);
  return seated.find((p) => !p.ended) ?? seated[seated.length - 1] ?? null;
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
  } else {
    missing.push("the wealth measures");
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

  groups.push({
    heading: "Building",
    rows: [row("Style", columns, (c) => at(c).style || "nothing to say yet")],
  });

  return { columns, groups, missing };
}
