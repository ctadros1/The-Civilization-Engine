// What the world has found, uses and lost (wire 1.124; breadth first, slice B04): the Progress
// page lists each technique once with who brought or worked it out, orders them by time or by the
// kind of work, says what stands and describes each settlement; the chronicle is kept to finds and
// lessons; a person, a building and a settlement show the rows of facts they are given; and a
// save of an older release shows its progress too.

import { copyFileSync, mkdirSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test, type Browser, type Page } from "@playwright/test";

import { makeWorld, startHost, tempSaves } from "./host.js";

const shots = process.env.TCE_SHOTS_DIR;
const OLD_SAVE = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "../../kernel/crates/civ-sim/tests/fixtures/schema-219-main-f619d501.tcesave",
);

/** Loads the first save listed, paused, and waits for its progress. */
async function load(page: Page, url: string): Promise<void> {
  page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
  await page.goto(url);
  await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
  await page.getByRole("button", { name: "Load", exact: true }).click();
  await page.locator("#load-body tbody tr").first().getByRole("button", { name: "Load" }).click();
  await page.waitForFunction(() => window.__TCE__.state().progress !== null, undefined, {
    timeout: 120_000,
  });
  if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
    await page.getByRole("button", { name: "Pause" }).click();
  }
}

/** The page's own state agrees with what it draws: each technique once, in the order known. */
async function eachTechniqueOnce(page: Page): Promise<string[]> {
  const known = await page.evaluate(() => window.__TCE__.state().progress!.techniques);
  expect(known.length).toBeGreaterThan(0);
  const ids = known.map((t) => t.id);
  expect(new Set(ids).size).toBe(ids.length);
  const items = page.locator("#progress-body li[data-technique]");
  await expect(items).toHaveCount(ids.length);
  return ids;
}

/** The page at a desktop's and a phone's width, two pixels to a point, for a person to look at. */
async function shoot(browser: Browser, url: string, name: string): Promise<void> {
  if (!shots) return;
  mkdirSync(shots, { recursive: true });
  for (const [size, width, height] of [
    ["desktop", 1400, 860],
    ["phone", 375, 812],
  ] as const) {
    const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2 });
    const page = await context.newPage();
    await page.goto(url);
    await page.waitForFunction(() => window.__TCE__?.state().progress !== null, undefined, {
      timeout: 60_000,
    });
    await expect(page.locator("#progress-body .techniques-found").first()).toBeAttached();
    await page.locator("#progress-panel").evaluate((e) => e.scrollIntoView({ block: "start" }));
    await page.waitForTimeout(500);
    await page.screenshot({ path: `${shots}/${name}-${size}.png` });
    await context.close();
  }
}

