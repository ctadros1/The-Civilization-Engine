// M1, slices A to E, end to end: a new world begins with a founding band of families; people
// appear on the map, move along their trips while the clock runs, and the inspector says what
// someone is doing and why, what their household has in store and who their family are; the
// chronicle records the arrival; the band marks out fields and begins its huts, and the map shows
// them.

import { expect, test, type Page } from "@playwright/test";

import { startHost, tempSaves } from "./host.js";

const shots = process.env.TCE_SHOTS_DIR;

async function snap(page: Page, name: string): Promise<void> {
  if (shots) await page.screenshot({ path: `${shots}/${name}.png` });
}

const state = (page: Page) => page.evaluate(() => window.__TCE__.state());

test("a founding band lives on the map and explains itself", async ({ page }) => {
  const host = await startHost(tempSaves());
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");

    // The new-world dialog offers the band size, within the content's limits.
    await page.getByRole("button", { name: "New world" }).click();
    const band = page.getByLabel("Founding band");
    await expect(band).toHaveValue("40");
    await band.fill("400");
    await page.getByLabel("Name").fill("Band Valley");
    await page.getByLabel("Size").selectOption("512");
    await page.getByLabel("Seed").fill("3");
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await expect(page.locator("#nw-error")).toContainText("30 to 125 people");
    await band.fill("30");
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await page.waitForFunction(
      () => window.__TCE__.state().people === 30 && window.__TCE__.map().state === "ready",
      undefined,
      { timeout: 180_000 },
    );

    // The settlement, the legend and the chronicle.
    const s = await state(page);
    expect(s.settlements).toHaveLength(1);
    expect(s.settlements[0]?.population).toBe(30);
    await expect(page.locator("#people-body")).toContainText("30 people");
    await expect(page.locator("#people-body .legend.activities")).toContainText("Gather plants");
    await expect(page.locator("#people-body .legend.activities")).toContainText("Gather firewood");
    await expect(page.locator("#people-body")).toContainText(/food for \d[\d,]* days/);
    await expect(page.locator("#chronicle li")).toHaveCount(2);
    await expect(page.locator("#chronicle")).toContainText("A band of 30 people arrived");
    const settlementName = s.settlements[0]?.name ?? "";
    await expect(page.locator("#chronicle")).toContainText(`They made camp at ${settlementName}.`);

    // Following the settlement link centres the map on the camp; then click a person there.
    await page.locator("#chronicle").getByRole("button", { name: settlementName }).click();
    await page.getByRole("button", { name: "Zoom in" }).click();
    await page.getByRole("button", { name: "Zoom in" }).click();
    const canvas = page.locator("#map canvas");
    const box = await canvas.boundingBox();
    if (!box) throw new Error("no map canvas");
    const people = await page.evaluate(() => window.__TCE__.peopleOnScreen());
    const target = people.find(
      (p) => p.sx > 20 && p.sy > 20 && p.sx < box.width - 20 && p.sy < box.height - 20,
    );
    if (!target) throw new Error("nobody on screen");
    await page.mouse.click(box.x + target.sx, box.y + target.sy);
    await page.waitForFunction(() => window.__TCE__.state().selected?.name != null);
    const selected = (await state(page)).selected;
    expect(selected?.doing).toBeTruthy();
    const inspector = page.locator("#people-body");
    await expect(inspector.locator("h3")).toHaveText(selected?.name ?? "");
    await expect(inspector).toContainText("Why");
    await expect(inspector).toContainText("likely");
    await expect(inspector.getByRole("meter", { name: "Hunger" })).toBeVisible();
    await expect(inspector).toContainText("firewood for");
    // Their household's hearth in the kernel's words (the cooking-fuel brief §10, item 7).
    await expect(inspector.locator(".light")).toContainText(
      /Fire and light.*Their household's fire is (kept in, burning [\d.]+ kg of wood a day|lit only for meals|out)/,
    );
    await expect(inspector).toContainText(/Stores.*Provisions [\d,.]+ kg/);
    // M3a: the household's tools in standard tools, and food ready to eat.
    await expect(inspector).toContainText(/Tools.*Sickle ×\d+\.\d/);
    // M3b slice R: how their household would build.
    await expect(inspector).toContainText(/Builds.*roofs pitched \d+°, walls \d\.\d m to the eaves/);
    await expect(inspector).toContainText(/ready to eat/);
    await snap(page, "m1-inspector");

    // The band arrives as families: a founding parent's inspector names their partner, in the
    // kernel's words, and their children.
    const parent = await page.evaluate(
      () => window.__TCE__.briefs().find((p) => p.ageYears >= 26 && p.ageYears <= 40)?.id,
    );
    if (parent == null) throw new Error("no founding parent");
    await page.evaluate((id) => window.__TCE__.select(id), parent);
    await page.waitForFunction((id) => window.__TCE__.state().selected?.id === id, parent);
    await expect(inspector.locator(".kin")).toContainText(/Partner of \w+ for (\d+ years|a year)\./);
    await expect(inspector.locator(".kin")).toContainText("partner");
    // A grown founder brings skills.
    await expect(inspector).toContainText(/Skills.*(Milling|Baking) \d+%/);
    // Their history (plan §2): the chronicle entries loaded that name them, or a line saying none
    // does; a founding band's arrival names nobody.
    const history = inspector.locator(".history");
    await expect(history.locator("h4")).toHaveText("In the chronicle");
    await expect(history.locator("li, p.empty").first()).toBeVisible();
    if ((await history.locator("li").count()) === 0) {
      await expect(history.locator("p.empty")).toHaveText("The chronicle loaded does not name them.");
    }

    // Run the clock: the clock moves, decisions accumulate, and walkers move between snapshots.
    const start = (await state(page)).clock?.minute ?? 0;
    await page.getByRole("radio", { name: "10×" }).click();
    await page.waitForFunction((m) => (window.__TCE__.state().clock?.minute ?? 0) > m + 240, start, {
      timeout: 120_000,
    });
    // Someone on screen moves between snapshots: wait for it, as everyone in view may be at work
    // in one place for a while, and a busy machine sends snapshots less often.
    const before = await page.evaluate(() =>
      window.__TCE__.peopleOnScreen().map((p): [number, number, number] => [p.id, p.sx, p.sy]),
    );
    await page.waitForFunction(
      (b) => {
        const was = new Map(b.map(([id, x, y]) => [id, [x, y]]));
        return window.__TCE__.peopleOnScreen().some((p) => {
          const w = was.get(p.id);
          return w != null && Math.hypot(p.sx - w[0]!, p.sy - w[1]!) > 0.5;
        });
      },
      before,
      { timeout: 30_000 },
    );
    await expect(inspector).toContainText("Why");
    // Arriving in March, they mark out fields and start breaking ground; the map shows them.
    await page.waitForFunction(() => window.__TCE__.map().fields > 0, undefined, {
      timeout: 120_000,
    });
    expect((await state(page)).fieldsRev).toBeGreaterThan(0);
    // Households claim ground for their homes and begin their huts.
    await page.waitForFunction(() => window.__TCE__.map().buildings > 0, undefined, {
      timeout: 120_000,
    });
    expect((await state(page)).buildingsRev).toBeGreaterThan(0);
    await snap(page, "m1-running");

    // The camera follows the person selected (plan §2): they stay at the centre of the view, at
    // the zoom chosen, as they move. Measured once paused, as at 10× a walker moves a frame's
    // worth between the frame that centred them and the measure.
    const followButton = inspector.getByRole("button", { name: "Follow" });
    await followButton.click();
    await expect(followButton).toHaveAttribute("aria-pressed", "true");
    const followed = (await state(page)).selected?.id;
    const followFrom = (await state(page)).clock?.minute ?? 0;
    await page.waitForFunction((m) => (window.__TCE__.state().clock?.minute ?? 0) > m + 240, followFrom, {
      timeout: 120_000,
    });
    await page.getByRole("button", { name: "Pause" }).click();
    expect((await state(page)).following).toBe(true);
    await page.waitForFunction(
      (id) => {
        const [w = 0, h = 0] = window.__TCE__.map().screen ?? [];
        const p = window.__TCE__.peopleOnScreen().find((q) => q.id === id);
        return p != null && Math.hypot(p.sx - w / 2, p.sy - h / 2) < 1.5;
      },
      followed,
      { timeout: 10_000 },
    );
    // Dragging the map stops it.
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width / 2 + 60, box.y + box.height / 2 + 40, { steps: 5 });
    await page.mouse.up();
    await expect(followButton).toHaveAttribute("aria-pressed", "false");
    expect((await state(page)).following).toBe(false);
    // Zooming with the keys keeps it; panning with the arrow keys stops it.
    await followButton.click();
    await expect(followButton).toHaveAttribute("aria-pressed", "true");
    await canvas.focus();
    await page.keyboard.press("=");
    expect((await state(page)).following).toBe(true);
    await expect(followButton).toHaveAttribute("aria-pressed", "true");
    await page.keyboard.press("ArrowLeft");
    await expect(followButton).toHaveAttribute("aria-pressed", "false");
    expect((await state(page)).following).toBe(false);
    // Selecting nobody, by clicking the map where nobody is, ends it: whoever is selected next
    // is not followed until asked.
    await followButton.click();
    await expect(followButton).toHaveAttribute("aria-pressed", "true");
    const empty = await page.evaluate(
      ({ w, h }) => {
        const people = window.__TCE__.peopleOnScreen();
        for (let y = 40; y < h - 40; y += 30) {
          for (let x = 40; x < w - 40; x += 30) {
            if (people.every((p) => Math.hypot(p.sx - x, p.sy - y) > 40)) return { x, y };
          }
        }
        return null;
      },
      { w: box.width, h: box.height },
    );
    if (!empty) throw new Error("nowhere empty on the map");
    await page.mouse.click(box.x + empty.x, box.y + empty.y);
    await expect(inspector).toContainText("Click a person on the map");
    expect((await state(page)).selected).toBeNull();
    expect((await state(page)).following).toBe(false);
    await page.evaluate((id) => window.__TCE__.select(id), followed!);
    await expect(inspector.getByRole("button", { name: "Follow" })).toHaveAttribute("aria-pressed", "false");
    expect((await state(page)).following).toBe(false);

    // Closing the inspector returns to the summary, with the field legend.
    await page.getByRole("button", { name: "Close the inspector" }).click();
    await expect(page.locator("#people-body")).toContainText("Click a person on the map");
    await expect(page.locator("#people-body .legend.fields")).toContainText("new ground");
    await expect(page.locator("#people-body .legend.huts")).toContainText("thatched roof");
    // The rings of the later buildings, which no young valley has (slice B21).
    const rings = page.locator("#people-body .legend.programs li");
    await expect(rings).toHaveCount(3);
    await expect(rings.nth(0)).toContainText("works hall");
    await expect(rings.nth(1)).toContainText("rooms");
    await expect(rings.nth(2)).toContainText("power house");
    expect((await state(page)).lastError).toBeNull();
  } finally {
    await host.stop();
  }
});
