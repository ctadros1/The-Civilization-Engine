import * as flatbuffers from "flatbuffers";
import { describe, expect, it } from "vitest";

import * as M from "../src/net/messages.js";
import * as W from "../src/schema/generated/tce/wire.js";

const bb = (bytes: Uint8Array) => new flatbuffers.ByteBuffer(bytes);

describe("builders", () => {
  it("builds a NewWorld command the generated reader understands", () => {
    const bytes = M.newWorld({
      seed: 18446744073709551615n,
      presetId: "core:worldgen/river_valley",
      sizeCells: 1024,
      name: "Old River",
    });
    const command = W.Command.getRootAsCommand(bb(bytes));
    expect(command.bodyType()).toBe(W.CommandBody.NewWorld);
    const body = command.body(new W.NewWorld()) as W.NewWorld;
    expect(body.seed()).toBe(18446744073709551615n);
    expect(body.presetId()).toBe("core:worldgen/river_valley");
    expect(body.sizeCells()).toBe(1024);
    expect(body.name()).toBe("Old River");
    expect(body.regimeId()).toBe("");
    const village = W.Command.getRootAsCommand(
      bb(
        M.newWorld({
          seed: 1n,
          presetId: "core:worldgen/river_valley",
          sizeCells: 512,
          name: "",
          regimeId: "core:regime/village",
        }),
      ),
    );
    expect((village.body(new W.NewWorld()) as W.NewWorld).regimeId()).toBe("core:regime/village");
    expect(body.neighboursLength()).toBe(0);
    const neighbours = W.Command.getRootAsCommand(
      bb(
        M.newWorld({
          seed: 1n,
          presetId: "core:worldgen/river_valley",
          sizeCells: 768,
          name: "",
          neighbours: [40, 30],
        }),
      ),
    ).body(new W.NewWorld()) as W.NewWorld;
    expect(Array.from(neighbours.neighboursArray() ?? [])).toEqual([40, 30]);
    expect(neighbours.neighboursKnown()).toBe(false);
    const known = W.Command.getRootAsCommand(
      bb(
        M.newWorld({
          seed: 1n,
          presetId: "core:worldgen/river_valley",
          sizeCells: 768,
          name: "",
          neighbours: [40],
          neighboursKnown: true,
        }),
      ),
    ).body(new W.NewWorld()) as W.NewWorld;
    expect(known.neighboursKnown()).toBe(true);
  });

  it("builds a NewWorld command with a start and a culture per group (wire 1.123)", () => {
    const body = (args: Partial<Parameters<typeof M.newWorld>[0]>) =>
      W.Command.getRootAsCommand(
        bb(
          M.newWorld({
            seed: 1n,
            presetId: "core:worldgen/river_valley",
            sizeCells: 512,
            name: "",
            ...args,
          }),
        ),
      ).body(new W.NewWorld()) as W.NewWorld;
    const chosen = body({
      neighbours: [30],
      startId: "core:start/kilns_and_copper",
      cultures: ["", "core:culture/households_first"],
    });
    expect(chosen.startId()).toBe("core:start/kilns_and_copper");
    expect(chosen.culturesLength()).toBe(2);
    expect([chosen.cultures(0), chosen.cultures(1)]).toEqual(["", "core:culture/households_first"]);
    // None chosen: neither field is written, so the command is byte for byte as before.
    const plain = M.newWorld({ seed: 1n, presetId: "core:worldgen/river_valley", sizeCells: 512, name: "" });
    const empty = M.newWorld({
      seed: 1n,
      presetId: "core:worldgen/river_valley",
      sizeCells: 512,
      name: "",
      startId: "",
      cultures: [],
    });
    expect(Array.from(empty)).toEqual(Array.from(plain));
    const none = body({});
    expect(none.startId()).toBeNull();
    expect(none.culturesLength()).toBe(0);
  });

  it("builds the request that has settlements away from the focus lived by household", () => {
    const command = W.Command.getRootAsCommand(bb(M.setResolution(true, 7, [3, 5], 9)));
    expect(command.bodyType()).toBe(W.CommandBody.SetResolution);
    const set = command.body(new W.SetResolution()) as W.SetResolution;
    expect([set.byFocus(), set.focus(), set.pinsLength(), set.pins(1), set.followPerson()]).toEqual([
      true,
      7n,
      2,
      5n,
      9n,
    ]);
  });

  it("builds the request that skips ahead, and the one that runs ahead", () => {
    const skip = W.Command.getRootAsCommand(bb(M.runUntil(525_600, true, M.SkipStop.disasters)));
    expect(skip.bodyType()).toBe(W.CommandBody.RunUntil);
    const until = skip.body(new W.RunUntil()) as W.RunUntil;
    expect([until.minute(), until.skip(), until.stopOn()]).toEqual([525_600n, true, 4]);
    const run = W.Command.getRootAsCommand(bb(M.runUntil(1_440)));
    const plain = run.body(new W.RunUntil()) as W.RunUntil;
    expect([plain.minute(), plain.skip(), plain.stopOn()]).toEqual([1_440n, false, 0]);
  });

  it("builds clock and raster requests", () => {
    const clock = W.Command.getRootAsCommand(bb(M.setClock(false, 288)));
    const set = clock.body(new W.SetClock()) as W.SetClock;
    expect([set.paused(), set.speed()]).toEqual([false, 288]);

    const query = W.Query.getRootAsQuery(
      bb(M.getRaster({ layer: M.RasterLayer.Water, level: 2, x0: 3, y0: 4, width: 5, height: 6 })),
    );
    expect(query.bodyType()).toBe(W.QueryBody.GetRaster);
    const raster = query.body(new W.GetRaster()) as W.GetRaster;
    expect([
      raster.layer(),
      raster.level(),
      raster.x0(),
      raster.y0(),
      raster.width(),
      raster.height(),
    ]).toEqual([W.RasterLayer.Water, 2, 3, 4, 5, 6]);
    expect(W.Query.getRootAsQuery(bb(M.listSaves())).bodyType()).toBe(W.QueryBody.ListSaves);
    expect(W.Command.getRootAsCommand(bb(M.cancelTask())).bodyType()).toBe(
      W.CommandBody.CancelTask,
    );
  });

  it("builds a family arrival with how many families come", () => {
    const one = W.Command.getRootAsCommand(bb(M.spawnFamily(120, 340)));
    expect(one.bodyType()).toBe(W.CommandBody.SpawnFamily);
    const single = one.body(new W.SpawnFamily()) as W.SpawnFamily;
    expect([single.at()?.x(), single.at()?.y(), single.families()]).toEqual([120, 340, 1]);
    const group = W.Command.getRootAsCommand(bb(M.spawnFamily(5, 6, 10)));
    expect((group.body(new W.SpawnFamily()) as W.SpawnFamily).families()).toBe(10);
  });

  it("builds the observer's introduction of a technique", () => {
    const command = W.Command.getRootAsCommand(bb(M.introduceTechnique(42, 3, true)));
    expect(command.bodyType()).toBe(W.CommandBody.IntroduceTechnique);
    const body = command.body(new W.IntroduceTechnique()) as W.IntroduceTechnique;
    expect([body.person(), body.technique(), body.awareOnly()]).toEqual([42n, 3, true]);
  });

  it("builds the observer's whisper and an ideology told of", () => {
    const whisper = W.Command.getRootAsCommand(bb(M.whisper(42, 7)));
    expect(whisper.bodyType()).toBe(W.CommandBody.Whisper);
    const w = whisper.body(new W.Whisper()) as W.Whisper;
    expect([w.person(), w.claim()]).toEqual([42n, 7]);
    const tell = W.Command.getRootAsCommand(bb(M.tellOfIdeology(42, 2)));
    expect(tell.bodyType()).toBe(W.CommandBody.TellOfIdeology);
    const t = tell.body(new W.TellOfIdeology()) as W.TellOfIdeology;
    expect([t.person(), t.ideology()]).toEqual([42n, 2]);
  });

  it("builds the observer's disease brought to someone", () => {
    const command = W.Command.getRootAsCommand(bb(M.plague(42, 1)));
    expect(command.bodyType()).toBe(W.CommandBody.Plague);
    const body = command.body(new W.Plague()) as W.Plague;
    expect([body.person(), body.disease()]).toEqual([42n, 1]);
  });

  it("builds the observer's change of climate", () => {
    const command = W.Command.getRootAsCommand(bb(M.forceClimate(2, 0.85, 10)));
    expect(command.bodyType()).toBe(W.CommandBody.ForceClimate);
    const f = command.body(new W.ForceClimate()) as W.ForceClimate;
    expect([f.offsetC(), f.wetFactor(), f.rampYears()]).toEqual([2, Math.fround(0.85), 10]);
  });

  it("builds the observer's pace of finding, and a world's from its start (wire 1.125)", () => {
    const command = W.Command.getRootAsCommand(bb(M.setFindingPace(10_000)));
    expect(command.bodyType()).toBe(W.CommandBody.SetFindingPace);
    expect((command.body(new W.SetFindingPace()) as W.SetFindingPace).thousandths()).toBe(10_000);
    const args = { seed: 1n, presetId: "p", sizeCells: 512, name: "" };
    const made = (bytes: Uint8Array): number =>
      (W.Command.getRootAsCommand(bb(bytes)).body(new W.NewWorld()) as W.NewWorld).findingPace();
    expect(made(M.newWorld({ ...args, findingPace: 100_000 }))).toBe(100_000);
    // The content's own pace is not written: the command is byte for byte as before.
    const plain = M.newWorld(args);
    expect(made(plain)).toBe(1000);
    expect(Array.from(M.newWorld({ ...args, findingPace: 1000 }))).toEqual(Array.from(plain));
  });

  it("builds the observer's drought", () => {
    const command = W.Command.getRootAsCommand(bb(M.drought(9, 1.5)));
    expect(command.bodyType()).toBe(W.CommandBody.Drought);
    const body = command.body(new W.Drought()) as W.Drought;
    expect([body.months(), body.depth()]).toEqual([9, 1.5]);
  });

  it("builds the observer's shaking", () => {
    const command = W.Command.getRootAsCommand(bb(M.shake(0.35, 7n)));
    expect(command.bodyType()).toBe(W.CommandBody.Shake);
    const body = command.body(new W.Shake()) as W.Shake;
    expect([body.strength(), body.settlement()]).toEqual([0.3499999940395355, 7n]);
  });

  it("builds the command that removes what is left in a deposit (wire 1.117)", () => {
    const command = W.Command.getRootAsCommand(bb(M.removeDeposit(431)));
    expect(command.bodyType()).toBe(W.CommandBody.RemoveDeposit);
    const body = command.body(new W.RemoveDeposit()) as W.RemoveDeposit;
    expect(body.deposit()).toBe(431n);
  });

  it("reads no removal from a deposit an older kernel sends (before wire 1.117)", () => {
    const b = new flatbuffers.Builder(128);
    W.DepositInfo.startDepositInfo(b);
    W.DepositInfo.addId(b, 9n);
    W.DepositInfo.addLeftKg(b, 500);
    const info = W.DepositInfo.endDepositInfo(b);
    const list = W.Deposits.createDepositsVector(b, [info]);
    const deposits = W.Deposits.createDeposits(b, 3n, list);
    b.finish(W.Response.createResponse(b, W.ResponseBody.Deposits, deposits));
    const body = M.decodeResponse(b.asUint8Array());
    if (body.kind !== "deposits") throw new Error(body.kind);
    expect(body.deposits.deposits[0]).toMatchObject({ id: 9, leftKg: 500, removedKg: 0 });
  });

  it("builds the observer's flood and storm (wire 1.69)", () => {
    const river = W.Command.getRootAsCommand(bb(M.raiseRiver(12, 34.5, 3)));
    expect(river.bodyType()).toBe(W.CommandBody.RaiseRiver);
    const r = river.body(new W.RaiseRiver()) as W.RaiseRiver;
    expect([r.reach(), r.dischargeM3s(), r.days()]).toEqual([12, 34.5, 3]);
    const storm = W.Command.getRootAsCommand(bb(M.sendStorm(45, 270)));
    expect(storm.bodyType()).toBe(W.CommandBody.SendStorm);
    const st = storm.body(new W.SendStorm()) as W.SendStorm;
    expect([st.windSpeedMs(), st.directionDeg()]).toEqual([45, 270]);
  });

  it("builds the observer's agitator and a blessing or curse", () => {
    const sent = W.Command.getRootAsCommand(bb(M.sendAgitator(120, 340, 1)));
    expect(sent.bodyType()).toBe(W.CommandBody.SendAgitator);
    const a = sent.body(new W.SendAgitator()) as W.SendAgitator;
    expect([a.at()?.x(), a.at()?.y(), a.ideology()]).toEqual([120, 340, 1]);
    const cursed = W.Command.getRootAsCommand(bb(M.bless(42, true, 365, 0.25)));
    expect(cursed.bodyType()).toBe(W.CommandBody.Bless);
    const c = cursed.body(new W.Bless()) as W.Bless;
    expect([c.person(), c.curse(), c.days(), c.share()]).toEqual([42n, true, 365, 0.25]);
  });

  it("builds the observer's migration wave", () => {
    const sent = W.Command.getRootAsCommand(bb(M.sendWave(120, 340, 20, 3, 6)));
    expect(sent.bodyType()).toBe(W.CommandBody.SendWave);
    const w = sent.body(new W.SendWave()) as W.SendWave;
    expect([w.at()?.x(), w.at()?.y(), w.households(), w.days(), w.months()]).toEqual([120, 340, 20, 3, 6]);
  });
});

function finish(b: flatbuffers.Builder, root: flatbuffers.Offset): Uint8Array {
  b.finish(root);
  return b.asUint8Array();
}

