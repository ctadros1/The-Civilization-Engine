// M8b slice CN in the observer (wire 1.85; ADR-0029 §9): the Traffic lens and waits told as
// incidents. A village of 30 never waits a quarter of an hour at its gates, so the world is made
// by civ-sim's `wait_world` example: a band inside a palisade whose gates were made slow for two
// days, as `tests/bottlenecks.rs` makes them, then put back to their own pace and saved. The
// lens's legend tells the gates' passages and waits in the kernel's words; the Incidents panel
// lists the waits of a quarter of an hour or more, and a wait's page tells when they came, when
// they passed and what each layer knows.

import { expect, test } from "@playwright/test";

import { makeWaitWorld, startHost, tempSaves } from "./host.js";

const shots = process.env.TCE_SHOTS_DIR;

test("the Traffic lens tells the gates' waits, and a long wait has its row and page", async ({ page }) => {
  const saves = tempSaves();
  makeWaitWorld(saves);
  const host = await startHost(saves);
  try {
    page.on("pageerror", (e) => console.log(`page error: ${e.message}`));
    await page.goto(host.url);
    await page.waitForFunction(() => window.__TCE__?.state().connection === "open");
    await page.getByRole("button", { name: "Load", exact: true }).click();
    await page.locator("#load-body tbody tr", { hasText: "Waits at the gates" }).getByRole("button", { name: "Load" }).click();
    await page.waitForFunction(
      () => window.__TCE__.state().world?.name === "Gate Valley" && window.__TCE__.map().state === "ready",
      undefined,
      { timeout: 120_000 },
    );
    if (!(await page.evaluate(() => window.__TCE__.state().clock?.paused))) {
      await page.getByRole("button", { name: "Pause" }).click();
    }

    // The Traffic lens: the gates that passed anyone lately, its scope, period and denominator,
    // its classes by the wait a passage, and its counts in the kernel's words.
    const legend = page.locator("#lens-legend");
    await expect(legend).toBeHidden();
    await page.getByLabel("Lens").selectOption({ label: "Traffic: waits at crossings and gates" });
    await expect(legend.locator("h3")).toHaveText("Traffic");
    await expect(legend).toContainText(/Scope: Every settlement: [1-9]\d* crossings and gates that passed anyone lately/);
    await expect(legend).toContainText("Period: about the last 30 days, each passage fading");
    await expect(legend).toContainText("Per: passages: each walker through a crossing or gate once");
    const classes = legend.locator(".lens-classes li");
    await expect(classes).toHaveText([
      "under a second a passage",
      "under ten seconds a passage",
      "under a minute a passage",
      "a minute or more a passage",
      "nobody waited at all",
    ]);
    const lens = await page.evaluate(() => window.__TCE__.lens());
    expect(lens.layer).toBe("traffic");
    expect(lens.summary[0]).toMatch(/^[1-9]\d* crossings and gates passed \d+ walkers over about the last 30 days/);
    expect(lens.summary[1]).toMatch(/^The longest wait in memory: \d+ minutes, at a gate of .+'s palisade\.$/);
    await expect(legend.locator(".lens-counts")).toHaveText(`${lens.summary[0]} ${lens.summary[1]}`);
    await expect(legend.locator(".lens-empty")).toHaveCount(0);
    if (shots) await page.locator(".map-pane").screenshot({ path: `${shots}/traffic-lens.png` });
    await page.getByLabel("Lens").selectOption("");
    await expect(legend).toBeHidden();

    // The Incidents panel: the waits of a quarter of an hour or more, each a row with its three
    // layers, and a wait's page.
    const panel = page.locator("#incidents-body");
    await panel.getByLabel("Kind of incident").selectOption({ label: "Waits at crossings and gates" });
    await expect(panel.locator(".incident-totals")).toContainText(/Waits: [1-9]\d* of a quarter of an hour or more\./);
    const row = panel.locator("li.incident.wait").first();
    await expect(row.locator(".happened")).toHaveText(
      /^What happened: \S.* waited (1[5-9]|[2-9]\d|\d{3,}) minutes to pass a gate of .+'s palisade(, (one walker|\d+ walkers) ahead of them)?\. Open$/,
    );
    await expect(row.locator(".believed")).toHaveText("What people know: Their household remembers it.");
    await expect(row.locator(".case")).toHaveText("What the polity knows and did: No gathering was told of it.");
    await expect(panel.locator("li.incident:not(.wait)")).toHaveCount(0);
    await row.locator(".incident-open").click();
    await expect(panel.locator(".incident-title")).toContainText(/waited \d+ minutes to pass a gate of .+'s palisade/);
    const steps = panel.locator(".incident-steps li");
    await expect(steps).toHaveCount(2);
    await expect(steps.first()).toContainText(/^Came: .+, \d\d:\d\d — Reached a gate of .+'s palisade with \d+ ahead of them$/);
    await expect(steps.last()).toContainText(/^Passed: .+, \d\d:\d\d — Passed after \d+ minutes$/);
    await expect(panel.locator(".layer-truth")).toContainText("passes walkers one after another each way it allows");
    await expect(panel.locator(".layer-known")).toContainText("Their household remembers the wait");
    await expect(panel.locator(".layer-polity")).toContainText("No gathering was told of it");
    if (shots) await page.locator("#incidents-panel").screenshot({ path: `${shots}/wait-page.png` });
    await panel.locator(".incident-back").click();
    await expect(panel.locator("li.incident.wait").first()).toBeVisible();
    expect((await page.evaluate(() => window.__TCE__.state())).lastError).toBeNull();
  } finally {
    await host.stop();
  }
});
