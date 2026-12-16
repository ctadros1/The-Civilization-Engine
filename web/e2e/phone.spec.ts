// The observer at a phone's width: with a world running, the page fits the screen and nothing
// scrolls sideways (the top bar's time controls wrap rather than widen the page).

import { expect, test } from "@playwright/test";

import { startHost, tempSaves } from "./host.js";

test.use({ viewport: { width: 375, height: 812 } });

test("a running world fits a phone's width", async ({ page }) => {
  const host = await startHost(tempSaves());
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");

    await page.getByRole("button", { name: "New world" }).click();
    await page.getByLabel("Name").fill("Phone Valley");
    await page.getByLabel("Size").selectOption("512");
    await page.getByLabel("Seed").fill("3");
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await page.waitForFunction(() => window.__TCE__.state().people > 0, undefined, {
      timeout: 120_000,
    });
    // The speeds are drawn once the world is made; every time control is shown.
    await expect(page.locator("#speeds button").first()).toBeVisible();
    await expect(page.locator("#run-ahead")).toBeVisible();

    const width = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(width).toBeLessThanOrEqual(375);
  } finally {
    await host.stop();
  }
});