describe("decoders", () => {
  it("decodes a snapshot with a world, clock, task and recovery offer", () => {
    const b = new flatbuffers.Builder(256);
    const id = b.createString("ab".repeat(16));
    const name = b.createString("Test Valley");
    const preset = b.createString("core:worldgen/ria_coast");
    const regimeId = b.createString("core:regime/village");
    const regimeName = b.createString("Village fields");
    const startId = b.createString("core:start/kilns_and_copper");
    const startName = b.createString("Kilns and copper");
    const mark = b.createString("This world was started with machines and buildings already in place.");
    W.WorldInfo.startWorldInfo(b);
    W.WorldInfo.addWorldId(b, id);
    W.WorldInfo.addName(b, name);
    W.WorldInfo.addPresetId(b, preset);
    W.WorldInfo.addSeed(b, 42n);
    W.WorldInfo.addWidth(b, 512);
    W.WorldInfo.addHeight(b, 512);
    W.WorldInfo.addCellSizeM(b, 8);
    W.WorldInfo.addGeneration(b, 3n);
    W.WorldInfo.addContentChanged(b, true);
    W.WorldInfo.addRegimeId(b, regimeId);
    W.WorldInfo.addRegimeName(b, regimeName);
    // Wire 1.123: the start it was created with.
    W.WorldInfo.addStartId(b, startId);
    W.WorldInfo.addStartName(b, startName);
    // Wire 1.128: what a labelled scenario's world says of itself.
    W.WorldInfo.addScenarioMark(b, mark);
    const world = W.WorldInfo.endWorldInfo(b);
    const season = b.createString("spring");
    // Wire 1.24: today's weather rides on the clock.
    const words = b.createString("6 °C, light rain; snow lying");
    const windWords = b.createString("a gentle breeze from the west, gusts to 7 m/s; thatch damp");
    W.DayWeather.startDayWeather(b);
    W.DayWeather.addPrecipMm(b, 3.5);
    W.DayWeather.addMeanC(b, 6);
    W.DayWeather.addMinC(b, 2);
    W.DayWeather.addMaxC(b, 9);
    W.DayWeather.addSnowMm(b, 12);
    W.DayWeather.addSoil(b, 0.75);
    W.DayWeather.addWords(b, words);
    // Wire 1.25: the snow line.
    W.DayWeather.addSnowLineM(b, 420);
    // Wire 1.67: the wind and the thatch's dryness.
    W.DayWeather.addWindMs(b, 4);
    W.DayWeather.addWindFromDeg(b, 270);
    W.DayWeather.addGustMs(b, 7);
    W.DayWeather.addFuelMoisture(b, 0.25);
    W.DayWeather.addFuelUsual(b, 0.125);
    W.DayWeather.addWindWords(b, windWords);
    // Wire 1.122: the moisture of extinction and whether today's fuel stands at it (the kernel's
    // verdict, decoded as sent).
    W.DayWeather.addFuelExtinction(b, 0.25);
    W.DayWeather.addFuelTooDamp(b, true);
    const weather = W.DayWeather.endDayWeather(b);
    W.Clock.startClock(b);
    W.Clock.addMinute(b, 85_320n);
    W.Clock.addYear(b, 1n);
    W.Clock.addMonth(b, 3);
    W.Clock.addDay(b, 1);
    W.Clock.addSeason(b, season);
    W.Clock.addPaused(b, true);
    W.Clock.addSpeed(b, Infinity);
    W.Clock.addMode(b, W.ClockMode.Accelerated);
    W.Clock.addWeather(b, weather);
    // Wire 1.99: homes lit for work now, and the world's first lamp.
    W.Clock.addLitHomes(b, 3);
    W.Clock.addFirstLampMinute(b, 4_000n);
    const clock = W.Clock.endClock(b);
    const taskName = b.createString("Loading");
    const stage = b.createString("Reading");
    const task = W.Task.createTask(b, taskName, stage, 0.5, false);
    const reason = b.createString("The last session did not shut down cleanly.");
    const file = b.createString("w/g0000000002-auto.tcesave");
    const label = b.createString("Autosave");
    const worldName = b.createString("Test Valley");
    const recovery = W.Recovery.createRecovery(b, reason, file, label, 85_400n, worldName);
    const error = b.createString("Autosave failed: disk full");
    W.Snapshot.startSnapshot(b);
    W.Snapshot.addWorld(b, world);
    W.Snapshot.addClock(b, clock);
    W.Snapshot.addTask(b, task);
    W.Snapshot.addRecovery(b, recovery);
    W.Snapshot.addLastError(b, error);
    W.Snapshot.addLastAutosaveUnixMs(b, 1_700_000_000_000n);
    const root = W.Snapshot.endSnapshot(b);
    const snapshot = M.decodeSnapshot(finish(b, root));

    expect(snapshot.world?.name).toBe("Test Valley");
    expect(snapshot.world?.seed).toBe(42n);
    expect(snapshot.world?.generation).toBe(3);
    expect(snapshot.world?.contentChanged).toBe(true);
    expect([snapshot.world?.regimeId, snapshot.world?.regimeName]).toEqual([
      "core:regime/village",
      "Village fields",
    ]);
    expect([snapshot.world?.startId, snapshot.world?.startName]).toEqual([
      "core:start/kilns_and_copper",
      "Kilns and copper",
    ]);
    expect(snapshot.world?.scenarioMark).toBe(
      "This world was started with machines and buildings already in place.",
    );
    expect(snapshot.clock).toMatchObject({
      minute: 85_320,
      year: 1,
      month: 3,
      paused: true,
      season: "spring",
      // Max, a day at a time (wire 1.23).
      speed: Infinity,
      mode: "accelerated",
      weather: {
        precipMm: 3.5,
        meanC: 6,
        minC: 2,
        maxC: 9,
        snowMm: 12,
        soil: 0.75,
        words: "6 °C, light rain; snow lying",
        snowLineM: 420,
        windMs: 4,
        windFromDeg: 270,
        gustMs: 7,
        fuelMoisture: 0.25,
        fuelUsual: 0.125,
        windWords: "a gentle breeze from the west, gusts to 7 m/s; thatch damp",
        fuelExtinction: 0.25,
        fuelTooDamp: true,
      },
      litHomes: 3,
      firstLampMinute: 4_000,
    });
    expect(snapshot.task).toEqual({
      name: "Loading",
      stage: "Reading",
      fraction: 0.5,
      cancellable: false,
    });
    expect(snapshot.recovery?.saveFile).toBe("w/g0000000002-auto.tcesave");
    expect(snapshot.lastError).toBe("Autosave failed: disk full");
    expect(snapshot.lastAutosaveUnixMs).toBe(1_700_000_000_000);
  });

  it("decodes a settlement's way of building on the three clocks (wire 1.56)", () => {
    const b = new flatbuffers.Builder(256);
    const name = b.createString("Westford");
    const style = b.createString(
      "founded to build 48° roofs, 1.9 m to the eaves, 0.5 m out; its 12 households would build 47.6° (±1.1°) roofs, 1.9 m to the eaves, 0.5 m out",
    );
    W.SettlementBrief.startSettlementBrief(b);
    W.SettlementBrief.addId(b, 7n);
    W.SettlementBrief.addName(b, name);
    W.SettlementBrief.addStyle(b, style);
    const brief = W.SettlementBrief.endSettlementBrief(b);
    const list = W.Snapshot.createSettlementsVector(b, [brief]);
    W.Snapshot.startSnapshot(b);
    W.Snapshot.addSettlements(b, list);
    const snapshot = M.decodeSnapshot(finish(b, W.Snapshot.endSnapshot(b)));
    expect(snapshot.settlements.map((s) => [s.name, s.style])).toEqual([
      [
        "Westford",
        "founded to build 48° roofs, 1.9 m to the eaves, 0.5 m out; its 12 households would build 47.6° (±1.1°) roofs, 1.9 m to the eaves, 0.5 m out",
      ],
    ]);
  });

  it("decodes an empty snapshot", () => {
    const b = new flatbuffers.Builder(16);
    W.Snapshot.startSnapshot(b);
    const snapshot = M.decodeSnapshot(finish(b, W.Snapshot.endSnapshot(b)));
    expect(snapshot).toEqual({
      world: null,
      clock: null,
      pace: null,
      task: null,
      recovery: null,
      lastError: null,
      lastAutosaveUnixMs: 0,
      people: [],
      living: 0,
      peopleSampled: false,
      settlements: [],
      chronicleHead: 0,
      fieldsRev: 0,
      buildingsRev: 0,
      pathsRev: 0,
      marketsRev: 0,
      firmsRev: 0,
      wealthRev: 0,
      knowledgeRev: 0,
      depositsRev: 0,
      earthworksRev: 0,
      weatherRev: 0,
      crossingsRev: 0,
      waysRev: 0,
      vehiclesRev: 0,
      plansRev: 0,
      landRev: 0,
      waterRev: 0,
      incidentsRev: 0,
      bands: [],
    });
  });

  it("asks for the people of a rectangle, or for some by name alone (wire 1.127)", () => {
    const asked = (ask: M.PeopleAsk) => {
      const q = W.Query.getRootAsQuery(bb(M.getPeople(ask)));
      expect(q.bodyType()).toBe(W.QueryBody.GetPeople);
      return q.body(new W.GetPeople()) as W.GetPeople;
    };
    const all = asked({ view: { x0: -4, y0: 8, x1: 16, y1: 32 }, ids: [7, 9], households: [3] });
    expect([all.from()?.x(), all.from()?.y(), all.to()?.x(), all.to()?.y()]).toEqual([-4, 8, 16, 32]);
    expect([all.idsLength(), all.ids(0), all.ids(1), all.households(0)]).toEqual([2, 7n, 9n, 3n]);
    expect(all.limit()).toBe(0);
    const named = asked({ view: null, ids: [7], households: [] });
    expect([named.from(), named.to(), named.idsLength(), named.householdsLength()]).toEqual([null, null, 1, 0]);
  });

  it("decodes the people in view, and a snapshot that lists a sample of them (wire 1.127)", () => {
    const person = (b: flatbuffers.Builder, id: bigint) => {
      W.PersonBrief.startPersonBrief(b);
      W.PersonBrief.addId(b, id);
      W.PersonBrief.addPos(b, W.Vec2.createVec2(b, 12, 34));
      W.PersonBrief.addHousehold(b, 5n);
      return W.PersonBrief.endPersonBrief(b);
    };
    const b = new flatbuffers.Builder(256);
    const people = W.PeopleInView.createPeopleVector(b, [person(b, 7n), person(b, 9n)]);
    const homes = W.PeopleInView.createHomesVector(b, [W.HomeBrief.createHomeBrief(b, 5n, 4, 7n)]);
    const world = b.createString("ab");
    const answer = W.PeopleInView.createPeopleInView(b, people, 30_000, 2, 41_000, 1440n, 3, world, homes);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.PeopleInView, answer)));
    if (body.kind !== "people") throw new Error(body.kind);
    const { people: listed, ...told } = body.people;
    expect(listed.map((p) => [p.id, p.x, p.y, p.household])).toEqual([
      [7, 12, 34, 5],
      [9, 12, 34, 5],
    ]);
    expect(told).toEqual({
      inView: 30_000,
      shown: 2,
      living: 41_000,
      minute: 1440,
      epoch: 3,
      worldId: "ab",
      homes: [{ household: 5, living: 4, eldest: 7 }],
    });

    const c = new flatbuffers.Builder(256);
    const list = W.Snapshot.createPeopleVector(c, [person(c, 7n)]);
    W.Snapshot.startSnapshot(c);
    W.Snapshot.addPeople(c, list);
    // From a host before wire 1.127: everybody is listed.
    const older = M.decodeSnapshot(finish(c, W.Snapshot.endSnapshot(c)));
    expect([older.people.length, older.living, older.peopleSampled]).toEqual([1, 1, false]);
    const d = new flatbuffers.Builder(256);
    const few = W.Snapshot.createPeopleVector(d, [person(d, 7n)]);
    W.Snapshot.startSnapshot(d);
    W.Snapshot.addPeople(d, few);
    W.Snapshot.addLiving(d, 41_000);
    W.Snapshot.addPeopleSampled(d, true);
    const cut = M.decodeSnapshot(finish(d, W.Snapshot.endSnapshot(d)));
    expect([cut.people.length, cut.living, cut.peopleSampled]).toEqual([1, 41_000, true]);
  });

  it("decodes how the world keeps up, and a speed not known yet (wire 1.126)", () => {
    const told = (achieved: number, owed: number, words: string) => {
      const b = new flatbuffers.Builder(64);
      const text = b.createString(words);
      const pace = W.Pace.createPace(b, achieved, owed, text);
      W.Snapshot.startSnapshot(b);
      W.Snapshot.addPace(b, pace);
      return M.decodeSnapshot(finish(b, W.Snapshot.endSnapshot(b))).pace;
    };
    expect(told(38.5, 12.5, "behind")).toEqual({
      achievedSpeed: 38.5,
      owedSeconds: 12.5,
      words: "behind",
    });
    expect(told(0, 0, "keeping pace")).toEqual({
      achievedSpeed: null,
      owedSeconds: 0,
      words: "keeping pace",
    });
  });

  it("decodes a band out, who goes with it and where (wire 1.74)", () => {
    const b = new flatbuffers.Builder(256);
    const members = W.BandBrief.createMembersVector(b, [11n, 12n]);
    const words = b.createString("Ada leads 2 of Oakdale to take food from Bo's household at Thornmere");
    W.BandBrief.startBandBrief(b);
    W.BandBrief.addId(b, 3);
    W.BandBrief.addFrom(b, 7n);
    W.BandBrief.addStage(b, 1);
    W.BandBrief.addMembers(b, members);
    W.BandBrief.addTarget(b, W.Vec2.createVec2(b, 120.5, 40));
    W.BandBrief.addWords(b, words);
    const brief = W.BandBrief.endBandBrief(b);
    const list = W.Snapshot.createBandsVector(b, [brief]);
    W.Snapshot.startSnapshot(b);
    W.Snapshot.addBands(b, list);
    const snapshot = M.decodeSnapshot(finish(b, W.Snapshot.endSnapshot(b)));
    expect(snapshot.bands).toEqual([
      {
        id: 3,
        from: 7,
        out: true,
        members: [11, 12],
        x: 120.5,
        y: 40,
        words: "Ada leads 2 of Oakdale to take food from Bo's household at Thornmere",
      },
    ]);
  });

  it("builds a paths query and decodes the worn ground and trails", () => {
    const query = W.Query.getRootAsQuery(bb(M.getPaths()));
    expect(query.bodyType()).toBe(W.QueryBody.GetPaths);

    const b = new flatbuffers.Builder(8192);
    const cells = new Uint8Array(64 * 64);
    cells[5] = 200;
    cells[64 + 1] = 40;
    const wear = W.WornTile.createWearVector(b, cells);
    // Cell 5 is trail (bit 5 of word 0), and cell 100 (bit 36 of word 1).
    const words = new Array<bigint>(64).fill(0n);
    words[0] = 1n << 5n;
    words[1] = 1n << 36n;
    const trail = W.WornTile.createTrailVector(b, words);
    const tile = W.WornTile.createWornTile(b, 9, wear, trail);
    const worn = W.Paths.createWornVector(b, [tile]);
    W.TrailInfo.startPointsVector(b, 2);
    W.Vec2.createVec2(b, 300, 40);
    W.Vec2.createVec2(b, 100, 40);
    const points = b.endVector();
    const info = W.TrailInfo.createTrailInfo(b, points, 0.75, 200);
    const trails = W.Paths.createTrailsVector(b, [info]);
    const paths = W.Paths.createPaths(b, 12n, 4, 64, worn, trails);
    const response = W.Response.createResponse(b, W.ResponseBody.Paths, paths);
    const body = M.decodeResponse(finish(b, response));
    expect(body.kind).toBe("paths");
    if (body.kind !== "paths") return;
    const p = body.paths;
    expect([p.rev, p.tilesX, p.tileCells]).toEqual([12, 4, 64]);
    expect(p.worn).toHaveLength(1);
    expect(p.worn[0]!.index).toBe(9);
    expect(p.worn[0]!.wear[5]).toBe(200);
    expect(p.worn[0]!.wear[65]).toBe(40);
    const trailCells = [...p.worn[0]!.trail.entries()].filter(([, v]) => v === 1).map(([k]) => k);
    expect(trailCells).toEqual([5, 100]);
    expect(p.trails).toEqual([{ points: [[100, 40], [300, 40]], wear: 0.75, lengthM: 200 }]);
  });

  it("builds a markets query and decodes a settlement's market", () => {
    const query = W.Query.getRootAsQuery(bb(M.getMarkets()));
    expect(query.bodyType()).toBe(W.QueryBody.GetMarkets);

    const b = new flatbuffers.Builder(1024);
    const sickle = W.MarketGood.createMarketGood(b, 4, 2, 2, 1.5, 3, 12, 0.6, 0, 11.5, 1);
    const goods = W.MarketInfo.createGoodsVector(b, [sickle]);
    const ada = b.createString("Ada's household");
    const offer = W.OfferInfo.createOfferInfo(b, 7n, ada, 4, 0, 12.25, 2, false);
    const offers = W.MarketInfo.createOffersVector(b, [offer]);
    const text = b.createString("Ada's household sold 1 sickle to Bran's household for 12 kg of grain.");
    const trade = W.TradeInfo.createTradeInfo(b, 1440n, 7n, 9n, 4, 1, 0, 12, false, text, false, 5n);
    const recent = W.MarketInfo.createRecentVector(b, [trade]);
    W.MarketInfo.startHistoryVector(b, 1);
    W.MonthOfTrade.createMonthOfTrade(b, 14, 2, 1.5, 18, 4);
    const history = b.endVector();
    const name = b.createString("Hearth");
    const summary = b.createString("Barter: no good settles most of what is paid; grain settles 60%.");
    const outsiders = b.createString("in year 2 so far: 1 purchase by people of Oakholt");
    const between = W.MarketInfo.createBetweenVector(b, [
      b.createString("With Elmhollow last month: a sickle 4.2 hours here and 3.1 there (30 points apart)"),
    ]);
    const onTheWay = b.createString("On the road to buy here today: 3 people of Oakholt, together");
    const info = W.MarketInfo.createMarketInfo(
      b,
      3n,
      name,
      -1,
      summary,
      2.5,
      30,
      goods,
      offers,
      recent,
      history,
      outsiders,
      between,
      onTheWay,
    );
    const list = W.Markets.createMarketsVector(b, [info]);
    const markets = W.Markets.createMarkets(b, 41n, list);
    const response = W.Response.createResponse(b, W.ResponseBody.Markets, markets);
    const body = M.decodeResponse(finish(b, response));
    expect(body.kind).toBe("markets");
    if (body.kind !== "markets") return;
    expect(body.rev).toBe(41);
    expect(body.markets).toHaveLength(1);
    const m = body.markets[0]!;
    expect([m.settlement, m.settlementName, m.money, m.trades, m.memoryDays]).toEqual([
      3,
      "Hearth",
      -1,
      2.5,
      30,
    ]);
    expect(m.summary).toContain("Barter");
    expect(m.outsiders).toBe("in year 2 so far: 1 purchase by people of Oakholt");
    expect(m.between).toEqual([
      "With Elmhollow last month: a sickle 4.2 hours here and 3.1 there (30 points apart)",
    ]);
    expect(m.onTheWay).toBe("On the road to buy here today: 3 people of Oakholt, together");
    expect(m.goods).toEqual([
      {
        good: 4,
        offered: 2,
        sellers: 2,
        sold: 1.5,
        unmet: 3,
        unmetWorthH: 12,
        acceptance: expect.closeTo(0.6, 5),
        lastPayment: 0,
        lastPrice: 11.5,
        workshops: 1,
      },
    ]);
    expect(m.offers).toEqual([
      { household: 7, householdName: "Ada's household", good: 4, payment: 0, price: 12.25, units: 2, firm: false },
    ]);
    expect(m.recent[0]).toMatchObject({
      minute: 1440,
      seller: 7,
      buyer: 9,
      good: 4,
      from: 5,
      sale: false,
      sellerFirm: false,
    });
    expect(m.recent[0]!.text).toContain("sold 1 sickle");
    expect(m.history).toEqual([{ month: 14, good: 4, trades: 2, units: 1.5, paidH: 18 }]);
  });

  it("builds workshop queries and decodes the workshops and a workshop's page", () => {
    expect(W.Query.getRootAsQuery(bb(M.getFirms())).bodyType()).toBe(W.QueryBody.GetFirms);
    const ask = W.Query.getRootAsQuery(bb(M.getFirm(77)));
    expect(ask.bodyType()).toBe(W.QueryBody.GetFirm);
    expect(Number((ask.body(new W.GetFirm()) as W.GetFirm).id())).toBe(77);

    const brief = (b: flatbuffers.Builder) => {
      const name = b.createString("Wren's sickle workshop");
      const owner = b.createString("Wren's household");
      const place = b.createString("Hearth");
      const why = b.createString("it sold nothing for months");
      const lines = W.FirmBrief.createLinesVector(b, [4]);
      const record = b.createString("Made 3.0 sickles and sold a sickle.");
      return W.FirmBrief.createFirmBrief(b, 77n, name, 7n, owner, 3n, place, 1440n, false, 90_000n, why, lines, 0, record);
    };

    let b = new flatbuffers.Builder(1024);
    const list = W.Firms.createFirmsVector(b, [brief(b)]);
    let response = W.Response.createResponse(b, W.ResponseBody.Firms, W.Firms.createFirms(b, 5n, list));
    const firms = M.decodeResponse(finish(b, response));
    expect(firms.kind).toBe("firms");
    if (firms.kind !== "firms") return;
    expect(firms.rev).toBe(5);
    expect(firms.firms).toEqual([
      {
        id: 77,
        name: "Wren's sickle workshop",
        owner: 7,
        ownerName: "Wren's household",
        settlement: 3,
        settlementName: "Hearth",
        foundedMinute: 1440,
        open: false,
        closedMinute: 90_000,
        closedWhy: "it sold nothing for months",
        lines: [4],
        hiringH: 0,
        record: "Made 3.0 sickles and sold a sickle.",
      },
    ]);

    b = new flatbuffers.Builder(2048);
    const head = brief(b);
    const founder = b.createString("Wren");
    W.FirmInfo.startStoresVector(b, 1);
    W.StoreLine.createStoreLine(b, 4, 2);
    const stores = b.endVector();
    const seller = b.createString("Wren's sickle workshop");
    const offer = W.OfferInfo.createOfferInfo(b, 77n, seller, 4, 0, 12, 2, true);
    const offers = W.FirmInfo.createOffersVector(b, [offer]);
    const wageText = b.createString("Pays 0.90 kg of grain an hour; wants 6 more hours of work before its next review.");
    const wage = W.WageInfo.createWageInfo(b, 12, 0, 0.9, 0.5, 8, 2, wageText, 372, 600);
    W.FirmInfo.startMachinesVector(b, 1);
    W.MachineLine.createMachineLine(b, 7, 2, 1);
    const machines = b.endVector();
    const sold = b.createString("Sold a sickle to Bran's household.");
    const entry = W.BookEntryInfo.createBookEntryInfo(b, 2000n, W.BookKind.Sold, 4, 1, 9n, sold);
    const entries = W.FirmInfo.createEntriesVector(b, [entry]);
    W.MonthStatement.startLinesVector(b, 2);
    W.BookLine.createBookLine(b, 12, 0, W.BookKind.Paid);
    W.BookLine.createBookLine(b, 1, 4, W.BookKind.Sold);
    const lines = b.endVector();
    const statement = W.MonthStatement.createMonthStatement(b, 14, lines, 3, 1.5, 7.5, 2.5, 6);
    const months = W.FirmInfo.createMonthsVector(b, [statement]);
    W.FirmInfo.startFirmInfo(b);
    W.FirmInfo.addBrief(b, head);
    W.FirmInfo.addFounder(b, 21n);
    W.FirmInfo.addFounderName(b, founder);
    W.FirmInfo.addOwnerSinceMinute(b, 1440n);
    W.FirmInfo.addLastSaleMinute(b, 2000n);
    W.FirmInfo.addStores(b, stores);
    W.FirmInfo.addOffers(b, offers);
    W.FirmInfo.addWage(b, wage);
    W.FirmInfo.addEntries(b, entries);
    W.FirmInfo.addMonths(b, months);
    W.FirmInfo.addMachines(b, machines);
    W.FirmInfo.addAtWork(b, 3);
    response = W.Response.createResponse(b, W.ResponseBody.FirmInfo, W.FirmInfo.endFirmInfo(b));
    const page = M.decodeResponse(finish(b, response));
    expect(page.kind).toBe("firm");
    if (page.kind !== "firm") return;
    const f = page.firm;
    expect(f.brief.name).toBe("Wren's sickle workshop");
    expect([f.founder, f.founderName, f.ownerSinceMinute, f.lastSaleMinute]).toEqual([21, "Wren", 1440, 2000]);
    expect(f.stores).toEqual([{ good: 4, kg: 2 }]);
    expect(f.offers).toEqual([
      { household: 77, householdName: "Wren's sickle workshop", good: 4, payment: 0, price: 12, units: 2, firm: true },
    ]);
    expect(f.wage).toMatchObject({ activity: 12, pay: 0, hours: 8, taken: 2 });
    expect(f.wage?.perHour).toBeCloseTo(0.9, 5);
    expect(f.wage?.text).toContain("Pays 0.90 kg of grain");
    expect([f.wage?.bellMinute, f.wage?.shiftMinutes]).toEqual([372, 600]);
    expect(f.machines).toEqual([{ good: 7, units: 1, crew: 2 }]);
    expect(f.atWork).toBe(3);
    expect(f.entries).toEqual([
      { minute: 2000, kind: "sold", good: 4, amount: 1, other: 9, text: "Sold a sickle to Bran's household." },
    ]);
    expect(f.months).toEqual([
      {
        month: 14,
        lines: [
          { kind: "sold", good: 4, amount: 1 },
          { kind: "paid", good: 0, amount: 12 },
        ],
        ownerH: 3,
        hiredH: 1.5,
        incomeH: 7.5,
        costsH: 2.5,
        stockH: 6,
      },
    ]);

    // A workshop that never sold says so; one with no wage has none.
    b = new flatbuffers.Builder(512);
    const bare = brief(b);
    W.FirmInfo.startFirmInfo(b);
    W.FirmInfo.addBrief(b, bare);
    response = W.Response.createResponse(b, W.ResponseBody.FirmInfo, W.FirmInfo.endFirmInfo(b));
    const fresh = M.decodeResponse(finish(b, response));
    if (fresh.kind !== "firm") throw new Error("expected a workshop");
    expect([fresh.firm.lastSaleMinute, fresh.firm.wage, fresh.firm.entries]).toEqual([-1, null, []]);
    expect([fresh.firm.machines, fresh.firm.atWork]).toEqual([[], 0]);
  });

  it("decodes chronicle links to people, settlements and workshops", () => {
    const b = new flatbuffers.Builder(512);
    const span = (kind: W.SpanKind, text: string, id: bigint) =>
      W.Span.createSpan(b, kind, b.createString(text), id);
    const spans = W.ChronicleEntry.createSpansVector(b, [
      span(W.SpanKind.Person, "Wren", 21n),
      span(W.SpanKind.Text, " set up ", 0n),
      span(W.SpanKind.Firm, "Wren's sickle workshop", 77n),
    ]);
    W.ChronicleEntry.startChronicleEntry(b);
    W.ChronicleEntry.addSeq(b, 4n);
    W.ChronicleEntry.addMinute(b, 1440n);
    W.ChronicleEntry.addSpans(b, spans);
    const entry = W.ChronicleEntry.endChronicleEntry(b);
    // Wire 1.65: an entry that tells of an outbreak links to its page, and says where.
    const outbreakSpans = W.ChronicleEntry.createSpansVector(b, [span(W.SpanKind.Text, "An outbreak", 0n)]);
    W.ChronicleEntry.startChronicleEntry(b);
    W.ChronicleEntry.addSeq(b, 5n);
    W.ChronicleEntry.addMinute(b, 2880n);
    W.ChronicleEntry.addSpans(b, outbreakSpans);
    W.ChronicleEntry.addIncidentKind(b, 3);
    W.ChronicleEntry.addIncident(b, 2);
    W.ChronicleEntry.addAt(b, W.Vec2.createVec2(b, 120, 340));
    const linked = W.ChronicleEntry.endChronicleEntry(b);
    const entries = W.Chronicle.createEntriesVector(b, [entry, linked]);
    const response = W.Response.createResponse(
      b,
      W.ResponseBody.Chronicle,
      W.Chronicle.createChronicle(b, entries, 5n),
    );
    const body = M.decodeResponse(finish(b, response));
    if (body.kind !== "chronicle") throw new Error("expected the chronicle");
    expect(body.entries[0]!.spans.map((x) => [x.kind, x.id])).toEqual([
      ["person", 21],
      ["text", 0],
      ["firm", 77],
    ]);
    expect([body.entries[0]!.link, body.entries[0]!.at]).toEqual([null, null]);
    expect([body.entries[1]!.link, body.entries[1]!.at]).toEqual([{ kind: 3, id: 2 }, [120, 340]]);
  });

  it("builds a buildings query and decodes the buildings", () => {
    const query = W.Query.getRootAsQuery(bb(M.getBuildings()));
    expect(query.bodyType()).toBe(W.QueryBody.GetBuildings);

    const b = new flatbuffers.Builder(512);
    const program = b.createString("Hut");
    const stageName = b.createString("walls");
    const status = b.createString("walls going up, 40% done");
    // Struct vectors are written back to front.
    const firmName = b.createString("Wren's sickle workshop");
    const symptoms = b.createString("the thatch leaks");
    const upkeep = b.createString("mending the covering, 40% done");
    const style = b.createString("roof pitched 49°, walls 1.9 m to the eaves, after Bo's hut");
    const fireWords = b.createString("fully involved since 02:15, set alight by the observer (one recorded influence)");
    const site = b.createString("chosen over 5 others: 34 hours less walking and levelling over 5 years than the next best");
    const gas = b.createString("Gas: 1 burner on Ada's main; lit until 22:40");
    const records = b.createString("Records: laying out by cord and stake, by Nell");
    const current = b.createString("Current: 0.2 kW from Ada's station; lit until 22:40");
    const group = W.GroupInfo.createGroupInfo(
      b,
      0x0700,
      b.createString("covering"),
      0.9,
      0.4,
      W.GroupState.Symptom,
      1_440n,
      2_880n,
    );
    const groups = W.BuildingInfo.createGroupsVector(b, [group]);
    W.BuildingInfo.startOutlineVector(b, 2);
    W.Vec2.createVec2(b, 100, 203);
    W.Vec2.createVec2(b, 103, 200);
    const outline = b.endVector();
    W.BuildingInfo.startPostsVector(b, 1);
    W.Vec2.createVec2(b, 103.1, 200);
    const posts = b.endVector();
    W.BuildingInfo.startBuildingInfo(b);
    W.BuildingInfo.addId(b, 61n);
    W.BuildingInfo.addHousehold(b, 7n);
    W.BuildingInfo.addSettlement(b, 3n);
    W.BuildingInfo.addProgram(b, program);
    W.BuildingInfo.addCentre(b, W.Vec2.createVec2(b, 100, 200));
    W.BuildingInfo.addRadiusM(b, 3);
    W.BuildingInfo.addRoofRadiusM(b, 3.5);
    W.BuildingInfo.addDoor(b, W.Vec2.createVec2(b, 103, 200));
    W.BuildingInfo.addDoorDir(b, 0.5);
    W.BuildingInfo.addStage(b, 2);
    W.BuildingInfo.addStageName(b, stageName);
    W.BuildingInfo.addProgress(b, 0.4);
    W.BuildingInfo.addOutline(b, outline);
    W.BuildingInfo.addPosts(b, posts);
    W.BuildingInfo.addPlotMin(b, W.Vec2.createVec2(b, 96.5, 196.5));
    W.BuildingInfo.addPlotSize(b, W.Vec2.createVec2(b, 7, 7));
    W.BuildingInfo.addFloorM2(b, 28.25);
    W.BuildingInfo.addSleeps(b, 4);
    W.BuildingInfo.addStartedMinute(b, 86_400n);
    W.BuildingInfo.addStatus(b, status);
    W.BuildingInfo.addFirm(b, 41n);
    W.BuildingInfo.addFirmName(b, firmName);
    W.BuildingInfo.addState(b, W.BuildingState.Damaged);
    W.BuildingInfo.addSymptoms(b, symptoms);
    W.BuildingInfo.addLeak(b, 0.25);
    W.BuildingInfo.addGroups(b, groups);
    W.BuildingInfo.addUpkeep(b, upkeep);
    W.BuildingInfo.addStyle(b, style);
    W.BuildingInfo.addStyleFrom(b, 12n);
    W.BuildingInfo.addFire(b, 2);
    W.BuildingInfo.addFireId(b, 3);
    W.BuildingInfo.addFireWords(b, fireWords);
    W.BuildingInfo.addSite(b, site);
    W.BuildingInfo.addGas(b, gas);
    W.BuildingInfo.addRecords(b, records);
    W.BuildingInfo.addWire(b, current);
    const info = W.BuildingInfo.endBuildingInfo(b);
    const list = W.Buildings.createBuildingsVector(b, [info]);
    const buildings = W.Buildings.createBuildings(b, 77n, list);
    const response = W.Response.createResponse(b, W.ResponseBody.Buildings, buildings);
    const body = M.decodeResponse(finish(b, response));
    expect(body).toEqual({
      kind: "buildings",
      rev: 77,
      buildings: [
        {
          id: 61,
          household: 7,
          settlement: 3,
          program: "Hut",
          x: 100,
          y: 200,
          radiusM: 3,
          roofRadiusM: 3.5,
          door: [103, 200],
          doorDir: 0.5,
          stage: 2,
          stageName: "walls",
          progress: expect.closeTo(0.4, 6),
          roofed: false,
          outline: [
            [103, 200],
            [100, 203],
          ],
          posts: [[expect.closeTo(103.1, 4), 200]],
          plot: { x: 96.5, y: 196.5, w: 7, h: 7 },
          floorM2: 28.25,
          sleeps: 4,
          startedMinute: 86_400,
          status: "walls going up, 40% done",
          grammar: "",
          purpose: "",
          size: [0, 0],
          angle: 0,
          storeys: 0,
          bays: 0,
          loftBays: 0,
          roofOutline: [],
          ridge: [],
          apexM: 0,
          floorByUse: [],
          storageKg: [],
          workPlaces: 0,
          storedKg: [],
          stored: "",
          firm: 41,
          firmName: "Wren's sickle workshop",
          state: "damaged",
          symptoms: "the thatch leaks",
          leak: 0.25,
          groups: [
            {
              id: 0x0700,
              kind: "covering",
              quality: expect.closeTo(0.9, 6),
              loss: expect.closeTo(0.4, 6),
              state: "symptom",
              installedMinute: 1_440,
              repairedMinute: 2_880,
            },
          ],
          upkeep: "mending the covering, 40% done",
          style: "roof pitched 49°, walls 1.9 m to the eaves, after Bo's hut",
          styleFrom: 12,
          fire: "involved",
          fireId: 3,
          fireWords: "fully involved since 02:15, set alight by the observer (one recorded influence)",
          site: "chosen over 5 others: 34 hours less walking and levelling over 5 years than the next best",
          gas: "Gas: 1 burner on Ada's main; lit until 22:40",
          records: "Records: laying out by cord and stake, by Nell",
          wire: "Current: 0.2 kW from Ada's station; lit until 22:40",
          road: "",
          walls: "",
          machines: "",
          works: false,
        },
      ],
    });
  });

  it("decodes a field from a kernel before wire 1.115 as offering no hire", () => {
    const b = new flatbuffers.Builder(64);
    W.FieldInfo.startFieldInfo(b);
    W.FieldInfo.addId(b, 5n);
    const field = W.FieldInfo.endFieldInfo(b);
    const list = W.Fields.createFieldsVector(b, [field]);
    const fields = W.Fields.createFields(b, 1n, list);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Fields, fields)));
    if (body.kind !== "fields") throw new Error(body.kind);
    const f = body.fields[0]!;
    expect([f.hireTask, f.hireHours, f.hireKgPerHour, f.hireGood]).toEqual([0, 0, 0, -1]);
  });

  it("builds a fields query and decodes the fields", () => {
    const query = W.Query.getRootAsQuery(bb(M.getFields()));
    expect(query.bodyType()).toBe(W.QueryBody.GetFields);

    const b = new flatbuffers.Builder(256);
    const status = b.createString("growing; ripe in about 20 days");
    W.FieldInfo.startFieldInfo(b);
    W.FieldInfo.addId(b, 41n);
    W.FieldInfo.addHousehold(b, 7n);
    W.FieldInfo.addSettlement(b, 3n);
    W.FieldInfo.addMin(b, W.Vec2.createVec2(b, 100, 250));
    W.FieldInfo.addSize(b, W.Vec2.createVec2(b, 50, 50));
    W.FieldInfo.addStage(b, W.FieldStage.Sown);
    W.FieldInfo.addStageSinceMinute(b, 129_600n);
    W.FieldInfo.addProgress(b, 0.5);
    W.FieldInfo.addExpectedKg(b, 220);
    W.FieldInfo.addHarvests(b, 1);
    W.FieldInfo.addStatus(b, status);
    W.FieldInfo.addHolder(b, 8n);
    W.FieldInfo.addLeaseUntilMinute(b, 700_000n);
    W.FieldInfo.addLeaseShare(b, 0.25);
    W.FieldInfo.addWaterHad(b, 0.75);
    W.FieldInfo.addSoilWater(b, 0.5);
    W.FieldInfo.addHireTask(b, W.HiredTask.Reap);
    W.FieldInfo.addHireHours(b, 12.5);
    W.FieldInfo.addHireKgPerHour(b, 0.75);
    W.FieldInfo.addHireGood(b, 2);
    W.FieldInfo.addSheavesKg(b, 400);
    W.FieldInfo.addHomeKg(b, 150);
    const field = W.FieldInfo.endFieldInfo(b);
    const list = W.Fields.createFieldsVector(b, [field]);
    const fields = W.Fields.createFields(b, 99n, list);
    const response = W.Response.createResponse(b, W.ResponseBody.Fields, fields);
    const body = M.decodeResponse(finish(b, response));
    expect(body).toEqual({
      kind: "fields",
      rev: 99,
      fields: [
        {
          id: 41,
          household: 7,
          settlement: 3,
          x: 100,
          y: 250,
          w: 50,
          h: 50,
          crop: 0,
          stage: "sown",
          stageSinceMinute: 129_600,
          progress: 0.5,
          newGround: false,
          woodland: false,
          ripe: false,
          expectedKg: 220,
          sheavesKg: 400,
          harvests: 1,
          status: "growing; ripe in about 20 days",
          holder: 8,
          holderSettlement: 0,
          leaseUntilMinute: 700_000,
          leaseShare: 0.25,
          // Wire 1.24: the water its crop has had, and its root zone's.
          waterHad: 0.75,
          soilWater: 0.5,
          // Wire 1.115: the reaping its household would hire for it now.
          hireTask: 1,
          hireHours: 12.5,
          hireKgPerHour: 0.75,
          hireGood: 2,
          // Wire 1.116: of its sheaves, those carried home.
          homeKg: 150,
        },
      ],
    });
  });

  it("builds the wealth query and decodes each settlement's measures", () => {
    expect(W.Query.getRootAsQuery(bb(M.getWealth())).bodyType()).toBe(W.QueryBody.GetWealth);
    const b = new flatbuffers.Builder(512);
    const spread = (year: bigint, gini: number) => {
      W.WealthSpread.startWealthSpread(b);
      W.WealthSpread.addYear(b, year);
      W.WealthSpread.addHouseholds(b, 2);
      W.WealthSpread.addPeople(b, 7);
      W.WealthSpread.addGiniGoods(b, gini);
      W.WealthSpread.addTopTenthGoods(b, 0.25);
      W.WealthSpread.addHoldingNone(b, 1);
      W.WealthSpread.addCommonHa(b, 1.5);
      W.WealthSpread.addRoofedM2PerHouse(b, 41.5);
      W.WealthSpread.addStorageKgPerHouse(b, 4150);
      return W.WealthSpread.endWealthSpread(b);
    };
    const now = spread(3n, 0.5);
    const name = b.createString("Wren's household");
    const household = W.HouseholdWealth.createHouseholdWealth(b, 9n, name, 4, 0, 0.75, 0, 0.25, 120, 24, 39, 6400);
    const households = W.SettlementWealth.createHouseholdsVector(b, [household]);
    const history = W.SettlementWealth.createHistoryVector(b, [spread(1n, 0.25), spread(2n, 0.5)]);
    const place = b.createString("Alderford");
    const loans = W.SettlementWealth.createLoansVector(b, [
      b.createString("Wren's household owes Mira's household 40 kg of grain, lent on 3 May of year 2, due on 9 September of year 2"),
    ]);
    // Wire 1.118: its people a year.
    const peopleYears = W.SettlementWealth.createPeopleYearsVector(b, [
      W.PeopleYear.createPeopleYear(b, 1n, 87_000n, 30, 2, 1, 0, 0, 31),
      W.PeopleYear.createPeopleYear(b, 2n, 525_600n, 31, 3, 2, 4, 1, 35),
    ]);
    // Wire 1.121: its travel, this year so far.
    const group = W.TravelGroup.createTravelGroup(b, b.createString("farming households"), 40, 52.5, b.createString("45–60 min"));
    const farm = W.TravelTally.createTravelTally(b, b.createString("farm"), 30, 1200, 30);
    const foot = W.TravelTally.createTravelTally(b, b.createString("on foot"), 61, 2100, 52.5);
    const travel = W.SettlementWealth.createTravelVector(b, [
      W.TravelYear.createTravelYear(
        b,
        3n,
        40,
        52.5,
        W.TravelYear.createGroupsVector(b, [group]),
        W.TravelYear.createPurposesVector(b, [farm]),
        W.TravelYear.createModesVector(b, [foot]),
        2,
        3.5,
      ),
    ]);
    W.SettlementWealth.startSettlementWealth(b);
    W.SettlementWealth.addSettlement(b, 3n);
    W.SettlementWealth.addName(b, place);
    W.SettlementWealth.addNow(b, now);
    W.SettlementWealth.addHouseholds(b, households);
    W.SettlementWealth.addHistory(b, history);
    W.SettlementWealth.addLoans(b, loans);
    W.SettlementWealth.addPeopleYears(b, peopleYears);
    W.SettlementWealth.addTravel(b, travel);
    const settlement = W.SettlementWealth.endSettlementWealth(b);
    const regime = b.createString("Village fields");
    const list = W.Wealth.createSettlementsVector(b, [settlement]);
    const wealth = W.Wealth.createWealth(b, 5n, regime, list);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Wealth, wealth)));
    expect(body.kind).toBe("wealth");
    if (body.kind !== "wealth") return;
    expect(body.wealth.rev).toBe(5);
    expect(body.wealth.regimeName).toBe("Village fields");
    const s = body.wealth.settlements[0]!;
    expect([s.settlement, s.name]).toEqual([3, "Alderford"]);
    expect(s.loans).toEqual([
      "Wren's household owes Mira's household 40 kg of grain, lent on 3 May of year 2, due on 9 September of year 2",
    ]);
    expect(s.now).toMatchObject({ year: 3, households: 2, people: 7, giniGoods: 0.5, holdingNone: 1 });
    expect(s.now?.commonHa).toBe(1.5);
    expect([s.now?.roofedM2PerHouse, s.now?.storageKgPerHouse]).toEqual([41.5, 4150]);
    expect(s.history.map((y) => [y.year, y.giniGoods])).toEqual([
      [1, 0.25],
      [2, 0.5],
    ]);
    expect(s.peopleYears).toEqual([
      { year: 1, fromMinute: 87_000, start: 30, born: 2, died: 1, came: 0, went: 0, end: 31 },
      { year: 2, fromMinute: 525_600, start: 31, born: 3, died: 2, came: 4, went: 1, end: 35 },
    ]);
    expect(s.travel).toEqual([
      {
        year: 3,
        days: 40,
        minutesADay: 52.5,
        groups: [{ name: "farming households", days: 40, minutesADay: 52.5, median: "45–60 min" }],
        purposes: [{ name: "farm", trips: 30, minutes: 1200, minutesADay: 30 }],
        modes: [{ name: "on foot", trips: 61, minutes: 2100, minutesADay: 52.5 }],
        waits: 2,
        waitedMin: 3.5,
      },
    ]);
    expect(s.households).toEqual([
      {
        household: 9,
        name: "Wren's household",
        members: 4,
        heldHa: 0,
        workedHa: 0.75,
        letHa: 0,
        rentedHa: 0.25,
        goodsH: 120,
        floorM2: 24,
        roofedM2: 39,
        storageKg: 6400,
      },
    ]);
  });

  it("builds the knowledge query and decodes what each settlement knows", () => {
    expect(W.Query.getRootAsQuery(bb(M.getKnowledge())).bodyType()).toBe(W.QueryBody.GetKnowledge);
    const b = new flatbuffers.Builder(512);
    const ref = (id: bigint, name: string, age: number) =>
      W.PersonRef.createPersonRef(b, id, b.createString(name), age);
    const knowers = W.TechniqueHere.createKnowersVector(b, [ref(7n, "Wren", 61.5)]);
    const learners = W.TechniqueHere.createLearnersVector(b, [ref(9n, "Ash", 15.2)]);
    const heard = W.TechniqueHere.createHeardVector(b, []);
    const status = b.createString("known by one, Wren, aged 61; one learning");
    const history = W.TechniqueHere.createHistoryVector(b, [b.createString("Year 1: brought by Wren.")]);
    const trust = b.createString("1 building gave way lately in 12 building-years: built 1.9 times as strong");
    const here = W.TechniqueHere.createTechniqueHere(
      b,
      2,
      true,
      knowers,
      learners,
      heard,
      1,
      status,
      history,
      1.9,
      trust,
    );
    const techniques = W.SettlementKnowledge.createTechniquesVector(b, [here]);
    const settlement = W.SettlementKnowledge.createSettlementKnowledge(
      b,
      3n,
      b.createString("Alderford"),
      techniques,
    );
    const list = W.Knowledge.createSettlementsVector(b, [settlement]);
    const knowledge = W.Knowledge.createKnowledge(b, 11n, list);
    const body = M.decodeResponse(
      finish(b, W.Response.createResponse(b, W.ResponseBody.Knowledge, knowledge)),
    );
    expect(body.kind).toBe("knowledge");
    if (body.kind !== "knowledge") return;
    expect(body.knowledge.rev).toBe(11);
    const s = body.knowledge.settlements[0]!;
    expect([s.settlement, s.name]).toEqual([3, "Alderford"]);
    const t = s.techniques[0]!;
    expect(t).toMatchObject({
      technique: 2,
      known: true,
      practisedLastYear: 1,
      status: "known by one, Wren, aged 61; one learning",
      history: ["Year 1: brought by Wren."],
      heard: [],
      trust: "1 building gave way lately in 12 building-years: built 1.9 times as strong",
    });
    expect(t.caution).toBeCloseTo(1.9, 5);
    expect(t.knowers).toEqual([{ id: 7, name: "Wren", ageYears: 61.5 }]);
    expect(t.learners.map((p) => p.name)).toEqual(["Ash"]);
  });

  it("decodes the deposits and builds the command that lays one down", () => {
    const b = new flatbuffers.Builder(256);
    const knownBy = W.DepositInfo.createKnownByVector(b, [12n]);
    const finds = W.DepositInfo.createFindsVector(b, [b.createString("found by Ash of Alderford in year 3")]);
    const info = W.DepositInfo.createDepositInfo(b, 431n, 1, 2366.5, 3355.25, 12, true, 0, 1.2, 0.6, 0, 125, knownBy, finds, 974875);
    const list = W.Deposits.createDepositsVector(b, [info]);
    const deposits = W.Deposits.createDeposits(b, 77n, list);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Deposits, deposits)));
    expect(body.kind).toBe("deposits");
    if (body.kind !== "deposits") return;
    expect(body.deposits.rev).toBe(77);
    expect(body.deposits.deposits).toEqual([
      {
        id: 431,
        good: 1,
        x: 2366.5,
        y: 3355.25,
        radiusM: 12,
        exposed: true,
        coverM: 0,
        thicknessM: expect.closeTo(1.2, 5) as number,
        quality: expect.closeTo(0.6, 5) as number,
        leftKg: 0,
        takenKg: 125,
        removedKg: 974875,
        knownBy: [12],
        finds: ["found by Ash of Alderford in year 3"],
      },
    ]);
    const bytes = M.placeDeposit(10, 20, "core:good/clay", 10, false);
    const command = W.Command.getRootAsCommand(new flatbuffers.ByteBuffer(bytes));
    expect(command.bodyType()).toBe(W.CommandBody.PlaceDeposit);
    const place = command.body(new W.PlaceDeposit()) as W.PlaceDeposit;
    expect([place.at()?.x(), place.at()?.y(), place.good(), place.radiusM(), place.exposed()]).toEqual([
      10,
      20,
      "core:good/clay",
      10,
      false,
    ]);
  });

  it("decodes an irrigation ditch's line and whether its intake is open (wire 1.73)", () => {
    const b = new flatbuffers.Builder(256);
    const words = b.createString("Ada's household's irrigation ditch");
    W.EarthworkInfo.startEarthworkInfo(b);
    W.EarthworkInfo.addId(b, 61n);
    W.EarthworkInfo.addKind(b, 4);
    W.EarthworkInfo.addX(b, 10);
    W.EarthworkInfo.addY(b, 20);
    W.EarthworkInfo.addW(b, 2);
    W.EarthworkInfo.addH(b, 2);
    W.EarthworkInfo.addCutM3(b, 36);
    W.EarthworkInfo.addDone(b, 1);
    W.EarthworkInfo.addHousehold(b, 7n);
    W.EarthworkInfo.addWords(b, words);
    W.EarthworkInfo.addDitchA(b, W.Vec2.createVec2(b, 11, 21));
    W.EarthworkInfo.addDitchB(b, W.Vec2.createVec2(b, 111, 71));
    W.EarthworkInfo.addDitchOpen(b, true);
    const info = W.EarthworkInfo.endEarthworkInfo(b);
    const works = W.Earthworks.createWorksVector(b, [info]);
    W.Earthworks.startTilesVector(b, 0);
    const tiles = b.endVector();
    const earthworks = W.Earthworks.createEarthworks(b, 3n, works, 64, 16, tiles);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Earthworks, earthworks)));
    expect(body.kind).toBe("earthworks");
    if (body.kind !== "earthworks") return;
    const w = body.earthworks.works[0];
    expect(w?.kind).toBe(4);
    expect(w?.bank).toBeUndefined();
    expect(w?.ditch).toEqual({ ax: 11, ay: 21, bx: 111, by: 71, open: true });
  });

  it("decodes a stretch of an enclosure's palisade: its ends, place, state and gate (wire 1.75)", () => {
    const b = new flatbuffers.Builder(256);
    const words = b.createString("a stretch of the palisade round Ash, 19 m: a gate, shut");
    W.EarthworkInfo.startEarthworkInfo(b);
    W.EarthworkInfo.addId(b, 71n);
    W.EarthworkInfo.addKind(b, 5);
    W.EarthworkInfo.addX(b, 10);
    W.EarthworkInfo.addY(b, 20);
    W.EarthworkInfo.addW(b, 15);
    W.EarthworkInfo.addH(b, 12);
    W.EarthworkInfo.addDone(b, 1);
    W.EarthworkInfo.addWords(b, words);
    W.EarthworkInfo.addSectorA(b, W.Vec2.createVec2(b, 10, 32));
    W.EarthworkInfo.addSectorB(b, W.Vec2.createVec2(b, 25, 20));
    W.EarthworkInfo.addSectorIndex(b, 3);
    W.EarthworkInfo.addSectorState(b, 1);
    W.EarthworkInfo.addSectorGate(b, 2);
    const info = W.EarthworkInfo.endEarthworkInfo(b);
    const works = W.Earthworks.createWorksVector(b, [info]);
    W.Earthworks.startTilesVector(b, 0);
    const tiles = b.endVector();
    const earthworks = W.Earthworks.createEarthworks(b, 3n, works, 64, 16, tiles);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Earthworks, earthworks)));
    expect(body.kind).toBe("earthworks");
    if (body.kind !== "earthworks") return;
    const w = body.earthworks.works[0];
    expect(w?.kind).toBe(5);
    expect(w?.ditch).toBeUndefined();
    expect(w?.sector).toEqual({ ax: 10, ay: 32, bx: 25, by: 20, index: 3, state: 1, gate: 2 });
  });

  it("decodes the earthworks with the ground tiles they changed, and builds their query", () => {
    const b = new flatbuffers.Builder(256);
    const words = b.createString("the plot of Ada's hut, being levelled: 40% of 6.4 m³ cut and filled");
    W.EarthworkInfo.startEarthworkInfo(b);
    W.EarthworkInfo.addId(b, 51n);
    W.EarthworkInfo.addKind(b, 0);
    W.EarthworkInfo.addX(b, 100);
    W.EarthworkInfo.addY(b, 200);
    W.EarthworkInfo.addW(b, 6);
    W.EarthworkInfo.addH(b, 6);
    W.EarthworkInfo.addLevelM(b, 42.25);
    W.EarthworkInfo.addSideRun(b, 1.5);
    W.EarthworkInfo.addCutM3(b, 6.5);
    W.EarthworkInfo.addDone(b, 0.5);
    W.EarthworkInfo.addHousehold(b, 7n);
    W.EarthworkInfo.addPlot(b, 9n);
    W.EarthworkInfo.addBuilding(b, 11n);
    W.EarthworkInfo.addWords(b, words);
    W.EarthworkInfo.addDeposit(b, 0n);
    const info = W.EarthworkInfo.endEarthworkInfo(b);
    const works = W.Earthworks.createWorksVector(b, [info]);
    // Structs in a vector go in last first.
    W.Earthworks.startTilesVector(b, 2);
    W.GroundTileRev.createGroundTileRev(b, 17, 2);
    W.GroundTileRev.createGroundTileRev(b, 16, 5);
    const tiles = b.endVector();
    const earthworks = W.Earthworks.createEarthworks(b, 88n, works, 64, 16, tiles);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Earthworks, earthworks)));
    expect(body.kind).toBe("earthworks");
    if (body.kind !== "earthworks") return;
    expect(body.earthworks).toEqual({
      rev: 88,
      works: [
        {
          id: 51,
          kind: 0,
          x: 100,
          y: 200,
          w: 6,
          h: 6,
          levelM: 42.25,
          sideRun: 1.5,
          cutM3: 6.5,
          done: 0.5,
          household: 7,
          plot: 9,
          building: 11,
          words: "the plot of Ada's hut, being levelled: 40% of 6.4 m³ cut and filled",
          deposit: 0,
        },
      ],
      tileCells: 64,
      tilesX: 16,
      tiles: [
        { index: 16, rev: 5 },
        { index: 17, rev: 2 },
      ],
    });
    const query = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getEarthworks()));
    expect(query.bodyType()).toBe(W.QueryBody.GetEarthworks);
  });

  it("decodes the crossings over water, and builds their query", () => {
    const b = new flatbuffers.Builder(256);
    const system = b.createString("Log footbridge");
    const words = b.createString("Ada's household's log footbridge, being built: 25% of 72 hours of work");
    const info = W.CrossingInfo.createCrossingInfo(
      b,
      61n,
      system,
      100,
      200,
      116,
      200,
      2.5,
      2,
      20,
      0,
      72,
      18,
      0,
      0,
      0,
      0,
      7n,
      words,
      4.5,
    );
    const list = W.Crossings.createCrossingsVector(b, [info]);
    const crossings = W.Crossings.createCrossings(b, 91n, list);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Crossings, crossings)));
    expect(body.kind).toBe("crossings");
    if (body.kind !== "crossings") return;
    expect(body.crossings).toEqual({
      rev: 91,
      crossings: [
        {
          id: 61,
          system: "Log footbridge",
          ax: 100,
          ay: 200,
          bx: 116,
          by: 200,
          spanM: 2.5,
          members: 2,
          diameterCm: 20,
          state: 0,
          labourH: 72,
          workH: 18,
          quality: 0,
          loss: 0,
          margin: 0,
          ownerKind: 0,
          owner: 7,
          words: "Ada's household's log footbridge, being built: 25% of 72 hours of work",
          lengthM: 4.5,
        },
      ],
    });
    const query = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getCrossings()));
    expect(query.bodyType()).toBe(W.QueryBody.GetCrossings);
  });

  it("decodes the vehicles, an engine on its run among them (wire 1.101)", () => {
    const b = new flatbuffers.Builder(256);
    const name = b.createString("Locomotive");
    const owner = b.createString("Ada's household");
    const words = b.createString(
      "Ada's household's locomotive, made in year 3; running home with a wagon, 380 kg aboard",
    );
    const engine = W.VehicleInfo.createVehicleInfo(b, 71n, 3, name, 7n, owner, 12, 34, 1, 0, 0n, 0, words, 2, true);
    const list = W.Vehicles.createVehiclesVector(b, [engine]);
    const vehicles = W.Vehicles.createVehicles(b, 9n, list);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Vehicles, vehicles)));
    expect(body).toEqual({
      kind: "vehicles",
      vehicles: {
        rev: 9,
        vehicles: [
          {
            id: 71,
            mode: 3,
            name: "Locomotive",
            owner: 7,
            ownerName: "Ada's household",
            x: 12,
            y: 34,
            made: 1,
            wear: 0,
            outWith: 0,
            loadKg: 0,
            words: "Ada's household's locomotive, made in year 3; running home with a wagon, 380 kg aboard",
            run: 2,
            powered: true,
          },
        ],
      },
    });
  });

  it("decodes the ways people worked on, and builds their query", () => {
    const b = new flatbuffers.Builder(256);
    const points = W.WaySegmentInfo.createPointsVector(b, [4, 4, 76, 4]);
    const surface = b.createString("cleared ground");
    const keeper = b.createString("Ada's household");
    const segment = W.WaySegmentInfo.createWaySegmentInfo(b, points, 4, 1.5, 1.5, surface, 0.8, 0.05, keeper);
    const segments = W.WayInfo.createSegmentsVector(b, [segment]);
    const rankName = b.createString("lane");
    const words = b.createString("Lane of 72 m, 1.5 m wide at most; begun in year 1.");
    const info = W.WayInfo.createWayInfo(b, 61n, 0, rankName, 1, 3, segments, words, 0, 0, 1, false, 0, 0, 0, 0);
    // Wire 1.100: a line of track, its gauge, grade and share laid; wire 1.102, its stations open,
    // two trains a day, a fare of 0.6 kg, 14 rides and 380 kg brought a day.
    const trackWords = b.createString(
      "Wagonway of 120 m, gauge 1.0 m, graded to 1 in 300 at its steepest, 40% laid; begun in year 2.",
    );
    const trackName = b.createString("lane");
    const noSegments = W.WayInfo.createSegmentsVector(b, []);
    const line = W.WayInfo.createWayInfo(b, 62n, 0, trackName, 4, 0, noSegments, trackWords, 1, 0.003, 0.4, true, 2, 0.6, 14, 380);
    const list = W.Ways.createWaysVector(b, [info, line]);
    // Wire 1.103: a gas main half laid, and a street lamp burning.
    const mainPoints = W.GasMainInfo.createPointsVector(b, [10, 10, 70, 10]);
    const mainWords = b.createString("Gas main of 60 m from Ada's gasworks, 50% laid.");
    const main = W.GasMainInfo.createGasMainInfo(b, 81n, 7n, mainPoints, 60, 0.5, 1, false, 1, 0, mainWords);
    const mains = W.Ways.createMainsVector(b, [main]);
    const lampWords = b.createString("Street lamp of Ashford, set by its law to light the streets; burning until 05:42.");
    const lamp = W.StreetLampInfo.createStreetLampInfo(b, 30, 12, true, lampWords);
    const lamps = W.Ways.createLampsVector(b, [lamp]);
    // Wire 1.107: a line of current a quarter strung.
    const currentPoints = W.CurrentLineInfo.createPointsVector(b, [10, 20, 50, 20]);
    const currentWords = b.createString("Line of current of 40 m from Ada's station, 25% strung.");
    const current = W.CurrentLineInfo.createCurrentLineInfo(b, 91n, 7n, currentPoints, 40, 0.25, 6, false, 0, 0, currentWords, false);
    // Wire 1.108: a telegraph wire, strung.
    const wirePoints = W.CurrentLineInfo.createPointsVector(b, [10, 30, 90, 30]);
    const wireWords = b.createString("Telegraph wire of 80 m from Ada's office to Bran's at Elmhollow, strung.");
    const telegraph = W.CurrentLineInfo.createCurrentLineInfo(b, 92n, 7n, wirePoints, 80, 1, 0, false, 0, 0, wireWords, true);
    const currents = W.Ways.createCurrentsVector(b, [current, telegraph]);
    const ways = W.Ways.createWays(b, 5n, list, mains, lamps, currents);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Ways, ways)));
    expect(body.kind).toBe("ways");
    if (body.kind !== "ways") return;
    expect(body.ways).toEqual({
      rev: 5,
      ways: [
        {
          id: 61,
          rank: 0,
          rankName: "lane",
          modes: 1,
          tripsADay: 3,
          segments: [
            {
              points: [
                [4, 4],
                [76, 4],
              ],
              corridorM: 4,
              builtM: 1.5,
              usableM: 1.5,
              surface: "cleared ground",
              condition: expect.closeTo(0.8, 5) as number,
              grade: expect.closeTo(0.05, 5) as number,
              keeper: "Ada's household",
            },
          ],
          words: "Lane of 72 m, 1.5 m wide at most; begun in year 1.",
          gaugeM: 0,
          ruling: 0,
          laid: 1,
          stations: false,
          runsADay: 0,
          fareKg: 0,
          riders: 0,
          freightKgDay: 0,
        },
        {
          id: 62,
          rank: 0,
          rankName: "lane",
          modes: 4,
          tripsADay: 0,
          segments: [],
          words: "Wagonway of 120 m, gauge 1.0 m, graded to 1 in 300 at its steepest, 40% laid; begun in year 2.",
          gaugeM: 1,
          ruling: expect.closeTo(0.003, 6) as number,
          laid: expect.closeTo(0.4, 6) as number,
          stations: true,
          runsADay: 2,
          fareKg: expect.closeTo(0.6, 6) as number,
          riders: 14,
          freightKgDay: 380,
        },
      ],
      mains: [
        {
          id: 81,
          works: 7,
          points: [
            [10, 10],
            [70, 10],
          ],
          lengthM: 60,
          laid: 0.5,
          capacityKgH: 1,
          broken: false,
          homes: 1,
          lit: 0,
          words: "Gas main of 60 m from Ada's gasworks, 50% laid.",
        },
      ],
      lamps: [
        {
          x: 30,
          y: 12,
          lit: true,
          words: "Street lamp of Ashford, set by its law to light the streets; burning until 05:42.",
        },
      ],
      currents: [
        {
          id: 91,
          station: 7,
          points: [
            [10, 20],
            [50, 20],
          ],
          lengthM: 40,
          laid: 0.25,
          ratingKw: 6,
          broken: false,
          homes: 0,
          lit: 0,
          words: "Line of current of 40 m from Ada's station, 25% strung.",
          telegraph: false,
        },
        {
          id: 92,
          station: 7,
          points: [
            [10, 30],
            [90, 30],
          ],
          lengthM: 80,
          laid: 1,
          ratingKw: 0,
          broken: false,
          homes: 0,
          lit: 0,
          words: "Telegraph wire of 80 m from Ada's office to Bran's at Elmhollow, strung.",
          telegraph: true,
        },
      ],
    });
    const query = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getWays()));
    expect(query.bodyType()).toBe(W.QueryBody.GetWays);
  });

  it("decodes the wells, springs, places drawn at today, water mills and tips' ground, and builds their query", () => {
    const b = new flatbuffers.Builder(256);
    const system = b.createString("Timber-lined well");
    const words = b.createString("Ada's household's timber-lined well, being dug: 2.0 of 4.5 m");
    const fouled = b.createString("Its water holds cholera: about 120 doses, a dose in every 14 L");
    const well = W.WellInfo.createWellInfo(b, 12n, system, 300, 400, 0.75, 0, 2, 4.5, 0, 0, 0, 0, 7n, words, fouled);
    const wells = W.Water.createWellsVector(b, [well]);
    W.Water.startSpringsVector(b, 1);
    W.SpringInfo.createSpringInfo(b, 500, 600, 2.5, 150);
    const springs = b.endVector();
    W.Water.startBanksVector(b, 1);
    W.BankDraw.createBankDraw(b, 120, 140, 6);
    const banks = b.endVector();
    W.Water.startFloodedVector(b, 1);
    W.FloodCell.createFloodCell(b, 1024, 0.5);
    const flooded = b.endVector();
    const millWords = b.createString("Ada's household's water mill, a fall of 0.7 m: 0.2 kW today of its 3 kW");
    const mill = W.MillInfo.createMillInfo(b, 40n, 310, 420, 0.7, 0.25, 3, true, 7n, millWords);
    const mills = W.Water.createMillsVector(b, [mill]);
    const tipWords = b.createString("The tip north of the hearth holds 1.2 t, 300 kg of it ash, from 6 households; on 200 m²");
    const tip = W.TipInfo.createTipInfo(b, 41n, 250, 180, 14, 14, false, 1200, 400, tipWords, 12.5, 392);
    const tips = W.Water.createTipsVector(b, [tip]);
    const water = W.Water.createWater(b, 33n, wells, springs, 0.5, banks, flooded, mills, tips);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Water, water)));
    expect(body.kind).toBe("water");
    if (body.kind !== "water") return;
    expect(body.water).toEqual({
      rev: 33,
      wells: [
        {
          id: 12,
          system: "Timber-lined well",
          x: 300,
          y: 400,
          radiusM: 0.75,
          state: 0,
          depthM: 2,
          targetM: 4.5,
          waterM: 0,
          belowM: 0,
          quality: 0,
          loss: 0,
          household: 7,
          words: "Ada's household's timber-lined well, being dug: 2.0 of 4.5 m",
          fouled: "Its water holds cholera: about 120 doses, a dose in every 14 L",
        },
      ],
      springs: [{ x: 500, y: 600, flowM3Day: 2.5, drawnL: 150 }],
      flow: 0.5,
      banks: [{ x: 120, y: 140, trips: 6 }],
      flooded: [{ cell: 1024, depthM: 0.5 }],
      mills: [
        {
          id: 40,
          x: 310,
          y: 420,
          headM: expect.closeTo(0.7, 5) as number,
          kw: 0.25,
          ratedKw: 3,
          dug: true,
          household: 7,
          words: "Ada's household's water mill, a fall of 0.7 m: 0.2 kW today of its 3 kW",
        },
      ],
      tips: [
        {
          id: 41,
          x: 250,
          y: 180,
          wM: 14,
          hM: 14,
          covered: false,
          tippedKg: 1200,
          openKg: 400,
          words: "The tip north of the hearth holds 1.2 t, 300 kg of it ash, from 6 households; on 200 m²",
          // Wire 1.116: how full it is, in cubic metres.
          filledM3: 12.5,
          capacityM3: 392,
        },
      ],
    });
    const query = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getWater()));
    expect(query.bodyType()).toBe(W.QueryBody.GetWater);
  });

  it("decodes incidents of every kind, an incident's page and an outbreak's, and builds their queries", () => {
    const row = (b: flatbuffers.Builder, kind: number, id: number, observer: number): flatbuffers.Offset => {
      const who = b.createString("Ada");
      const happened = b.createString("took cholera on 3 May of year 2; it runs");
      const known = b.createString("Nobody knows of it");
      const polity = b.createString("No law names it");
      W.IncidentRow.startIncidentRow(b);
      W.IncidentRow.addKind(b, kind);
      W.IncidentRow.addId(b, id);
      W.IncidentRow.addMinute(b, 1440n * 400n);
      W.IncidentRow.addSettlement(b, 5n);
      W.IncidentRow.addAt(b, W.Vec2.createVec2(b, 120, 340));
      W.IncidentRow.addWho(b, 42n);
      W.IncidentRow.addWhoName(b, who);
      W.IncidentRow.addHappened(b, happened);
      W.IncidentRow.addKnown(b, known);
      W.IncidentRow.addPolity(b, polity);
      W.IncidentRow.addObserver(b, observer);
      W.IncidentRow.addOutbreak(b, 1);
      W.IncidentRow.addOpen(b, true);
      W.IncidentRow.addConflagration(b, kind === 4 ? 2 : 0);
      return W.IncidentRow.endIncidentRow(b);
    };
    const expected = {
      kind: 2,
      id: 7,
      minute: 1440 * 400,
      settlement: 5,
      at: [120, 340],
      who: 42,
      whoName: "Ada",
      happened: "took cholera on 3 May of year 2; it runs",
      known: "Nobody knows of it",
      polity: "No law names it",
      observer: 3,
      outbreak: 1,
      open: true,
      conflagration: 0,
      flood: 0,
      storm: 0,
      quake: 0,
    };
    // The list, with where the next page goes on from.
    let b = new flatbuffers.Builder(512);
    const rows = W.Incidents.createRowsVector(b, [row(b, 2, 7, 3)]);
    const totals = W.Incidents.createTotalsVector(b, [W.IncidentTotal.createIncidentTotal(b, 2, 9, 3, 0, 9)]);
    const disease = b.createString("Cholera");
    const words = b.createString("Cholera at Hazelford, from 3 May of year 2: 9 took it, 4 fell ill, 1 died; it runs");
    const outbreaks = W.Incidents.createOutbreaksVector(b, [
      W.OutbreakRow.createOutbreakRow(b, 1, disease, 5n, 1440n * 399n, -1n, 9, 4, 1, 3, words),
    ]);
    const fireWords = b.createString("A fire at Hazelford since 02:14 on 3 May of year 2: 4 buildings caught so far; it burns");
    const conflagrations = W.Incidents.createConflagrationsVector(b, [
      W.ConflagrationRow.createConflagrationRow(b, 2, 5n, 1440n * 400n + 134n, -1n, 4, 1, 120.5, 6, fireWords),
    ]);
    W.Incidents.startIncidents(b);
    W.Incidents.addMinute(b, 1440n * 401n);
    W.Incidents.addRows(b, rows);
    W.Incidents.addNext(b, W.IncidentKey.createIncidentKey(b, 1440n * 400n, 2, 7));
    W.Incidents.addTotals(b, totals);
    W.Incidents.addOutbreaks(b, outbreaks);
    W.Incidents.addConflagrations(b, conflagrations);
    const list = W.Incidents.endIncidents(b);
    let body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Incidents, list)));
    expect(body.kind).toBe("incidents");
    if (body.kind !== "incidents") return;
    expect(body.incidents).toEqual({
      minute: 1440 * 401,
      rows: [expected],
      next: { minute: 1440 * 400, kind: 2, id: 7 },
      totals: [{ kind: 2, all: 9, known: 3, polity: 0, observer: 9 }],
      outbreaks: [
        {
          id: 1,
          disease: "Cholera",
          settlement: 5,
          began: 1440 * 399,
          ended: -1,
          took: 9,
          ill: 4,
          died: 1,
          observer: 3,
          words: "Cholera at Hazelford, from 3 May of year 2: 9 took it, 4 fell ill, 1 died; it runs",
        },
      ],
      conflagrations: [
        {
          id: 2,
          settlement: 5,
          began: 1440 * 400 + 134,
          ended: -1,
          burned: 4,
          died: 1,
          goodsKg: 120.5,
          observer: 6,
          words: "A fire at Hazelford since 02:14 on 3 May of year 2: 4 buildings caught so far; it burns",
        },
      ],
      floods: [],
      storms: [],
      quakes: [],
    });
    // An incident's page: its steps and links, and its layers kept apart.
    b = new flatbuffers.Builder(512);
    const r = row(b, 2, 7, 3);
    const label = b.createString("Fell ill");
    const stepWords = b.createString("for 4 days");
    const label2 = b.createString("Ended");
    const stepWords2 = b.createString("it runs");
    const steps = W.IncidentInfo.createStepsVector(b, [
      W.IncidentStep.createIncidentStep(b, label, 1440n * 402n, 0, true, stepWords),
      W.IncidentStep.createIncidentStep(b, label2, -1n, 1, false, stepWords2),
    ]);
    const linkWords = b.createString("part of the outbreak of cholera at Hazelford");
    const links = W.IncidentInfo.createLinksVector(b, [W.IncidentLink.createIncidentLink(b, 1, 4, 1n, linkWords)]);
    const truth = W.IncidentInfo.createTruthVector(b, [b.createString("Ada took cholera")]);
    const knowledge = W.IncidentInfo.createKnowledgeVector(b, [b.createString("Nobody knows of it")]);
    const polityLines = W.IncidentInfo.createPolityVector(b, [b.createString("No law names it")]);
    const info = W.IncidentInfo.createIncidentInfo(b, r, steps, links, truth, knowledge, polityLines);
    body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.IncidentInfo, info)));
    expect(body.kind).toBe("incident");
    if (body.kind !== "incident") return;
    expect(body.incident).toEqual({
      row: expected,
      steps: [
        { label: "Fell ill", minute: 1440 * 402, state: "reached", byDay: true, words: "for 4 days" },
        { label: "Ended", minute: -1, state: "not reached", byDay: false, words: "it runs" },
      ],
      links: [{ relation: "part_of", target: "outbreak", id: 1, words: "part of the outbreak of cholera at Hazelford" }],
      truth: ["Ada took cholera"],
      knowledge: ["Nobody knows of it"],
      polity: ["No law names it"],
    });
    // An outbreak's page: its curve and the water its cases drank.
    b = new flatbuffers.Builder(512);
    const disease2 = b.createString("Cholera");
    const words2 = b.createString("Cholera at Hazelford");
    const orow = W.OutbreakRow.createOutbreakRow(b, 1, disease2, 5n, 0n, -1n, 3, 2, 0, 3, words2);
    const cause = b.createString("Began with Ada, brought by the observer");
    const took = W.OutbreakInfo.createTookVector(b, [1, 0, 2]);
    const onset = W.OutbreakInfo.createOnsetVector(b, [0, 1, 1]);
    const routes = W.OutbreakInfo.createRoutesVector(b, [b.createString("2 in water drawn at Bo's household's well")]);
    const name = b.createString("Bo's household's well");
    const sTruth = W.OutbreakSource.createTruthVector(b, [b.createString("Of 3 households that drew there")]);
    const sKnow = W.OutbreakSource.createKnowledgeVector(b, [b.createString("Nobody suspects it")]);
    const sPol = W.OutbreakSource.createPolityVector(b, [b.createString("No law names it")]);
    const sources = W.OutbreakInfo.createSourcesVector(b, [W.OutbreakSource.createOutbreakSource(b, name, 2, sTruth, sKnow, sPol)]);
    const members = W.OutbreakInfo.createMembersVector(b, [row(b, 2, 7, 3)]);
    W.OutbreakInfo.startOutbreakInfo(b);
    W.OutbreakInfo.addRow(b, orow);
    W.OutbreakInfo.addCause(b, cause);
    W.OutbreakInfo.addStart(b, 0n);
    W.OutbreakInfo.addTook(b, took);
    W.OutbreakInfo.addOnset(b, onset);
    W.OutbreakInfo.addRoutes(b, routes);
    W.OutbreakInfo.addSources(b, sources);
    W.OutbreakInfo.addMembers(b, members);
    W.OutbreakInfo.addMembersTotal(b, 3);
    const ob = W.OutbreakInfo.endOutbreakInfo(b);
    body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.OutbreakInfo, ob)));
    expect(body.kind).toBe("outbreak");
    if (body.kind !== "outbreak") return;
    expect(body.outbreak.took).toEqual([1, 0, 2]);
    expect(body.outbreak.onset).toEqual([0, 1, 1]);
    expect(body.outbreak.causeLink).toBeNull();
    expect(body.outbreak.sources).toEqual([
      {
        name: "Bo's household's well",
        cases: 2,
        truth: ["Of 3 households that drew there"],
        knowledge: ["Nobody suspects it"],
        polity: ["No law names it"],
      },
    ]);
    expect(body.outbreak.members).toEqual([expected]);
    expect(body.outbreak.membersTotal).toBe(3);
    // The queries.
    const q = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getIncidents(5, 2, { minute: 1440 * 400, kind: 2, id: 7 }, 25)));
    expect(q.bodyType()).toBe(W.QueryBody.GetIncidents);
    const g = q.body(new W.GetIncidents()) as W.GetIncidents;
    expect([g.settlement(), g.kind(), g.limit()]).toEqual([5n, 2, 25]);
    expect([g.before()?.minute(), g.before()?.kind(), g.before()?.id()]).toEqual([BigInt(1440 * 400), 2, 7]);
    const first = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getIncidents(0, 0, null, 0)));
    expect((first.body(new W.GetIncidents()) as W.GetIncidents).before()).toBeNull();
    const one = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getIncident(1, 3)));
    expect(one.bodyType()).toBe(W.QueryBody.GetIncident);
    const i = one.body(new W.GetIncident()) as W.GetIncident;
    expect([i.kind(), i.id()]).toEqual([1, 3]);
    const o = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getOutbreak(2, 10)));
    expect(o.bodyType()).toBe(W.QueryBody.GetOutbreak);
    const og = o.body(new W.GetOutbreak()) as W.GetOutbreak;
    expect([og.id(), og.limit()]).toEqual([2, 10]);
    // Wire 1.68: a conflagration's page, its query, and the fire tool.
    b = new flatbuffers.Builder(512);
    const cWords = b.createString("A fire at Hazelford from 02:14 to 02:50: it burned 2 buildings");
    const crow = W.ConflagrationRow.createConflagrationRow(b, 2, 5n, 134n, 170n, 2, 0, 0, 6, cWords);
    const cCause = b.createString("Began at the hut of Ada's household, set alight by the observer");
    const cLinkWords = b.createString("set alight by the observer (one recorded influence)");
    const cLink = W.IncidentLink.createIncidentLink(b, 0, 0, 6n, cLinkWords);
    const cWeather = b.createString("When it first spread: a gentle breeze at 4.0 m/s");
    const cFires = W.ConflagrationInfo.createFiresVector(b, [row(b, 4, 1, 6), row(b, 4, 2, 6)]);
    const cHeld = W.ConflagrationInfo.createHeldVector(b, [b.createString("The hut of Bo's household: held")]);
    W.ConflagrationInfo.startConflagrationInfo(b);
    W.ConflagrationInfo.addRow(b, crow);
    W.ConflagrationInfo.addCause(b, cCause);
    W.ConflagrationInfo.addCauseLink(b, cLink);
    W.ConflagrationInfo.addWeather(b, cWeather);
    W.ConflagrationInfo.addFires(b, cFires);
    W.ConflagrationInfo.addHeld(b, cHeld);
    const cInfo = W.ConflagrationInfo.endConflagrationInfo(b);
    body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.ConflagrationInfo, cInfo)));
    expect(body.kind).toBe("conflagration");
    if (body.kind !== "conflagration") return;
    expect(body.conflagration.row.ended).toBe(170);
    expect(body.conflagration.cause).toBe("Began at the hut of Ada's household, set alight by the observer");
    expect(body.conflagration.causeLink).toEqual({
      relation: "caused_by",
      target: "influence",
      id: 6,
      words: "set alight by the observer (one recorded influence)",
    });
    expect(body.conflagration.weather).toBe("When it first spread: a gentle breeze at 4.0 m/s");
    expect(body.conflagration.fires.map((f) => [f.kind, f.id, f.conflagration])).toEqual([
      [4, 1, 2],
      [4, 2, 2],
    ]);
    expect(body.conflagration.held).toEqual(["The hut of Bo's household: held"]);
    const cq = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getConflagration(2)));
    expect(cq.bodyType()).toBe(W.QueryBody.GetConflagration);
    expect((cq.body(new W.GetConflagration()) as W.GetConflagration).id()).toBe(2);
    const fire = W.Command.getRootAsCommand(new flatbuffers.ByteBuffer(M.setFire(61)));
    expect(fire.bodyType()).toBe(W.CommandBody.SetFire);
    expect((fire.body(new W.SetFire()) as W.SetFire).building()).toBe(61n);
  });

  it("decodes a shaking in the incidents and its page, and builds its query (wire 1.91)", () => {
    const shakenRow = (b: flatbuffers.Builder, id: number): flatbuffers.Offset => {
      const who = b.createString("The hut of Ada's household");
      const happened = b.createString("fell when the ground shook (it met 0.31 of its weight sideways)");
      const known = b.createString("No sightings recorded");
      const polity = b.createString("No gathering was told of it");
      W.IncidentRow.startIncidentRow(b);
      W.IncidentRow.addKind(b, 11);
      W.IncidentRow.addId(b, id);
      W.IncidentRow.addMinute(b, 1440n * 400n + 60n);
      W.IncidentRow.addAt(b, W.Vec2.createVec2(b, 120, 340));
      W.IncidentRow.addWho(b, 77n);
      W.IncidentRow.addWhoName(b, who);
      W.IncidentRow.addHappened(b, happened);
      W.IncidentRow.addKnown(b, known);
      W.IncidentRow.addPolity(b, polity);
      W.IncidentRow.addObserver(b, 4);
      W.IncidentRow.addQuake(b, 2);
      return W.IncidentRow.endIncidentRow(b);
    };
    const quakeWords =
      "The ground shook at Hazelford on 3 May of year 2 with 0.30 of a building's weight: 12 buildings reached; 2 fell, 3 cracked; 1 died inside";
    const quake = {
      id: 2,
      settlement: 5,
      at: 1440 * 400 + 60,
      strength: 0.30000001192092896,
      reached: 12,
      fell: 2,
      cracked: 3,
      deaths: 1,
      observer: 4,
      words: quakeWords,
    };
    // The list carries the shaking beside its buildings' rows.
    let b = new flatbuffers.Builder(512);
    const rows = W.Incidents.createRowsVector(b, [shakenRow(b, 5)]);
    const totals = W.Incidents.createTotalsVector(b, [W.IncidentTotal.createIncidentTotal(b, 11, 5, 0, 0, 5)]);
    let words = b.createString(quakeWords);
    const quakes = W.Incidents.createQuakesVector(b, [
      W.QuakeRow.createQuakeRow(b, 2, 5n, BigInt(1440 * 400 + 60), 0.3, 12, 2, 3, 1, 4, words),
    ]);
    W.Incidents.startIncidents(b);
    W.Incidents.addMinute(b, 1440n * 401n);
    W.Incidents.addRows(b, rows);
    W.Incidents.addTotals(b, totals);
    W.Incidents.addQuakes(b, quakes);
    const list = W.Incidents.endIncidents(b);
    let body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Incidents, list)));
    expect(body.kind).toBe("incidents");
    if (body.kind !== "incidents") return;
    expect(body.incidents.quakes).toEqual([quake]);
    expect(body.incidents.conflagrations).toEqual([]);
    expect(body.incidents.rows.map((r) => [r.kind, r.id, r.who, r.quake, r.whoName])).toEqual([
      [11, 5, 77, 2, "The hut of Ada's household"],
    ]);
    // Its page: who sent it, what it did, and the buildings that fell or cracked.
    b = new flatbuffers.Builder(512);
    words = b.createString(quakeWords);
    const qrow = W.QuakeRow.createQuakeRow(b, 2, 5n, BigInt(1440 * 400 + 60), 0.3, 12, 2, 3, 1, 4, words);
    const cause = b.createString("Sent by the observer (one recorded influence)");
    const linkWords = b.createString("sent by the observer");
    const link = W.IncidentLink.createIncidentLink(b, 0, 0, 4n, linkWords);
    const incidents = W.QuakeInfo.createIncidentsVector(b, [shakenRow(b, 4), shakenRow(b, 5)]);
    const summary = W.QuakeInfo.createSummaryVector(b, [
      b.createString("Buildings reached: 12; 2 fell, 3 cracked, 7 stood"),
    ]);
    W.QuakeInfo.startQuakeInfo(b);
    W.QuakeInfo.addRow(b, qrow);
    W.QuakeInfo.addCause(b, cause);
    W.QuakeInfo.addCauseLink(b, link);
    W.QuakeInfo.addIncidents(b, incidents);
    W.QuakeInfo.addSummary(b, summary);
    const info = W.QuakeInfo.endQuakeInfo(b);
    body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.QuakeInfo, info)));
    expect(body.kind).toBe("quake");
    if (body.kind !== "quake") return;
    expect(body.quake.row).toEqual(quake);
    expect(body.quake.cause).toBe("Sent by the observer (one recorded influence)");
    expect(body.quake.causeLink).toEqual({ relation: "caused_by", target: "influence", id: 4, words: "sent by the observer" });
    expect(body.quake.incidents.map((r) => [r.kind, r.id, r.quake])).toEqual([
      [11, 4, 2],
      [11, 5, 2],
    ]);
    expect(body.quake.summary).toEqual(["Buildings reached: 12; 2 fell, 3 cracked, 7 stood"]);
    // A building's page links to its shaking by the target the kernel names 12.
    b = new flatbuffers.Builder(256);
    const r = shakenRow(b, 5);
    const partWords = b.createString("part of the shaking of 3 May of year 2");
    const links = W.IncidentInfo.createLinksVector(b, [W.IncidentLink.createIncidentLink(b, 1, 12, 2n, partWords)]);
    W.IncidentInfo.startIncidentInfo(b);
    W.IncidentInfo.addRow(b, r);
    W.IncidentInfo.addLinks(b, links);
    const page = W.IncidentInfo.endIncidentInfo(b);
    body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.IncidentInfo, page)));
    expect(body.kind).toBe("incident");
    if (body.kind !== "incident") return;
    expect(body.incident.links).toEqual([
      { relation: "part_of", target: "quake", id: 2, words: "part of the shaking of 3 May of year 2" },
    ]);
    const q = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getQuake(2)));
    expect(q.bodyType()).toBe(W.QueryBody.GetQuake);
    expect((q.body(new W.GetQuake()) as W.GetQuake).id()).toBe(2);
  });

  it("decodes floods and storms in the incidents and their pages, and builds their queries (wire 1.69)", () => {
    const row = (b: flatbuffers.Builder, kind: number, id: number): flatbuffers.Offset => {
      const who = b.createString(kind === 6 ? "Reach 12" : "The hut of Ada's household");
      const happened = b.createString(
        kind === 6 ? "rose to peak discharge 90.0 m³/s (stage 0.00 m)" : "covering torn under wind speed 45.0 m/s",
      );
      const known = b.createString("No sightings recorded");
      const polity = b.createString("No gathering was told of it");
      W.IncidentRow.startIncidentRow(b);
      W.IncidentRow.addKind(b, kind);
      W.IncidentRow.addId(b, id);
      W.IncidentRow.addMinute(b, 1440n * 400n);
      W.IncidentRow.addAt(b, W.Vec2.createVec2(b, 120, 340));
      W.IncidentRow.addWho(b, 77n);
      W.IncidentRow.addWhoName(b, who);
      W.IncidentRow.addHappened(b, happened);
      W.IncidentRow.addKnown(b, known);
      W.IncidentRow.addPolity(b, polity);
      W.IncidentRow.addObserver(b, 4);
      if (kind === 6) W.IncidentRow.addFlood(b, 2);
      else W.IncidentRow.addStorm(b, 3);
      return W.IncidentRow.endIncidentRow(b);
    };
    const floodWords = "Flood on reach 12 at Hazelford, from 3 May of year 2: peak discharge 90.0 m³/s; 2 buildings flooded";
    const stormWords = "Storm at Hazelford, from 3 May of year 2: peak wind speed 45.0 m/s; 4 buildings damaged; it runs";
    const flood = {
      id: 2,
      reach: 12,
      settlement: 5,
      began: 1440 * 400,
      ended: 1440 * 403,
      peakDischargeM3s: 90,
      peakDepthM: 0,
      buildingsFlooded: 2,
      fieldsSubmerged: 1,
      spoiledKg: 12.5,
      observer: 4,
      words: floodWords,
    };
    const storm = {
      id: 3,
      settlement: 5,
      began: 1440 * 400,
      ended: -1,
      peakWindSpeedMs: 45,
      buildingsDamaged: 4,
      observer: 4,
      words: stormWords,
    };
    const floodRow = (b: flatbuffers.Builder) =>
      W.FloodRow.createFloodRow(b, 2, 12, 5n, 1440n * 400n, 1440n * 403n, 90, 0, 2, 1, 12.5, 4, b.createString(floodWords));
    const stormRow = (b: flatbuffers.Builder) =>
      W.StormRow.createStormRow(b, 3, 5n, 1440n * 400n, -1n, 45, 4, 4, b.createString(stormWords));
    // The list carries each flood and storm beside their rows.
    let b = new flatbuffers.Builder(1024);
    const rows = W.Incidents.createRowsVector(b, [row(b, 8, 1), row(b, 6, 1)]);
    const totals = W.Incidents.createTotalsVector(b, [
      W.IncidentTotal.createIncidentTotal(b, 6, 1, 1, 0, 1),
      W.IncidentTotal.createIncidentTotal(b, 8, 4, 4, 0, 4),
    ]);
    const floods = W.Incidents.createFloodsVector(b, [floodRow(b)]);
    const storms = W.Incidents.createStormsVector(b, [stormRow(b)]);
    W.Incidents.startIncidents(b);
    W.Incidents.addMinute(b, 1440n * 401n);
    W.Incidents.addRows(b, rows);
    W.Incidents.addTotals(b, totals);
    W.Incidents.addFloods(b, floods);
    W.Incidents.addStorms(b, storms);
    const list = W.Incidents.endIncidents(b);
    let body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Incidents, list)));
    expect(body.kind).toBe("incidents");
    if (body.kind !== "incidents") return;
    expect(body.incidents.floods).toEqual([flood]);
    expect(body.incidents.storms).toEqual([storm]);
    expect(body.incidents.rows.map((r) => [r.kind, r.id, r.flood, r.storm, r.whoName])).toEqual([
      [8, 1, 0, 3, "The hut of Ada's household"],
      [6, 1, 2, 0, "Reach 12"],
    ]);
    // A flood's page: its cause, what it did, and its high waters.
    b = new flatbuffers.Builder(1024);
    let r = floodRow(b);
    let cause = b.createString("Affected by 1 recorded observer input(s): [4]");
    let link = W.IncidentLink.createIncidentLink(b, 0, 0, 4n, b.createString("brought by the observer"));
    let weather = b.createString("Weather at peak flow was not recorded");
    let incidents = W.FloodInfo.createIncidentsVector(b, [row(b, 6, 1)]);
    let summary = W.FloodInfo.createSummaryVector(b, [b.createString("Total buildings flooded: 2")]);
    W.FloodInfo.startFloodInfo(b);
    W.FloodInfo.addRow(b, r);
    W.FloodInfo.addCause(b, cause);
    W.FloodInfo.addCauseLink(b, link);
    W.FloodInfo.addWeather(b, weather);
    W.FloodInfo.addIncidents(b, incidents);
    W.FloodInfo.addSummary(b, summary);
    let info = W.FloodInfo.endFloodInfo(b);
    body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.FloodInfo, info)));
    expect(body.kind).toBe("flood");
    if (body.kind !== "flood") return;
    expect(body.flood.row).toEqual(flood);
    expect(body.flood.cause).toBe("Affected by 1 recorded observer input(s): [4]");
    expect(body.flood.causeLink).toEqual({ relation: "caused_by", target: "influence", id: 4, words: "brought by the observer" });
    expect(body.flood.weather).toBe("Weather at peak flow was not recorded");
    expect(body.flood.incidents.map((x) => [x.kind, x.id, x.flood])).toEqual([[6, 1, 2]]);
    expect(body.flood.summary).toEqual(["Total buildings flooded: 2"]);
    // A storm's page: its cause, its wind, and the coverings it tore.
    b = new flatbuffers.Builder(1024);
    r = stormRow(b);
    cause = b.createString("Affected by 1 recorded observer input(s): [4]");
    link = W.IncidentLink.createIncidentLink(b, 0, 0, 4n, b.createString("sent by the observer"));
    weather = b.createString("peak wind speed 45.0 m/s");
    incidents = W.StormInfo.createIncidentsVector(b, [row(b, 8, 1), row(b, 8, 2)]);
    summary = W.StormInfo.createSummaryVector(b, [b.createString("Buildings damaged: 4")]);
    W.StormInfo.startStormInfo(b);
    W.StormInfo.addRow(b, r);
    W.StormInfo.addCause(b, cause);
    W.StormInfo.addCauseLink(b, link);
    W.StormInfo.addWeather(b, weather);
    W.StormInfo.addIncidents(b, incidents);
    W.StormInfo.addSummary(b, summary);
    info = W.StormInfo.endStormInfo(b);
    body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.StormInfo, info)));
    expect(body.kind).toBe("storm");
    if (body.kind !== "storm") return;
    expect(body.storm.row).toEqual(storm);
    expect(body.storm.weather).toBe("peak wind speed 45.0 m/s");
    expect(body.storm.incidents.map((x) => [x.kind, x.id, x.storm])).toEqual([
      [8, 1, 3],
      [8, 2, 3],
    ]);
    expect(body.storm.summary).toEqual(["Buildings damaged: 4"]);
    // A page with no row reads as an empty one rather than failing.
    b = new flatbuffers.Builder(64);
    W.StormInfo.startStormInfo(b);
    info = W.StormInfo.endStormInfo(b);
    body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.StormInfo, info)));
    expect(body.kind === "storm" && body.storm.row.ended).toBe(-1);
    // The queries.
    const fq = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getFlood(2)));
    expect(fq.bodyType()).toBe(W.QueryBody.GetFlood);
    expect((fq.body(new W.GetFlood()) as W.GetFlood).id()).toBe(2);
    const sq = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getStorm(3)));
    expect(sq.bodyType()).toBe(W.QueryBody.GetStorm);
    expect((sq.body(new W.GetStorm()) as W.GetStorm).id()).toBe(3);
  });

  it("decodes a raster tile response", () => {
    const b = new flatbuffers.Builder(64);
    const data = W.RasterTile.createDataVector(b, new Uint8Array([1, 0, 2, 0]));
    const tile = W.RasterTile.createRasterTile(
      b,
      W.RasterLayer.Elevation,
      1,
      0,
      0,
      2,
      1,
      W.RasterFormat.U16,
      0.5,
      100,
      data,
      64,
      64,
    );
    const root = W.Response.createResponse(b, W.ResponseBody.RasterTile, tile);
    const body = M.decodeResponse(finish(b, root));
    expect(body.kind).toBe("raster");
    if (body.kind !== "raster") return;
    expect(body.tile).toMatchObject({
      width: 2,
      height: 1,
      format: M.RasterFormat.U16,
      scale: 0.5,
      offset: 100,
    });
    expect(Array.from(body.tile.data)).toEqual([1, 0, 2, 0]);
  });

  it("decodes errors and events", () => {
    const b = new flatbuffers.Builder(64);
    const message = b.createString("there is no world yet");
    const error = M.decodeError(
      finish(b, W.ErrorInfo.createErrorInfo(b, W.ErrorCode.NoWorld, message)),
    );
    expect(error).toEqual({ code: "no-world", message: "there is no world yet" });

    const e = new flatbuffers.Builder(64);
    const text = e.createString("Saved");
    const event = W.Event.createEvent(e, 7n, 85_320n, 1n, W.EventKind.Saved, text);
    const list = W.Events.createEventsVector(e, [event]);
    // Wire 1.110 gave Events a table field, so flatc no longer writes Events.createEvents.
    W.Events.startEvents(e);
    W.Events.addEvents(e, list);
    const payload = finish(e, W.Events.endEvents(e));
    const events = M.decodeEvents(payload);
    expect(events).toEqual([{ id: 7, simMinute: 85_320, unixMs: 1, kind: "saved", text: "Saved" }]);
    expect(M.decodeEventsViewers(payload)).toBeNull();
  });
});

