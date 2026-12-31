//! Saving and loading worlds (ADR-0002).
//!
//! A save is one `commons-persist` generation in the world's own directory,
//! `<saves>/<world-slug>-<id8>/g##########-<kind>.tcesave`. Its sections are FlatBuffers tables
//! from `civ-schema/schema/tce_save.fbs`, all at encoding version [`SECTION_VERSION`]:
//!
//! | Section | Chunks | Holds |
//! |---|---|---|
//! | `meta` | 1 | name, seed, preset, generation parameters, map size, climate |
//! | `clock` | 1 | time, speed, pause, scheduler and permanent-id state |
//! | `content` | 1 | fingerprint and packs of the content the state was produced with |
//! | `hydro` | 1 | lakes, river reaches, inflows from beyond the map |
//! | `r-elev`, `r-recv`, `r-water`, `r-lake` | one per 512² tile | the authoritative rasters |
//! | `land`, `settle`, `people`, `houses`, `history`, `receipts`, `events`, `fields`, `plots`, `builds`, `wear`, `market`, `firms` | 1 each | land and people (see [`agents`]) |
//!
//! The world id, the snapshot's own id and its parent live in the container header. Drainage area,
//! the walking grid and the people's indexes are derived and rebuilt on load.
//!
//! **Schema versions.** Version 2 (M1) added the land and people sections; version 3 replaced
//! food counted in kilocalories with goods; version 4 added fields; version 5 added plots and
//! buildings; version 6 added couples, pregnancies and unions; version 7 worn ground; version 8
//! families the observer sends; version 9 tools and skills; version 10 offers and markets;
//! version 11 firms. A
//! version-1 save (M0) is migrated as it loads: its land is classified and grown from the loaded
//! content, exactly as for a new world, and it has no people yet, which is a valid world
//! (ADR-0003 §4). Later versions are migrated as [`agents`] describes. A migrated world is
//! written at the current version the next time it is saved.
//!
//! Loading refuses, never repairs. A file that is incomplete or corrupt, comes from another engine
//! or an unknown schema version, or describes a world that breaks its invariants is not loaded. A
//! world saved with different content still loads; the difference is reported.

use std::fmt;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

use std::sync::Arc;

use civ_agents::{AgentEvent, Population};
use civ_content::ContentRegistry;
use civ_core::{IdAllocator, Scheduler, SimTime};
use civ_land::Land;
use civ_schema::flatbuffers::{self, FlatBufferBuilder, InvalidFlatbuffer};
use civ_schema::{SAVE_ENGINE_TAG, SAVE_SCHEMA_VERSION, save};
use civ_world::{Climate, Inflow, Lake, RiverReach, Terminus, WorldMap};
use commons_persist::{
    Compression, LABEL_LEN, Limits, LoadCheck, PersistError, Published, SaveDir, SaveKind,
    SectionData, SectionTag, SnapshotInfo, SnapshotReader,
};

use crate::{
    ContentStamp, MAX_PACED_SPEED, PHASE_AGENT, Rules, SPEED_MAX, Sim, SimEvent, WorldMeta,
};

pub mod agents;

