// Starts and stops civ-host for end-to-end tests.

import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { Browser, BrowserContext, Page } from "@playwright/test";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "..", "..");
const exe = process.platform === "win32" ? "civ-host.exe" : "civ-host";

/** The civ-host binary: TCE_HOST_BIN, else the release build, else the debug build. */
export function hostBinary(): string {
  const candidates = [
    process.env.TCE_HOST_BIN,
    path.join(repo, "kernel", "target", "release", exe),
    path.join(repo, "kernel", "target", "debug", exe),
  ].filter((p): p is string => !!p);
  const found = candidates.find((p) => existsSync(p));
  if (!found) throw new Error(`civ-host is not built; looked for ${candidates.join(", ")}`);
  return found;
}

/** Folders made by `tempSaves()` and not yet removed; only these are ever deleted by this file. */
const ownedSaves = new Set<string>();

function removeOwned(saves: string): void {
  if (!ownedSaves.delete(saves)) return;
  rmSync(saves, { recursive: true, force: true, maxRetries: 3, retryDelay: 100 });
}

// Safety net for folders whose host never started or was only killed.
process.on("exit", () => {
  for (const saves of [...ownedSaves]) removeOwned(saves);
});

/**
 * A fresh saves folder in the system temp directory. `Host.stop()` removes it; anything left
 * (a host that was only killed, a spec that failed before starting one) goes when the process exits.
 */
export function tempSaves(): string {
  const saves = mkdtempSync(path.join(tmpdir(), "tce-e2e-saves-"));
  ownedSaves.add(saves);
  return saves;
}

/** Opens an observer page after a demo world is ready, optionally recording a clean 1080p source. */
export async function demoPage(
  browser: Browser,
  name: string,
): Promise<{ context: BrowserContext; page: Page; finish(): Promise<void> }> {
  const recording = process.env.TCE_DEMO_VIDEO === "1";
  const videoDir = recording ? path.resolve("test-results", `${name}-raw`) : undefined;
  if (videoDir) mkdirSync(videoDir, { recursive: true });
  const context = await browser.newContext({
    viewport: recording ? { width: 1920, height: 1080 } : { width: 1440, height: 900 },
    ...(videoDir ? { recordVideo: { dir: videoDir, size: { width: 1920, height: 1080 } } } : {}),
  });
  const page = await context.newPage();
  const video = page.video();
  return {
    context,
    page,
    finish: async () => {
      await context.close();
      if (video && process.env.TCE_SHOTS_DIR) {
        mkdirSync(process.env.TCE_SHOTS_DIR, { recursive: true });
        await video.saveAs(path.resolve(process.env.TCE_SHOTS_DIR, `${name}.webm`));
      }
    },
  };
}

/**
 * Makes a world with `civ-host new` in `saves` (for example lived some days), and waits up to
 * `timeoutMs`.
 */
export function makeWorld(saves: string, args: string[], timeoutMs = 120_000): void {
  const done = spawnSync(hostBinary(), ["new", "--saves", saves, ...args], {
    cwd: repo,
    encoding: "utf8",
    timeout: timeoutMs,
  });
  if (done.status !== 0) {
    throw new Error(`civ-host new failed (${done.status}):\n${done.stdout}\n${done.stderr}`);
  }
}

/** A shortage fixture whose residents proposed and decided a common store, for panel checks. */
export function makeGovernmentWorld(saves: string): void {
  const done = spawnSync(
    "cargo",
    ["run", "--release", "--quiet", "-p", "civ-sim", "--example", "government_world", "--", saves],
    { cwd: path.join(repo, "kernel"), encoding: "utf8", timeout: 600_000 },
  );
  if (done.status !== 0) {
    throw new Error(`government_world failed (${done.status}):\n${done.stdout}\n${done.stderr}`);
  }
}

/**
 * Makes a world with a workshop at work in `saves`, with the `workshop_world` example of civ-sim
 * (a short natural run may have no workshop, and runs differ), and waits. Needs cargo.
 */
export function makeWorkshopWorld(saves: string): void {
  const done = spawnSync(
    "cargo",
    ["run", "--release", "--quiet", "-p", "civ-sim", "--example", "workshop_world", "--", saves],
    { cwd: path.join(repo, "kernel"), encoding: "utf8", timeout: 600_000 },
  );
  if (done.status !== 0) {
    throw new Error(`workshop_world failed (${done.status}):\n${done.stdout}\n${done.stderr}`);
  }
}

/**
 * Makes a village through a lean spell in `saves`, with the `theft_world` example of civ-sim
 * (takings come only where some households have food and others none, and a natural run may have
 * none), and waits; returns what the example printed, which says whether a finding settled. Needs
 * cargo.
 */
export function makeTheftWorld(saves: string, seed = "4"): string {
  const done = spawnSync(
    "cargo",
    [
      ...["run", "--release", "--quiet", "-p", "civ-sim", "--example", "theft_world"],
      ...["--", saves, seed],
    ],
    { cwd: path.join(repo, "kernel"), encoding: "utf8", timeout: 1_800_000 },
  );
  if (done.status !== 0) {
    throw new Error(`theft_world failed (${done.status}):\n${done.stdout}\n${done.stderr}`);
  }
  return done.stdout;
}

/**
 * Makes a village with wells and brings cholera to one person in `saves`, with the
 * `cholera_world` example of civ-sim (most introductions go no further than a home or two, and
 * each world draws its own identity), and waits; returns what the example printed, which says
 * what happened in each world and which was kept. Needs cargo.
 */
