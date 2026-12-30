// The Civilization Engine's web observer: connects to civ-host, shows the world map, its people
// and its panels, and sends the player's commands. The kernel owns truth; this page only shows it
// and asks for changes.

import "./styles.css";

import { buildingWords } from "./buildings.js";
import { depositWords } from "./deposits.js";
import { formatDistance, simDate } from "./format.js";
import { MapView, type PointerInfo } from "./map/view.js";
import { hireText, sheavesText, tenureText } from "./fields.js";
import {
  MOST_NAMED,
  ViewReader,
  briefOf,
  drawnFrom,
  drawnWords,
  livingOf,
  manyLive,
  worldKey,
  type Wish,
} from "./inview.js";
import { pathWords } from "./paths.js";
import { HostClient, HostError } from "./net/client.js";
import * as M from "./net/messages.js";
import { Store, initialState, mergeEvents, type AppState, type BuildingPage } from "./state.js";
import { bindUi } from "./ui.js";
import { bankWords, flowWords, springWords, tipFillText } from "./water.js";
import { planWords } from "./plans.js";
import { landWords } from "./land.js";
import { wayWords } from "./ways.js";
import { legend, lensId, type LensLayer } from "./coverage.js";
import { seasonOf } from "./weather.js";
import { mayCommand } from "./viewers.js";
import { Pace } from "./pace.js";
import { factKey, factMoment, type FactAsk } from "./progress.js";

/**
 * The observer socket: this page's host, or `?host=` in its address. A `?token=` in the address
 * is passed on; a host inside Unreal requires it (ADR-0005 §6).
 */
function socketUrl(): string {
  const params = new URLSearchParams(location.search);
  const host = params.get("host");
  const token = params.get("token");
  const query = token ? `?token=${encodeURIComponent(token)}` : "";
  if (host) return `ws://${host}/ws${query}`;
  return `${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/ws${query}`;
}

function byId(id: string): HTMLElement {
  const node = document.getElementById(id);
  if (!node) throw new Error(`missing #${id}`);
  return node;
}

const store = new Store(initialState());
const map = new MapView();
/** `epoch:worldId` of the world on the map. */
let shownWorld = "";

/**
 * `?view=panels`: the panels alone, for a host that draws the world itself, as Unreal does
 * (ADR-0005 §6).
 */
const PANELS_ONLY = new URLSearchParams(location.search).get("view") === "panels";

/** `?people=asked`: the page asks for the people in its view though the snapshot lists everybody,
 * so a test can see it do so in a small world. */
const ASK_ALWAYS = new URLSearchParams(location.search).get("people") === "asked";

/** Decision receipts the inspector asks for. */
const DECISIONS_SHOWN = 8;
/** Least real time between refreshes of the inspected person, milliseconds. */
const PERSON_REFRESH_MS = 1000;

/** The name this page gives the host, which other viewers see: `?name=` in its address. */
const viewerName = new URLSearchParams(location.search).get("name")?.trim().slice(0, 64) || "tce-web";

const client = new HostClient(socketUrl(), {
  status: (connection) => store.update({ connection }),
  welcome: (welcome) => {
    // A new connection may be to a restarted host: redraw from scratch.
    shownWorld = "";
    viewReader.restart();
    map.setActivities(welcome.activities);
    store.update({ welcome, viewers: null, events: [], chronicle: [], selected: null, inView: null });
    map.setSelected(null);
  },
  snapshot: (snapshot, epoch) => {
    snapshotsSeen++;
    const world = snapshot.world ? worldKey(epoch, snapshot.world.worldId) : "";
    const held = store.state.inView;
    const inView = held?.world === world && (ASK_ALWAYS || manyLive(snapshot)) ? held : null;
    store.update({ snapshot, epoch, inView });
    drawSnapshot(snapshot);
    viewReader.look();
    void syncChronicle();
    void syncMarkets();
    void syncFirms();
    void syncWealth();
    void syncWeather();
    void syncKnowledge();
    void syncProgress();
    void syncFacts();
    void syncStanding();
    void syncGovernment();
    void syncOrder();
    void syncIncidents();
    void syncServices();
    void refreshPerson(false);
  },
  events: (items) => store.update({ events: mergeEvents(store.state.events, items) }),
  viewers: (viewers) => store.update({ viewers }),
}, viewerName);

/** Snapshots seen by this page: the people in view are asked for again after each. */
let snapshotsSeen = 0;
/** The households of the field under the pointer. */
let pointedHomes: number[] = [];
/** The person the map is to centre on as soon as it is told where they are. */
let toFind: number | null = null;

/** Asks for the people in view, where too many live for a snapshot to list (slice L08). */
const viewReader = new ViewReader({
  wish: wishForView,
  ask: (ask) => client.people(ask),
  told: (inView) => {
    store.update({ inView });
    if (store.state.snapshot) map.showPeople(drawnPeople(store.state.snapshot));
    followSelected();
    findPerson();
    map.readPointer();
  },
  failed: (e) => {
    console.warn(`tce: the people in view could not be read: ${String(e)}`);
    // A host from before wire 1.127 knows no such question, and lists everybody.
    return e instanceof HostError && e.code === "bad-request";
  },
  now: () => performance.now(),
  later: (call, ms) => window.setTimeout(call, ms),
});

/** The rectangle on screen; the person selected, who is the one followed, and those who go with a
 * band, whom the map draws lines from; and the households the page tells of. */
function wishForView(): Wish | null {
  const { snapshot, epoch, selected, building } = store.state;
  if (!snapshot?.world || !(ASK_ALWAYS || manyLive(snapshot))) return null;
  const ids = new Set(selected ? [selected.id] : []);
  for (const b of snapshot.bands) {
    for (const m of b.members) if (ids.size < MOST_NAMED) ids.add(m);
  }
  const households = new Set([building?.info?.household ?? 0, ...pointedHomes]);
  households.delete(0);
  return {
    world: worldKey(epoch, snapshot.world.worldId),
    moment: snapshotsSeen,
    view: map.viewBox(),
    ids: [...ids],
    households: [...households],
  };
}

/** Whom the map draws: the people in view as last told, else those the snapshot lists; and says
 * how many of how many they are. */
function drawnPeople(snapshot: M.Snapshot): M.PersonBrief[] {
  const from = drawnFrom(store.state.inView, map.viewBox());
  const words = drawnWords(snapshot, from);
  const drawn = byId("drawn");
  if (drawn.textContent !== words) drawn.textContent = words;
  drawn.hidden = words === "";
  return from ? from.told.people : snapshot.people;
}

/** Centres the map on the person it was asked to find, once it is told of them. */
function findPerson(): void {
  if (toFind === null) return;
  const brief = briefOf(store.state.snapshot, store.state.inView, toFind);
  if (brief === undefined) return;
  toFind = null;
  if (brief) lookAt(brief.x, brief.y, 1);
}

/** The world the chronicle and selection belong to. */
let historyWorld = "";
let chronicleBusy = false;

/** Fetches chronicle entries newer than the ones held. */
async function syncChronicle(): Promise<void> {
  const world = store.state.snapshot?.world;
  const key = world ? `${store.state.epoch}:${world.worldId}` : "";
  if (key !== historyWorld) {
    historyWorld = key;
    store.update({ chronicle: [], chronicleError: null, selected: null });
    map.setSelected(null);
  }
  const head = store.state.snapshot?.chronicleHead ?? 0;
  const have = store.state.chronicle.at(-1)?.seq ?? 0;
  if (!world || chronicleBusy || head <= have) return;
  chronicleBusy = true;
  let ok = false;
  try {
    const { entries } = await client.chronicle(have, 256);
    if (historyWorld !== key) return;
    const known = store.state.chronicle.at(-1)?.seq ?? 0;
    store.update({
      chronicle: store.state.chronicle.concat(entries.filter((e) => e.seq > known)),
      chronicleError: null,
    });
    ok = true;
  } catch (e) {
    console.warn(`tce: the chronicle could not be read: ${String(e)}`);
    // Told where the chronicle is shown: a read that failed is not an empty chronicle.
    if (historyWorld === key) store.update({ chronicleError: errorText(e) });
  } finally {
    chronicleBusy = false;
  }
  // Entries may have come while these were on their way, and the snapshot that announced them
  // may be the last one for a while (a paused world sends none).
  if (ok) void syncChronicle();
}

/** `world:revision:day` of the fields on the map. */
let fieldsKey = "";
let fieldsBusy = false;

/** Fetches the fields when one changed stage, and once a simulated day for their progress. */
async function syncFields(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const clock = s?.clock;
  const key =
    world && clock && s.fieldsRev !== 0
      ? `${store.state.epoch}:${world.worldId}:${s.fieldsRev}:${clock.year}-${clock.month}-${clock.day}`
      : "";
  if (key === fieldsKey || fieldsBusy) return;
  if (!key) {
    fieldsKey = "";
    map.setFields([]);
    return;
  }
  fieldsBusy = true;
  let ok = false;
  try {
    const { fields } = await client.fields();
    fieldsKey = key;
    map.setFields(fields);
    ok = true;
  } catch (e) {
    console.warn(`tce: the fields could not be read: ${String(e)}`);
  } finally {
    fieldsBusy = false;
  }
  if (ok) void syncFields();
}

/** `world:revision` of the buildings on the map. */
let buildingsKey = "";
let buildingsBusy = false;
/** The world they were last asked for in. */
let buildingsAskedFor = "";
let buildingsFrame = 0;
/** An ask held back by the rate limit, so the last change is always fetched. */
let buildingsTimer = 0;
/** Between fetches of the buildings while work moves on: half a second, or four times what one
 * takes until it is drawn or fails, so that a large world's buildings, all sent again each time,
 * take the host and the page about a quarter of their time at most. */
const buildingsPace = new Pace(500, 4);

/** The buildings as the host last listed them, and the world they belong to. */
let shownBuildings: M.BuildingInfo[] = [];
let buildingsWorld = "";

/** Building `id`'s page from the buildings last listed, with the building its style followed
 * while that still stands. */
function buildingPage(id: number, error: string | null): BuildingPage {
  const info = shownBuildings.find((b) => b.id === id) ?? null;
  const from = info?.styleFrom ?? 0;
  const followed = from !== 0 ? (shownBuildings.find((b) => b.id === from) ?? null) : null;
  return { id, info, followed, error };
}

/** Opens building `id`'s page in the side panel, over whatever it shows (plan §2, core loop 3). */
function openBuilding(id: number): void {
  store.update({ building: buildingPage(id, null), settlementPage: null });
  viewReader.look();
}

/** Closes the building's page: the side panel shows again what it showed before. */
function closeBuilding(): void {
  if (store.state.building) store.update({ building: null });
}

/** Centres the map on settlement `id`; under resolution by focus, it is lived in detail. */
function focusSettlement(id: number): void {
  const s = store.state.snapshot?.settlements.find((x) => x.id === id);
  if (s) lookAt(s.x, s.y, 0.5);
  resolution.focus = id;
  if (store.state.snapshot?.clock?.resolutionByFocus) sendResolution(true);
}

/** Opens settlement `id`'s page in the side panel, over whatever it shows (plan §2, "every entity
 * has a timeline"; §8 34), and centres the map on it as its name always has. */
function openSettlement(id: number): void {
  store.update({ settlementPage: id, building: null });
  focusSettlement(id);
  document.querySelector(".people-panel")?.scrollIntoView({ block: "nearest" });
}

/** Closes the settlement's page: the side panel shows again what it showed before. */
function closeSettlement(): void {
  if (store.state.settlementPage !== null) store.update({ settlementPage: null });
}

