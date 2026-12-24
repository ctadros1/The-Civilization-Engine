import * as flatbuffers from "flatbuffers";
import { describe, expect, it } from "vitest";

import * as M from "../src/net/messages.js";
import {
  factKey,
  factMoment,
  factValue,
  installationText,
  progressGroups,
  progressSummary,
} from "../src/progress.js";
import * as W from "../src/schema/generated/tce/wire.js";

const DAY = 1440;

function technique(name: string, domain: number): M.TechniqueInfo {
  return { id: `core:technique/${name}`, name, can: "", domain, requires: "", learnH: 10, upbringing: false };
}

function row(over: Partial<M.TechniqueProgress>): M.TechniqueProgress {
  return {
    technique: 0,
    origin: "brought",
    minute: 0,
    person: 7,
    personName: "Wren",
    settlement: 3,
    settlementName: "Alderford",
    knownBy: 4,
    knownIn: 1,
    lostMinute: -1,
    words: "Brought to Alderford by Wren in year 1; known by 4 in one settlement.",
    ...over,
  };
}

function info(over: Partial<M.ProgressInfo>): M.ProgressInfo {
  return {
    techniques: [],
    latest: [],
    installations: [],
    places: [],
    facts: [],
    pace: null,
    scenario: "",
    ...over,
  };
}

const TECHNIQUES = [technique("Pottery", 1), technique("Knapping", 0), technique("Drying", -1)];
const SKILLS = ["Shaping stone", "Potting"];

describe("how fresh facts are kept", () => {
  it("asks for a settlement's again once a simulated day, and others' as the clock moves", () => {
    const morning = 10 * DAY + 60;
    const place = { subject: "settlement", id: 3 } as const;
    expect(factMoment(place, morning + 600)).toBe(factMoment(place, morning));
    expect(factMoment(place, morning + DAY)).not.toBe(factMoment(place, morning));
    for (const subject of ["person", "household", "firm"] as const) {
      expect(factMoment({ subject, id: 3 }, morning + 1)).not.toBe(factMoment({ subject, id: 3 }, morning));
    }
  });
});

describe("the progress page", () => {
  it("orders techniques by when they were first known, under each year", () => {
    const list = [
      row({ technique: 0, minute: 800 * DAY, origin: "found" }),
      row({ technique: 1, minute: 0 }),
      row({ technique: 2, minute: -1, origin: "unrecorded" }),
    ];
    const groups = progressGroups(list, TECHNIQUES, SKILLS, "time");
    expect(groups.map((g) => [g.heading, g.rows.map((r) => r.name)])).toEqual([
      ["Not recorded", ["Drying"]],
      ["Year 1", ["Knapping"]],
      ["Year 3", ["Pottery"]],
    ]);
    expect(groups[2]!.rows[0]).toMatchObject({ origin: "worked out", status: "known by 4", lost: false });
  });

  it("orders them by the kind of work, the kinds by name", () => {
    const list = [
      row({ technique: 2, minute: 5 }),
      row({ technique: 1, minute: 9 }),
      row({ technique: 0, minute: 1, knownBy: 0, lostMinute: 60 }),
    ];
    const groups = progressGroups(list, TECHNIQUES, SKILLS, "domain");
    expect(groups.map((g) => g.heading)).toEqual(["Other work", "Potting", "Shaping stone"]);
    expect(groups[1]!.rows[0]).toMatchObject({ status: "lost", lost: true });
  });

  it("counts what is known and what is lost", () => {
    expect(progressSummary(info({ techniques: [row({})] }))).toBe("1 technique known.");
    expect(progressSummary(info({ techniques: [row({}), row({}), row({ knownBy: 0 })] }))).toBe(
      "2 techniques known; 1 lost.",
    );
  });

  it("tells use only where it is counted", () => {
    const wheel = { key: "k", name: "water wheels", standing: 3, inUse: 2, why: "" };
    expect(installationText(wheel)).toBe("3 water wheels, 2 in use");
    expect(installationText({ ...wheel, name: "ovens", inUse: -1 })).toBe("3 ovens");
  });

  it("names a subject's facts and shows any fact's value with its unit", () => {
    expect(factKey({ subject: "firm", id: 12 })).toBe("firm:12");
    const fact = { key: "later.fact", label: "Power used", value: "3", unit: "kWh", why: "" };
    expect(factValue(fact)).toBe("3 kWh");
    expect(factValue({ ...fact, unit: "" })).toBe("3");
  });
});

