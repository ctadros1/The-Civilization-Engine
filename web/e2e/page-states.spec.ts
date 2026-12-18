// The pages added on 2026-12-04 and 05 in their empty, loading and error states (plan §1 rule 2;
// §8 37, twenty-first): a settlement's page and its timeline, the comparison's Services and Travel,
// a person's history and a building's page. A gate on the page's socket (`query-gate.ts`) holds
// the host's answers to some queries, or answers them with an error, so each state is reached as a
// slow or failing host would reach it; nothing the kernel says is changed.

import { expect, test, type Page } from "@playwright/test";

import { makeWorld, startHost, tempSaves } from "./host.js";
import { GATE_ERROR, QueryGate, W } from "./query-gate.js";

const shots = process.env.TCE_SHOTS_DIR;
const { GetWealth, GetCoverage, GetChronicle, GetBuildings } = W.QueryBody;

/** Loads the first save listed and pauses it once its map is drawn. */
async function loadFirst(page: Page, url: string, ready: () => boolean): Promise<void> {
  await page.goto(url);
  await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
  await page.getByRole("button", { name: "Load", exact: true }).click();
  await page.locator("#load-body tbody tr").first().getByRole("button", { name: "Load" }).click();
  await page.waitForFunction(ready, undefined, { timeout: 120_000 });
}

async function pause(page: Page): Promise<void> {
  if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
    await page.getByRole("button", { name: "Pause" }).click();
  }
  await page.waitForFunction(() => window.__TCE__.state().clock?.paused === true);
}

test("a settlement's page, the comparison and a person's history tell a read on its way, one that failed, and none yet", async ({
  page,
}) => {
  test.setTimeout(400_000);
  const saves = tempSaves();
  // Two settlements on the day they were founded: no year has ended, and no midnight has passed.
  makeWorld(saves, ["--seed", "3", "--size", "512", "--days", "0", "--neighbour", "30", "--name", "Unread Valley"]);
  const host = await startHost(saves);
  const gate = await QueryGate.on(page);
  gate.set("hold", GetWealth, GetCoverage, GetChronicle);
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await loadFirst(
      page,
      host.url,
      () => window.__TCE__.map().state === "ready" && window.__TCE__.state().settlements.length === 2,
    );
    await pause(page);
    await expect.poll(() => gate.holding(GetWealth)).toBeGreaterThan(0);
    await expect.poll(() => gate.holding(GetChronicle)).toBeGreaterThan(0);
    const panel = page.locator("#people-body");
    const compare = page.locator("#compare-body");
    const settlement = (await page.evaluate(() => window.__TCE__.state().settlements[0]!.name)) as string;

    // On its way: its people a year and its travel, and the comparison's rows that wait on them.
    await panel.getByRole("button", { name: settlement, exact: true }).click();
    await expect(panel.locator(".settlement-head h3")).toHaveText(settlement);
    await expect(panel.locator("p.empty", { hasText: "Asking the host…" })).toHaveCount(2);
    await page.locator("#compare-toggle").click();
    await expect(compare.locator("p.empty")).toHaveText(
      "Asking the host for the wealth measures, the travel tally, the services; their rows follow.",
    );
    await expect(compare.locator("p.form-error")).toHaveCount(0);
    if (shots) await page.locator(".people-panel").screenshot({ path: `${shots}/page-states-asking.png` });

    // Failed before anything came: said so, and not told as on its way.
    gate.set("fail", GetWealth, GetCoverage);
    gate.release("fail", GetWealth, GetCoverage);
    await expect(panel.locator("p.form-error")).toHaveText([
      `Its years could not be read: ${GATE_ERROR}`,
      `Its travel could not be read: ${GATE_ERROR}`,
    ]);
    await expect(panel.locator("p.empty", { hasText: "Asking the host…" })).toHaveCount(0);
    await expect(compare.locator("p.form-error")).toHaveText(
      `The wealth measures and the travel tally could not be read: ${GATE_ERROR}. The services could not be read: ${GATE_ERROR}.`,
    );
    await expect(compare).not.toContainText("Asking the host for");
    if (shots) await page.locator(".people-panel").screenshot({ path: `${shots}/page-states-failed.png` });

    // A person's history while the chronicle is on its way, then once its read failed; the
    // chronicle panel says the same, and neither calls the chronicle empty.
    await panel.getByRole("button", { name: "Close the settlement's page" }).click();
    const someone = await page.evaluate(() => window.__TCE__.briefs()[0]?.id ?? null);
    if (someone === null) throw new Error("nobody lives here");
    await page.evaluate((id) => window.__TCE__.select(id), someone);
    const history = panel.locator(".history");
    await expect(history.locator("h4")).toHaveText("In the chronicle");
    await expect(history.locator("p.empty")).toHaveText("Asking the host…");
    await expect(page.locator("#chronicle-empty")).toHaveText("Asking the host…");
    gate.set("fail", GetChronicle);
    gate.release("fail", GetChronicle);
    await expect(history.locator("p.form-error")).toHaveText(`The chronicle could not be read: ${GATE_ERROR}`);
    await expect(page.locator("#chronicle-empty")).toHaveText(`The chronicle could not be read: ${GATE_ERROR}`);
    await expect(history).not.toContainText("Nothing has been recorded yet.");

    // Read: none of its years has ended and no day of travel is counted, which the page says; the
    // comparison has its Services and Travel rows, and the history what the chronicle holds.
    gate.set("pass", GetWealth, GetCoverage, GetChronicle);
    await page.reload();
    await page.waitForFunction(
      () => window.__TCE__?.state().connection === "open" && window.__TCE__.state().settlements.length === 2,
    );
    await expect.poll(() => page.evaluate(() => window.__TCE__.state().wealth !== null)).toBe(true);
    expect(await page.evaluate(() => window.__TCE__.state().clock?.paused)).toBe(true);
    await panel.getByRole("button", { name: settlement, exact: true }).click();
    await expect(panel.locator(".settlement-head h3")).toHaveText(settlement);
    await expect(panel.locator("p.aside").first()).toHaveText(
      "Its people are counted at each year's end; none has ended here yet.",
    );
    await expect(panel.locator("p.aside").nth(1)).toHaveText(
      "No day of its people's travel is counted yet this year or last; each day is counted at midnight.",
    );
    await expect(panel.locator("p.form-error")).toHaveCount(0);
    await expect(panel.locator("p.empty")).toHaveCount(0);
    if (!(await compare.isVisible())) await page.locator("#compare-toggle").click();
    const row = (label: string) => compare.locator("tr", { has: page.locator(`th:text-is("${label}")`) });
    await expect(row("A day's travel").locator("td")).toHaveText(["none counted", "none counted"]);
    await expect(row("Water within reach").locator("td")).toHaveText([/^(of \d+ homes?: |no homes)/, /^(of \d+ homes?: |no homes)/]);
    await expect(compare.locator("p.empty")).toHaveCount(0);
    await expect(compare.locator("p.form-error")).toHaveCount(0);
    await expect(compare.locator("p.note")).toHaveCount(0);
    if (shots) await page.locator(".people-panel").screenshot({ path: `${shots}/page-states-none-yet.png` });
    await page.evaluate((id) => window.__TCE__.select(id), someone);
    await expect(history.locator("h4")).toHaveText("In the chronicle");
    await expect(history.locator("p.form-error")).toHaveCount(0);
    await expect(history).not.toContainText("Asking the host…");
    await expect(page.locator("#chronicle-empty")).toBeHidden();
  } finally {
    await host.stop();
  }
});

