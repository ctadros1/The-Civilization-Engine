// The load dialog's saves as a tree (plan §2 core loop 7): each world's first line, then its
// branches indented under the save each left. Pure: the kernel names the folders and tells each
// save's line (wire 1.119); this only orders what it sent.

import { formatSimMinute } from "./format.js";
import type { SaveEntry } from "./net/messages.js";

/** One row of the tree: a branch's heading, or a save. */
export type SaveTreeRow =
  | { kind: "line"; depth: number; folder: string; branch: number; text: string }
  | { kind: "save"; depth: number; save: SaveEntry };

interface Line {
  folder: string;
  branch: number;
  parentFolder: string;
  fromGeneration: number;
  fromSimMinute: number;
  /** Newest generation first. */
  saves: SaveEntry[];
}

/** The folder a save's file is in ("" for a file at the top of the saves folder). */
export function saveFolder(file: string): string {
  const slash = file.lastIndexOf("/");
  return slash < 0 ? "" : file.slice(0, slash);
}

/** A branch's heading: "branch 2, from Year 3 · Mar 14 · 06:00", or "branch 2" where the kernel
 * does not know where it left its line (a branch made before wire 1.119). */
export function branchHeading(branch: number, fromGeneration: number, fromSimMinute: number): string {
  return fromGeneration > 0 ? `branch ${branch}, from ${formatSimMinute(fromSimMinute)}` : `branch ${branch}`;
}

/** The folder of the line a world began, for a line's folder: branch n's `<world>-<id8>-b<n>`
 * less its `-b<n>`. */
function worldFolder(folder: string, branch: number): string {
  const suffix = `-b${branch}`;
  return branch > 0 && folder.endsWith(suffix) ? folder.slice(0, -suffix.length) : folder;
}

function byNewest(a: SaveEntry, b: SaveEntry): number {
  return b.generation - a.generation || b.createdUnixMs - a.createdUnixMs;
}

/**
 * The saves as the load dialog lists them: worlds newest first by their newest save; in each, its
 * first line's saves newest first, and under the save a branch left (or where that save would
 * stand, if it is gone) the branch's heading and saves, one step further in, its own branches
 * under them in turn. A branch whose line left is not listed (no record of it, or that line's
 * saves are all gone) follows its world's first line at the first step.
 */
export function saveTree(saves: readonly SaveEntry[]): SaveTreeRow[] {
  const lines = new Map<string, Line>();
  for (const save of saves) {
    const folder = saveFolder(save.file);
    let line = lines.get(folder);
    if (!line) {
      line = {
        folder,
        branch: save.branch,
        parentFolder: save.parentFolder,
        fromGeneration: save.fromGeneration,
        fromSimMinute: save.fromSimMinute,
        saves: [],
      };
      lines.set(folder, line);
    }
    line.saves.push(save);
  }
  for (const line of lines.values()) line.saves.sort(byNewest);

  // Worlds, by the folder of the line each began.
  const worlds = new Map<string, Line[]>();
  for (const line of lines.values()) {
    const key = worldFolder(line.folder, line.branch);
    const world = worlds.get(key) ?? [];
    world.push(line);
    worlds.set(key, world);
  }
  const newest = (world: Line[]) => Math.max(...world.flatMap((l) => l.saves.map((s) => s.createdUnixMs)));
  const order = [...worlds.entries()].sort(
    ([ka, a], [kb, b]) => newest(b) - newest(a) || (ka < kb ? -1 : ka > kb ? 1 : 0),
  );

  const rows: SaveTreeRow[] = [];
  for (const [, world] of order) {
    const inWorld = new Set(world.map((l) => l.folder));
    const children = new Map<string, Line[]>();
    for (const line of world) {
      if (line.branch > 0 && line.parentFolder && line.parentFolder !== line.folder && inWorld.has(line.parentFolder)) {
        const list = children.get(line.parentFolder) ?? [];
        list.push(line);
        children.set(line.parentFolder, list);
      }
    }
    for (const list of children.values()) list.sort((a, b) => b.fromGeneration - a.fromGeneration || a.branch - b.branch);

    const shown = new Set<string>();
    const emit = (line: Line, depth: number) => {
      if (shown.has(line.folder)) return;
      shown.add(line.folder);
      if (line.branch > 0) {
        rows.push({
          kind: "line",
          depth,
          folder: line.folder,
          branch: line.branch,
          text: branchHeading(line.branch, line.fromGeneration, line.fromSimMinute),
        });
      }
      // Branches wait, newest left first, until the save they left (or the first older one).
      const waiting = [...(children.get(line.folder) ?? [])];
      for (const save of line.saves) {
        while (waiting.length > 0 && waiting[0]!.fromGeneration > save.generation) emit(waiting.shift()!, depth + 1);
        rows.push({ kind: "save", depth, save });
        while (waiting.length > 0 && waiting[0]!.fromGeneration === save.generation) emit(waiting.shift()!, depth + 1);
      }
      for (const rest of waiting) emit(rest, depth + 1);
    };

    // The first line, then branches whose line left is not listed, by number; anything a broken
    // record left out of the tree last.
    const roots = world
      .filter((l) => !(l.branch > 0 && children.get(l.parentFolder)?.includes(l)))
      .sort((a, b) => a.branch - b.branch || (a.folder < b.folder ? -1 : 1));
    for (const root of roots) emit(root, 0);
    for (const line of [...world].sort((a, b) => a.branch - b.branch)) emit(line, 0);
  }
  return rows;
}