/// The schema version of M0 saves, which have no land or people sections.
pub const SCHEMA_V1: u32 = 1;
/// The schema version of M1 slice A saves, which count food in kilocalories (see [`agents`]).
pub const SCHEMA_V2: u32 = 2;
/// The schema version of M1 slice B saves, which have goods but no fields (see [`agents`]).
pub const SCHEMA_V3: u32 = 3;
/// The schema version of M1 slice C saves, which have fields but no plots or buildings (see
/// [`agents`]).
pub const SCHEMA_V4: u32 = 4;
/// The schema version of M1 slice D saves, which have buildings but no couples or pregnancies
/// (see [`agents`]).
pub const SCHEMA_V5: u32 = 5;
/// The schema version of M1 slice E saves, which have couples but no worn ground (see
/// [`agents`]).
pub const SCHEMA_V6: u32 = 6;
/// The schema version of M1 slice F saves, which have worn ground and no families sent by the
/// observer (see [`agents`]).
pub const SCHEMA_V7: u32 = 7;
/// The schema version of M1 slice G saves, with families the observer sent and no tools or
/// skills (see [`agents`]).
pub const SCHEMA_V8: u32 = 8;
/// The schema version of M3a slice H saves, with tools and skills and no markets (see
/// [`agents`]).
pub const SCHEMA_V9: u32 = 9;
/// The schema version of M3a slice I saves, with markets and no firms (see [`agents`]).
pub const SCHEMA_V10: u32 = 10;
/// The schema version of M3a slice J saves, with firms and no property regime: every field held
/// by the household that works it (see [`agents`]).
pub const SCHEMA_V11: u32 = 11;
/// The schema version of M3a slice K and L saves, with property regimes and no knowledge: people
/// knew everything the content described (see [`agents`]).
pub const SCHEMA_V12: u32 = 12;
/// The schema version of M3b slice M saves: knowledge carried by people, before anyone tried
/// toward a technique (see [`agents`]).
pub const SCHEMA_V13: u32 = 13;
/// The schema version of M3b slice N saves: trying toward techniques and finds, before frame
/// buildings and plots for stores and workshops (see [`agents`]).
pub const SCHEMA_V14: u32 = 14;
/// The schema version of M3b slice O's first two steps: frame buildings, before workshops named
/// their firms (see [`agents`]).
pub const SCHEMA_V15: u32 = 15;
/// The schema version of M3b slice O's third step: workshops that name their firms, before
/// buildings had a condition (see [`agents`]).
pub const SCHEMA_V16: u32 = 16;
/// The schema version of M3b slice P's first two steps: buildings with a condition, before
/// settlements remembered what they had seen of each technique's buildings (see [`agents`]).
pub const SCHEMA_V17: u32 = 17;
/// The schema version of M3b slice P's third step: settlements' trust in their buildings, before
/// deposits were bodies in the ground (see [`agents`]).
pub const SCHEMA_V18: u32 = 18;
/// The schema version of M3b slice Q's first step: deposits, before earthworks (see [`agents`]).
pub const SCHEMA_V19: u32 = 19;
/// The schema version of M3b slice Q's second step: levelled plots, before pits (see [`agents`]).
pub const SCHEMA_V20: u32 = 20;
/// The schema version of M3b slice Q's third step: pits and spoil heaps, before taste in
/// building (see [`agents`]).
pub const SCHEMA_V21: u32 = 21;
/// The schema version of M3b slice R: taste in building, before worn ground was kept exactly with
/// its routing view (see [`agents`]).
pub const SCHEMA_V22: u32 = 22;
/// The schema version of M3c slice S: worn ground kept exactly, before weather (see [`agents`]).
pub const SCHEMA_V23: u32 = 23;
/// The schema version of M3c slice U's first steps: weather, before the chronicle noted what
/// stood out in it (see [`agents`]).
pub const SCHEMA_V24: u32 = 24;
/// The schema version of M3c slice U complete: the weather in the chronicle, before soils (see
/// [`agents`]).
pub const SCHEMA_V25: u32 = 25;
/// The schema version of M3c slice V's first steps: soils, before middens (see [`agents`]).
pub const SCHEMA_V26: u32 = 26;
/// The schema version of M3c complete: middens, before ties between people (see [`agents`]).
pub const SCHEMA_V27: u32 = 27;
/// The schema version of M4a slice Y: ties between people, before polities (see [`agents`]).
pub const SCHEMA_V28: u32 = 28;
/// The schema version of M4a slice Z's first steps: polities, before laws that name anyone (see
/// [`agents`]).
pub const SCHEMA_V29: u32 = 29;
/// The schema version of M4a slice Z's last steps: laws that name someone, before takings (see
/// [`agents`]).
pub const SCHEMA_V30: u32 = 30;
/// The schema version of M4b slice AA: takings and what was seen, before laws against them (see
/// [`agents`]).
pub const SCHEMA_V31: u32 = 31;
/// The schema version of M4b slice AB: cases and their decision, before the watch (see
/// [`agents`]).
pub const SCHEMA_V32: u32 = 32;
/// The schema version of M4b slice AC: the watch, before incidents said where a taker's household
/// stood by food (see [`agents`]).
pub const SCHEMA_V33: u32 = 33;
/// The schema version of M4b slice AD: curfews and where a taker stood by food, before word and
/// grievances (see [`agents`]).
pub const SCHEMA_V34: u32 = 34;
/// The schema version of M4c slice AE: word of mouth and grievances, before the custom could be
/// amended (see [`agents`]).
pub const SCHEMA_V35: u32 = 35;
/// The schema version of M4c slice AF: amendments of the custom, before opinion (see
/// [`agents`]).
pub const SCHEMA_V36: u32 = 36;
/// The schema version of M4c slice AG's first step: opinion, before norms (see [`agents`]).
pub const SCHEMA_V37: u32 = 37;
/// The schema version of M4c slice AG's second step: norms, before values (see [`agents`]).
pub const SCHEMA_V38: u32 = 38;
/// The schema version of M4c slice AG's third step: values, before ideologies (see [`agents`]).
pub const SCHEMA_V39: u32 = 39;
/// The schema version of M4c slice AG's fourth step: ideologies, before factions (see
/// [`agents`]).
pub const SCHEMA_V40: u32 = 40;
/// The schema version of M4c slice AH's first step: factions, before petitions (see [`agents`]).
pub const SCHEMA_V41: u32 = 41;
/// The schema version of M4c slice AH's second step: petitions, before refusals (see
/// [`agents`]).
pub const SCHEMA_V42: u32 = 42;
/// The schema version of M4c slice AH's third step: refusals, before revolts (see [`agents`]).
pub const SCHEMA_V43: u32 = 43;
/// The schema version of M4c slice AI's first step: revolts, before repeals at a founding (see
/// [`agents`]).
pub const SCHEMA_V44: u32 = 44;
/// The schema version of M4c slice AI's second step: founding, before coups (see [`agents`]).
pub const SCHEMA_V45: u32 = 45;
/// The schema version of M4c slice AI's third step: coups, before force (see [`agents`]).
pub const SCHEMA_V46: u32 = 46;
/// The schema version of M4c slice AI's fourth step: force, before the observer's interventions
/// (see [`agents`]).
pub const SCHEMA_V47: u32 = 47;
/// The schema version of M4c slice AJ's first step: whispers and ideologies told of, before
/// agitators, blessings and curses (see [`agents`]).
pub const SCHEMA_V48: u32 = 48;
/// The schema version of M4c slice AJ's second step: agitators, blessings and curses, before
/// several settlements (see [`agents`]).
pub const SCHEMA_V49: u32 = 49;
/// The schema version of M5a slice AK: several settlements, before the places households know
/// (see [`agents`]).
pub const SCHEMA_V50: u32 = 50;
/// The schema version of M5a slice AM, step one: the places households know, before visits and
/// the contacts between settlements (see [`agents`]).
pub const SCHEMA_V51: u32 = 51;
/// The schema version of M5a slice AM, step two: visits and marriages between settlements,
/// before households moved between them (see [`agents`]).
pub const SCHEMA_V52: u32 = 52;
/// The schema version of M5a slice AN, step one: households moving between settlements, before
/// migration waves (see [`agents`]).
pub const SCHEMA_V53: u32 = 53;
/// The schema version of M5a slice AN, step two: migration waves, before coalitions to found
/// settlements (see [`agents`]).
pub const SCHEMA_V54: u32 = 54;
/// The schema version of M5a slice AO: coalitions to found settlements, before price reports
/// and purchases between settlements (see [`agents`]).
pub const SCHEMA_V55: u32 = 55;
/// The schema version of M5b slice AP: price reports and purchases between settlements, before
/// the convergence record (see [`agents`]).
pub const SCHEMA_V56: u32 = 56;
/// The schema version of M5b slice AQ, step one: the convergence record, before errands to
/// fetch goods to sell at home (see [`agents`]).
pub const SCHEMA_V57: u32 = 57;
/// The schema version of M5b slice AQ, step two: errands to fetch goods to sell at home, before
/// buildings seen in other settlements (see [`agents`]).
pub const SCHEMA_V58: u32 = 58;
/// The schema version of M5b slice AR, step one: buildings seen in other settlements, before
/// techniques seen there and the settlements a technique's arrival and loss concern (see
/// [`agents`]).
pub const SCHEMA_V59: u32 = 59;
/// The schema version of M5b slice AR, step two: techniques seen in other settlements and the
/// settlements an arrival or a loss concerns, before settlements' founding ways (see [`agents`]).
pub const SCHEMA_V60: u32 = 60;
/// The schema version of M5b slice AR, step three: settlements' founding ways, before the places
/// people work and the claims laws make on them (see [`agents`]).
pub const SCHEMA_V61: u32 = 61;
/// The schema version of M5c slice AT, step one: the places people work and claims on them,
/// before who did the work and people's views of other polities (see [`agents`]).
pub const SCHEMA_V62: u32 = 62;
/// The schema version of M5c slice AT, step two: who did the work and people's views of other
/// polities, before the claims households heard of (see [`agents`]).
pub const SCHEMA_V63: u32 = 63;
/// The schema version of M5c slice AU, step one: the claims households heard of, before
/// agreements between polities (see [`agents`]).
pub const SCHEMA_V64: u32 = 64;
/// The schema version of M5c slice AU, step two: agreements between polities, before what views
/// of another polity added to stances on them (see [`agents`]).
pub const SCHEMA_V65: u32 = 65;
/// The schema version of M5c slice AU, step three: what views of another polity added to stances
/// on them, before the goods agreements move and the payments owed under them (see [`agents`]).
pub const SCHEMA_V66: u32 = 66;
/// The schema version of M5c slice AV: the goods agreements move and the payments owed under
/// them, before crossings over water (see [`agents`]).
pub const SCHEMA_V67: u32 = 67;
/// The schema version of M5c slice AW, step one: crossings over water, before the streams
/// households wade and the crossings they build (see [`agents`]).
pub const SCHEMA_V68: u32 = 68;
/// The schema version of M5c slice AW, step two: the streams households wade and the crossings
/// they build, before the crossings polities build (see [`agents`]).
pub const SCHEMA_V69: u32 = 69;
/// The schema version of M5c slice AW, step three: the crossings polities build, before the room
/// to work on a crossing was kept (see [`agents`]).
pub const SCHEMA_V70: u32 = 70;
/// The schema version of M5c slice AX: the room to work on a crossing, before water under the
/// ground (see [`agents`]).
pub const SCHEMA_V71: u32 = 71;
/// The schema version of M6a slice AY, step one: water under the ground, before sources people
/// choose (see [`agents`]).
pub const SCHEMA_V72: u32 = 72;
/// The schema version of M6a slice AY, step two: sources people choose and the water they use,
/// before wells (see [`agents`]).
pub const SCHEMA_V73: u32 = 73;
/// The schema version of M6a slice AY, step three: wells, before infections (see [`agents`]).
pub const SCHEMA_V74: u32 = 74;
/// The schema version of M6a slice AZ, step one: infections, before what people shed moved
/// through the ground and water (see [`agents`]).
pub const SCHEMA_V75: u32 = 75;
/// The schema version of M6a slice AZ, step two: what people shed, before care (see
/// [`agents`]).
pub const SCHEMA_V76: u32 = 76;
/// The schema version of M6a slice AZ, step three: care given the ill, before claims that a
/// household had sickness (see [`agents`]).
pub const SCHEMA_V77: u32 = 77;
/// The schema version of M6a slice BA, step one: claims that a household had sickness, before
/// suspicions and the households seen drawing water (see [`agents`]).
pub const SCHEMA_V78: u32 = 78;
/// The schema version of M6a slice BA, step two: suspicions, before the chronicle told them
/// (see [`agents`]).
pub const SCHEMA_V79: u32 = 79;
/// The schema version of M6a slice BA, step three's first part: the chronicle's suspicions,
/// before wells had lids (see [`agents`]).
pub const SCHEMA_V80: u32 = 80;
/// The schema version of M6a slice BA, step three's second part: wells' lids, before a law could
/// close a source of water (see [`agents`]).
pub const SCHEMA_V81: u32 = 81;
/// The schema version of M6a slice BA, step four's first part: laws closing a source, before
/// wells dug together and households' walks to water (see [`agents`]).
pub const SCHEMA_V82: u32 = 82;
/// The schema version of M6a slice BA, step four's second part: wells dug together, before the
/// observer's drought (see [`agents`]).
pub const SCHEMA_V83: u32 = 83;
/// The schema version of M6a slice BA, step five: the observer's drought, before infections kept
/// the household they began in (see [`agents`]).
pub const SCHEMA_V84: u32 = 84;
/// The schema version of M6a slice BB, step one: infections keep the household they began in,
/// before places remembered the days worked there exactly (see [`agents`]).
pub const SCHEMA_V85: u32 = 85;
/// The schema version of M6a slice BB, step three: places remember the days worked there
/// exactly, before the weather kept a daily wind and the fuel's dryness (see [`agents`]).
pub const SCHEMA_V86: u32 = 86;
/// The schema version of M6b slice BC, step one: the weather's wind and dryness, before fires
/// (see [`agents`]).
pub const SCHEMA_V87: u32 = 87;
/// The schema version of M6b slice BC: a building's fire, before fires from the fires people use
/// (see [`agents`]).
pub const SCHEMA_V88: u32 = 88;
/// The schema version of M6b slice BD, step one: fires from the fires people use, put out at
/// once or catching, before escapes grew and people noticed (see [`agents`]).
pub const SCHEMA_V89: u32 = 89;
/// The schema version of M6b slice BD, step two: escapes that grow and who knew of each fire,
/// before people carried water to one (see [`agents`]).
pub const SCHEMA_V90: u32 = 90;
/// The schema version of M6b slice BD, step three: water carried to a fire, before roofs were
/// stripped and goods carried out (see [`agents`]).
pub const SCHEMA_V91: u32 = 91;
/// The schema version of M6b slice BD, step four: roofs stripped and goods carried out of a
/// fire's way, before floods and storms (see [`agents`]).
pub const SCHEMA_V92: u32 = 92;
/// Floods and storms, before fire caution was persisted.
pub const SCHEMA_V93: u32 = 93;
/// Fire caution before active observer runoff was persisted.
pub const SCHEMA_V94: u32 = 94;
/// Active observer runoff before hazard provenance and physical storm evaluations.
pub const SCHEMA_V95: u32 = 95;
/// Hazard provenance before calendar-month fire summaries.
pub const SCHEMA_V96: u32 = 96;
/// Monthly fire summaries before saved demolition work and crew records.
pub const SCHEMA_V97: u32 = 97;
/// Demolition before named found-burning accounts.
pub const SCHEMA_V98: u32 = 98;
/// Dated fire accounts, before linear bank records.
pub const SCHEMA_V99: u32 = 99;
/// Bank geometry before its explicit washed-soil account.
pub const SCHEMA_V100: u32 = 100;
/// Washed-soil accounts, before households' flood losses and banks built by law.
pub const SCHEMA_V101: u32 = 101;
/// Households' flood losses and banks built by law, before bank piping and told failures.
pub const SCHEMA_V102: u32 = 102;
/// Bank piping damage and told failures, before mending banks.
pub const SCHEMA_V103: u32 = 103;
/// Mended banks and keeping laws, before irrigation ditches.
pub const SCHEMA_V104: u32 = 104;
/// Irrigation ditches, before households dig them.
pub const SCHEMA_V105: u32 = 105;
/// Households dig ditches, before they remember fires.
pub const SCHEMA_V106: u32 = 106;
/// Households remember fires, before they remember buildings that gave way.
pub const SCHEMA_V107: u32 = 107;
/// Households remember buildings that gave way, before takings cross the boundary.
pub const SCHEMA_V108: u32 = 108;
/// Takings cross the boundary, before bands.
pub const SCHEMA_V109: u32 = 109;
/// Bands and encounters, before claims of raids and bands seen.
pub const SCHEMA_V110: u32 = 110;
/// Claims of raids and bands seen, before bands and raiding by law.
pub const SCHEMA_V111: u32 = 111;
/// Bands and raiding by law, before enclosures.
pub const SCHEMA_V112: u32 = 112;
/// Enclosures on the walking grid, before palisades raised by law.
pub const SCHEMA_V113: u32 = 113;
/// Palisades raised by law, before gates kept and posts rotting.
pub const SCHEMA_V114: u32 = 114;
/// Gates kept and posts rotting, before bands camp by a shut line.
pub const SCHEMA_V115: u32 = 115;
/// Bands that camp by a shut line, before words against raiding in agreements.
pub const SCHEMA_V116: u32 = 116;
/// Words against raiding in agreements, before a polity holds several settlements.
pub const SCHEMA_V117: u32 = 117;
/// A polity over several settlements, before bands holding a settlement and the annex law.
pub const SCHEMA_V118: u32 = 118;
/// Bands holding a settlement and the annex law, before office laws held for a term.
pub const SCHEMA_V119: u32 = 119;
/// Office laws held for a term, before councils and their elections.
pub const SCHEMA_V120: u32 = 120;
/// Councils and their elections, before candidates' positions and faction slates.
pub const SCHEMA_V121: u32 = 121;
/// Candidates' positions and faction slates, before seats shared among settlements.
pub const SCHEMA_V122: u32 = 122;
/// Seats shared among settlements, before electoral alliances.
pub const SCHEMA_V123: u32 = 123;
/// Electoral alliances, before forums.
pub const SCHEMA_V124: u32 = 124;
/// Forums, before precedent.
pub const SCHEMA_V125: u32 = 125;
/// Precedent, before limits and review.
pub const SCHEMA_V126: u32 = 126;
/// Limits and review, before trade laws (issue code 20).
pub const SCHEMA_V127: u32 = 127;
/// Trade laws, before organizations by stake.
pub const SCHEMA_V128: u32 = 128;
/// Organizations by stake, before privileges.
pub const SCHEMA_V129: u32 = 129;
/// Privileges, before the keeper's diversion.
pub const SCHEMA_V130: u32 = 130;
/// The keeper's diversion, the collector and patron gifts, before closed bodies.
pub const SCHEMA_V131: u32 = 131;
/// Closed bodies, before loans.
pub const SCHEMA_V132: u32 = 132;
/// Loans, before pledges and answers at the due day.
pub const SCHEMA_V133: u32 = 133;
/// Pledges and answers at the due day, before debts heard.
pub const SCHEMA_V134: u32 = 134;
/// Debts heard, before coin.
pub const SCHEMA_V135: u32 = 135;
/// Coin, before the mint.
pub const SCHEMA_V136: u32 = 136;
/// The mint, before pay for common work.
pub const SCHEMA_V137: u32 = 137;
/// Pay for common work, before the chronicle of coin struck.
pub const SCHEMA_V138: u32 = 138;
/// The chronicle of coin struck, before ways.
pub const SCHEMA_V139: u32 = 139;
/// Ways, before bottlenecks for walkers.
pub const SCHEMA_V140: u32 = 140;
/// Bottlenecks for walkers, before boats.
pub const SCHEMA_V141: u32 = 141;
/// Boats, before goods in transit by boat.
pub const SCHEMA_V142: u32 = 142;
/// Goods in transit by boat, before boats being made.
pub const SCHEMA_V143: u32 = 143;
/// Boats being made, before carts.
pub const SCHEMA_V144: u32 = 144;
/// Carts, before carts being made.
pub const SCHEMA_V145: u32 = 145;
/// Carts being made, before carts meeting by clearance.
pub const SCHEMA_V146: u32 = 146;
/// Carts meeting by clearance, before households' losses on ways.
pub const SCHEMA_V147: u32 = 147;
/// Losses on ways, before passing places.
pub const SCHEMA_V148: u32 = 148;
/// Passing places a household makes, before a polity's.
pub const SCHEMA_V149: u32 = 149;
/// A polity's passing places, before losses to worn trail.
pub const SCHEMA_V150: u32 = 150;
/// Losses to worn trail, before travel measured.
pub const SCHEMA_V151: u32 = 151;
/// Travel measured, before households held their days of travel.
pub const SCHEMA_V152: u32 = 152;
/// Households' days of travel, before where people go from home.
pub const SCHEMA_V153: u32 = 153;
/// Where people go from home, before plots kept why they were chosen.
pub const SCHEMA_V154: u32 = 154;
/// Plots' receipts, before polities kept their plans and what they saw of their ground.
pub const SCHEMA_V155: u32 = 155;
/// Polities' plans, before they kept the buildings begun on ground a plan reserves.
pub const SCHEMA_V156: u32 = 156;
/// Polities' encroachments, before plots kept the parcels of plans they were given.
pub const SCHEMA_V157: u32 = 157;
/// Plots' parcels, before fields kept the plan that reserved them and plans the fields whose
/// holders refused their pay.
pub const SCHEMA_V158: u32 = 158;
/// Fields' reservations, before encroachments kept who saw them and cases the buildings plans
/// are brought for.
pub const SCHEMA_V159: u32 = 159;
/// Encroachments' witnesses and cases' buildings, before plans' bundles took buildings down or let
/// them stand for a yearly payment.
pub const SCHEMA_V160: u32 = 160;
/// Plans' bundles that took buildings down or let them stand, before the ground was shaken.
pub const SCHEMA_V161: u32 = 161;
/// The ground shaken, before households remembered the storeys and ties of a building that gave
/// way.
pub const SCHEMA_V162: u32 = 162;
/// Households' storeys and ties of what gave way, before polities measured their losses.
pub const SCHEMA_V163: u32 = 163;
/// Polities' measured losses, before buildings kept the polity that raised them.
pub const SCHEMA_V164: u32 = 164;
/// Buildings a polity raised and its storehouse, before rain kept people from gatherings in the
/// open and halls were raised.
pub const SCHEMA_V165: u32 = 165;
/// Halls and rain's toll on gatherings in the open, before watch towers and fires seen late.
pub const SCHEMA_V166: u32 = 166;
/// Watch towers and fires seen late, before a building raised together kept its dates.
pub const SCHEMA_V167: u32 = 167;
/// A building raised together kept its dates, before taste and founding ways had a front.
pub const SCHEMA_V168: u32 = 168;
/// Taste and founding ways with a front, before the observer forced the climate.
pub const SCHEMA_V169: u32 = 169;
/// The observer's forcings on the climate, before households kept batches.
pub const SCHEMA_V170: u32 = 170;
/// Households kept batches, before workshops did.
pub const SCHEMA_V171: u32 = 171;
/// Workshops kept batches, before water-power installations.
pub const SCHEMA_V172: u32 = 172;
/// Water-power installations, before households counted what they ground for a mill.
pub const SCHEMA_V173: u32 = 173;
/// Households counted what they ground for a mill, before pits held water.
pub const SCHEMA_V174: u32 = 174;
/// Pits held water, before engines pumped them.
pub const SCHEMA_V175: u32 = 175;
/// Engines pumped pits, before pits tallied the hours bailed at them.
pub const SCHEMA_V176: u32 = 176;
/// Pits tallied the hours bailed at them, before works rang a bell.
pub const SCHEMA_V177: u32 = 177;
/// Works rang a bell, before the world remembered its first lamp lit.
pub const SCHEMA_V178: u32 = 178;
/// The world remembered its first lamp lit, before ways kept their track.
pub const SCHEMA_V179: u32 = 179;
/// Ways kept their track, before wagons.
pub const SCHEMA_V180: u32 = 180;
/// Wagons stood on their lines, before train runs.
pub const SCHEMA_V181: u32 = 181;
/// Train runs, before they pulled wagons.
pub const SCHEMA_V182: u32 = 182;
/// Runs pulled wagons, before lines had stations and timetables.
pub const SCHEMA_V183: u32 = 183;
/// Lines had stations and timetables, before rides and fares.
pub const SCHEMA_V184: u32 = 184;
/// Rides and fares, before gas mains.
pub const SCHEMA_V185: u32 = 185;
/// Gas mains, before they were laid by work.
pub const SCHEMA_V186: u32 = 186;
/// Gas mains laid by work, before their works reckoned what they repay.
pub const SCHEMA_V187: u32 = 187;
/// Gas mains reckoned, before street lamps.
pub const SCHEMA_V188: u32 = 188;
/// Street lamps, before calls for carers.
pub const SCHEMA_V189: u32 = 189;
/// Calls for carers, before who tended the ill was kept for births.
pub const SCHEMA_V190: u32 = 190;
/// Who tended the ill kept for births, before calls to attend a birth.
pub const SCHEMA_V191: u32 = 191;
/// Calls to attend a birth, before enrolments to learn from another household.
pub const SCHEMA_V192: u32 = 192;
/// Enrolments to learn from another household, before households untaught were kept for a
/// school.
pub const SCHEMA_V193: u32 = 193;
/// Households untaught kept for a school, before written records of techniques.
pub const SCHEMA_V194: u32 = 194;
/// Written records, before the building each is kept in.
pub const SCHEMA_V195: u32 = 195;
/// Where each written record is kept, before deaths in unknowing paid care.
pub const SCHEMA_V196: u32 = 196;
/// Deaths in unknowing paid care, before the day's company kept for a disease passing by it.
pub const SCHEMA_V197: u32 = 197;
/// The day's company kept, before calls to inoculate.
pub const SCHEMA_V198: u32 = 198;
/// Calls to inoculate, before those vaccinated.
pub const SCHEMA_V199: u32 = 199;
/// Those vaccinated, before who vaccinated them.
pub const SCHEMA_V200: u32 = 200;
/// Who vaccinated them, before deaths of contagion as an issue.
pub const SCHEMA_V201: u32 = 201;
/// Deaths of contagion as an issue, before the registers of the sick.
pub const SCHEMA_V202: u32 = 202;
/// The registers of the sick, before homes seen on a round in them.
pub const SCHEMA_V203: u32 = 203;
/// Homes seen on a round, before middens carried from the water.
pub const SCHEMA_V204: u32 = 204;
/// Middens carried from the water, before severe days untended and sickhouses.
pub const SCHEMA_V205: u32 = 205;
/// Severe days untended, before those lying in sickhouses.
pub const SCHEMA_V206: u32 = 206;
/// Those lying in sickhouses, before the midnight table of what money is worth.
pub const SCHEMA_V207: u32 = 207;
/// The midnight table of what money is worth, before goods kept for others.
pub const SCHEMA_V208: u32 = 208;
/// Goods kept for others, before receipts written for them.
pub const SCHEMA_V209: u32 = 209;
/// Receipts written for goods kept, before notes.
pub const SCHEMA_V210: u32 = 210;
/// Notes, before keepers lent in them.
pub const SCHEMA_V211: u32 = 211;
/// Keepers lending in notes, before runs and suspension.
pub const SCHEMA_V212: u32 = 212;
/// Runs and suspension, before refused notes heard as debts.
pub const SCHEMA_V213: u32 = 213;
/// Refused notes heard as debts, before the store's notes and work unpaid.
pub const SCHEMA_V214: u32 = 214;
/// A store's notes issued and taken for dues, before its notes refused were an issue.
pub const SCHEMA_V215: u32 = 215;
/// The store's notes refused an issue, before false notes were made.
pub const SCHEMA_V216: u32 = 216;
/// False notes made, before they were told apart.
pub const SCHEMA_V217: u32 = 217;
/// False notes told apart, before their finders were kept.
pub const SCHEMA_V218: u32 = 218;
/// False notes' finders kept, before the wire (M11a: the `wires` section).
pub const SCHEMA_V219: u32 = 219;
/// The wire saved with the land (M11a part 3b), before the giving-up brief's slice 1.
pub const SCHEMA_V220: u32 = 220;
/// The giving-up brief's slice 1, before each purchase between settlements was kept with the deal
/// its buyer had open at home (the price convergence row measured at the purchase).
pub const SCHEMA_V221: u32 = 221;
/// Each purchase between settlements kept with the deal its buyer had open at home, before the
/// ferry brief's stage 1 recorded crossings wanted (schema 225).
pub const SCHEMA_V222: u32 = 222;
/// The ferry brief's stage 1 (crossings wanted), before the fixed-wage candidate's agreements
/// (schema 226).
pub const SCHEMA_V225: u32 = 225;
/// The fixed-wage candidate's agreements, before a world kept the start it was created with
/// (schema 227, brief `start-technology.md`): every save of 226 and earlier was made without a
/// start, and loads as a world whose founders brought the people profile's alone.
pub const SCHEMA_V226: u32 = 226;
/// The start a world was created with (brief `start-technology.md`), before a world kept the
/// founding groups created under a culture prior (schema 228, brief `culture-priors.md`): every
/// save of 227 and earlier was made without one, and loads as a world whose groups drew as the
/// content does.
pub const SCHEMA_V227: u32 = 227;
/// The founding groups' culture priors (brief `culture-priors.md`), before a share sown when the
/// sowing window closed was kept (schema 229, brief `partial-sowing.md`): every field of a save of
/// 228 and earlier was sown whole or not at all, and loads so.
pub const SCHEMA_V228: u32 = 228;
/// A share sown when the sowing window closed kept (brief `partial-sowing.md`), before the
/// crowding calculation's two slots of an impression (schema 230, brief
/// `destination-crowding-calculation.md`): every impression of a place a save of 229 and earlier
/// holds is in one slot, seen or told, with what its hosts could spare and the homes it counted
/// unknown; a told one loads into the told slot, dated as it was.
pub const SCHEMA_V229: u32 = 229;
/// The crowding calculation's two slots of an impression (brief
/// `destination-crowding-calculation.md`), before boats were held by the member whose plan uses
/// them (schema 231, the ferry brief §7.5): a save of 230 or earlier gains the holds its people's
/// plans imply (§7.8, question 9).
pub const SCHEMA_V230: u32 = 230;
/// Boats held by the member whose plan uses them (the ferry brief §7.5), before a sewer's day kept
/// the kilograms its worn walls let out (schema 232, research 12-11 §1): every sewer of a save of
/// 231 and earlier let none out, and loads so.
pub const SCHEMA_V231: u32 = 231;
/// A sewer's day's leaked kilograms (research 12-11 §1), before the rows people and households
/// stand in were kept (schema 234, `docs/briefs/live-scale.md` L03): a save of 232 or earlier
/// fills the rows in id order, as builds before 234 loaded every save.
pub const SCHEMA_V232: u32 = 232;
/// The rows people and households stand in kept, before a world counted the deposit rules that had
/// laid down their bodies in it (schema 235, B18): a save of 234 or earlier gains on loading the
/// bodies of each rule with keyed ids that has none in it.
pub const SCHEMA_V234: u32 = 234;
/// The deposit rules laid counted, before a day's work of each holder's drives was kept (schema
/// 236, B17): a save of 235 or earlier loads as if they had given nothing on its day.
pub const SCHEMA_V235: u32 = 235;
/// A day's work of the drives kept, before households kept what their life went to and a world its
/// pace of finding (schema 237, slice B06): a save of 236 or earlier begins its tallies afresh and
/// goes on at a pace of one.
pub const SCHEMA_V236: u32 = 236;
/// Households' tallies and the pace of finding kept, before a field could change crop and each
/// harvest it remembers kept the crop it was of (schema 240, slice B20b): every harvest of a save
/// of 237 or earlier was of its field's own crop, and loads so.
pub const SCHEMA_V237: u32 = 237;
/// Each harvest a field remembers of the crop it was of, before laws and elections long over kept
/// counts in place of the names no rule asks for (schema 241, slice L10): a save of 240 or earlier
/// holds them all, and lets them go at its first yearly sweep, not on loading.
pub const SCHEMA_V240: u32 = 240;
/// Laws and elections long over kept as counts, before a day lived by household could be spread
/// over the clock (schema 242, `docs/briefs/live-scale.md` L06): the days of a save of 241 or
/// earlier were lived whole at their midnights, and it loads with none under way.
pub const SCHEMA_V241: u32 = 241;
/// The day under way kept as far as it is lived, before what a place has practised of a craft was
/// kept (schema 243, slice B14a): no place of a save of 242 or earlier has practised anything yet.
pub const SCHEMA_V242: u32 = 242;
/// What a place has practised of a craft kept, before a world could be made from a labelled scenario
/// (schema 244, slice B10): no world of a save of 243 or earlier was.
pub const SCHEMA_V243: u32 = 243;

