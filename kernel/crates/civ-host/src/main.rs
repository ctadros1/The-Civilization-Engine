//! `civ-host`: the headless host of The Civilization Engine. Run `civ-host --help`.

#![forbid(unsafe_code)]

use std::io::Write as _;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::Context;
use civ_agents::knowledge::Pace;
use civ_host::deliberator::{DeliberatorSetting, HttpProvider};
use civ_host::engine::{self, EngineConfig};
use civ_host::session::SessionMarker;
use civ_host::{commands, paths, protocol, server, smoke};
use clap::{Args, Parser, Subcommand};

/// The default port of the observer on 127.0.0.1.
const DEFAULT_PORT: u16 = 7420;

#[derive(Parser)]
#[command(
    name = "civ-host",
    version,
    about = "The Civilization Engine's headless host: the web observer's server, worlds, saves, \
             content checks and smoke seeds."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Serve the web observer on 127.0.0.1, or with `--viewers lan` on every interface (what runs
    /// when no command is given).
    Serve(ServeArgs),
    /// Generate a world from a seed and save it.
    New(NewArgs),
    /// Inspect or verify a save file.
    #[command(subcommand)]
    Save(SaveCommand),
    /// Check the content packs.
    #[command(subcommand)]
    Content(ContentCommand),
    /// Generate the smoke-seed worlds and check them against fixed thresholds.
    Smoke(SmokeArgs),
    /// Live the sanity dashboard's five river-valley worlds fifty years and grade plan §4.7.
    Dashboard(DashboardArgs),
    /// Grade the sanity dashboard's worlds, each lived alone with `dashboard --only`, together
    /// from their JSON reports, as one dashboard of the five lived at once.
    DashboardCombine(DashboardCombineArgs),
    /// Gate B (ADR-0011 §5): a year from two fixture worlds, several times in each mode, and
    /// Accelerated mode's aggregates against Detailed mode's.
    Consistency(ConsistencyArgs),
    /// The notables' gate (ADR-0014 §4): two fixture worlds lived three years several times with
    /// the notables' tier and without it, and their polities' aggregates compared.
    Notables(NotablesArgs),
    /// Live one world for some years and report how its people live at each year's end.
    Run(RunArgs),
    /// Live a world for decades and print how far it got, a row every few years: people, what
    /// they know, make, burn, earn and buy, and what a simulated year costs to run. It only
    /// reads.
    Arc(ArcArgs),
    /// Report a world's weather on the valley floor, year by year, as its seed draws it.
    Weather(WeatherArgs),
    /// The M5a demo: founding groups that know of one another live thirty years, a migration
    /// wave comes among them, and the moves, accounts, wave and coalitions are reported.
    Neighbours(NeighboursArgs),
    /// The M5b demo's harness: a save lived twice, as it is and with purchases between
    /// settlements stopped, and each pair's price convergence judged with the twin's beside it.
    Twin(TwinArgs),
}

#[derive(Args, Clone)]
struct TwinArgs {
    #[command(flatten)]
    folders: Folders,
    /// The save both lives start from.
    #[arg(long)]
    load: PathBuf,
    /// Years to live.
    #[arg(long, default_value_t = civ_host::twin::YEARS)]
    years: u32,
}

#[derive(Args, Clone)]
struct NeighboursArgs {
    #[command(flatten)]
    folders: Folders,
    /// World seed.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// World-generation preset id [default: the dashboard's river valley].
    #[arg(long)]
    preset: Option<String>,
    /// Map side, cells.
    #[arg(long, default_value_t = 1024)]
    size: u32,
    /// Founding groups, each a band of the content's default size.
    #[arg(long, default_value_t = civ_host::neighbours::GROUPS)]
    groups: u32,
    /// The groups do not know where one another camped.
    #[arg(long)]
    unknown: bool,
    /// Years to live after the first month.
    #[arg(long, default_value_t = civ_host::neighbours::YEARS)]
    years: u32,
    /// The year at whose end the wave is sent (0: none).
    #[arg(long, default_value_t = civ_host::neighbours::WAVE_YEAR)]
    wave_year: u32,
    /// The wave's households.
    #[arg(long, default_value_t = civ_host::neighbours::WAVE_HOUSEHOLDS)]
    wave_households: u32,
    /// The days over which the wave's households come.
    #[arg(long, default_value_t = civ_host::neighbours::WAVE_DAYS)]
    wave_days: u32,
    /// The months of food each of the wave's households carries.
    #[arg(long, default_value_t = civ_host::neighbours::WAVE_MONTHS)]
    wave_months: u32,
    /// Keep the world's saves at every tenth year's end, and the last, in this folder.
    #[arg(long)]
    keep_saves: Option<PathBuf>,
}

#[derive(Args, Clone)]
struct WeatherArgs {
    #[command(flatten)]
    folders: Folders,
    /// World seed.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// World-generation preset id [default: the content's default].
    #[arg(long)]
    preset: Option<String>,
    /// Years to report, from the world's first.
    #[arg(long, default_value_t = 50)]
    years: u32,
}

