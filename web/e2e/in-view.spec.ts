// Live-scale slice L08, end to end: a page that asks for the people in its view draws the answer
// and says how many they are. Worlds here are small, so the page is told to ask by its address; it
// does so by itself only where more live than a snapshot should list.

import { expect, test } from "@playwright/test";

import { makeWorld, startHost, tempSaves } from "./host.js";

test("a page asks for the people in its view and draws them", async ({ page }) => {
  const saves = tempSaves();
  makeWorld(saves, ["--seed", "3", "--size", "512", "--days", "1", "--name", "Seen Valley"]);
  const host = await startHost(saves);
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(`${host.url}?people=asked`);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await page.getByRole("button", { name: "Load", exact: true }).click();
    await page.locator("#load-body tbody tr").first().getByRole("button", { name: "Load" }).click();
    // The whole map is on screen: everybody living is in view.
    await page.waitForFunction(() => (window.__TCE__.peopleInView()?.inView ?? 0) > 0, undefined, {
      timeout: 120_000,
    });
    const told = await page.evaluate(() => window.__TCE__.peopleInView()!);
    const people = await page.evaluate(() => window.__TCE__.state().people);
    expect([told.inView, told.shown, told.living]).toEqual([people, people, people]);
    await expect(page.locator("#drawn")).toHaveText(`${people} people in and around view`);
    const drawn = await page.evaluate(() => window.__TCE__.peopleOnScreen().map((p) => p.id));
    expect(drawn).toEqual(told.ids);
    // Somebody chosen is told of wherever they are.
    await page.evaluate((id) => window.__TCE__.select(id), told.ids[0]!);
    await page.waitForFunction((id) => window.__TCE__.peopleInView()?.ids.includes(id), told.ids[0]!);
  } finally {
    await host.stop();
  }
});
