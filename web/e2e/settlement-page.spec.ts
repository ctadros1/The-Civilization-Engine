// A settlement's page (plan §2, "History: every entity has a timeline"; §8 34, fourth item): a
// settlement's name opens its page in the side panel and still centres the map on it; the page
// gives the kernel's words for it, its people a year (wire 1.118) as a chart and a table, its
// travel (wire 1.121) by group and purpose, and its wealth's Ginis at each year's end. Escape and
// the close button give back what was shown before.

import { expect, test, type Page } from "@playwright/test";

import { makeWorld, startHost, tempSaves } from "./host.js";

const shots = process.env.TCE_SHOTS_DIR;

/** Waits until the camera stops moving, and gives where it came to rest. */
async function settle(page: Page): Promise<{ x: number; y: number; scale: number }> {
  const camera = () => page.evaluate(() => window.__TCE__.map().camera);
  let last = await camera();
  for (let i = 0; i < 50; i++) {
    await page.waitForTimeout(200);
    const now = await camera();
    if (now.x === last.x && now.y === last.y && now.scale === last.scale) return now;
    last = now;
  }
  return last;
}

test("a settlement's name opens its page with its people a year", async ({ page }) => {
  // Two years lived for the world, then the page.
  test.setTimeout(600_000);
  const saves = tempSaves();
  // 1 March of year 1 to past 1 January of year 3: two years ended, two camps.
  makeWorld(
    saves,
    ["--seed", "3", "--size", "512", "--days", "680", "--neighbour", "30", "--name", "Two Winters"],
    600_000,
  );
  const host = await startHost(saves);
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await page.getByRole("button", { name: "Load", exact: true }).click();
    await page.locator("#load-body tbody tr").first().getByRole("button", { name: "Load" }).click();
    await page.waitForFunction(
      () => {
        const s = window.__TCE__.state();
        return (
          window.__TCE__.map().state === "ready" &&
          s.settlements.length === 2 &&
          (s.wealth?.settlements.length ?? 0) === 2 &&
          (s.wealth?.settlements ?? []).every((x) => x.peopleYears.length === 2)
        );
      },
      undefined,
      { timeout: 120_000 },
    );
    if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
      await page.getByRole("button", { name: "Pause" }).click();
    }
    const state = await page.evaluate(() => window.__TCE__.state());
    console.log(`people a year: ${JSON.stringify(state.wealth!.settlements.map((s) => s.peopleYears))}`);
    // Each year's people at its start, less those who died and went and more those born and come,
    // are its people at its end, and the next year's start.
    for (const w of state.wealth!.settlements) {
      for (const [k, y] of w.peopleYears.entries()) {
        expect(y.start + y.born - y.died + y.came - y.went).toBe(y.end);
        const next = w.peopleYears[k + 1];
        if (next) expect(next.start).toBe(y.end);
      }
      expect(w.peopleYears.map((y) => y.year)).toEqual([1, 2]);
    }

    // The list of settlements: each name opens its page, and the map goes there.
    const panel = page.locator("#people-body");
    // The one with the more years of wealth recorded first (a settlement abandoned before a year's
    // end has no measures for it), then the more people.
    const recorded = (id: number) => state.wealth!.settlements.find((w) => w.id === id)?.history.length ?? 0;
    const [first, second] = [...state.settlements].sort(
      (a, b) => recorded(b.id) - recorded(a.id) || b.population - a.population,
    );
    if (!first || !second) throw new Error("two settlements");
    expect(recorded(first.id)).toBe(2);
    await panel.getByRole("button", { name: first.name, exact: true }).click();
    await expect(panel.locator(".settlement-head h3")).toHaveText(first.name);
    await page.waitForFunction((id) => window.__TCE__.state().settlementPage === id, first.id);
    const atFirst = await settle(page);
    await expect(panel.locator(".settlement-founded")).toContainText("one of the groups the world began with");
    // Its people now, or when its last resident died or left.
    await expect(panel.locator(".settlement-now")).toContainText(
      first.abandoned ? "Abandoned" : `${first.population} people`,
    );

    // Its people a year: a line from its first year's start to its last year's end, and a table,
    // newest first, whose numbers are the kernel's.
    const years = state.wealth!.settlements.find((w) => w.id === first.id)!.peopleYears;
    const chart = panel.locator("svg.people-chart");
    await expect(chart).toBeVisible();
    await expect(chart).toHaveAttribute("aria-label", /People at each year's start from year 1 to year 2/);
    const points = (await chart.locator("polyline").getAttribute("points")) ?? "";
    expect(points.split(" ")).toHaveLength(3);
    const rows = panel.locator("table.people-years tbody tr");
    await expect(rows).toHaveCount(2);
    await expect(rows.nth(0).locator("td").first()).toHaveText("2");
    await expect(rows.nth(1).locator("td").first()).toHaveText("1 (from its founding)");
    const dash = (n: number) => (n === 0 ? "–" : String(n));
    const y1 = years[0]!;
    await expect(rows.nth(1).locator("td")).toHaveText([
      "1 (from its founding)",
      String(y1.start),
      dash(y1.born),
      dash(y1.died),
      dash(y1.came),
      dash(y1.went),
      String(y1.end),
    ]);
    await expect(panel.locator(".people-summary")).toContainText(`${years[0]!.start} people became ${years[1]!.end}`);
    // Its travel (wire 1.121): the year before and this year so far, newest first, each with its
    // minutes a day by group and by purpose, the kernel's tally's.
    const travel = state.wealth!.settlements.find((w) => w.id === first.id)!.travel;
    console.log(`travel: ${JSON.stringify(travel)}`);
    expect(travel.map((y) => y.year)).toEqual([2, 3]);
    await expect(panel.getByRole("heading", { name: "Travel", exact: true })).toBeVisible();
    const sections = panel.locator("section.travel-year");
    await expect(sections).toHaveCount(2);
    const latest = travel[1]!;
    const minutes = (m: number) => (m < 10 ? m.toFixed(1) : Math.round(m).toLocaleString("en-US"));
    await expect(sections.nth(0).locator(".travel-summary")).toHaveText(
      `Year 3 so far: ${minutes(latest.minutesADay)} min a day on average, over ${latest.days.toLocaleString("en-US")} days its people lived there.`,
    );
    await expect(sections.nth(1).locator(".travel-summary")).toHaveText(/^Year 2: /);
    expect(latest.days).toBeGreaterThan(0);
    expect(latest.groups.reduce((n, g) => n + g.days, 0)).toBe(latest.days);
    const groupRows = sections.nth(0).locator("table.travel-groups tbody tr");
    await expect(groupRows).toHaveCount(latest.groups.length);
    await expect(groupRows.first().locator("td").first()).toHaveText(latest.groups[0]!.name);
    const year2 = travel[0]!;
    expect(year2.purposes.length).toBeGreaterThan(0);
    const purposeRows = sections.nth(1).locator("table.travel-purposes tbody tr");
    await expect(purposeRows.first().locator("td")).toHaveText([
      year2.purposes[0]!.name,
      year2.purposes[0]!.trips.toLocaleString("en-US"),
      `${minutes(year2.purposes[0]!.minutesADay)} min`,
    ]);
    await expect(sections.nth(1).locator(".travel-modes")).toContainText("Trips on foot");

    // Its wealth's Ginis at each year's end, as the wealth panel draws them.
    await expect(panel.getByRole("heading", { name: "Wealth at each year's end" })).toBeVisible();
    await expect(panel.locator("svg.gini-chart:not(.people-chart) polyline")).toHaveCount(3);
    if (shots) await page.locator(".people-panel").screenshot({ path: `${shots}/settlement-page.png` });

    // Escape gives back the list; the other settlement's name opens its page and moves the map.
    await page.keyboard.press("Escape");
    await expect(panel.locator(".settlement-head")).toHaveCount(0);
    await expect(panel).toContainText(`${first.population} people`);
    expect(await page.evaluate(() => window.__TCE__.state().settlementPage)).toBeNull();
    await panel.getByRole("button", { name: second.name, exact: true }).click();
    await expect(panel.locator(".settlement-head h3")).toHaveText(second.name);
    const atSecond = await settle(page);
    expect([atSecond.x, atSecond.y]).not.toEqual([atFirst.x, atFirst.y]);
    // Its "Locate" link keeps it centred.
    await panel.getByRole("button", { name: "Locate", exact: true }).click();
    const located = await settle(page);
    expect(Math.hypot(located.x - atSecond.x, located.y - atSecond.y)).toBeLessThan(2);

    // From someone's inspector: where they live opens that settlement's page; the close button
    // gives the inspector back.
    const someone = await page.evaluate(() => window.__TCE__.briefs()[0]?.id ?? null);
    if (someone === null) throw new Error("nobody lives here");
    await page.evaluate((id) => window.__TCE__.select(id), someone);
    await expect(panel.getByRole("button", { name: "Close the inspector" })).toBeVisible();
    await page.waitForFunction(() => window.__TCE__.state().selected?.settlement != null);
    const home = await page.evaluate(() => window.__TCE__.state().selected?.settlement ?? 0);
    const homeName = state.settlements.find((s) => s.id === home)?.name ?? "";
    await panel.locator(".person-sub").getByRole("button", { name: homeName, exact: true }).click();
    await expect(panel.locator(".settlement-head h3")).toHaveText(homeName);
    await panel.getByRole("button", { name: "Close the settlement's page" }).click();
    await expect(panel.getByRole("button", { name: "Close the inspector" })).toBeVisible();
    await expect(panel.locator(".settlement-head")).toHaveCount(0);
  } finally {
    await host.stop();
  }
});