/** Calls `syncBuildings` again in `ms`, unless a call is already waiting. */
function buildingsLater(ms: number): void {
  buildingsTimer ||= window.setTimeout(() => {
    buildingsTimer = 0;
    void syncBuildings();
  }, ms);
}

/** Fetches the buildings when one was begun or its work moved on: at most twice a second, less
 * often when they take long, and never while an answer is on its way. */
async function syncBuildings(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const worldKey = world ? `${store.state.epoch}:${world.worldId}` : "";
  const key = world && s.buildingsRev !== 0 ? `${worldKey}:${s.buildingsRev}` : "";
  if (key === buildingsKey || buildingsBusy) return;
  if (worldKey !== buildingsWorld) {
    // A building's page shown for one world is not kept for another.
    buildingsWorld = worldKey;
    if (store.state.building) store.update({ building: null });
  }
  if (!key) {
    buildingsKey = "";
    shownBuildings = [];
    map.setBuildings([]);
    return;
  }
  // A new world's buildings come at once; work moving on waits its turn.
  const first = buildingsAskedFor !== worldKey;
  if (first) buildingsPace.restart();
  const left = buildingsPace.left(performance.now());
  if (left > 0) {
    buildingsLater(left);
    return;
  }
  clearTimeout(buildingsTimer);
  buildingsTimer = 0;
  buildingsBusy = true;
  buildingsPace.asked(performance.now());
  buildingsAskedFor = worldKey;
  let ok = false;
  try {
    const { buildings } = await client.buildings();
    buildingsKey = key;
    shownBuildings = buildings;
    map.setBuildings(buildings);
    const page = store.state.building;
    if (page) store.update({ building: buildingPage(page.id, null) });
    ok = true;
  } catch (e) {
    console.warn(`tce: the buildings could not be read: ${String(e)}`);
    const page = store.state.building;
    if (page) store.update({ building: { ...page, error: errorText(e) } });
  } finally {
    buildingsBusy = false;
  }
  const answer = buildingsPace.answered(performance.now());
  // The map draws them in its next frame, which counts too (a hidden page has none until it
  // shows); but not a world's first, slow with all else the map then draws for the first time.
  cancelAnimationFrame(buildingsFrame);
  if (!first) {
    buildingsFrame = requestAnimationFrame((start) => {
      setTimeout(() => (answer.ms += performance.now() - start));
    });
  }
  // A failed ask is made again in its turn; without a connection, the next one's snapshot asks.
  if (ok || store.state.connection.state === "open") void syncBuildings();
}

/** `world:revision` of the deposits on the map. */
let depositsKey = "";
let depositsBusy = false;

/** Fetches the deposits when one was laid down, found or dug from. */
async function syncDeposits(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const goods = store.state.welcome?.goods ?? [];
  const key = world && s.depositsRev !== 0 ? `${store.state.epoch}:${world.worldId}:${s.depositsRev}` : "";
  if (key === depositsKey || depositsBusy) return;
  if (!key) {
    depositsKey = "";
    map.setDeposits([], goods);
    return;
  }
  depositsBusy = true;
  let ok = false;
  try {
    const { deposits } = await client.deposits();
    depositsKey = key;
    map.setDeposits(deposits, goods);
    ok = true;
  } catch (e) {
    console.warn(`tce: the deposits could not be read: ${String(e)}`);
  } finally {
    depositsBusy = false;
  }
  if (ok) void syncDeposits();
}

/** `world:revision` of the earthworks on the map. */
let earthworksKey = "";
let earthworksBusy = false;

/** Fetches the earthworks when one was begun or advanced, and with them the ground they changed. */
async function syncEarthworks(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const key = world && s.earthworksRev !== 0 ? `${store.state.epoch}:${world.worldId}:${s.earthworksRev}` : "";
  if (key === earthworksKey || earthworksBusy) return;
  if (!key) {
    earthworksKey = "";
    map.setEarthworks(null);
    return;
  }
  earthworksBusy = true;
  let ok = false;
  try {
    const info = await client.earthworks();
    earthworksKey = key;
    map.setEarthworks(info);
    ok = true;
  } catch (e) {
    console.warn(`tce: the earthworks could not be read: ${String(e)}`);
  } finally {
    earthworksBusy = false;
  }
  if (ok) void syncEarthworks();
}

/** `world:revision` of the crossings on the map. */
let crossingsKey = "";
let crossingsBusy = false;

/** Fetches the crossings over water when one was begun, worked on, opened, rotted or gave way. */
async function syncCrossings(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const key = world && s.crossingsRev !== 0 ? `${store.state.epoch}:${world.worldId}:${s.crossingsRev}` : "";
  if (key === crossingsKey || crossingsBusy) return;
  if (!key) {
    crossingsKey = "";
    map.setCrossings(null);
    return;
  }
  crossingsBusy = true;
  let ok = false;
  try {
    const info = await client.crossings();
    crossingsKey = key;
    map.setCrossings(info);
    ok = true;
  } catch (e) {
    console.warn(`tce: the crossings could not be read: ${String(e)}`);
  } finally {
    crossingsBusy = false;
  }
  if (ok) void syncCrossings();
}

/** `world:revision` of the ways on the map. */
let waysKey = "";
let waysBusy = false;

/** Fetches the ways when one was begun or changed, or a month's survey ranked them again. */
async function syncWays(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const key = world && s.waysRev !== 0 ? `${store.state.epoch}:${world.worldId}:${s.waysRev}` : "";
  if (key === waysKey || waysBusy) return;
  if (!key) {
    waysKey = "";
    map.setWays(null);
    return;
  }
  waysBusy = true;
  let ok = false;
  try {
    const info = await client.ways();
    waysKey = key;
    map.setWays(info);
    ok = true;
  } catch (e) {
    console.warn(`tce: the ways could not be read: ${String(e)}`);
  } finally {
    waysBusy = false;
  }
  if (ok) void syncWays();
}

/** `world:revision` of the boats and carts on the map. */
let vehiclesKey = "";
let vehiclesBusy = false;

/** Fetches the boats and carts when one was begun, worked on, made, moved, taken out or brought
 * in, or the goods aboard one changed. */
async function syncVehicles(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const key = world && s.vehiclesRev !== 0 ? `${store.state.epoch}:${world.worldId}:${s.vehiclesRev}` : "";
  if (key === vehiclesKey || vehiclesBusy) return;
  if (!key) {
    vehiclesKey = "";
    map.setVehicles(null);
    return;
  }
  vehiclesBusy = true;
  let ok = false;
  try {
    const info = await client.vehicles();
    vehiclesKey = key;
    map.setVehicles(info);
    ok = true;
  } catch (e) {
    console.warn(`tce: the boats and carts could not be read: ${String(e)}`);
  } finally {
    vehiclesBusy = false;
  }
  if (ok) void syncVehicles();
}

/** `world:revision` of the plans on the map. */
let plansKey = "";
let plansBusy = false;

/** Fetches the plans when one was put forward, passed or ended, a building was begun on ground
 * one reserves or one there fell, or the ways changed. */
async function syncPlans(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const key = world && s.plansRev !== 0 ? `${store.state.epoch}:${world.worldId}:${s.plansRev}` : "";
  if (key === plansKey || plansBusy) return;
  if (!key) {
    plansKey = "";
    map.setPlans(null);
    return;
  }
  plansBusy = true;
  let ok = false;
  try {
    const info = await client.plans();
    plansKey = key;
    map.setPlans(info);
    ok = true;
  } catch (e) {
    console.warn(`tce: the plans could not be read: ${String(e)}`);
  } finally {
    plansBusy = false;
  }
  if (ok) void syncPlans();
}

/** `world:revision` of the land map, while it is shown. */
let landKey = "";
let landBusy = false;

/** Fetches the land map while the Land toggle is on, again when a plot was laid, paid for or
 * reckoned (M8c slice CX). */
async function syncLand(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const shown = (byId("show-land") as HTMLInputElement).checked;
  const key = shown && world && s.landRev !== 0 ? `${store.state.epoch}:${world.worldId}:${s.landRev}` : "";
  if (key === landKey || landBusy) return;
  if (!key) {
    landKey = "";
    map.setLand(null);
    return;
  }
  landBusy = true;
  let ok = false;
  try {
    const info = await client.land();
    landKey = key;
    map.setLand(info);
    ok = true;
  } catch (e) {
    console.warn(`tce: the land map could not be read: ${String(e)}`);
  } finally {
    landBusy = false;
  }
  if (ok) void syncLand();
}

/** `world:revision` of the water on the map. */
let waterKey = "";
let waterBusy = false;

/** Fetches the wells, springs and places drawn at today when a well changed or a day passed. */
async function syncWater(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const key = world && s.waterRev !== 0 ? `${store.state.epoch}:${world.worldId}:${s.waterRev}` : "";
  if (key === waterKey || waterBusy) return;
  if (!key) {
    waterKey = "";
    map.setWater(null);
    return;
  }
  waterBusy = true;
  let ok = false;
  try {
    const info = await client.water();
    waterKey = key;
    map.setWater(info);
    ok = true;
  } catch (e) {
    console.warn(`tce: the water could not be read: ${String(e)}`);
  } finally {
    waterBusy = false;
  }
  if (ok) void syncWater();
}

/** The lens shown on the map (M6a slice BB, step three), and `world:revisions` of the one read. */
let lensLayer: LensLayer = "";
let lensKey = "";
let lensBusy = false;
let lensInfo: M.CoverageInfo | null = null;
let lensError = "";

/** Reads the Water lens again while one is shown, when the water changes and each day. */
async function syncLens(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const key =
    world && lensLayer ? `${store.state.epoch}:${world.worldId}:${lensId(lensLayer)}:${s.waterRev}:${s.weatherRev}:${lensId(lensLayer) === 2 ? s.clock?.minute : ""}` : "";
  if (key === lensKey || lensBusy) return;
  if (!key) {
    lensKey = "";
    lensInfo = null;
    lensError = "";
    map.setLens(null, "");
    renderLegend();
    return;
  }
  lensBusy = true;
  let ok = false;
  try {
    const requestedLens = lensId(lensLayer);
    const requestedEpoch = store.state.epoch;
    const result = await client.coverage(0, requestedLens);
    if (!lensLayer || lensId(lensLayer) !== requestedLens || store.state.epoch !== requestedEpoch) {
      queueMicrotask(() => void syncLens());
      return;
    }
    lensInfo = result;
    lensKey = key;
    lensError = "";
    ok = true;
  } catch (e) {
    lensError = `The lens could not be read: ${String(e)}`;
  } finally {
    lensBusy = false;
  }
  map.setLens(lensInfo, lensLayer);
  renderLegend();
  if (ok) void syncLens();
}

/** `epoch:world:day:waterRev` of the services read for the comparison, the world they belong to,
 * and when they were asked for. */
let servicesKey = "";
let servicesWorld = "";
let servicesBusy = false;
let servicesAskedAt = -Infinity;
/** An ask held back by the rate limit, so the last change is always fetched. */
let servicesTimer = 0;
/** Least real time between fetches of the services: each home's walk to water is searched. */
const SERVICES_REFRESH_MS = 2000;

/** The comparison is open and shown (a person inspected hides it). */
function servicesWanted(): boolean {
  return store.state.compareOpen && !store.state.selected;
}

/**
 * Reads every settlement's homes under the help-at-a-fire lens while the comparison is shown
 * (plan §8 34, first item): each home carries its water too, so one ask serves both. Again when
 * the water changes and each day.
 */
