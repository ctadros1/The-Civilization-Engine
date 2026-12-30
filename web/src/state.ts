// The shell's state: what the host last said, plus what the page itself knows. One store, plain
// objects, listeners called on every change.

import type { InView } from "./inview.js";
import type { MapStatus } from "./map/view.js";
import type { ConnectionStatus } from "./net/client.js";
import type {
  BuildingInfo,
  ChronicleEntry,
  ConflagrationInfo,
  CoverageInfo,
  DepositInfo,
  EventItem,
  FirmBrief,
  FloodInfo,
  StormInfo,
  FirmInfo,
  GovernmentInfo,
  OrderInfo,
  IncidentsInfo,
  IncidentInfo,
  OutbreakInfo,
  QuakeInfo,
  Fact,
  KnowledgeInfo,
  ProgressInfo,
  MarketInfo,
  PersonInfo,
  Snapshot,
  StandingInfo,
  WealthInfo,
  Viewers,
  WeatherReport,
  Welcome,
} from "./net/messages.js";

export interface Notice {
  kind: "error" | "info";
  text: string;
}

/** The person the inspector shows, and what the host last said about them. */
export interface Selection {
  id: number;
  info: PersonInfo | null;
  error: string | null;
}

/** The workshop whose page is open, and what the host last said about it. */
export interface FirmPage {
  id: number;
  info: FirmInfo | null;
  error: string | null;
}

/** The building whose page is open in the side panel (plan §2, core loop 3), as the host last
 * listed it: `info` is null once it is no longer listed; `followed` is the building its style
 * followed, while that still stands; `error` is why the buildings could not be read again. The
 * page shows over the person inspector or the list of people, which come back when it closes. */
export interface BuildingPage {
  id: number;
  info: BuildingInfo | null;
  followed: BuildingInfo | null;
  error: string | null;
}

/** What the observer's flood or storm is about to do, shown before it is sent (ADR-0022 §14):
 * the reach chosen on the map, with its width, mean flow and the rivers' flow today against their
 * mean (null when not known); or a storm, whose strength and direction are chosen beside it. */
export type ToolPreview =
  | { kind: "river"; reach: number; widthM: number; dischargeM3s: number; flow: number | null }
  | { kind: "storm" }
  | { kind: "deposit"; deposit: DepositInfo; pit: boolean };

export interface AppState {
  connection: ConnectionStatus;
  welcome: Welcome | null;
  /** Who watches and who drives, as the host last said (wire 1.110, ADR-0039 §6); null until it
   * says, and from a host that says nothing of roles. */
  viewers: Viewers | null;
  snapshot: Snapshot | null;
  /** World epoch of the latest snapshot (ADR-0001). */
  epoch: number;
  /** The people in view as last asked for, of the snapshot's world; null while the page need not
   * ask, since the snapshot lists everybody (live-scale slice L08). */
  inView: InView | null;
  /** Oldest first. */
  events: EventItem[];
  map: MapStatus;
  /** Whether the browser can draw the map at all. */
  mapAvailable: boolean;
  /** A message from the page itself, such as a failed command. */
  notice: Notice | null;
  /** The host error the player dismissed. */
  dismissedError: string | null;
  /** The person being inspected. */
  selected: Selection | null;
  /** The building whose page is open (a map click on a building with nobody under the pointer). */
  building: BuildingPage | null;
  /** The settlement whose page is open in the side panel (plan §2, "every entity has a
   * timeline"; §8 34): a settlement's name opens it. Its page shows over the person inspector or
   * the list of people, which come back when it closes. */
  settlementPage: number | null;
  /** The settlements side by side are shown (plan §2, "Comparison"): while they are, each home's
   * water and help at a fire are read for them (§8 34, first item). */
  compareOpen: boolean;
  /** Every settlement's homes under the help-at-a-fire lens, with their water (null = not read
   * yet, and while the comparison is not shown). */
  services: CoverageInfo | null;
  /** Why they could not be read. */
  servicesError: string | null;
  /** The map keeps the person selected at its centre as they move (plan §2); the viewer's
   * panning stops it. */
  following: boolean;
  /** The map tool that sends a family where the map is clicked is armed. */
  placing: boolean;
  /** How many families the map tool sends together (1 to 20). */
  placeFamilies: number;
  /** The map tool that lays down a deposit where the map is clicked is armed (M3b slice Q). */
  placingDeposit: boolean;
  /** What that tool lays down: a good's content id ("" for the first material), and whether it
   * shows at the surface. */
  depositGood: string;
  depositExposed: boolean;
  /** The map tool that sends an agitator where the map is clicked is armed (M4c slice AJ), and
   * the ideology they hold: an index into Welcome.ideologies. */
  placingAgitator: boolean;
  agitatorIdeology: number;
  /** The map tool that sends a migration wave where the map is clicked is armed (M5a slice AN),
   * with the households it brings, the days over which they come and the months of food each
   * carries. */
  placingWave: boolean;
  waveHouseholds: number;
  waveDays: number;
  waveMonths: number;
  /** The chronicle of the world on show, oldest first. */
  chronicle: ChronicleEntry[];
  /** Why the chronicle's last read failed (null: it did not, or none was made). */
  chronicleError: string | null;
  /** The markets of the world on show (null = not read yet). */
  markets: MarketInfo[] | null;
  /** Why the markets could not be read. */
  marketsError: string | null;
  /** The workshops of the world on show, in brief (null = not read yet). */
  firms: FirmBrief[] | null;
  /** Why the workshops could not be read. */
  firmsError: string | null;
  /** The workshop whose page is open. */
  firm: FirmPage | null;
  /** The wealth measures of the world on show (null = not read yet). */
  wealth: WealthInfo | null;
  /** Why the wealth measures could not be read. */
  wealthError: string | null;
  /** What each settlement of the world on show knows (null = not read yet). */
  knowledge: KnowledgeInfo | null;
  /** Why the knowledge could not be read. */
  knowledgeError: string | null;
  /** What the world on show has found, uses and lost (null = not read yet; wire 1.124). */
  progress: ProgressInfo | null;
  /** Why that could not be read. */
  progressError: string | null;
  /** The rows of facts of the pages open, by `factKey` ("firm:12"; wire 1.124). */
  facts: Record<string, Fact[]>;
  /** Every month's weather in the world on show (null = not read yet; wire 1.24). */
  weather: WeatherReport | null;
  /** Why the weather could not be read. */
  weatherError: string | null;
  /** Every settlement's standing in the world on show (null = not read yet; wire 1.26). */
  standing: StandingInfo | null;
  /** Why the standing could not be read. */
  standingError: string | null;
  /** Every settlement's polity in the world on show (null = not read yet; wire 1.27). */
  government: GovernmentInfo | null;
  /** Why the government could not be read. */
  governmentError: string | null;
  /** Takings in the world on show (null = not read yet; wire 1.30). */
  order: OrderInfo | null;
  /** Why the takings could not be read. */
  orderError: string | null;
  /** The Incidents panel's kind (0 every kind, 1 takings, 2 illness; wire 1.64). */
  incidentKind: number;
  /** The incidents read so far, newest first, with where the next page goes on from (null = not
   * read yet). */
  incidents: IncidentsInfo | null;
  /** Why the incidents could not be read. */
  incidentsError: string | null;
  /** An incident's page, when one is open in the panel. */
  incidentPage: { kind: number; id: number; info: IncidentInfo | null; error: string | null } | null;
  /** An outbreak's page, when one is open in the panel. */
  outbreakPage: { id: number; info: OutbreakInfo | null; error: string | null } | null;
  /** A conflagration's page, when one is open in the panel (wire 1.68). */
  conflagrationPage: { id: number; info: ConflagrationInfo | null; error: string | null } | null;
  /** A shaking's page, when one is open in the panel (wire 1.91). */
  quakePage: { id: number; info: QuakeInfo | null; error: string | null } | null;
  /** A flood's page and a storm's, when one is open in the panel (wire 1.69). */
  floodPage: { id: number; info: FloodInfo | null; error: string | null } | null;
  stormPage: { id: number; info: StormInfo | null; error: string | null } | null;
  /** The map tool that sets alight the building clicked is armed (M6b slice BC). */
  placingFire: boolean;
  /** The map tool that chooses the river reach clicked to raise is armed (wire 1.69). */
  placingRiver: boolean;
  /** The map tool that chooses the deposit clicked, to preview its removal, is armed (wire 1.117). */
  placingRemoval: boolean;
  /** The flood, storm or removal about to be sent, shown for the observer to send or cancel. */
  toolPreview: ToolPreview | null;
}

