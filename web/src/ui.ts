// The shell's panels and dialogs. Every panel has empty, loading and error states (plan §7).
// Rendering is plain DOM: text and visibility are set from the store on every change.

import {
  formatAge,
  formatBytes,
  formatClockTime,
  formatDays,
  formatDistance,
  formatKg,
  formatMapSize,
  formatPercent,
  formatPersonAge,
  formatPoints,
  formatSimDate,
  formatSimMinute,
  formatSpeed,
  formatTools,
  litHomesText,
  formatWhen,
  keepingUpText,
  saveLineText,
} from "./format.js";
import {
  BUILDING_LEGEND,
  PROGRAM_LEGEND,
  WALL_LEGEND,
  WORKS_MARK,
  buildingRows,
  buildingTitle,
  householdName,
  shapeWords,
} from "./buildings.js";
import {
  amountText,
  askingText,
  monthIndex,
  monthText,
  offerGroups,
  paymentsText,
  priceSeries,
  priceText,
  sparkline,
  worthText,
} from "./market.js";
import { FIELD_LEGEND } from "./fields.js";
import { briefOf, eldestOf } from "./inview.js";
import {
  ENTRIES_SHOWN,
  atWorkText,
  holdingsText,
  lifeText,
  linesText,
  machinesText,
  statementRows,
} from "./firm.js";
import { materialGoods, removalPreview } from "./deposits.js";
import { saveTree } from "./savetree.js";
import { introducible, knowRows, summaryText, techniqueRows } from "./knowledge.js";
import {
  PROGRESS_ORDERS,
  factKey,
  factValue,
  installationText,
  progressGroups,
  progressSummary,
  type ProgressOrder,
} from "./progress.js";
import { standingText, tieText } from "./standing.js";
import {
  claimText,
  grievanceFacts,
  grievanceHead,
  heardHow,
  heardWhen,
  factionText,
  ideologyText,
  normText,
  positionText,
  valuesText,
} from "./word.js";
import {
  brokenText,
  candidateOrder,
  candidateText,
  knownByText,
  labelText,
  lawDayText,
  levyText,
  membersText,
  reliefText,
  stanceText,
  statusText,
} from "./government.js";
import { totalsText } from "./order.js";
import {
  CHRONICLE_KINDS,
  INCIDENT_KINDS,
  chronicleEmptyText,
  chronicleKeeps,
  chronicleNote,
  chronicleRead,
  type ChronicleRead,
  curveBars,
  floodDepthLine,
  kindClass,
  personChronicle,
  stepText,
  totalsLine,
} from "./incidents.js";
import { PATH_LEGEND } from "./paths.js";
import { MAX_FOUNDING_GROUPS, neighbourSizes } from "./settlements.js";
import {
  chosenCultures,
  cultureById,
  cultureHint,
  cultureLabel,
  foundedBy,
  foundersBrought,
  groupCount,
  paceHint,
  paceText,
  startById,
  scenarioNeighbours,
  startGroups,
  startHint,
} from "./founding.js";
import { compareNotes, comparison, type Comparison } from "./compare.js";
import {
  HOUSEHOLDS_SHOWN,
  giniLines,
  householdRows,
  measureRows,
  spreadText,
  yearRows,
} from "./wealth.js";
import {
  peopleChartLabel,
  peopleLine,
  peopleSummary,
  peopleYearRows,
  travelGroupRows,
  travelModesText,
  travelPurposeRows,
  travelSummary,
  travelYearName,
  yearOf,
} from "./settlement-page.js";
import { fuelText, monthRows, yearRows as weatherYearRows } from "./weather.js";
import { HostError } from "./net/client.js";
import { COMMAND_CONTROLS, handOverChoices, lockControls, mayCommand, roleWords } from "./viewers.js";
import type {
  ChronicleEntry,
  Decision,
  ElectionLine,
  EventItem,
  FirmBrief,
  IncidentRow,
  MarketInfo,
  OutbreakInfo,
  PersonInfo,
  SaveEntry,
  ScoredOption,
  Fact,
  ProgressInfo,
  SettlementKnowledge,
  SettlementWealth,
  StartInfo,
  TechniqueInfo,
  Welcome,
  WorldInfo,
} from "./net/messages.js";
import { activityColour, cssColour, optionActivityName } from "./people.js";
import { firePreview, riverPreview, stormPreview } from "./godtools.js";
import type { AppState, BuildingPage, FirmPage, Selection, Store } from "./state.js";

export interface Actions {
  newWorld(args: {
    name: string;
    presetId: string;
    sizeCells: number;
    seed: bigint;
    bandSize: number;
    /** The property regime, by content id; empty = the content's default. */
    regimeId: string;
    /** People in each further founding group, placed together with the first (ADR-0018). */
    neighbours: number[];
    /** The founding groups know where each other camped (ADR-0018 §6). */
    neighboursKnown: boolean;
    /** The start, by content id (wire 1.123); empty = none, the people profile's alone. */
    startId: string;
    findingPace: number;
    /** Each founding group's culture, by content id, the first band's first (wire 1.123); empty
     * when none is chosen. */
    cultures: string[];
  }): Promise<void>;
  save(label: string): Promise<void>;
  listSaves(): Promise<SaveEntry[]>;
  load(file: string): Promise<void>;
  setClock(paused: boolean, speed: number): Promise<void>;
  cancelTask(): Promise<void>;
  /** Hands the driving to the connection `to` (wire 1.110, ADR-0039 §6). */
  handOver(to: number): Promise<void>;
  recover(accept: boolean): Promise<void>;
  retryMap(): void;
  /** Inspect a person (null closes the inspector). */
  select(id: number | null): void;
  /** Inspect a person and centre the map on them. */
  focusPerson(id: number): void;
  /** Keep the map centred on the person selected as they move, or stop. */
  setFollowing(on: boolean): void;
  /** Centre the map on a settlement; under resolution by focus, it is lived in detail. */
  focusSettlement(id: number): void;
  /** Open a settlement's page in the side panel and centre the map on it (plan §2, §8 34), or
   * close it to show again what the panel showed before. */
  openSettlement(id: number): void;
  closeSettlement(): void;
  /** Show the settlements side by side, or hide them (their services are read while shown). */
  setCompareOpen(open: boolean): void;
  /** Settlements away from the focus lived by household, or not (wire 1.93, ADR-0032 §6). */
  setResolutionByFocus(on: boolean): void;
  /** Hold a settlement in detail under resolution by focus, or let it go. */
  pinSettlement(id: number, pinned: boolean): void;
  /** The settlements the observer holds in detail. */
  resolutionPins(): number[];
  /** Open a workshop's page in the workshops panel (null goes back to the list). */
  openFirm(id: number | null): void;
  /** Open a building's page in the side panel (plan §2, core loop 3), or close it to show again
   * what the panel showed before. */
  openBuilding(id: number): void;
  closeBuilding(): void;
  /** Shows incidents of one kind in the Incidents panel: 0 every kind, 1 takings, 2 illness, 4
   * fires. */
  setIncidentKind(kind: number): void;
  /** Reads the next page of incidents. */
  moreIncidents(): void;
  /** Opens an incident's page, an outbreak's or a conflagration's, in the Incidents panel; or
   * goes back. */
  openIncident(kind: number, id: number): void;
  openOutbreak(id: number): void;
  openConflagration(id: number): void;
  /** Opens a shaking's page in the Incidents panel (wire 1.91). */
  openQuake(id: number): void;
  /** Opens a flood's page or a storm's in the Incidents panel (wire 1.69). */
  openFlood(id: number): void;
  openStorm(id: number): void;
  closeIncidentPage(): void;
  /** Centres the map on a point, metres (the camera moves only when asked). */
  locate(xM: number, yM: number): void;
  /** Run ahead by `minutes` of simulated time; as a skip, stopping too at the entries marked in
   * `stopOn` (wire 1.95, ADR-0032 §7). */
  runAhead(minutes: number, skip: boolean, stopOn: number): Promise<void>;
  /**
   * Arm or disarm the map tool that sends families where the map is clicked, and set how many
   * come together.
   */
  setPlacing(on: boolean, families: number): void;
  /** Arms or disarms the tool that lays down a deposit of a good where the map is clicked. */
  setPlacingDeposit(on: boolean, good: string, exposed: boolean): void;
  /**
   * Introduce a technique to a living person (god tool): they come to know it, or with
   * `awareOnly` only hear of it. `technique` is an index into Welcome.techniques.
   */
  introduceTechnique(person: number, technique: number, awareOnly: boolean): Promise<void>;
  /** Whisper a true claim to a living adult (god tool, M4c slice AJ): a number from their news. */
  whisper(person: number, claim: number): Promise<void>;
  /** Tell a living adult of an ideology (god tool, M4c slice AJ): an index into
   * Welcome.ideologies. */
  tellOfIdeology(person: number, ideology: number): Promise<void>;
  /** Bring a disease to a living person, as if they took it elsewhere (god tool, M6a slice AZ):
   * an index into Welcome.diseases. */
  plague(person: number, disease: number): Promise<void>;
  /** Bless a living person, or with `curse` curse them, for `days` days by `share` (god tool). */
  bless(person: number, curse: boolean, days: number, share: number): Promise<void>;
  /** Arms or disarms the tool that sends an agitator holding ideology `ideology` where the map is
   * clicked (M4c slice AJ). */
  setPlacingAgitator(on: boolean, ideology: number): void;
  /** Arms or disarms the tool that sends a migration wave of `households` households over `days`
   * days, each carrying `months` months of food, where the map is clicked (M5a slice AN). */
  setPlacingWave(on: boolean, households: number, days: number, months: number): void;
  /** Arms or disarms the tool that sets alight the building clicked (M6b slice BC). */
  setPlacingFire(on: boolean): void;
  /** Arms or disarms the tool that chooses the river reach clicked, to preview its rise (wire
   * 1.69). */
  setPlacingRiver(on: boolean): void;
  /** Arms or disarms the tool that chooses the deposit clicked, to preview taking what is left
   * in it out of the ground (wire 1.117). */
  setPlacingRemoval(on: boolean): void;
  /** Shows the storm's preview, or closes it (wire 1.69). */
  previewStorm(): void;
  /** Closes the flood's or storm's preview without sending it. */
  closeToolPreview(): void;
  /** Raise reach `reach` to `dischargeM3s` for `days` days (god tool, wire 1.69, ADR-0022 §14). */
  raiseRiver(reach: number, dischargeM3s: number, days: number): Promise<void>;
  /** Send a storm today of `windMs` from `fromDeg` (god tool, wire 1.69, ADR-0022 §14). */
  sendStorm(windMs: number, fromDeg: number): Promise<void>;
  /** Take what is left in deposit `id` out of the ground (god tool, wire 1.117; ADR-0010 §1
   * amended 2026-12-03). */
  removeDeposit(id: number): Promise<void>;
  /** Hold back the rain for `months` months, `depth` standard deviations dry (god tool, M6a
   * slice BA). */
  drought(months: number, depth: number): Promise<void>;
  /** Changes the climate (wire 1.96, ADR-0032 §9). */
  forceClimate(offsetC: number, wetFactor: number, rampYears: number): Promise<void>;
  /** Sets how fast things are found out from now on, in thousandths (wire 1.125). */
  setFindingPace(thousandths: number): Promise<void>;
  /** Shake the ground over the whole map with a sideways share `strength` of every building's
   * weight (god tool, M8d slice DA). */
  shake(strength: number): Promise<void>;
}

const MAX_SEED = (1n << 64n) - 1n;

function $<T extends HTMLElement = HTMLElement>(id: string): T {
  const el = document.getElementById(id);
  if (!el) throw new Error(`missing #${id}`);
  return el as T;
}

function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: { className?: string; text?: string } = {},
  ...children: (Node | string)[]
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (props.className) node.className = props.className;
  if (props.text !== undefined) node.textContent = props.text;
  node.append(...children);
  return node;
}

/** One election on the election page (wire 1.77, ADR-0024 §3), in the kernel's words. */
function electionBlock(e: ElectionLine): HTMLElement {
  const polled = e.turnout.includes("came to poll");
  const block = el(
    "div",
    { className: "election" },
    el("p", { className: "heading", text: e.heading }),
    el("p", { className: "stage", text: e.stage }),
  );
  if (e.turnout) block.append(el("p", { className: "turnout", text: e.turnout }));
  if (e.districts.length > 0) {
    block.append(el("p", { className: "districts", text: `Seats by settlement: ${e.districts.join("; ")}.` }));
  }
  for (const a of e.alliances) block.append(el("p", { className: "alliance", text: a }));
  if (e.candidates.length > 0) {
    block.append(
      el(
        "ul",
        { className: "candidates" },
        ...candidateOrder(e).map((c) =>
          el("li", { className: c.seated ? "candidate seated" : "candidate", text: candidateText(c, polled) }),
        ),
      ),
    );
  }
  return block;
}

function setText(node: HTMLElement, text: string): void {
  if (node.textContent !== text) node.textContent = text;
}

/** How far the chronicle of the world on show is read (the panel and a person's history tell it). */
function chronicleReadOf(state: AppState): ChronicleRead {
  return chronicleRead(state.chronicle, state.snapshot?.chronicleHead ?? 0, state.chronicleError);
}

function errorText(e: unknown): string {
  if (e instanceof HostError) return e.message;
  return e instanceof Error ? e.message : String(e);
}

function randomSeed(): bigint {
  const words = new Uint32Array(1);
  crypto.getRandomValues(words);
  return BigInt(words[0]!);
}

function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLSelectElement ||
    target instanceof HTMLTextAreaElement
  );
}

function presetName(welcome: Welcome | null, id: string): string {
  return welcome?.presets.find((p) => p.id === id)?.name ?? id;
}

