// Starting technology and culture priors in the observer (wire 1.123; the owner's decisions of
// 2026-12-10, item 10; briefs start-technology.md and culture-priors.md): the Create dialog offers
// the kernel's starts and a culture per founding group, none chosen by default; the world panel
// says what founders brought; a settlement founded by a group created under a culture says so;
// and a start or culture the kernel lacks is refused with its reason, never made as a world
// without it.

import { expect, test, type Page } from "@playwright/test";

import { startHost, tempSaves } from "./host.js";

const shots = process.env.TCE_SHOTS_DIR;
const START = "core:start/kilns_and_copper";
const CULTURE = "core:culture/households_first";

async function openDialog(page: Page): Promise<void> {
  await page.getByRole("button", { name: "New world" }).click();
  await expect(page.locator("#new-world-dialog")).toBeVisible();
}

async function created(page: Page, name: string): Promise<void> {
  await page.waitForFunction(
    (name) => window.__TCE__.state().world?.name === name && !window.__TCE__.state().task,
    name,
    { timeout: 180_000 },
  );
}

test("the default dialog creates a world as before: no start, no culture", async ({ page }) => {
  const host = await startHost(tempSaves());
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await openDialog(page);
    // None is chosen first, with the kernel's starts and cultures offered after it.
    const start = page.getByLabel("Known techniques");
    await expect(start).toHaveValue("");
    await expect(start.locator("option")).toHaveText([
      "None (the people profile's alone)",
      "Kilns and copper",
      "Emmer and lentils",
      "Mill town",
    ]);
    // Labelled scenarios stand apart from the rest (wire 1.128) and are never chosen first.
    await expect(start.locator("optgroup")).toHaveCount(1);
    await expect(start.locator('optgroup[label="Scenarios"] option')).toHaveText(["Mill town"]);
    await expect(page.locator("#nw-start-mark")).toBeHidden();
    await expect(page.locator("#nw-start-description")).toContainText("what the people profile gives");
    await expect(page.locator("#nw-start-adds li")).toHaveCount(0);
    // One culture select, for the first band, none chosen.
    const cultures = page.locator("#nw-cultures select");
    await expect(cultures).toHaveCount(1);
    await expect(page.getByLabel("Culture of the first band")).toHaveValue("");
    await expect(page.locator("#nw-culture-0-hint")).toHaveText(
      "Its founders are drawn as the content's people are.",
    );
    // The pace of finding (wire 1.125): the content's own, with the years it may take.
    const pace = page.locator("#new-world-dialog").getByLabel("Pace of finding");
    await expect(pace).toHaveValue("1000");
    await expect(pace.locator("option")).toHaveCount(3);
    const years = page.locator("#nw-pace-description");
    await expect(years).toContainText(/150 people about [\d,]+ years; 1,000 people about/);
    const atOne = await years.textContent();
    await pace.selectOption("100000");
    expect(await years.textContent()).not.toBe(atOne);
    await page.getByLabel("Name").fill("Plain Valley");
    await page.getByLabel("Size").selectOption("256");
    await page.getByLabel("Seed").fill("5");
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await created(page, "Plain Valley");
    const state = await page.evaluate(() => window.__TCE__.state());
    expect([state.world?.startId, state.world?.startName]).toEqual(["", ""]);
    // Nothing was in place, so its world carries no mark.
    expect(state.world?.scenarioMark).toBe("");
    await expect(page.locator("#world-scenario")).toBeHidden();
    expect(state.world?.findingPace).toBe(100_000);
    expect(state.settlements.length).toBeGreaterThan(0);
    for (const s of state.settlements) expect([s.foundingCulture, s.foundingCultureName]).toEqual(["", ""]);
    const world = page.locator("#world-body");
    await expect(world.locator("dt").filter({ hasText: "Founders brought" })).toBeVisible();
    await expect(world.locator("dd").filter({ hasText: "the people profile's techniques alone" })).toBeVisible();
    // The settlement's page says nothing of a culture.
    const settlement = state.settlements[0]!;
    const panel = page.locator("#people-body");
    await panel.getByRole("button", { name: settlement.name, exact: true }).click();
    await expect(panel.locator(".settlement-head h3")).toHaveText(settlement.name);
    await expect(panel.locator(".settlement-founded")).toBeVisible();
    await expect(panel.locator(".settlement-founded-by")).toHaveCount(0);
  } finally {
    await host.stop();
  }
});

