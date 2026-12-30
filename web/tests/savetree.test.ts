import { describe, expect, it } from "vitest";

import { formatSimMinute } from "../src/format.js";
import type { SaveEntry } from "../src/net/messages.js";
import { branchHeading, saveFolder, saveTree, type SaveTreeRow } from "../src/savetree.js";

const DAY = 24 * 60;

function save(file: string, generation: number, extra: Partial<SaveEntry> = {}): SaveEntry {
  return {
    file,
    worldName: "Old River",
    worldId: "3f9a12c0aaaaaaaa",
    label: `g${generation}`,
    kind: "auto",
    generation,
    createdUnixMs: 1_000 + generation,
    simMinute: generation * DAY,
    sizeBytes: 10,
    compatible: true,
    contentChanged: false,
    note: "",
    branch: 0,
    parentFolder: "",
    fromGeneration: 0,
    fromSimMinute: 0,
    scenarioMark: "",
    ...extra,
  };
}

const W = "old-river-3f9a12c0";
const file = (folder: string, g: number) => `${folder}/g${String(g).padStart(10, "0")}-auto.tcesave`;

function branchSave(n: number, g: number, parent: string, from: number, extra: Partial<SaveEntry> = {}): SaveEntry {
  return save(file(`${W}-b${n}`, g), g, {
    branch: n,
    parentFolder: parent,
    fromGeneration: from,
    fromSimMinute: from * DAY,
    ...extra,
  });
}

/** Each row as "<indent><what>": a save by its label, a heading in brackets. */
function shape(rows: SaveTreeRow[]): string[] {
  return rows.map((r) => "  ".repeat(r.depth) + (r.kind === "save" ? r.save.label : `[${r.text}]`));
}