/// Schema numbers this build does not read.
#[derive(Clone, Copy, Debug)]
pub struct Claimed(&'static [std::ops::RangeInclusive<u32>]);

impl Claimed {
    /// Whether `version` is one of them.
    pub fn contains(&self, version: &u32) -> bool {
        self.0.iter().any(|r| r.contains(version))
    }
}

impl IntoIterator for Claimed {
    type Item = u32;
    type IntoIter = std::iter::Flatten<
        std::iter::Cloned<std::slice::Iter<'static, std::ops::RangeInclusive<u32>>>,
    >;

    /// Each of them, in order.
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter().cloned().flatten()
    }
}

/// Schema numbers claimed on 2026-12-16 by partial sowing and the crowding calculation before they
/// were renumbered (partial sowing is 229 here, the crowding calculation 230 and the ferry's hold
/// 231), and 233, which iron ore in the ground was built as and never released with (it is 235
/// here), and 238 and 239, taken on 2026-12-30 by work on branches of their own, whose saves hold
/// what this build cannot read: a save of one is refused, never guessed at. Whoever joins such a
/// branch gives its number a decoder and takes it from here. Every number past
/// [`SAVE_SCHEMA_VERSION`] is refused too.
pub const SCHEMA_CLAIMED_ELSEWHERE: Claimed = Claimed(&[223..=224, 233..=233, 238..=239]);