test("a world created with a start and a culture for its second group shows both", async ({ page }) => {
  test.setTimeout(400_000);
  const host = await startHost(tempSaves());
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await openDialog(page);
    // A culture select appears for each group typed, each keeping its choice.
    await page.getByLabel("Neighbouring groups").fill("30");
    await expect(page.locator("#nw-cultures select")).toHaveCount(2);
    const second = page.getByLabel("Culture of group 2");
    await second.selectOption({ label: "Households first" });
    await expect(page.locator("#nw-culture-1-hint")).toContainText("dearer");
    await expect(page.locator("#nw-culture-1-hint")).toContainText("let go once they are");
    await page.getByLabel("Neighbouring groups").fill("30, 30");
    await expect(page.locator("#nw-cultures select")).toHaveCount(3);
    await expect(second).toHaveValue(CULTURE);
    await page.getByLabel("Neighbouring groups").fill("30");
    await expect(page.locator("#nw-cultures select")).toHaveCount(2);
    await expect(page.getByLabel("Culture of group 2")).toHaveValue(CULTURE);
    await expect(page.getByLabel("Culture of the first band")).toHaveValue("");
    // The start, with what it adds in the kernel's words.
    await page.getByLabel("Known techniques").selectOption({ label: "Kilns and copper" });
    await expect(page.locator("#nw-start-description")).toContainText("They bring no ore, metal, kiln or building.");
    await expect(page.locator("#nw-start-adds li")).toHaveCount(5);
    await expect(page.locator("#nw-start-adds")).toContainText("One founder in ten also knows smelting copper");
    if (shots) {
      await page.locator("#nw-cultures").scrollIntoViewIfNeeded();
      await page.locator("#new-world-dialog").screenshot({ path: `${shots}/founding-dialog.png` });
    }
    await page.getByLabel("Name").fill("Copper Valley");
    await page.getByLabel("Size").selectOption("512");
    await page.getByLabel("Seed").fill("3");
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await created(page, "Copper Valley");

    // The kernel's truth: the world's start, and the second settlement's culture.
    await page.waitForFunction(() => window.__TCE__.state().settlements.length === 2);
    const state = await page.evaluate(() => window.__TCE__.state());
    expect([state.world?.startId, state.world?.startName]).toEqual([START, "Kilns and copper"]);
    const under = state.settlements.filter((s) => s.foundingCulture === CULTURE);
    const plain = state.settlements.filter((s) => s.foundingCulture === "");
    expect(under).toHaveLength(1);
    expect(plain).toHaveLength(1);
    expect(under[0]!.foundingCultureName).toBe("Households first");

    // The world panel's "Founders brought" row.
    const world = page.locator("#world-body");
    await expect(world.locator("dd").filter({ hasText: "Kilns and copper: also" })).toContainText(
      "smelting copper",
    );
    // The settlement pages: "Founded by" on the one, nothing on the other.
    const panel = page.locator("#people-body");
    await panel.getByRole("button", { name: under[0]!.name, exact: true }).click();
    await expect(panel.locator(".settlement-head h3")).toHaveText(under[0]!.name);
    await expect(panel.locator(".settlement-founded-by")).toContainText("“Households first”");
    if (shots) await panel.screenshot({ path: `${shots}/founding-settlement.png` });
    await page.keyboard.press("Escape");
    await panel.getByRole("button", { name: plain[0]!.name, exact: true }).click();
    await expect(panel.locator(".settlement-head h3")).toHaveText(plain[0]!.name);
    await expect(panel.locator(".settlement-founded-by")).toHaveCount(0);
  } finally {
    await host.stop();
  }
});

