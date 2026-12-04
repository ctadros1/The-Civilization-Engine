// A building's page (plan §2, core loop 3: "click a … building … to open its panel"): a click on
// a hut with nobody under the pointer opens its page in the side panel, split into labelled parts
// with when it was begun and its household; Escape and the close button give back what the panel
// showed before; once it burns, the page links its fire to the fire's page in the Incidents panel.
// The page only shows the kernel's words: nothing here is decided by the observer.

import { expect, test, type Page } from "@playwright/test";

import { makeWorld, startHost, tempSaves } from "./host.js";

const shots = process.env.TCE_SHOTS_DIR;

/** Waits until the camera stops moving. */
async function settle(page: Page): Promise<void> {
  const camera = () => page.evaluate(() => window.__TCE__.map().camera);
  let last = await camera();
  for (let i = 0; i < 50; i++) {
    await page.waitForTimeout(200);
    const now = await camera();
    if (now.x === last.x && now.y === last.y && now.scale === last.scale) return;
    last = now;
  }
}

/** A point on the canvas over building `id` with nobody within picking reach, if there is one. */
async function clearPointOn(page: Page, id: number, x: number, y: number): Promise<{ x: number; y: number } | null> {
  return page.evaluate(
    ({ id, x, y }) => {
      const tce = window.__TCE__;
      const cam = tce.map().camera;
      const people = tce.peopleOnScreen();
      const cx = cam.x + x * cam.scale;
      const cy = cam.y + y * cam.scale;
      for (let r = 0; r <= 60; r += 3) {
        for (let k = 0; k < 16; k++) {
          const a = (k / 16) * 2 * Math.PI;
          const sx = cx + r * Math.cos(a);
          const sy = cy + r * Math.sin(a);
          if (tce.pointerAt(sx, sy)?.building?.id !== id) continue;
          if (people.every((p) => Math.hypot(p.sx - sx, p.sy - sy) > 15)) return { x: sx, y: sy };
          if (r === 0) break;
        }
      }
      return null;
    },
    { id, x, y },
  );
}

test("a click on a hut opens its page; Escape and the close button give back what was shown", async ({ page }) => {
  const saves = tempSaves();
  makeWorld(saves, ["--seed", "3", "--size", "512", "--days", "60", "--name", "Building Valley"]);
  const host = await startHost(saves);
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await page.getByRole("button", { name: "Load", exact: true }).click();
    await page.locator("#load-body tbody tr").first().getByRole("button", { name: "Load" }).click();
    await page.waitForFunction(
      () => window.__TCE__.map().state === "ready" && window.__TCE__.map().roofed > 0,
      undefined,
      { timeout: 120_000 },
    );
    if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
      await page.getByRole("button", { name: "Pause" }).click();
    }

    // Someone is inspected first: the building's page shows over them and gives them back.
    const someone = await page.evaluate(() => window.__TCE__.briefs()[0]?.id ?? null);
    if (someone === null) throw new Error("nobody lives here");
    await page.evaluate((id) => window.__TCE__.select(id), someone);
    const panel = page.locator("#people-body");
    await expect(panel.getByRole("button", { name: "Close the inspector" })).toBeVisible();
    const person = (await panel.locator(".person-head h3").textContent()) ?? "";
    expect(person).not.toBe("");

    // A roofed hut, centred and near enough to click, with a point on it nobody stands on.
    const roofs = await page.evaluate(() => window.__TCE__.map().roofs.filter((r) => r.fire === "none"));
    let target: { id: number; x: number; y: number; at: { x: number; y: number } } | null = null;
    for (const roof of roofs.slice(0, 12)) {
      await page.evaluate(({ x, y }) => window.__TCE__.centreOn(x, y, 10), roof);
      await settle(page);
      const at = await clearPointOn(page, roof.id, roof.x, roof.y);
      if (at) {
        target = { ...roof, at };
        break;
      }
    }
    if (!target) throw new Error("no roofed building with a clear point to click");
    const hut = target;
    const box = await page.locator("#map canvas").boundingBox();
    if (!box) throw new Error("no map canvas");
    const clickBuilding = () => page.mouse.click(box.x + hut.at.x, box.y + hut.at.y);

    await clickBuilding();
    await page.waitForFunction((id) => window.__TCE__.state().building?.id === id, hut.id);
    const head = panel.locator(".building-head");
    await expect(head.getByRole("heading", { level: 3 })).not.toBeEmpty();
    const facts = panel.locator(".building-facts");
    await expect(facts.locator("dt").first()).toHaveText("Status");
    await expect(facts.locator('dd[data-part="begun"]')).toHaveText(/^Year \d+ · \w{3} \d+ · \d\d:\d\d$/);
    // Its household, named as the wealth measures name it; the link selects someone of it.
    const household = panel.locator(".building-household button").first();
    await expect(household).toBeVisible();
    // The person stays selected underneath.
    expect(await page.evaluate(() => window.__TCE__.state().selected?.id ?? null)).toBe(someone);
    if (shots) await page.locator(".people-panel").screenshot({ path: `${shots}/building-page.png` });

    // Escape gives back the inspector.
    await page.keyboard.press("Escape");
    await expect(panel.locator(".building-head")).toHaveCount(0);
    await expect(panel.locator(".person-head h3")).toHaveText(person);

    // The close button does the same, by keyboard.
    await clickBuilding();
    await expect(panel.locator(".building-head")).toHaveCount(1);
    const close = panel.getByRole("button", { name: "Close the building's page" });
    await close.focus();
    await page.keyboard.press("Enter");
    await expect(panel.locator(".building-head")).toHaveCount(0);
    await expect(panel.locator(".person-head h3")).toHaveText(person);

    // Set alight, its page links its fire to the fire's page in the Incidents panel.
    await clickBuilding();
    await expect(panel.locator(".building-head")).toHaveCount(1);
    const tool = page.getByRole("button", { name: "Set alight" });
    await expect(tool).toBeEnabled();
    await tool.click();
    await expect(tool).toHaveAttribute("aria-pressed", "true");
    // Arming the tool may move the canvas, so find it, and the hut on it, only now.
    await page.waitForTimeout(300);
    const box2 = await page.locator("#map canvas").boundingBox();
    if (!box2) throw new Error("no map canvas");
    const at2 = await clearPointOn(page, hut.id, hut.x, hut.y);
    if (!at2) throw new Error("the hut is no longer under a clear point");
    await page.mouse.click(box2.x + at2.x, box2.y + at2.y);
    await expect(page.locator("#banner-text")).toContainText("The observer set alight the hut of");
    // The tool's click is the tool's: the page stays open, and its fire comes into it.
    await expect(panel.locator(".building-head")).toHaveCount(1);
    await expect(facts.locator('dd[data-part="fire"]')).not.toBeEmpty({ timeout: 30_000 });
    const open = facts.getByRole("button", { name: "Open the fire's page" });
    await expect(open).toBeVisible();
    if (shots) await page.locator(".people-panel").screenshot({ path: `${shots}/building-page-fire.png` });
    await open.click();
    await expect(page.locator("#incidents-body .incident-steps")).toContainText("Caught:");

    // The household's link selects someone of it, in place of the page.
    await household.click();
    await expect(panel.locator(".building-head")).toHaveCount(0);
    await expect(panel.getByRole("button", { name: "Close the inspector" })).toBeVisible();
  } finally {
    await host.stop();
  }
});