test("a building's page tells a read that failed, and a building no longer listed", async ({ page }) => {
  test.setTimeout(300_000);
  const saves = tempSaves();
  makeWorld(saves, ["--seed", "3", "--size", "512", "--days", "60", "--name", "Building Valley"]);
  const host = await startHost(saves);
  const gate = await QueryGate.on(page);
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    // The world runs: its buildings are read again as work and upkeep on them move on.
    await loadFirst(
      page,
      host.url,
      () => window.__TCE__.map().state === "ready" && window.__TCE__.map().roofed > 0,
    );
    await page.locator("#speeds").getByRole("radio", { name: "60×" }).click();
    const roof = await page.evaluate(() => window.__TCE__.map().roofs[0]!.id);
    await page.evaluate((id) => window.__TCE__.openBuilding(id), roof);
    const panel = page.locator("#people-body");
    const title = (await panel.locator(".building-head h3").textContent()) ?? "";
    expect(title).not.toBe("Building");
    expect(title).not.toBe("");

    // A building the buildings last read do not list is no longer on the map.
    await page.evaluate(() => window.__TCE__.openBuilding(0xfffffff));
    await expect(panel.locator(".building-head h3")).toHaveText("Building");
    await expect(panel.locator("p.empty")).toHaveText("This building is no longer on the map.");
    await expect(panel.locator("p.form-error")).toHaveCount(0);

    // Once a read of them fails, that is what the page says instead.
    let asked = gate.asked(GetBuildings);
    gate.set("fail", GetBuildings);
    await expect.poll(() => gate.asked(GetBuildings), { timeout: 120_000 }).toBeGreaterThan(asked);
    await expect(panel.locator("p.form-error")).toHaveText(`The buildings could not be read: ${GATE_ERROR}`);
    await expect(panel.locator("p.empty")).toHaveCount(0);

    // A listed building's page whose read again failed: shown as last read, and said so.
    await page.evaluate((id) => window.__TCE__.openBuilding(id), roof);
    await expect(panel.locator(".building-head h3")).toHaveText(title);
    asked = gate.asked(GetBuildings);
    await expect.poll(() => gate.asked(GetBuildings), { timeout: 120_000 }).toBeGreaterThan(asked);
    await expect(panel.locator("p.form-error")).toHaveText(`Not read again: ${GATE_ERROR}. Shown as last read.`);
    await expect(panel.locator(".building-head h3")).not.toHaveText("Building");
    await expect(panel.locator(".building-facts dt").first()).toHaveText("Status");
    if (shots) await page.locator(".people-panel").screenshot({ path: `${shots}/page-states-building-failed.png` });

    // Read again: nothing to say of its read.
    gate.set("pass", GetBuildings);
    await expect(panel.locator("p.form-error")).toHaveCount(0, { timeout: 120_000 });
    await expect(panel.locator(".building-head h3")).not.toHaveText("Building");
  } finally {
    await host.stop();
  }
});
