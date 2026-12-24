import { describe, expect, it } from "vitest";

import { depositAt, depositLook, depositWords, fitWords, materialGoods, removalPreview, removedWords } from "../src/deposits.js";
import type { DepositInfo, GoodInfo } from "../src/net/messages.js";

const good = (id: string, name: string, purpose: string): GoodInfo =>
  ({ id, name, purpose, kcalPerKg: 0, eaten: "never", toolLifeH: 0 }) as GoodInfo;

const GOODS = [
  good("core:good/clay", "Clay", "material"),
  good("core:good/meat", "Meat", "food"),
  good("core:good/stone", "Stone", "material"),
];

function deposit(over: Partial<DepositInfo> = {}): DepositInfo {
  return {
    id: 1,
    good: 0,
    x: 100,
    y: 200,
    radiusM: 8,
    exposed: true,
    coverM: 0,
    thicknessM: 1.2,
    quality: 0.6,
    leftKg: 975_000,
    takenKg: 0,
    removedKg: 0,
    knownBy: [],
    finds: [],
    ...over,
  };
}

describe("deposits", () => {
  it("finds the deposit under a point, the nearest when two overlap", () => {
    const a = deposit({ id: 1, x: 100, y: 200, radiusM: 8 });
    const b = deposit({ id: 2, x: 106, y: 200, radiusM: 8 });
    expect(depositAt([a, b], 101, 200)?.id).toBe(1);
    expect(depositAt([a, b], 105, 200)?.id).toBe(2);
    expect(depositAt([a, b], 100, 220)).toBeNull();
  });

  it("says what a deposit is, where it lies, what is left and who found it", () => {
    expect(depositWords(deposit(), GOODS)).toBe(
      "clay, 16 m across, showing at the surface; 975 t left, 60 % of it fit for use; not yet found",
    );
    const buried = deposit({
      good: 2,
      exposed: false,
      coverM: 1.25,
      leftKg: 4_200,
      finds: ["found by Ash of Alderford in year 3"],
      knownBy: [12],
    });
    expect(depositWords(buried, GOODS)).toBe(
      "stone, 16 m across, under 1.3 m of ground; 4.2 t left, 60 % of it fit for use; found by Ash of Alderford in year 3",
    );
  });

  it("says how little of a poor bed is its good (B28), and nothing of one worked out", () => {
    const bed = deposit({ radiusM: 70, quality: 0.045, leftKg: 46_181_000 });
    expect(depositWords(bed, GOODS)).toContain("; 46,181 t left, 4.5 % of it fit for use; ");
    expect(fitWords({ quality: 0.6, leftKg: 0 })).toBe("");
  });

  it("draws found deposits solid and unfound ones faint and outlined", () => {
    const found = depositLook(deposit({ knownBy: [12] }), GOODS);
    const unfound = depositLook(deposit(), GOODS);
    expect(found.outline).toBe(false);
    expect(unfound.outline).toBe(true);
    expect(found.alpha).toBeGreaterThan(unfound.alpha);
    expect(found.colour).toBe(unfound.colour);
  });

  it("says what the observer removed, in kilograms, after what is left (wire 1.117)", () => {
    expect(removedWords(deposit())).toBe("");
    const removed = deposit({ leftKg: 0, takenKg: 300, removedKg: 4_200, finds: ["found by Ash of Alderford in year 3"] });
    expect(removedWords(removed)).toBe("4,200 kg removed by the observer");
    expect(depositWords(removed, GOODS)).toBe(
      "clay, 16 m across, showing at the surface; 0 kg left; 4,200 kg removed by the observer; found by Ash of Alderford in year 3",
    );
  });

  it("previews a removal with only what is certain: the good, what is left, who knows it, a pit", () => {
    const names = (id: number): string => (id === 12 ? "Heronbank" : id === 14 ? "Alderford" : "");
    expect(removalPreview(deposit({ leftKg: 4_200, knownBy: [12] }), GOODS, names, true)).toBe(
      "Clay, showing at the surface: 4,200 kg left, 60 % of it fit for use, known to Heronbank, with a pit open on it. " +
        "All that is left will be taken out of the ground; the body stays, with nothing left in it to dig.",
    );
    expect(removalPreview(deposit({ good: 2, exposed: false, coverM: 1.25, leftKg: 975_000 }), GOODS, names, false)).toBe(
      "Stone, under 1.3 m of ground: 975,000 kg left, 60 % of it fit for use, known to no settlement. " +
        "All that is left will be taken out of the ground; the body stays, with nothing left in it to dig.",
    );
    expect(removalPreview(deposit({ knownBy: [12, 14] }), GOODS, names, false)).toContain(
      "known to Heronbank and Alderford.",
    );
    // A settlement whose name the page does not have is counted, never guessed.
    expect(removalPreview(deposit({ knownBy: [12, 99] }), GOODS, names, false)).toContain("known to 2 settlements.");
  });

  it("offers the materials, by name, for the observer's tool", () => {
    expect(materialGoods(GOODS).map((g) => g.name)).toEqual(["Clay", "Stone"]);
  });
});