test("the progress page tells what is known, by whom and what stands", async ({ page, browser }) => {
  test.setTimeout(600_000);
  const saves = tempSaves();
  makeWorld(
    saves,
    [
      ...["--seed", "3", "--size", "512", "--days", "60", "--name", "Finding Valley"],
      ...["--introduce", "core:technique/drying"],
    ],
    400_000,
  );
  const host = await startHost(saves);
  try {
    await load(page, host.url);
    const panel = page.getByRole("region", { name: "Progress" });
    const ids = await eachTechniqueOnce(page);
    expect(ids).toContain("core:technique/emmer_growing");
    await expect(panel.locator(".since")).toContainText("techniques known");
    // Founders brought emmer growing; the observer taught drying, which is told as that.
    const emmer = panel.locator('li[data-technique="core:technique/emmer_growing"]');
    await expect(emmer).toContainText("brought by founders");
    await expect(emmer).toContainText(/Brought to .+ by .+ in year 1/);
    const drying = panel.locator('li[data-technique="core:technique/drying"]');
    await expect(drying).toContainText("taught by the observer");
    await expect(panel.locator("h4").first()).toHaveText("Year 1");

    // By the kind of work, the same techniques under other headings.
    await panel.getByLabel("Order techniques by").selectOption({ label: "Kind of work" });
    await expect(panel.locator("h4").first()).not.toHaveText("Year 1");
    await eachTechniqueOnce(page);
    await panel.getByLabel("Order techniques by").selectOption({ label: "Time first known" });

    // The settlement is described by its walls, and named: its name opens its page.
    const place = await page.evaluate(() => window.__TCE__.state().progress!.places[0]!);
    expect(place.words).toMatch(/^Walls of wattle and daub \(\d+\)/);
    // And by what its buildings are, each with how many there are.
    expect(place.words).toMatch(/: [a-z ]+ \(\d+\)/);
    await panel.getByRole("button", { name: place.name }).first().click();
    const people = page.locator("#people-body");
    await expect(people.locator('dd[data-fact="stands"]')).toContainText("Walls of wattle and daub");
    await page.keyboard.press("Escape");

    // A person's page tells the hours of trying, and what their household could find now.
    const adult = (await page.evaluate(() => window.__TCE__.briefs()))
      .filter((p) => p.ageYears > 20)
      .sort((a, b) => a.id - b.id)[0]!;
    await page.evaluate((id) => window.__TCE__.select(id), adult.id);
    await expect(people.locator('dd[data-fact="trying.hours"]').first()).toContainText(/\d h/);
    await expect(people.locator(".household-facts")).toContainText("Their household");
    await page.evaluate(() => window.__TCE__.select(null));

    // A building's page tells its walls and its household's rows.
    await page.waitForFunction(() => (window.__TCE__.map().roofs[0]?.id ?? 0) !== 0);
    const building = await page.evaluate(() => window.__TCE__.map().roofs[0]!);
    await page.evaluate((id) => window.__TCE__.openBuilding(id), building.id);
    await expect(people).toContainText("Wattle and daub");
    await expect(people.locator('dd[data-fact="trying.hours"]')).toBeVisible();
    await page.keyboard.press("Escape");

    // The chronicle, kept to finds, lessons and losses.
    await page
      .getByLabel("Show chronicle entries of")
      .selectOption({ label: "Finds, lessons and losses" });
    const chronicle = page.locator("#chronicle");
    await expect(chronicle).toContainText("The observer taught");
    await expect(chronicle).not.toContainText("was born");
    expect(await chronicle.locator("li").count()).toBeGreaterThan(0);

    await shoot(browser, host.url, "progress");
  } finally {
    await host.stop();
  }
});

test("a save of an older release shows its progress", async ({ page, browser }) => {
  const saves = tempSaves();
  mkdirSync(path.join(saves, "small-lived"));
  copyFileSync(OLD_SAVE, path.join(saves, "small-lived", "g0000000001-manual.tcesave"));
  const host = await startHost(saves);
  try {
    await load(page, host.url);
    const panel = page.getByRole("region", { name: "Progress" });
    await eachTechniqueOnce(page);
    await expect(panel).toContainText("brought by founders");
    // Its founders are a month in: their first huts are begun and none is finished.
    await expect(panel).toContainText("No finished building stands");
    // It was made before there was a pace of finding: it goes at 1, and the observer may change it.
    const pace = panel.getByLabel("Pace of finding");
    expect(await page.evaluate(() => window.__TCE__.state().world?.findingPace)).toBe(1000);
    await pace.selectOption("10000");
    await expect(page.locator("#chronicle")).toContainText("10 times");
    await page.waitForFunction(() => window.__TCE__.state().world?.findingPace === 10_000);
    await expect(panel.locator('dd[data-fact="finding.pace"]')).toContainText("10");
    await shoot(browser, host.url, "progress-old-save");
    // It fits a phone's width.
    await page.setViewportSize({ width: 375, height: 812 });
    const width = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(width).toBeLessThanOrEqual(375);
  } finally {
    await host.stop();
  }
});