/// Section: identity and provenance.
pub const SECTION_META: SectionTag = SectionTag::new("meta");
/// Section: clock and counters.
pub const SECTION_CLOCK: SectionTag = SectionTag::new("clock");
/// Section: the content the state was produced with.
pub const SECTION_CONTENT: SectionTag = SectionTag::new("content");
/// Section: lakes, reaches and inflows.
pub const SECTION_HYDRO: SectionTag = SectionTag::new("hydro");
/// Section: bed elevation tiles (f32).
pub const SECTION_ELEVATION: SectionTag = SectionTag::new("r-elev");
/// Section: receiver-code tiles (u8).
pub const SECTION_RECEIVERS: SectionTag = SectionTag::new("r-recv");
/// Section: water-class tiles (u8).
pub const SECTION_WATER: SectionTag = SectionTag::new("r-water");
/// Section: lake-id tiles (u32).
pub const SECTION_LAKE_ID: SectionTag = SectionTag::new("r-lake");

/// Encoding version of every section this build writes and reads.
pub const SECTION_VERSION: u32 = 1;
/// Raster tile side, in cells: an elevation tile is 1 MiB.
pub const TILE_CELLS: u32 = 512;
/// Largest map side a save may declare, in cells.
const MAX_SIDE: u32 = civ_world::MAX_CELLS;

/// Raster sections: tag, layer and bytes per sample.
const RASTERS: [(SectionTag, save::Layer, usize); 4] = [
    (SECTION_ELEVATION, save::Layer::Elevation, 4),
    (SECTION_RECEIVERS, save::Layer::Receivers, 1),
    (SECTION_WATER, save::Layer::Water, 1),
    (SECTION_LAKE_ID, save::Layer::LakeId, 4),
];