export function bindUi(store: Store, actions: Actions): void {
  const notify = (text: string, kind: "error" | "info" = "error") => {
    store.update({ notice: { kind, text } });
    if (kind === "info") {
      setTimeout(() => {
        if (store.state.notice?.text === text) store.update({ notice: null });
      }, 5000);
    }
  };
  const attempt = async (work: () => Promise<void>) => {
    try {
      await work();
    } catch (e) {
      notify(errorText(e));
    }
  };

  // ---- New world --------------------------------------------------------------------------
  const nwDialog = $<HTMLDialogElement>("new-world-dialog");
  const nwForm = $<HTMLFormElement>("new-world-form");
  const nwPreset = $<HTMLSelectElement>("nw-preset");
  const nwSize = $<HTMLSelectElement>("nw-size");
  const nwSeed = $<HTMLInputElement>("nw-seed");
  const nwBand = $<HTMLInputElement>("nw-band");
  const nwNeighbours = $<HTMLInputElement>("nw-neighbours");
  const nwKnown = $<HTMLInputElement>("nw-neighbours-known");
  const knownApplies = () => {
    nwKnown.disabled = nwNeighbours.value.trim() === "";
  };
  nwNeighbours.addEventListener("input", knownApplies);
  const nwRegime = $<HTMLSelectElement>("nw-regime");
  const nwStart = $<HTMLSelectElement>("nw-start");
  const nwPace = $<HTMLSelectElement>("nw-pace");
  const describePace = (): void =>
    setText($("nw-pace-description"), paceHint(store.state.welcome, Number(nwPace.value)));
  nwPace.addEventListener("change", describePace);
  const nwCultures = $("nw-cultures");
  /** Each founding group's culture select, the first band's first (wire 1.123). */
  let cultureSelects: HTMLSelectElement[] = [];
  const nwError = $("nw-error");
  const nwCreate = $<HTMLButtonElement>("nw-create");
  let filledFor: Welcome | null = null;

  const describePreset = () => {
    const preset = store.state.welcome?.presets.find((p) => p.id === nwPreset.value);
    setText($("nw-preset-description"), preset?.description ?? "");
  };
  const describeRegime = () => {
    const regime = store.state.welcome?.regimes.find((r) => r.id === nwRegime.value);
    setText($("nw-regime-description"), regime?.description ?? "");
    $("nw-regime-rules").replaceChildren(
      ...(regime?.rules ?? []).map((rule) => el("li", { text: rule })),
    );
  };
  const describeStart = () => {
    const start = startById(store.state.welcome, nwStart.value);
    setText($("nw-start-description"), startHint(start));
    $("nw-start-adds").replaceChildren(...(start?.adds ?? []).map((a) => el("li", { text: a })));
    // Wire 1.128: what the world of a labelled scenario will say of itself, before it is made.
    setText($("nw-start-mark"), start?.scenarioMark ?? "");
    $("nw-start-mark").hidden = !start?.scenarioMark;
  };
  /** A culture select for each founding group typed, keeping each group's choice; none at all
   * when the content offers no culture. */
  const fillCultures = () => {
    const welcome = store.state.welcome;
    const offered = welcome?.cultures ?? [];
    const count = offered.length > 0 ? groupCount(nwNeighbours.value) : 0;
    const kept = cultureSelects.map((x) => x.value);
    if (cultureSelects.length === count && nwCultures.childElementCount > 0) return;
    cultureSelects = [];
    const nodes: Node[] = [];
    for (let k = 0; k < count; k++) {
      const select = el("select");
      select.id = `nw-culture-${k}`;
      select.name = `culture-${k}`;
      const none = el("option", { text: "None (as the people profile draws them)" });
      none.value = "";
      select.append(
        none,
        ...offered.map((c) => {
          const option = el("option", { text: c.name });
          option.value = c.id;
          return option;
        }),
      );
      select.value = offered.some((c) => c.id === kept[k]) ? (kept[k] ?? "") : "";
      const label = el("label", { text: cultureLabel(k) });
      label.htmlFor = select.id;
      const hint = el("p", { className: "hint", text: "" });
      hint.id = `nw-culture-${k}-hint`;
      const describe = () => setText(hint, cultureHint(cultureById(store.state.welcome, select.value)));
      select.addEventListener("change", describe);
      describe();
      cultureSelects.push(select);
      nodes.push(label, select, hint);
    }
    nwCultures.replaceChildren(...nodes);
    nwCultures.hidden = count === 0;
  };
  nwNeighbours.addEventListener("input", fillCultures);
  const fillNewWorld = (welcome: Welcome) => {
    if (filledFor === welcome) return;
    filledFor = welcome;
    nwPreset.replaceChildren(
      ...welcome.presets.map((p) => {
        const option = el("option", { text: p.name });
        option.value = p.id;
        option.selected = p.isDefault;
        return option;
      }),
    );
    nwSize.replaceChildren(
      ...welcome.mapSizes.map((cells) => {
        const option = el("option", { text: formatMapSize(cells, welcome.cellSizeM) });
        option.value = String(cells);
        option.selected = cells === welcome.defaultMapSize;
        return option;
      }),
    );
    nwRegime.replaceChildren(
      ...welcome.regimes.map((r) => {
        const option = el("option", { text: r.name });
        option.value = r.id;
        option.selected = r.isDefault;
        return option;
      }),
    );
    nwRegime.disabled = welcome.regimes.length === 0;
    // None first and chosen: a world as before unless the observer picks one (wire 1.123).
    const noStart = el("option", { text: "None (the people profile's alone)" });
    noStart.value = "";
    const offer = (t: StartInfo) => {
      const option = el("option", { text: t.name });
      option.value = t.id;
      return option;
    };
    const { knowledge, scenarios } = startGroups(welcome.starts);
    nwStart.replaceChildren(noStart, ...knowledge.map(offer));
    // Labelled scenarios stand apart (wire 1.128): never chosen unless the observer picks one.
    if (scenarios.length > 0) {
      const group = el("optgroup", {}, ...scenarios.map(offer));
      group.label = "Scenarios";
      nwStart.append(group);
    }
    nwStart.disabled = welcome.starts.length === 0;
    nwBand.min = String(welcome.bandSizeMin);
    nwBand.max = String(welcome.bandSizeMax);
    setText(
      $("nw-band-hint"),
      `People in the first band, ${welcome.bandSizeMin} to ${welcome.bandSizeMax}. They choose where to camp.`,
    );
    setText(
      $("nw-neighbours-hint"),
      `Up to ${MAX_FOUNDING_GROUPS - 1} more bands, each with its own people and way of building, ` +
        `camping where their fields lie apart from the others'. Their sizes, separated by commas; ` +
        `blank for none.`,
    );
    describePreset();
    describeRegime();
    describeStart();
  };
  nwPreset.addEventListener("change", describePreset);
  nwRegime.addEventListener("change", describeRegime);
  /** The groups a scenario filled in, while they stand as it left them. */
  let filledGroups: string | null = null;
  nwStart.addEventListener("change", () => {
    describeStart();
    // A scenario fills in the bands it is meant for (wire 1.128), where the observer typed none;
    // leaving it takes away what it filled in.
    const typed = nwNeighbours.value.trim();
    if (typed !== "" && typed !== filledGroups) return;
    const start = startById(store.state.welcome, nwStart.value);
    filledGroups = start?.scenarioMark ? scenarioNeighbours(start, Number(nwBand.value)) : null;
    nwNeighbours.value = filledGroups ?? "";
    knownApplies();
    fillCultures();
  });
  $("nw-seed-random").addEventListener("click", () => {
    nwSeed.value = randomSeed().toString();
  });
  const openNewWorld = () => {
    const welcome = store.state.welcome;
    if (!welcome) return;
    fillNewWorld(welcome);
    nwSeed.value = randomSeed().toString();
    nwBand.value = String(welcome.bandSizeDefault);
    nwNeighbours.value = "";
    nwKnown.checked = false;
    knownApplies();
    // Each opening begins with no start and no culture (wire 1.123).
    filledGroups = null;
    nwStart.value = "";
    nwPace.value = "1000";
    describePace();
    describeStart();
    cultureSelects = [];
    nwCultures.replaceChildren();
    fillCultures();
    nwError.hidden = true;
    nwCreate.disabled = false;
    nwDialog.showModal();
    $<HTMLInputElement>("nw-name").focus();
  };
  $("nw-cancel").addEventListener("click", () => nwDialog.close());
  nwForm.addEventListener("submit", (event) => {
    event.preventDefault();
    const text = nwSeed.value.trim();
    if (!/^\d{1,20}$/.test(text) || BigInt(text) > MAX_SEED) {
      nwError.textContent = `The seed must be a whole number from 0 to ${MAX_SEED}.`;
      nwError.hidden = false;
      return;
    }
    const welcome = store.state.welcome;
    const band = Number(nwBand.value);
    if (
      welcome &&
      (!Number.isInteger(band) || band < welcome.bandSizeMin || band > welcome.bandSizeMax)
    ) {
      nwError.textContent = `The founding band must have ${welcome.bandSizeMin} to ${welcome.bandSizeMax} people.`;
      nwError.hidden = false;
      return;
    }
    const neighbours = neighbourSizes(nwNeighbours.value, welcome);
    if (typeof neighbours === "string") {
      nwError.textContent = neighbours;
      nwError.hidden = false;
      return;
    }
    nwCreate.disabled = true;
    actions
      .newWorld({
        name: $<HTMLInputElement>("nw-name").value,
        presetId: nwPreset.value,
        sizeCells: Number(nwSize.value),
        seed: BigInt(text),
        bandSize: welcome ? band : 0,
        regimeId: nwRegime.value,
        neighbours,
        neighboursKnown: neighbours.length > 0 && nwKnown.checked,
        startId: nwStart.value,
        findingPace: Number(nwPace.value),
        cultures: chosenCultures(cultureSelects.slice(0, 1 + neighbours.length).map((x) => x.value)),
      })
      .then(() => nwDialog.close())
      .catch((e: unknown) => {
        nwError.textContent = errorText(e);
        nwError.hidden = false;
      })
      .finally(() => {
        nwCreate.disabled = false;
      });
  });

  // ---- Save -------------------------------------------------------------------------------
  const saveDialog = $<HTMLDialogElement>("save-dialog");
  const saveError = $("save-error");
  const saveSubmit = $<HTMLButtonElement>("save-submit");
  const openSave = () => {
    $<HTMLInputElement>("save-label").value = "";
    saveError.hidden = true;
    saveSubmit.disabled = false;
    saveDialog.showModal();
  };
  $("save-cancel").addEventListener("click", () => saveDialog.close());
  $<HTMLFormElement>("save-form").addEventListener("submit", (event) => {
    event.preventDefault();
    saveSubmit.disabled = true;
    actions
      .save($<HTMLInputElement>("save-label").value)
      .then(() => {
        saveDialog.close();
        notify("Saved.", "info");
      })
      .catch((e: unknown) => {
        saveError.textContent = errorText(e);
        saveError.hidden = false;
      })
      .finally(() => {
        saveSubmit.disabled = false;
      });
  });

  // ---- Load -------------------------------------------------------------------------------
  const loadDialog = $<HTMLDialogElement>("load-dialog");
  const loadBody = $("load-body");
  const renderSaves = (saves: SaveEntry[]) => {
    if (saves.length === 0) {
      loadBody.replaceChildren(
        el(
          "p",
          { className: "empty" },
          "No saves yet. Saves appear here when you save, and when a world is autosaved.",
        ),
      );
      return;
    }
    const head = el(
      "tr",
      {},
      ...["World", "Save", "In-game time", "Written", "Size", ""].map((t) => el("th", { text: t })),
    );
    // Each world's first line, its branches indented under the save each left (wire 1.119).
    const indent = (cell: HTMLElement, depth: number) => {
      if (depth > 0) cell.style.paddingLeft = `${8 + depth * 20}px`;
    };
    const rows = saveTree(saves).map((r) => {
      if (r.kind === "line") {
        const cell = el("td", { text: r.text });
        cell.colSpan = 6;
        indent(cell, r.depth);
        const row = el("tr", { className: "line" }, cell);
        row.dataset.depth = String(r.depth);
        row.dataset.folder = r.folder;
        return row;
      }
      const { save: s, depth } = r;
      const button = el("button", { text: "Load" });
      button.type = "button";
      button.disabled = !s.compatible || store.state.snapshot?.task != null;
      button.dataset.file = s.file;
      button.addEventListener("click", () => {
        button.disabled = true;
        actions
          .load(s.file)
          .then(() => loadDialog.close())
          .catch((e: unknown) => {
            notify(errorText(e));
            button.disabled = false;
          });
      });
      const save = el(
        "td",
        {},
        el("span", { text: s.label || "(no label)" }),
        el("span", { className: "sub kind", text: `${s.kind} · generation ${s.generation}` }),
      );
      if (s.note) {
        save.append(el("span", { className: `sub ${s.compatible ? "warn" : "bad"}`, text: s.note }));
      }
      const world = el(
        "td",
        {},
        el("span", { text: s.worldName || "(unknown)" }),
        el("span", {
          className: "sub",
          text: [s.worldId.slice(0, 8), s.branch > 0 ? `branch ${s.branch}` : saveLineText(s.file)]
            .filter(Boolean)
            .join(" · "),
        }),
      );
      // Wire 1.128: a world made from a labelled scenario says so before it is loaded.
      if (s.scenarioMark) world.append(el("span", { className: "sub scenario", text: s.scenarioMark }));
      indent(world, depth);
      const row = el(
        "tr",
        {},
        world,
        save,
        el("td", { text: s.compatible ? formatSimMinute(s.simMinute) : "—" }),
        el("td", { text: formatWhen(s.createdUnixMs) }),
        el("td", { text: formatBytes(s.sizeBytes) }),
        el("td", {}, button),
      );
      row.dataset.depth = String(depth);
      return row;
    });
    loadBody.replaceChildren(
      el("table", { className: "saves" }, el("thead", {}, head), el("tbody", {}, ...rows)),
    );
  };
  const refreshSaves = () => {
    loadBody.replaceChildren(el("p", { className: "empty", text: "Reading saves…" }));
    actions
      .listSaves()
      .then(renderSaves)
      .catch((e: unknown) => {
        const retry = el("button", { text: "Try again" });
        retry.type = "button";
        retry.addEventListener("click", refreshSaves);
        loadBody.replaceChildren(
          el("p", { className: "form-error", text: `The saves could not be read: ${errorText(e)}` }),
          retry,
        );
      });
  };
  const openLoad = () => {
    loadDialog.showModal();
    refreshSaves();
  };
  $("load-refresh").addEventListener("click", refreshSaves);
  $("load-close").addEventListener("click", () => loadDialog.close());

  // ---- Recovery ---------------------------------------------------------------------------
  const recoveryDialog = $<HTMLDialogElement>("recovery-dialog");
  const recoveryError = $("recovery-error");
  let recoveryShownFor = "";
  const answerRecovery = (accept: boolean) => {
    recoveryError.hidden = true;
    actions
      .recover(accept)
      .then(() => recoveryDialog.close())
      .catch((e: unknown) => {
        recoveryError.textContent = errorText(e);
        recoveryError.hidden = false;
      });
  };
  $("recovery-accept").addEventListener("click", () => answerRecovery(true));
  $("recovery-dismiss").addEventListener("click", () => answerRecovery(false));

  // ---- Top bar, banner, task --------------------------------------------------------------
  $("btn-new").addEventListener("click", openNewWorld);
  $("btn-save").addEventListener("click", openSave);
  $("btn-load").addEventListener("click", openLoad);
  $("state-new").addEventListener("click", openNewWorld);
  $("state-load").addEventListener("click", openLoad);
  $("state-retry").addEventListener("click", () => actions.retryMap());
  const toggleRun = () => {
    if (!mayCommand(store.state.viewers)) return;
    const clock = store.state.snapshot?.clock;
    if (clock) void attempt(() => actions.setClock(!clock.paused, clock.speed));
  };
  $("btn-run").addEventListener("click", toggleRun);
  const runAhead = $<HTMLSelectElement>("run-ahead");
  const skipAhead = $<HTMLInputElement>("skip-ahead");
  const skipStop = $<HTMLSelectElement>("skip-stop");
  runAhead.addEventListener("change", () => {
    const minutes = Number(runAhead.value);
    runAhead.value = "";
    const skip = skipAhead.checked;
    const stopOn = skip ? Number(skipStop.value) : 0;
    if (minutes > 0) void attempt(() => actions.runAhead(minutes, skip, stopOn));
  });
  skipAhead.addEventListener("change", () => {
    skipStop.disabled = runAhead.disabled || !skipAhead.checked;
  });
  const addFamily = $<HTMLButtonElement>("add-family");
  const familyCount = $<HTMLSelectElement>("family-count");
  const families = (): number => Number(familyCount.value) || 1;
  addFamily.addEventListener("click", () => {
    const on = addFamily.getAttribute("aria-pressed") !== "true";
    actions.setPlacing(on, families());
  });
  familyCount.addEventListener("change", () => {
    actions.setPlacing(addFamily.getAttribute("aria-pressed") === "true", families());
  });
  const addDeposit = $<HTMLButtonElement>("add-deposit");
  const depositGood = $<HTMLSelectElement>("deposit-good");
  const depositExposed = $<HTMLInputElement>("deposit-exposed");
  const armDeposit = (on: boolean): void => actions.setPlacingDeposit(on, depositGood.value, depositExposed.checked);
  addDeposit.addEventListener("click", () => armDeposit(addDeposit.getAttribute("aria-pressed") !== "true"));
  depositGood.addEventListener("change", () => armDeposit(addDeposit.getAttribute("aria-pressed") === "true"));
  depositExposed.addEventListener("change", () => armDeposit(addDeposit.getAttribute("aria-pressed") === "true"));
  // Removing a deposit (wire 1.117): the deposit clicked is shown before what is left is taken.
  const removeDepositTool = $<HTMLButtonElement>("remove-deposit");
  removeDepositTool.addEventListener("click", () =>
    actions.setPlacingRemoval(removeDepositTool.getAttribute("aria-pressed") !== "true"),
  );
  const addAgitator = $<HTMLButtonElement>("add-agitator");
  const agitatorIdeology = $<HTMLSelectElement>("agitator-ideology");
  const armAgitator = (on: boolean): void => actions.setPlacingAgitator(on, Number(agitatorIdeology.value) || 0);
  addAgitator.addEventListener("click", () => armAgitator(addAgitator.getAttribute("aria-pressed") !== "true"));
  agitatorIdeology.addEventListener("change", () => armAgitator(addAgitator.getAttribute("aria-pressed") === "true"));
  const addWave = $<HTMLButtonElement>("add-wave");
  const waveChoices = ["wave-households", "wave-days", "wave-months"].map((id) => $<HTMLSelectElement>(id));
  const armWave = (on: boolean): void => {
    const [households, days, months] = waveChoices.map((s) => Number(s.value));
    actions.setPlacingWave(on, households || 10, days || 1, months || 0);
  };
  addWave.addEventListener("click", () => armWave(addWave.getAttribute("aria-pressed") !== "true"));
  for (const s of waveChoices) {
    s.addEventListener("change", () => armWave(addWave.getAttribute("aria-pressed") === "true"));
  }
  const setFire = $<HTMLButtonElement>("set-fire");
  setFire.addEventListener("click", () => actions.setPlacingFire(setFire.getAttribute("aria-pressed") !== "true"));
  // The flood and the storm (wire 1.69, ADR-0022 §14): each is shown before it is sent.
  const raiseRiverTool = $<HTMLButtonElement>("raise-river");
  raiseRiverTool.addEventListener("click", () =>
    actions.setPlacingRiver(raiseRiverTool.getAttribute("aria-pressed") !== "true"),
  );
  $<HTMLButtonElement>("send-storm").addEventListener("click", () => actions.previewStorm());
  const toolChoices = ["river-rise", "river-days", "storm-wind", "storm-from"].map((id) => $<HTMLSelectElement>(id));
  for (const c of toolChoices) c.addEventListener("change", () => renderToolPreview(store.state));
  $<HTMLButtonElement>("tool-preview-cancel").addEventListener("click", () => {
    // The armed Set-alight tool shows its preview with nothing to send: Cancel disarms it.
    if (!store.state.toolPreview && store.state.placingFire) actions.setPlacingFire(false);
    else actions.closeToolPreview();
  });
  $<HTMLButtonElement>("tool-preview-go").addEventListener("click", () => {
    const p = store.state.toolPreview;
    const [rise, days, wind, from] = toolChoices.map((c) => Number(c.value));
    if (p?.kind === "river") void actions.raiseRiver(p.reach, p.dischargeM3s * (rise || 10), days || 3);
    else if (p?.kind === "storm") void actions.sendStorm(wind || 28, from || 0);
    else if (p?.kind === "deposit") void actions.removeDeposit(p.deposit.id);
  });
  const holdRain = $<HTMLButtonElement>("hold-rain");
  holdRain.addEventListener("click", () => {
    const months = Number($<HTMLSelectElement>("drought-months").value) || 12;
    const depth = Number($<HTMLSelectElement>("drought-depth").value) || 1.5;
    void actions.drought(months, depth);
  });
  // The climate (M9c slice DM): a choice of changes, each "offset,factor,years".
  const forceClimate = $<HTMLSelectElement>("force-climate");
  forceClimate.addEventListener("change", () => {
    const [offset, factor, years] = forceClimate.value.split(",").map(Number);
    forceClimate.value = "";
    if (factor !== undefined && years !== undefined && offset !== undefined) {
      void actions.forceClimate(offset, factor, years);
    }
  });
  const findingPace = $<HTMLSelectElement>("finding-pace");
  findingPace.addEventListener("change", () => {
    const thousandths = Number(findingPace.value);
    findingPace.value = "";
    if (thousandths > 0) void actions.setFindingPace(thousandths);
  });
  const shakeGround = $<HTMLSelectElement>("shake-ground");
  shakeGround.addEventListener("change", () => {
    const strength = Number(shakeGround.value);
    shakeGround.value = "";
    if (strength > 0) void actions.shake(strength);
  });
  document.addEventListener("keydown", (event) => {
    if (event.key !== " " || isTyping(event.target)) return;
    if (document.querySelector("dialog[open]")) return;
    if (event.target instanceof HTMLButtonElement) return;
    event.preventDefault();
    toggleRun();
  });
  $("banner-close").addEventListener("click", () => {
    store.update({
      notice: null,
      dismissedError: store.state.snapshot?.lastError ?? null,
    });
  });
  // The hand-over (wire 1.110, ADR-0039 §6): the driver hands the driving to another viewer.
  const handOver = $<HTMLSelectElement>("hand-over");
  handOver.addEventListener("change", () => {
    const to = Number(handOver.value);
    handOver.value = "";
    if (to > 0) void attempt(() => actions.handOver(to));
  });
  const cancel = $<HTMLButtonElement>("task-cancel");
  cancel.addEventListener("click", () => {
    cancel.disabled = true;
    void attempt(() => actions.cancelTask());
  });

  // ---- Rendering --------------------------------------------------------------------------
  const speeds = $("speeds");
  let speedsFor: Welcome | null = null;
  const renderSpeeds = (state: AppState) => {
    const welcome = state.welcome;
    if (welcome && speedsFor !== welcome) {
      speedsFor = welcome;
      const button = (m: number, title: string) => {
        const b = el("button", { text: formatSpeed(m * welcome.speed1x, welcome.speed1x) });
        b.type = "button";
        b.setAttribute("role", "radio");
        b.dataset.speed = String(m * welcome.speed1x);
        b.title = title;
        b.addEventListener("click", () => {
          void attempt(() => actions.setClock(false, m * welcome.speed1x));
        });
        return b;
      };
      // Detailed speeds, then the Accelerated ones, which live a day at a time (ADR-0011).
      const detailed = welcome.speedMultipliers.map((m) =>
        button(m, m === 1 ? "1× — one in-game day per 15 minutes" : `${m}× speed`),
      );
      const accelerated = welcome.acceleratedMultipliers.map((m) =>
        button(
          m,
          m === Infinity
            ? "Max — as fast as the world lives, a day at a time"
            : `${m}× — a day at a time, the map shown at each midnight`,
        ),
      );
      const gap = accelerated.length > 0 ? [el("span", { className: "speed-gap" })] : [];
      speeds.replaceChildren(...detailed, ...gap, ...accelerated);
    }
    const clock = state.snapshot?.clock;
    const usable =
      state.connection.state === "open" && !!state.snapshot?.world && !state.snapshot.task;
    for (const button of speeds.querySelectorAll<HTMLButtonElement>("button")) {
      const speed = Number(button.dataset.speed);
      const checked = !!clock && (speed === clock.speed || Math.abs(speed - clock.speed) < 1e-3);
      button.setAttribute("aria-checked", String(checked));
      button.disabled = !usable;
    }
  };

  const renderConnection = (state: AppState) => {
    const node = $("connection");
    const c = state.connection;
    node.dataset.state = c.state;
    const role = c.state === "open" ? roleWords(state.viewers) : "";
    node.dataset.role = role ? (mayCommand(state.viewers) ? "driver" : "spectator") : "";
    switch (c.state) {
      case "connecting":
        setText(node, "Connecting…");
        break;
      case "open":
        setText(
          node,
          (state.welcome ? `Connected · ${state.welcome.host} ${state.welcome.version}` : "Connected") +
            (role ? ` · ${role}` : ""),
        );
        break;
      case "waiting":
        setText(
          node,
          `No host · retrying in ${Math.max(0, Math.ceil((c.retryAt - Date.now()) / 1000))} s`,
        );
        break;
      case "refused":
        setText(node, "Incompatible host");
        break;
    }
  };

  /** The driver's hand-over list: every other viewer (wire 1.110). */
  const renderHandOver = (state: AppState) => {
    const choices = state.connection.state === "open" ? handOverChoices(state.viewers) : [];
    const key = JSON.stringify(choices);
    handOver.hidden = choices.length === 0;
    if (handOver.dataset.key === key) return;
    handOver.dataset.key = key;
    const first = el("option", { text: "Hand over…" });
    first.value = "";
    handOver.replaceChildren(
      first,
      ...choices.map((c) => {
        const option = el("option", { text: `to ${c.label}` });
        option.value = String(c.id);
        return option;
      }),
    );
  };

  const renderBanner = (state: AppState) => {
    const banner = $("banner");
    const hostError = state.snapshot?.lastError ?? null;
    const showHostError = hostError && hostError !== state.dismissedError;
    const text = state.notice?.text ?? (showHostError ? hostError : null);
    banner.hidden = !text;
    banner.dataset.kind = state.notice?.kind ?? "error";
    setText($("banner-text"), text ?? "");
  };

  const renderMapState = (state: AppState) => {
    const world = state.snapshot?.world;
    const task = state.snapshot?.task;
    let show = true;
    let title = "";
    let text = "";
    let showActions = false;
    let showRetry = false;
    const c = state.connection;
    if (c.state === "refused") {
      title = "This page cannot talk to the host";
      text = c.reason;
    } else if (c.state !== "open") {
      title = c.state === "waiting" ? "Cannot reach the host" : "Connecting to the host…";
      text =
        c.state === "waiting"
          ? "Start it with civ-host serve (or tools/run.sh). This page keeps trying."
          : "";
    } else if (!state.mapAvailable) {
      title = "This browser cannot draw the map";
      text = state.map.message;
    } else if (!state.snapshot) {
      // The host answers a newcomer between two pieces of work; a large world's midnight is long.
      title = "Connected, waiting for the world";
      text = "The host shows it as soon as it has finished what it is doing.";
    } else if (!world && task) {
      title = task.name;
      text = task.stage;
    } else if (!world) {
      title = "No world yet";
      text = "Create a world from a seed, or load a save.";
      showActions = true;
    } else if (state.map.state === "loading") {
      title = "Drawing the map…";
    } else if (state.map.state === "error") {
      title = "The map could not be drawn";
      text = state.map.message;
      showRetry = true;
    } else {
      show = false;
    }
    $("map-state").hidden = !show;
    setText($("map-state-title"), title);
    setText($("map-state-text"), text);
    $("map-state-actions").hidden = !showActions;
    $("state-retry").hidden = !showRetry;
    $("map-hud").hidden = !(world && state.map.state === "ready");
  };

  const renderWorld = (state: AppState) => {
    const body = $("world-body");
    const world: WorldInfo | null = state.snapshot?.world ?? null;
    const key = world
      ? JSON.stringify([
          world.worldId,
          world.generation,
          world.contentChanged,
          state.snapshot?.lastAutosaveUnixMs,
          Math.floor(Date.now() / 30000),
        ])
      : "none";
    if (body.dataset.key === key) return;
    body.dataset.key = key;
    if (!world) {
      body.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    const facts: [string, string][] = [
      ["Seed", world.seed.toString()],
      ["Landscape", presetName(state.welcome, world.presetId)],
      [
        "Size",
        `${world.width} × ${world.height} cells · ${formatDistance(world.width * world.cellSizeM)}`,
      ],
      ["Elevation", `${Math.round(world.minElevationM)} – ${Math.round(world.maxElevationM)} m`],
      [
        "Land · ocean",
        `${formatPercent(1 - world.oceanFraction)} · ${formatPercent(world.oceanFraction)}`,
      ],
      ["Gentle ground", `${formatPercent(world.gentleLandFraction)} of dry land`],
      [
        "Rivers",
        `${world.reaches} reaches · ${world.riverLengthKm.toFixed(1)} km · up to ${world.maxDischargeM3s.toFixed(1)} m³/s`,
      ],
      ["Lakes", String(world.lakes)],
      ["Land tenure", world.regimeName || "household fields"],
      // Wire 1.123: the start it was created with, or the people profile's techniques alone.
      ["Founders brought", foundersBrought(world, state.welcome)],
      // Wire 1.125: how fast things are found out there.
      ["Pace of finding", paceText(world.findingPace)],
      ["Saved", world.generation ? `generation ${world.generation}` : "not yet"],
      ["Autosaved", formatAge(state.snapshot?.lastAutosaveUnixMs ?? 0)],
    ];
    const list = el("dl", { className: "facts" });
    for (const [k, v] of facts) list.append(el("dt", { text: k }), el("dd", { text: v }));
    const children: Node[] = [list];
    if (world.scenarioMark) children.unshift(el("p", { className: "scenario", text: world.scenarioMark }));
    const regime = state.welcome?.regimes.find((r) => r.id === world.regimeId);
    if (regime && regime.rules.length > 0) {
      children.push(
        el("ul", { className: "rules" }, ...regime.rules.map((rule) => el("li", { text: rule }))),
      );
    }
    if (world.contentChanged) {
      children.push(
        el("p", {
          className: "note",
          text: "This world was saved with different content than is loaded now; it continues with the current content.",
        }),
      );
    }
    body.replaceChildren(...children);
  };

  const eventsList = $("events");
  let renderedEvents: EventItem[] | null = null;
  const renderEvents = (state: AppState) => {
    if (renderedEvents === state.events) return;
    renderedEvents = state.events;
    $("events-empty").hidden = state.events.length > 0;
    eventsList.replaceChildren(
      ...state.events
        .slice()
        .reverse()
        .map((e) => {
          const item = el(
            "li",
            {},
            el("span", {
              className: "when",
              text: e.simMinute > 0 ? formatSimMinute(e.simMinute) : formatWhen(e.unixMs),
            }),
            el("span", { className: "text", text: e.text }),
          );
          item.dataset.kind = e.kind;
          return item;
        }),
    );
  };

  // ---- People ---------------------------------------------------------------------------
  const peopleBody = $("people-body");
  let peopleKey = "";
  let renderedSelection: Selection | null | undefined;
  /** The chronicle's length when the inspector was drawn: its history list follows new entries. */
  /** How far the chronicle was read when the inspector was drawn: its history tells it. */
  let renderedSelectionChronicle = "";
  const activityName = (welcome: Welcome | null, index: number) =>
    index === 0xffff
      ? "an activity no longer in the content"
      : (welcome?.activities[index]?.name ?? `activity ${index}`);
  const reasonLabel = (welcome: Welcome | null, code: number) =>
    welcome?.reasons[code] ?? `reason ${code}`;
  /** Rows of facts as the kernel gives them (wire 1.124): none for none. */
  const factRows = (facts: Fact[] | undefined): Node[] => {
    if (!facts || facts.length === 0) return [];
    const list = el("dl", { className: "facts fact-rows" });
    for (const f of facts) {
      const dd = el("dd", { text: factValue(f) });
      dd.dataset.fact = f.key;
      if (f.why) dd.append(el("span", { className: "fact-why", text: `${capitalise(f.why)}.` }));
      list.append(el("dt", { text: f.label }), dd);
    }
    return [list];
  };
  const link = (text: string, onClick: () => void) => {
    const button = el("button", { className: "link", text });
    button.type = "button";
    button.addEventListener("click", onClick);
    return button;
  };
  const meter = (label: string, value: number, high = 0.6) => {
    const bar = el("span");
    bar.style.width = `${Math.round(Math.min(1, Math.max(0, value)) * 100)}%`;
    const box = el("div", { className: `meter${value >= high ? " high" : ""}` }, bar);
    box.setAttribute("role", "meter");
    box.setAttribute("aria-label", label);
    box.setAttribute("aria-valuemin", "0");
    box.setAttribute("aria-valuemax", "1");
    box.setAttribute("aria-valuenow", value.toFixed(2));
    return [el("dt", { text: label }), el("dd", {}, box)];
  };
  /** A utility total to one decimal, without "-0.0". */
  const total = (v: number) => (Math.abs(v) < 0.05 ? 0 : v).toFixed(1);
  /** An option in words; `current` names hired field work when the option is what they do now
   * (wire 1.114). */
  const optionText = (
    welcome: Welcome | null,
    o: ScoredOption,
    current: { activity: number; hiredTask: number } | null = null,
  ) => {
    const name = optionActivityName(activityName(welcome, o.activity), o.activity, current);
    return o.target ? `${name} — ${o.target}` : name;
  };
  const whyBlock = (
    welcome: Welcome | null,
    d: Decision,
    now: number,
    current: { activity: number; hiredTask: number } | null = null,
  ): Node => {
    const box = el("div", { className: "why" }, el("h4", { text: "Why" }));
    if (!d.chosen) return box;
    box.append(
      el("p", {
        className: "choice",
        text: `At ${formatClockTime(d.minute, now)} chose ${optionText(welcome, d.chosen, current)} (${formatPercent(d.probability)} likely).`,
      }),
    );
    const terms = el("ul", { className: "terms" });
    for (const t of d.chosen.terms) {
      terms.append(
        el(
          "li",
          {},
          el("span", { text: reasonLabel(welcome, t.reason) }),
          el("span", { className: t.points < 0 ? "neg" : "pos", text: formatPoints(t.points) }),
        ),
      );
    }
    box.append(terms);
    if (d.runnerUp) {
      box.append(
        el("p", {
          className: "aside",
          text: `Next best: ${optionText(welcome, d.runnerUp)}, ${total(d.runnerUp.total)} points against ${total(d.chosen.total)}.`,
        }),
      );
    }
    if (d.others.length > 0) {
      box.append(
        el("p", {
          className: "aside",
          text: `Also weighed: ${d.others.map((o) => `${activityName(welcome, o.activity)} ${total(o.total)}`).join(", ")}.`,
        }),
      );
    }
    if (d.excluded.length > 0) {
      box.append(
        el("p", {
          className: "aside",
          text: `Left out: ${d.excluded.map((x) => `${activityName(welcome, x.activity)} (${reasonLabel(welcome, x.reason)})`).join(", ")}.`,
        }),
      );
    }
    return box;
  };
  /** The domains standing is kept in, as the host names them (wire 1.26). */
  const domainsOf = (state: AppState): string[] =>
    state.standing?.domains ?? ["provision", "craft", "word", "counsel"];
  /** Whom a person knows best, and why; and their standing in their settlement (ADR-0014). */
  const tiesBlock = (state: AppState, p: PersonInfo): Node => {
    const domains = domainsOf(state);
    const box = el("div", { className: "ties" }, el("h4", { text: "Knows people" }));
    if (p.standing) {
      box.append(el("p", { className: "standing-line", text: `Standing: ${standingText(p.standing, domains)}.` }));
    }
    if (p.ties.length === 0) {
      box.append(el("p", { className: "empty", text: "Nobody yet beyond their household." }));
      return box;
    }
    box.append(
      el(
        "ul",
        {},
        ...p.ties.map((t) =>
          el(
            "li",
            {},
            link(t.name, () => actions.focusPerson(t.person)),
            el("span", { className: "aside", text: ` ${t.reason}` }),
            el("span", { className: "tie-facts", text: ` (${tieText(t, domains)})` }),
          ),
        ),
      ),
    );
    return box;
  };
  /** What a person holds against whom and why, and what they have heard that is still news,
   * with who told them (wire 1.34, ADR-0016). */
  const wordBlock = (p: PersonInfo): Node => {
    const box = el("div", { className: "word" }, el("h4", { text: "Grievances and news" }));
    if (p.grievances.length === 0) {
      box.append(el("p", { className: "empty", text: "Holds no grievance." }));
    } else {
      box.append(
        el(
          "ul",
          { className: "grievances" },
          ...p.grievances.map((g) =>
            el(
              "li",
              {},
              el("span", { text: `Holds a grievance ${grievanceHead(g)}` }),
              el("span", { className: "aside", text: ` (${grievanceFacts(g)})` }),
            ),
          ),
        ),
      );
    }
    if (p.heard.length === 0) {
      box.append(el("p", { className: "empty", text: "Has heard no news." }));
    } else {
      box.append(
        el(
          "ul",
          { className: "heard" },
          ...p.heard.map((h) =>
            el(
              "li",
              {},
              el("span", { text: `${claimText(h)} ` }),
              h.from !== 0
                ? el(
                    "span",
                    { className: "aside" },
                    "(told by ",
                    link(h.fromName, () => actions.focusPerson(h.from)),
                    ` ${heardWhen(h)})`,
                  )
                : el("span", { className: "aside", text: `(${heardHow(h)})` }),
            ),
          ),
        ),
      );
    }
    return box;
  };
  /** Where a person stands on the questions of the day, and what moved them (wire 1.36). */
  const opinionBlock = (p: PersonInfo): Node => {
    const box = el("div", { className: "opinions" }, el("h4", { text: "Where they stand" }));
    if (p.positions.length === 0) {
      box.append(el("p", { className: "empty", text: "Holds no position yet: one is first held on the first of a month." }));
    } else {
      box.append(
        el(
          "ul",
          {},
          ...p.positions.map((q) =>
            el(
              "li",
              {},
              el("span", { text: `On ${q.question}: ` }),
              el("span", { className: "aside", text: positionText(q) }),
            ),
          ),
        ),
      );
    }
    if (p.values.length > 0) {
      box.append(
        el(
          "p",
          { className: "values" },
          el("span", { text: "What they hold dear: " }),
          el("span", { className: "aside", text: valuesText(p.values) }),
        ),
      );
    }
    box.append(
      p.ideologies.length === 0
        ? el("p", { className: "ideologies empty", text: "Holds to no ideology." })
        : el(
            "ul",
            { className: "ideologies" },
            ...p.ideologies.map((d) =>
              el(
                "li",
                {},
                el("span", { text: `Holds to ${d.name}: ` }),
                el("span", { className: "aside", text: ideologyText(d) }),
              ),
            ),
          ),
    );
    // The faction they belong to (wire 1.40, ADR-0017 §2).
    box.append(
      p.faction
        ? el("p", { className: "faction", text: factionText(p.faction) })
        : el("p", { className: "faction empty", text: "Belongs to no faction." }),
    );
    if (p.norms.length > 0) {
      box.append(
        el(
          "ul",
          { className: "norms" },
          ...p.norms.map((n) =>
            el(
              "li",
              {},
              el("span", { text: `That ${n.statement}: ` }),
              el("span", { className: "aside", text: normText(n) }),
            ),
          ),
        ),
      );
    }
    return box;
  };
  /** The technique chosen in the inspector's introduce form, kept while the inspector is redrawn. */
  let introChoice: { person: number; technique: number } | null = null;
  let introSelect: HTMLSelectElement | null = null;
  const knowsBlock = (welcome: Welcome | null, p: PersonInfo): Node => {
    const techniques = welcome?.techniques ?? [];
    const box = el("div", { className: "knows" }, el("h4", { text: "Knows" }));
    const rows = knowRows(p.knows, techniques);
    if (rows.length === 0) {
      box.append(el("p", { className: "empty", text: p.alive ? "Nothing yet." : "Nothing." }));
    } else {
      box.append(
        el(
          "ul",
          {},
          ...rows.map((r) =>
            el(
              "li",
              { className: `know-${r.state}` },
              el("span", { className: "know-name", text: r.name }),
              el("span", { className: "aside", text: ` ${r.text}` }),
            ),
          ),
        ),
      );
    }
    introSelect = null;
    const options = p.alive ? introducible(p.knows, techniques) : [];
    if (options.length === 0) return box;
    const select = el("select");
    select.id = "introduce-technique";
    for (const o of options) {
      const option = el("option", { text: o.heard ? `${o.name} (heard of)` : o.name });
      option.value = String(o.technique);
      select.append(option);
    }
    const chosen = introChoice;
    if (chosen?.person === p.id && options.some((o) => o.technique === chosen.technique)) {
      select.value = String(chosen.technique);
    }
    select.addEventListener("change", () => {
      introChoice = { person: p.id, technique: Number(select.value) };
    });
    const label = el("label", { text: "Introduce" });
    label.htmlFor = select.id;
    const teach = el("button", { text: "Teach" });
    teach.type = "submit";
    teach.id = "introduce-teach";
    teach.title = "They come to know it at once (god tool)";
    const tell = el("button", { text: "Tell of it" });
    tell.type = "button";
    tell.id = "introduce-tell";
    tell.title = "They only hear of it (god tool)";
    const form = el("form", { className: "introduce" }, label, select, teach, tell);
    const go = (awareOnly: boolean) => {
      teach.disabled = true;
      tell.disabled = true;
      void actions.introduceTechnique(p.id, Number(select.value), awareOnly);
    };
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      go(false);
    });
    tell.addEventListener("click", () => go(true));
    introSelect = select;
    box.append(form);
    return box;
  };
  /** The observer's hand on one person (M4c slice AJ, ADR-0016 §5): what the observer has done
   * to them and what came of it, and the two god tools that reach them, a whisper of news they
   * have not heard and an ideology to hear of. Nothing here chooses for them. */
  let observerSelects: HTMLSelectElement[] = [];
  const observerBlock = (welcome: Welcome | null, p: PersonInfo): Node => {
    const box = el("div", { className: "observer-hand" }, el("h4", { text: "The observer's hand" }));
    observerSelects = [];
    if (p.influences.length === 0) {
      box.append(el("p", { className: "empty", text: "The observer has not reached them." }));
    } else {
      box.append(
        el(
          "ul",
          { className: "influences" },
          ...p.influences.map((i) =>
            el(
              "li",
              {},
              el("span", { text: `${i.what}. ` }),
              el("span", { className: "aside", text: `(${lawDayText(i.minute)}; one recorded influence)` }),
            ),
          ),
        ),
      );
    }
    if (p.news.length > 0) {
      const select = el("select");
      select.id = "whisper-claim";
      for (const n of p.news) {
        const option = el("option", { text: claimText(n) });
        option.value = String(n.claim);
        select.append(option);
      }
      const label = el("label", { text: "Whisper" });
      label.htmlFor = select.id;
      const go = el("button", { text: "Whisper" });
      go.type = "submit";
      go.id = "whisper-go";
      go.title = "They hear it, from no one; what they do with it is theirs (god tool)";
      const form = el("form", { className: "whisper" }, label, select, go);
      form.addEventListener("submit", (event) => {
        event.preventDefault();
        go.disabled = true;
        void actions.whisper(p.id, Number(select.value));
      });
      observerSelects.push(select);
      box.append(form);
    }
    const ideologies = welcome?.ideologies ?? [];
    if (ideologies.length > 0) {
      const select = el("select");
      select.id = "tell-ideology";
      ideologies.forEach((d, k) => {
        const option = el("option", { text: d.name });
        option.value = String(k);
        option.title = d.legitimacy;
        select.append(option);
      });
      const label = el("label", { text: "Tell of" });
      label.htmlFor = select.id;
      const go = el("button", { text: "Tell them" });
      go.type = "submit";
      go.id = "tell-ideology-go";
      go.title = "They hear of it from no one and weigh it by what they hold dear (god tool)";
      const form = el("form", { className: "tell-ideology" }, label, select, go);
      form.addEventListener("submit", (event) => {
        event.preventDefault();
        go.disabled = true;
        void actions.tellOfIdeology(p.id, Number(select.value));
      });
      observerSelects.push(select);
      box.append(form);
    }
    // A disease brought to them, as if they took it elsewhere (M6a slice AZ, ADR-0021 §8).
    const diseases = welcome?.diseases ?? [];
    if (diseases.length > 0) {
      const select = el("select");
      select.id = "plague-disease";
      diseases.forEach((d, k) => {
        const option = el("option", { text: d.name });
        option.value = String(k);
        option.title = `It passes ${d.routes}`;
        select.append(option);
      });
      const label = el("label", { text: "Bring" });
      label.htmlFor = select.id;
      const go = el("button", { text: "Bring it" });
      go.type = "submit";
      go.id = "plague-go";
      go.title =
        "They have it as if they took it elsewhere; whether it goes further is the disease's and people's (god tool)";
      const form = el("form", { className: "plague" }, label, select, go);
      form.addEventListener("submit", (event) => {
        event.preventDefault();
        go.disabled = true;
        void actions.plague(p.id, Number(select.value));
      });
      observerSelects.push(select);
      box.append(form);
    }
    // A blessing or a curse on their own luck in material things (M4c slice AJ).
    {
      const period = el("select");
      period.id = "bless-days";
      for (const [days, text] of [
        [30, "a month"],
        [90, "a season"],
        [365, "a year"],
        [1825, "five years"],
      ] as const) {
        const option = el("option", { text });
        option.value = String(days);
        period.append(option);
      }
      period.value = "365";
      const strength = el("select");
      strength.id = "bless-share";
      strength.setAttribute("aria-label", "How far it moves their draws");
      for (const [share, text] of [
        [0.1, "a little"],
        [0.25, "a quarter of the way"],
        [0.5, "half the way"],
      ] as const) {
        const option = el("option", { text });
        option.value = String(share);
        strength.append(option);
      }
      strength.value = "0.25";
      const label = el("label", { text: "For" });
      label.htmlFor = period.id;
      const blessButton = el("button", { text: "Bless" });
      blessButton.type = "submit";
      blessButton.id = "bless-go";
      blessButton.title = "Their own chances of illness or accident fall, and of finding things out rise (god tool)";
      const curseButton = el("button", { text: "Curse" });
      curseButton.type = "button";
      curseButton.id = "curse-go";
      curseButton.title = "Their own chances of illness or accident rise, and of finding things out fall (god tool)";
      const form = el("form", { className: "bless" }, label, period, strength, blessButton, curseButton);
      const go = (curse: boolean) => {
        blessButton.disabled = true;
        curseButton.disabled = true;
        void actions.bless(p.id, curse, Number(period.value), Number(strength.value));
      };
      form.addEventListener("submit", (event) => {
        event.preventDefault();
        go(false);
      });
      curseButton.addEventListener("click", () => go(true));
      observerSelects.push(period, strength);
      box.append(form);
    }
    return box;
  };
  /**
   * A person's history (plan §2: "every entity has a history … a timeline"): the chronicle entries
   * loaded that name them, newest first, drawn as the chronicle panel draws them. Only what the
   * web already holds; nothing is asked of the host.
   */
  const historyBlock = (state: AppState, p: PersonInfo): Node => {
    const { shown, more } = personChronicle(state.chronicle, p.id);
    const block = el("div", { className: "history" }, el("h4", { text: "In the chronicle" }));
    const read = chronicleReadOf(state);
    const note = chronicleNote(read);
    if (shown.length === 0) {
      const text = chronicleEmptyText(read, "The chronicle loaded does not name them.");
      block.append(el("p", { className: read.loaded === 0 && read.error ? "form-error" : "empty", text }));
      if (note) block.append(el("p", { className: "note", text: note }));
      return block;
    }
    block.append(el("ol", { className: "chronicle" }, ...shown.map(chronicleItem)));
    if (note) block.append(el("p", { className: "note", text: note }));
    if (more > 0) {
      block.append(
        el("p", {
          className: "history-more",
          text: `${more} earlier ${more === 1 ? "entry names" : "entries name"} them.`,
        }),
      );
    }
    return block;
  };
  const inspector = (state: AppState, sel: Selection): Node[] => {
    const welcome = state.welcome;
    const close = el("button", { className: "icon", text: "×" });
    close.type = "button";
    close.setAttribute("aria-label", "Close the inspector");
    close.addEventListener("click", () => actions.select(null));
    const p: PersonInfo | null = sel.info;
    if (!p) {
      return [
        el("div", { className: "person-head" }, el("h3", { text: "Person" }), close),
        sel.error
          ? el("p", { className: "form-error", text: sel.error })
          : el("p", { className: "empty", text: "Asking the host…" }),
      ];
    }
    const now = state.snapshot?.clock?.minute ?? 0;
    const head: Node[] = [el("h3", { text: p.name })];
    if (p.alive && state.mapAvailable) {
      const follow = el("button", { className: "follow", text: "Follow" });
      follow.type = "button";
      follow.title = "Keep the map centred on them as they move; dragging the map stops it";
      follow.setAttribute("aria-pressed", String(state.following));
      follow.addEventListener("click", () =>
        actions.setFollowing(follow.getAttribute("aria-pressed") !== "true"),
      );
      head.push(follow);
    }
    const nodes: Node[] = [
      el("div", { className: "person-head" }, ...head, close),
      el("p", {
        className: "person-sub",
        text: `${p.sex === "female" ? "Female" : "Male"} · ${formatPersonAge(p.ageYears)} · ${p.origin}`,
      }),
    ];
    if (!p.alive && p.leftMinute > 0) {
      nodes.push(el("p", { text: `Left the valley ${formatSimMinute(p.leftMinute)}.` }));
    } else if (!p.alive) {
      nodes.push(
        el("p", { text: `Died ${formatSimMinute(p.diedMinute)}${p.cause ? ` of ${p.cause}` : ""}.` }),
      );
    } else {
      if (p.settlementName) {
        nodes.push(
          el(
            "p",
            { className: "person-sub" },
            "Lives at ",
            link(p.settlementName, () => actions.openSettlement(p.settlement)),
          ),
        );
      }
      // Someone whose settlement is lived by household is in a block of their day (wire 1.94,
      // ADR-0032 §6), not a step of a decision.
      const brief = briefOf(state.snapshot, state.inView, p.id);
      const block = brief && brief.blockUntilMinute > 0 ? brief : null;
      nodes.push(
        el(
          "p",
          { className: "doing" },
          el("span", { className: "dot" }),
          block ? activityName(welcome, block.activity) : p.doing,
          el("span", {
            className: "since",
            text: block
              ? `their day lived by household · this block ends ${formatClockTime(block.blockUntilMinute, now)}`
              : `since ${formatClockTime(p.sinceMinute, now)} · this step ends ${formatClockTime(p.untilMinute, now)}`,
          }),
        ),
      );
      const dot = nodes[nodes.length - 1]?.firstChild as HTMLElement | null;
      const shown = block ? block.activity : p.activity;
      if (dot) dot.style.background = cssColour(activityColour(welcome?.activities[shown]));
      const needs = el("dl", { className: "needs" });
      needs.append(...meter("Hunger", p.hunger, 0.5));
      needs.append(...meter("Tiredness", p.sleepPressure));
      needs.append(...meter("Loneliness", p.loneliness));
      needs.append(
        el("dt", { text: "At home" }),
        el("dd", {
          text: `food for ${formatDays(p.householdFoodDays)} (${formatDays(p.householdReadyDays)} ready to eat) · firewood for ${formatDays(p.householdFuelDays)} · water for ${formatDays(p.householdWaterDays)}`,
        }),
      );
      const goods = welcome?.goods ?? [];
      const stored = p.stores
        .filter((s) => goods[s.good]?.purpose !== "tool" && s.kg >= 0.5)
        .map((s) => `${goods[s.good]?.name ?? "?"} ${formatKg(s.kg)}`);
      if (stored.length > 0) {
        needs.append(el("dt", { text: "Stores" }), el("dd", { text: stored.join(" · ") }));
      }
      const tools = p.stores
        .filter((s) => goods[s.good]?.purpose === "tool" && s.kg >= 0.01)
        .map((s) => `${goods[s.good]?.name ?? "?"} ${formatTools(s.kg)}`);
      if (tools.length > 0) {
        needs.append(el("dt", { text: "Tools" }), el("dd", { text: tools.join(" · ") }));
      }
      const skills = [...p.skills]
        .sort((a, b) => b.level - a.level)
        .filter((k) => k.level >= 0.05)
        .map((k) => `${welcome?.skills[k.skill]?.name ?? "?"} ${formatPercent(k.level)}`);
      if (skills.length > 0) {
        needs.append(el("dt", { text: "Skills" }), el("dd", { text: skills.join(" · ") }));
      }
      if (p.householdTaste) {
        needs.append(el("dt", { text: "Builds" }), el("dd", { text: p.householdTaste }));
      }
      const load = goods[p.carryGood];
      const carrying = [
        load && p.carryKg > 0
          ? `${formatKg(p.carryKg)} of ${load.name.toLowerCase()}${p.carryFoodKcal > 0 ? ` (${Math.round(p.carryFoodKcal).toLocaleString()} kcal)` : ""}`
          : "",
        p.carryWaterL > 0 ? `${p.carryWaterL.toFixed(0)} L of water` : "",
      ].filter(Boolean);
      if (carrying.length > 0) {
        needs.append(el("dt", { text: "Carrying" }), el("dd", { text: carrying.join(" and ") }));
      }
      nodes.push(needs);
      const [latest, ...earlier] = p.decisions;
      if (latest) {
        // The newest decision is what they do now: hired field work is named (wire 1.114).
        const why = whyBlock(welcome, latest, now, p.alive ? p : null);
        if (earlier.length > 0) {
          why.appendChild(
            el(
              "ol",
              { className: "earlier" },
              ...earlier.map((d) =>
                el("li", {
                  text: `${formatClockTime(d.minute, now)} · ${d.chosen ? activityName(welcome, d.chosen.activity) : "?"} (${formatPercent(d.probability)})`,
                }),
              ),
            ),
          );
        }
        nodes.push(why);
      } else {
        nodes.push(
          el("p", {
            className: "empty",
            text: "No decisions recorded. They are kept while a place is lived in detail, and for two days after.",
          }),
        );
      }
    }
    nodes.push(knowsBlock(welcome, p));
    nodes.push(...factRows(state.facts[factKey({ subject: "person", id: p.id })]));
    const household = factRows(state.facts[factKey({ subject: "household", id: p.household })]);
    if (p.alive && household.length > 0) {
      nodes.push(el("div", { className: "household-facts" }, el("h4", { text: "Their household" }), ...household));
    }
    if (p.residence.length > 0) {
      nodes.push(
        el(
          "div",
          { className: "residence" },
          el("h4", { text: p.residence.length > 1 ? "Where they have lived" : "Where they live" }),
          el("ul", {}, ...p.residence.map((line) => el("li", { text: line }))),
        ),
      );
    }
    nodes.push(historyBlock(state, p));
    if (p.alive && p.places.length > 0) {
      nodes.push(
        el(
          "div",
          { className: "places" },
          el("h4", { text: "Places their household knows" }),
          el("ul", {}, ...p.places.map((line) => el("li", { text: line }))),
        ),
      );
    }
    // What their household believes other settlements' sellers offer (wire 1.54, ADR-0019 §1).
    if (p.alive && p.reports.length > 0) {
      nodes.push(
        el(
          "div",
          { className: "reports" },
          el("h4", { text: "Prices their household has heard of elsewhere" }),
          el("ul", {}, ...p.reports.map((line) => el("li", { text: `${line}.` }))),
        ),
      );
    }
    // The errand their household means to run (wire 1.55, ADR-0019 §6).
    if (p.alive && p.errand) {
      nodes.push(el("p", { className: "errand", text: `${p.errand}.` }));
    }
    // The buildings of other settlements they have seen (wire 1.56, M5b slice AR).
    if (p.alive && p.seenAway) {
      nodes.push(el("p", { className: "seen-away", text: `Seen elsewhere: ${p.seenAway}.` }));
    }
    // Where their household went for water today (wire 1.61, M6a slice AY).
    if (p.alive && p.water) {
      nodes.push(el("p", { className: "water", text: `${p.water}.` }));
    }
    // Their infections, as the kernel knows them (wire 1.62, M6a slice AZ): no one in the world
    // knows where a sickness came from.
    if (p.sickness.length > 0) {
      nodes.push(
        el(
          "div",
          { className: "sickness" },
          el("h4", { text: "Sickness" }),
          el("ul", {}, ...p.sickness.map((line) => el("li", { text: `${line}.` }))),
        ),
      );
    }
    // The water they hold sickens, and why (wire 1.63, M6a slice BA): what they believe from what
    // they heard, which may be wrong.
    if (p.alive && p.suspicions.length > 0) {
      nodes.push(
        el(
          "div",
          { className: "suspicions" },
          el("h4", { text: "Suspects the water" }),
          el("ul", {}, ...p.suspicions.map((line) => el("li", { text: `${line}.` }))),
        ),
      );
    }
    // Their household's fire and their light, in the kernel's words: the hearth's fire kept in,
    // lit only for meals or out, and the wood of its next day of meals (the cooking-fuel brief
    // §10, item 7, in the same field, no wire change); then at work by lamplight, or the lamp
    // their household holds and how long its fuel lasts (wire 1.99, M10b slice DU).
    if (p.alive && p.light) {
      nodes.push(
        el(
          "div",
          { className: "light" },
          el("h4", { text: "Fire and light" }),
          el("p", { text: `${p.light}.` }),
        ),
      );
    }
    // Their care of other homes (wire 1.104, M10c slice DZ): the sick they were first to tend and
    // what came of it, and the calls for carers their household stands in.
    if (p.alive && p.care) {
      nodes.push(el("div", { className: "care" }, el("h4", { text: "Care" }), el("p", { text: `${p.care}.` })));
    }
    // Their teaching and study (wire 1.105, M10c slice EB).
    if (p.alive && p.teaching) {
      nodes.push(
        el("div", { className: "teaching" }, el("h4", { text: "Teaching" }), el("p", { text: `${p.teaching}.` })),
      );
    }
    // Their letters: records written and read (wire 1.106, M10c slice EC).
    if (p.alive && p.letters) {
      nodes.push(el("div", { className: "letters" }, el("h4", { text: "Letters" }), el("p", { text: `${p.letters}.` })));
    }
    if (p.alive) nodes.push(tiesBlock(state, p), wordBlock(p), opinionBlock(p));
    if (p.alive) nodes.push(observerBlock(welcome, p));
    if (p.kin.length > 0 || p.family.length > 0) {
      nodes.push(
        el(
          "div",
          { className: "kin" },
          el("h4", { text: "Family" }),
          ...p.family.map((line) => el("p", { className: "family-note", text: line })),
          el(
            "ul",
            {},
            ...p.kin.map((k) =>
              el(
                "li",
                {},
                link(k.name, () => actions.focusPerson(k.id)),
                ` ${k.relation}${k.alive ? "" : k.left ? " (left)" : " (dead)"}`,
              ),
            ),
          ),
        ),
      );
    }
    return nodes;
  };
  // ---- Line charts: the wealth panel's Ginis, a settlement's people a year -----------------
  const LINE_W = 220;
  const LINE_H = 48;
  /** An SVG chart of `lines` (class, polyline points) in a LINE_W × LINE_H box, named `label`. */
  const lineChart = (className: string, label: string, lines: [string, string][]): SVGSVGElement => {
    const ns = "http://www.w3.org/2000/svg";
    const svg = document.createElementNS(ns, "svg");
    svg.setAttribute("viewBox", `0 0 ${LINE_W} ${LINE_H}`);
    svg.setAttribute("class", className);
    svg.setAttribute("role", "img");
    svg.setAttribute("aria-label", label);
    for (const [key, points] of lines) {
      const line = document.createElementNS(ns, "polyline");
      line.setAttribute("points", points);
      line.setAttribute("class", key);
      svg.append(line);
    }
    return svg;
  };

  // ---- A settlement's page (plan §2, "every entity has a timeline"; §8 34) ---------------
  /** The key of the settlement's page last drawn: it is drawn again only when what it shows
   * changes. */
  let renderedSettlementKey = "";
  /** What a settlement's page shows, as plain data: its key is what it is memoized on. The words
   * are the kernel's (its brief); the people a year and the Ginis are the wealth reply's. */
  const settlementView = (state: AppState, id: number) => {
    const s = state.snapshot?.settlements.find((x) => x.id === id) ?? null;
    const wealth = state.wealth?.settlements.find((x) => x.settlement === id) ?? null;
    return {
      id,
      brief: s,
      bands: (state.snapshot?.bands ?? []).filter((b) => b.from === id).map((b) => b.words),
      wealth,
      wealthRead: state.wealth !== null,
      wealthError: state.wealthError,
      mapAvailable: state.mapAvailable,
      // The year the clock is in: its travel is "so far".
      thisYear: yearOf(state.snapshot?.clock?.minute ?? 0),
      facts: state.facts[factKey({ subject: "settlement", id })] ?? [],
    };
  };
  const settlementPageNodes = (view: ReturnType<typeof settlementView>): Node[] => {
    const close = el("button", { className: "icon", text: "×" });
    close.type = "button";
    close.setAttribute("aria-label", "Close the settlement's page");
    close.title = "Close (Esc): back to what was shown before";
    close.addEventListener("click", () => actions.closeSettlement());
    const s = view.brief;
    if (!s) {
      return [
        el("div", { className: "person-head settlement-head" }, el("h3", { text: "Settlement" }), close),
        el("p", { className: "empty", text: "This settlement is not in this world." }),
      ];
    }
    const nodes: Node[] = [
      el("div", { className: "person-head settlement-head" }, el("h3", { text: s.name }), close),
      el("p", {
        className: "person-sub settlement-founded",
        text: `Founded ${formatSimMinute(s.foundedMinute)}${s.founding ? `, ${s.founding}` : ""}.`,
      }),
    ];
    // Wire 1.123: the culture its founding group was created under, when it was.
    const by = foundedBy(s);
    if (by) nodes.push(el("p", { className: "person-sub settlement-founded-by", text: by }));
    const abandoned = s.abandonedMinute >= 0;
    const now: (Node | string)[] = [
      abandoned
        ? `Abandoned ${formatSimMinute(s.abandonedMinute)}`
        : `${s.population} ${s.population === 1 ? "person" : "people"} · food for ${formatDays(s.foodDays)}`,
      s.harvestKg > 0 && !abandoned ? ` · harvest so far ${formatKg(s.harvestKg)}` : "",
      s.foodShort && !abandoned ? el("span", { className: "badge warn", text: "short of food" }) : "",
      s.householdResolved ? el("span", { className: "badge", text: "lived by household" }) : "",
    ];
    if (view.mapAvailable) now.push(" · ", link("Locate", () => actions.focusSettlement(s.id)));
    nodes.push(el("p", { className: "settlement-now" }, ...now));
    // Its brief's words, as the list of settlements gives them.
    const words = el("div", { className: "settlement-words" });
    if (s.year) words.append(el("p", { className: "since", text: `In the past year: ${s.year}.` }));
    if (s.contacts) {
      words.append(el("p", { className: "since contacts", text: `Between settlements, ${s.contacts}.` }));
    }
    for (const c of s.coalitions) words.append(el("p", { className: "since coalition", text: `${c}.` }));
    if (s.style) words.append(el("p", { className: "since style", text: `Building: ${s.style}.` }));
    for (const b of view.bands) words.append(el("p", { className: "since band", text: `${b}.` }));
    if (words.childElementCount > 0) nodes.push(words);
    nodes.push(...factRows(view.facts));
    // Its people a year (wire 1.118).
    nodes.push(el("h4", { text: "People a year" }));
    const w = view.wealth;
    const years = w?.peopleYears ?? [];
    if (years.length > 0) {
      const { points, top } = peopleLine(years, LINE_W, LINE_H);
      nodes.push(
        el(
          "figure",
          { className: "gini-figure people-figure" },
          lineChart("gini-chart people-chart", peopleChartLabel(years), [["people-line", points]]),
          el(
            "figcaption",
            {},
            el("span", { className: "key people-line", text: "people" }),
            el("span", { className: "aside", text: ` · at each year's start, 0 to ${top}` }),
          ),
        ),
        el("p", { className: "record people-summary", text: peopleSummary(years) }),
      );
      const head = el(
        "tr",
        {},
        ...["Year", "At the start", "Born", "Died", "Came", "Went", "At the end"].map((h) =>
          el("th", { text: h }),
        ),
      );
      const rows = peopleYearRows(years).map((r) =>
        el(
          "tr",
          {},
          ...[r.year, r.start, r.born, r.died, r.came, r.went, r.end].map((v) => el("td", { text: v })),
        ),
      );
      nodes.push(
        el(
          "div",
          { className: "table-scroll" },
          el("table", { className: "statements people-years" }, el("thead", {}, head), el("tbody", {}, ...rows)),
        ),
      );
    } else if (view.wealthError && !view.wealthRead) {
      nodes.push(el("p", { className: "form-error", text: `Its years could not be read: ${view.wealthError}` }));
    } else if (!view.wealthRead) {
      nodes.push(el("p", { className: "empty", text: "Asking the host…" }));
    } else {
      nodes.push(
        el("p", {
          className: "aside",
          text: "Its people are counted at each year's end; none has ended here yet.",
        }),
      );
    }
    // Its travel, the year before and this year so far, as the kernel's tally holds it (wire 1.121).
    nodes.push(el("h4", { text: "Travel" }));
    const travel = w?.travel ?? [];
    if (travel.length > 0) {
      for (const y of [...travel].reverse()) {
        const section = el(
          "section",
          { className: "travel-year" },
          el("p", {
            className: "record travel-summary",
            text: `${travelYearName(y, view.thisYear)}: ${travelSummary(y)}`,
          }),
        );
        const groups = travelGroupRows(y).map((r) =>
          el("tr", {}, ...[r.group, r.days, r.minutes, r.median].map((v) => el("td", { text: v }))),
        );
        const purposes = travelPurposeRows(y).map((r) =>
          el("tr", {}, ...[r.purpose, r.trips, r.minutes].map((v) => el("td", { text: v }))),
        );
        const head = (...hs: string[]) => el("thead", {}, el("tr", {}, ...hs.map((h) => el("th", { text: h }))));
        section.append(
          el(
            "div",
            { className: "table-scroll" },
            el(
              "table",
              { className: "statements travel-groups" },
              el("caption", { text: "By what their household lives by" }),
              head("Who", "Days", "A day, on average", "Median day"),
              el("tbody", {}, ...groups),
            ),
          ),
        );
        if (purposes.length > 0) {
          section.append(
            el(
              "div",
              { className: "table-scroll" },
              el(
                "table",
                { className: "statements travel-purposes" },
                el("caption", { text: "By what they went for" }),
                head("Purpose", "Trips", "A day, over everyone's days"),
                el("tbody", {}, ...purposes),
              ),
            ),
          );
        }
        const modes = travelModesText(y);
        if (modes) section.append(el("p", { className: "since travel-modes", text: modes }));
        nodes.push(section);
      }
      nodes.push(
        el("p", {
          className: "aside",
          text: "Each resident's day is counted at midnight, the minutes of every trip they set off on and of waits that lengthened one; a trip's minutes go to the purpose it set off for. Read with the wealth measures, so as of the month's start.",
        }),
      );
    } else if (view.wealthError && !view.wealthRead) {
      nodes.push(el("p", { className: "form-error", text: `Its travel could not be read: ${view.wealthError}` }));
    } else if (!view.wealthRead) {
      nodes.push(el("p", { className: "empty", text: "Asking the host…" }));
    } else {
      nodes.push(
        el("p", {
          className: "aside",
          text: "No day of its people's travel is counted yet this year or last; each day is counted at midnight.",
        }),
      );
    }
    // Its wealth at each year's end, as the wealth panel draws it.
    const gini = w ? giniChart(w) : null;
    if (gini) nodes.push(el("h4", { text: "Wealth at each year's end" }), gini);
    if (view.wealthError && view.wealthRead) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${view.wealthError}` }));
    }
    return nodes;
  };

  // ---- A building's page (plan §2, core loop 3) -----------------------------------------
  /** The key of the building's page last drawn: it is drawn again only when what it shows changes. */
  let renderedBuildingKey = "";
  /** What a building's page shows, as plain data: its key is what it is memoized on. Every text
   * is the kernel's, split into labelled parts; names come from what the observer already holds. */
  const buildingView = (state: AppState, page: BuildingPage) => {
    const b = page.info;
    if (!b) return { id: page.id, error: page.error, gone: true as const };
    const households = (state.wealth?.settlements ?? []).flatMap((s) => s.households);
    const settlement = state.snapshot?.settlements.find((s) => s.id === b.settlement) ?? null;
    return {
      id: b.id,
      error: page.error,
      gone: false as const,
      title: buildingTitle(b),
      shape: shapeWords(b),
      rows: buildingRows(b),
      at: [b.x, b.y] as [number, number],
      household: {
        id: b.household,
        name: householdName(households, b.household),
        member: eldestOf(state.snapshot, state.inView, b.household),
      },
      settlement: settlement ? { id: settlement.id, name: settlement.name } : null,
      firm: b.firm,
      fireId: b.fireId,
      styleFrom: b.styleFrom,
      followed: page.followed ? { id: page.followed.id, name: buildingTitle(page.followed) } : null,
      mapAvailable: state.mapAvailable,
      facts: state.facts[factKey({ subject: "household", id: b.household })] ?? [],
    };
  };
  const buildingPageNodes = (view: ReturnType<typeof buildingView>): Node[] => {
    const close = el("button", { className: "icon", text: "×" });
    close.type = "button";
    close.setAttribute("aria-label", "Close the building's page");
    close.title = "Close (Esc): back to what was shown before";
    close.addEventListener("click", () => actions.closeBuilding());
    if (view.gone) {
      return [
        el("div", { className: "person-head building-head" }, el("h3", { text: "Building" }), close),
        view.error
          ? el("p", { className: "form-error", text: `The buildings could not be read: ${view.error}` })
          : el("p", { className: "empty", text: "This building is no longer on the map." }),
      ];
    }
    const nodes: Node[] = [
      el("div", { className: "person-head building-head" }, el("h3", { text: view.title }), close),
      el("p", { className: "person-sub building-shape", text: capitalise(view.shape) }),
    ];
    // Its household (the link selects its eldest member), and where it stands.
    const name = view.household.name ?? "Its household";
    const member = view.household.member;
    const whose: (Node | string)[] = [
      // Neither while the page cannot know: where many live it asks after the household.
      typeof member === "number" ? link(name, () => actions.focusPerson(member)) : name,
      member === null ? " (nobody of it lives now)" : "",
    ];
    if (view.settlement) {
      const { id, name: place } = view.settlement;
      whose.push(" · at ", link(place, () => actions.openSettlement(id)));
    }
    if (view.mapAvailable) {
      const [x, y] = view.at;
      whose.push(" · ", link("Locate", () => actions.locate(x, y)));
    }
    nodes.push(el("p", { className: "building-household" }, ...whose));
    if (view.error) {
      nodes.push(
        el("p", { className: "form-error", text: `Not read again: ${view.error}. Shown as last read.` }),
      );
    }
    const facts = el("dl", { className: "facts building-facts" });
    const fireLink = () => {
      const fire = view.fireId;
      const open = link("Open the fire's page", () => {
        actions.openIncident(4, fire);
        $("incidents-panel").scrollIntoView({ block: "nearest" });
      });
      open.classList.add("building-fire-open");
      return open;
    };
    for (const row of view.rows) {
      const dd = el("dd", { text: row.text });
      dd.dataset.part = row.key;
      if (row.key === "fire" && view.fireId !== 0) dd.append(" ", fireLink());
      if (row.key === "style" && view.styleFrom !== 0) {
        const followed = view.followed;
        dd.append(
          " ",
          followed
            ? link(`Open the ${followed.name.toLowerCase()} it followed`, () => actions.openBuilding(followed.id))
            : "(that building is gone)",
        );
      }
      facts.append(el("dt", { text: row.label }), dd);
    }
    if (view.fireId !== 0 && !view.rows.some((r) => r.key === "fire")) {
      facts.append(el("dt", { text: "Fire" }), el("dd", {}, fireLink()));
    }
    if (view.firm !== 0) {
      const firm = view.firm;
      facts.append(
        el("dt", { text: "Workshop" }),
        el("dd", {}, link("Open the workshop's page", () => showFirm(firm))),
      );
    }
    nodes.push(facts);
    const household = factRows(view.facts);
    if (household.length > 0) nodes.push(el("h4", { text: "Its household" }), ...household);
    return nodes;
  };
  const renderPeople = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const sel = state.selected;
    const page = state.building;
    if (world && !page && state.settlementPage !== null) {
      const view = settlementView(state, state.settlementPage);
      const key = JSON.stringify(view);
      if (key === renderedSettlementKey) return;
      renderedSettlementKey = key;
      renderedBuildingKey = "";
      // What the panel showed before is drawn afresh when the page closes.
      renderedSelection = undefined;
      peopleKey = "";
      peopleBody.replaceChildren(...settlementPageNodes(view));
      return;
    }
    renderedSettlementKey = "";
    if (world && page) {
      const view = buildingView(state, page);
      const key = JSON.stringify(view);
      if (key === renderedBuildingKey) return;
      renderedBuildingKey = key;
      // What the panel showed before is drawn afresh when the page closes.
      renderedSelection = undefined;
      peopleKey = "";
      peopleBody.replaceChildren(...buildingPageNodes(view));
      return;
    }
    renderedBuildingKey = "";
    if (world && sel) {
      // Following changes without a new selection: the button tells it in place.
      peopleBody.querySelector(".person-head .follow")?.setAttribute("aria-pressed", String(state.following));
      const household = sel.info?.household ?? 0;
      const chronicleKey = JSON.stringify([
        chronicleReadOf(state),
        state.facts[factKey({ subject: "person", id: sel.id })],
        state.facts[factKey({ subject: "household", id: household })],
      ]);
      if (renderedSelection === sel && renderedSelectionChronicle === chronicleKey) return;
      // Not while a technique is being chosen: the list would be replaced under the pointer.
      if (introSelect?.isConnected && document.activeElement === introSelect) return;
      if (observerSelects.some((x) => x.isConnected && document.activeElement === x)) return;
      renderedSelection = sel;
      renderedSelectionChronicle = chronicleKey;
      peopleKey = "";
      peopleBody.replaceChildren(...inspector(state, sel));
      return;
    }
    renderedSelection = undefined;
    const people = state.snapshot?.people ?? [];
    const settlements = state.snapshot?.settlements ?? [];
    const bands = state.snapshot?.bands ?? [];
    const key = JSON.stringify([
      world?.worldId ?? null,
      people.length,
      bands.map((b) => [b.id, b.words]),
      settlements.map((s) => [
        s.id,
        s.population,
        Math.floor(s.foodDays),
        s.foodShort,
        Math.round(s.harvestKg / 100),
        s.year,
        s.abandonedMinute,
        s.contacts,
        s.coalitions,
        s.style,
        s.householdResolved,
      ]),
      state.snapshot?.clock?.resolutionByFocus ?? false,
      actions.resolutionPins(),
      state.welcome?.activities.length ?? 0,
    ]);
    if (key === peopleKey) return;
    peopleKey = key;
    if (!world) {
      peopleBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    if (people.length === 0) {
      peopleBody.replaceChildren(
        el("p", {
          className: "empty",
          text: "Nobody lives here. Worlds saved before people existed have none; a new world begins with a founding band.",
        }),
      );
      return;
    }
    // Resolution by focus (wire 1.93, M9b slice DK, ADR-0032 §6): off, every settlement is lived
    // in detail; on, those away from the one last chosen here, and not held, by household.
    const byFocus = state.snapshot?.clock?.resolutionByFocus ?? false;
    const pins = actions.resolutionPins();
    const nodes: Node[] = [];
    if (settlements.length > 3) {
      const toggle = el("input");
      toggle.type = "checkbox";
      toggle.id = "resolution-by-focus";
      toggle.checked = byFocus;
      toggle.addEventListener("change", () => actions.setResolutionByFocus(toggle.checked));
      const label = el(
        "label",
        { className: "resolution" },
        toggle,
        " Live settlements away from the one you choose by household, a day at a time",
      );
      label.htmlFor = toggle.id;
      nodes.push(el("p", {}, label));
    }
    const pinButton = (id: number): HTMLElement => {
      const pinned = pins.includes(id);
      const b = el("button", { className: "pin", text: pinned ? "Let go" : "Hold in detail" });
      b.addEventListener("click", () => actions.pinSettlement(id, !pinned));
      return b;
    };
    nodes.push(...settlements.map((s) =>
      el(
        "p",
        {},
        link(s.name, () => actions.openSettlement(s.id)),
        s.householdResolved ? el("span", { className: "badge", text: "lived by household" }) : "",
        byFocus && s.abandonedMinute < 0 ? pinButton(s.id) : "",
        ` · ${s.population} people · food for ${formatDays(s.foodDays)}`,
        s.harvestKg > 0 ? ` · harvest so far ${formatKg(s.harvestKg)}` : "",
        s.foodShort && s.abandonedMinute < 0
          ? el("span", { className: "badge warn", text: "short of food" })
          : "",
        s.abandonedMinute >= 0
          ? el("span", {
              className: "badge",
              text: `abandoned ${formatSimMinute(s.abandonedMinute)}`,
            })
          : "",
        el("span", {
          className: "since",
          text: `founded ${formatSimMinute(s.foundedMinute)}${s.founding ? `, ${s.founding}` : ""}`,
        }),
        s.year ? el("span", { className: "since", text: `In the past year: ${s.year}.` }) : "",
        s.contacts
          ? el("span", { className: "since contacts", text: `Between settlements, ${s.contacts}.` })
          : "",
        ...s.coalitions.map((c) => el("span", { className: "since coalition", text: `${c}.` })),
        // Its way of building on the three clocks (wire 1.56, M5b slice AR).
        s.style ? el("span", { className: "since style", text: `Building: ${s.style}.` }) : "",
        // Its bands not yet home (wire 1.74, M6c slice BJ).
        ...bands
          .filter((b) => b.from === s.id)
          .map((b) => el("span", { className: "since band", text: `${b.words}.` })),
      ),
    ));
    nodes.push(
      el("p", {
        className: "empty",
        text: "Click a person on the map to see what they are doing, and why.",
      }),
    );
    const legend = el("ul", { className: "legend activities" });
    for (const a of state.welcome?.activities ?? []) {
      const swatch = el("span", { className: "swatch" });
      swatch.style.background = cssColour(activityColour(a));
      legend.append(el("li", {}, swatch, a.name));
    }
    nodes.push(legend);
    const fieldLegend = el("ul", { className: "legend fields" });
    for (const f of FIELD_LEGEND) {
      const swatch = el("span", { className: "swatch square" });
      swatch.style.background = cssColour(f.fill);
      fieldLegend.append(el("li", {}, swatch, f.label));
    }
    nodes.push(el("p", { className: "legend-title", text: "Fields" }), fieldLegend);
    const hutLegend = el("ul", { className: "legend huts" });
    for (const h of BUILDING_LEGEND) {
      const swatch = el("span", { className: "swatch" });
      swatch.style.background = cssColour(h.fill);
      hutLegend.append(el("li", {}, swatch, h.label));
    }
    nodes.push(el("p", { className: "legend-title", text: "Huts" }), hutLegend);
    // Wire 1.124: a sound roof's colour by the walls under it, and the mark of a works machine.
    const wallLegend = el("ul", { className: "legend walls" });
    for (const w of [
      ...WALL_LEGEND.map((x) => ({ label: x.walls, fill: x.fill })),
      { label: "a works machine stands in it: a wheel, an engine, a furnace", fill: WORKS_MARK },
    ]) {
      const swatch = el("span", { className: "swatch square" });
      swatch.style.background = cssColour(w.fill);
      wallLegend.append(el("li", {}, swatch, w.label));
    }
    nodes.push(
      el("p", { className: "legend-title", text: "Roofs by the walls under them, darker the taller" }),
      wallLegend,
    );
    // The rings over the later buildings' roofs (slice B21).
    const programLegend = el("ul", { className: "legend programs" });
    for (const p of PROGRAM_LEGEND) {
      const swatch = el("span", { className: "swatch" });
      swatch.style.background = cssColour(p.fill);
      programLegend.append(el("li", {}, swatch, p.label));
    }
    nodes.push(el("p", { className: "legend-title", text: "Rings on roofs" }), programLegend);
    const pathLegend = el("ul", { className: "legend paths" });
    for (const p of PATH_LEGEND) {
      const swatch = el("span", { className: "swatch square" });
      swatch.style.background = cssColour(p.fill);
      pathLegend.append(el("li", {}, swatch, p.label));
    }
    nodes.push(el("p", { className: "legend-title", text: "Paths" }), pathLegend);
    peopleBody.replaceChildren(...nodes);
  };

  // ---- Settlements side by side (plan §2, "Comparison"; §8 33, ninth) ----------------------
  // A column a settlement, joining what the observer already reads (`compare.ts`). Drawn in its
  // own box beside the people list, so the list's redraws leave the toggle and the table alone.
  const compareBox = $("settlements-compare");
  const compareToggle = $<HTMLButtonElement>("compare-toggle");
  const compareBody = $("compare-body");
  let compareKey = "";
  const compareTable = (c: Comparison): HTMLElement => {
    const head = el(
      "tr",
      {},
      el("td", { className: "corner" }),
      ...c.columns.map((col) => {
        const th = el(
          "th",
          {},
          link(col.name, () => actions.openSettlement(col.id)),
          col.abandoned ? el("span", { className: "badge", text: "abandoned" }) : "",
        );
        th.scope = "col";
        return th;
      }),
    );
    const bodies = c.groups.map((g) => {
      const heading = el("th", { className: "group", text: g.heading });
      heading.scope = "rowgroup";
      heading.colSpan = c.columns.length + 1;
      return el(
        "tbody",
        {},
        el("tr", {}, heading),
        ...g.rows.map((r) => {
          const label = el("th", { text: r.label });
          label.scope = "row";
          return el("tr", {}, label, ...r.cells.map((v) => el("td", { text: v || "—" })));
        }),
      );
    });
    const table = el(
      "table",
      { className: "compare" },
      el("caption", { text: "Settlements side by side, as the panels last read them" }),
      el("thead", {}, head),
      ...bodies,
    );
    // Wide with many settlements: the table scrolls inside its own box, the page does not.
    const scroller = el("div", { className: "compare-scroll" }, table);
    scroller.tabIndex = 0;
    scroller.setAttribute("role", "region");
    scroller.setAttribute("aria-label", "Settlements side by side");
    return scroller;
  };
  const renderCompare = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const settlements = state.snapshot?.settlements ?? [];
    const shown = world !== null && !state.selected && settlements.length >= 2;
    const compareOpen = state.compareOpen;
    compareBox.hidden = !shown;
    compareToggle.setAttribute("aria-expanded", String(shown && compareOpen));
    setText(compareToggle, compareOpen ? "Hide the comparison" : "Compare settlements");
    compareBody.hidden = !shown || !compareOpen;
    if (!shown || !compareOpen) {
      if (compareKey !== "") {
        compareKey = "";
        compareBody.replaceChildren();
      }
      return;
    }
    const c = comparison({
      settlements,
      government: state.government,
      wealth: state.wealth,
      markets: state.markets,
      firms: state.firms,
      goods: state.welcome?.goods ?? [],
      services: state.services,
      thisYear: yearOf(state.snapshot?.clock?.minute ?? 0),
    });
    // A source never read because its read failed is told as failed, not as on its way.
    const notes = compareNotes(c, {
      government: state.governmentError,
      wealth: state.wealthError,
      markets: state.marketsError,
      firms: state.firmsError,
      services: state.servicesError,
    });
    const key = JSON.stringify([c, notes]);
    if (key === compareKey) return;
    compareKey = key;
    const nodes: Node[] = [compareTable(c)];
    if (notes.asking) nodes.push(el("p", { className: "empty", text: notes.asking }));
    if (notes.failed) nodes.push(el("p", { className: "form-error", text: notes.failed }));
    if (notes.stale) nodes.push(el("p", { className: "note", text: notes.stale }));
    nodes.push(
      el("p", {
        className: "aside",
        text: "Each row is what its own panel shows, in the kernel's words and measures, lined up. Services count each settlement's homes as the Water and Help-at-a-fire lenses read them: water within reach on the paths as last surveyed, where they drew and who came to a fire over the past days, and who could come now.",
      }),
    );
    compareBody.replaceChildren(...nodes);
  };
  compareToggle.addEventListener("click", () => {
    compareKey = "";
    actions.setCompareOpen(!store.state.compareOpen);
    renderCompare(store.state);
  });

  const firmsPanel = $("firms-panel");
  /** Opens a workshop's page and brings the workshops panel into view. */
  const showFirm = (id: number) => {
    actions.openFirm(id);
    firmsPanel.scrollIntoView({ block: "nearest" });
  };

  /**
   * A chronicle entry as a list item: its names link to the person, settlement or workshop, and
   * the incident it tells of and where it happened can be opened and located. The chronicle panel
   * and a person's history (the inspector) draw entries alike.
   */
  const chronicleItem = (e: ChronicleEntry): HTMLElement => {
    const text = el("span", { className: "text" });
    for (const span of e.spans) {
      if (span.kind === "person") {
        text.append(link(span.text, () => actions.focusPerson(span.id)));
      } else if (span.kind === "settlement") {
        text.append(link(span.text, () => actions.openSettlement(span.id)));
      } else if (span.kind === "firm") {
        text.append(link(span.text, () => showFirm(span.id)));
      } else {
        text.append(span.text);
      }
    }
    // Wire 1.65: the incident or outbreak it tells of opens its page; where it happened
    // can be looked at. The camera moves only when asked.
    const tools: (Node | string)[] = [];
    if (e.link) {
      const { kind, id } = e.link;
      const open = link("Open", () => {
        if (kind === 3) actions.openOutbreak(id);
        else if (kind === 5) actions.openConflagration(id);
        else if (kind === 12) actions.openQuake(id);
        else if (kind === 7) actions.openFlood(id);
        else if (kind === 9) actions.openStorm(id);
        else actions.openIncident(kind, id);
        $("incidents-panel").scrollIntoView({ block: "nearest" });
      });
      open.classList.add("chronicle-open");
      tools.push(" ", open);
    }
    if (e.at) {
      const [x, y] = e.at;
      const locate = link("Locate", () => actions.locate(x, y));
      locate.classList.add("chronicle-locate");
      tools.push(" ", locate);
    }
    return el("li", {}, el("span", { className: "when", text: formatSimMinute(e.minute) }), text, ...tools);
  };

  const chronicleList = $("chronicle");
  // The chronicle's filter (plan §2: "filterable"): by the incident an entry tells of and by a
  // settlement it names, over the entries loaded. The viewer's own choice, not the world's.
  const chronicleKind = $<HTMLSelectElement>("chronicle-kind");
  const chronicleSettlement = $<HTMLSelectElement>("chronicle-settlement");
  CHRONICLE_KINDS.forEach((k, i) => {
    const option = el("option", { text: k.label }) as HTMLOptionElement;
    option.value = String(i);
    chronicleKind.append(option);
  });
  let chronicleTowns = "";
  let renderedChronicle: ChronicleEntry[] | null = null;
  let renderedFilter = "";
  /** How far the chronicle was read when the panel was drawn. */
  let renderedChronicleRead = "";
  let lastChronicleState: AppState | null = null;
  const refilter = () => {
    if (lastChronicleState) {
      renderedChronicle = null;
      renderChronicle(lastChronicleState);
    }
  };
  chronicleKind.addEventListener("change", refilter);
  chronicleSettlement.addEventListener("change", refilter);
  const renderChronicle = (state: AppState) => {
    lastChronicleState = state;
    const towns = state.snapshot?.settlements ?? [];
    const townsKey = towns.map((t) => `${t.id}:${t.name}`).join("|");
    if (townsKey !== chronicleTowns) {
      chronicleTowns = townsKey;
      const keep = chronicleSettlement.value;
      const every = el("option", { text: "Every settlement" }) as HTMLOptionElement;
      every.value = "0";
      chronicleSettlement.replaceChildren(
        every,
        ...towns.map((t) => {
          const option = el("option", { text: t.name }) as HTMLOptionElement;
          option.value = String(t.id);
          return option;
        }),
      );
      // A settlement no longer listed falls back to every one.
      chronicleSettlement.value = towns.some((t) => String(t.id) === keep) ? keep : "0";
    }
    const kind = Number(chronicleKind.value) || 0;
    const settlement = Number(chronicleSettlement.value) || 0;
    const filter = `${kind}/${settlement}`;
    const read = chronicleReadOf(state);
    const readKey = JSON.stringify(read);
    if (renderedChronicle === state.chronicle && renderedFilter === filter && renderedChronicleRead === readKey) {
      return;
    }
    const refiltered = renderedFilter !== filter;
    renderedChronicle = state.chronicle;
    renderedFilter = filter;
    renderedChronicleRead = readKey;
    const shown = state.chronicle.filter((e) => chronicleKeeps(e, kind, settlement));
    const empty = $("chronicle-empty");
    empty.hidden = shown.length > 0;
    // A chronicle not read yet, or whose read failed, is not told as empty.
    empty.textContent = chronicleEmptyText(read, "No entry loaded matches.");
    empty.className = read.loaded === 0 && read.error ? "form-error" : "empty";
    const note = $("chronicle-note");
    note.textContent = chronicleNote(read);
    note.hidden = note.textContent === "";
    const atEnd =
      refiltered ||
      chronicleList.scrollTop + chronicleList.clientHeight >= chronicleList.scrollHeight - 4;
    chronicleList.replaceChildren(...shown.map(chronicleItem));
    // A chronicle reads oldest first; follow new entries unless the reader scrolled back.
    if (atEnd) chronicleList.scrollTop = chronicleList.scrollHeight;
  };

  // ---- Markets --------------------------------------------------------------------------
  const marketBody = $("market-body");
  let marketKey: unknown[] = [];
  /** Trades the panel lists, newest first. */
  const TRADES_SHOWN = 8;
  const SVG = "http://www.w3.org/2000/svg";
  const priceChart = (welcome: Welcome | null, m: MarketInfo, good: number, month: number) => {
    const points = priceSeries(m.history, good, month);
    const runs = sparkline(points, 96, 20);
    if (runs.length === 0) return null;
    const svg = document.createElementNS(SVG, "svg");
    svg.setAttribute("class", "spark");
    svg.setAttribute("viewBox", "-2 -2 100 24");
    svg.setAttribute("width", "100");
    svg.setAttribute("height", "24");
    svg.setAttribute("role", "img");
    const goods = welcome?.goods ?? [];
    const label = points
      .filter((p) => p.hoursPerUnit !== null)
      .map((p) => `${monthText(p.month)}: ${worthText(goods, good, [p])}`)
      .join("; ");
    svg.setAttribute("aria-label", `What it sold for, in hours of the sellers' work: ${label}`);
    const title = document.createElementNS(SVG, "title");
    title.textContent = label;
    svg.append(title);
    for (const run of runs) {
      if (run.includes(" ")) {
        const line = document.createElementNS(SVG, "polyline");
        line.setAttribute("points", run);
        svg.append(line);
      } else {
        const [x, y] = run.split(",");
        const dot = document.createElementNS(SVG, "circle");
        dot.setAttribute("cx", x ?? "0");
        dot.setAttribute("cy", y ?? "0");
        dot.setAttribute("r", "1.6");
        svg.append(dot);
      }
    }
    return el(
      "div",
      { className: "price" },
      svg,
      el("span", { className: "since", text: worthText(goods, good, points) }),
    );
  };
  const marketBlock = (state: AppState, m: MarketInfo, month: number): Node => {
    const welcome = state.welcome;
    const goods = welcome?.goods ?? [];
    const name = (g: number) => goods[g]?.name ?? "A good no longer known";
    const head = el(
      "p",
      { className: "market-head" },
      link(m.settlementName || "A settlement", () => actions.openSettlement(m.settlement)),
      m.money >= 0
        ? el("span", { className: "badge money", text: `money: ${name(m.money).toLowerCase()}` })
        : el("span", { className: "badge barter", text: "barter" }),
    );
    const nodes: Node[] = [head, el("p", { className: "market-summary", text: m.summary })];
    // Buyers from other settlements (wire 1.54, M5b slice AP).
    if (m.outsiders) {
      nodes.push(el("p", { className: "since market-outsiders", text: `From elsewhere: ${m.outsiders}.` }));
    }
    // Trade with each other settlement, and who is on the road to buy here today (wire 1.55).
    if (m.between.length > 0) {
      nodes.push(
        el(
          "ul",
          { className: "market-between" },
          ...m.between.map((line) => el("li", { text: `${line}.` })),
        ),
      );
    }
    if (m.onTheWay) {
      nodes.push(el("p", { className: "since market-on-the-way", text: `${m.onTheWay}.` }));
    }
    const paid = paymentsText(goods, m);
    if (paid) nodes.push(el("p", { className: "aside", text: `Paid in: ${paid}.` }));
    const lines = el("ul", { className: "market-goods" });
    for (const g of m.goods) {
      const facts: string[] = [];
      if (g.sellers > 0) {
        facts.push(`${amountText(goods[g.good], g.offered)} offered by ${sellersText(g.sellers, g.workshops)}`);
      }
      if (g.sold >= 0.05) facts.push(`${amountText(goods[g.good], g.sold)} sold lately`);
      if (g.unmet >= 0.05) {
        facts.push(`${amountText(goods[g.good], g.unmet)} wanted, none on offer`);
      }
      if (g.acceptance >= 0.005) facts.push(`${formatPercent(g.acceptance)} of what is paid`);
      const item = el(
        "li",
        {},
        el("span", { className: "good", text: name(g.good) }),
        el("span", { className: "since", text: facts.join(" · ") }),
      );
      if (g.sellers > 0) {
        item.append(el("p", { className: "terms", text: `Asking ${askingText(goods, m.offers, g.good)}` }));
      }
      if (g.lastPayment >= 0) {
        item.append(
          el("p", {
            className: "terms",
            text: `Last sold for ${priceText(goods, g.good, g.lastPayment, g.lastPrice)}`,
          }),
        );
      }
      const chart = priceChart(welcome, m, g.good, month);
      if (chart) item.append(chart);
      lines.append(item);
    }
    nodes.push(lines);
    const groups = offerGroups(goods, m.offers);
    if (groups.length > 0) {
      const list = el("ul", { className: "offers" });
      for (const o of groups) {
        const what = `: ${amountText(goods[o.good], o.units)} at ${o.terms}`;
        list.append(
          o.firm
            ? el("li", {}, link(o.householdName, () => showFirm(o.household)), what)
            : el("li", {}, `${o.householdName}${what}`),
        );
      }
      nodes.push(
        el(
          "details",
          { className: "offers-list" },
          el("summary", { text: `Every offer (${groups.length})` }),
          list,
        ),
      );
    }
    if (m.recent.length > 0) {
      const trades = el("ol", { className: "trades" });
      for (const t of m.recent.slice(0, TRADES_SHOWN)) {
        trades.append(
          el(
            "li",
            {},
            el("span", { className: "when", text: formatSimMinute(t.minute) }),
            el("span", { className: "text", text: t.text }),
            el("span", { className: `badge ${t.sale ? "money" : "barter"}`, text: t.sale ? "sale" : "barter" }),
          ),
        );
      }
      nodes.push(el("h4", { text: "Latest trades" }), trades);
    }
    nodes.push(
      el("p", {
        className: "aside",
        text: `What sold and what was wanted fade by half every ${Math.round(m.memoryDays)} days. Prices are what the sellers' terms said a unit was worth, in hours of their own work.`,
      }),
    );
    return el("div", { className: "market" }, ...nodes);
  };
  /** "2 households", "1 household and a workshop", "2 workshops". */
  const sellersText = (sellers: number, workshops: number) => {
    const households = sellers - workshops;
    const parts: string[] = [];
    if (households > 0) parts.push(`${households} household${households === 1 ? "" : "s"}`);
    if (workshops > 0) parts.push(workshops === 1 ? "a workshop" : `${workshops} workshops`);
    return parts.join(" and ");
  };
  const renderMarkets = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const clock = state.snapshot?.clock ?? null;
    const month = clock ? monthIndex(clock.year, clock.month) : 0;
    const key = [world?.worldId ?? null, state.markets, state.marketsError, month, state.welcome];
    if (key.length === marketKey.length && key.every((k, i) => k === marketKey[i])) return;
    marketKey = key;
    if (!world) {
      marketBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    if (state.markets === null) {
      marketBody.replaceChildren(
        state.marketsError
          ? el("p", { className: "form-error", text: `The markets could not be read: ${state.marketsError}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      );
      return;
    }
    if (state.markets.length === 0) {
      marketBody.replaceChildren(
        el("p", {
          className: "empty",
          text: "Nobody offers anything yet. Each household looks over what it can spare once a week.",
        }),
      );
      return;
    }
    const nodes = state.markets.map((m) => marketBlock(state, m, month));
    if (state.marketsError) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${state.marketsError}` }));
    }
    marketBody.replaceChildren(...nodes);
  };

  // ---- Workshops ------------------------------------------------------------------------
  const firmsBody = $("firms-body");
  let firmsKey: unknown[] = [];
  const firmBadge = (open: boolean) =>
    el("span", { className: `badge ${open ? "open" : "closed"}`, text: open ? "open" : "closed" });
  const firmItem = (state: AppState, f: FirmBrief): Node => {
    const goods = state.welcome?.goods ?? [];
    const facts = [`makes ${linesText(goods, f.lines)}`, `owned by ${f.ownerName}`];
    if (f.settlementName) facts.push(f.settlementName);
    facts.push(
      f.open
        ? `since ${formatSimMinute(f.foundedMinute)}`
        : `closed ${formatSimMinute(f.closedMinute)}`,
    );
    const item = el(
      "li",
      {},
      el("p", { className: "firm-head" }, link(f.name, () => actions.openFirm(f.id)), firmBadge(f.open)),
      el("p", { className: "since", text: facts.join(" · ") }),
      el("p", { className: "record", text: f.record }),
    );
    if (f.open && f.hiringH >= 0.5) {
      item.append(
        el("p", { className: "hiring", text: `Hiring: wants ${f.hiringH.toFixed(0)} h of work.` }),
      );
    }
    if (!f.open && f.closedWhy) {
      item.append(el("p", { className: "aside", text: `Given up: ${f.closedWhy}.` }));
    }
    return item;
  };
  const firmPage = (state: AppState, page: FirmPage): Node[] => {
    const back = link("All workshops", () => actions.openFirm(null));
    back.classList.add("back");
    const info = page.info;
    if (!info) {
      return [
        back,
        page.error
          ? el("p", { className: "form-error", text: `The workshop could not be read: ${page.error}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      ];
    }
    const welcome = state.welcome;
    const goods = welcome?.goods ?? [];
    const f = info.brief;
    const nodes: Node[] = [
      back,
      el("h3", { className: "firm-head" }, f.name, firmBadge(f.open)),
      el("p", { className: "record", text: f.record }),
    ];
    const facts: [string, string][] = [
      ["Makes", linesText(goods, f.lines)],
      ["Owned by", `${f.ownerName}, since ${formatSimMinute(info.ownerSinceMinute)}`],
      [
        "Set up",
        `by ${info.founderName} on ${formatSimMinute(f.foundedMinute)}${f.settlementName ? ` in ${f.settlementName}` : ""}`,
      ],
    ];
    if (!f.open) {
      facts.push(["Closed", `${formatSimMinute(f.closedMinute)}: ${f.closedWhy || "no reason recorded"}`]);
    }
    facts.push([
      "Last sale",
      info.lastSaleMinute >= 0 ? formatSimMinute(info.lastSaleMinute) : "none yet",
    ]);
    facts.push(["Holds", holdingsText(goods, info.stores)]);
    if (info.offers.length > 0) {
      const terms = offerGroups(goods, info.offers)
        .map((o) => `${amountText(goods[o.good], o.units)} at ${o.terms}`)
        .join("; ");
      facts.push(["Asking", terms]);
    }
    if (info.wage) {
      const work = welcome?.activities[info.wage.activity]?.name.toLowerCase() ?? "its work";
      facts.push([
        "Wage",
        `${info.wage.text} The work is to ${work}; an hour's pay is worth ${info.wage.hourH.toFixed(1)} h of its owners' own work.`,
      ]);
    }
    if (info.machines.length > 0) facts.push(["Machines", machinesText(goods, info.machines)]);
    if (f.open) facts.push(["At work now", atWorkText(info.atWork)]);
    const list = el("dl", { className: "facts" });
    for (const [k, v] of facts) list.append(el("dt", { text: k }), el("dd", { text: v }));
    nodes.push(list, ...factRows(state.facts[factKey({ subject: "firm", id: page.id })]));
    if (info.months.length > 0) {
      nodes.push(el("p", { className: "aside", text: lifeText(info.months) }));
      const head = el(
        "tr",
        {},
        ...["Month", "Made", "Sold", "Worked", "Paid", "Costs", "Net", "Stock"].map((h) =>
          el("th", { text: h }),
        ),
      );
      const rows = statementRows(goods, f.lines, info.months).map((r) =>
        el(
          "tr",
          {},
          ...[r.label, r.made, r.sold, r.worked, r.income, r.costs, r.margin, r.stock].map((v) =>
            el("td", { text: v }),
          ),
        ),
      );
      nodes.push(
        el("h4", { text: "Monthly statements" }),
        el(
          "div",
          { className: "table-scroll" },
          el("table", { className: "statements" }, el("thead", {}, head), el("tbody", {}, ...rows)),
        ),
        el("p", {
          className: "aside",
          text: "Worked: hours of work for it, and in brackets those hired. Paid, costs (its inputs and wages), net and stock: worth in hours of its owners' own work, what the goods would have cost them to get themselves.",
        }),
      );
    }
    if (info.entries.length > 0) {
      const books = el("ol", { className: "books" });
      for (const e of info.entries.slice(0, ENTRIES_SHOWN)) {
        books.append(
          el(
            "li",
            {},
            el("span", { className: "when", text: formatSimMinute(e.minute) }),
            el("span", { className: "text", text: e.text }),
          ),
        );
      }
      nodes.push(el("h4", { text: "Latest in its books" }), books);
    }
    return nodes;
  };
  const renderFirms = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const facts = state.firm ? state.facts[factKey({ subject: "firm", id: state.firm.id })] : undefined;
    const key = [world?.worldId ?? null, state.firms, state.firmsError, state.firm, state.welcome, facts];
    if (key.length === firmsKey.length && key.every((k, i) => k === firmsKey[i])) return;
    firmsKey = key;
    if (!world) {
      firmsBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    if (state.firm) {
      firmsBody.replaceChildren(...firmPage(state, state.firm));
      return;
    }
    if (state.firms === null) {
      firmsBody.replaceChildren(
        state.firmsError
          ? el("p", { className: "form-error", text: `The workshops could not be read: ${state.firmsError}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      );
      return;
    }
    if (state.firms.length === 0) {
      firmsBody.replaceChildren(
        el("p", {
          className: "empty",
          text: "No workshop yet. A household sets one up when it makes a tool to sell: one its neighbours want and nobody offers, or one that sold lately and nobody offers now.",
        }),
      );
      return;
    }
    const open = state.firms.filter((f) => f.open).length;
    const nodes: Node[] = [
      el("p", {
        className: "aside",
        text: `${open} open, ${state.firms.length - open} closed.`,
      }),
      el("ul", { className: "firms" }, ...state.firms.map((f) => firmItem(state, f))),
    ];
    if (state.firmsError) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${state.firmsError}` }));
    }
    firmsBody.replaceChildren(...nodes);
  };

  // ---- Wealth ------------------------------------------------------------------------------
  const wealthBody = $("wealth-body");
  let wealthKey: unknown[] = [];
  const giniChart = (s: SettlementWealth): Node | null => {
    const lines = giniLines(s.history, LINE_W, LINE_H);
    if (!lines.goods) return null;
    const svg = lineChart(
      "gini-chart",
      `Ginis at the end of each year from year ${s.history[0]?.year} to year ${s.history.at(-1)?.year}`,
      Object.entries(lines).map(([key, points]) => [`gini-${key}`, points]),
    );
    return el(
      "figure",
      { className: "gini-figure" },
      svg,
      el(
        "figcaption",
        {},
        el("span", { className: "key gini-goods", text: "goods" }),
        el("span", { className: "key gini-worked", text: "land worked" }),
        el("span", { className: "key gini-floor", text: "floor area" }),
        el("span", { className: "aside", text: " · Gini at each year's end, 0 to 1" }),
      ),
    );
  };
  const wealthBlock = (s: SettlementWealth): Node => {
    const block = el("div", { className: "wealth-settlement" });
    block.append(el("h3", { text: s.name || "A settlement" }));
    if (!s.now) {
      block.append(el("p", { className: "empty", text: "Nobody lives here now." }));
    } else {
      const now = s.now;
      block.append(
        el("p", {
          className: "since",
          text: `${now.people} people in ${now.households} household${now.households === 1 ? "" : "s"}, as things stand.`,
        }),
      );
      const head = el("tr", {}, ...["Measure", "Level", "Gini"].map((h) => el("th", { text: h })));
      const rows = measureRows(now, s.households).map((r) =>
        el("tr", {}, ...[r.measure, r.level, r.gini].map((v) => el("td", { text: v }))),
      );
      block.append(
        el("table", { className: "measures" }, el("thead", {}, head), el("tbody", {}, ...rows)),
        el("p", { className: "record", text: spreadText(now) }),
      );
    }
    const chart = giniChart(s);
    if (chart) block.append(chart);
    if (s.history.length > 0) {
      const head = el(
        "tr",
        {},
        ...["Year", "Goods", "Worked", "Floor", "Top tenth", "Hold none"].map((h) =>
          el("th", { text: h }),
        ),
      );
      const rows = yearRows(s.history).map((r) =>
        el(
          "tr",
          {},
          ...[String(r.year), r.goods, r.worked, r.floor, r.topTenth, r.holdingNone].map((v) =>
            el("td", { text: v }),
          ),
        ),
      );
      block.append(
        el("h4", { text: "At each year's end" }),
        el(
          "div",
          { className: "table-scroll" },
          el("table", { className: "statements" }, el("thead", {}, head), el("tbody", {}, ...rows)),
        ),
      );
    } else {
      block.append(
        el("p", {
          className: "aside",
          text: "The measures are recorded at each year's end; none has ended here yet.",
        }),
      );
    }
    if (s.households.length > 0) {
      const head = el(
        "tr",
        {},
        ...["Household", "People", "Holds", "Works", "Goods a head", "Floor"].map((h) =>
          el("th", { text: h }),
        ),
      );
      const rows = householdRows(s.households).map((r) =>
        el(
          "tr",
          {},
          ...[r.name, r.people, r.holds, r.works, r.goods, r.floor].map((v) =>
            el("td", { text: v }),
          ),
        ),
      );
      block.append(
        el("h4", { text: "Households" }),
        el(
          "div",
          { className: "table-scroll" },
          el(
            "table",
            { className: "statements households" },
            el("thead", {}, head),
            el("tbody", {}, ...rows),
          ),
        ),
      );
      // Loans its households owe (wire 1.82, M7d slice CA).
      if (s.loans.length > 0) {
        block.append(
          el("h4", { text: "Loans" }),
          el("ul", { className: "loans" }, ...s.loans.map((v) => el("li", { text: v }))),
        );
      }
      // Its coin (wire 1.83, M7d slice CE).
      if (s.coin.length > 0) {
        block.append(
          el("h4", { text: "Coin" }),
          el("ul", { className: "coin" }, ...s.coin.map((v) => el("li", { text: v }))),
        );
      }
      if (s.households.length > HOUSEHOLDS_SHOWN) {
        block.append(
          el("p", {
            className: "aside",
            text: `The ${HOUSEHOLDS_SHOWN} with the most goods a head of ${s.households.length}.`,
          }),
        );
      }
    }
    return block;
  };
  const renderWealth = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const key = [world?.worldId ?? null, state.wealth, state.wealthError];
    if (key.length === wealthKey.length && key.every((k, i) => k === wealthKey[i])) return;
    wealthKey = key;
    if (!world) {
      wealthBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    if (state.wealth === null) {
      wealthBody.replaceChildren(
        state.wealthError
          ? el("p", {
              className: "form-error",
              text: `The wealth measures could not be read: ${state.wealthError}`,
            })
          : el("p", { className: "empty", text: "Asking the host…" }),
      );
      return;
    }
    if (state.wealth.settlements.length === 0) {
      wealthBody.replaceChildren(
        el("p", { className: "empty", text: "Nobody has settled yet." }),
      );
      return;
    }
    const nodes: Node[] = [
      el("p", {
        className: "aside",
        text: `Under ${state.wealth.regimeName.toLowerCase()}. Goods are valued in hours of work at each settlement's prices, the median of what they cost its households to get themselves; Ginis of goods and land count each person at their household's share a head, and floor area is compared house by house.`,
      }),
      ...state.wealth.settlements.map((s) => wealthBlock(s)),
    ];
    if (state.wealthError) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${state.wealthError}` }));
    }
    wealthBody.replaceChildren(...nodes);
  };

  // ---- Weather -----------------------------------------------------------------------------
  const weatherBody = $("weather-body");
  let weatherKey: unknown[] = [];
  const renderWeather = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const key = [world?.worldId ?? null, state.weather, state.weatherError];
    if (key.length === weatherKey.length && key.every((k, i) => k === weatherKey[i])) return;
    weatherKey = key;
    if (!world) {
      weatherBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    if (state.weather === null) {
      weatherBody.replaceChildren(
        state.weatherError
          ? el("p", {
              className: "form-error",
              text: `The weather could not be read: ${state.weatherError}`,
            })
          : el("p", { className: "empty", text: "Asking the host…" }),
      );
      return;
    }
    const w = state.weather;
    const nodes: Node[] = [];
    if (w.today) {
      nodes.push(el("p", { className: "weather-today", text: `Today: ${w.today.words}.` }));
      // Today's fire danger (wire 1.67): how dry thatch is against an average day, and whether
      // the kernel says it is too damp to catch (wire 1.122).
      const fuel = fuelText(w.today.fuelMoisture, w.today.fuelUsual, w.today.fuelTooDamp, w.today.fuelExtinction);
      if (fuel) nodes.push(el("p", { className: "weather-fuel", text: `${fuel}.` }));
    }
    if (w.drought) {
      nodes.push(el("p", { className: "weather-drought", text: `${w.drought}.` }));
    }
    if (w.climate) {
      nodes.push(el("p", { className: "weather-climate", text: `${w.climate}.` }));
    }
    nodes.push(
      el("p", {
        className: "aside",
        text: `On the valley floor (${Math.round(w.heightM)} m), month by month and year by year, each against what it usually brings (in brackets): about ${Math.round(w.annualMm)} mm of rain and snow a year. Soil is the water in the ground under the wild cover, as a share of what it holds.`,
      }),
    );
    const monthHead = el(
      "tr",
      {},
      ...["Month", "Rain mm", "", "Mean °C", "Frost", "Snow", "Soil"].map((h) => el("th", { text: h })),
    );
    const monthList = monthRows(w);
    const months = monthList.map((r) =>
      el(
        "tr",
        { className: [r.partial ? "partial" : "", r.held ? "held" : ""].filter(Boolean).join(" ") },
        ...[r.held ? `${r.month} (held)` : r.month, r.rain, r.rainWord, r.temp, String(r.frost), String(r.snow), r.soil].map(
          (v) => el("td", { text: v }),
        ),
      ),
    );
    nodes.push(
      el(
        "div",
        { className: "table-scroll" },
        el("table", { className: "weather-months" }, el("thead", {}, monthHead), el("tbody", {}, ...months)),
      ),
    );
    if (monthList.some((r) => r.held)) {
      nodes.push(
        el("p", { className: "note", text: "(held): the observer's drought held that month's weather on some of its days." }),
      );
    }
    const yearHead = el(
      "tr",
      {},
      ...["Year", "Rain mm", "", "Mean °C", "Wet", "Frost", "Snow"].map((h) => el("th", { text: h })),
    );
    const years = weatherYearRows(w).map((r) =>
      el(
        "tr",
        { className: r.partial ? "partial" : "" },
        ...[r.year, r.rain, r.rainWord, r.temp, String(r.wet), String(r.frost), String(r.snow)].map(
          (v) => el("td", { text: v }),
        ),
      ),
    );
    nodes.push(
      el(
        "div",
        { className: "table-scroll" },
        el("table", { className: "weather-years" }, el("thead", {}, yearHead), el("tbody", {}, ...years)),
      ),
    );
    if (state.weatherError) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${state.weatherError}` }));
    }
    weatherBody.replaceChildren(...nodes);
  };

  // ---- Standing ----------------------------------------------------------------------------
  const standingBody = $("standing-body");
  let standingRenderKey: unknown[] = [];
  const renderStanding = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const key = [world?.worldId ?? null, state.standing, state.standingError];
    if (key.length === standingRenderKey.length && key.every((k, i) => k === standingRenderKey[i]))
      return;
    standingRenderKey = key;
    if (!world) {
      standingBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    const st = state.standing;
    if (st === null) {
      standingBody.replaceChildren(
        state.standingError
          ? el("p", {
              className: "form-error",
              text: `Standing could not be read: ${state.standingError}`,
            })
          : el("p", { className: "empty", text: "Asking the host…" }),
      );
      return;
    }
    const nodes: Node[] = [
      el("p", {
        className: "aside",
        text: "What a settlement's adults think of one another, summed from what each saw the others do: gifts, wages, rent, trades, teaching. Notables, the few counted most often among those esteemed most, consider the settlement's affairs weekly; being one grants nothing. Worked out on the first of each month.",
      }),
    ];
    if (st.minute === 0) {
      nodes.push(el("p", { className: "empty", text: "Not worked out yet: it is, on the first of the month." }));
    }
    for (const s of st.settlements) {
      const block = el("div", { className: "standing-settlement" });
      const notables = s.rows.filter((r) => r.notable);
      block.append(
        el("h3", { text: s.name || "A settlement" }),
        el("p", {
          className: "since",
          text: `${s.adults} adults; notables: ${notables.length === 0 ? "none" : notables.map((r) => r.name).join(", ")}.`,
        }),
        el(
          "ol",
          { className: "standing-rows" },
          ...s.rows.map((r) =>
            el(
              "li",
              { className: r.notable ? "notable" : "" },
              link(r.name, () => actions.focusPerson(r.person)),
              el("span", { className: "aside", text: ` ${standingText(r, st.domains)}` }),
            ),
          ),
        ),
      );
      nodes.push(block);
    }
    nodes.push(
      el("p", {
        className: "note",
        text: `${st.ties} ties kept across the world; ${st.letGo} let go for want of room.`,
      }),
    );
    if (state.standingError) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${state.standingError}` }));
    }
    standingBody.replaceChildren(...nodes);
  };

  // ---- Government --------------------------------------------------------------------------
  const governmentBody = $("government-body");
  let governmentRenderKey: unknown[] = [];
  /** The laws opened to their histories, by id, kept across redraws. */
  const lawsOpen = new Set<number>();
  const renderGovernment = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const key = [world?.worldId ?? null, state.government, state.governmentError];
    if (
      key.length === governmentRenderKey.length &&
      key.every((k, i) => k === governmentRenderKey[i])
    )
      return;
    governmentRenderKey = key;
    if (!world) {
      governmentBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    const g = state.government;
    if (g === null) {
      governmentBody.replaceChildren(
        state.governmentError
          ? el("p", {
              className: "form-error",
              text: `The government could not be read: ${state.governmentError}`,
            })
          : el("p", { className: "empty", text: "Asking the host…" }),
      );
      return;
    }
    const nodes: Node[] = [
      el("p", {
        className: "aside",
        text: "Each settlement decides by the custom every world starts from. A law exists only if someone proposed it and a gathering passed it; each is kept with its whole history: who proposed it and why, who came and where each stood, what was paid, kept back and given.",
      }),
    ];
    if (g.polities.length === 0) {
      nodes.push(el("p", { className: "empty", text: "No settlement has a polity yet: each is founded at the first midnight." }));
    }
    // Sieges (wire 1.76, ADR-0023 §7): each side's food at current use, never a measure of
    // progress.
    if (g.sieges.length > 0) {
      nodes.push(
        el(
          "div",
          { className: "sieges" },
          el("h3", { text: "Sieges" }),
          el("p", {
            className: "aside",
            text: "Each side's food at what its people eat now, worked out afterwards; nothing in the world reads it, and nothing here counts toward an end.",
          }),
          ...g.sieges.map((x) =>
            el(
              "div",
              { className: `siege ${x.stage}` },
              el("strong", { text: x.words }),
              el("p", { className: "inside", text: `Inside: ${x.inside}.` }),
              el("p", { className: "comes-in", text: `By the line: ${x.comesIn}.` }),
              el("p", { className: "band-food", text: `The band: ${x.bandFood}.` }),
            ),
          ),
        ),
      );
    }
    for (const p of g.polities) {
      const block = el("div", { className: p.ended ? "polity ended" : "polity" });
      block.append(el("h3", { text: p.name || "A settlement" }));
      // How its deciding closed, and the settlements it holds (wire 1.76, ADR-0023 §9).
      if (p.ended) {
        block.append(el("p", { className: "ended-note", text: `Decides no more: ${p.ended}.` }));
      }
      if (p.settlements.length > 1) {
        block.append(
          el("ul", { className: "settlements" }, ...p.settlements.map((v) => el("li", { text: v }))),
        );
      }
      block.append(
        el("p", { className: "custom", text: p.custom }),
        el("p", {
          className: "since",
          text: `${membersText(p)}; the common store holds ${p.store}.`,
        }),
      );
      // Who organizations by stake have come to hold (wire 1.81, M7c slice BZ).
      if (p.capture.length > 0) {
        block.append(
          el(
            "details",
            { className: "capture" },
            el("summary", { text: "Who holds sway" }),
            el("ul", {}, ...p.capture.map((v) => el("li", { text: v }))),
          ),
        );
      }
      // The buildings its laws raise together (wire 1.92, M8d slice DC).
      if (p.projects.length > 0) {
        const projects = el(
          "details",
          { className: "projects" },
          el("summary", { text: "Buildings raised together" }),
          el("ul", {}, ...p.projects.map((v) => el("li", { text: v }))),
        );
        projects.open = true;
        block.append(projects);
      }
      // Its custom's versions, once it has been amended (wire 1.35, ADR-0017 §1).
      if (p.customHistory.length > 1) {
        block.append(
          el(
            "details",
            { className: "custom-history" },
            el("summary", { text: `The custom has changed ${p.customHistory.length - 1} time${p.customHistory.length === 2 ? "" : "s"}` }),
            el("ol", {}, ...p.customHistory.map((v) => el("li", { text: v }))),
          ),
        );
      }
      if (p.offices.length > 0) {
        block.append(
          el("ul", { className: "offices" }, ...p.offices.map((o) => el("li", { text: o }))),
        );
      }
      // Its council's elections (wire 1.77, ADR-0024 §3): the election page.
      if (p.elections.length > 0) {
        block.append(
          el(
            "details",
            { className: "elections" },
            el("summary", {
              text: `Elections (${p.elections.length}${p.elections.length >= 6 ? ", the latest" : ""})`,
            }),
            ...p.elections.map((e) => electionBlock(e)),
          ),
        );
      }
      // Its factions (wire 1.40, ADR-0017 §2).
      if (p.factions.length > 0) {
        block.append(
          el("ul", { className: "factions" }, ...p.factions.map((v) => el("li", { text: v }))),
        );
      }
      // Its petitions (wire 1.41, ADR-0017 §3), refusals of a levy (1.42), revolts (1.43) and
      // coups (1.45).
      if (p.petitions.length > 0) {
        block.append(
          el("ul", { className: "petitions" }, ...p.petitions.map((v) => el("li", { text: v }))),
        );
      }
      if (p.refusals.length > 0) {
        block.append(
          el("ul", { className: "refusals" }, ...p.refusals.map((v) => el("li", { text: v }))),
        );
      }
      if (p.revolts.length > 0) {
        block.append(
          el("ul", { className: "revolts" }, ...p.revolts.map((v) => el("li", { text: v }))),
        );
      }
      if (p.coups.length > 0) {
        block.append(el("ul", { className: "coups" }, ...p.coups.map((v) => el("li", { text: v }))));
      }
      // How it stands toward the other polities, from its own side (wire 1.57, ADR-0020 §1).
      if (p.relations.length > 0) {
        block.append(
          el(
            "details",
            { className: "relations" },
            el("summary", {
              text: `Toward its neighbours: ${p.relations.map((r) => `${r.name} ${r.label}`).join(", ")}`,
            }),
            el("p", {
              className: "aside",
              text: "Worked out afterwards from what its own people hold; nothing in the world reads it.",
            }),
            ...p.relations.map((r) =>
              el(
                "div",
                { className: "relation" },
                el("strong", { text: `${r.name}: ${r.label}` }),
                el("ul", {}, ...r.why.map((w) => el("li", { text: w }))),
                // Its agreements with them, both law histories side by side (wire 1.58).
                ...r.agreements.map((a) =>
                  el(
                    "div",
                    { className: "agreement" },
                    el("p", { text: `Agreement: ${a.terms}; ${a.state}.` }),
                    el(
                      "div",
                      { className: "agreement-sides" },
                      el("p", { className: "ours", text: `Here: ${a.ours}.` }),
                      el("p", { className: "theirs", text: `At ${r.name}: ${a.theirs}.` }),
                    ),
                    // What it owed, set aside and handed over (wire 1.59).
                    ...(a.payments.length > 0
                      ? [
                          el(
                            "ul",
                            { className: "payments" },
                            ...a.payments.map((w) => el("li", { text: `Payment: ${w}.` })),
                          ),
                        ]
                      : []),
                  ),
                ),
              ),
            ),
          ),
        );
      }
      const label = labelText(p);
      if (label !== "") {
        block.append(
          el(
            "details",
            { className: "label" },
            el("summary", { text: `Would be called: ${label}` }),
            el("p", {
              className: "aside",
              text: "Worked out afterwards from its history over the last two years; nothing in the world reads it.",
            }),
            el("ul", {}, ...p.labelWhy.map((w) => el("li", { text: w }))),
          ),
        );
      }
      if (p.gatheringLaw !== 0 || p.gatheringCases.length > 0) {
        const hears =
          p.gatheringCases.length > 0 ? ` It is to hear ${p.gatheringCases.join("; ")}.` : "";
        block.append(
          el("p", {
            className: "gathering",
            text: `A gathering is called for ${lawDayText(p.gatheringMinute)}${p.gatheringPresent > 0 ? `; ${p.gatheringPresent} have come so far` : ""}.${hears}`,
          }),
        );
      }
      if (p.laws.length === 0) {
        block.append(el("p", { className: "empty", text: "Nothing has been proposed here." }));
      }
      for (const l of p.laws) {
        const facts = el("dl", { className: "law-history" });
        facts.append(
          el("dt", { text: "Proposed" }),
          el(
            "dd",
            {},
            link(l.sponsorName, () => actions.focusPerson(l.sponsor)),
            ` on ${lawDayText(l.proposedMinute)}, because ${l.issue}`,
          ),
        );
        if (l.decision) {
          facts.append(
            el("dt", { text: "Decided" }),
            el("dd", { text: `${lawDayText(l.decidedMinute)}: ${l.decision}` }),
          );
        }
        if (l.status === "in force" || l.status === "lapsed") {
          facts.append(el("dt", { text: "Known by" }), el("dd", { text: knownByText(l) }));
          const levy = levyText(l);
          if (levy) facts.append(el("dt", { text: "Levy" }), el("dd", { text: levy }));
          const relief = reliefText(l);
          if (relief) facts.append(el("dt", { text: "Relief" }), el("dd", { text: relief }));
          const broken = brokenText(l);
          if (broken) facts.append(el("dt", { text: "Kept" }), el("dd", { text: broken }));
        }
        // How its keeper, collector or sponsor acted (wire 1.80, M7c slice BY).
        if (l.conduct) {
          facts.append(el("dt", { text: "Conduct" }), el("dd", { text: l.conduct }));
        }
        const details = el(
          "details",
          { className: `law ${l.status.replace(" ", "-")}` },
          el(
            "summary",
            {},
            el("span", { className: "law-what", text: l.what }),
            el("span", { className: "status", text: ` (${statusText(l)})` }),
          ),
          facts,
        );
        if (l.stances.length > 0) {
          details.append(
            el(
              "ol",
              { className: "stances" },
              ...l.stances.map((st) =>
                el(
                  "li",
                  { className: `stance-${st.stance}` },
                  link(st.name, () => actions.focusPerson(st.person)),
                  el("span", { className: "aside", text: ` ${stanceText(st)}` }),
                ),
              ),
            ),
          );
        }
        details.open = lawsOpen.has(l.id);
        details.addEventListener("toggle", () => {
          if (details.open) lawsOpen.add(l.id);
          else lawsOpen.delete(l.id);
        });
        block.append(details);
      }
      nodes.push(block);
    }
    if (state.governmentError) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${state.governmentError}` }));
    }
    governmentBody.replaceChildren(...nodes);
  };

  // ---- Incidents (wire 1.64, M6a slice BB, ADR-0015 §8; the takings' totals from wire 1.30) --
  const incidentsBody = $("incidents-body");
  let incidentsRenderKey: unknown[] = [];
  const SVG_NS = "http://www.w3.org/2000/svg";
  const capitalise = (t: string): string => t.charAt(0).toUpperCase() + t.slice(1);
  /** One incident as a list item: its three layers, each labelled, and a way to its page. */
  /** Whom an incident's words begin with, as a link: a person to focus, or a building that burned
   * or was shaken, to find on the map. */
  const whoLink = (r: IncidentRow): HTMLElement =>
    r.kind === 4 || r.kind === 6 || r.kind === 8 || r.kind === 11
      ? link(r.whoName, () => actions.locate(r.at[0], r.at[1]))
      : link(r.whoName, () => actions.focusPerson(r.who));
  const incidentItem = (r: IncidentRow): HTMLElement => {
    const mark = r.observer > 0 ? " (the observer's)" : "";
    const open = link("Open", () => actions.openIncident(r.kind, r.id));
    open.classList.add("incident-open");
    return el(
      "li",
      { className: `incident ${kindClass(r.kind)}` },
      el(
        "div",
        { className: "happened" },
        el("span", { className: "layer", text: "What happened: " }),
        whoLink(r),
        ` ${r.happened}.${mark} `,
        open,
      ),
      el(
        "div",
        { className: "believed" },
        el("span", { className: "layer", text: "What people know: " }),
        `${r.known}.`,
      ),
      el(
        "div",
        { className: "case" },
        el("span", { className: "layer", text: "What the polity knows and did: " }),
        `${r.polity}.`,
      ),
    );
  };
  /** Lines under a heading, kept as one layer. */
  const layerBlock = (cls: string, heading: string, lines: string[]): HTMLElement =>
    el(
      "div",
      { className: `layer-block ${cls}` },
      el("h4", { text: heading }),
      lines.length === 0
        ? el("p", { className: "empty", text: "Nothing." })
        : el("ul", {}, ...lines.map((l) => el("li", { text: `${l}.` }))),
    );
  /** An outbreak's cases by day: those who fell ill (filled) beside those who took it (outlined). */
  const curve = (o: OutbreakInfo): Element => {
    const bars = curveBars(o);
    const w = Math.max(1, bars.length) * 6;
    const svg = document.createElementNS(SVG_NS, "svg");
    svg.setAttribute("viewBox", `0 0 ${w} 40`);
    svg.setAttribute("class", "outbreak-curve");
    svg.setAttribute("role", "img");
    const ill = o.onset.reduce((a, b) => a + b, 0);
    const took = o.took.reduce((a, b) => a + b, 0);
    svg.setAttribute(
      "aria-label",
      `Cases by day over ${bars.length} days: ${took} took it, ${ill} fell ill`,
    );
    bars.forEach((b, d) => {
      const outline = document.createElementNS(SVG_NS, "rect");
      outline.setAttribute("x", String(d * 6 + 0.5));
      outline.setAttribute("y", String(40 - b.took * 38));
      outline.setAttribute("width", "5");
      outline.setAttribute("height", String(b.took * 38));
      outline.setAttribute("class", "took");
      svg.append(outline);
      const filled = document.createElementNS(SVG_NS, "rect");
      filled.setAttribute("x", String(d * 6 + 1.5));
      filled.setAttribute("y", String(40 - b.onset * 38));
      filled.setAttribute("width", "3");
      filled.setAttribute("height", String(b.onset * 38));
      filled.setAttribute("class", "onset");
      svg.append(filled);
    });
    return svg;
  };
  const incidentPageNodes = (page: NonNullable<AppState["incidentPage"]>): Node[] => {
    const back = link("Back to the incidents", () => actions.closeIncidentPage());
    back.classList.add("incident-back");
    if (!page.info) {
      return [
        back,
        page.error
          ? el("p", { className: "form-error", text: `The incident could not be read: ${page.error}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      ];
    }
    const i = page.info;
    const nodes: Node[] = [
      back,
      el("h3", { className: "incident-title" }, whoLink(i.row), ` ${i.row.happened}.`),
      el(
        "ol",
        { className: "incident-steps" },
        ...i.steps.map((st) =>
          el("li", { className: `step step-${st.state.replace(" ", "-")}`, text: stepText(st) }),
        ),
      ),
    ];
    if (i.links.length > 0) {
      nodes.push(
        el(
          "ul",
          { className: "incident-links" },
          ...i.links.map((l) =>
            el(
              "li",
              {},
              l.target === "outbreak"
                ? link(capitalise(l.words), () => actions.openOutbreak(l.id))
                : l.target === "fire"
                  ? link(capitalise(l.words), () => actions.openIncident(4, l.id))
                  : l.target === "conflagration"
                    ? link(capitalise(l.words), () => actions.openConflagration(l.id))
                    : l.target === "quake"
                      ? link(capitalise(l.words), () => actions.openQuake(l.id))
                      : l.target === "flood"
                        ? link(capitalise(l.words), () => actions.openFlood(l.id))
                        : l.target === "storm"
                          ? link(capitalise(l.words), () => actions.openStorm(l.id))
                          : capitalise(l.words),
            ),
          ),
        ),
      );
    }
    nodes.push(
      el(
        "div",
        { className: "incident-layers" },
        layerBlock("layer-truth", "What happened (the kernel's truth, which nobody in the world reads)", i.truth),
        layerBlock("layer-known", "What people know", i.knowledge),
        layerBlock("layer-polity", "What the polity knows and did", i.polity),
      ),
    );
    if (page.error) nodes.push(el("p", { className: "note", text: `Not up to date: ${page.error}` }));
    return nodes;
  };
  const outbreakPageNodes = (page: NonNullable<AppState["outbreakPage"]>): Node[] => {
    const back = link("Back to the incidents", () => actions.closeIncidentPage());
    back.classList.add("incident-back");
    if (!page.info) {
      return [
        back,
        page.error
          ? el("p", { className: "form-error", text: `The outbreak could not be read: ${page.error}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      ];
    }
    const o = page.info;
    const nodes: Node[] = [
      back,
      el("h3", { className: "outbreak-title", text: `${o.row.words}.` }),
      el("p", { className: "outbreak-cause", text: `${o.cause}.` }),
      curve(o),
      el("p", { className: "aside", text: "Cases by day: outlined, those who took it; filled, those who fell ill." }),
      el("p", { className: "outbreak-routes", text: `How its cases took it: ${o.routes.join("; ")}.` }),
    ];
    if (o.sources.length > 0) {
      nodes.push(el("h4", { text: "The water its cases drank, and the water people suspect" }));
      for (const src of o.sources) {
        nodes.push(
          el(
            "div",
            { className: "outbreak-source" },
            el("p", { className: "source-name", text: `${src.name}: ${src.cases === 1 ? "1 case" : `${src.cases} cases`} took it there` }),
            el(
              "div",
              { className: "incident-layers" },
              layerBlock("layer-truth", "What the kernel recorded", src.truth),
              layerBlock("layer-known", "What people hold", src.knowledge),
              layerBlock("layer-polity", "What the polity did", src.polity),
            ),
          ),
        );
      }
    }
    nodes.push(
      el("h4", {
        text:
          o.members.length < o.membersTotal
            ? `Its cases, the newest ${o.members.length} of ${o.membersTotal}`
            : `Its cases (${o.membersTotal})`,
      }),
      el("ol", { className: "incidents" }, ...o.members.map(incidentItem)),
    );
    if (page.error) nodes.push(el("p", { className: "note", text: `Not up to date: ${page.error}` }));
    return nodes;
  };
  const conflagrationPageNodes = (page: NonNullable<AppState["conflagrationPage"]>): Node[] => {
    const back = link("Back to the incidents", () => actions.closeIncidentPage());
    back.classList.add("incident-back");
    if (!page.info) {
      return [
        back,
        page.error
          ? el("p", { className: "form-error", text: `The fire could not be read: ${page.error}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      ];
    }
    const c = page.info;
    const nodes: Node[] = [
      back,
      el("h3", { className: "conflagration-title", text: `${c.row.words}.` }),
      el("p", { className: "conflagration-cause", text: `${c.cause}.` }),
    ];
    if (c.weather) nodes.push(el("p", { className: "conflagration-weather", text: `${c.weather}.` }));
    nodes.push(
      el("h4", { text: `Its fires, in the order they caught (${c.fires.length})` }),
      el("ol", { className: "incidents conflagration-fires" }, ...c.fires.map(incidentItem)),
      layerBlock("layer-truth", "What its heat reached that held (the kernel's truth)", c.held),
    );
    if (page.error) nodes.push(el("p", { className: "note", text: `Not up to date: ${page.error}` }));
    return nodes;
  };
  const quakePageNodes = (page: NonNullable<AppState["quakePage"]>): Node[] => {
    const back = link("Back to the incidents", () => actions.closeIncidentPage());
    back.classList.add("incident-back");
    if (!page.info) {
      return [
        back,
        page.error
          ? el("p", { className: "form-error", text: `The shaking could not be read: ${page.error}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      ];
    }
    const q = page.info;
    const nodes: Node[] = [
      back,
      el("h3", { className: "quake-title", text: `${q.row.words}.` }),
      el("p", { className: "quake-cause", text: `${q.cause}.` }),
      layerBlock("layer-truth", "What it did (the kernel's truth)", q.summary),
      el("h4", { text: `Buildings that fell or cracked (${q.incidents.length})` }),
      q.incidents.length === 0
        ? el("p", { className: "empty", text: "Every building it reached stood." })
        : el("ol", { className: "incidents quake-buildings" }, ...q.incidents.map(incidentItem)),
    ];
    if (page.error) nodes.push(el("p", { className: "note", text: `Not up to date: ${page.error}` }));
    return nodes;
  };
  /** A flood's page or a storm's (wire 1.69): its words, cause and weather, what it did, and
   * its high waters or the coverings it tore. */
  const episodePageNodes = (
    page: NonNullable<AppState["floodPage"]> | NonNullable<AppState["stormPage"]>,
    cls: "flood" | "storm",
  ): Node[] => {
    const back = link("Back to the incidents", () => actions.closeIncidentPage());
    back.classList.add("incident-back");
    const what = cls === "flood" ? "flood" : "storm";
    if (!page.info) {
      return [
        back,
        page.error
          ? el("p", { className: "form-error", text: `The ${what} could not be read: ${page.error}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      ];
    }
    const e = page.info;
    const nodes: Node[] = [
      back,
      el("h3", { className: `${cls}-title`, text: `${e.row.words}.` }),
      el("p", { className: `${cls}-cause`, text: `${e.cause}.` }),
    ];
    if (e.weather) nodes.push(el("p", { className: `${cls}-weather`, text: `${capitalise(e.weather)}.` }));
    const depth = "peakDepthM" in e.row ? floodDepthLine(e.row) : null;
    if (depth) nodes.push(el("p", { className: "flood-depth", text: `${depth}.` }));
    nodes.push(
      layerBlock("layer-truth", "What it did (the kernel's truth)", e.summary),
      el("h4", {
        text: cls === "flood" ? `Its high waters (${e.incidents.length})` : `Coverings it tore (${e.incidents.length})`,
      }),
      e.incidents.length === 0
        ? el("p", { className: "empty", text: cls === "flood" ? "None recorded." : "Every covering held." })
        : el("ol", { className: `incidents ${cls}-incidents` }, ...e.incidents.map(incidentItem)),
    );
    if (page.error) nodes.push(el("p", { className: "note", text: `Not up to date: ${page.error}` }));
    return nodes;
  };
  /** A list of floods or storms with a way to each one's page. */
  const episodeList = (
    heading: string,
    cls: "flood" | "storm",
    rows: { id: number; words: string; observer: number }[],
    open: (id: number) => void,
  ): Node[] => [
    el("h4", { text: heading }),
    el(
      "ul",
      { className: `${cls}s` },
      ...rows.map((x) => {
        const go = link("Open", () => open(x.id));
        go.classList.add(`${cls}-open`);
        return el("li", { className: cls }, `${x.words}${x.observer > 0 ? " (the observer's)" : ""}. `, go);
      }),
    ),
  ];
  const renderIncidents = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const key = [
      world?.worldId ?? null,
      state.incidents,
      state.incidentsError,
      state.incidentKind,
      state.order,
      state.incidentPage,
      state.outbreakPage,
      state.conflagrationPage,
      state.quakePage,
      state.floodPage,
      state.stormPage,
    ];
    if (key.length === incidentsRenderKey.length && key.every((k, i) => k === incidentsRenderKey[i])) return;
    incidentsRenderKey = key;
    if (!world) {
      incidentsBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    if (state.outbreakPage) {
      incidentsBody.replaceChildren(...outbreakPageNodes(state.outbreakPage));
      return;
    }
    if (state.conflagrationPage) {
      incidentsBody.replaceChildren(...conflagrationPageNodes(state.conflagrationPage));
      return;
    }
    if (state.quakePage) {
      incidentsBody.replaceChildren(...quakePageNodes(state.quakePage));
      return;
    }
    if (state.floodPage) {
      incidentsBody.replaceChildren(...episodePageNodes(state.floodPage, "flood"));
      return;
    }
    if (state.stormPage) {
      incidentsBody.replaceChildren(...episodePageNodes(state.stormPage, "storm"));
      return;
    }
    if (state.incidentPage) {
      incidentsBody.replaceChildren(...incidentPageNodes(state.incidentPage));
      return;
    }
    const kind = el("select", { className: "incident-kind" }) as HTMLSelectElement;
    kind.setAttribute("aria-label", "Kind of incident");
    for (const k of INCIDENT_KINDS) {
      const option = el("option", { text: k.label }) as HTMLOptionElement;
      option.value = String(k.code);
      kind.append(option);
    }
    kind.value = String(state.incidentKind);
    kind.addEventListener("change", () => actions.setIncidentKind(Number(kind.value)));
    const nodes: Node[] = [
      el(
        "p",
        { className: "aside" },
        "Each incident is shown in three layers, kept apart: what happened, which nobody in the world reads; what people know of it; and what their polity knows and did. A layer with nothing in it says so. ",
        kind,
      ),
    ];
    const inc = state.incidents;
    if (inc === null) {
      nodes.push(
        state.incidentsError
          ? el("p", { className: "form-error", text: `The incidents could not be read: ${state.incidentsError}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      );
      incidentsBody.replaceChildren(...nodes);
      return;
    }
    const totals = inc.totals.filter((t) => state.incidentKind === 0 || t.kind === state.incidentKind);
    nodes.push(el("ul", { className: "incident-totals" }, ...totals.map((t) => el("li", { text: `${totalsLine(t)}.` }))));
    const o = state.order;
    if (o && (state.incidentKind === 0 || state.incidentKind === 1)) {
      nodes.push(el("p", { className: "order-totals", text: totalsText(o) }));
      // Watchers come to take what a refused finding owed (wire 1.46).
      // The latest cases and challenges (wire 1.79, M7b slice BU).
      if (o.caseLines.length > 0) {
        nodes.push(
          el(
            "details",
            { className: "case-lines" },
            el("summary", { text: `Cases (${o.caseLines.length}, the latest)` }),
            el("ul", {}, ...o.caseLines.map((v) => el("li", { text: v }))),
          ),
        );
      }
      if (o.encounters.length > 0) {
        nodes.push(el("ul", { className: "encounters" }, ...o.encounters.map((v) => el("li", { text: v }))));
      }
    }
    if ((state.incidentKind === 0 || state.incidentKind === 4) && inc.conflagrations.length > 0) {
      nodes.push(
        el("h4", { text: "Fires that spread" }),
        el(
          "ul",
          { className: "conflagrations" },
          ...inc.conflagrations.map((c) => {
            const open = link("Open", () => actions.openConflagration(c.id));
            open.classList.add("conflagration-open");
            return el(
              "li",
              { className: "conflagration" },
              `${c.words}${c.observer > 0 ? " (the observer's)" : ""}. `,
              open,
            );
          }),
        ),
      );
    }
    if ((state.incidentKind === 0 || state.incidentKind === 6) && inc.floods.length > 0) {
      nodes.push(...episodeList("Floods", "flood", inc.floods, actions.openFlood));
    }
    if ((state.incidentKind === 0 || state.incidentKind === 8) && inc.storms.length > 0) {
      nodes.push(...episodeList("Storms", "storm", inc.storms, actions.openStorm));
    }
    if ((state.incidentKind === 0 || state.incidentKind === 11) && inc.quakes.length > 0) {
      nodes.push(
        el("h4", { text: "Shakings" }),
        el(
          "ul",
          { className: "quakes" },
          ...inc.quakes.map((q) => {
            const open = link("Open", () => actions.openQuake(q.id));
            open.classList.add("quake-open");
            return el(
              "li",
              { className: "quake" },
              `${q.words}${q.observer > 0 ? " (the observer's)" : ""}. `,
              open,
            );
          }),
        ),
      );
    }
    if ((state.incidentKind === 0 || state.incidentKind === 2) && inc.outbreaks.length > 0) {
      nodes.push(
        el("h4", { text: "Outbreaks" }),
        el(
          "ul",
          { className: "outbreaks" },
          ...inc.outbreaks.map((ob) => {
            const open = link("Open", () => actions.openOutbreak(ob.id));
            open.classList.add("outbreak-open");
            return el(
              "li",
              { className: "outbreak" },
              `${ob.words}${ob.observer > 0 ? " (the observer's)" : ""}. `,
              open,
            );
          }),
        ),
      );
    }
    if (inc.rows.length === 0) {
      nodes.push(el("p", { className: "empty", text: "No incident yet." }));
    } else {
      nodes.push(el("ol", { className: "incidents" }, ...inc.rows.map(incidentItem)));
    }
    if (inc.next) {
      const more = link("More", () => actions.moreIncidents());
      more.classList.add("incidents-more");
      nodes.push(more);
    }
    if (state.incidentsError) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${state.incidentsError}` }));
    }
    incidentsBody.replaceChildren(...nodes);
  };

  // ---- Knowledge ---------------------------------------------------------------------------
  const knowledgeBody = $("knowledge-body");
  let knowledgeKey: unknown[] = [];
  /** The techniques opened to their details, by settlement and technique, kept across redraws. */
  const knowledgeOpen = new Set<string>();
  let knowledgeWorld: string | null = null;
  const knowledgeBlock = (s: SettlementKnowledge, techniques: TechniqueInfo[]): Node => {
    const block = el("div", { className: "knowledge-settlement" });
    block.append(
      el("h3", { text: s.name || "A settlement" }),
      el("p", { className: "since", text: summaryText(s.techniques) }),
    );
    const list = el("ul", { className: "techniques" });
    for (const r of techniqueRows(s.techniques, techniques)) {
      const key = `${s.settlement}:${r.technique}`;
      const facts = el("dl", {});
      if (r.can) facts.append(el("dt", { text: "Can" }), el("dd", { text: r.can }));
      if (r.requires) facts.append(el("dt", { text: "Needs" }), el("dd", { text: r.requires }));
      facts.append(el("dt", { text: "Known by" }), el("dd", { text: r.knowers }));
      if (r.practised) facts.append(el("dt", { text: "Practised" }), el("dd", { text: r.practised }));
      if (r.learners) facts.append(el("dt", { text: "Learning" }), el("dd", { text: r.learners }));
      if (r.heard) facts.append(el("dt", { text: "Heard of" }), el("dd", { text: r.heard }));
      if (r.trust) facts.append(el("dt", { text: "Buildings" }), el("dd", { text: r.trust }));
      const details = el(
        "details",
        { className: r.known ? "known" : "unknown" },
        el(
          "summary",
          {},
          el("span", { className: "technique-name", text: r.name }),
          el("span", { className: "status", text: r.status }),
        ),
        facts,
      );
      if (r.history.length > 0) {
        details.append(
          el("ol", { className: "history" }, ...r.history.map((h) => el("li", { text: h }))),
        );
      }
      details.open = knowledgeOpen.has(key);
      details.addEventListener("toggle", () => {
        if (details.open) knowledgeOpen.add(key);
        else knowledgeOpen.delete(key);
      });
      list.append(el("li", {}, details));
    }
    block.append(list);
    return block;
  };
  const renderKnowledge = (state: AppState) => {
    const world = state.snapshot?.world ?? null;
    const key = [world?.worldId ?? null, state.knowledge, state.knowledgeError, state.welcome];
    if (key.length === knowledgeKey.length && key.every((k, i) => k === knowledgeKey[i])) return;
    knowledgeKey = key;
    if ((world?.worldId ?? null) !== knowledgeWorld) {
      knowledgeWorld = world?.worldId ?? null;
      knowledgeOpen.clear();
    }
    if (!world) {
      knowledgeBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    if (state.knowledge === null) {
      knowledgeBody.replaceChildren(
        state.knowledgeError
          ? el("p", {
              className: "form-error",
              text: `What people know could not be read: ${state.knowledgeError}`,
            })
          : el("p", { className: "empty", text: "Asking the host…" }),
      );
      return;
    }
    if (state.knowledge.settlements.length === 0) {
      knowledgeBody.replaceChildren(
        el("p", { className: "empty", text: "Nobody has settled yet." }),
      );
      return;
    }
    const techniques = state.welcome?.techniques ?? [];
    const nodes: Node[] = [
      el("p", {
        className: "aside",
        text: "A settlement knows a technique while someone living there knows it. Children learn their household's work as they reach its age; others learn by working beside someone who knows it. A technique dies with the last who knew it there.",
      }),
      ...state.knowledge.settlements.map((s) => knowledgeBlock(s, techniques)),
    ];
    if (state.knowledgeError) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${state.knowledgeError}` }));
    }
    knowledgeBody.replaceChildren(...nodes);
  };

  // ---- Progress (wire 1.124) -----------------------------------------------------------------
  // What the world has found, uses and lost. Each part shows whatever rows the kernel gives.
  const progressBody = $("progress-body");
  const progressOrder = $<HTMLSelectElement>("progress-order");
  for (const o of PROGRESS_ORDERS) {
    const option = el("option", { text: o.label });
    option.value = o.key;
    progressOrder.append(option);
  }
  let progressKey: unknown[] = [];
  progressOrder.addEventListener("change", () => {
    if (lastProgressState) renderProgress(lastProgressState);
  });
  let lastProgressState: AppState | null = null;
  const progressNodes = (state: AppState, p: ProgressInfo, order: ProgressOrder): Node[] => {
    const techniques = state.welcome?.techniques ?? [];
    const skills = (state.welcome?.skills ?? []).map((s) => s.name);
    const nodes: Node[] = [];
    if (p.scenario) nodes.push(el("p", { className: "scenario", text: p.scenario }));
    nodes.push(el("p", { className: "since", text: progressSummary(p) }));
    nodes.push(...factRows(p.pace ? [p.pace, ...p.facts] : p.facts));
    nodes.push(el("h3", { text: "Latest finds and losses" }));
    nodes.push(
      p.latest.length > 0
        ? el(
            "ol",
            { className: "progress-rows latest" },
            ...p.latest.map((e) => el("li", { className: e.lost ? "loss" : "find", text: e.words })),
          )
        : el("p", { className: "empty", text: "Nothing has been worked out or lost since it began." }),
    );
    nodes.push(el("h3", { text: "What stands" }));
    nodes.push(
      p.installations.length > 0
        ? el(
            "ul",
            { className: "progress-rows installations" },
            ...p.installations.map((r) => {
              const item = el(
                "li",
                {},
                el("span", { text: installationText(r) }),
                el("p", { text: `${capitalise(r.why)}.` }),
              );
              item.dataset.installation = r.key;
              return item;
            }),
          )
        : el("p", { className: "empty", text: "No machine or line stands." }),
    );
    nodes.push(
      el(
        "ul",
        { className: "progress-rows places" },
        ...p.places.map((x) =>
          el("li", {}, link(x.name, () => actions.openSettlement(x.settlement)), el("p", { text: x.words })),
        ),
      ),
    );
    nodes.push(el("h3", { text: "Techniques" }));
    for (const g of progressGroups(p.techniques, techniques, skills, order)) {
      nodes.push(
        el("h4", { text: g.heading }),
        el(
          "ul",
          { className: "progress-rows techniques-found" },
          ...g.rows.map((r) => {
            const item = el(
              "li",
              { className: r.lost ? "lost" : "known" },
              el(
                "div",
                { className: "head" },
                el("span", { className: "technique-name", text: r.name }),
                el("span", { className: "status", text: `${r.origin}, ${r.status}` }),
              ),
              el("p", { text: r.words }),
            );
            item.dataset.technique = techniques[r.technique]?.id ?? "";
            return item;
          }),
        ),
      );
    }
    if (state.progressError) {
      nodes.push(el("p", { className: "note", text: `Not up to date: ${state.progressError}` }));
    }
    return nodes;
  };
  const renderProgress = (state: AppState) => {
    lastProgressState = state;
    const world = state.snapshot?.world ?? null;
    const order = progressOrder.value as ProgressOrder;
    const key = [world?.worldId ?? null, state.progress, state.progressError, state.welcome, order];
    if (key.length === progressKey.length && key.every((k, i) => k === progressKey[i])) return;
    progressKey = key;
    if (!world) {
      progressBody.replaceChildren(el("p", { className: "empty", text: "No world loaded." }));
      return;
    }
    if (state.progress === null) {
      progressBody.replaceChildren(
        state.progressError
          ? el("p", { className: "form-error", text: `Its progress could not be read: ${state.progressError}` })
          : el("p", { className: "empty", text: "Asking the host…" }),
      );
      return;
    }
    progressBody.replaceChildren(...progressNodes(state, state.progress, order));
  };

  const renderTask = (state: AppState) => {
    const task = state.snapshot?.task ?? null;
    $("task").hidden = !task;
    if (!task) {
      cancel.disabled = false;
      return;
    }
    setText($("task-name"), task.name);
    setText($("task-stage"), task.stage);
    $<HTMLProgressElement>("task-progress").value = task.fraction;
    cancel.hidden = !task.cancellable;
  };

  const renderRecovery = (state: AppState) => {
    // Only the driver answers the offer; a spectator could only be refused (ADR-0039 §6).
    const offer = mayCommand(state.viewers) ? (state.snapshot?.recovery ?? null) : null;
    if (!offer) {
      recoveryShownFor = "";
      if (recoveryDialog.open) recoveryDialog.close();
      return;
    }
    if (recoveryShownFor === offer.saveFile || recoveryDialog.open) return;
    if (document.querySelector("dialog[open]")) return;
    recoveryShownFor = offer.saveFile;
    setText($("recovery-reason"), offer.reason);
    setText($("recovery-world"), offer.worldName || "your world");
    setText($("recovery-label"), offer.saveLabel || offer.saveFile);
    setText($("recovery-time"), formatSimMinute(offer.simMinute));
    recoveryError.hidden = true;
    recoveryDialog.showModal();
  };

  const commandControls = () =>
    document.querySelectorAll<HTMLButtonElement | HTMLSelectElement | HTMLInputElement>(COMMAND_CONTROLS);
  /** The flood, storm or removal about to be sent, in words that say only what is certain
   * (ADR-0022 §14; wire 1.117); and while the Set-alight tool is armed, what a click does and
   * today's wind and fuel dryness (a click sets it alight, so it has nothing to send). */
  const toolPreviewBox = $("tool-preview");
  const renderToolPreview = (state: AppState) => {
    const p = state.toolPreview;
    const world = state.snapshot?.world ?? null;
    const fire = !p && state.placingFire;
    toolPreviewBox.hidden = (!p && !fire) || !world;
    if ((!p && !fire) || !world) return;
    const go = $<HTMLButtonElement>("tool-preview-go");
    go.disabled = state.connection.state !== "open";
    go.hidden = fire;
    const choice = (id: string): number => Number($<HTMLSelectElement>(id).value);
    $("river-choices").hidden = p?.kind !== "river";
    $("storm-choices").hidden = p?.kind !== "storm";
    if (!p) {
      setText($("tool-preview-text"), firePreview(state.snapshot?.clock?.weather ?? null));
    } else if (p.kind === "river") {
      const rise = choice("river-rise") || 10;
      const reach = { id: p.reach, widthM: p.widthM, dischargeM3s: p.dischargeM3s };
      const days = choice("river-days") || 3;
      setText($("tool-preview-text"), riverPreview(reach, p.dischargeM3s * rise, days, p.flow));
      setText(go, "Raise it");
    } else if (p.kind === "deposit") {
      const settlements = state.snapshot?.settlements ?? [];
      const names = (id: number): string => settlements.find((s) => s.id === id)?.name ?? "";
      setText($("tool-preview-text"), removalPreview(p.deposit, state.welcome?.goods ?? [], names, p.pit));
      setText(go, "Remove it");
    } else {
      const today = state.snapshot?.clock?.weather ?? null;
      setText($("tool-preview-text"), stormPreview(choice("storm-wind") || 28, choice("storm-from"), today));
      setText(go, "Send it");
    }
  };
  const render = (state: AppState) => {
    // A spectator's command controls are locked after everything else has rendered; a driver's
    // are unlocked first, so the render below decides them as usual (ADR-0039 §6).
    const spectating = state.connection.state === "open" && !mayCommand(state.viewers);
    if (!spectating) lockControls(commandControls(), false);
    const open = state.connection.state === "open";
    const world = state.snapshot?.world ?? null;
    const clock = state.snapshot?.clock ?? null;
    const task = state.snapshot?.task ?? null;
    const waiting = open && !state.snapshot;
    setText($("world-title"), world ? world.name : waiting ? "Waiting for the world" : "No world");
    // Wire 1.128: a world made from a labelled scenario says so on every page.
    setText($("world-scenario"), world?.scenarioMark ?? "");
    $("world-scenario").hidden = !world?.scenarioMark;
    setText(
      $("clock"),
      clock
        ? `${formatSimDate({
            year: clock.year,
            month: clock.month,
            day: clock.day,
            hour: clock.hour,
            minute: clock.minuteOfHour,
          })} · ${clock.season}${clock.weather ? ` · ${clock.weather.words}` : ""}${
            clock.weather?.windWords ? ` · ${clock.weather.windWords}` : ""
          }${litHomesText(clock.litHomes)}`
        : "",
    );
    const pace = open ? (state.snapshot?.pace ?? null) : null;
    const keeping = state.welcome ? keepingUpText(pace, state.welcome.speed1x) : "";
    const paceLine = $("pace");
    setText(paceLine, keeping);
    paceLine.dataset.words = pace?.words ?? "";
    paceLine.title = keeping
      ? "How the world keeps up with the speed chosen: the speed it is really lived at, and the real time it is owed (at most 30 s; the rest is dropped)"
      : "";
    const run = $<HTMLButtonElement>("btn-run");
    run.disabled = !open || !world || !!task;
    setText(run, clock && !clock.paused ? "Pause" : "Run");
    run.setAttribute("aria-pressed", String(!!clock && !clock.paused));
    if (clock && state.welcome) {
      const daily = clock.mode === "accelerated" ? ", a day at a time" : "";
      const told = keeping ? `, ${keeping}` : "";
      run.title = `Speed ${formatSpeed(clock.speed, state.welcome.speed1x)}${daily}${told} (Space toggles)`;
    }
    $<HTMLButtonElement>("btn-new").disabled = !open || !!task || !state.welcome;
    $<HTMLButtonElement>("btn-save").disabled = !open || !world;
    $<HTMLButtonElement>("btn-load").disabled = !open || !!task;
    $<HTMLSelectElement>("run-ahead").disabled = !open || !world || !!task;
    $<HTMLInputElement>("skip-ahead").disabled = !open || !world || !!task;
    $<HTMLSelectElement>("skip-stop").disabled =
      !open || !world || !!task || !$<HTMLInputElement>("skip-ahead").checked;
    const placing = $<HTMLButtonElement>("add-family");
    placing.disabled = !open || !world;
    placing.setAttribute("aria-pressed", String(state.placing));
    placing.classList.toggle("active", state.placing);
    const families = state.placeFamilies;
    setText(placing, families === 1 ? "Add a family" : `Add ${families} families`);
    placing.title = `Send ${families === 1 ? "a family" : `${families} families together`}: click where they should settle (Esc cancels)`;
    $<HTMLSelectElement>("family-count").disabled = !open || !world;
    const deposit = $<HTMLButtonElement>("add-deposit");
    const goodSelect = $<HTMLSelectElement>("deposit-good");
    const materials = materialGoods(state.welcome?.goods ?? []);
    const optionsKey = materials.map((g) => g.id).join(",");
    if (goodSelect.dataset.goods !== optionsKey) {
      goodSelect.dataset.goods = optionsKey;
      goodSelect.replaceChildren(
        ...materials.map((g) => {
          const option = el("option", { text: g.name });
          option.value = g.id;
          return option;
        }),
      );
    }
    if (state.depositGood && goodSelect.value !== state.depositGood) goodSelect.value = state.depositGood;
    deposit.disabled = !open || !world || materials.length === 0;
    goodSelect.disabled = deposit.disabled;
    $<HTMLInputElement>("deposit-exposed").disabled = deposit.disabled;
    deposit.setAttribute("aria-pressed", String(state.placingDeposit));
    deposit.classList.toggle("active", state.placingDeposit);
    // Removing a deposit (wire 1.117): the deposit clicked, shown before it is sent.
    const removal = $<HTMLButtonElement>("remove-deposit");
    removal.disabled = !open || !world;
    removal.setAttribute("aria-pressed", String(state.placingRemoval));
    removal.classList.toggle("active", state.placingRemoval);
    // The agitator tool (M4c slice AJ): one newcomer holding the ideology chosen.
    const agitator = $<HTMLButtonElement>("add-agitator");
    const ideaSelect = $<HTMLSelectElement>("agitator-ideology");
    const ideas = state.welcome?.ideologies ?? [];
    const ideasKey = ideas.map((d) => d.id).join(",");
    if (ideaSelect.dataset.ideas !== ideasKey) {
      ideaSelect.dataset.ideas = ideasKey;
      ideaSelect.replaceChildren(
        ...ideas.map((d, k) => {
          const option = el("option", { text: d.name });
          option.value = String(k);
          option.title = d.legitimacy;
          return option;
        }),
      );
    }
    if (ideaSelect.value !== String(state.agitatorIdeology) && ideas.length > state.agitatorIdeology) {
      ideaSelect.value = String(state.agitatorIdeology);
    }
    agitator.disabled = !open || !world || ideas.length === 0;
    ideaSelect.disabled = agitator.disabled;
    agitator.setAttribute("aria-pressed", String(state.placingAgitator));
    agitator.classList.toggle("active", state.placingAgitator);
    // The migration wave (M5a slice AN).
    const wave = $<HTMLButtonElement>("add-wave");
    wave.disabled = !open || !world;
    for (const id of ["wave-households", "wave-days", "wave-months"]) $<HTMLSelectElement>(id).disabled = wave.disabled;
    wave.setAttribute("aria-pressed", String(state.placingWave));
    wave.classList.toggle("active", state.placingWave);
    // The drought (M6a slice BA): the rain held back over the valley.
    const rain = $<HTMLButtonElement>("hold-rain");
    rain.disabled = !open || !world;
    for (const id of ["drought-months", "drought-depth"]) $<HTMLSelectElement>(id).disabled = rain.disabled;
    // The climate (M9c slice DM).
    $<HTMLSelectElement>("force-climate").disabled = rain.disabled;
    $<HTMLSelectElement>("finding-pace").disabled = rain.disabled;
    // The shaking (M8d slice DA): the whole map, once.
    $<HTMLSelectElement>("shake-ground").disabled = !open || !world;
    // The fire (M6b slice BC): the building clicked is set alight.
    const fire = $<HTMLButtonElement>("set-fire");
    fire.disabled = !open || !world;
    fire.setAttribute("aria-pressed", String(state.placingFire));
    fire.classList.toggle("active", state.placingFire);
    // The flood and the storm (wire 1.69): a reach chosen on the map, a storm today.
    const river = $<HTMLButtonElement>("raise-river");
    river.disabled = !open || !world;
    river.setAttribute("aria-pressed", String(state.placingRiver));
    river.classList.toggle("active", state.placingRiver);
    const storm = $<HTMLButtonElement>("send-storm");
    storm.disabled = !open || !world;
    storm.setAttribute("aria-pressed", String(state.toolPreview?.kind === "storm"));
    for (const id of ["river-rise", "river-days", "storm-wind", "storm-from"]) {
      $<HTMLSelectElement>(id).disabled = !open || !world;
    }
    renderToolPreview(state);
    renderSpeeds(state);
    renderConnection(state);
    renderBanner(state);
    renderMapState(state);
    renderPeople(state);
    renderCompare(state);
    renderChronicle(state);
    renderMarkets(state);
    renderFirms(state);
    renderWealth(state);
    renderWeather(state);
    renderKnowledge(state);
    renderProgress(state);
    renderStanding(state);
    renderGovernment(state);
    renderIncidents(state);
    renderWorld(state);
    renderEvents(state);
    renderTask(state);
    renderRecovery(state);
    renderHandOver(state);
    if (spectating) lockControls(commandControls(), true);
  };

  store.subscribe(render);
  // The connection countdown and "autosaved … ago" move with the wall clock.
  setInterval(() => render(store.state), 1000);
}