async function syncServices(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const worldKey = world ? `${store.state.epoch}:${world.worldId}` : "";
  if (worldKey !== servicesWorld || !servicesWanted()) {
    servicesWorld = worldKey;
    servicesKey = "";
    if (store.state.services || store.state.servicesError) store.update({ services: null, servicesError: null });
  }
  if (!world || !servicesWanted()) return;
  const day = Math.floor((s.clock?.minute ?? 0) / (24 * 60));
  const key = `${worldKey}:${day}:${s.waterRev}`;
  if (key === servicesKey || servicesBusy) return;
  const now = performance.now();
  const waited = now - servicesAskedAt;
  if (waited < SERVICES_REFRESH_MS) {
    if (!servicesTimer) {
      servicesTimer = window.setTimeout(() => {
        servicesTimer = 0;
        void syncServices();
      }, SERVICES_REFRESH_MS - waited);
    }
    return;
  }
  servicesBusy = true;
  servicesAskedAt = now;
  let ok = false;
  try {
    const services = await client.coverage(0, 2);
    if (servicesWorld === worldKey && servicesWanted()) {
      servicesKey = key;
      store.update({ services, servicesError: null });
      ok = true;
    }
  } catch (e) {
    if (servicesWorld === worldKey && servicesWanted()) store.update({ servicesError: errorText(e) });
  } finally {
    servicesBusy = false;
  }
  if (ok) void syncServices();
}

/** Shows the settlements side by side, or hides them; their services are read while shown. */
function setCompareOpen(open: boolean): void {
  store.update({ compareOpen: open });
  void syncServices();
}

/** The lens's legend: what it shows, over what, when and per what, its classes and its counts. */
function renderLegend(): void {
  const box = byId("lens-legend");
  box.replaceChildren();
  box.hidden = !lensLayer;
  if (!lensLayer) return;
  if (!lensInfo) {
    const p = document.createElement("p");
    p.className = lensError ? "lens-error" : "lens-loading";
    p.textContent = lensError || "Reading the lens…";
    box.append(p);
    return;
  }
  const l = legend(lensInfo, lensLayer);
  const title = document.createElement("h3");
  title.textContent = l.title;
  box.append(title);
  for (const line of l.lines) {
    const p = document.createElement("p");
    p.className = "lens-line";
    p.textContent = line;
    box.append(p);
  }
  const list = document.createElement("ul");
  list.className = "lens-classes";
  for (const c of l.classes) {
    const li = document.createElement("li");
    const swatch = document.createElement("span");
    swatch.className = c.hollow ? "swatch hollow" : "swatch";
    const colour = `#${c.colour.toString(16).padStart(6, "0")}`;
    if (c.hollow) swatch.style.borderColor = colour;
    else swatch.style.background = colour;
    li.append(swatch, document.createTextNode(c.label));
    list.append(li);
  }
  box.append(list);
  const counts = document.createElement("p");
  counts.className = "lens-counts";
  counts.textContent = l.counts;
  box.append(counts);
  if (lensLayer === "traffic" ? lensInfo.places.length === 0 : lensInfo.homes.length === 0) {
    const none = document.createElement("p");
    none.className = "lens-empty";
    none.textContent =
      lensLayer === "traffic" ? "No crossing or gate has passed anyone lately." : "No home stands here yet.";
    box.append(none);
  }
}

/** `world:revision` of the paths on the map. */
let pathsKey = "";
let pathsBusy = false;

/** Fetches the worn ground and trails when the host has surveyed them again. */
async function syncPaths(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const key = world && s.pathsRev !== 0 ? `${store.state.epoch}:${world.worldId}:${s.pathsRev}` : "";
  if (key === pathsKey || pathsBusy) return;
  if (!key) {
    pathsKey = "";
    map.setPaths(null);
    return;
  }
  pathsBusy = true;
  let ok = false;
  try {
    const paths = await client.paths();
    pathsKey = key;
    map.setPaths(paths);
    ok = true;
  } catch (e) {
    console.warn(`tce: the paths could not be read: ${String(e)}`);
  } finally {
    pathsBusy = false;
  }
  if (ok) void syncPaths();
}

/** `world:revision` of the markets shown, the world they belong to, and when they were asked for. */
let marketsKey = "";
let marketsWorld = "";
let marketsBusy = false;
let marketsAskedAt = -Infinity;
/** An ask held back by the rate limit, so the last change is always fetched. */
let marketsTimer = 0;
/** Least real time between fetches of the markets while they change, milliseconds. */
const MARKETS_REFRESH_MS = 1000;

/** Fetches the markets when terms were posted, a trade made or a want went unmet. */
async function syncMarkets(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const worldKey = world ? `${store.state.epoch}:${world.worldId}` : "";
  if (worldKey !== marketsWorld) {
    // Another world's markets are not shown while this one's are read.
    marketsWorld = worldKey;
    marketsKey = "";
    marketsAskedAt = -Infinity;
    store.update({ markets: null, marketsError: null });
  }
  if (!world) return;
  const key = s.marketsRev !== 0 ? `${worldKey}:${s.marketsRev}` : `${worldKey}:none`;
  if (key === marketsKey || marketsBusy) return;
  if (s.marketsRev === 0) {
    marketsKey = key;
    store.update({ markets: [], marketsError: null });
    return;
  }
  const now = performance.now();
  const waited = now - marketsAskedAt;
  if (waited < MARKETS_REFRESH_MS) {
    if (!marketsTimer) {
      marketsTimer = window.setTimeout(() => {
        marketsTimer = 0;
        void syncMarkets();
      }, MARKETS_REFRESH_MS - waited);
    }
    return;
  }
  marketsBusy = true;
  marketsAskedAt = now;
  let ok = false;
  try {
    const { markets } = await client.markets();
    if (marketsWorld === worldKey) {
      marketsKey = key;
      store.update({ markets, marketsError: null });
      ok = true;
    }
  } catch (e) {
    if (marketsWorld === worldKey) {
      store.update({ marketsError: e instanceof Error ? e.message : String(e) });
    }
  } finally {
    marketsBusy = false;
  }
  if (ok) void syncMarkets();
}

/** `world:revision` of the workshops shown, the world they belong to, and when they were asked for. */
let firmsKey = "";
let firmsWorld = "";
let firmsBusy = false;
let firmsAskedAt = -Infinity;
/** An ask held back by the rate limit, so the last change is always fetched. */
let firmsTimer = 0;
/** Least real time between fetches of the workshops while they change, milliseconds. */
const FIRMS_REFRESH_MS = 1000;