/// Why a save was not loaded.
#[derive(Debug)]
pub enum LoadError {
    /// The container is unreadable, incomplete or corrupt.
    Container(PersistError),
    /// The file comes from another engine, or uses a schema this build cannot read.
    Incompatible(String),
    /// A section is missing or malformed, or disagrees with another.
    Malformed(String),
    /// The world it holds breaks the world's invariants.
    Invalid(Vec<String>),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Container(e) => write!(f, "the save cannot be read: {e}"),
            LoadError::Incompatible(why) => write!(f, "the save is incompatible: {why}"),
            LoadError::Malformed(why) => write!(f, "the save is damaged: {why}"),
            LoadError::Invalid(problems) => write!(
                f,
                "the save holds an inconsistent world ({} problem(s)): {}",
                problems.len(),
                problems
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<PersistError> for LoadError {
    fn from(e: PersistError) -> Self {
        LoadError::Container(e)
    }
}

/// What the save browser shows about a file. Read from the header and the `meta` section only;
/// the rest of the file is verified when it is loaded.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveSummary {
    /// Where the file is.
    pub path: PathBuf,
    /// Its size.
    pub file_len: u64,
    /// The header, when it could be read.
    pub info: Option<SnapshotInfo>,
    /// The world's name, when the `meta` section could be read.
    pub world_name: String,
    /// What the world says of itself where it was made from a labelled scenario (slice B10), when
    /// the `meta` section could be read.
    pub scenario_mark: Option<&'static str>,
    /// This build can load it (as far as the header and `meta` tell).
    pub compatible: bool,
    /// It was written with different content than is loaded now.
    pub content_changed: bool,
    /// Why it is not compatible, or a remark about it; empty when there is nothing to say.
    pub note: String,
}

/// Cuts a label to what a save header holds: control characters become spaces, and the text is
/// trimmed and cut to [`LABEL_LEN`] bytes.
pub fn clean_label(label: &str) -> String {
    let mut out = String::new();
    for c in label.trim().chars() {
        let c = if c.is_control() { ' ' } else { c };
        if out.len() + c.len_utf8() > LABEL_LEN {
            break;
        }
        out.push(c);
    }
    out.trim_end().to_owned()
}

/// Directory name for a world's saves: a slug of its name and the first 8 hex digits of its id,
/// for example `old-river-valley-3f9a12c0`.
pub fn world_dir_name(meta: &WorldMeta) -> String {
    let mut slug = String::new();
    for c in meta.name.chars() {
        if slug.len() >= 32 {
            break;
        }
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    let slug = if slug.is_empty() { "world" } else { slug };
    format!("{slug}-{}", &meta.world_id_hex()[..8])
}

/// Writes `sim` as a new generation in `dir` and records it as the state's last snapshot.
/// Publishing reads the written file back before it takes a save's name, so a file that fails
/// its check is never kept and what stood there before still stands. A world part way through an
/// instant ([`Sim::may_be_saved`]) is refused, since the boundaries still due there are not saved
/// and would never be lived; but not a crash save, which is kept to be looked at.
pub fn save(
    sim: &mut Sim,
    dir: &SaveDir,
    kind: SaveKind,
    label: &str,
) -> Result<Published, PersistError> {
    save_past(sim, dir, kind, label, None)
}

fn save_past(
    sim: &mut Sim,
    dir: &SaveDir,
    kind: SaveKind,
    label: &str,
    loads: Option<LoadCheck<'_>>,
) -> Result<Published, PersistError> {
    if kind != SaveKind::Crash && !sim.may_be_saved() {
        return Err(PersistError::Io(std::io::Error::other(
            "the clock stands part way through a minute; the world can be saved once that minute \
             is lived",
        )));
    }
    let mut info = SnapshotInfo::new(SAVE_ENGINE_TAG, SAVE_SCHEMA_VERSION, sim.meta.world_id);
    info.snapshot_id = commons_persist::random_id()?;
    info.parent_id = sim.last_snapshot;
    info.created_unix_ms = commons_persist::now_unix_ms();
    info.sim_time = sim.now().minutes();
    info.content_fingerprint = sim.content.fingerprint;
    info.label = clean_label(label);
    let sections = encode_sections(sim);
    let published = match loads {
        Some(loads) => dir.publish_checked(kind, &mut info, &sections, loads)?,
        None => dir.publish(kind, &mut info, &sections)?,
    };
    sim.last_snapshot = Some(info.snapshot_id);
    sim.generation = info.generation;
    sim.dirty = false;
    Ok(published)
}

/// What of `sim`'s land and people no sound world has ([`Sim::problems`]).
pub(crate) fn problems(sim: &Sim) -> Vec<String> {
    let next_id = sim.ids.peek_next();
    agents::world_problems(&sim.land, &sim.people, &sim.rules, &sim.map, next_id)
}

/// [`save`], but never one this build could not load back: such a world is refused in words
/// ([`PersistError::Refused`]), nothing takes a save's name, and those already in `dir` stay as
/// they are. It is what the host keeps a running world by; `save` itself writes whatever it is
/// given, for diagnosis and for tests of refusals.
///
/// The world is asked every time what a load asks of it last ([`Sim::problems`]), which costs
/// little. Loading the file back whole, which alone shows that every section decodes, costs a
/// pause that grows with the world, so it is done when `prove` asks for it or that first question
/// finds fault; the load's answer is the one that counts.
pub fn save_loadable(
    sim: &mut Sim,
    dir: &SaveDir,
    kind: SaveKind,
    label: &str,
    content: &ContentRegistry,
    prove: bool,
) -> Result<Published, PersistError> {
    let loads =
        |path: &Path| unless_it_panics(|| load(path, content).map(drop).map_err(|e| e.to_string()));
    let sound = || {
        let none = sim.problems().is_empty();
        none.then_some(()).ok_or_else(String::new)
    };
    if prove || unless_it_panics(sound).is_err() {
        save_past(sim, dir, kind, label, Some(&loads))
    } else {
        save_past(sim, dir, kind, label, None)
    }
}

/// What `asked` says of a save, a panic counting as a refusal: a world bad enough to make the
/// loader panic is one that would not load, and must not take the running world down with it.
fn unless_it_panics(asked: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(asked)).unwrap_or_else(|panic| {
        let said = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied());
        Err(format!(
            "loading it panicked: {}",
            said.unwrap_or("no reason given")
        ))
    })
}

/// Every section of a save of `sim`, in file order.
pub fn encode_sections(sim: &Sim) -> Vec<SectionData> {
    let map = &sim.map;
    let mut sections = vec![
        section(SECTION_META, 0, encode_meta(sim)),
        section(SECTION_CLOCK, 0, encode_clock(sim)),
        section(SECTION_CONTENT, 0, encode_content(&sim.content)),
        section(SECTION_HYDRO, 0, encode_hydro(map)),
    ];
    for (tag, layer, _) in RASTERS {
        for (index, tile) in tiles(map.width, map.height).enumerate() {
            sections.push(section(tag, index as u32, encode_tile(map, layer, tile)));
        }
    }
    sections.extend(agents::encode(sim));
    sections
}

