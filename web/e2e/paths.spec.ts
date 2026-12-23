// M1 slice F, end to end: a village some weeks old, made from the command line, shows the ground
// its people wore and the trails traced through it; the legend explains them and the readout
// names a trail under the pointer.

import { expect, test } from "@playwright/test";
import { HostClient } from "../src/net/client.js";

import { makeWorld, startHost, tempSaves } from "./host.js";

const shots = process.env.TCE_SHOTS_DIR;

test("a village shows the trails its people wore", async ({ page }) => {
  const saves = tempSaves();
  makeWorld(saves, ["--seed", "3", "--size", "512", "--days", "40", "--name", "Trodden Valley"]);
  const host = await startHost(saves);
  const inspector = new HostClient(new URL("ws", host.url).href.replace("http:", "ws:"), {
    status: () => {},
    welcome: () => {},
    snapshot: () => {},
    events: () => {},
  });
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await page.getByRole("button", { name: "Load", exact: true }).click();
    await page.locator("#load-body tbody tr").first().getByRole("button", { name: "Load" }).click();
    await page.waitForFunction(
      () => window.__TCE__.map().state === "ready" && window.__TCE__.map().trails > 0,
      undefined,
      { timeout: 120_000 },
    );
    expect((await page.evaluate(() => window.__TCE__.map())).wornTiles).toBeGreaterThan(0);
    await expect(page.locator(".legend.paths")).toContainText("Worn ground");
    await expect(page.locator(".legend.paths")).toContainText("Trail");

    // Close in on the settlement and point at a trail.
    await page.locator("#chronicle").getByRole("button").first().click();
    for (let i = 0; i < 6; i++) await page.getByRole("button", { name: "Zoom in" }).click();
    const box = await page.locator("#map canvas").boundingBox();
    if (!box) throw new Error("no map canvas");
    const at = await page.evaluate(
      ({ w, h }) => {
        for (let r = 0; r < Math.min(w, h) / 2; r += 3) {
          for (let a = 0; a < 96; a++) {
            const x = w / 2 + r * Math.cos((a / 96) * 2 * Math.PI);
            const y = h / 2 + r * Math.sin((a / 96) * 2 * Math.PI);
            const info = window.__TCE__.pointerAt(x, y);
            if (info?.path?.trail && !info.building) return [x, y];
          }
        }
        return null;
      },
      { w: box.width, h: box.height },
    );
    expect(at, "a trail near the settlement").not.toBeNull();
    await page.mouse.move(box.x + at![0]!, box.y + at![1]!);
    await expect(page.locator("#readout")).toContainText("a trail");
    // Worn ground is not a way: nobody has worked on one, so there is none to draw (M8b slice CM).
    expect(await page.evaluate(() => window.__TCE__.state().waysRev)).toBe(0);
    expect((await page.evaluate(() => window.__TCE__.map())).ways).toEqual([]);
    // Nobody keeps a gasworks or has lit a street, so there is no main or lamp to draw (M10b
    // slice DY).
    expect((await page.evaluate(() => window.__TCE__.map())).mains).toEqual([]);
    expect((await page.evaluate(() => window.__TCE__.map())).lamps).toEqual([]);
    // Nobody has made a boat or a cart yet, so there is none to draw (M8b slice CP).
    expect(await page.evaluate(() => window.__TCE__.state().vehiclesRev)).toBe(0);
    expect((await page.evaluate(() => window.__TCE__.map())).vehicles).toEqual([]);
    // A rejected/ended plan leaves a nonzero revision with nothing visible. Compare
    // actual kernel plan identities, not a revision hash interpreted as a count.
    if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
      await page.getByRole("button", { name: "Pause", exact: true }).click();
      await expect.poll(() => page.evaluate(() => window.__TCE__.state().clock?.paused)).toBe(true);
    }
    inspector.start();
    await expect.poll(() => inspector.connected).toBe(true);
    const plans = await inspector.plans();
    await expect
      .poll(() => page.evaluate(() => window.__TCE__.map().plans.map((p) => p.law)))
      .toEqual(plans.plans.map((p) => p.law));
    // The land map (M8c slice CX) is drawn only while asked for, and then shows every plot laid.
    expect((await page.evaluate(() => window.__TCE__.map())).land.plots).toBe(0);
    await page.locator("#show-land").check();
    await expect
      .poll(async () => {
        const rev = await page.evaluate(() => window.__TCE__.state().landRev);
        const shown = (await page.evaluate(() => window.__TCE__.map())).land.plots;
        return rev === 0 ? shown === 0 : shown > 0;
      })
      .toBe(true);
    await page.locator("#show-land").uncheck();
    await expect.poll(async () => (await page.evaluate(() => window.__TCE__.map())).land.plots).toBe(0);
    if (shots) await page.screenshot({ path: `${shots}/trails.png` });
  } finally {
    inspector.stop();
    await host.stop();
  }
});