export function makeCholeraWorld(saves: string, seed = "1"): string {
  const done = spawnSync(
    "cargo",
    [
      ...["run", "--release", "--quiet", "-p", "civ-sim", "--example", "cholera_world"],
      ...["--", saves, seed],
    ],
    { cwd: path.join(repo, "kernel"), encoding: "utf8", timeout: 3_600_000 },
  );
  if (done.status !== 0) {
    throw new Error(`cholera_world failed (${done.status}):\n${done.stdout}\n${done.stderr}`);
  }
  return done.stdout;
}

/** Makes the M6b demo world with civ-sim's `great_fire` example in `saves`; returns what it printed. */
export function makeGreatFireWorld(saves: string, seed = "1"): string {
  const done = spawnSync(
    "cargo",
    [
      ...["run", "--release", "--quiet", "-p", "civ-sim", "--example", "great_fire"],
      ...["--", saves, seed],
    ],
    { cwd: path.join(repo, "kernel"), encoding: "utf8", timeout: 7_200_000 },
  );
  if (done.status !== 0) {
    throw new Error(`great_fire failed (${done.status}):\n${done.stdout}\n${done.stderr}`);
  }
  return done.stdout;
}

/**
 * Makes the M6c demo's world with civ-sim's `siege` example (two villages lived until a band
 * camps by a line or holds a place, nudged priors logged as NUDGEs) into `saves`, and returns
 * what it printed.
 */
export function makeSiegeWorld(saves: string, seed = "1"): string {
  const done = spawnSync(
    "cargo",
    [...["run", "--release", "--quiet", "-p", "civ-sim", "--example", "siege"], ...["--", saves, seed]],
    { cwd: path.join(repo, "kernel"), encoding: "utf8", timeout: 7_200_000 },
  );
  if (done.status !== 0) {
    throw new Error(`siege failed (${done.status}):\n${done.stdout}\n${done.stderr}`);
  }
  return done.stdout;
}

/**
 * Runs civ-sim's `council` example (a village of 120 that may take a council, nudged priors
 * logged as NUDGEs) into `saves`, and returns what it printed.
 */
export function makeCouncilWorld(saves: string, seed = "1"): string {
  const done = spawnSync(
    "cargo",
    [...["run", "--release", "--quiet", "-p", "civ-sim", "--example", "council"], ...["--", saves, seed]],
    { cwd: path.join(repo, "kernel"), encoding: "utf8", timeout: 7_200_000 },
  );
  if (done.status !== 0) {
    throw new Error(`council failed (${done.status}):\n${done.stdout}\n${done.stderr}`);
  }
  return done.stdout;
}

/** Makes the M7b demo's worlds with civ-sim's `courts` example (slow: it lives up to 900 days). */
export function makeCourtsWorld(saves: string, seed = "1"): string {
  const done = spawnSync(
    "cargo",
    [...["run", "--release", "--quiet", "-p", "civ-sim", "--example", "courts"], ...["--", saves, seed]],
    { cwd: path.join(repo, "kernel"), encoding: "utf8", timeout: 7_200_000 },
  );
  if (done.status !== 0) {
    throw new Error(`courts failed (${done.status}):\n${done.stdout}\n${done.stderr}`);
  }
  return done.stdout;
}

export interface Host {
  url: string;
  process: ChildProcess;
  output: () => string;
  /** Stops the host cleanly (it saves and removes its session marker), then removes `saves` if `tempSaves()` made it. */
  stop(): Promise<void>;
  /** Kills the host without letting it clean up, like a crash or power cut. Keeps `saves`, so a test can restart on it. */
  kill(): Promise<void>;
}

/** Starts civ-host on a free, browser-accessible port serving web/dist. */
export async function startHost(saves: string): Promise<Host> {
  for (let attempt = 0; attempt < 8; ++attempt) {
    const host = await launchHost(saves);
    try {
      // OS-assigned ports can include Fetch's blocked ports (observed: 6665 on Windows).
      // Use the runtime's port policy instead of disabling Chromium's protection.
      const response = await fetch(host.url, { signal: AbortSignal.timeout(5_000) });
      await response.body?.cancel();
      return host;
    } catch (error) {
      await host.closeForRetry();
      const badPort = error instanceof TypeError && error.cause instanceof Error && error.cause.message === "bad port";
      if (!badPort) {
        removeOwned(saves);
        throw error;
      }
    }
  }
  removeOwned(saves);
  throw new Error("civ-host repeatedly received browser-blocked ports");
}

function launchHost(saves: string): Promise<Host & { closeForRetry(): Promise<void> }> {
  const child = spawn(
    hostBinary(),
    ["serve", "--port", "0", "--saves", saves, "--web", path.join(repo, "web", "dist")],
    { cwd: repo, stdio: ["ignore", "pipe", "pipe"] },
  );
  let output = "";
  const exited = new Promise<void>((resolve) => child.once("exit", () => resolve()));
  const closeForRetry = async () => {
    child.kill("SIGTERM");
    await exited;
  };
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(`civ-host did not start:\n${output}`)), 30_000);
    const onData = (chunk: Buffer) => {
      output += chunk.toString();
      const match = output.match(/running at (http:\/\/127\.0\.0\.1:\d+\/)/);
      if (match?.[1]) {
        clearTimeout(timer);
        resolve({
          url: match[1],
          process: child,
          output: () => output,
          closeForRetry,
          stop: async () => {
            await closeForRetry();
            removeOwned(saves);
          },
          kill: async () => {
            child.kill("SIGKILL");
            await exited;
          },
        });
      }
    };
    child.stdout?.on("data", onData);
    child.stderr?.on("data", onData);
    child.once("exit", (code) => {
      clearTimeout(timer);
      reject(new Error(`civ-host exited with ${code}:\n${output}`));
    });
  });
}