/// `run`'s arguments. The run prints the identity its world was made with first: a run is lived
/// again exactly only from the same seed, build and identity (`--identity`), or from a save it
/// kept (`--save-at`, then `--load`).
#[derive(Args, Clone)]
#[command(
    after_help = "To see a year again: `run --seed 3 --years 10 --save-at 5` keeps a save at year \
                  5's end in the world's folder under --saves and prints its path; `run --load \
                  <that save> --years 1` lives year 6 again exactly, reported as the unbroken run \
                  reported it (but the giving-up counters, which no save keeps, count from the \
                  load). `--identity <the hex the run printed>` with the same seed and options \
                  lives the whole run again."
)]
struct RunArgs {
    #[command(flatten)]
    folders: Folders,
    /// World seed.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// World-generation preset id [default: the content's default].
    #[arg(long)]
    preset: Option<String>,
    /// Map side, cells.
    #[arg(long, default_value_t = 768)]
    size: u32,
    /// Founding band size [default: the content's].
    #[arg(long, default_value_t = 0)]
    band: u32,
    /// Years to live.
    #[arg(long, default_value_t = 3)]
    years: u32,
    /// Property regime id [default: the content's default].
    #[arg(long)]
    regime: Option<String>,
    /// Start id: techniques founders bring besides the people profile's, for example
    /// `core:start/kilns_and_copper` [default: none].
    #[arg(long)]
    start: Option<String>,
    /// Culture id of each founding group, the first band's first, comma-separated; an empty
    /// entry is a group drawn as the content does, for example `,core:culture/households_first`
    /// [default: none].
    #[arg(long, value_delimiter = ',')]
    cultures: Vec<String>,
    /// Families the observer sends to the village as it is founded, in groups of up to 20.
    #[arg(long, default_value_t = 0)]
    families: u32,
    /// A technique (by id) the observer introduces to the band's eldest grown founder as the
    /// world begins; repeat for more.
    #[arg(long)]
    introduce: Vec<String>,
    /// Make the world with this identity (32 hex digits, as the run prints it) rather than a
    /// fresh one: the same seed, options, build and identity make the same world and live the
    /// same life.
    #[arg(long)]
    identity: Option<String>,
    /// Save the world at the end of these years (as the report numbers them; comma-separated or
    /// repeated), each a manual save in the world's folder under the saves folder (--saves), as
    /// `new` makes it; the path is printed after the year.
    #[arg(long, value_delimiter = ',')]
    save_at: Vec<u32>,
    /// Live on from this save rather than make a world: its years are numbered on from the whole
    /// years the save had lived, so a save `--save-at` kept lives on with the unbroken run's
    /// report.
    #[arg(
        long,
        conflicts_with_all = ["seed", "preset", "size", "band", "regime", "families", "introduce", "identity", "start", "cultures"]
    )]
    load: Option<PathBuf>,
}

/// `arc`'s arguments: a world made as `run` makes one, but of as many founding groups as asked.
#[derive(Args, Clone)]
struct ArcArgs {
    #[command(flatten)]
    folders: Folders,
    /// World seed.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// World-generation preset id [default: the content's default].
    #[arg(long)]
    preset: Option<String>,
    /// Map side, cells.
    #[arg(long, default_value_t = 1024)]
    size: u32,
    /// Each founding band's size [default: the content's].
    #[arg(long, default_value_t = 0)]
    band: u32,
    /// Founding groups, placed together.
    #[arg(long, default_value_t = 1)]
    groups: u32,
    /// The founding groups know where the others camped.
    #[arg(long)]
    known: bool,
    /// Property regime id [default: the content's default].
    #[arg(long)]
    regime: Option<String>,
    /// Start id: techniques founders bring besides the people profile's, for example
    /// `core:start/kilns_and_copper` [default: none].
    #[arg(long)]
    start: Option<String>,
    /// How fast things are found out, 0.1 to 100 times the content's own pace; with `--load`, a
    /// change the observer makes to the loaded world [default: 1, or the loaded world's].
    #[arg(long, value_parser = parse_pace)]
    pace: Option<Pace>,
    /// Make the world with this identity (32 hex digits, as the header prints it) rather than a
    /// fresh one: the same seed, options, build and identity live the same life.
    #[arg(long)]
    identity: Option<String>,
    /// Live on from this save rather than make a world. What it counted before is not saved, so
    /// its figures cover the years lived here.
    #[arg(
        long,
        conflicts_with_all = ["seed", "preset", "size", "band", "groups", "known", "regime", "start", "identity"]
    )]
    load: Option<PathBuf>,
    /// Years to live.
    #[arg(long, default_value_t = 50)]
    years: u32,
    /// Years between rows.
    #[arg(long, default_value_t = civ_host::arc::EVERY, value_parser = clap::value_parser!(u32).range(1..))]
    every: u32,
    /// Live by the minute rather than by household as a skip does: far slower.
    #[arg(long)]
    detailed: bool,
    /// Print JSON, one object a line: the header, then each row as it comes.
    #[arg(long)]
    json: bool,
}

#[derive(Args, Clone, Default)]
struct Folders {
    /// The content folder [default: content/ found above the current directory].
    #[arg(long)]
    content: Option<PathBuf>,
    /// The saves folder [default: saves/ next to the content folder].
    #[arg(long)]
    saves: Option<PathBuf>,
}

#[derive(Args, Clone)]
struct ServeArgs {
    #[command(flatten)]
    folders: Folders,
    /// Port on 127.0.0.1 (0 picks a free one).
    #[arg(long, default_value_t = DEFAULT_PORT)]
    port: u16,
    /// The built web shell [default: web/dist next to the content folder].
    #[arg(long)]
    web: Option<PathBuf>,
    /// Open the observer in the default browser.
    #[arg(long)]
    open: bool,
    /// How notables choose their moves (ADR-0039 §3): by rule alone, by answers read back from
    /// a save, or by a model behind an OpenAI-compatible chat-completions endpoint, whose API
    /// key, if it needs one, is read from the environment variable TCE_LLM_KEY.
    #[arg(long, value_enum, default_value_t = DeliberatorArg::Rule)]
    deliberator: DeliberatorArg,
    /// The chat-completions endpoint for `--deliberator http`.
    #[arg(long, default_value = civ_host::deliberator::DEFAULT_URL)]
    llm_url: String,
    /// The model to name to the endpoint for `--deliberator http` [default: none named].
    #[arg(long, default_value = "")]
    llm_model: String,
    /// For `--deliberator recorded`: read answers from this save instead of each world's own.
    #[arg(long)]
    answers: Option<PathBuf>,
    /// Who may watch (ADR-0039 §6): this machine alone, or the local network too, which binds
    /// every interface and requires a session token.
    #[arg(long, value_enum, default_value_t = ViewersArg::Local)]
    viewers: ViewersArg,
    /// The session token the observer's address must carry (`?token=…`): letters, digits, `-`,
    /// `_`, `.` or `~`. With `--viewers lan` and none given, a random one is made and printed
    /// once, in the address.
    #[arg(long)]
    token: Option<String>,
}