describe("progress and facts on the wire (1.124)", () => {
  const text = (b: flatbuffers.Builder, s: string) => b.createString(s);
  const fact = (b: flatbuffers.Builder, key: string) =>
    W.Fact.createFact(b, text(b, key), text(b, "Label"), text(b, "34"), text(b, "h"), text(b, "because"));

  it("builds both queries", () => {
    const q = (bytes: Uint8Array) => W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(bytes));
    expect(q(M.getProgress()).bodyType()).toBe(W.QueryBody.GetProgress);
    const facts = q(M.getFacts("settlement", 9));
    expect(facts.bodyType()).toBe(W.QueryBody.GetFacts);
    const body = facts.body(new W.GetFacts()) as W.GetFacts;
    expect([body.subject(), body.id()]).toEqual([W.FactSubject.Settlement, 9n]);
  });

  it("decodes any rows of facts, in their order", () => {
    const b = new flatbuffers.Builder(256);
    const rows = W.Facts.createFactsVector(b, [fact(b, "trying.hours"), fact(b, "later.fact")]);
    b.finish(
      W.Response.createResponse(b, W.ResponseBody.Facts, W.Facts.createFacts(b, W.FactSubject.Firm, 5n, rows)),
    );
    const body = M.decodeResponse(b.asUint8Array());
    expect(body).toEqual({
      kind: "facts",
      facts: ["trying.hours", "later.fact"].map((key) => ({
        key,
        label: "Label",
        value: "34",
        unit: "h",
        why: "because",
      })),
    });
  });

  it("decodes the progress, its places for a pace and a scenario empty until a host fills them", () => {
    const b = new flatbuffers.Builder(512);
    const [person, place, words] = [text(b, "Ash"), text(b, "Alderford"), text(b, "Worked out by Ash.")];
    W.TechniqueProgress.startTechniqueProgress(b);
    W.TechniqueProgress.addTechnique(b, 2);
    W.TechniqueProgress.addOrigin(b, W.Origin.Found);
    W.TechniqueProgress.addMinute(b, 1440n);
    W.TechniqueProgress.addPerson(b, 7n);
    W.TechniqueProgress.addPersonName(b, person);
    W.TechniqueProgress.addSettlement(b, 3n);
    W.TechniqueProgress.addSettlementName(b, place);
    W.TechniqueProgress.addKnownBy(b, 1);
    W.TechniqueProgress.addKnownIn(b, 1);
    W.TechniqueProgress.addWords(b, words);
    const techniques = W.Progress.createTechniquesVector(b, [W.TechniqueProgress.endTechniqueProgress(b)]);
    const [key, name, why] = [text(b, "core:good/oven"), text(b, "ovens"), text(b, "not counted")];
    W.InstallationRow.startInstallationRow(b);
    W.InstallationRow.addKey(b, key);
    W.InstallationRow.addName(b, name);
    W.InstallationRow.addStanding(b, 4);
    W.InstallationRow.addWhy(b, why);
    const installations = W.Progress.createInstallationsVector(b, [W.InstallationRow.endInstallationRow(b)]);
    const facts = W.Progress.createFactsVector(b, [fact(b, "trying.hours")]);
    W.Progress.startProgress(b);
    W.Progress.addTechniques(b, techniques);
    W.Progress.addInstallations(b, installations);
    W.Progress.addFacts(b, facts);
    b.finish(W.Response.createResponse(b, W.ResponseBody.Progress, W.Progress.endProgress(b)));
    const body = M.decodeResponse(b.asUint8Array());
    expect(body.kind).toBe("progress");
    if (body.kind !== "progress") return;
    const p = body.progress;
    expect(p.techniques).toEqual([
      row({
        technique: 2,
        origin: "found",
        minute: 1440,
        personName: "Ash",
        knownBy: 1,
        words: "Worked out by Ash.",
      }),
    ]);
    expect(p.installations).toEqual([
      { key: "core:good/oven", name: "ovens", standing: 4, inUse: -1, why: "not counted" },
    ]);
    expect(p.facts).toHaveLength(1);
    expect([p.latest, p.places, p.pace, p.scenario]).toEqual([[], [], null, ""]);
  });
});