export const MAX_EVENTS = 300;

export function initialState(): AppState {
  return {
    connection: { state: "connecting", attempt: 1 },
    welcome: null,
    viewers: null,
    snapshot: null,
    epoch: 0,
    inView: null,
    events: [],
    map: { state: "empty", message: "" },
    mapAvailable: true,
    notice: null,
    dismissedError: null,
    selected: null,
    building: null,
    settlementPage: null,
    compareOpen: false,
    services: null,
    servicesError: null,
    following: false,
    placing: false,
    placeFamilies: 1,
    placingDeposit: false,
    depositGood: "",
    depositExposed: true,
    placingAgitator: false,
    agitatorIdeology: 0,
    placingWave: false,
    waveHouseholds: 10,
    waveDays: 3,
    waveMonths: 6,
    chronicle: [],
    chronicleError: null,
    markets: null,
    marketsError: null,
    firms: null,
    firmsError: null,
    firm: null,
    wealth: null,
    wealthError: null,
    knowledge: null,
    knowledgeError: null,
    progress: null,
    progressError: null,
    facts: {},
    weather: null,
    weatherError: null,
    standing: null,
    standingError: null,
    government: null,
    governmentError: null,
    order: null,
    orderError: null,
    incidentKind: 0,
    incidents: null,
    incidentsError: null,
    incidentPage: null,
    outbreakPage: null,
    conflagrationPage: null,
    quakePage: null,
    floodPage: null,
    stormPage: null,
    placingFire: false,
    placingRiver: false,
    placingRemoval: false,
    toolPreview: null,
  };
}

/** Appends events, skipping ids already present, keeping the newest MAX_EVENTS. */
export function mergeEvents(current: EventItem[], incoming: EventItem[]): EventItem[] {
  const seen = new Set(current.map((e) => e.id));
  const merged = current.concat(incoming.filter((e) => !seen.has(e.id)));
  return merged.slice(-MAX_EVENTS);
}

export class Store {
  private listeners = new Set<(state: AppState) => void>();

  constructor(public state: AppState) {}

  update(patch: Partial<AppState>): void {
    this.state = { ...this.state, ...patch };
    for (const listener of this.listeners) listener(this.state);
  }

  subscribe(listener: (state: AppState) => void): () => void {
    this.listeners.add(listener);
    listener(this.state);
    return () => this.listeners.delete(listener);
  }
}