/// Loads a save, verifying all of it. The world comes back exactly as saved, including whether
/// its clock was running; deciding to pause it is the caller's business.
pub fn load(path: &Path, content: &ContentRegistry) -> Result<Sim, LoadError> {
    let mut reader = SnapshotReader::open_file(path, Limits::default())?;
    check_compatible(reader.info())?;
    reader.verify_body()?;
    let info = reader.info().clone();

    let meta_bytes = single_chunk(&mut reader, SECTION_META)?;
    let meta = section_root::<save::Meta>(&meta_bytes).map_err(|e| unreadable(SECTION_META, &e))?;
    let (width, height) = (meta.width(), meta.height());
    if !(1..=MAX_SIDE).contains(&width) || !(1..=MAX_SIDE).contains(&height) {
        return Err(LoadError::Malformed(format!(
            "the map is {width}×{height} cells; sides must be 1 to {MAX_SIDE}"
        )));
    }
    let world_meta = WorldMeta {
        world_id: info.world_id,
        name: meta.world_name().unwrap_or_default().to_owned(),
        seed: meta.seed(),
        preset_id: meta.preset_id().unwrap_or_default().to_owned(),
        generator_version: meta.generator_version(),
        created_unix_ms: meta.created_unix_ms(),
        params: meta
            .params()
            .map(|params| {
                params
                    .iter()
                    .map(|p| (p.name().unwrap_or_default().to_owned(), p.value()))
                    .collect()
            })
            .unwrap_or_default(),
        regime_id: meta.regime_id().unwrap_or_default().to_owned(),
        start_id: saved_start(&meta, info.schema_version).to_owned(),
        cultures: saved_cultures(&meta, info.schema_version)?,
        equipped: meta.equipped(),
    };
    // A start the loaded content does not have is refused, never replaced by the people
    // profile's founders in silence (the owner's decisions of 2026-12-10, item 10).
    let start = match world_meta.start_id.as_str() {
        "" => None,
        id => Some(
            content
                .start(id)
                .ok_or_else(|| LoadError::Incompatible(missing_start(id)))?,
        ),
    };
    // So is a culture prior it lacks (brief `culture-priors.md`): never founders drawn otherwise.
    let mut priors = Vec::with_capacity(world_meta.cultures.len());
    for (settlement, id) in &world_meta.cultures {
        let culture = content
            .culture(id)
            .ok_or_else(|| LoadError::Incompatible(missing_culture(id)))?;
        priors.push((*settlement, culture.prior.clone()));
    }
    let climate = Climate {
        precipitation_mm_per_yr: meta.precipitation_mm_per_yr(),
        evapotranspiration_mm_per_yr: meta.evapotranspiration_mm_per_yr(),
        lake_evaporation_mm_per_yr: meta.lake_evaporation_mm_per_yr(),
    };
    let (cell_size_m, sea_level_m) = (meta.cell_size_m(), meta.sea_level_m());
    let finding_pace = saved_pace(&meta)?;

    let clock_bytes = single_chunk(&mut reader, SECTION_CLOCK)?;
    let clock =
        section_root::<save::Clock>(&clock_bytes).map_err(|e| unreadable(SECTION_CLOCK, &e))?;
    if clock.minute() != info.sim_time {
        return Err(LoadError::Malformed(
            "the header's time disagrees with the clock section".to_owned(),
        ));
    }
    let tiebreak = clock
        .tiebreak_state()
        .filter(|v| v.len() == 4)
        .map(|v| [v.get(0), v.get(1), v.get(2), v.get(3)])
        .ok_or_else(|| LoadError::Malformed("the scheduler state is missing".to_owned()))?;
    let (clock_minute, scheduler_seq, paused) =
        (clock.minute(), clock.scheduler_seq(), clock.paused());
    let next_permanent_id = clock.next_permanent_id();
    let speed = clock.speed();
    if speed.is_nan() || speed <= 0.0 {
        return Err(LoadError::Malformed(format!(
            "the clock speed {speed} is invalid"
        )));
    }
    // A speed is a setting, not world state: a save from a build with other speeds still loads.
    let speed = if speed == SPEED_MAX {
        speed
    } else {
        speed.clamp(1.0, MAX_PACED_SPEED)
    };

    let content_bytes = single_chunk(&mut reader, SECTION_CONTENT)?;
    let saved_content = section_root::<save::Content>(&content_bytes)
        .map_err(|e| unreadable(SECTION_CONTENT, &e))?;
    let saved_fingerprint: [u8; 32] = saved_content
        .fingerprint()
        .and_then(|v| v.bytes().try_into().ok())
        .ok_or_else(|| LoadError::Malformed("the content fingerprint is missing".to_owned()))?;
    if saved_fingerprint != info.content_fingerprint {
        return Err(LoadError::Malformed(
            "the header's content fingerprint disagrees with the content section".to_owned(),
        ));
    }

    let hydro_bytes = single_chunk(&mut reader, SECTION_HYDRO)?;
    let (lakes, reaches, inflows) = decode_hydro(&hydro_bytes)?;

    let mut rasters = Vec::with_capacity(RASTERS.len());
    for (tag, layer, sample) in RASTERS {
        rasters.push(read_raster(&mut reader, tag, layer, sample, width, height)?);
    }
    let [elevation, receivers, water, lake_id]: [Vec<u8>; 4] = rasters
        .try_into()
        .map_err(|_| LoadError::Malformed("raster sections are missing".to_owned()))?;

    let mut map = WorldMap {
        width,
        height,
        cell_size_m,
        sea_level_m,
        elevation: elevation
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect(),
        receivers,
        water,
        lake_id: lake_id
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect(),
        lakes,
        reaches,
        inflows,
        climate,
        drainage_area_m2: Vec::new(),
    };
    let problems = civ_world::validate(&map);
    if !problems.is_empty() {
        return Err(LoadError::Invalid(problems));
    }
    map.rebuild_derived();

    let rules = Arc::new(Rules::started(content, start));
    let now = SimTime::from_minutes(clock_minute);
    let climatology = crate::climatology(&rules, &map, &world_meta.preset_id, world_meta.seed);
    let (land, people, events, redecide, place_deposits, mended) =
        if info.schema_version == SCHEMA_V1 {
            // An M0 world: land as a new world would have it, and nobody yet.
            let land = Land::create(
                &map,
                &rules.land,
                world_meta.seed,
                now.day_index(),
                climatology,
            );
            (land, Population::new(), Vec::new(), Vec::new(), true, 0)
        } else {
            let d = agents::decode(
                &mut reader,
                &rules,
                &map,
                next_permanent_id,
                info.schema_version,
                now,
                world_meta.seed,
                climatology,
            )?;
            (
                d.land,
                d.people,
                d.events,
                d.redecide,
                d.place_deposits,
                d.mended,
            )
        };
    let mut scheduler = Scheduler::restore(now, scheduler_seq, tiebreak, events)
        .ok_or_else(|| LoadError::Malformed("the scheduler state is invalid".to_owned()))?;
    // A person whose activity the loaded content no longer has decides again in a minute. Their
    // pending event carries the old version and does nothing.
    let (mut people, mut land) = (people, land);
    let mut changed = info.schema_version != SAVE_SCHEMA_VERSION || mended > 0;
    for who in redecide {
        // Their plan is given up, and with it any boat they held (the ferry brief §7.5).
        if let Some(i) = land.boats.held_by(who) {
            let boat = land.boats.list[i].id;
            land.boats.release(boat);
        }
        if let Some(version) = people.restart(who) {
            let _ = scheduler.schedule(
                now.plus_minutes(1),
                PHASE_AGENT,
                SimEvent::Agent(AgentEvent::Step {
                    person: who,
                    version,
                }),
            );
            changed = true;
        }
    }

    // Founders under a culture prior who had still to draw when the world was saved draw under it
    // at its first midnight, as they would have had it not been saved; once they have, nothing is
    // given back.
    for (settlement, prior) in priors {
        people.give_founding_prior(settlement, prior);
    }

    people.finding_pace = finding_pace;

    let mut sim = Sim::assemble(
        world_meta,
        map,
        scheduler,
        IdAllocator::from_next(next_permanent_id),
        ContentStamp::of(content),
        rules,
        land,
        people,
    );
    sim.paused = paused;
    sim.set_speed(speed)
        .map_err(|e| LoadError::Malformed(e.to_string()))?;
    // A save from before deposits were bodies gains the ones a new world of its seed would have.
    if place_deposits {
        let seed = sim.meta.seed;
        sim.land
            .place_deposits(&sim.map, &sim.rules.land, seed, &mut sim.ids);
    }
    // A world saved before the content laid down bodies of some good gains them, once (B18).
    changed |= sim.gain_new_deposits();
    sim.name_founding(content);
    sim.content_changed = saved_fingerprint != content.fingerprint;
    sim.banks_mended = mended;
    sim.last_snapshot = Some(info.snapshot_id);
    sim.generation = info.generation;
    sim.dirty = changed;
    Ok(sim)
}

/// The start a save's world was created with: kept from schema 227 (brief
/// `start-technology.md`); empty for every older save, which was made without one.
fn saved_start<'a>(meta: &save::Meta<'a>, schema_version: u32) -> &'a str {
    if schema_version > SCHEMA_V226 {
        meta.start_id().unwrap_or_default()
    } else {
        ""
    }
}

/// The pace of finding a save's world goes on at (schema 237); one for every older save.
fn saved_pace(meta: &save::Meta<'_>) -> Result<civ_agents::knowledge::Pace, LoadError> {
    let thousandths = meta.finding_pace();
    civ_agents::knowledge::Pace::new(thousandths).ok_or_else(|| {
        LoadError::Malformed(format!(
            "the pace of finding, {thousandths} thousandths, is out of range"
        ))
    })
}

/// The founding groups a save's world created under a culture prior: kept from schema 228 (brief
/// `culture-priors.md`); none for every older save, which was made without one.
fn saved_cultures(
    meta: &save::Meta<'_>,
    schema_version: u32,
) -> Result<Vec<(civ_core::PermanentId, String)>, LoadError> {
    if schema_version <= SCHEMA_V227 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for c in meta.cultures().iter().flatten() {
        let settlement = civ_core::PermanentId::from_raw(c.settlement()).ok_or_else(|| {
            LoadError::Malformed("a founding culture names no settlement".to_owned())
        })?;
        let id = c.culture_id().unwrap_or_default();
        if id.is_empty() {
            return Err(LoadError::Malformed(
                "a founding culture names no culture".to_owned(),
            ));
        }
        out.push((settlement, id.to_owned()));
    }
    Ok(out)
}

/// Why a save whose culture prior the loaded content lacks is refused.
fn missing_culture(id: &str) -> String {
    format!(
        "a founding group of this world was created under the culture `{id}` (a prior on how its \
         founders were drawn), which the loaded content does not have; load it with the content \
         it was made with, since its founders would otherwise be drawn as another group's"
    )
}

/// Why a save whose start the loaded content lacks is refused.
fn missing_start(id: &str) -> String {
    format!(
        "this world was created with the start `{id}` (techniques its founders brought), which \
         the loaded content does not have; load it with the content it was made with, since \
         its people would otherwise be given other founders' knowledge"
    )
}

/// Reads what the save browser shows about a file. Never fails: problems become a note on an
/// incompatible entry.
pub fn describe(path: &Path, content: &ContentRegistry) -> SaveSummary {
    let mut summary = SaveSummary {
        path: path.to_owned(),
        file_len: std::fs::metadata(path).map_or(0, |m| m.len()),
        info: None,
        world_name: String::new(),
        scenario_mark: None,
        compatible: false,
        content_changed: false,
        note: String::new(),
    };
    let mut reader = match SnapshotReader::open_file(path, Limits::default()) {
        Ok(reader) => reader,
        Err(e) => {
            summary.note = LoadError::Container(e).to_string();
            return summary;
        }
    };
    summary.info = Some(reader.info().clone());
    summary.content_changed = reader.info().content_fingerprint != content.fingerprint;
    if let Err(e) = check_compatible(reader.info()) {
        summary.note = e.to_string();
        return summary;
    }
    let schema_version = reader.info().schema_version;
    let name = single_chunk(&mut reader, SECTION_META).and_then(|bytes| {
        let meta = section_root::<save::Meta>(&bytes).map_err(|e| unreadable(SECTION_META, &e))?;
        Ok((
            meta.world_name().unwrap_or_default().to_owned(),
            saved_start(&meta, schema_version).to_owned(),
            saved_cultures(&meta, schema_version)?,
            crate::equip::mark(meta.equipped()),
        ))
    });
    if let Ok((_, _, _, mark)) = &name {
        summary.scenario_mark = *mark;
    }
    let lacking = |cultures: &[(civ_core::PermanentId, String)]| {
        cultures
            .iter()
            .find(|(_, id)| content.culture(id).is_none())
            .map(|(_, id)| id.clone())
    };
    match name {
        Ok((name, start, _, _)) if !start.is_empty() && content.start(&start).is_none() => {
            summary.world_name = name;
            summary.note = LoadError::Incompatible(missing_start(&start)).to_string();
        }
        Ok((name, _, cultures, _)) if lacking(&cultures).is_some() => {
            summary.world_name = name;
            let id = lacking(&cultures).unwrap_or_default();
            summary.note = LoadError::Incompatible(missing_culture(&id)).to_string();
        }
        Ok((name, _, _, _)) => {
            summary.world_name = name;
            summary.compatible = true;
            if summary.content_changed {
                summary.note = "made with different content than is loaded now".to_owned();
            }
        }
        Err(e) => summary.note = e.to_string(),
    }
    summary
}

