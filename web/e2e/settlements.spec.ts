// M5a slices AK and AM end to end (ADR-0018): a world made with a neighbouring group has two
// settlements, each founded by one of the groups the world began with, and the inspector says
// where a person lives, how they came there, and the other places their household knows; each
// settlement's way of building (M5b slice AR); and how each polity stands toward the other (M5c
// slice AT).

import { expect, test } from "@playwright/test";

import { startHost, tempSaves } from "./host.js";

test("a world made with neighbours has a settlement for each group", async ({ page }) => {
  const host = await startHost(tempSaves());
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");

    await page.getByRole("button", { name: "New world" }).click();
    await page.getByLabel("Name").fill("Two Camps");
    await page.getByLabel("Size").selectOption("1024");
    await page.getByLabel("Seed").fill("3");
    await page.getByLabel("Founding band").fill("30");
    const neighbours = page.getByLabel("Neighbouring groups");
    await neighbours.fill(Array(30).fill("30").join(", "));
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await expect(page.locator("#nw-error")).toContainText("At most 29 neighbouring groups");
    await neighbours.fill("30");
    await page.getByLabel("The groups know where the others camped").check();
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await page.waitForFunction(
      () => window.__TCE__.state().people === 60 && window.__TCE__.map().state === "ready",
      undefined,
      { timeout: 180_000 },
    );
    if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
      await page.getByRole("button", { name: "Pause" }).click();
    }

    const s = await page.evaluate(() => window.__TCE__.state());
    expect(s.settlements).toHaveLength(2);
    const body = page.locator("#people-body");
    await expect(body).toContainText("one of the groups the world began with");
    for (const settlement of s.settlements) {
      expect(settlement.population).toBe(30);
      // Its way of building on the three clocks (wire 1.56, M5b slice AR): how it was founded
      // to build and how its households would build now; nothing is built yet.
      expect(settlement.style).toMatch(/^founded to build \d+° roofs/);
      expect(settlement.style).toContain("households would build");
    }
    await expect(body).toContainText("Building: founded to build");

    const someone = (await page.evaluate(() => window.__TCE__.briefs()))[0]?.id ?? 0;
    await page.evaluate((x) => window.__TCE__.select(x), someone);
    const residence = page.locator("#people-body .residence");
    await expect(residence).toContainText("Where they live");
    await expect(residence).toContainText("came with a founding group");
    const places = page.locator("#people-body .places");
    await expect(places).toContainText("Places their household knows");
    await expect(places).toContainText("came to the valley alongside its founders");

    // Each polity's standing toward the other, from its own people's side (wire 1.57, M5c slice
    // AT, ADR-0020 §1): the groups knew where the others camped, so each knows the other, and
    // nobody yet holds a view of the other's polity.
    await page.evaluate(() => window.__TCE__.select(null));
    await page.locator("#speeds").getByRole("radio", { name: "Max" }).click();
    const run = page.getByRole("button", { name: "Run", exact: true });
    if (await run.count()) {
      await run.click();
    }
    await page.waitForFunction(
      () => {
        const polities = window.__TCE__.state().government?.polities ?? [];
        return polities.length === 2 && polities.every((p) => p.relations.length === 1);
      },
      undefined,
      { timeout: 120_000 },
    );
    if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
      await page.getByRole("button", { name: "Pause" }).click();
    }
    const government = (await page.evaluate(() => window.__TCE__.state().government))!;
    for (const p of government.polities) {
      expect(p.relations[0]!.label).toBe("known");
      expect(p.relations[0]!.why[0]).toContain("of its households know");
    }
    await expect(page.locator("#government-body .relations").first()).toContainText(
      "Toward its neighbours:",
    );

    // Settlements side by side (plan §2, "Comparison"; §8 33, ninth): a column a settlement,
    // with each polity's custom and laws, wealth, market and style lined up from what the panels
    // read.
    const toggle = page.getByRole("button", { name: "Compare settlements" });
    await expect(toggle).toHaveAttribute("aria-expanded", "false");
    await toggle.click();
    await expect(page.locator("#compare-toggle")).toHaveAttribute("aria-expanded", "true");
    const table = page.getByRole("table", { name: "Settlements side by side, as the panels last read them" });
    await expect(table).toBeVisible();
    const columns = table.locator("thead th[scope=col]");
    await expect(columns).toHaveCount(2);
    for (const settlement of s.settlements) {
      await expect(columns.filter({ hasText: settlement.name })).toHaveCount(1);
    }
    const cellsOf = (row: string) =>
      table
        .locator("tbody tr")
        .filter({ has: page.locator("th[scope=row]", { hasText: new RegExp(`^${row}$`) }) })
        .locator("td");
    for (const row of ["People", "Decides by", "Laws in force", "Goods", "Trades by", "Workshops", "Style"]) {
      await expect(cellsOf(row)).toHaveCount(2);
    }
    for (let i = 0; i < 2; i++) {
      await expect(cellsOf("People").nth(i)).toHaveText(/^\d+$/);
      await expect(cellsOf("Decides by").nth(i)).not.toHaveText("no polity");
      await expect(cellsOf("Style").nth(i)).toContainText("founded to build");
      // Neither was taken in (wire 1.120): each lives under its own polity.
      await expect(cellsOf("Lives under").nth(i)).toHaveText("its own");
    }
    // Services (§8 34, first item): each settlement's homes as the lens reads them, asked for
    // once the comparison is open.
    const services = table.locator("tbody th[scope=rowgroup]", { hasText: /^Services$/ });
    await expect(services).toHaveCount(1, { timeout: 30_000 });
    for (let i = 0; i < 2; i++) {
      await expect(cellsOf("Water within reach").nth(i)).toHaveText(/^of \d+ homes?: \d+ (within|farther|none)/);
      await expect(cellsOf("Drew by right").nth(i)).toHaveText(/drew at a well by right in the past 30 days$/);
      await expect(cellsOf("Help at a fire now").nth(i)).toHaveText(/^\d+ of \d+ homes? have an adult within five minutes/);
      await expect(cellsOf("Fires helped").nth(i)).toHaveText(/in the past 30 days$/);
    }
    await expect(page.locator("#compare-body")).not.toContainText("Asking the host for");
    // Travel (wire 1.121), from the wealth reply: none counted yet when it was read, or this
    // year's minutes a day so far.
    for (let i = 0; i < 2; i++) {
      await expect(cellsOf("A day's travel").nth(i)).toHaveText(/^(none counted|[\d.]+ min a day, year 1 so far.*)$/);
    }
    await page.locator("#compare-toggle").click();
    await expect(page.locator("#compare-body")).toBeHidden();
  } finally {
    await host.stop();
  }
});
