// Wire 1.117 (ADR-0010 §1, amended 2026-12-03), end to end: the observer lays down clay by the
// village, then chooses it with "Remove what is left". The preview says only what is certain (the
// good and the kilograms left) and nothing is sent until the observer says so; once sent, the host
// and the chronicle say the observer took it out of the ground, and the deposit's readout says how
// much was removed.

import { expect, test, type Page } from "@playwright/test";

import { startHost, tempSaves } from "./host.js";

async function settle(page: Page): Promise<{ x: number; y: number; scale: number }> {
  const camera = () => page.evaluate(() => window.__TCE__.map().camera);
  let last = await camera();
  for (let i = 0; i < 50; i++) {
    await page.waitForTimeout(200);
    const now = await camera();
    if (now.x === last.x && now.y === last.y && now.scale === last.scale) return now;
    last = now;
  }
  return last;
}

/** The screen point over `ground` (metres) as the camera stands now. */
async function screenAt(page: Page, ground: { x: number; y: number }): Promise<{ x: number; y: number }> {
  const cam = await settle(page);
  const box = await page.locator("#map canvas").boundingBox();
  if (!box) throw new Error("no map canvas");
  return { x: box.x + cam.x + ground.x * cam.scale, y: box.y + cam.y + ground.y * cam.scale };
}

test("the observer removes what is left in a deposit, and its readout and the chronicle say so", async ({ page }) => {
  const host = await startHost(tempSaves());
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await page.getByRole("button", { name: "New world" }).click();
    await page.getByLabel("Name").fill("Clay Valley");
    await page.getByLabel("Size").selectOption("512");
    await page.getByLabel("Seed").fill("3");
    await page.getByRole("button", { name: "Create", exact: true }).click();
    await page.waitForFunction(
      () => window.__TCE__.state().people > 0 && window.__TCE__.map().state === "ready",
      undefined,
      { timeout: 120_000 },
    );
    if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
      await page.getByRole("button", { name: "Pause" }).click();
    }
    // Centre the map on the village, as its chronicle link does.
    await page.locator("#chronicle").getByRole("button").first().click();
    const cam = await settle(page);
    const box = await page.locator("#map canvas").boundingBox();
    if (!box) throw new Error("no map canvas");
    const at = { x: box.x + box.width / 2 + 30, y: box.y + box.height / 2 + 20 };
    const ground = { x: (at.x - box.x - cam.x) / cam.scale, y: (at.y - box.y - cam.y) / cam.scale };

    // Clay laid down by the observer's tool.
    const drawn = (await page.evaluate(() => window.__TCE__.map())).deposits;
    await page.getByLabel("What the deposit is of").selectOption({ label: "Clay" });
    await page.getByRole("button", { name: "Lay down a deposit" }).click();
    await page.mouse.click(at.x, at.y);
    await expect(page.locator("#banner-text")).toContainText("The observer laid down clay showing at the surface");
    await page.waitForFunction((n) => window.__TCE__.map().deposits === n + 1, drawn, { timeout: 30_000 });

    // Chosen with the removal tool: the preview says what is left, and nothing is sent yet.
    const tool = page.getByRole("button", { name: "Remove what is left" });
    await expect(tool).toBeEnabled();
    await tool.click();
    await expect(tool).toHaveAttribute("aria-pressed", "true");
    const over = await screenAt(page, ground);
    const rev = (await page.evaluate(() => window.__TCE__.state())).depositsRev;
    await page.mouse.click(over.x, over.y);
    await expect(tool).toHaveAttribute("aria-pressed", "false");
    const preview = page.locator("#tool-preview");
    await expect(preview).toBeVisible();
    await expect(page.locator("#tool-preview-text")).toContainText(/^Clay, showing at the surface: [\d,]+ kg left, \d+ % of it fit for use, /);
    await expect(page.locator("#tool-preview-text")).toContainText("the body stays, with nothing left in it to dig");
    await expect(page.locator("#river-choices")).toBeHidden();
    await expect(page.locator("#storm-choices")).toBeHidden();
    expect((await page.evaluate(() => window.__TCE__.state())).depositsRev).toBe(rev);

    // Cancel leaves it; choosing it again and sending removes it.
    await page.getByRole("button", { name: "Cancel" }).click();
    await expect(preview).toBeHidden();
    await tool.click();
    await page.mouse.click(over.x, over.y);
    await expect(preview).toBeVisible();
    await page.getByRole("button", { name: "Remove it" }).click();
    await expect(preview).toBeHidden();
    await expect(page.locator("#banner-text")).toContainText(/The observer took the \d+ kg of clay left .+ out of the ground/);
    await page.waitForFunction(
      () => window.__TCE__.state().chronicle.some((c) => /The observer took the \d+ kg of clay left .+ out of the ground\./.test(c)),
      undefined,
      { timeout: 30_000 },
    );
    await page.waitForFunction((r) => window.__TCE__.state().depositsRev !== r, rev, { timeout: 30_000 });

    // Over the clay, its readout says nothing is left and how much the observer removed. The
    // body stays on the map.
    expect((await page.evaluate(() => window.__TCE__.map())).deposits).toBe(drawn + 1);
    const again = await screenAt(page, ground);
    await page.mouse.move(again.x + 1, again.y);
    await page.mouse.move(again.x, again.y);
    await expect(page.locator("#readout")).toContainText(/clay, 20 m across, showing at the surface; 0 kg left; [\d,]+ kg removed by the observer/, {
      timeout: 15_000,
    });

    // It has nothing left: choosing it again is refused on the page, and nothing is sent.
    await tool.click();
    const last = await screenAt(page, ground);
    await page.mouse.click(last.x, last.y);
    await expect(page.locator("#banner-text")).toContainText("That deposit has nothing left in it to remove");
    await expect(preview).toBeHidden();
  } finally {
    await host.stop();
  }
});