/// The location of one raster tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Tile {
    x0: u32,
    y0: u32,
    width: u32,
    height: u32,
}

/// The tiles of a map, row by row: chunk `i` of a raster section is tile `i`.
fn tiles(width: u32, height: u32) -> impl Iterator<Item = Tile> {
    let (nx, ny) = (width.div_ceil(TILE_CELLS), height.div_ceil(TILE_CELLS));
    (0..ny).flat_map(move |ty| {
        (0..nx).map(move |tx| {
            let (x0, y0) = (tx * TILE_CELLS, ty * TILE_CELLS);
            Tile {
                x0,
                y0,
                width: TILE_CELLS.min(width - x0),
                height: TILE_CELLS.min(height - y0),
            }
        })
    })
}

fn section(tag: SectionTag, index: u32, bytes: Vec<u8>) -> SectionData {
    SectionData::new(tag, index, SECTION_VERSION, bytes, Compression::Zstd)
}

fn finish<T>(mut fbb: FlatBufferBuilder<'_>, root: flatbuffers::WIPOffset<T>) -> Vec<u8> {
    fbb.finish(root, None);
    fbb.finished_data().to_vec()
}

fn encode_meta(sim: &Sim) -> Vec<u8> {
    let (meta, map) = (&sim.meta, &sim.map);
    let mut fbb = FlatBufferBuilder::new();
    let params: Vec<_> = meta
        .params
        .iter()
        .map(|(name, value)| {
            let name = fbb.create_string(name);
            save::Param::create(
                &mut fbb,
                &save::ParamArgs {
                    name: Some(name),
                    value: *value,
                },
            )
        })
        .collect();
    let params = fbb.create_vector(&params);
    let world_name = fbb.create_string(&meta.name);
    let preset_id = fbb.create_string(&meta.preset_id);
    let regime_id = fbb.create_string(&meta.regime_id);
    // Written only when the world was made with a start, so a world without one saves as before.
    let start_id = (!meta.start_id.is_empty()).then(|| fbb.create_string(&meta.start_id));
    // Written only when a group was created under a culture prior, so a world without one saves
    // its meta as before (brief `culture-priors.md`).
    let cultures = (!meta.cultures.is_empty()).then(|| {
        let list: Vec<_> = meta
            .cultures
            .iter()
            .map(|(settlement, id)| {
                let culture_id = Some(fbb.create_string(id));
                save::FoundingCulture::create(
                    &mut fbb,
                    &save::FoundingCultureArgs {
                        settlement: settlement.get(),
                        culture_id,
                    },
                )
            })
            .collect();
        fbb.create_vector(&list)
    });
    let root = save::Meta::create(
        &mut fbb,
        &save::MetaArgs {
            world_name: Some(world_name),
            seed: meta.seed,
            preset_id: Some(preset_id),
            generator_version: meta.generator_version,
            width: map.width,
            height: map.height,
            cell_size_m: map.cell_size_m,
            sea_level_m: map.sea_level_m,
            created_unix_ms: meta.created_unix_ms,
            params: Some(params),
            precipitation_mm_per_yr: map.climate.precipitation_mm_per_yr,
            evapotranspiration_mm_per_yr: map.climate.evapotranspiration_mm_per_yr,
            lake_evaporation_mm_per_yr: map.climate.lake_evaporation_mm_per_yr,
            regime_id: Some(regime_id),
            start_id,
            cultures,
            // Absent at a pace of one, so a world that never changed it saves no such field.
            finding_pace: sim.people.finding_pace.thousandths(),
            // Absent for a world made from no scenario, so it saves no such field.
            equipped: meta.equipped,
        },
    );
    finish(fbb, root)
}

fn encode_clock(sim: &Sim) -> Vec<u8> {
    let (now, seq, tiebreak) = sim.scheduler.state();
    let mut fbb = FlatBufferBuilder::new();
    let tiebreak = fbb.create_vector(&tiebreak);
    let root = save::Clock::create(
        &mut fbb,
        &save::ClockArgs {
            minute: now.minutes(),
            paused: sim.paused,
            speed: sim.speed,
            scheduler_seq: seq,
            tiebreak_state: Some(tiebreak),
            next_permanent_id: sim.ids.peek_next(),
        },
    );
    finish(fbb, root)
}

fn encode_content(content: &ContentStamp) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let packs: Vec<_> = content
        .packs
        .iter()
        .map(|p| {
            let id = fbb.create_string(&p.id);
            let version = fbb.create_string(&p.version);
            let artifact = fbb.create_vector(&p.artifact_fingerprint);
            save::Pack::create(
                &mut fbb,
                &save::PackArgs {
                    id: Some(id),
                    version: Some(version),
                    artifact_fingerprint: Some(artifact),
                },
            )
        })
        .collect();
    let packs = fbb.create_vector(&packs);
    let fingerprint = fbb.create_vector(&content.fingerprint);
    let root = save::Content::create(
        &mut fbb,
        &save::ContentArgs {
            fingerprint: Some(fingerprint),
            packs: Some(packs),
        },
    );
    finish(fbb, root)
}

fn encode_hydro(map: &WorldMap) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let lakes: Vec<_> = map
        .lakes
        .iter()
        .map(|l| {
            save::Lake::create(
                &mut fbb,
                &save::LakeArgs {
                    id: l.id,
                    level_m: l.level_m,
                    spill_m: l.spill_m,
                    closed: l.closed,
                    cell_count: l.cell_count,
                    area_m2: l.area_m2,
                    volume_m3: l.volume_m3,
                    catchment_m2: l.catchment_m2,
                    outlet_cell: l.outlet_cell.map_or(-1, i64::from),
                    centroid_x_m: l.centroid_m.0,
                    centroid_y_m: l.centroid_m.1,
                },
            )
        })
        .collect();
    let lakes = fbb.create_vector(&lakes);
    let reaches: Vec<_> = map
        .reaches
        .iter()
        .map(|r| {
            let cells = fbb.create_vector(&r.cells);
            let (terminus, terminus_lake) = match r.terminus {
                Terminus::Junction => (save::Terminus::Junction, 0),
                Terminus::Lake(id) => (save::Terminus::Lake, id),
                Terminus::Outlet => (save::Terminus::Outlet, 0),
                Terminus::Sink => (save::Terminus::Sink, 0),
            };
            save::Reach::create(
                &mut fbb,
                &save::ReachArgs {
                    id: r.id,
                    cells: Some(cells),
                    downstream: r.downstream.map_or(-1, i64::from),
                    terminus,
                    terminus_lake,
                    order: r.order,
                    discharge_m3s: r.discharge_m3s,
                    width_m: r.width_m,
                    drainage_area_km2: r.drainage_area_km2,
                },
            )
        })
        .collect();
    let reaches = fbb.create_vector(&reaches);
    let inflows: Vec<_> = map
        .inflows
        .iter()
        .map(|i| {
            save::Inflow::create(
                &mut fbb,
                &save::InflowArgs {
                    cell: i.cell,
                    area_m2: i.area_m2,
                },
            )
        })
        .collect();
    let inflows = fbb.create_vector(&inflows);
    let root = save::Hydro::create(
        &mut fbb,
        &save::HydroArgs {
            lakes: Some(lakes),
            reaches: Some(reaches),
            inflows: Some(inflows),
        },
    );
    finish(fbb, root)
}