/// `--viewers` (ADR-0039 §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum ViewersArg {
    /// This machine alone, on 127.0.0.1 (the default).
    Local,
    /// The local network too: every interface, with a token required.
    Lan,
}

/// `--deliberator`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum DeliberatorArg {
    /// Rules alone (the default).
    Rule,
    /// Answers read back from a save; rules where none was saved.
    Recorded,
    /// A model behind an OpenAI-compatible chat-completions endpoint.
    Http,
}

impl Default for ServeArgs {
    fn default() -> Self {
        ServeArgs {
            folders: Folders::default(),
            port: DEFAULT_PORT,
            web: None,
            open: false,
            deliberator: DeliberatorArg::Rule,
            llm_url: civ_host::deliberator::DEFAULT_URL.to_owned(),
            llm_model: String::new(),
            answers: None,
            viewers: ViewersArg::Local,
            token: None,
        }
    }
}

/// The session's deliberator from `serve`'s arguments, and a line saying what it is (never the
/// key).
fn deliberator_of(
    args: &ServeArgs,
    content: &civ_content::ContentRegistry,
) -> anyhow::Result<(DeliberatorSetting, String)> {
    Ok(match args.deliberator {
        DeliberatorArg::Rule => (DeliberatorSetting::Rule, "by rule".to_owned()),
        DeliberatorArg::Recorded => match &args.answers {
            None => (
                DeliberatorSetting::Recorded(None),
                "by the answers each world saved, else by rule".to_owned(),
            ),
            Some(path) => {
                let sim = civ_sim::persist::load(path, content)
                    .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
                let answers = sim.saved_answers().clone();
                let n = answers.answers.len();
                (
                    DeliberatorSetting::Recorded(Some(Arc::new(answers))),
                    format!(
                        "by the {n} answers saved in {}, else by rule",
                        path.display()
                    ),
                )
            }
        },
        DeliberatorArg::Http => {
            let provider = HttpProvider::new(
                &args.llm_url,
                &args.llm_model,
                HttpProvider::key_from_env(),
                civ_host::deliberator::DEADLINE,
                civ_host::deliberator::PER_HOUR,
            )
            .map_err(anyhow::Error::msg)?;
            let key = if provider.has_key() {
                "with the key from TCE_LLM_KEY"
            } else {
                "with no key"
            };
            let line = format!(
                "by the model at {} {key}, at most {} requests an hour, else by rule",
                args.llm_url,
                civ_host::deliberator::PER_HOUR
            );
            (DeliberatorSetting::Http(provider), line)
        }
    })
}

#[derive(Args)]
struct NewArgs {
    #[command(flatten)]
    folders: Folders,
    /// World-generation seed.
    #[arg(long)]
    seed: u64,
    /// World preset id [default: the content's default preset].
    #[arg(long)]
    preset: Option<String>,
    /// Cells per side: a multiple of 8 from 64 to 4096 (8 m cells).
    #[arg(long, default_value_t = civ_sim::DEFAULT_MAP_SIZE)]
    size: u32,
    /// World name.
    #[arg(long, default_value = "")]
    name: String,
    /// Days the founding band lives before the world is saved.
    #[arg(long, default_value_t = 0)]
    days: u32,
    /// Property regime id [default: the content's default].
    #[arg(long)]
    regime: Option<String>,
    /// Start id: techniques founders bring besides the people profile's, for example
    /// `core:start/kilns_and_copper` [default: none].
    #[arg(long)]
    start: Option<String>,
    /// Culture id of each founding group, the first band's first, comma-separated; an empty
    /// entry is a group drawn as the content does, for example `,core:culture/households_first`
    /// [default: none].
    #[arg(long, value_delimiter = ',')]
    cultures: Vec<String>,
    /// Founding band size [default: the content's].
    #[arg(long, default_value_t = 0)]
    band: u32,
    /// Families the observer sends to the village as it is founded, in groups of up to 20.
    #[arg(long, default_value_t = 0)]
    families: u32,
    /// A technique (by id) the observer introduces to the band's eldest grown founder as the
    /// world begins; repeat for more.
    #[arg(long)]
    introduce: Vec<String>,
    /// A neighbouring founding group of this many people (up to two); repeat for each.
    #[arg(long)]
    neighbour: Vec<u32>,
    /// The founding groups know where the others camped.
    #[arg(long)]
    known: bool,
    /// Make the world with this identity (32 hex digits, as `new` prints it) rather than a
    /// fresh one: the same seed and identity make the same world and live the same life.
    #[arg(long)]
    identity: Option<String>,
}

#[derive(Subcommand)]
enum SaveCommand {
    /// Print a save's header, sections and compatibility.
    Info(SaveArgs),
    /// Check every byte of a save and load its world.
    Verify(SaveArgs),
}

#[derive(Args)]
struct SaveArgs {
    #[command(flatten)]
    folders: Folders,
    /// The save file.
    file: PathBuf,
}