describe("the Water lens (wire 1.66)", () => {
  function source(b: flatbuffers.Builder, name: string, x: number, kind: number, minutes: number, days: number) {
    const n = b.createString(name);
    W.CoverageSource.startCoverageSource(b);
    W.CoverageSource.addName(b, n);
    W.CoverageSource.addAt(b, W.Vec2.createVec2(b, x, 20));
    W.CoverageSource.addKind(b, kind);
    W.CoverageSource.addMinutes(b, minutes);
    W.CoverageSource.addDays(b, days);
    return W.CoverageSource.endCoverageSource(b);
  }

  it("decodes each home's nearest water and where its people drew it, and builds the query", () => {
    const b = new flatbuffers.Builder(512);
    const nearest = source(b, "Bo's household's well", 12, 1, 0.4, 0);
    const edge = source(b, "the water's edge", 40, 5, -1, 0);
    const drewWell = source(b, "Bo's household's well", 12, 1, 0.4, 28);
    const drew = W.CoverageHome.createDrewVector(b, [drewWell]);
    const words = W.CoverageHome.createWordsVector(b, [b.createString("Could reach: …"), b.createString("Did come: …")]);
    const name = b.createString("Bo's household");
    W.CoverageHome.startCoverageHome(b);
    W.CoverageHome.addHousehold(b, 9n);
    W.CoverageHome.addName(b, name);
    W.CoverageHome.addAt(b, W.Vec2.createVec2(b, 10, 20));
    W.CoverageHome.addSettlement(b, 3n);
    W.CoverageHome.addNearest(b, nearest);
    W.CoverageHome.addByRight(b, edge);
    W.CoverageHome.addDrew(b, drew);
    W.CoverageHome.addWords(b, words);
    const home = W.CoverageHome.endCoverageHome(b);
    const homes = W.Coverage.createHomesVector(b, [home]);
    const summary = W.Coverage.createSummaryVector(b, [b.createString("Could reach: of 1 home"), b.createString("Did come: …")]);
    const title = b.createString("Water");
    const scope = b.createString("Ashford: 1 home");
    const periods = W.Coverage.createPeriodsVector(b, [b.createString("now"), b.createString("the past 30 days")]);
    const per = b.createString("homes");
    W.Coverage.startCoverage(b);
    W.Coverage.addLens(b, 1);
    W.Coverage.addTitle(b, title);
    W.Coverage.addScope(b, scope);
    W.Coverage.addPeriods(b, periods);
    W.Coverage.addDenominator(b, per);
    W.Coverage.addHomes(b, homes);
    W.Coverage.addLimitMin(b, 60);
    W.Coverage.addDays(b, 30);
    W.Coverage.addSummary(b, summary);
    const root = W.Coverage.endCoverage(b);
    const body = M.decodeResponse(finish(b, W.Response.createResponse(b, W.ResponseBody.Coverage, root)));
    expect(body.kind).toBe("coverage");
    if (body.kind !== "coverage") return;
    const c = body.coverage;
    expect([c.lens, c.title, c.scope, c.periods, c.denominator, c.limitMin, c.days]).toEqual([
      1,
      "Water",
      "Ashford: 1 home",
      ["now", "the past 30 days"],
      "homes",
      60,
      30,
    ]);
    expect(c.summary).toEqual(["Could reach: of 1 home", "Did come: …"]);
    const h = c.homes[0]!;
    expect([h.household, h.name, h.x, h.y, h.settlement]).toEqual([9, "Bo's household", 10, 20, 3]);
    expect(h.nearest?.kind).toBe(1);
    expect(h.nearest?.minutes).toBeCloseTo(0.4);
    // A walk not within the search reads as unknown, never as zero.
    expect(h.byRight).toEqual({ name: "the water's edge", x: 40, y: 20, kind: 5, minutes: null, days: 0 });
    expect(h.drew.map((s) => [s.name, s.days])).toEqual([["Bo's household's well", 28]]);
    expect(h.words).toEqual(["Could reach: …", "Did come: …"]);
    const q = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(M.getCoverage(3, 1)));
    expect(q.bodyType()).toBe(W.QueryBody.GetCoverage);
    const g = q.body(new W.GetCoverage()) as W.GetCoverage;
    expect([g.settlement(), g.lens()]).toEqual([3n, 1]);
  });
});