fn encode_tile(map: &WorldMap, layer: save::Layer, tile: Tile) -> Vec<u8> {
    let w = map.width as usize;
    let sample = if matches!(layer, save::Layer::Receivers | save::Layer::Water) {
        1
    } else {
        4
    };
    let mut data = Vec::with_capacity(tile.width as usize * tile.height as usize * sample);
    for y in tile.y0..tile.y0 + tile.height {
        let start = y as usize * w + tile.x0 as usize;
        let span = start..start + tile.width as usize;
        match layer {
            save::Layer::Elevation => {
                for v in &map.elevation[span] {
                    data.extend_from_slice(&v.to_le_bytes());
                }
            }
            save::Layer::Receivers => data.extend_from_slice(&map.receivers[span]),
            save::Layer::Water => data.extend_from_slice(&map.water[span]),
            _ => {
                for v in &map.lake_id[span] {
                    data.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
    }
    let mut fbb = FlatBufferBuilder::with_capacity(data.len() + 128);
    let data = fbb.create_vector(&data);
    let root = save::RasterTile::create(
        &mut fbb,
        &save::RasterTileArgs {
            layer,
            x0: tile.x0,
            y0: tile.y0,
            width: tile.width,
            height: tile.height,
            data: Some(data),
        },
    );
    finish(fbb, root)
}

/// A section's root, verified with a limit on its tables scaled to its size: one section of a
/// world of thousands holds more than the verifier's default million tables (M8a slice CF: a
/// 3×3,334 world's receipts), and a table takes at least four bytes, so `len / 4` bounds them
/// without trusting the file.
pub(crate) fn section_root<'a, T>(bytes: &'a [u8]) -> Result<T::Inner, InvalidFlatbuffer>
where
    T: 'a + flatbuffers::Follow<'a> + flatbuffers::Verifiable,
{
    let defaults = flatbuffers::VerifierOptions::default();
    let opts = flatbuffers::VerifierOptions {
        max_tables: defaults.max_tables.max(bytes.len() / 4),
        ..defaults
    };
    flatbuffers::root_with_opts::<T>(&opts, bytes)
}

fn unreadable(tag: SectionTag, e: &InvalidFlatbuffer) -> LoadError {
    LoadError::Malformed(format!("section `{tag}` does not decode: {e}"))
}

fn check_compatible(info: &SnapshotInfo) -> Result<(), LoadError> {
    info.expect_engine(SAVE_ENGINE_TAG)
        .map_err(|e| LoadError::Incompatible(e.to_string()))?;
    if !(SCHEMA_V1..=SAVE_SCHEMA_VERSION).contains(&info.schema_version)
        || SCHEMA_CLAIMED_ELSEWHERE.contains(&info.schema_version)
    {
        return Err(LoadError::Incompatible(format!(
            "it uses world schema version {}; this build reads versions {SCHEMA_V1} to \
             {SCHEMA_V222}, {SCHEMA_V225}, {SCHEMA_V226}, {SCHEMA_V227}, {SCHEMA_V228}, \
             {SCHEMA_V229}, {SCHEMA_V230}, {SCHEMA_V231}, {SCHEMA_V232}, \
             {SCHEMA_V234}, {SCHEMA_V235}, {SCHEMA_V236}, {SCHEMA_V237}, \
             {SCHEMA_V240}, {SCHEMA_V241}, {SCHEMA_V242}, {SCHEMA_V243} and {SAVE_SCHEMA_VERSION}",
            info.schema_version
        )));
    }
    Ok(())
}

fn check_version(tag: SectionTag, version: u32) -> Result<(), LoadError> {
    if version == SECTION_VERSION {
        Ok(())
    } else {
        Err(LoadError::Incompatible(format!(
            "section `{tag}` has encoding version {version}; this build reads version \
             {SECTION_VERSION}"
        )))
    }
}

fn single_chunk<R: Read + Seek>(
    reader: &mut SnapshotReader<R>,
    tag: SectionTag,
) -> Result<Vec<u8>, LoadError> {
    let mut chunks = reader.require_section(tag)?;
    if chunks.len() != 1 {
        return Err(LoadError::Malformed(format!(
            "section `{tag}` has {} chunks, expected 1",
            chunks.len()
        )));
    }
    let chunk = chunks.remove(0);
    check_version(tag, chunk.version)?;
    Ok(chunk.bytes)
}

/// Reads a raster section into one row-major buffer of little-endian samples.
fn read_raster<R: Read + Seek>(
    reader: &mut SnapshotReader<R>,
    tag: SectionTag,
    layer: save::Layer,
    sample: usize,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, LoadError> {
    let chunks = reader.require_section(tag)?;
    let expected: Vec<Tile> = tiles(width, height).collect();
    if chunks.len() != expected.len() {
        return Err(LoadError::Malformed(format!(
            "section `{tag}` has {} tiles, expected {}",
            chunks.len(),
            expected.len()
        )));
    }
    let mut out = vec![0u8; width as usize * height as usize * sample];
    for (chunk, tile) in chunks.iter().zip(&expected) {
        check_version(tag, chunk.version)?;
        let decoded =
            section_root::<save::RasterTile>(&chunk.bytes).map_err(|e| unreadable(tag, &e))?;
        let found = Tile {
            x0: decoded.x0(),
            y0: decoded.y0(),
            width: decoded.width(),
            height: decoded.height(),
        };
        if decoded.layer() != layer || found != *tile {
            return Err(LoadError::Malformed(format!(
                "tile {} of section `{tag}` is not the tile that belongs there",
                chunk.index
            )));
        }
        let data = decoded.data().map_or(&[][..], |d| d.bytes());
        let row_bytes = tile.width as usize * sample;
        if data.len() != row_bytes * tile.height as usize {
            return Err(LoadError::Malformed(format!(
                "tile {} of section `{tag}` has {} bytes, expected {}",
                chunk.index,
                data.len(),
                row_bytes * tile.height as usize
            )));
        }
        for (row, src) in data.chunks_exact(row_bytes).enumerate() {
            let at = ((tile.y0 as usize + row) * width as usize + tile.x0 as usize) * sample;
            out[at..at + row_bytes].copy_from_slice(src);
        }
    }
    Ok(out)
}

type Hydro = (Vec<Lake>, Vec<RiverReach>, Vec<Inflow>);

fn decode_hydro(bytes: &[u8]) -> Result<Hydro, LoadError> {
    let hydro = section_root::<save::Hydro>(bytes).map_err(|e| unreadable(SECTION_HYDRO, &e))?;
    let bad = |what: String| LoadError::Malformed(format!("section `hydro`: {what}"));

    let mut lakes = Vec::new();
    for l in hydro.lakes().iter().flatten() {
        let outlet_cell = match l.outlet_cell() {
            -1 => None,
            v => Some(u32::try_from(v).map_err(|_| bad(format!("lake {} outlet {v}", l.id())))?),
        };
        lakes.push(Lake {
            id: l.id(),
            level_m: l.level_m(),
            spill_m: l.spill_m(),
            closed: l.closed(),
            cell_count: l.cell_count(),
            area_m2: l.area_m2(),
            volume_m3: l.volume_m3(),
            catchment_m2: l.catchment_m2(),
            outlet_cell,
            centroid_m: (l.centroid_x_m(), l.centroid_y_m()),
        });
    }

    let reach_count = hydro.reaches().map_or(0, |r| r.len());
    let mut reaches = Vec::with_capacity(reach_count);
    for r in hydro.reaches().iter().flatten() {
        let downstream = match r.downstream() {
            -1 => None,
            v if (0..reach_count as i64).contains(&v) => Some(v as u32),
            v => {
                return Err(bad(format!(
                    "reach {} flows into missing reach {v}",
                    r.id()
                )));
            }
        };
        let terminus = match r.terminus() {
            save::Terminus::Junction => Terminus::Junction,
            save::Terminus::Lake => Terminus::Lake(r.terminus_lake()),
            save::Terminus::Outlet => Terminus::Outlet,
            save::Terminus::Sink => Terminus::Sink,
            other => return Err(bad(format!("reach {} has terminus {}", r.id(), other.0))),
        };
        reaches.push(RiverReach {
            id: r.id(),
            cells: r.cells().map(|c| c.iter().collect()).unwrap_or_default(),
            downstream,
            terminus,
            order: r.order(),
            discharge_m3s: r.discharge_m3s(),
            width_m: r.width_m(),
            drainage_area_km2: r.drainage_area_km2(),
        });
    }

    let inflows = hydro
        .inflows()
        .iter()
        .flatten()
        .map(|i| Inflow {
            cell: i.cell(),
            area_m2: i.area_m2(),
        })
        .collect();
    Ok((lakes, reaches, inflows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loader_that_panics_refuses_the_save_and_harms_nothing_else() {
        let far = std::hint::black_box(7);
        let refused = unless_it_panics(|| {
            let _ = [0_u8; 3][far];
            Ok(())
        });
        assert!(refused.is_err_and(|why| why.contains("panicked: index out of bounds")));
        assert_eq!(unless_it_panics(|| Ok(())), Ok(()));
        let why = || Err("a bank of no shape".to_owned());
        assert_eq!(unless_it_panics(why), why());
    }

    #[test]
    fn a_section_of_more_than_a_million_tables_is_read() {
        // A 3×3,334 world's receipts held more tables than the verifier allows by default
        // (M8a slice CF); a section is verified with a limit scaled to its size instead.
        let mut fbb = FlatBufferBuilder::new();
        let people: Vec<_> = (0..1_100_000u64)
            .map(|person| {
                save::PersonReceipts::create(
                    &mut fbb,
                    &save::PersonReceiptsArgs {
                        person,
                        receipts: None,
                    },
                )
            })
            .collect();
        let people = fbb.create_vector(&people);
        let root = save::Receipts::create(
            &mut fbb,
            &save::ReceiptsArgs {
                activities: None,
                people: Some(people),
            },
        );
        fbb.finish(root, None);
        let bytes = fbb.finished_data();
        assert!(flatbuffers::root::<save::Receipts>(bytes).is_err());
        let read = section_root::<save::Receipts>(bytes).expect("read");
        assert_eq!(read.people().map(|p| p.len()), Some(1_100_000));
        // A file claiming more tables than its bytes could hold is still refused.
        assert!(section_root::<save::Receipts>(&bytes[..bytes.len() / 2]).is_err());
    }

    #[test]
    fn tiles_cover_a_map_exactly_once() {
        for (w, h) in [(512, 512), (1000, 600), (64, 2048), (1536, 513)] {
            let mut covered = vec![0u8; w as usize * h as usize];
            for t in tiles(w, h) {
                assert!(t.width <= TILE_CELLS && t.height <= TILE_CELLS);
                for y in t.y0..t.y0 + t.height {
                    for x in t.x0..t.x0 + t.width {
                        covered[(y * w + x) as usize] += 1;
                    }
                }
            }
            assert!(covered.iter().all(|&c| c == 1), "{w}×{h}");
        }
    }

    #[test]
    fn labels_fit_the_header() {
        assert_eq!(clean_label("  Before the flood\n"), "Before the flood");
        let long = "ö".repeat(40);
        let cut = clean_label(&long);
        assert!(cut.len() <= LABEL_LEN);
        assert!(cut.chars().all(|c| c == 'ö'));
    }

    #[test]
    fn world_directories_are_slugged() {
        let meta = WorldMeta {
            world_id: [0xab; 16],
            name: "Old River — Valley!".to_owned(),
            seed: 1,
            preset_id: String::new(),
            generator_version: 1,
            created_unix_ms: 0,
            params: Vec::new(),
            regime_id: String::new(),
            start_id: String::new(),
            cultures: Vec::new(),
            equipped: false,
        };
        assert_eq!(world_dir_name(&meta), "old-river-valley-abababab");
        let unnamed = WorldMeta {
            name: "ÆØÅ".to_owned(),
            ..meta
        };
        assert_eq!(world_dir_name(&unnamed), "world-abababab");
    }
}