#[derive(Subcommand)]
enum ContentCommand {
    /// Validate the content packs.
    Validate {
        #[command(flatten)]
        folders: Folders,
        /// Print the report as JSON.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args)]
struct ConsistencyArgs {
    #[command(flatten)]
    folders: Folders,
    /// Only Detailed runs, to see the spread the tolerances are set from (PROJECT_PLAN §9).
    #[arg(long)]
    calibrate: bool,
    /// Runs at a time [default: the cores, at most four].
    #[arg(long)]
    threads: Option<usize>,
    /// Accelerated runs without leisure blocks: to see what the approximation changes, not the
    /// gate.
    #[arg(long)]
    without_leisure_blocks: bool,
    /// Accelerated runs without the household view: to see what the approximation changes, not
    /// the gate.
    #[arg(long)]
    without_household_view: bool,
    /// Accelerated runs that let every household's view go when goods move, not only the
    /// parties': to see what the approximation changes, not the gate.
    #[arg(long)]
    without_views_by_party: bool,
    /// Gate C (ADR-0032 §5): the compared runs live every settlement household-resolved, held to
    /// the same Detailed runs and tolerances.
    #[arg(long)]
    household: bool,
    /// Distinct household lives Gate C lives of each fixture [default: three].
    #[arg(long, requires = "household")]
    household_runs: Option<usize>,
    /// Also write the report as JSON to this file.
    #[arg(long)]
    json: Option<PathBuf>,
}

#[derive(Args)]
struct NotablesArgs {
    #[command(flatten)]
    folders: Folders,
    /// Only runs with the tier, to see the spread the tolerances are set from (PROJECT_PLAN §9).
    #[arg(long)]
    calibrate: bool,
    /// Runs at a time [default: the cores, at most four].
    #[arg(long)]
    threads: Option<usize>,
    /// Runs with the tier and without it from each fixture [default: ten; twelve when
    /// calibrating].
    #[arg(long)]
    runs: Option<usize>,
    /// Periodic participation on the runs with the tier: each member also weighs moves at one
    /// weekly review in every this many; 0 for none [default: a world's, four].
    #[arg(long, default_value_t = civ_agents::DEFAULT_PARTICIPATION_EVERY)]
    participation: u32,
    /// Also write the report as JSON to this file.
    #[arg(long)]
    json: Option<PathBuf>,
}

#[derive(Args)]
struct DashboardArgs {
    #[command(flatten)]
    folders: Folders,
    /// Cells per side of each world.
    #[arg(long, default_value_t = 1024)]
    size: u32,
    /// Years each world lives after its first month. The dashboard is fifty; fewer only for a
    /// quick look.
    #[arg(long, default_value_t = civ_host::dashboard::YEARS)]
    years: u32,
    /// Also write the report as JSON to this file.
    #[arg(long)]
    json: Option<PathBuf>,
    /// Keep each world's saves at every tenth year's end in this folder.
    #[arg(long)]
    keep_saves: Option<PathBuf>,
    /// Founding groups each world is made with, placed together (ADR-0018 §6); 1 is the
    /// dashboard of M3c to M4.
    #[arg(long, default_value_t = civ_host::dashboard::GROUPS)]
    groups: u32,
    /// Live only the world of this seed, as the whole dashboard lives it, and grade nothing:
    /// `dashboard-combine` grades the five worlds' JSON reports together.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=civ_host::dashboard::WORLDS))]
    only: Option<u64>,
    /// Make the worlds with this identity (32 hex digits, as each world's line prints it) rather
    /// than a fresh one: with `--only`, a world the dashboard printed lives again exactly.
    #[arg(long)]
    identity: Option<String>,
    /// With `--keep-saves`, also keep a save at the end of every year from this one, to read a
    /// world's last years with the chronicle example.
    #[arg(long)]
    keep_from: Option<u32>,
}

#[derive(Args)]
struct DashboardCombineArgs {
    /// The worlds' JSON reports, as `dashboard --only <seed> --json` wrote them: each of the
    /// seeds once.
    #[arg(required = true)]
    reports: Vec<PathBuf>,
    /// Also write the combined report as JSON to this file.
    #[arg(long)]
    json: Option<PathBuf>,
}

#[derive(Args)]
struct SmokeArgs {
    #[command(flatten)]
    folders: Folders,
    /// Cells per side of each world. Below 1024 (8 km), a coastal window can be mostly sea.
    #[arg(long, default_value_t = 1024)]
    size: u32,
    /// Seeds per preset.
    #[arg(long, default_value_t = 5)]
    seeds: u64,
    /// Years each world lives on after its first month, checked at every year's end (the M1
    /// sanity run: 10).
    #[arg(long, default_value_t = 0)]
    years: u32,
    /// Live only this world, `preset:seed` (e.g. `core:worldgen/ria_coast:3`), to see a failing
    /// one again.
    #[arg(long)]
    only: Option<String>,
    /// Make the worlds with this identity (32 hex digits, as a failing world prints it) rather
    /// than a fresh one: with `--only`, the failing world lives again exactly.
    #[arg(long)]
    identity: Option<String>,
}

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("civ_host=info,warn")),
        )
        .with_writer(std::io::stderr)
        // A closed terminal or a broken `| tee` must not turn every log line into a panic: the
        // fallback report of a failed write uses `eprintln!`, which panics when stderr is gone.
        .log_internal_errors(false)
        .init();
    let cli = Cli::parse();
    let result = match cli.command.unwrap_or(Command::Serve(ServeArgs::default())) {
        Command::Serve(args) => serve(args),
        Command::New(args) => new(args),
        Command::Save(SaveCommand::Info(args)) => save_info(args),
        Command::Save(SaveCommand::Verify(args)) => save_verify(args),
        Command::Content(ContentCommand::Validate { folders, json }) => {
            paths::locate(folders.content, None, None)
                .map(|layout| commands::content_validate(&layout.content, json))
        }
        Command::Smoke(args) => run_smoke(args),
        Command::Dashboard(args) => run_dashboard(args),
        Command::DashboardCombine(args) => combine_dashboard(args),
        Command::Consistency(args) => run_consistency(args),
        Command::Notables(args) => run_notables(args),
        Command::Run(args) => run_world(args),
        Command::Arc(args) => run_arc(args),
        Command::Weather(args) => weather(args),
        Command::Neighbours(args) => run_neighbours(args),
        Command::Twin(args) => run_twin(args),
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run_world(args: RunArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(args.folders.content, args.folders.saves, None)?;
    let content = commands::load_content(&layout.content)?;
    let options = civ_host::report::RunOptions {
        preset: args.preset,
        seed: args.seed,
        size: args.size,
        band: args.band,
        neighbours: Vec::new(),
        neighbours_known: false,
        years: args.years,
        regime: args.regime,
        start: args.start,
        cultures: args.cultures,
        families: args.families,
        introduce: args.introduce,
        identity: parse_identity(args.identity.as_deref())?,
        load: args.load,
        save_at: args.save_at,
        saves: layout.saves,
    };
    civ_host::report::run(&content, &options, &mut std::io::stdout().lock())?;
    Ok(ExitCode::SUCCESS)
}

/// A pace of finding given as a number of times, to a thousandth.
fn parse_pace(text: &str) -> Result<Pace, String> {
    let times: f64 = text.parse().map_err(|_| "not a number".to_owned())?;
    let thousandths = (times * 1000.0).round();
    // Out of range, below nought or not a number: a u32 it is not, and none is refused.
    let asked = thousandths.clamp(0.0, f64::from(u32::MAX)) as u32;
    Pace::new(asked).ok_or_else(|| Pace::refusal(asked))
}

fn run_arc(args: ArcArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(args.folders.content, None, None)?;
    let content = commands::load_content(&layout.content)?;
    let options = civ_host::arc::ArcOptions {
        preset: args.preset,
        seed: args.seed,
        size: args.size,
        band: args.band,
        groups: args.groups,
        known: args.known,
        regime: args.regime,
        start: args.start,
        pace: args.pace,
        identity: parse_identity(args.identity.as_deref())?,
        load: args.load,
        years: args.years,
        every: args.every,
        detailed: args.detailed,
        json: args.json,
    };
    civ_host::arc::run(&content, &options, &mut std::io::stdout().lock())?;
    Ok(ExitCode::SUCCESS)
}

fn run_neighbours(args: NeighboursArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(args.folders.content, None, None)?;
    let content = commands::load_content(&layout.content)?;
    let options = civ_host::neighbours::NeighboursOptions {
        preset: args.preset,
        seed: args.seed,
        size: args.size,
        groups: args.groups,
        known: !args.unknown,
        years: args.years,
        wave_year: args.wave_year,
        wave_households: args.wave_households,
        wave_days: args.wave_days,
        wave_months: args.wave_months,
        keep_saves: args.keep_saves,
    };
    let outcome = civ_host::neighbours::run(&content, &options, &mut std::io::stdout().lock())?;
    Ok(if outcome.failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn run_twin(args: TwinArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(args.folders.content, None, None)?;
    let content = commands::load_content(&layout.content)?;
    let options = civ_host::twin::TwinOptions {
        save: args.load,
        years: args.years,
    };
    let outcome = civ_host::twin::run(&content, &options, &mut std::io::stdout().lock())?;
    Ok(if outcome.failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn weather(args: WeatherArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(args.folders.content, args.folders.saves, None)?;
    let content = commands::load_content(&layout.content)?;
    let options = civ_host::weather::WeatherOptions {
        preset: args.preset,
        seed: args.seed,
        years: args.years,
    };
    civ_host::weather::run(&content, &options, &mut std::io::stdout().lock())?;
    Ok(ExitCode::SUCCESS)
}

fn serve(args: ServeArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(
        args.folders.content.clone(),
        args.folders.saves.clone(),
        args.web.clone(),
    )?;
    let content = Arc::new(commands::load_content(&layout.content)?);
    std::fs::create_dir_all(&layout.saves)
        .with_context(|| format!("could not create {}", layout.saves.display()))?;
    let (deliberator, deliberates) = deliberator_of(&args, &content)?;
    let lan = args.viewers == ViewersArg::Lan;
    let token = match &args.token {
        Some(token) => Some(checked_token(token)?),
        None if lan => Some(random_token()?),
        None => None,
    };
    let bind = if lan {
        Ipv4Addr::UNSPECIFIED
    } else {
        Ipv4Addr::LOCALHOST
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        let listener = tokio::net::TcpListener::bind((bind, args.port))
            .await
            .with_context(|| {
                format!(
                    "port {} on {bind} is not available (is another civ-host running? choose \
                     another with --port)",
                    args.port
                )
            })?;
        let addr = listener.local_addr()?;
        let previous = SessionMarker::left_behind(&layout.saves);
        let mut config = EngineConfig::new(Arc::clone(&content), layout.saves.clone());
        config.deliberator = deliberator;
        let engine = engine::start(config, previous).context("the engine could not start")?;
        let app = server::router(
            engine.channels.clone(),
            protocol::welcome_payload(&content),
            layout.web.clone(),
            server::Access {
                token: token.clone(),
                lan,
            },
        );
        let port = addr.port();
        // The token is printed here alone, in the address (ADR-0039 §6).
        let url = match &token {
            Some(token) => format!("http://127.0.0.1:{port}/?token={token}"),
            None => format!("http://127.0.0.1:{port}/"),
        };
        println!("The Civilization Engine is running at {url} (Ctrl+C to stop)");
        if lan {
            let at = lan_address().map_or_else(
                || "this machine's address".to_owned(),
                |ip| format!("http://{ip}:{port}/"),
            );
            println!(
                "  viewers: the local network may watch at {at} with the same ?token=; this \
                 machine's first page drives"
            );
        }
        println!("  saves: {}", layout.saves.display());
        println!("  notables choose {deliberates}");
        match &layout.web {
            Some(web) => println!("  web shell: {}", web.display()),
            None => println!("  web shell: not built (the page explains how to build it)"),
        }
        if args.open {
            open_browser(&url);
        }
        let served = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .with_graceful_shutdown(shutdown_signal())
        .await;
        // The terminal may be gone by now (a closed window, a killed `| tee`), and `println!`
        // panics then. Nothing may stop the save.
        let _ = writeln!(
            std::io::stdout(),
            "Stopping: the world is saved if it changed."
        );
        tokio::task::spawn_blocking(move || engine.shutdown()).await?;
        served?;
        Ok(ExitCode::SUCCESS)
    })
}

/// Resolves when the host should stop: Ctrl+C; on Unix also SIGTERM, and SIGHUP from a closed
/// terminal; on Windows also Ctrl+Break, closing the console window, logging off or shutting
/// down. Windows gives a closing console a few seconds, which is enough to save the world and
/// remove the session marker.
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match (
            signal(SignalKind::terminate()),
            signal(SignalKind::hangup()),
        ) {
            (Ok(mut term), Ok(mut hangup)) => {
                tokio::select! {
                    _ = term.recv() => {},
                    _ = hangup.recv() => {},
                }
            }
            _ => std::future::pending::<()>().await,
        }
    };
    #[cfg(windows)]
    let terminate = async {
        use tokio::signal::windows;
        match (
            windows::ctrl_break(),
            windows::ctrl_close(),
            windows::ctrl_logoff(),
            windows::ctrl_shutdown(),
        ) {
            (Ok(mut brk), Ok(mut close), Ok(mut logoff), Ok(mut shutdown)) => {
                tokio::select! {
                    _ = brk.recv() => {},
                    _ = close.recv() => {},
                    _ = logoff.recv() => {},
                    _ = shutdown.recv() => {},
                }
            }
            _ => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(any(unix, windows)))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    let opened = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let opened = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let opened = std::process::Command::new("xdg-open").arg(url).spawn();
    if let Err(e) = opened {
        eprintln!("could not open a browser ({e}); open the address above yourself");
    }
}

/// A session token as given to `--token`: one that passes through an address unchanged.
fn checked_token(token: &str) -> anyhow::Result<String> {
    let fits = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~');
    if token.is_empty() || !token.chars().all(fits) {
        anyhow::bail!("--token takes letters, digits, '-', '_', '.' or '~' only");
    }
    Ok(token.to_owned())
}

/// A fresh session token: 128 bits from the operating system, as hex (as the kernel's panel
/// server makes its own, ADR-0005 §6).
fn random_token() -> anyhow::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("no random token: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// This machine's address on the local network, as the route out of it would use; `None` when
/// it has none. Nothing is sent.
fn lan_address() -> Option<std::net::IpAddr> {
    let socket = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_unspecified() && !ip.is_loopback()).then_some(ip)
}

/// A world identity from `--identity`'s 32 hex digits, or none when it was not given.
fn parse_identity(hex: Option<&str>) -> anyhow::Result<Option<[u8; 16]>> {
    let Some(hex) = hex else {
        return Ok(None);
    };
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2).unwrap_or("x"), 16))
        .collect::<Result<_, _>>()?;
    let id = <[u8; 16]>::try_from(bytes)
        .map_err(|_| anyhow::anyhow!("--identity takes 32 hex digits, not {hex}"))?;
    Ok(Some(id))
}