function errorText(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

/** Reads the page of workshop `id`, if it is still the one open. */
async function loadFirm(id: number): Promise<void> {
  try {
    const info = await client.firm(id);
    if (store.state.firm?.id === id) store.update({ firm: { id, info, error: null } });
  } catch (e) {
    const open = store.state.firm;
    if (open?.id === id) store.update({ firm: { id, info: open.info, error: errorText(e) } });
  }
}

/**
 * Fetches the workshops, and the page of the one open, when one opened, closed, made, sold, paid
 * or was reviewed.
 */
async function syncFirms(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const worldKey = world ? `${store.state.epoch}:${world.worldId}` : "";
  if (worldKey !== firmsWorld) {
    // Another world's workshops are not shown while this one's are read.
    firmsWorld = worldKey;
    firmsKey = "";
    firmsAskedAt = -Infinity;
    store.update({ firms: null, firmsError: null, firm: null });
  }
  if (!world) return;
  const key = s.firmsRev !== 0 ? `${worldKey}:${s.firmsRev}` : `${worldKey}:none`;
  if (key === firmsKey || firmsBusy) return;
  if (s.firmsRev === 0) {
    firmsKey = key;
    store.update({ firms: [], firmsError: null });
    return;
  }
  const now = performance.now();
  const waited = now - firmsAskedAt;
  if (waited < FIRMS_REFRESH_MS) {
    if (!firmsTimer) {
      firmsTimer = window.setTimeout(() => {
        firmsTimer = 0;
        void syncFirms();
      }, FIRMS_REFRESH_MS - waited);
    }
    return;
  }
  firmsBusy = true;
  firmsAskedAt = now;
  let ok = false;
  try {
    const { firms } = await client.firms();
    if (firmsWorld === worldKey) {
      firmsKey = key;
      store.update({ firms, firmsError: null });
      ok = true;
      const open = store.state.firm;
      if (open) await loadFirm(open.id);
    }
  } catch (e) {
    if (firmsWorld === worldKey) store.update({ firmsError: errorText(e) });
  } finally {
    firmsBusy = false;
  }
  if (ok) void syncFirms();
}

/** `world:revision` of the wealth measures shown, the world they belong to, and when they were asked for. */
let wealthKey = "";
let wealthWorld = "";
let wealthBusy = false;
let wealthAskedAt = -Infinity;
/** An ask held back by the rate limit, so the last change is always fetched. */
let wealthTimer = 0;
/** Least real time between fetches of the wealth measures, milliseconds. */
const WEALTH_REFRESH_MS = 2000;

/**
 * Fetches the wealth measures at the start of each month, when households form or end, and when
 * a year's measures are recorded.
 */
async function syncWealth(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const worldKey = world ? `${store.state.epoch}:${world.worldId}` : "";
  if (worldKey !== wealthWorld) {
    // Another world's measures are not shown while this one's are read, nor a settlement's page
    // shown for it.
    wealthWorld = worldKey;
    wealthKey = "";
    wealthAskedAt = -Infinity;
    store.update({ wealth: null, wealthError: null, settlementPage: null });
  }
  if (!world) return;
  const key = `${worldKey}:${s.wealthRev}`;
  if (key === wealthKey || wealthBusy) return;
  const now = performance.now();
  const waited = now - wealthAskedAt;
  if (waited < WEALTH_REFRESH_MS) {
    if (!wealthTimer) {
      wealthTimer = window.setTimeout(() => {
        wealthTimer = 0;
        void syncWealth();
      }, WEALTH_REFRESH_MS - waited);
    }
    return;
  }
  wealthBusy = true;
  wealthAskedAt = now;
  let ok = false;
  try {
    const wealth = await client.wealth();
    if (wealthWorld === worldKey) {
      wealthKey = key;
      store.update({ wealth, wealthError: null });
      ok = true;
    }
  } catch (e) {
    if (wealthWorld === worldKey) store.update({ wealthError: errorText(e) });
  } finally {
    wealthBusy = false;
  }
  if (ok) void syncWealth();
}

/** `world:revision` of the weather shown, the world it belongs to, and when it was asked for. */
let weatherKey = "";
let weatherWorld = "";
let weatherBusy = false;
let weatherAskedAt = -Infinity;
/** An ask held back by the rate limit, so the last change is always fetched. */
let weatherTimer = 0;
/** Least real time between fetches of the weather: the record changes every day lived. */
const WEATHER_REFRESH_MS = 2000;

/** Fetches every month's weather as days are lived (wire 1.24). */
async function syncWeather(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const worldKey = world ? `${store.state.epoch}:${world.worldId}` : "";
  if (worldKey !== weatherWorld) {
    // Another world's weather is not shown while this one's is read.
    weatherWorld = worldKey;
    weatherKey = "";
    weatherAskedAt = -Infinity;
    store.update({ weather: null, weatherError: null });
  }
  if (!world || !s.weatherRev) return;
  const key = `${worldKey}:${s.weatherRev}`;
  if (key === weatherKey || weatherBusy) return;
  const now = performance.now();
  const waited = now - weatherAskedAt;
  if (waited < WEATHER_REFRESH_MS) {
    if (!weatherTimer) {
      weatherTimer = window.setTimeout(() => {
        weatherTimer = 0;
        void syncWeather();
      }, WEATHER_REFRESH_MS - waited);
    }
    return;
  }
  weatherBusy = true;
  weatherAskedAt = now;
  let ok = false;
  try {
    const weather = await client.weather();
    if (weatherWorld === worldKey) {
      weatherKey = key;
      store.update({ weather, weatherError: null });
      ok = true;
    }
  } catch (e) {
    if (weatherWorld === worldKey) store.update({ weatherError: errorText(e) });
  } finally {
    weatherBusy = false;
  }
  if (ok) void syncWeather();
}

/** `world:year-month` of the standing shown, and the world it belongs to. */
let standingKey = "";
let standingWorld = "";
let standingBusy = false;

/**
 * Fetches each settlement's standing once a month: the kernel works it out on the first of each
 * month (ADR-0014 §3), so a new month is when it can have changed.
 */
async function syncStanding(): Promise<void> {
  const s = store.state;
  const world = s.snapshot?.world;
  const clock = s.snapshot?.clock;
  if (!world || !clock) return;
  const worldKey = world.worldId;
  if (worldKey !== standingWorld) {
    standingWorld = worldKey;
    standingKey = "";
    store.update({ standing: null, standingError: null });
  }
  const d = simDate(clock.minute);
  const key = `${worldKey}:${d.year}-${d.month}`;
  if (key === standingKey || standingBusy) return;
  standingBusy = true;
  try {
    const standing = await client.standing();
    if (standingWorld === worldKey) {
      standingKey = key;
      store.update({ standing, standingError: null });
    }
  } catch (e) {
    if (standingWorld === worldKey) store.update({ standingError: errorText(e) });
  } finally {
    standingBusy = false;
  }
}

/** `world:year-month-day` of the government shown, and the world it belongs to. */
let governmentKey = "";
let governmentWorld = "";
let governmentBusy = false;

/**
 * Fetches each settlement's polity once a day: proposals, gatherings and their decisions happen
 * at midnight (ADR-0013), and levies and asks during the day are tallied in the next fetch.
 */
async function syncGovernment(): Promise<void> {
  const s = store.state;
  const world = s.snapshot?.world;
  const clock = s.snapshot?.clock;
  if (!world || !clock) return;
  const worldKey = world.worldId;
  if (worldKey !== governmentWorld) {
    governmentWorld = worldKey;
    governmentKey = "";
    store.update({ government: null, governmentError: null });
  }
  const d = simDate(clock.minute);
  const key = `${worldKey}:${d.year}-${d.month}-${d.day}`;
  if (key === governmentKey || governmentBusy) return;
  governmentBusy = true;
  try {
    const government = await client.government();
    if (governmentWorld === worldKey) {
      governmentKey = key;
      store.update({ government, governmentError: null });
    }
  } catch (e) {
    if (governmentWorld === worldKey) store.update({ governmentError: errorText(e) });
  } finally {
    governmentBusy = false;
  }
}

/** `world:year-month-day` of the takings shown, and the world they belong to. */
let orderKey = "";
let orderWorld = "";
let orderBusy = false;

/**
 * Fetches the takings once a day: losses are found, word goes round and households choose at
 * midnight (ADR-0015); the day's takings are in the next fetch.
 */
async function syncOrder(): Promise<void> {
  const s = store.state;
  const world = s.snapshot?.world;
  const clock = s.snapshot?.clock;
  if (!world || !clock) return;
  const worldKey = world.worldId;
  if (worldKey !== orderWorld) {
    orderWorld = worldKey;
    orderKey = "";
    store.update({ order: null, orderError: null });
  }
  const d = simDate(clock.minute);
  const key = `${worldKey}:${d.year}-${d.month}-${d.day}`;
  if (key === orderKey || orderBusy) return;
  orderBusy = true;
  try {
    const order = await client.order();
    if (orderWorld === worldKey) {
      orderKey = key;
      store.update({ order, orderError: null });
    }
  } catch (e) {
    if (orderWorld === worldKey) store.update({ orderError: errorText(e) });
  } finally {
    orderBusy = false;
  }
}

/** `world:revision` of the knowledge shown, the world it belongs to, and when it was asked for. */
let knowledgeKey = "";
let knowledgeWorld = "";
let knowledgeBusy = false;
let knowledgeAskedAt = -Infinity;
/** An ask held back by the rate limit, so the last change is always fetched. */
let knowledgeTimer = 0;
/** Least real time between fetches of the knowledge, milliseconds. */
const KNOWLEDGE_REFRESH_MS = 2000;

/**
 * Fetches what each settlement knows whenever someone comes to know, learns toward, hears of or
 * loses a technique, and when people arrive, leave or die.
 */
async function syncKnowledge(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const worldKey = world ? `${store.state.epoch}:${world.worldId}` : "";
  if (worldKey !== knowledgeWorld) {
    // Another world's knowledge is not shown while this one's is read.
    knowledgeWorld = worldKey;
    knowledgeKey = "";
    knowledgeAskedAt = -Infinity;
    store.update({ knowledge: null, knowledgeError: null });
  }
  if (!world) return;
  const key = `${worldKey}:${s.knowledgeRev}`;
  if (key === knowledgeKey || knowledgeBusy) return;
  const now = performance.now();
  const waited = now - knowledgeAskedAt;
  if (waited < KNOWLEDGE_REFRESH_MS) {
    if (!knowledgeTimer) {
      knowledgeTimer = window.setTimeout(() => {
        knowledgeTimer = 0;
        void syncKnowledge();
      }, KNOWLEDGE_REFRESH_MS - waited);
    }
    return;
  }
  knowledgeBusy = true;
  knowledgeAskedAt = now;
  let ok = false;
  try {
    const knowledge = await client.knowledge();
    if (knowledgeWorld === worldKey) {
      knowledgeKey = key;
      store.update({ knowledge, knowledgeError: null });
      ok = true;
    }
  } catch (e) {
    if (knowledgeWorld === worldKey) store.update({ knowledgeError: errorText(e) });
  } finally {
    knowledgeBusy = false;
  }
  if (ok) void syncKnowledge();
}

/** What the progress shown was read at, and when it was asked for, as the knowledge's. */
let progressKey = "";
let progressWorld = "";
let progressBusy = false;
let progressAskedAt = -Infinity;
let progressTimer = 0;
/** Least real time between fetches of the progress, milliseconds. */
const PROGRESS_REFRESH_MS = 3000;

/**
 * Fetches what the world has found, uses and lost (wire 1.124) whenever what people know changes
 * and once a simulated day besides, as machines are built and wear out.
 */
async function syncProgress(): Promise<void> {
  const s = store.state.snapshot;
  const world = s?.world;
  const worldKey = world ? `${store.state.epoch}:${world.worldId}` : "";
  if (worldKey !== progressWorld) {
    progressWorld = worldKey;
    progressKey = "";
    progressAskedAt = -Infinity;
    store.update({ progress: null, progressError: null });
  }
  if (!world) return;
  const key = `${worldKey}:${s.knowledgeRev}:${Math.floor((s.clock?.minute ?? 0) / 1440)}`;
  if (key === progressKey || progressBusy) return;
  const waited = performance.now() - progressAskedAt;
  if (waited < PROGRESS_REFRESH_MS) {
    if (!progressTimer) {
      progressTimer = window.setTimeout(() => {
        progressTimer = 0;
        void syncProgress();
      }, PROGRESS_REFRESH_MS - waited);
    }
    return;
  }
  progressBusy = true;
  progressAskedAt = performance.now();
  let ok = false;
  try {
    const progress = await client.progress();
    if (progressWorld === worldKey) {
      progressKey = key;
      store.update({ progress, progressError: null });
      ok = true;
    }
  } catch (e) {
    if (progressWorld === worldKey) store.update({ progressError: errorText(e) });
  } finally {
    progressBusy = false;
  }
  if (ok) void syncProgress();
}

/** Whose facts the pages open now show: the person inspected and their household, the building's
 * household, the workshop's and the settlement's. */
function factsWanted(): FactAsk[] {
  const { selected, building, settlementPage, firm } = store.state;
  const out: FactAsk[] = [];
  if (selected) {
    out.push({ subject: "person", id: selected.id });
    if (selected.info?.alive) out.push({ subject: "household", id: selected.info.household });
  }
  if (building?.info) out.push({ subject: "household", id: building.info.household });
  if (settlementPage !== null) out.push({ subject: "settlement", id: settlementPage });
  if (firm) out.push({ subject: "firm", id: firm.id });
  return out.filter((a, i) => out.findIndex((b) => factKey(a) === factKey(b)) === i);
}

let factsKey = "";
let factsPages = "";
let factsBusy = false;
let factsAskedAt = -Infinity;
let factsTimer = 0;
/** The world and the moment each page's facts held were read at, by `factKey`. */
let factsReadAt: Record<string, string> = {};
/** Least real time between fetches of the same pages' facts, milliseconds. */
const FACTS_REFRESH_MS = 2000;

/**
 * Fetches the rows of facts of the pages open (wire 1.124): at once when a page opens, and again
 * as the world's clock moves (a settlement's once a simulated day).
 */
async function syncFacts(): Promise<void> {
  const s = store.state.snapshot;
  const worldKey = s?.world ? `${store.state.epoch}:${s.world.worldId}` : "";
  const wanted = worldKey ? factsWanted() : [];
  const pages = `${worldKey}|${wanted.map(factKey).join(" ")}`;
  if (wanted.length === 0) {
    factsPages = pages;
    factsKey = "";
    if (Object.keys(store.state.facts).length > 0) store.update({ facts: {} });
    return;
  }
  const minute = s?.clock?.minute ?? 0;
  const key = `${pages}@${wanted.map((ask) => factMoment(ask, minute)).join(" ")}`;
  if (key === factsKey || factsBusy) return;
  const waited = performance.now() - factsAskedAt;
  if (pages === factsPages && waited < FACTS_REFRESH_MS) {
    if (!factsTimer) {
      factsTimer = window.setTimeout(() => {
        factsTimer = 0;
        void syncFacts();
      }, FACTS_REFRESH_MS - waited);
    }
    return;
  }
  factsBusy = true;
  factsAskedAt = performance.now();
  factsPages = pages;
  factsKey = key;
  try {
    const facts: AppState["facts"] = {};
    const readAt: Record<string, string> = {};
    for (const ask of wanted) {
      const k = factKey(ask);
      const old = store.state.facts[k];
      const at = `${worldKey}@${factMoment(ask, minute)}`;
      if (old && factsReadAt[k] === at) {
        facts[k] = old;
        readAt[k] = at;
        continue;
      }
      try {
        const rows = await client.facts(ask.subject, ask.id);
        // Unchanged rows stay the same object, so a page showing them is not drawn again.
        facts[k] = old && JSON.stringify(old) === JSON.stringify(rows) ? old : rows;
        readAt[k] = at;
      } catch (e) {
        // A household that died out or a workshop gone has none; its page says so itself.
        console.debug(`tce: no facts of ${k}: ${errorText(e)}`);
      }
    }
    const now = store.state.snapshot?.world;
    if (now && `${store.state.epoch}:${now.worldId}` === worldKey) {
      factsReadAt = readAt;
      store.update({ facts });
    }
  } finally {
    factsBusy = false;
  }
  void syncFacts();
}
// A page opened or closed asks at once; the clock's moves come with each snapshot.
store.subscribe(() => void syncFacts());

/**
 * The observer introduces a technique to someone (god tool, ADR-0008 §6): they come to know it,
 * or with `awareOnly` only hear of it. The inspector and the knowledge panel are asked again.
 */
async function introduceTechnique(
  person: number,
  technique: number,
  awareOnly: boolean,
): Promise<void> {
  try {
    const body = await client.command(M.introduceTechnique(person, technique, awareOnly));
    const text = body.kind === "ack" && body.message ? body.message : "Introduced";
    store.update({ notice: { kind: "info", text } });
  } catch (e) {
    store.update({ notice: { kind: "error", text: errorText(e) } });
  }
  void refreshPerson(true);
}

/**
 * The observer whispers a true claim to someone, or tells them of an ideology (god tools, M4c
 * slice AJ, ADR-0016 §5). The kernel's reply says what reached them; the inspector is asked again.
 */
async function influence(payload: Uint8Array, fallback: string): Promise<void> {
  try {
    const body = await client.command(payload);
    const text = body.kind === "ack" && body.message ? body.message : fallback;
    store.update({ notice: { kind: "info", text } });
  } catch (e) {
    store.update({ notice: { kind: "error", text: errorText(e) } });
  }
  void refreshPerson(true);
}

const whisper = (person: number, claim: number): Promise<void> =>
  influence(M.whisper(person, claim), "Whispered");
const bless = (person: number, curse: boolean, days: number, share: number): Promise<void> =>
  influence(M.bless(person, curse, days, share), curse ? "Cursed" : "Blessed");
const tellOfIdeology = (person: number, ideology: number): Promise<void> =>
  influence(M.tellOfIdeology(person, ideology), "Told");
const plague = (person: number, disease: number): Promise<void> =>
  influence(M.plague(person, disease), "Brought");

/** Shakes the ground over the whole map; what fell shows in the snapshot that follows. */
const shake = (strength: number): Promise<void> => influence(M.shake(strength, 0n), "The ground shook");

/** Raises river reach `reach` to `dischargeM3s` for `days` days (wire 1.69, ADR-0022 §14). */
function raiseRiver(reach: number, dischargeM3s: number, days: number): Promise<void> {
  store.update({ toolPreview: null });
  return influence(M.raiseRiver(reach, dischargeM3s, days), "The river was raised");
}

/** Sends a storm today of `windMs` from `fromDeg`, then asks for the weather again at once: the
 * day's wind shows before the next day is lived (wire 1.69, ADR-0022 §14). */
async function sendStorm(windMs: number, fromDeg: number): Promise<void> {
  store.update({ toolPreview: null });
  await influence(M.sendStorm(windMs, fromDeg), "A storm was sent");
  weatherKey = "";
  void syncWeather();
}

/** Holds back the rain, then asks for the weather again at once: the hold shows before the next
 * day is lived. */
async function drought(months: number, depth: number): Promise<void> {
  await influence(M.drought(months, depth), "The rain is held back");
  weatherKey = "";
  void syncWeather();
}

/** Changes the climate, then asks for the weather again at once (wire 1.96). */
async function forceClimate(offsetC: number, wetFactor: number, rampYears: number): Promise<void> {
  await influence(M.forceClimate(offsetC, wetFactor, rampYears), "The climate is changed");
  weatherKey = "";
  void syncWeather();
}

/** Sets the pace of finding, then asks for the progress again at once (wire 1.125). */
async function setFindingPace(thousandths: number): Promise<void> {
  await influence(M.setFindingPace(thousandths), "The pace of finding is set");
  progressKey = "";
  progressAskedAt = -Infinity;
  void syncProgress();
}

// ---- Incidents (wire 1.64, M6a slice BB) -----------------------------------------------------

/** `epoch:world:revision:kind` of the incidents shown, and the world they belong to. */
let incidentsKey = "";
let incidentsWorld = "";
let incidentsBusy = false;
/** Rows a first page asks for: as many as are shown, so new incidents never cut the list short. */
const INCIDENT_PAGE = 50;

/** Fetches the incidents, and the page open, when an incident or what is known of one changes. */
async function syncIncidents(): Promise<void> {
  const s = store.state;
  const world = s.snapshot?.world;
  if (!world) return;
  if (world.worldId !== incidentsWorld) {
    incidentsWorld = world.worldId;
    incidentsKey = "";
    store.update({
      incidents: null,
      incidentsError: null,
      incidentPage: null,
      outbreakPage: null,
      conflagrationPage: null,
      quakePage: null,
      floodPage: null,
      stormPage: null,
      // A flood or storm shown for one world is not sent to another.
      toolPreview: null,
    });
  }
  const rev = s.snapshot?.incidentsRev ?? 0;
  const key = `${s.epoch}:${world.worldId}:${rev}:${s.incidentKind}`;
  if (key === incidentsKey || incidentsBusy) return;
  incidentsBusy = true;
  const worldKey = world.worldId;
  let ok = false;
  try {
    const shown = s.incidents?.rows.length ?? 0;
    const limit = Math.min(200, Math.max(INCIDENT_PAGE, shown));
    const incidents = await client.incidents(0, s.incidentKind, null, limit);
    if (incidentsWorld === worldKey) {
      incidentsKey = key;
      store.update({ incidents, incidentsError: null });
      ok = true;
    }
  } catch (e) {
    if (incidentsWorld === worldKey) store.update({ incidentsError: errorText(e) });
  } finally {
    incidentsBusy = false;
  }
  if (ok) {
    const page = store.state.incidentPage;
    if (page) void loadIncident(page.kind, page.id);
    const outbreak = store.state.outbreakPage;
    if (outbreak) void loadOutbreak(outbreak.id);
    const conflagration = store.state.conflagrationPage;
    if (conflagration) void loadConflagration(conflagration.id);
    const quake = store.state.quakePage;
    if (quake) void loadQuake(quake.id);
    const flood = store.state.floodPage;
    if (flood) void loadFlood(flood.id);
    const storm = store.state.stormPage;
    if (storm) void loadStorm(storm.id);
    void syncIncidents();
  }
}

/** Shows incidents of one kind (0 every kind) in the panel. */
function setIncidentKind(kind: number): void {
  if (kind === store.state.incidentKind) return;
  store.update({ incidentKind: kind, incidents: null, incidentsError: null });
  incidentsKey = "";
  void syncIncidents();
}

/** Reads the next page of incidents and adds it to those shown. */
async function moreIncidents(): Promise<void> {
  const shown = store.state.incidents;
  if (!shown?.next || incidentsBusy) return;
  incidentsBusy = true;
  try {
    const page = await client.incidents(0, store.state.incidentKind, shown.next, INCIDENT_PAGE);
    if (store.state.incidents === shown) {
      store.update({ incidents: { ...page, rows: [...shown.rows, ...page.rows] } });
    }
  } catch (e) {
    store.update({ incidentsError: errorText(e) });
  } finally {
    incidentsBusy = false;
  }
}

async function loadIncident(kind: number, id: number): Promise<void> {
  try {
    const info = await client.incident(kind, id);
    const page = store.state.incidentPage;
    if (page && page.kind === kind && page.id === id) {
      store.update({ incidentPage: { kind, id, info, error: null } });
    }
  } catch (e) {
    const page = store.state.incidentPage;
    if (page && page.kind === kind && page.id === id) {
      store.update({ incidentPage: { ...page, error: errorText(e) } });
    }
  }
}

async function loadOutbreak(id: number): Promise<void> {
  try {
    const info = await client.outbreak(id, 0);
    if (store.state.outbreakPage?.id === id) {
      store.update({ outbreakPage: { id, info, error: null } });
    }
  } catch (e) {
    const page = store.state.outbreakPage;
    if (page?.id === id) store.update({ outbreakPage: { ...page, error: errorText(e) } });
  }
}

async function loadConflagration(id: number): Promise<void> {
  try {
    const info = await client.conflagration(id);
    if (store.state.conflagrationPage?.id === id) {
      store.update({ conflagrationPage: { id, info, error: null } });
    }
  } catch (e) {
    const page = store.state.conflagrationPage;
    if (page?.id === id) store.update({ conflagrationPage: { ...page, error: errorText(e) } });
  }
}

async function loadQuake(id: number): Promise<void> {
  try {
    const info = await client.quake(id);
    if (store.state.quakePage?.id === id) {
      store.update({ quakePage: { id, info, error: null } });
    }
  } catch (e) {
    const page = store.state.quakePage;
    if (page?.id === id) store.update({ quakePage: { ...page, error: errorText(e) } });
  }
}

async function loadFlood(id: number): Promise<void> {
  try {
    const info = await client.flood(id);
    if (store.state.floodPage?.id === id) store.update({ floodPage: { id, info, error: null } });
  } catch (e) {
    const page = store.state.floodPage;
    if (page?.id === id) store.update({ floodPage: { ...page, error: errorText(e) } });
  }
}

async function loadStorm(id: number): Promise<void> {
  try {
    const info = await client.storm(id);
    if (store.state.stormPage?.id === id) store.update({ stormPage: { id, info, error: null } });
  } catch (e) {
    const page = store.state.stormPage;
    if (page?.id === id) store.update({ stormPage: { ...page, error: errorText(e) } });
  }
}

/** No page open in the Incidents panel. */
const NO_INCIDENT_PAGE = {
  incidentPage: null,
  outbreakPage: null,
  conflagrationPage: null,
  quakePage: null,
  floodPage: null,
  stormPage: null,
};

/** Opens an incident's page in the Incidents panel. */
function openIncident(kind: number, id: number): void {
  store.update({ ...NO_INCIDENT_PAGE, incidentPage: { kind, id, info: null, error: null } });
  void loadIncident(kind, id);
}

/** Opens an outbreak's page in the Incidents panel. */
function openOutbreak(id: number): void {
  store.update({ ...NO_INCIDENT_PAGE, outbreakPage: { id, info: null, error: null } });
  void loadOutbreak(id);
}

/** Opens a conflagration's page in the Incidents panel (wire 1.68). */
function openConflagration(id: number): void {
  store.update({ ...NO_INCIDENT_PAGE, conflagrationPage: { id, info: null, error: null } });
  void loadConflagration(id);
}

/** Opens a shaking's page in the Incidents panel (wire 1.91). */
function openQuake(id: number): void {
  store.update({ ...NO_INCIDENT_PAGE, quakePage: { id, info: null, error: null } });
  void loadQuake(id);
}

/** Opens a flood's page in the Incidents panel (wire 1.69). */
function openFlood(id: number): void {
  store.update({ ...NO_INCIDENT_PAGE, floodPage: { id, info: null, error: null } });
  void loadFlood(id);
}

/** Opens a storm's page in the Incidents panel (wire 1.69). */
function openStorm(id: number): void {
  store.update({ ...NO_INCIDENT_PAGE, stormPage: { id, info: null, error: null } });
  void loadStorm(id);
}

/** Back to the list of incidents. */
function closeIncidentPage(): void {
  store.update(NO_INCIDENT_PAGE);
}

/** Opens workshop `id`'s page in the workshops panel, or goes back to the list. */
function openFirm(id: number | null): void {
  store.update({ firm: id === null ? null : { id, info: null, error: null } });
  if (id !== null) void loadFirm(id);
}

let personBusy = false;
let personAskedAt = 0;
/** Another ask is due once the one on its way is answered. */
let personAgain = false;
/** An ask held back by the rate limit, so the inspector never stops on a stale answer. */
let personTimer = 0;

/** Asks the host about the inspected person again (at most once a second unless `force`). */
async function refreshPerson(force: boolean): Promise<void> {
  const selected = store.state.selected;
  if (!selected) return;
  if (personBusy) {
    personAgain = true;
    return;
  }
  const waited = performance.now() - personAskedAt;
  if (!force && waited < PERSON_REFRESH_MS) {
    if (!personTimer) {
      personTimer = window.setTimeout(() => {
        personTimer = 0;
        void refreshPerson(false);
      }, PERSON_REFRESH_MS - waited);
    }
    return;
  }
  personBusy = true;
  personAgain = false;
  personAskedAt = performance.now();
  const id = selected.id;
  try {
    const info = await client.person(id, DECISIONS_SHOWN);
    if (store.state.selected?.id === id) store.update({ selected: { id, info, error: null } });
  } catch (e) {
    const current = store.state.selected;
    if (current?.id === id) {
      const text = e instanceof HostError || e instanceof Error ? e.message : String(e);
      store.update({ selected: { id, info: current.info, error: text } });
    }
  } finally {
    personBusy = false;
  }
  // Someone else was chosen, or the world moved on, while this ask was on its way.
  if (personAgain) void refreshPerson(store.state.selected?.id !== id);
}

function select(id: number | null): void {
  toFind = null;
  map.setSelected(id);
  store.update({
    selected: id === null ? null : { id, info: null, error: null },
    // A person chosen, or empty ground clicked, shows in place of a building's or settlement's
    // page.
    building: null,
    settlementPage: null,
    // Following goes on with whoever is selected next, and ends with nobody selected.
    following: id !== null && store.state.following,
  });
  followSelected();
  viewReader.look();
  if (id !== null) void refreshPerson(true);
  // The person selected is the one followed: their settlement is lived in detail.
  const follow = id ?? 0;
  if (follow !== resolution.follow) {
    resolution.follow = follow;
    if (store.state.snapshot?.clock?.resolutionByFocus) sendResolution(true);
  }
}

map.onSelect = (id) => select(id);
map.onBuilding = (b) => openBuilding(b.id);
map.onUserMove = () => {
  toFind = null;
  if (!store.state.following) return;
  store.update({ following: false });
  followSelected();
};

/** Keeps the map centred on the person selected while following (plan §2), where the map draws
 * them each frame, at the zoom the viewer chose; following ends when they live no more, and goes
 * on while the page has yet to be told of them. */
function followSelected(): void {
  const { following, selected, snapshot, inView } = store.state;
  const id = following && snapshot && selected ? selected.id : null;
  const brief = id === null ? null : briefOf(snapshot, inView, id);
  if (following && snapshot && brief === null) store.update({ following: false });
  if (PANELS_ONLY) {
    if (brief) lookAt(brief.x, brief.y, 0);
    return;
  }
  map.setFollowing(brief === null ? null : id);
}

/** Brings the map up to a snapshot: its world, people and season, and each layer that changed. */
function drawSnapshot(snapshot: M.Snapshot): void {
  syncMap();
  map.setPeople(
    drawnPeople(snapshot),
    snapshot.settlements,
    snapshot.clock,
    snapshot.bands,
    snapshot.pace?.achievedSpeed ?? null,
  );
  followSelected();
  map.setSeason(seasonOf(snapshot.clock));
  void syncFields();
  void syncBuildings();
  void syncPaths();
  void syncDeposits();
  void syncEarthworks();
  void syncCrossings();
  void syncWays();
  void syncVehicles();
  void syncPlans();
  void syncLand();
  void syncWater();
  void syncLens();
}

/** The map was emptied: every layer is asked for again, though nothing on it may have changed. */
function forgetLayers(): void {
  fieldsKey = "";
  buildingsKey = "";
  buildingsAskedFor = "";
  pathsKey = "";
  depositsKey = "";
  earthworksKey = "";
  crossingsKey = "";
  waysKey = "";
  vehiclesKey = "";
  plansKey = "";
  landKey = "";
  waterKey = "";
  lensKey = "";
}

function syncMap(): void {
  if (!store.state.mapAvailable) return;
  const world = store.state.snapshot?.world ?? null;
  const key = world ? `${store.state.epoch}:${world.worldId}` : "";
  if (key === shownWorld) return;
  shownWorld = key;
  forgetLayers();
  if (world) void map.show(world, client);
  else map.clear();
}

/** The observer's choice of which settlements are lived in detail (wire 1.93, ADR-0032 §6): the
 * settlement last chosen, those held, and the person followed (the one selected, wire 1.94); the
 * host keeps whether it is on. */
const resolution = { focus: 0, pins: new Set<number>(), follow: 0 };

function sendResolution(on: boolean): void {
  // A spectator's commands are refused (ADR-0039 §6); choosing a settlement only looks at it.
  if (!mayCommand(store.state.viewers)) return;
  void command(M.setResolution(on, resolution.focus, [...resolution.pins], resolution.follow));
}

async function command(payload: Uint8Array): Promise<void> {
  await client.command(payload);
}

map.onStatus = (status) => store.update({ map: status });

/** Who holds a field and on what terms, after a separator; nothing while the page has yet to be
 * told whether its households live. */
function tenureWords(f: M.FieldInfo): string {
  const living = livingOf(store.state.snapshot, store.state.inView, [f.household, f.holder]);
  return living ? `; ${tenureText(f, living)}` : "";
}

const readout = byId("readout");
const IDLE_READOUT = "Point at the map for coordinates and elevation";
readout.textContent = IDLE_READOUT;
readout.classList.add("idle");
map.onPointer = (info: PointerInfo | null) => {
  readout.classList.toggle("idle", !info);
  const homes = info?.field ? [info.field.household, info.field.holder] : [];
  if (homes.join() !== pointedHomes.join()) {
    pointedHomes = homes;
    viewReader.look();
  }
  if (!info) {
    readout.textContent = IDLE_READOUT;
    return;
  }
  const height = info.elevationM === null ? "" : ` · ${Math.round(info.elevationM)} m`;
  // Wire 1.115: the field work its household would hire for it now, if any.
  const hire = info.field ? hireText(info.field, store.state.welcome?.goods ?? []) : "";
  // Wire 1.116: where its reaped sheaves lie, at the field and at home.
  const sheaves = info.field ? sheavesText(info.field) : "";
  const field = info.field
    ? ` · field: ${info.field.status}${tenureWords(info.field)}${sheaves ? `; ${sheaves}` : ""}${hire ? `; ${hire}` : ""}`
    : "";
  const path = info.path && !info.building ? ` · ${pathWords(info.path)}` : "";
  const building = info.building ? ` · ${buildingWords(info.building)}` : "";
  const deposit = info.deposit ? ` · ${depositWords(info.deposit, store.state.welcome?.goods ?? [])}` : "";
  const earthwork = info.earthwork ? ` · ${info.earthwork.words}` : "";
  const crossing = info.crossing ? ` · ${info.crossing.words}` : "";
  const way = info.way && !info.crossing ? ` · ${wayWords(info.way.way, info.way.segment)}` : "";
  // M10b slice DY: the street lamp, else the gas main, under the pointer.
  const gas = info.lamp ? ` · ${info.lamp.words}` : info.main ? ` · ${info.main.words}` : "";
  // M11a: the line of current under the pointer.
  const current = info.current ? ` · ${info.current.words}` : "";
  const vehicle = info.vehicle ? ` · ${info.vehicle.words}` : "";
  const plan = info.plan ? ` · ${planWords(info.plan)}` : "";
  const land = info.land ? ` · ${landWords(info.land)}` : "";
  const flowing =
    (info.water === "river" || info.water === "lake") && info.flow !== null ? `, ${flowWords(info.flow)}` : "";
  const home = info.home ? ` · ${info.home.name}: ${info.home.words.join("; ")}` : "";
  const place = info.place ? ` · ${info.place.name}: ${info.place.words.join("; ")}` : "";
  const mill = info.mill ? ` · ${info.mill.words}` : "";
  // Wire 1.113: the tip whose ground is under the pointer; wire 1.116: how full, in numbers.
  const fill = info.tip ? tipFillText(info.tip) : "";
  const tip = info.tip ? ` · ${info.tip.words}${fill ? ` (${fill})` : ""}` : "";
  const source = info.well
    ? ` · ${info.well.words}${info.well.fouled ? ` · ${info.well.fouled}` : ""}`
    : info.spring
      ? ` · ${springWords(info.spring)}`
      : info.bank
        ? ` · ${bankWords(info.bank)}`
        : "";
  readout.textContent =
    `${formatDistance(info.xM)} E, ${formatDistance(info.yM)} S · cell ${info.cellX}, ${info.cellY}` +
    `${height} · ${info.water ?? ""}${flowing}${home}${place}${vehicle}${crossing}${way}${gas}${current}${plan}${land}${tip}${mill}${source}${path}${field}${building}${earthwork}${deposit}`;
};

const scaleBar = byId("scalebar-bar");
const scaleText = byId("scalebar-text");
map.onCamera = () => {
  viewReader.look();
  const pxPerM = map.scale;
  if (!(pxPerM > 0)) return;
  let metres = 1;
  for (const step of [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10_000, 20_000]) {
    metres = step;
    if (step * pxPerM >= 70) break;
  }
  scaleBar.style.width = `${Math.round(metres * pxPerM)}px`;
  scaleText.textContent = formatDistance(metres);
};

byId("zoom-in").addEventListener("click", () => map.zoomBy(1.5));
byId("zoom-out").addEventListener("click", () => map.zoomBy(1 / 1.5));
byId("zoom-fit").addEventListener("click", () => map.fit());
byId("show-rivers").addEventListener("change", (event) => {
  map.setRiversVisible((event.target as HTMLInputElement).checked);
});
byId("show-land").addEventListener("change", () => void syncLand());
byId("lens").addEventListener("change", (event) => {
  const previousLens = lensLayer ? lensId(lensLayer) : 0;
  lensLayer = (event.target as HTMLSelectElement).value as LensLayer;
  if (!lensLayer || lensId(lensLayer) !== previousLens) {
    lensInfo = null;
    lensKey = "";
    lensError = "";
  }
  // A layer of the lens already read is shown at once; the lens is read again if it is stale.
  map.setLens(lensInfo, lensLayer);
  renderLegend();
  void syncLens();
});

bindUi(store, {
  newWorld: (args) => command(M.newWorld(args)),
  save: (label) => command(M.saveWorld(label)),
  listSaves: () => client.saves(),
  load: (file) => command(M.loadWorld(file)),
  setClock: (paused, speed) => command(M.setClock(paused, speed)),
  cancelTask: () => command(M.cancelTask()),
  handOver: (to) => client.handOver(to),
  recover: (accept) => command(M.recoverWorld(accept)),
  retryMap: () => {
    shownWorld = "";
    if (store.state.snapshot) drawSnapshot(store.state.snapshot);
  },
  select,
  setFollowing: (on) => {
    store.update({ following: on && store.state.selected !== null });
    followSelected();
  },
  focusPerson: (id) => {
    select(id);
    toFind = id;
    findPerson();
  },
  focusSettlement,
  setResolutionByFocus: (on) => sendResolution(on),
  pinSettlement: (id, pinned) => {
    if (pinned) resolution.pins.add(id);
    else resolution.pins.delete(id);
    sendResolution(store.state.snapshot?.clock?.resolutionByFocus ?? false);
  },
  resolutionPins: () => [...resolution.pins].sort((a, b) => a - b),
  locate: (xM, yM) => lookAt(xM, yM, 1),
  openFirm,
  openBuilding,
  closeBuilding,
  openSettlement,
  closeSettlement,
  setCompareOpen,
  setIncidentKind,
  moreIncidents: () => void moreIncidents(),
  openIncident,
  openOutbreak,
  openConflagration,
  openQuake,
  openFlood,
  openStorm,
  closeIncidentPage,
  runAhead: async (minutes, skip, stopOn) => {
    const clock = store.state.snapshot?.clock;
    // The host is told whom the observer follows only while resolutions go by the focus; a skip
    // keeps that person's decisions, so it is told before one too.
    if (clock && skip && !clock.resolutionByFocus) sendResolution(false);
    if (clock) await command(M.runUntil(clock.minute + minutes, skip, stopOn));
  },
  setPlacing,
  setPlacingDeposit,
  introduceTechnique,
  whisper,
  tellOfIdeology,
  plague,
  bless,
  setPlacingAgitator,
  setPlacingWave,
  setPlacingFire,
  setPlacingRiver,
  setPlacingRemoval,
  previewStorm: () => store.update({ toolPreview: store.state.toolPreview?.kind === "storm" ? null : { kind: "storm" } }),
  closeToolPreview: () => store.update({ toolPreview: null }),
  raiseRiver,
  sendStorm,
  removeDeposit,
  drought,
  forceClimate,
  setFindingPace,
  shake,
});

/**
 * Arms or disarms the map tool that sends families where the map is clicked, and sets how many
 * come together.
 */
function setPlacing(on: boolean, families = store.state.placeFamilies): void {
  store.update({
    placing: on,
    placeFamilies: families,
    placingDeposit: false,
    placingAgitator: false,
    placingWave: false,
    placingFire: false,
    placingRiver: false,
    placingRemoval: false,
  });
  map.setPlacing(on);
}

/**
 * Arms or disarms the map tool that sends an agitator holding `ideology` (an index into
 * Welcome.ideologies) where the map is clicked (M4c slice AJ).
 */
function setPlacingAgitator(on: boolean, ideology: number): void {
  store.update({
    placingAgitator: on,
    agitatorIdeology: ideology,
    placing: false,
    placingDeposit: false,
    placingWave: false,
    placingFire: false,
    placingRiver: false,
    placingRemoval: false,
  });
  map.setPlacing(on);
}

/**
 * Arms or disarms the map tool that sends a migration wave where the map is clicked (M5a slice
 * AN): `households` households over `days` days, each carrying `months` months of food.
 */
function setPlacingWave(on: boolean, households: number, days: number, months: number): void {
  store.update({
    placingWave: on,
    waveHouseholds: households,
    waveDays: days,
    waveMonths: months,
    placing: false,
    placingDeposit: false,
    placingAgitator: false,
    placingFire: false,
    placingRiver: false,
    placingRemoval: false,
  });
  map.setPlacing(on);
}

/**
 * Arms or disarms the map tool that sets alight the building clicked (M6b slice BC, ADR-0022
 * §14): its covering catches, and what follows is the fire's and people's.
 */
function setPlacingFire(on: boolean): void {
  store.update({
    // Armed, it shows its own preview (today's wind and fuel dryness) in place of any other.
    ...(on ? { toolPreview: null } : {}),
    placingFire: on,
    placing: false,
    placingDeposit: false,
    placingAgitator: false,
    placingWave: false,
    placingRiver: false,
    placingRemoval: false,
  });
  map.setPlacing(on);
}

/**
 * Arms or disarms the map tool that chooses the river reach clicked (wire 1.69, ADR-0022 §14):
 * the reach is shown with its flow, and raised only when the observer says so.
 */
function setPlacingRiver(on: boolean): void {
  store.update({
    placingRiver: on,
    placing: false,
    placingDeposit: false,
    placingAgitator: false,
    placingWave: false,
    placingFire: false,
    placingRemoval: false,
  });
  map.setPlacing(on);
}

/**
 * Arms or disarms the map tool that lays down a deposit of `good` (a content id) where the map is
 * clicked, showing at the surface or buried (M3b slice Q).
 */
function setPlacingDeposit(on: boolean, good: string, exposed: boolean): void {
  store.update({
    placingDeposit: on,
    depositGood: good,
    depositExposed: exposed,
    placing: false,
    placingAgitator: false,
    placingWave: false,
    placingFire: false,
    placingRiver: false,
    placingRemoval: false,
  });
  map.setPlacing(on);
}

/**
 * Arms or disarms the map tool that chooses the deposit clicked (wire 1.117; ADR-0010 §1 amended
 * 2026-12-03): the deposit is shown with what is left in it, and removed only when the observer
 * says so.
 */
function setPlacingRemoval(on: boolean): void {
  store.update({
    placingRemoval: on,
    placing: false,
    placingDeposit: false,
    placingAgitator: false,
    placingWave: false,
    placingFire: false,
    placingRiver: false,
  });
  map.setPlacing(on);
}

/** Takes what is left in deposit `id` out of the ground (wire 1.117), then reads the deposits
 * again at once so its page says so. */
async function removeDeposit(id: number): Promise<void> {
  store.update({ toolPreview: null });
  await influence(M.removeDeposit(id), "What was left was taken out of the ground");
  depositsKey = "";
  void syncDeposits();
}

/** The radius, metres, of a deposit the observer lays down. */
const PLACED_DEPOSIT_RADIUS_M = 10;

map.onPlace = (xM, yM) => {
  if (store.state.placingRemoval) {
    setPlacingRemoval(false);
    const deposit = map.depositUnder(xM, yM);
    if (!deposit) {
      store.update({ notice: { kind: "error", text: "There is no deposit there to remove" } });
      return;
    }
    if (!(deposit.leftKg > 0)) {
      store.update({ notice: { kind: "error", text: "That deposit has nothing left in it to remove" } });
      return;
    }
    store.update({ toolPreview: { kind: "deposit", deposit, pit: map.pitOn(deposit.id) } });
    return;
  }
  if (store.state.placingRiver) {
    setPlacingRiver(false);
    const reach = map.reachNear(xM, yM);
    if (!reach) {
      store.update({ notice: { kind: "error", text: "There is no river there to raise" } });
      return;
    }
    const { id, widthM, dischargeM3s } = reach;
    store.update({ toolPreview: { kind: "river", reach: id, widthM, dischargeM3s, flow: map.riverFlow() } });
    return;
  }
  if (store.state.placingFire) {
    setPlacingFire(false);
    const building = map.buildingUnder(xM, yM);
    if (!building) {
      store.update({ notice: { kind: "error", text: "There is no building there to set alight" } });
      return;
    }
    void influence(M.setFire(building.id), "A building was set alight");
    return;
  }
  if (store.state.placingWave) {
    const { waveHouseholds, waveDays, waveMonths } = store.state;
    setPlacingWave(false, waveHouseholds, waveDays, waveMonths);
    void influence(M.sendWave(xM, yM, waveHouseholds, waveDays, waveMonths), "A wave was sent");
    return;
  }
  if (store.state.placingAgitator) {
    const ideology = store.state.agitatorIdeology;
    setPlacingAgitator(false, ideology);
    void influence(M.sendAgitator(xM, yM, ideology), "An agitator was sent");
    return;
  }
  if (store.state.placingDeposit) {
    const { depositGood, depositExposed } = store.state;
    setPlacingDeposit(false, depositGood, depositExposed);
    void (async () => {
      try {
        const body = await client.command(
          M.placeDeposit(xM, yM, depositGood, PLACED_DEPOSIT_RADIUS_M, depositExposed),
        );
        const text = body.kind === "ack" && body.message ? body.message : "A deposit was laid down";
        store.update({ notice: { kind: "info", text } });
      } catch (e) {
        const text = e instanceof HostError ? e.message : String(e);
        store.update({ notice: { kind: "error", text } });
      }
    })();
    return;
  }
  setPlacing(false);
  void (async () => {
    try {
      const body = await client.command(M.spawnFamily(xM, yM, store.state.placeFamilies));
      const text = body.kind === "ack" && body.message ? body.message : "A family arrived";
      store.update({ notice: { kind: "info", text } });
    } catch (e) {
      const text = e instanceof HostError ? e.message : String(e);
      store.update({ notice: { kind: "error", text } });
    }
  })();
};

document.addEventListener("keydown", (event) => {
  // A building's page, or a settlement's, closes on Escape, unless an armed map tool or an open
  // dialog takes it.
  const s = store.state;
  const armed =
    s.placing ||
    s.placingDeposit ||
    s.placingAgitator ||
    s.placingFire ||
    s.placingRiver ||
    s.placingRemoval ||
    s.placingWave;
  if (event.key === "Escape" && !armed && !document.querySelector("dialog[open]")) {
    if (s.building) closeBuilding();
    else if (s.settlementPage !== null) closeSettlement();
  }
  if (event.key === "Escape" && store.state.placing) setPlacing(false);
  if (event.key === "Escape" && store.state.placingDeposit) {
    setPlacingDeposit(false, store.state.depositGood, store.state.depositExposed);
  }
  if (event.key === "Escape" && store.state.placingAgitator) {
    setPlacingAgitator(false, store.state.agitatorIdeology);
  }
  if (event.key === "Escape" && store.state.placingFire) setPlacingFire(false);
  if (event.key === "Escape" && store.state.placingRiver) setPlacingRiver(false);
  if (event.key === "Escape" && store.state.placingRemoval) setPlacingRemoval(false);
  if (event.key === "Escape" && store.state.placingWave) {
    const { waveHouseholds, waveDays, waveMonths } = store.state;
    setPlacingWave(false, waveHouseholds, waveDays, waveMonths);
  }
});

/** Test and debugging hooks (mirrors Genesis's window.__OBS__). Plain data only. */
const hooks = {
  state: () => {
    const s = store.state;
    const world = s.snapshot?.world;
    return {
      connection: s.connection.state,
      welcomed: !!s.welcome,
      /** Who watches and who drives (wire 1.110). */
      viewers: s.viewers,
      epoch: s.epoch,
      world: world ? { ...world, seed: world.seed.toString() } : null,
      clock: s.snapshot?.clock ?? null,
      /** How the world keeps up with the speed chosen (wire 1.126). */
      pace: s.snapshot?.pace ?? null,
      task: s.snapshot?.task ?? null,
      recovery: s.snapshot?.recovery ?? null,
      lastError: s.snapshot?.lastError ?? null,
      events: s.events.map((e) => ({ kind: e.kind, text: e.text })),
      people: s.snapshot?.people.length ?? 0,
      settlements:
        s.snapshot?.settlements.map((x) => ({
          id: x.id,
          name: x.name,
          population: x.population,
          founding: x.founding,
          abandoned: x.abandonedMinute >= 0,
          year: x.year,
          contacts: x.contacts,
          coalitions: x.coalitions,
          style: x.style,
          householdResolved: x.householdResolved,
          foundingCulture: x.foundingCulture,
          foundingCultureName: x.foundingCultureName,
        })) ?? [],
      fieldsRev: s.snapshot?.fieldsRev ?? 0,
      buildingsRev: s.snapshot?.buildingsRev ?? 0,
      marketsRev: s.snapshot?.marketsRev ?? 0,
      firmsRev: s.snapshot?.firmsRev ?? 0,
      wealthRev: s.snapshot?.wealthRev ?? 0,
      knowledgeRev: s.snapshot?.knowledgeRev ?? 0,
      depositsRev: s.snapshot?.depositsRev ?? 0,
      earthworksRev: s.snapshot?.earthworksRev ?? 0,
      crossingsRev: s.snapshot?.crossingsRev ?? 0,
      waysRev: s.snapshot?.waysRev ?? 0,
      vehiclesRev: s.snapshot?.vehiclesRev ?? 0,
      plansRev: s.snapshot?.plansRev ?? 0,
      landRev: s.snapshot?.landRev ?? 0,
      waterRev: s.snapshot?.waterRev ?? 0,
      weatherRev: s.snapshot?.weatherRev ?? 0,
      weather: s.weather
        ? {
            months: s.weather.months.length,
            today: s.weather.today?.words ?? null,
            snowLineM: s.weather.today?.snowLineM ?? null,
            // Wire 1.122: the moisture of extinction and the kernel's verdict on today's fuel.
            fuelExtinction: s.weather.today?.fuelExtinction ?? null,
            fuelTooDamp: s.weather.today?.fuelTooDamp ?? null,
            annualMm: s.weather.annualMm,
          }
        : null,
      government: s.government
        ? {
            minute: s.government.minute,
            polities: s.government.polities.map((p) => ({
              name: p.name,
              members: p.members,
              custom: p.custom,
              store: p.store,
              offices: p.offices,
              label: p.label,
              labelWhy: p.labelWhy,
              gatheringLaw: p.gatheringLaw,
              gatheringCases: p.gatheringCases,
              customHistory: p.customHistory,
              revolts: p.revolts,
              coups: p.coups,
              relations: p.relations,
              petitions: p.petitions,
              refusals: p.refusals,
              settlements: p.settlements,
              ended: p.ended,
              laws: p.laws.map((l) => ({
                what: l.what,
                status: l.status,
                outcome: l.outcome,
                decision: l.decision,
                stances: l.stances.length,
                known: l.known,
              })),
            })),
            sieges: s.government.sieges,
          }
        : null,
      incidentKind: s.incidentKind,
      incidents: s.incidents
        ? {
            next: s.incidents.next,
            totals: s.incidents.totals,
            outbreaks: s.incidents.outbreaks,
            quakes: s.incidents.quakes,
            floods: s.incidents.floods,
            storms: s.incidents.storms,
            rows: s.incidents.rows.map((r) => ({
              kind: r.kind,
              id: r.id,
              who: r.whoName,
              happened: r.happened,
              known: r.known,
              polity: r.polity,
              observer: r.observer,
              outbreak: r.outbreak,
              quake: r.quake,
              flood: r.flood,
              storm: r.storm,
            })),
          }
        : null,
      incidentPage: s.incidentPage?.info
        ? {
            kind: s.incidentPage.kind,
            id: s.incidentPage.id,
            steps: s.incidentPage.info.steps,
            links: s.incidentPage.info.links,
            truth: s.incidentPage.info.truth,
            knowledge: s.incidentPage.info.knowledge,
            polity: s.incidentPage.info.polity,
          }
        : null,
      outbreakPage: s.outbreakPage?.info
        ? {
            row: s.outbreakPage.info.row,
            cause: s.outbreakPage.info.cause,
            routes: s.outbreakPage.info.routes,
            sources: s.outbreakPage.info.sources,
            members: s.outbreakPage.info.members.length,
            membersTotal: s.outbreakPage.info.membersTotal,
          }
        : null,
      conflagrationPage: s.conflagrationPage?.info
        ? {
            row: s.conflagrationPage.info.row,
            cause: s.conflagrationPage.info.cause,
            weather: s.conflagrationPage.info.weather,
            fires: s.conflagrationPage.info.fires.length,
            held: s.conflagrationPage.info.held,
          }
        : null,
      quakePage: s.quakePage?.info
        ? {
            row: s.quakePage.info.row,
            cause: s.quakePage.info.cause,
            summary: s.quakePage.info.summary,
            incidents: s.quakePage.info.incidents.length,
          }
        : null,
      floodPage: s.floodPage?.info
        ? {
            row: s.floodPage.info.row,
            cause: s.floodPage.info.cause,
            causeLink: s.floodPage.info.causeLink,
            summary: s.floodPage.info.summary,
            incidents: s.floodPage.info.incidents.length,
          }
        : null,
      stormPage: s.stormPage?.info
        ? {
            row: s.stormPage.info.row,
            cause: s.stormPage.info.cause,
            causeLink: s.stormPage.info.causeLink,
            summary: s.stormPage.info.summary,
            incidents: s.stormPage.info.incidents.length,
          }
        : null,
      toolPreview: s.toolPreview,
      order: s.order
        ? {
            minute: s.order.minute,
            attempts: s.order.attempts,
            takings: s.order.takings,
            seen: s.order.seen,
            demands: s.order.demands,
            refusals: s.order.refusals,
            cases: s.order.cases,
            found: s.order.found,
            incidents: s.order.incidents.map((i) => ({
              id: i.id,
              outcome: i.outcome,
              actor: i.actorName,
              target: i.targetName,
              seenBy: i.seenBy.length,
              watch: i.watch,
            })),
            known: s.order.known.map((k) => ({
              incident: k.incident,
              knowTaker: k.knowTaker,
              sources: k.sources,
              response: k.response,
              owed: k.owed,
              case: k.case,
            })),
          }
        : null,
      standing: s.standing
        ? {
            minute: s.standing.minute,
            ties: s.standing.ties,
            letGo: s.standing.letGo,
            settlements: s.standing.settlements.map((x) => ({
              name: x.name,
              adults: x.adults,
              notables: x.rows.filter((r) => r.notable).map((r) => r.name),
              rows: x.rows.length,
            })),
          }
        : null,
      /** What the world has found, uses and lost, and the open pages' rows (wire 1.124). */
      progress: s.progress
        ? {
            ...s.progress,
            techniques: s.progress.techniques.map((t) => ({
              ...t,
              id: s.welcome?.techniques[t.technique]?.id ?? "",
            })),
          }
        : null,
      facts: s.facts,
      knowledge: s.knowledge
        ? s.knowledge.settlements.map((x) => ({
            name: x.name,
            techniques: x.techniques.map((t) => ({
              id: s.welcome?.techniques[t.technique]?.id ?? "",
              known: t.known,
              knowers: t.knowers.length,
              learners: t.learners.length,
              heard: t.heard.length,
              status: t.status,
              history: t.history,
            })),
          }))
        : null,
      wealth: s.wealth
        ? {
            regime: s.wealth.regimeName,
            settlements: s.wealth.settlements.map((x) => ({
              name: x.name,
              people: x.now?.people ?? 0,
              households: x.households.length,
              history: x.history.map((y) => y.year),
              holdingNone: x.now?.holdingNone ?? null,
              commonHa: x.now?.commonHa ?? null,
              id: x.settlement,
              /** Its people a year (wire 1.118). */
              peopleYears: x.peopleYears,
              /** Its travel, the year before and this year so far (wire 1.121). */
              travel: x.travel,
            })),
          }
        : null,
      firms:
        s.firms?.map((f) => ({
          id: f.id,
          name: f.name,
          open: f.open,
          record: f.record,
          hiringH: f.hiringH,
        })) ?? null,
      firm: s.firm
        ? {
            id: s.firm.id,
            name: s.firm.info?.brief.name ?? null,
            entries: s.firm.info?.entries.length ?? 0,
            months: s.firm.info?.months.length ?? 0,
            wage: s.firm.info?.wage?.text ?? null,
            error: s.firm.error,
          }
        : null,
      markets:
        s.markets?.map((m) => ({
          settlement: m.settlementName,
          money: m.money,
          goods: m.goods.length,
          offers: m.offers.length,
          trades: m.recent.length,
          outsiders: m.outsiders,
          between: m.between,
          onTheWay: m.onTheWay,
          fromElsewhere: m.recent.filter((t) => t.from !== 0).map((t) => t.text),
        })) ?? null,
      chronicle: s.chronicle.map((e) => e.spans.map((x) => x.text).join("")),
      following: s.following,
      /** The settlement whose page is open (plan §8 34). */
      settlementPage: s.settlementPage,
      /** The building whose page is open (plan §2, core loop 3). */
      building: s.building
        ? {
            id: s.building.id,
            listed: s.building.info !== null,
            fireId: s.building.info?.fireId ?? 0,
            error: s.building.error,
          }
        : null,
      selected: s.selected
        ? {
            id: s.selected.id,
            name: s.selected.info?.name ?? null,
            settlement: s.selected.info?.settlement ?? null,
            doing: s.selected.info?.doing ?? null,
            untilMinute: s.selected.info?.untilMinute ?? null,
            residence: s.selected.info?.residence ?? null,
            reports: s.selected.info?.reports ?? null,
            errand: s.selected.info?.errand ?? null,
            seenAway: s.selected.info?.seenAway ?? null,
            water: s.selected.info?.water ?? null,
            error: s.selected.error,
            knows:
              s.selected.info?.knows.map((k) => ({
                id: s.welcome?.techniques[k.technique]?.id ?? "",
                state: k.state,
                source: k.source,
              })) ?? null,
          }
        : null,
    };
  },
  peopleOnScreen: () => map.peopleOnScreen(),
  /** The people in view as last asked for (wire 1.127); null while the snapshot lists everybody. */
  peopleInView: () => {
    const told = store.state.inView?.told;
    if (!told) return null;
    const { inView, shown, living, minute } = told;
    return { inView, shown, living, minute, ids: told.people.map((p) => p.id) };
  },
  briefs: () =>
    store.state.snapshot?.people.map((p) => ({
      id: p.id,
      sex: p.sex,
      ageYears: p.ageYears,
      blockUntilMinute: p.blockUntilMinute,
    })) ?? [],
  select: (id: number | null) => select(id),
  openFirm: (id: number | null) => openFirm(id),
  /** Opens building `id`'s page, as a click on it does (plan §2, core loop 3). */
  openBuilding: (id: number) => openBuilding(id),
  openIncident: (kind: number, id: number) => openIncident(kind, id),
  openOutbreak: (id: number) => openOutbreak(id),
  /** Introduces a technique, by content id, to a person (god tool). */
  introduceTechnique: (person: number, id: string, awareOnly: boolean) => {
    const technique = store.state.welcome?.techniques.findIndex((t) => t.id === id) ?? -1;
    return introduceTechnique(person, technique < 0 ? 0xffff : technique, awareOnly);
  },
  /** Tells a person of an ideology, by content id (god tool). */
  tellOfIdeology: (person: number, id: string) => {
    const k = store.state.welcome?.ideologies.findIndex((d) => d.id === id) ?? -1;
    return tellOfIdeology(person, k < 0 ? 0xffff : k);
  },
  /** Brings a disease, by content id, to a person (god tool). */
  plague: (person: number, id: string) => {
    const k = store.state.welcome?.diseases.findIndex((d) => d.id === id) ?? -1;
    return plague(person, k < 0 ? 0xffff : k);
  },
  /** Whispers a claim to a person (god tool). */
  whisper: (person: number, claim: number) => whisper(person, claim),
  /** Blesses or curses a person (god tool). */
  bless: (person: number, curse: boolean, days: number, share: number) => bless(person, curse, days, share),
  map: () => map.debugState(),
  /** The lens shown and what it read (M6a slice BB, step three). */
  lens: () => ({
    layer: lensLayer,
    error: lensError,
    homes: (lensInfo?.homes ?? []).map((h) => ({
      name: h.name,
      x: h.x,
      y: h.y,
      nearest: h.nearest?.minutes ?? null,
      drew: h.drew.length,
      fireHelp: h.fireHelp,
    })),
    summary: lensInfo?.summary ?? [],
  }),
  pointerAt: (x: number, y: number) => map.pointerInfo(x, y),
  /** Centres the map on a point, metres, at least `minScale` pixels a metre. */
  centreOn: (xM: number, yM: number, minScale: number) => map.centreOn(xM, yM, minScale),
  panBy: (dx: number, dy: number) => map.panBy(dx, dy),
  zoomBy: (factor: number) => map.zoomBy(factor),
  fit: () => map.fit(),
};

declare global {
  interface Window {
    __TCE__: typeof hooks;
  }
}
window.__TCE__ = hooks;

/**
 * Shows a place: centres the map on it, or, with the panels alone, asks the host drawing the
 * world to look there with a `tce:focus` event on `window` (detail: metres east and south).
 */
function lookAt(xM: number, yM: number, minScale: number): void {
  if (PANELS_ONLY) window.dispatchEvent(new CustomEvent("tce:focus", { detail: { x: xM, y: yM } }));
  else map.centreOn(xM, yM, minScale);
}

async function start(): Promise<void> {
  if (PANELS_ONLY) {
    // The host draws the world itself; the panels need no map or WebGL.
    document.body.classList.add("panels-only");
    store.update({ mapAvailable: false });
    client.start();
    return;
  }
  try {
    await map.mount(byId("map"));
  } catch (e) {
    store.update({
      mapAvailable: false,
      map: {
        state: "error",
        message: `WebGL is not available (${e instanceof Error ? e.message : String(e)}). The panels still work.`,
      },
    });
  }
  client.start();
}

void start();
