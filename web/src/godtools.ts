// The observer's flood and storm (wire 1.69, ADR-0022 §14): which reach a click on the map means,
// and what the preview says before the observer acts. The preview states only what is certain,
// the reach and its flow, the wind chosen and today's, and never forecasts what will be lost.

import type { DayWeather, Reach } from "./net/messages.js";
import { fuelText } from "./weather.js";

/** How long the kernel lets a river rise last, days (`Sim::raise_river`). */
export const RIVER_DAYS = { min: 1, max: 365 };

/** The eight points a wind blows from, clockwise from north. */
const POINTS = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];

/** "the west": where a wind from `deg` degrees clockwise from north blows from, to eight points. */
export function compassFrom(deg: number): string {
  const d = ((deg % 360) + 360) % 360;
  return `the ${POINTS[Math.round(d / 45) % 8]}`;
}

/** Squared distance from (x, y) to the segment (ax, ay)-(bx, by). */
function segmentDistance2(x: number, y: number, ax: number, ay: number, bx: number, by: number): number {
  const dx = bx - ax;
  const dy = by - ay;
  const len2 = dx * dx + dy * dy;
  const t = len2 > 0 ? Math.min(1, Math.max(0, ((x - ax) * dx + (y - ay) * dy) / len2)) : 0;
  const px = ax + t * dx - x;
  const py = ay + t * dy - y;
  return px * px + py * py;
}

/** The reach whose line passes nearest (x, y), metres, if within `withinM` of it. */
export function nearestReach(reaches: Reach[], x: number, y: number, withinM: number): Reach | null {
  let best: Reach | null = null;
  let bestD2 = withinM * withinM;
  for (const r of reaches) {
    const p = r.points;
    for (let k = 0; k + 1 < p.length; k += 2) {
      const ax = p[k]!;
      const ay = p[k + 1]!;
      const bx = k + 3 < p.length ? p[k + 2]! : ax;
      const by = k + 3 < p.length ? p[k + 3]! : ay;
      const d2 = segmentDistance2(x, y, ax, ay, bx, by);
      if (d2 <= bestD2) {
        bestD2 = d2;
        best = r;
      }
    }
  }
  return best;
}

function m3s(q: number): string {
  return q >= 10 ? `${Math.round(q)} m³/s` : `${q.toFixed(1)} m³/s`;
}

/**
 * The river tool's preview: "Reach 12, about 14 m wide, carries 3.4 m³/s in the mean; the rivers
 * are flowing at 1.3 times their mean today. It will run at 34 m³/s for 3 days; where the water
 * goes is the land's." `flow` is the rivers' flow today against their mean, null when not known.
 */
export function riverPreview(
  reach: Pick<Reach, "id" | "widthM" | "dischargeM3s">,
  dischargeM3s: number,
  days: number,
  flow: number | null,
): string {
  const width = reach.widthM >= 1 ? `, about ${Math.round(reach.widthM)} m wide,` : "";
  const today =
    flow === null || !(flow >= 0)
      ? ""
      : Math.abs(flow - 1) < 0.05
        ? "; the rivers are flowing at their mean today"
        : `; the rivers are flowing at ${flow >= 1.95 ? `${flow.toFixed(1)} times` : `${Math.round(flow * 100)}% of`} their mean today`;
  const span = days === 1 ? "for a day" : `for ${days} days`;
  return (
    `Reach ${reach.id}${width} carries ${m3s(reach.dischargeM3s)} in the mean${today}. ` +
    `It will run at ${m3s(dischargeM3s)} ${span}; where the water goes is the land's.`
  );
}

/**
 * The storm tool's preview: "Today's wind will blow at 45 m/s from the west on every building;
 * the world's own storms are unchanged. Today so far: a gentle breeze from the west-south-west,
 * gusts to 7 m/s." `today` is the day's weather, null when not known.
 */
export function stormPreview(windMs: number, fromDeg: number, today: DayWeather | null): string {
  const now =
    today && today.windWords
      ? ` Today so far: ${today.windWords}.`
      : today && today.windMs > 0
        ? ` Today so far: ${today.windMs.toFixed(0)} m/s from ${compassFrom(today.windFromDeg)}.`
        : "";
  return (
    `Today's wind will blow at ${Math.round(windMs)} m/s from ${compassFrom(fromDeg)} on every building; ` +
    `the world's own storms are unchanged.${now}`
  );
}

/**
 * The Set-alight tool's preview while it is armed (M6b slice BC; ADR-0022 §14): what a click does,
 * and today's wind and fuel dryness, facts of today and not a forecast: "Click a building to set
 * it alight: its covering catches, and whether the fire spreads is the wind's, the dryness's and
 * the gaps'. Today: 3 m/s from the west, gusts to 7 m/s. Thatch and dry fuel: drier than usual
 * (moisture 9% against 14%); the damper the fuel, the more heat a neighbour's covering needs to
 * catch." The building clicked catches whatever the moisture (`People::set_fire`); its neighbours
 * catch by the fire's thresholds, which rise with it. When the kernel says today's fuel is too damp
 * to catch (wire 1.122), the preview says so: the building clicked still catches, but no
 * neighbour's covering can catch from it today. `today` is the day's weather, null when not known.
 */
export function firePreview(today: DayWeather | null): string {
  const head =
    "Click a building to set it alight: its covering catches, and whether the fire spreads is " +
    "the wind's, the dryness's and the gaps'.";
  if (!today) return head;
  const wind =
    today.windMs >= 0.5
      ? ` Today: ${today.windMs.toFixed(0)} m/s from ${compassFrom(today.windFromDeg)}, gusts to ${today.gustMs.toFixed(0)} m/s.`
      : today.windMs > 0
        ? " Today: calm."
        : "";
  const fuel = fuelText(today.fuelMoisture, today.fuelUsual, today.fuelTooDamp, today.fuelExtinction);
  // Too damp to catch is the kernel's verdict (wire 1.122): certain for today, so said.
  const then = today.fuelTooDamp
    ? "the building clicked still catches, but no neighbour's covering can catch from it today."
    : "the damper the fuel, the more heat a neighbour's covering needs to catch.";
  const dry = fuel ? ` ${fuel}; ${then}` : "";
  return `${head}${wind}${dry}`;
}