test("a labelled scenario fills in its bands and its world says what it is wherever it is shown", async ({
  page,
}) => {
  test.setTimeout(400_000);
  const mark =
    "This world was started with machines and buildings already in place. " +
    "What it shows is not evidence that a world would reach them.";
  const host = await startHost(tempSaves());
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await openDialog(page);
    const start = page.getByLabel("Known techniques");
    const groups = page.getByLabel("Neighbouring groups");
    const seedBefore = await page.getByLabel("Seed").inputValue();
    await start.selectOption({ label: "Mill town" });
    await expect(page.locator("#nw-start-mark")).toHaveText(mark);
    // That many worlds have no mill is said, with a seed that has; nothing is typed for the observer.
    await expect(page.locator("#nw-start-description")).toContainText("In many worlds no river has a place for a mill");
    await expect(page.locator("#nw-start-description")).toContainText("World seed 1 is one");
    await expect(page.getByLabel("Seed")).toHaveValue(seedBefore);
    await expect(groups).toHaveValue(/^(\d+), \1$/);
    await expect(page.locator("#nw-cultures select")).toHaveCount(3);
    // Leaving it takes away what it filled in; groups the observer typed are left alone.
    await start.selectOption("");
    await expect(page.locator("#nw-start-mark")).toBeHidden();
    await expect(groups).toHaveValue("");
    await groups.fill("30, 30");
    await start.selectOption({ label: "Mill town" });
    await expect(groups).toHaveValue("30, 30");
    if (shots) await page.locator("#new-world-dialog").screenshot({ path: `${shots}/scenario-dialog.png` });
    await page.getByLabel("Name").fill("Mill Valley");
    await page.getByLabel("Size").selectOption("512");
    await page.getByLabel("Seed").fill("3");
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await created(page, "Mill Valley");
    // The header, the world panel and the Progress page.
    await expect(page.locator("#world-scenario")).toHaveText(mark);
    await expect(page.locator("#world-body .scenario")).toHaveText(mark);
    await expect(page.locator("#progress-body .scenario")).toHaveText(mark, { timeout: 60_000 });
    // The world list, before a world is loaded.
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await page.locator("#save-submit").click();
    await expect(page.locator("#save-dialog")).toBeHidden();
    await page.getByRole("button", { name: "Load", exact: true }).click();
    await expect(page.locator("#load-body tbody tr .scenario").first()).toHaveText(mark);
  } finally {
    await host.stop();
  }
});

test("a start or culture the kernel lacks is refused with its reason", async ({ page }) => {
  const host = await startHost(tempSaves());
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await openDialog(page);
    await page.getByLabel("Name").fill("Nowhere");
    await page.getByLabel("Size").selectOption("256");
    // An option the kernel never offered, as a stale page or a hand-made command would send.
    await page.evaluate(() => {
      const select = document.getElementById("nw-start") as HTMLSelectElement;
      const option = document.createElement("option");
      option.value = "core:start/nowhere";
      option.text = "Nowhere";
      select.append(option);
      select.value = option.value;
    });
    const error = page.locator("#nw-error");
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await expect(error).toBeVisible();
    await expect(error).toContainText("there is no start `core:start/nowhere`");
    await page.getByLabel("Known techniques").selectOption("");
    await page.evaluate(() => {
      const select = document.getElementById("nw-culture-0") as HTMLSelectElement;
      const option = document.createElement("option");
      option.value = "core:culture/nowhere";
      option.text = "Nowhere";
      select.append(option);
      select.value = option.value;
    });
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await expect(error).toContainText("there is no culture `core:culture/nowhere`");
    // No world was made in either's place.
    expect(await page.evaluate(() => window.__TCE__.state().world)).toBeNull();
    await expect(page.locator("#new-world-dialog")).toBeVisible();
  } finally {
    await host.stop();
  }
});
