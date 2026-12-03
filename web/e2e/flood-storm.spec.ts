// M6b slice BF in the observer (ADR-0022 §13, §14; plan §8 31): the observer raises a river and
// sends a storm from the map's tools. Each is shown before it is sent, in words that say only what
// is certain; the host answers in words, the chronicle records the observer's hand, and the
// Incidents panel lists the high water and the storm with their pages. What the water and wind do
// after is the world's: the river is raised far above its banks so that its high water is certain,
// and the storm's wind is beyond what any thatch holds.

import { expect, test } from "@playwright/test";

import { makeWorld, startHost, tempSaves } from "./host.js";

const shots = process.env.TCE_SHOTS_DIR;

test("the observer raises a river and sends a storm, and the Incidents panel tells of both", async ({ page }) => {
  const saves = tempSaves();
  makeWorld(saves, ["--seed", "3", "--size", "512", "--days", "60", "--name", "Flooded Valley"]);
  const host = await startHost(saves);
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await page.getByRole("button", { name: "Load", exact: true }).click();
    await page.locator("#load-body tbody tr").first().getByRole("button", { name: "Load" }).click();
    await page.waitForFunction(
      () => window.__TCE__.map().state === "ready" && window.__TCE__.map().reaches > 0 && window.__TCE__.map().roofed > 0,
      undefined,
      { timeout: 120_000 },
    );
    if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
      await page.getByRole("button", { name: "Pause" }).click();
    }

    // The river: its largest reach, centred and near enough to click.
    const river = await page.evaluate(() =>
      window.__TCE__.map().rivers.reduce((a, b) => (b.dischargeM3s > a.dischargeM3s ? b : a)),
    );
    await page.evaluate(({ x, y }) => window.__TCE__.centreOn(x, y, 2), river);
    const camera = () => page.evaluate(() => window.__TCE__.map().camera);
    let last = await camera();
    for (let i = 0; i < 50; i++) {
      await page.waitForTimeout(200);
      const now = await camera();
      if (now.x === last.x && now.y === last.y && now.scale === last.scale) break;
      last = now;
    }
    const tool = page.getByRole("button", { name: "Raise the river" });
    await expect(tool).toBeEnabled();
    await tool.click();
    await expect(tool).toHaveAttribute("aria-pressed", "true");
    await page.waitForTimeout(300);
    const box = await page.locator("#map canvas").boundingBox();
    if (!box) throw new Error("no map canvas");
    const cam = await camera();
    const under = await page.evaluate(
      ({ x, y }) => window.__TCE__.pointerAt(x, y)?.water ?? null,
      { x: cam.x + river.x * cam.scale, y: cam.y + river.y * cam.scale },
    );
    expect(under).toBe("river");
    await page.mouse.click(box.x + cam.x + river.x * cam.scale, box.y + cam.y + river.y * cam.scale);
    await expect(tool).toHaveAttribute("aria-pressed", "false");

    // The preview names the reach and its flow, and says nothing of what will be lost.
    const preview = page.locator("#tool-preview");
    await expect(preview).toBeVisible();
    await expect(preview).toContainText(`Reach ${river.id},`);
    await expect(page.getByLabel("Where the storm blows from")).toBeHidden();
    await preview.getByLabel("How high the river runs").selectOption("50");
    await preview.getByLabel("Days the river runs high").selectOption("3");
    await expect(preview).toContainText("in the mean");
    await expect(preview).toContainText("for 3 days; where the water goes is the land's.");
    await expect(preview).not.toContainText(/flooded|lost|damage/);
    if (shots) await page.locator(".map-pane").screenshot({ path: `${shots}/flood-preview.png` });
    await preview.getByRole("button", { name: "Raise it" }).click();
    await expect(preview).toBeHidden();
    await expect(page.locator("#banner-text")).toContainText(`The observer raised reach ${river.id} to `);
    await expect(page.locator("#chronicle")).toContainText(`The observer raised reach ${river.id} to `);

    // The Incidents panel lists the high water as the observer's, and the flood with its page.
    const panel = page.locator("#incidents-body");
    await panel.getByLabel("Kind of incident").selectOption({ label: "High water" });
    await expect(panel.locator(".incident-totals")).toContainText(/High water: \d+ times? a reach rose above its banks; \d+ the observer's/);
    const high = panel.locator("li.incident.high-water", { hasText: `Reach ${river.id} ` });
    await expect(high.first()).toContainText("(the observer's)");
    await expect(panel.locator("li.flood").first()).toContainText("(the observer's)");

    // A few days on, the flood's page opens with its cause, what it did and its high waters.
    await page.getByLabel("Run ahead").selectOption({ label: "a day" });
    await page.waitForFunction(() => window.__TCE__.state().clock?.paused, undefined, { timeout: 120_000 });
    await panel.locator("li.flood").first().getByRole("button", { name: "Open" }).click();
    await expect(panel.locator(".flood-title")).toContainText("Flood on reach");
    await expect(panel.locator(".flood-cause")).toContainText("observer");
    await expect(panel.locator(".layer-truth")).toContainText("Total buildings flooded:");
    await expect(panel.locator("li.incident.high-water", { hasText: `Reach ${river.id} ` }).first()).toBeVisible();
    if (shots) await page.locator("#incidents-panel").screenshot({ path: `${shots}/flood-page.png` });
    const flood = await page.evaluate(() => window.__TCE__.state().floodPage);
    expect(flood?.causeLink?.target).toBe("influence");
    expect(flood?.row.observer).toBeGreaterThan(0);
    await panel.getByRole("button", { name: "Back to the incidents" }).click();

    // The storm: shown first with today's wind, then sent.
    await page.getByRole("button", { name: "Send a storm" }).click();
    await expect(preview).toBeVisible();
    await expect(page.getByLabel("How high the river runs")).toBeHidden();
    await preview.getByLabel("How strong the storm's wind is").selectOption("45");
    await preview.getByLabel("Where the storm blows from").selectOption("270");
    await expect(preview).toContainText("Today's wind will blow at 45 m/s from the west on every building");
    await expect(preview).not.toContainText(/torn|damage|lost/);
    if (shots) await page.locator(".map-pane").screenshot({ path: `${shots}/storm-preview.png` });
    await preview.getByRole("button", { name: "Send it" }).click();
    await expect(preview).toBeHidden();
    await expect(page.locator("#banner-text")).toContainText("The observer sent a gale of 45.0 m/s from 270°");
    await expect(page.locator("#chronicle")).toContainText("The observer sent a gale: wind reached 45.0 m/s from 270°.");

    // Wind of 45 m/s lifts more than any thatch holds, so coverings tore and the storm is listed.
    await panel.getByLabel("Kind of incident").selectOption({ label: "Storm damage" });
    await expect(panel.locator(".incident-totals")).toContainText(/Storm damage: \d+ coverings? torn; \d+ the observer's/);
    const storm = panel.locator("li.storm").first();
    await expect(storm).toContainText("peak wind speed 45.0 m/s");
    await expect(storm).toContainText("(the observer's)");
    await storm.getByRole("button", { name: "Open" }).click();
    await expect(panel.locator(".storm-cause")).toContainText("observer");
    await expect(panel.locator(".layer-truth")).toContainText("Peak wind speed: 45.0 m/s");
    await expect(panel.locator("li.incident.storm-damage").first()).toContainText("covering torn under wind speed 45.0 m/s");
    if (shots) await page.locator("#incidents-panel").screenshot({ path: `${shots}/storm-page.png` });
  } finally {
    await host.stop();
  }
});