describe("the saves as a tree", () => {
  it("finds a save's folder", () => {
    expect(saveFolder(`${W}-b2/g0000000001-auto.tcesave`)).toBe(`${W}-b2`);
    expect(saveFolder("g0000000001-auto.tcesave")).toBe("");
  });

  it("words a branch's heading by the save it left, or by its number alone", () => {
    expect(branchHeading(2, 5, 5 * DAY)).toBe(`branch 2, from ${formatSimMinute(5 * DAY)}`);
    expect(branchHeading(3, 0, 0)).toBe("branch 3");
  });

  it("lists a world with no branch as its line, newest first, unindented", () => {
    const rows = saveTree([save(file(W, 1), 1), save(file(W, 3), 3), save(file(W, 2), 2)]);
    expect(shape(rows)).toEqual(["g3", "g2", "g1"]);
  });

  it("puts each branch under the save it left, and a branch of a branch under its save", () => {
    const saves = [
      save(file(W, 4), 4),
      save(file(W, 5), 5),
      save(file(W, 6), 6),
      branchSave(1, 5, W, 4),
      branchSave(1, 6, W, 4),
      branchSave(2, 6, `${W}-b1`, 5),
      branchSave(3, 6, W, 5),
    ];
    const rows = saveTree(saves);
    expect(shape(rows)).toEqual([
      "g6",
      "g5",
      `  [branch 3, from ${formatSimMinute(5 * DAY)}]`,
      "  g6",
      "g4",
      `  [branch 1, from ${formatSimMinute(4 * DAY)}]`,
      "  g6",
      "  g5",
      `    [branch 2, from ${formatSimMinute(5 * DAY)}]`,
      "    g6",
    ]);
    // Every save is listed once.
    expect(rows.filter((r) => r.kind === "save")).toHaveLength(saves.length);
  });

  it("puts a branch whose save left is gone where that save would stand", () => {
    // The line went on and its autosaves rotated g5 away.
    const rows = saveTree([save(file(W, 7), 7), save(file(W, 6), 6), save(file(W, 4), 4), branchSave(1, 6, W, 5)]);
    expect(shape(rows)).toEqual(["g7", "g6", `  [branch 1, from ${formatSimMinute(5 * DAY)}]`, "  g6", "g4"]);
    // Older than every save of its line: after them all.
    const oldest = saveTree([save(file(W, 9), 9), branchSave(1, 3, W, 2)]);
    expect(shape(oldest)).toEqual(["g9", `  [branch 1, from ${formatSimMinute(2 * DAY)}]`, "  g3"]);
  });

  it("lists a branch made before its record was kept as before: after its world's first line", () => {
    const rows = saveTree([
      save(file(W, 2), 2),
      save(file(W, 3), 3),
      save(file(`${W}-b2`, 1), 1, { branch: 2 }),
      save(file(`${W}-b1`, 1), 1, { branch: 1 }),
    ]);
    expect(shape(rows)).toEqual(["g3", "g2", "[branch 1]", "g1", "[branch 2]", "g1"]);
  });

  it("keeps a branch whose line left is all gone, at the first step", () => {
    const rows = saveTree([branchSave(1, 6, W, 5)]);
    expect(shape(rows)).toEqual([`[branch 1, from ${formatSimMinute(5 * DAY)}]`, "g6"]);
  });

  it("keeps worlds apart, the one saved last first", () => {
    const other = "far-hills-0123abcd";
    const rows = saveTree([
      save(file(W, 1), 1, { createdUnixMs: 10, label: "river" }),
      save(file(other, 1), 1, { createdUnixMs: 20, label: "hills", worldId: "0123abcd" }),
      branchSave(1, 2, W, 1, { createdUnixMs: 30, label: "river branch" }),
    ]);
    expect(shape(rows)).toEqual([
      "river",
      `  [branch 1, from ${formatSimMinute(1 * DAY)}]`,
      "  river branch",
      "hills",
    ]);
  });

  it("lists every save once even when records point in a circle", () => {
    const rows = saveTree([
      save(file(W, 1), 1),
      branchSave(1, 3, `${W}-b2`, 2),
      branchSave(2, 3, `${W}-b1`, 2),
    ]);
    expect(rows.filter((r) => r.kind === "save")).toHaveLength(3);
    expect(rows.filter((r) => r.kind === "line")).toHaveLength(2);
  });

  it("orders worlds saved last at the same moment by their folder, whatever order they came in", () => {
    const a = "aaa-0123abcd";
    const b = "bbb-89abcdef";
    const one = save(file(a, 1), 1, { createdUnixMs: 50, label: "a" });
    const two = save(file(b, 1), 1, { createdUnixMs: 50, label: "b" });
    expect(shape(saveTree([two, one]))).toEqual(["a", "b"]);
    expect(shape(saveTree([one, two]))).toEqual(["a", "b"]);
  });

  it("lists two branches left from one save by their numbers", () => {
    const rows = saveTree([save(file(W, 4), 4), branchSave(2, 5, W, 4), branchSave(1, 5, W, 4)]);
    expect(shape(rows)).toEqual([
      "g4",
      `  [branch 1, from ${formatSimMinute(4 * DAY)}]`,
      "  g5",
      `  [branch 2, from ${formatSimMinute(4 * DAY)}]`,
      "  g5",
    ]);
  });

  it("keeps by its number at the first step a branch whose record names itself or a line not listed", () => {
    // Branch 1's record names its own folder (damaged), branch 2's a line whose saves are all
    // gone, branch 3 has none: each follows the first line in turn, never after the others.
    const rows = saveTree([
      save(file(W, 9), 9),
      branchSave(3, 4, "", 0),
      branchSave(2, 4, `${W}-b7`, 3),
      branchSave(1, 4, `${W}-b1`, 3),
    ]);
    expect(shape(rows)).toEqual([
      "g9",
      `[branch 1, from ${formatSimMinute(3 * DAY)}]`,
      "g4",
      `[branch 2, from ${formatSimMinute(3 * DAY)}]`,
      "g4",
      "[branch 3]",
      "g4",
    ]);
  });

  it("lists branches whose records point in a circle by their numbers, whatever order they came in", () => {
    const rows = saveTree([
      save(file(W, 1), 1),
      branchSave(2, 3, `${W}-b1`, 2),
      branchSave(1, 3, `${W}-b2`, 2),
    ]);
    expect(shape(rows)).toEqual([
      "g1",
      `[branch 1, from ${formatSimMinute(2 * DAY)}]`,
      "g3",
      `  [branch 2, from ${formatSimMinute(2 * DAY)}]`,
      "  g3",
    ]);
  });

  it("lists nothing for no saves", () => {
    expect(saveTree([])).toEqual([]);
  });
});