fn new(args: NewArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(args.folders.content, args.folders.saves, None)?;
    let content = commands::load_content(&layout.content)?;
    commands::new_world(
        &content,
        &layout.saves,
        &commands::NewOptions {
            seed: args.seed,
            preset: args.preset,
            size: args.size,
            name: args.name,
            days: args.days,
            regime: args.regime,
            start: args.start,
            cultures: args.cultures,
            band: args.band,
            families: args.families,
            introduce: args.introduce,
            neighbours: args.neighbour,
            neighbours_known: args.known,
            identity: parse_identity(args.identity.as_deref())?,
        },
    )?;
    Ok(ExitCode::SUCCESS)
}

fn save_info(args: SaveArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(args.folders.content, args.folders.saves, None)?;
    let content = commands::load_content(&layout.content)?;
    commands::save_info(&args.file, &content)?;
    Ok(ExitCode::SUCCESS)
}

fn save_verify(args: SaveArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(args.folders.content, args.folders.saves, None)?;
    let content = commands::load_content(&layout.content)?;
    Ok(commands::save_verify(&args.file, &content))
}

fn run_notables(args: NotablesArgs) -> anyhow::Result<ExitCode> {
    use civ_host::{consistency, notables};
    let layout = paths::locate(args.folders.content, None, None)?;
    let content = commands::load_content(&layout.content)?;
    let threads = args.threads.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map_or(1, std::num::NonZero::get)
            .min(4)
    });
    let runs = args.runs.filter(|&r| r > 0).unwrap_or(if args.calibrate {
        notables::CALIBRATION_RUNS
    } else {
        notables::RUNS
    });
    println!(
        "The notables' gate (ADR-0014 §4): {} fixture worlds at {}² cells, each lived its first \
         month by the minute and saved; from each, {runs} runs {} at Max to the end of year {}, \
         each with its own tie-break stream, on {threads} threads",
        consistency::FIXTURES.len(),
        consistency::SIZE,
        if args.calibrate {
            "with the tier only (calibration)"
        } else {
            "with the notables' tier and as many with every adult deliberating"
        },
        notables::LAST_YEAR,
    );
    let dir = tempfile::tempdir().map_err(|e| anyhow::anyhow!("no temporary folder: {e}"))?;
    let report = notables::run_gate(
        &content,
        notables::NotablesOptions {
            calibrate: args.calibrate,
            runs,
            participation: args.participation,
        },
        dir.path(),
        threads,
    )
    .map_err(|e| anyhow::anyhow!(e))?;
    notables::print(&report);
    if let Some(path) = &args.json {
        let json = serde_json::to_string_pretty(&report)?;
        std::fs::write(path, json)
            .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", path.display()))?;
    }
    Ok(if report.passed() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn run_consistency(args: ConsistencyArgs) -> anyhow::Result<ExitCode> {
    use civ_host::consistency;
    let layout = paths::locate(args.folders.content, None, None)?;
    let content = commands::load_content(&layout.content)?;
    let threads = args.threads.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map_or(1, std::num::NonZero::get)
            .min(4)
    });
    let runs = if args.calibrate {
        consistency::CALIBRATION_RUNS
    } else {
        consistency::RUNS
    };
    let household_runs = args
        .household_runs
        .filter(|&r| r > 0)
        .unwrap_or(consistency::HOUSEHOLD_RUNS);
    println!(
        "{} (ADR-0011 §5, ADR-0032 §5): {} fixture worlds at {}² cells, each lived by the minute to 1 \
         January of year {} and saved; from each, {runs} runs {} of that year, each with its own \
         tie-break stream, on {threads} threads",
        if args.household { "Gate C" } else { "Gate B" },
        consistency::FIXTURES.len(),
        consistency::SIZE,
        consistency::RUN_YEAR,
        if args.calibrate {
            "in Detailed mode only (calibration)".to_owned()
        } else if args.household {
            format!(
                "in Detailed mode and {household_runs} distinct household-resolved lives (the first \
                 day Accelerated)"
            )
        } else {
            "in each mode".to_owned()
        },
    );
    let dir = tempfile::tempdir().map_err(|e| anyhow::anyhow!("no temporary folder: {e}"))?;
    let report = consistency::run_gate(
        &content,
        consistency::ConsistencyOptions {
            calibrate: args.calibrate,
            approximations: civ_sim::Approximations {
                leisure_blocks: !args.without_leisure_blocks,
                household_view: !args.without_household_view,
                views_by_party: !args.without_views_by_party,
            },
            household: args.household,
            household_runs,
        },
        dir.path(),
        threads,
    )
    .map_err(|e| anyhow::anyhow!(e))?;
    consistency::print(&report);
    if let Some(path) = &args.json {
        let json = serde_json::to_string_pretty(&report)?;
        std::fs::write(path, json)
            .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", path.display()))?;
    }
    Ok(if report.passed() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// The dashboard's opening lines: what it lives, and the header of its worlds' lines.
fn dashboard_intro(worlds: &str, size: u32, years: u32) {
    use civ_host::dashboard;
    println!(
        "Sanity dashboard (plan §4.7): {worlds} of {} at {size}² cells, each its first month by \
         the minute and then {years} years a day at a time at Max, checked at every year's end",
        dashboard::PRESET,
    );
    if years < dashboard::YEARS {
        println!(
            "only {years} of the dashboard's {} years: a quick look, not the dashboard",
            dashboard::YEARS
        );
    }
    println!("{}", dashboard::header());
}

/// Writes the report as JSON to `path`, if given.
fn write_json(
    path: Option<&std::path::Path>,
    report: &impl serde::Serialize,
) -> anyhow::Result<()> {
    if let Some(path) = path {
        let json = serde_json::to_string_pretty(report)?;
        std::fs::write(path, json)
            .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", path.display()))?;
    }
    Ok(())
}

/// The dashboard's closing lines, its rows graded, and how it exits.
fn dashboard_verdict(report: &civ_host::dashboard::Dashboard) -> ExitCode {
    use civ_host::dashboard;
    println!("{}", dashboard::format_rows(&report.rows));
    let verdict = if report.passed() { "passed" } else { "FAILED" };
    println!(
        "{}; the dashboard {verdict} in {:.0} s",
        report.summary(),
        report.seconds
    );
    if report.passed() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_dashboard(args: DashboardArgs) -> anyhow::Result<ExitCode> {
    use civ_host::dashboard;
    let identity = parse_identity(args.identity.as_deref())?;
    let layout = paths::locate(args.folders.content, None, None)?;
    let content = commands::load_content(&layout.content)?;
    if let Some(seed) = args.only {
        println!(
            "only world {seed}: a look at one world, not the dashboard; none of its rows is graded"
        );
    }
    let worlds = args.only.map_or_else(
        || format!("{} worlds", dashboard::WORLDS),
        |seed| format!("world {seed} of the {}, lived alone,", dashboard::WORLDS),
    );
    dashboard_intro(&worlds, args.size, args.years);
    let report = dashboard::run(
        &content,
        dashboard::DashboardOptions {
            size: args.size,
            years: args.years,
            groups: args.groups,
            only: args.only,
            identity,
            keep_from: args.keep_from,
        },
        args.keep_saves.as_deref(),
        &|world| println!("{}", dashboard::format_world(world)),
    );
    // Printed before the JSON is written: a path that cannot be written must not lose the grades
    // of a run of many hours.
    let code = if let Some(seed) = args.only {
        // One world grades no row: `dashboard-combine` grades the five together.
        let passed = report.passed();
        println!(
            "world {seed} {} its checks in {:.0} s; no row is graded for one world alone: \
             `dashboard-combine` grades the {} worlds' reports together",
            if passed { "passed" } else { "FAILED" },
            report.seconds,
            dashboard::WORLDS
        );
        if passed {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    } else {
        dashboard_verdict(&report)
    };
    write_json(args.json.as_deref(), &report)?;
    Ok(code)
}

fn combine_dashboard(args: DashboardCombineArgs) -> anyhow::Result<ExitCode> {
    use civ_host::dashboard;
    let mut parts = Vec::new();
    for path in &args.reports {
        let text = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("cannot read {}: {e}", path.display()))?;
        let part: dashboard::Part = serde_json::from_str(&text)
            .map_err(|e| anyhow::anyhow!("{} is not a dashboard's report: {e}", path.display()))?;
        parts.push(part);
    }
    let report = dashboard::combine(parts).map_err(|e| anyhow::anyhow!(e))?;
    dashboard_intro(
        &format!("{} worlds, each lived alone,", dashboard::WORLDS),
        report.size,
        report.years,
    );
    for world in &report.worlds {
        println!("{}", dashboard::format_world(world));
    }
    let code = dashboard_verdict(&report);
    write_json(args.json.as_deref(), &report)?;
    Ok(code)
}

fn run_smoke(args: SmokeArgs) -> anyhow::Result<ExitCode> {
    let layout = paths::locate(args.folders.content, None, None)?;
    let content = commands::load_content(&layout.content)?;
    println!(
        "Smoke seeds: {} preset(s) × {} seed(s) at {}² cells; thresholds: relief ≥ {} m, land ≥ \
         {:.0}%, gentle land ≥ {:.0}%, rivers ≥ {} km, exact save round trip, {} days of the \
         founding band",
        content.presets.len(),
        args.seeds,
        args.size,
        smoke::MIN_RELIEF_M,
        smoke::MIN_NOT_OCEAN * 100.0,
        smoke::MIN_GENTLE * 100.0,
        smoke::MIN_RIVER_KM,
        smoke::DAYS
    );
    if args.years > 0 {
        println!(
            "then {} years, checked at each year's end: nobody stuck, no population or land \
             problems, every good accounted for, at most {}× the founders, ≥ {:.0}% of households roofed from year 2, a \
             first trail in year 1, land claims that fit the regime, no field lost, wealth measures in range, the \
             techniques every founder brings known by ≥ {:.0}% of those old enough; at least half the bands keep {} \
             people. The worlds take the content's {} property regimes in turn. Each \
             economy is graded at the end (red fails): food stocks after the harvest, grain asked before it against \
             after, the Gini of goods from year {} (amber below {}), and workshop sizes (gray below {} workshops)",
            args.years,
            smoke::MAX_GROWTH,
            smoke::MIN_ROOFED * 100.0,
            smoke::MIN_UPBRINGING * 100.0,
            smoke::MIN_ALIVE,
            content.catalog.regimes.len(),
            civ_host::economy::GINI_FROM_YEAR,
            civ_host::economy::LOW_GINI,
            civ_host::economy::MIN_WORKSHOPS
        );
    }
    let only = match &args.only {
        None => None,
        Some(o) => {
            let (preset, seed) = o
                .rsplit_once(':')
                .ok_or_else(|| anyhow::anyhow!("--only takes preset:seed, not {o}"))?;
            let seed: u64 = seed.parse()?;
            let i = content
                .presets
                .iter()
                .position(|p| p.id == preset)
                .ok_or_else(|| anyhow::anyhow!("no preset {preset}"))?;
            Some((i, seed))
        }
    };
    let identity = parse_identity(args.identity.as_deref())?;
    println!("{}", smoke::header());
    let results = smoke::run(
        &content,
        smoke::SmokeOptions {
            size: args.size,
            seeds: args.seeds,
            years: args.years,
            only,
            identity,
        },
        &|result| println!("{}", smoke::format_result(result)),
    );
    let failed = results.iter().filter(|r| !r.failures.is_empty()).count();
    if let Some(summary) = smoke::economy_summary(&results) {
        println!("{summary}");
    }
    if !smoke::enough_alive(&results) {
        let long: Vec<_> = results.iter().filter_map(|r| r.living).collect();
        let alive = long.iter().filter(|&&n| n >= smoke::MIN_ALIVE).count();
        println!(
            "only {alive} of {} bands still live where they settled after {} years: FAILED",
            long.len(),
            args.years
        );
        return Ok(ExitCode::FAILURE);
    }
    if failed == 0 {
        println!("all {} smoke worlds passed", results.len());
        Ok(ExitCode::SUCCESS)
    } else {
        println!("{failed} of {} smoke worlds FAILED", results.len());
        Ok(ExitCode::FAILURE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewers_stay_on_this_machine_unless_the_network_is_asked_for() {
        let Ok(Cli {
            command: Some(Command::Serve(args)),
        }) = Cli::try_parse_from(["civ-host", "serve"])
        else {
            panic!("serve parses");
        };
        assert_eq!(args.viewers, ViewersArg::Local);
        assert_eq!(args.token, None);
        assert_eq!(ServeArgs::default().viewers, ViewersArg::Local);
        let Ok(Cli {
            command: Some(Command::Serve(args)),
        }) = Cli::try_parse_from(["civ-host", "serve", "--viewers", "lan"])
        else {
            panic!("serve --viewers lan parses");
        };
        assert_eq!(args.viewers, ViewersArg::Lan);
    }

    #[test]
    fn tokens_pass_through_an_address_unchanged() {
        assert!(checked_token("0123abcd-_.~XYZ").is_ok());
        for bad in ["", "a b", "a&b", "a=b", "é"] {
            assert!(checked_token(bad).is_err(), "{bad}");
        }
        let token = random_token().expect("random");
        assert_eq!(token.len(), 32);
        assert!(checked_token(&token).is_ok());
        assert_ne!(token, random_token().expect("random"));
    }
}
