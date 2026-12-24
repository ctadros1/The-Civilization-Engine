// Deposits in the ground (M3b slice Q; ADR-0010 §1): where they lie on the map, how they look,
// and what the readout says of them. The kernel decides everything; this only shows it.

import type { DepositInfo, GoodInfo } from "./net/messages.js";

/** The deposit under a point, metres: the one whose centre is nearest, within its radius. */
export function depositAt(deposits: DepositInfo[], xM: number, yM: number): DepositInfo | null {
  let best: DepositInfo | null = null;
  let bestD = Infinity;
  for (const d of deposits) {
    const dist = Math.hypot(d.x - xM, d.y - yM);
    if (dist <= d.radiusM && dist < bestD) {
      best = d;
      bestD = dist;
    }
  }
  return best;
}

/** A colour for a good, the same each time for the same good id. */
export function goodColour(id: string): number {
  let h = 2166136261;
  for (let i = 0; i < id.length; i++) h = Math.imul(h ^ id.charCodeAt(i), 16777619) >>> 0;
  // Earthy hues: ochres, greys, browns and slates, never the water's blue.
  const palette = [0xb5804a, 0x8f8a80, 0x6b5a46, 0x5f6a72, 0xa86f3c, 0x7d7462];
  return palette[h % palette.length]!;
}

/** How a deposit is drawn: its colour, how solid, and whether it is outlined only. Known ones are
 * solid; ones no settlement has found are faint, as only the observer sees them. */
export function depositLook(d: DepositInfo, goods: GoodInfo[]): { colour: number; alpha: number; outline: boolean } {
  const colour = goodColour(goods[d.good]?.id ?? String(d.good));
  return d.knownBy.length > 0 ? { colour, alpha: 0.55, outline: false } : { colour, alpha: 0.18, outline: true };
}

/** A mass in words: "850 kg", "1.2 t", "3,400 t". */
function mass(kg: number): string {
  if (kg < 1000) return `${Math.round(kg)} kg`;
  const t = kg / 1000;
  return t < 10 ? `${t.toFixed(1)} t` : `${Math.round(t).toLocaleString("en")} t`;
}

/** Kilograms in words, whole and grouped: "4,200 kg". */
function kilograms(kg: number): string {
  return `${Math.round(kg).toLocaleString("en")} kg`;
}

/** How much of what is left in a deposit is its good, in words: ", 4.5 % of it fit for use". What
 * is left is weighed as it lies, and a poor bed is mostly rock (B28). Empty when none is left. */
export function fitWords(d: Pick<DepositInfo, "leftKg" | "quality">): string {
  if (!(d.leftKg > 0)) return "";
  const percent = d.quality * 100;
  return `, ${percent < 10 ? percent.toFixed(1) : Math.round(percent)} % of it fit for use`;
}

/** What the observer removed from a deposit, in words (wire 1.117): "4,200 kg removed by the
 * observer"; empty when nothing was removed. */
export function removedWords(d: Pick<DepositInfo, "removedKg">): string {
  return d.removedKg > 0 ? `${kilograms(d.removedKg)} removed by the observer` : "";
}

/** The readout's words for a deposit: "clay, 16 m across, showing at the surface; 975 t left,
 * 60 % of it fit for use; found by Ash of Alderford in year 1", and since wire 1.117 "; 4,200 kg removed by the observer"
 * after what is left when the observer took it out of the ground. */
export function depositWords(d: DepositInfo, goods: GoodInfo[]): string {
  const what = (goods[d.good]?.name ?? "a deposit").toLowerCase();
  const across = `${Math.round(d.radiusM * 2)} m across`;
  const where = d.exposed ? "showing at the surface" : `under ${d.coverM.toFixed(1)} m of ground`;
  const known = d.finds.length > 0 ? d.finds.join("; ") : "not yet found";
  const removed = removedWords(d);
  return `${what}, ${across}, ${where}; ${mass(d.leftKg)} left${fitWords(d)}${removed ? `; ${removed}` : ""}; ${known}`;
}

/** Names joined in words: "Ash", "Ash and Bo", "Ash, Bo and Cy". */
function joined(names: string[]): string {
  if (names.length <= 1) return names[0] ?? "";
  return `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;
}

/**
 * The removal tool's preview (wire 1.117, ADR-0010 §1 amended 2026-12-03), saying only what is
 * certain: the good, the kilograms left and how much of them is fit for use, the settlements that
 * know it, and a pit open on it. "Clay, showing at the surface: 4,200 kg left, 60 % of it fit for
 * use, known to Heronbank, with a pit open on it. All that is left will be taken out of the
 * ground; the body stays, with nothing left in it to dig." `names` gives a settlement's name by id
 * ("" when not known); `pit` whether a pit is dug on it.
 */
export function removalPreview(
  d: DepositInfo,
  goods: GoodInfo[],
  names: (settlement: number) => string,
  pit: boolean,
): string {
  const what = goods[d.good]?.name ?? "A deposit";
  const where = d.exposed ? "showing at the surface" : `under ${d.coverM.toFixed(1)} m of ground`;
  const known = d.knownBy.map(names).filter((n) => n !== "");
  const knownWords =
    d.knownBy.length === 0
      ? ", known to no settlement"
      : known.length === d.knownBy.length
        ? `, known to ${joined(known)}`
        : `, known to ${d.knownBy.length === 1 ? "one settlement" : `${d.knownBy.length} settlements`}`;
  const pitWords = pit ? ", with a pit open on it" : "";
  return (
    `${what}, ${where}: ${kilograms(d.leftKg)} left${fitWords(d)}${knownWords}${pitWords}. ` +
    "All that is left will be taken out of the ground; the body stays, with nothing left in it to dig."
  );
}

/** The goods a deposit can be of, for the observer's tool: the materials, by name. */
export function materialGoods(goods: GoodInfo[]): GoodInfo[] {
  return goods.filter((g) => g.purpose === "material").sort((a, b) => a.name.localeCompare(b.name));
}
