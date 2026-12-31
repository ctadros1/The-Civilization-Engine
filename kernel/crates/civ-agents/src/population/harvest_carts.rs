//! The harvest brought home by the household's cart (slice B23a; `docs/briefs/carrying-sheaves.md`;
//! research 10-07 §1.2, 07-08 §2.1).
//!
//! **One figure.** What a kilogram of a field's grain takes to carry home in its sheaves is read
//! from [`Population::carry_h_per_kg`] by those who carry, by what carrying is worth to them, by
//! the hands a household offers to hire and by their wages. Where the household has a cart at its
//! door it is the cart's: out empty and home loaded over the ground that takes its wheels, in the
//! load that brings most for its time, loaded and unloaded by hand; never more than walking the
//! sheaves home takes. One cart gives a day's work a day: what lies at the fields beyond that is
//! walked. The cart's travel is a field a settlement, from its hearth as the walking is
//! ([`civ_land::haul::HaulField`]), kept while the ground it was worked out on stands.
//!
//! **The wish.** At its weekly review a household without a cart that knows how to make one and
//! holds the tool for it weighs what one would spare it in a year of harvests, over the cart's
//! life, against making it and coming by its timber: and nothing but the hours of carrying it
//! spares. Its timber is wanted, and kept, while it is worth it.
//!
//! **The way.** Where the ground does not take a loaded cart, or is steeper than it climbs, the
//! household weighs easing it: the hours of laying a way there against the hours that spares it
//! over the years a way is reckoned to last. One with a cart lays it, where it gains; a way laid
//! serves every cart after.

use super::*;
use crate::params::{VehicleDef, VehicleMode};
use civ_land::carting::{TRAIL_TREAD_M, Terrain, Wheels};
use civ_land::haul::{EaseCosts, EaseTree, Eased, HaulField, LOADS, Trip, cells_near, leg_s};
use civ_land::ways::{CART, Keeper, Rank, Segment, Surface, WALK, Way};

/// How far a settlement's travel field for carts is looked for, as a multiple of the farthest walk
/// to a field: past every field its people work, those kept beyond that walk among them. A bound
/// on the search, not on what a cart may do.
const FIELDS_WITHIN: f64 = 2.0;
/// Households whose weighing is kept before all are let go.
const WEIGHED_KEPT: usize = 4096;

/// What a cart is worth to a household for its harvests alone.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CartWorth {
    /// Hours of carrying a year it would spare over the ground as it lies.
    pub saves_h_year: f64,
    /// The way worth laying for it, if any.
    pub easing: Option<Easing>,
}

/// A way a household would gain by laying for its cart.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Easing {
    /// The cells to lay, in runs of neighbouring cells.
    pub runs: Vec<Vec<u32>>,
    /// The hours laying them takes.
    pub work_h: f64,
    /// Hours of carrying a year it spares beyond the ground as it lies.
    pub saves_h_year: f64,
}

impl CartWorth {
    /// The hours a year a cart would spare with the way it is worth laying, the laying spread
    /// over the `lasts` years a way is reckoned to last.
    fn net_h_year(&self, lasts: f64) -> f64 {
        let way = self
            .easing
            .as_ref()
            .map_or(0.0, |e| e.saves_h_year - e.work_h / lasts.max(1e-9));
        self.saves_h_year + way.max(0.0)
    }
}

/// The ways carts go on as the travel field reads them, by way and stretch: whether it is as wide
/// as the cart, eased across the slope, and laid whole.
type WaysSeen = Vec<(PermanentId, u32, bool, bool, bool)>;

/// The ground a settlement's carts are looked for on, as it lies: all that their travel field and
/// the ways worth easing read of it that ever changes. Its heights and its water do not. A way only
/// begun changes nothing of it.
#[derive(Debug, PartialEq)]
struct CartGround {
    /// The cells near it whose way is eased across the slope, ascending.
    eased: Vec<u32>,
    /// The decks near it, by cell, with their heights.
    decks: Vec<(u32, f32)>,
    /// The cells near it that take the wheels, with the rolling resistance of each.
    takes: FastMap<u32, f64>,
}

impl CartGround {
    /// The ground near `hearth` for cart `def`, as last surveyed: only worn trail, the ways carts
    /// go on and the decks over water take wheels, so only those cells are asked after.
    fn now(ctx: &Ctx, hearth: (f32, f32), def: &VehicleDef) -> CartGround {
        let land = &*ctx.land;
        let near = within(ctx, hearth);
        let takes = takes(ctx, hearth, def.wheels(0.0, ctx.params.nav.tobler_ms(0.0)));
        let ways = land.ways.list.iter().filter(|w| w.modes & CART != 0);
        let ways = ways.flat_map(|w| w.segments.iter().flat_map(|s| s.cells.iter().copied()));
        let decks = land.crossings.list.iter().filter(|c| c.open());
        let decks = decks.flat_map(|c| c.cells.iter().copied());
        CartGround {
            eased: land
                .ways
                .eased()
                .iter()
                .copied()
                .filter(|&c| near(c))
                .collect(),
            decks: land
                .cart_decks(ctx.map)
                .into_iter()
                .filter(|d| near(d.0))
                .collect(),
            takes: land
                .wear
                .surveyed_trail_cells()
                .chain(ways)
                .chain(decks)
                .filter_map(|c| Some((c, takes(c)?)))
                .collect(),
        }
    }
}

/// A settlement's travel field for a cart, with what it was worked out on.
#[derive(Debug)]
struct KeptField {
    hearth: [u32; 2],
    /// The paths' survey, the crossings and the ways when its ground was last looked at.
    seen: (u32, u32, u32),
    ground: Arc<CartGround>,
    /// The ways as begun and laid by then, and their number: a household weighing a way asks
    /// whether one is being laid there, which the ground does not say.
    ways: (u64, WaysSeen),
    serial: u64,
    field: Arc<HaulField>,
    /// The best trip over it by home and field's middle, as asked: read from nothing else, so
    /// gone with it.
    trips: FastMap<TripEnds, Option<Trip>>,
}

/// A home and a field's middle, as [`bits`] gives them.
type TripEnds = ([u32; 2], [u32; 2]);

/// What a settlement's ways worth easing were found from: the travel field, the homes no way is
/// laid through, and the trips and hours they are weighed by.
#[derive(Clone, Debug, PartialEq)]
struct TreeStamp {
    field: u64,
    homes: Vec<u32>,
    trips: u64,
    most_h: u64,
}

/// What a household's weighing of a cart read.
#[derive(Clone, Debug, PartialEq)]
struct WeighStamp {
    vehicle: usize,
    field: u64,
    ways: u64,
    tree: u64,
    walks: u64,
    home: [u32; 2],
    members: usize,
    /// Each of its fields: its ground, its crop and what it is expected to give a hectare.
    fields: Vec<(PermanentId, civ_land::RectCm, u16, u64)>,
}

/// What is kept between weighings of harvests brought home by cart: each is worked out again
/// where anything it read has changed, the same as it would have been. Derived, never saved.
#[derive(Debug, Default)]
pub(crate) struct HaulsKept {
    /// Numbers what is worked out, so what was read from it can say so.
    serial: u64,
    fields: FastMap<(PermanentId, usize), KeptField>,
    trees: FastMap<(PermanentId, usize), (TreeStamp, u64, Arc<EaseTree>)>,
    weighed: FastMap<PermanentId, (WeighStamp, Option<CartWorth>)>,
}

impl HaulsKept {
    fn number(&mut self) -> u64 {
        self.serial += 1;
        self.serial
    }
}

/// A field's harvest as its carrying is weighed.
struct Crop {
    /// The cells near its middle.
    near: Vec<(u32, f64)>,
    /// Kilograms of grain a year.
    kg: f64,
    /// Kilograms of sheaf a kilogram of grain comes in.
    sheaf: f64,
    /// Hours a kilogram of grain takes over the ground as it lies: on foot, or by cart if that
    /// takes less.
    lies_h: f64,
}

fn bits(at: (f32, f32)) -> [u32; 2] {
    [at.0.to_bits(), at.1.to_bits()]
}

/// Hours a kilogram of grain takes by cart `def` on the trip `trip`, bound in `sheaf` kilograms of
/// sheaf: the way there and back, and loading and unloading by hand.
fn cart_h_per_kg(def: &VehicleDef, sheaf: f64, trip: Trip) -> f64 {
    let way = trip.seconds / 3600.0 / trip.load_kg.max(1e-9);
    let handling = 2.0 / (def.handling_kg_min.max(1e-9) * 60.0);
    sheaf * (way + handling)
}

/// Kilograms of sheaf to a kilogram of `crop`'s grain.
fn sheaf_of(crop: &CropParams) -> f64 {
    1.0 + crop.straw.map_or(0.0, |(_, kg)| kg.max(0.0))
}

/// Whether a cell lies within the ground a settlement's carts are looked for on, from `hearth`.
fn within(ctx: &Ctx, hearth: (f32, f32)) -> impl Fn(u32) -> bool {
    let walk_s = FIELDS_WITHIN * ctx.params.farm.max_walk_minutes * 60.0;
    let far = (walk_s * ctx.params.nav.tobler_ms(0.0)) as f32;
    let map = ctx.map;
    move |c| {
        let at = cell_centre(map, c as usize);
        (at.0 - hearth.0).abs() <= far && (at.1 - hearth.1).abs() <= far
    }
}

/// The rolling resistance each cell a settlement's carts are looked for on gives `wheels`, as last
/// surveyed.
fn takes(ctx: &Ctx, hearth: (f32, f32), wheels: Wheels) -> impl Fn(u32) -> Option<f64> {
    let near = within(ctx, hearth);
    let (map, land) = (ctx.map, &*ctx.land);
    move |c| {
        near(c)
            .then(|| land.cart_resistance_surveyed(map, c, &wheels))
            .flatten()
    }
}

/// The metres of way stretch `s` is laid over: across the slope where it is shaped earth, its
/// cells' width elsewhere.
pub(super) fn laid_metres(map: &WorldMap, s: &Segment) -> f64 {
    let cell_m = f64::from(map.cell_size_m);
    if s.surface != Surface::Shaped {
        return cell_m * s.cells.len() as f64;
    }
    Terrain {
        elevation: &map.elevation,
        water: &map.water,
        decks: &[],
        eased: &[],
        width: map.width,
        height: map.height,
        cell_m,
    }
    .laid_m(&s.cells)
}

/// Hours of a capable adult's work a metre of a way a trail's tread wide takes.
fn way_h_m(ctx: &Ctx) -> f64 {
    ctx.land_params.way_works.clear_h_m2 * (TRAIL_TREAD_M - f64::from(LAID_FROM_M))
}

/// The runs of `ways` (each a way's cells to lay), a cell laid once: what an earlier one lays is
/// left out of the later ones.
fn laid_once<'a>(ways: impl Iterator<Item = &'a Eased>) -> Vec<Vec<u32>> {
    let mut seen = BTreeSet::new();
    let mut out: Vec<Vec<u32>> = Vec::new();
    for run in ways.flat_map(|w| &w.runs) {
        let mut open = false;
        for &c in run {
            if !seen.insert(c) {
                open = false;
                continue;
            }
            match out.last_mut().filter(|_| open) {
                Some(r) => r.push(c),
                None => out.push(vec![c]),
            }
            open = true;
        }
    }
    out
}

impl Population {
    /// The cart a household makes for its harvest, if the content has one and work on a cart: the
    /// first pulled by people. One driven by an engine is weighed by other rules.
    fn harvest_cart<'a>(ctx: &Ctx<'a>) -> Option<(usize, &'a VehicleDef)> {
        let catalog = ctx.catalog;
        catalog
            .activities
            .iter()
            .find(|a| a.behavior == Behavior::Cart)?;
        catalog
            .vehicles
            .iter()
            .enumerate()
            .find(|(_, d)| d.mode == VehicleMode::Cart && d.engine.is_none())
    }

    /// Where household `x`'s carts are reckoned to go from, as its walks to its fields are: its
    /// settlement's hearth, or its own home.
    fn hauls_from(ctx: &Ctx, x: &Household) -> (PermanentId, (f32, f32)) {
        x.settlement
            .and_then(|s| ctx.land.settlements.iter().find(|t| t.id == s))
            .map_or((x.id, x.home), |t| (t.id, t.hearth_m))
    }

    /// The ways serving carts as the travel field of a cart `width_m` wide reads them.
    fn ways_seen(ctx: &Ctx, width_m: f64) -> WaysSeen {
        let carts = ctx.land.ways.list.iter().filter(|w| w.modes & CART != 0);
        carts
            .flat_map(|w| {
                w.segments.iter().enumerate().map(move |(k, s)| {
                    (
                        w.id,
                        k as u32,
                        f64::from(s.usable_m) >= width_m,
                        s.eased(),
                        s.built_m + 1e-3 >= s.corridor_m,
                    )
                })
            })
            .collect()
    }

    /// The travel field of cart `def` from `hearth`, worked out afresh over the cells `res` says
    /// take its wheels.
    fn haul_field_now(
        ctx: &Ctx,
        hearth: (f32, f32),
        def: &VehicleDef,
        res: &dyn Fn(u32) -> Option<f64>,
    ) -> HaulField {
        let pace = ctx.params.nav.tobler_ms(0.0);
        let empty = def.wheels(0.0, pace);
        let loads: Vec<(f64, Wheels)> = LOADS
            .iter()
            .map(|share| {
                let kg = def.payload_kg * share;
                (kg, def.wheels(kg, pace))
            })
            .collect();
        let decks = ctx.land.cart_decks(ctx.map);
        let terrain = ctx.land.cart_terrain(ctx.map, &decks);
        HaulField::new(&terrain, res, hearth, &loads, &empty)
    }

    /// The travel field of vehicle `vehicle` (a cart, `def`) from `hearth`, `key`'s, its number
    /// and that of the ways as they stand: kept while its ground stands. Its ground is looked at
    /// again when paths are surveyed, a deck opens or falls or a way changes, and most of those
    /// leave it as it was. What only walkers mind, a flood on a ford or a gate, is no matter to it.
    fn haul_field(
        &self,
        ctx: &Ctx,
        (key, hearth): (PermanentId, (f32, f32)),
        (vehicle, def): (usize, &VehicleDef),
    ) -> (u64, Arc<HaulField>, u64) {
        let land = &*ctx.land;
        let seen = (
            land.wear.rev(),
            land.crossings.revision(),
            land.ways.revision(),
        );
        let hearth_bits = bits(hearth);
        let mut hauls = self.hauls.lock().unwrap_or_else(|e| e.into_inner());
        let kept = &mut *hauls;
        let here = kept.fields.get_mut(&(key, vehicle));
        let here = here.filter(|k| k.hearth == hearth_bits);
        if let Some(k) = &here
            && k.seen == seen
        {
            return (k.serial, k.field.clone(), k.ways.0);
        }
        let ground = CartGround::now(ctx, hearth, def);
        let ways = Self::ways_seen(ctx, def.width_m);
        let res = |c: u32| ground.takes.get(&c).copied();
        if let Some(k) = here
            && *k.ground == ground
        {
            debug_assert!(
                *k.field == Self::haul_field_now(ctx, hearth, def, &res),
                "a cart's ground changed without its field knowing"
            );
            if k.ways.1 != ways {
                kept.serial += 1;
                k.ways = (kept.serial, ways);
            }
            k.seen = seen;
            return (k.serial, k.field.clone(), k.ways.0);
        }
        let field = Arc::new(Self::haul_field_now(ctx, hearth, def, &res));
        let (serial, ways_no) = (kept.number(), kept.number());
        kept.fields.insert(
            (key, vehicle),
            KeptField {
                hearth: hearth_bits,
                seen,
                ground: Arc::new(ground),
                ways: (ways_no, ways),
                serial,
                field: field.clone(),
                trips: FastMap::default(),
            },
        );
        (serial, field, ways_no)
    }

    /// The best trip to a field, `at` its middle, and home to the door of `home` over the travel
    /// field `haul`, `kept_as`'s of that number. A household asks for all its fields at every
    /// decision, so each is worked out once while the travel field stands.
    fn haul_trip(
        &self,
        terrain: &Terrain,
        (kept_as, serial, haul): ((PermanentId, usize), u64, &HaulField),
        (home, at): ((f32, f32), (f32, f32)),
    ) -> Option<Trip> {
        let ends = (bits(home), bits(at));
        let mut hauls = self.hauls.lock().unwrap_or_else(|e| e.into_inner());
        let kept = hauls.fields.get_mut(&kept_as);
        let mut kept = kept.filter(|k| k.serial == serial);
        if let Some(trip) = kept.as_ref().and_then(|k| k.trips.get(&ends)) {
            return *trip;
        }
        let trip = haul.best_trip(&cells_near(terrain, at), &cells_near(terrain, home));
        if let Some(k) = &mut kept {
            k.trips.insert(ends, trip);
        }
        trip
    }

    /// The numbers of each settlement's travel field and ways worth easing as whoever asks now is
    /// given them; how many fields the carts at their owners' doors can bring from; and what is
    /// wrong with any of these, or with what a cart is worth to a household, against each worked
    /// out afresh on the ground as it lies: for tests.
    #[doc(hidden)]
    pub fn hauls_against_fresh_for_tests(
        &self,
        ctx: &Ctx,
    ) -> (Vec<(u64, u64)>, usize, Vec<String>) {
        let (mut numbers, mut trips, mut wrong) = (Vec::new(), 0, Vec::new());
        let Some(cart) = Self::harvest_cart(ctx) else {
            return (numbers, trips, wrong);
        };
        let mut done = BTreeSet::new();
        for (hh, x) in self
            .households
            .iter()
            .filter(|(_, x)| !x.members.is_empty())
        {
            let worth = self.weigh_harvest_cart(ctx, x, cart);
            let (key, hearth) = Self::hauls_from(ctx, x);
            let (serial, field, _) = self.haul_field(ctx, (key, hearth), cart);
            let (tree_no, tree) = self.ease_ways(ctx, x, cart, serial);
            let fielded = self.fields_of(ctx.land, x.id).next().is_some();
            if fielded && worth != self.cart_worth_now(ctx, x, cart.1, &field, &tree) {
                wrong.push(format!("what a cart is worth to {}", x.id));
            }
            // As kept, for a household with its cart at its door.
            self.harvest_by_cart(ctx, hh);
            if Self::cart_at_door(ctx, x).is_some_and(|(v, _)| v == cart.0) {
                let terrain = ctx.land.cart_terrain(ctx.map, &[]);
                let door = cells_near(&terrain, x.home);
                for f in self.fields_of(ctx.land, x.id) {
                    let at = f.rect.centre_m();
                    let haul = ((key, cart.0), serial, &*field);
                    let trip = self.haul_trip(&terrain, haul, (x.home, at));
                    if trip != field.best_trip(&cells_near(&terrain, at), &door) {
                        wrong.push(format!("the trip to a field of {}", x.id));
                    }
                    trips += usize::from(trip.is_some());
                }
            }
            if !done.insert(key) {
                continue;
            }
            let lies = takes(
                ctx,
                hearth,
                cart.1.wheels(0.0, ctx.params.nav.tobler_ms(0.0)),
            );
            if *field != Self::haul_field_now(ctx, hearth, cart.1, &lies) {
                wrong.push(format!("the travel field of {key}"));
            }
            let (stamp, costs) = self.easing_asked(ctx, x, cart, serial);
            if *tree != Self::ease_tree_now(ctx, hearth, cart.1, (&stamp, costs), &lies) {
                wrong.push(format!("the ways worth easing of {key}"));
            }
            numbers.push((serial, tree_no));
        }
        (numbers, trips, wrong)
    }

    /// Hours a kilogram of grain takes household `hh` to bring home by the cart at its door, by
    /// field, where that is less than carrying it on foot: none without a made cart standing there,
    /// nor while someone has it out. One cart gives a day's work a day: where more lies at its
    /// fields than it brings in one, each kilogram takes as much as the day's share by cart and
    /// the rest on foot come to.
    pub(super) fn harvest_by_cart(
        &self,
        ctx: &Ctx,
        hh: Handle<Household>,
    ) -> Vec<(PermanentId, f64)> {
        if ctx.land.carts.list.is_empty() {
            return Vec::new();
        }
        let Some(x) = self.households.get(hh) else {
            return Vec::new();
        };
        let Some((vehicle, def)) = Self::cart_at_door(ctx, x) else {
            return Vec::new();
        };
        let out = x
            .members
            .iter()
            .filter_map(|&m| self.person(m))
            .flat_map(|q| q.act.steps.iter().skip(usize::from(q.act.step)))
            .any(|s| matches!(s, Step::Haul { .. }));
        if out {
            return Vec::new();
        }
        let from = Self::hauls_from(ctx, x);
        let (serial, haul, _) = self.haul_field(ctx, from, (vehicle, def));
        let haul = ((from.0, vehicle), serial, &*haul);
        let terrain = ctx.land.cart_terrain(ctx.map, &[]);
        // By field: hours a kilogram by cart and on foot, and what lies there to be brought home.
        let mut fields: Vec<(PermanentId, f64, f64, f64)> = Vec::new();
        for f in self.fields_of(ctx.land, x.id) {
            let Some(crop) = ctx.catalog.crops.get(usize::from(f.crop)) else {
                continue;
            };
            let walk = ctx
                .land
                .field_at(f.id)
                .and_then(|fi| self.walk_to_field_min(ctx, hh, fi));
            let Some(walk) = walk else {
                continue;
            };
            let foot = Self::foot_h_per_kg(ctx, crop, walk);
            let ends = (x.home, f.rect.centre_m());
            let Some(trip) = self.haul_trip(&terrain, haul, ends) else {
                continue;
            };
            let cart = cart_h_per_kg(def, sheaf_of(crop), trip);
            if cart < foot {
                fields.push((f.id, cart, foot, f64::from(f.sheaves_kg).max(0.0)));
            }
        }
        let lying_h: f64 = fields.iter().map(|&(_, cart, _, kg)| cart * kg).sum();
        let day_h = ctx.params.farm.peak_work_hours_per_day;
        let on_foot = if lying_h > day_h {
            1.0 - day_h / lying_h
        } else {
            0.0
        };
        fields
            .into_iter()
            .map(|(id, cart, foot, _)| (id, cart + on_foot * (foot - cart)))
            .collect()
    }

    /// The made cart pulled by people that stands at household `x`'s door, if any: its vehicle.
    fn cart_at_door<'a>(ctx: &Ctx<'a>, x: &Household) -> Option<(usize, &'a VehicleDef)> {
        let catalog = ctx.catalog;
        let door = cell_of(ctx.map, x.home) as u32;
        ctx.land
            .carts
            .made_of(x.id)
            .filter(|c| c.at == door)
            .find_map(|c| {
                let v = usize::from(c.vehicle);
                let def = catalog.vehicles.get(v)?;
                (def.mode == VehicleMode::Cart && def.engine.is_none()).then_some((v, def))
            })
    }

    /// Hours a kilogram of `crop`'s grain takes to carry home on foot from `walk` minutes off.
    pub(super) fn foot_h_per_kg(ctx: &Ctx, crop: &CropParams, walk: f64) -> f64 {
        crop.carry_h_per_kg(
            ctx.params.household.carry_kg,
            walk,
            ctx.params.farm.carry_load_min,
        )
    }

    /// What the ways worth easing from household `x`'s hearth are found from, with the travel
    /// field numbered `field`: the homes none is laid through, and the harvest a family of its
    /// settlement brings home from its fields on ground of average quality, so they stand while
    /// yields change.
    fn easing_asked(
        &self,
        ctx: &Ctx,
        x: &Household,
        (_, def): (usize, &VehicleDef),
        field: u64,
    ) -> (TreeStamp, EaseCosts) {
        let (key, hearth) = Self::hauls_from(ctx, x);
        let (params, catalog) = (ctx.params, ctx.catalog);
        let pace = params.nav.tobler_ms(0.0);
        let mut homes = Vec::new();
        let (mut sheaves_kg, mut families, mut far_m) = (0.0, 0u32, 0.0f64);
        let mut see = |id: PermanentId, home: (f32, f32)| {
            homes.push(cell_of(ctx.map, home) as u32);
            let mut kg = 0.0;
            for f in self.fields_of(ctx.land, id) {
                if let Some(crop) = catalog.crops.get(usize::from(f.crop)) {
                    kg += f.area_ha() * crop.yield_kg_per_ha * sheaf_of(crop);
                    let at = f.rect.centre_m();
                    far_m = far_m.max(f64::from((at.0 - hearth.0).hypot(at.1 - hearth.1)));
                }
            }
            sheaves_kg += kg;
            families += u32::from(kg > 0.0);
        };
        if key == x.id {
            see(x.id, x.home);
        } else {
            for y in self.households_in(key) {
                see(y.id, y.home);
            }
        }
        homes.sort_unstable();
        homes.dedup();
        let lasts = ctx.land_params.way_works.passing_life_years;
        let family_kg = sheaves_kg / f64::from(families.max(1));
        let trips = lasts * family_kg / def.payload_kg.max(1e-9);
        // No way is worth more to a family than walking its harvest home from the farthest field.
        let walk_min = far_m / pace.max(1e-6) / 60.0;
        let most_h = lasts * family_kg / params.household.carry_kg.max(1e-6)
            * (2.0 * walk_min + params.farm.carry_load_min)
            / 60.0;
        let stamp = TreeStamp {
            field,
            homes,
            trips: trips.to_bits(),
            most_h: most_h.to_bits(),
        };
        let costs = EaseCosts {
            trips,
            work_h_m: way_h_m(ctx),
            most_h,
        };
        (stamp, costs)
    }

    /// The ways from household `x`'s hearth that would cost its settlement's carts least, eased
    /// where the ground does not take them, and their number ([`Self::easing_asked`]). Never
    /// through a home.
    fn ease_ways(
        &self,
        ctx: &Ctx,
        x: &Household,
        (vehicle, def): (usize, &VehicleDef),
        field: u64,
    ) -> (u64, Arc<EaseTree>) {
        let (key, hearth) = Self::hauls_from(ctx, x);
        let (stamp, costs) = self.easing_asked(ctx, x, (vehicle, def), field);
        let mut kept = self.hauls.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((seen, serial, tree)) = kept.trees.get(&(key, vehicle))
            && *seen == stamp
        {
            return (*serial, tree.clone());
        }
        let ground = kept.fields.get(&(key, vehicle)).map(|k| k.ground.clone());
        let lies = takes(ctx, hearth, def.wheels(0.0, ctx.params.nav.tobler_ms(0.0)));
        let res = |c: u32| match &ground {
            Some(g) => g.takes.get(&c).copied(),
            None => lies(c),
        };
        let tree = Self::ease_tree_now(ctx, hearth, def, (&stamp, costs), &res);
        let tree = Arc::new(tree);
        let serial = kept.number();
        kept.trees
            .insert((key, vehicle), (stamp, serial, tree.clone()));
        (serial, tree)
    }

    /// The ways from `hearth` that would cost cart `def` least by `costs`, through none of the
    /// homes of `asked`, worked out afresh over the cells `res` says take its wheels.
    fn ease_tree_now(
        ctx: &Ctx,
        hearth: (f32, f32),
        def: &VehicleDef,
        (asked, costs): (&TreeStamp, EaseCosts),
        res: &dyn Fn(u32) -> Option<f64>,
    ) -> EaseTree {
        let pace = ctx.params.nav.tobler_ms(0.0);
        let decks = ctx.land.cart_decks(ctx.map);
        let terrain = ctx.land.cart_terrain(ctx.map, &decks);
        let (full, empty) = (def.wheels(def.payload_kg, pace), def.wheels(0.0, pace));
        let near = within(ctx, hearth);
        let open = |c: u32| {
            near(c)
                && ctx.map.water.get(c as usize) == Some(&WATER_LAND)
                && asked.homes.binary_search(&c).is_err()
        };
        let from = cells_near(&terrain, hearth);
        terrain.ease_tree((&full, &empty), res, &open, &from, costs)
    }

    /// What cart `def` (vehicle `vehicle`) would be worth to household `x` for bringing home its
    /// harvests as it expects them, against carrying them on foot: over the ground as it lies, and
    /// with the way it would gain most by laying. `None` without a field to bring one from.
    pub(crate) fn weigh_harvest_cart(
        &self,
        ctx: &Ctx,
        x: &Household,
        (vehicle, def): (usize, &VehicleDef),
    ) -> Option<CartWorth> {
        let from = Self::hauls_from(ctx, x);
        let (field, haul, ways) = self.haul_field(ctx, from, (vehicle, def));
        let (tree_no, tree) = self.ease_ways(ctx, x, (vehicle, def), field);
        let year = civ_land::calendar_year(ctx.now.day_index());
        let expected = |f: &Field| {
            let crop = ctx.catalog.crops.get(usize::from(f.crop))?;
            Some(f.expected_kg_per_ha(crop, year))
        };
        let stamp = WeighStamp {
            vehicle,
            field,
            ways,
            tree: tree_no,
            walks: ctx.land.route_revision(ctx.nav.travel_revision()),
            home: bits(x.home),
            members: x.members.len(),
            fields: self
                .fields_of(ctx.land, x.id)
                .map(|f| (f.id, f.rect, f.crop, expected(f).unwrap_or(0.0).to_bits()))
                .collect(),
        };
        if stamp.fields.is_empty() {
            return None;
        }
        let kept = || self.hauls.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((seen, worth)) = kept().weighed.get(&x.id)
            && *seen == stamp
        {
            return worth.clone();
        }
        let worth = self.cart_worth_now(ctx, x, def, &haul, &tree);
        let mut kept = kept();
        if kept.weighed.len() >= WEIGHED_KEPT {
            kept.weighed.clear();
        }
        kept.weighed.insert(x.id, (stamp, worth.clone()));
        worth
    }

    /// [`Self::weigh_harvest_cart`], worked out afresh over the travel field `haul` and the ways
    /// `tree`.
    fn cart_worth_now(
        &self,
        ctx: &Ctx,
        x: &Household,
        def: &VehicleDef,
        haul: &HaulField,
        tree: &EaseTree,
    ) -> Option<CartWorth> {
        let (key, hearth) = Self::hauls_from(ctx, x);
        let decks = ctx.land.cart_decks(ctx.map);
        let terrain = ctx.land.cart_terrain(ctx.map, &decks);
        let door = cells_near(&terrain, x.home);
        // Its walks to its fields: the hearth's, or the same walked out again where none is kept
        // that stands (just after a load, or a survey).
        let cell = cell_of(ctx.map, hearth);
        let rev = ctx.land.route_revision(ctx.nav.travel_revision());
        let walked;
        let reach = match self.homes.get(&key) {
            Some(h) if h.cell == cell && h.rev == rev => &h.reach,
            _ => {
                let wear = &ctx.land.wear;
                walked = ctx.nav.travel_field(
                    &ctx.map.elevation,
                    cell,
                    Self::field_reach_seconds(ctx.catalog),
                    &|c| wear.factor(c),
                );
                &walked
            }
        };
        let crops = self.harvests_to_carry(
            ctx,
            x,
            |at| {
                let walk = f64::from(reach.seconds_to(cell_of(ctx.map, at))?) / 60.0;
                let near = cells_near(&terrain, at);
                let trip = haul.best_trip(&near, &door);
                Some((walk, near, trip))
            },
            def,
        );
        let saves_h_year: f64 = crops.iter().map(|(c, foot)| c.kg * (foot - c.lies_h)).sum();
        let easing = self.easing_for(ctx, x, def, (haul, tree), &terrain, &crops);
        (!crops.is_empty()).then_some(CartWorth {
            saves_h_year,
            easing,
        })
    }

    /// The harvests household `x` brings home in a year, with the hours a kilogram of each takes
    /// on foot: what each of its fields is expected to give, in all no more than it means to crop
    /// for its needs. `way` gives, for a field's middle, the walk to it in minutes, the cells near
    /// it and the cart's best trip as the ground lies.
    #[allow(clippy::type_complexity)]
    fn harvests_to_carry(
        &self,
        ctx: &Ctx,
        x: &Household,
        way: impl Fn((f32, f32)) -> Option<(f64, Vec<(u32, f64)>, Option<Trip>)>,
        def: &VehicleDef,
    ) -> Vec<(Crop, f64)> {
        let (params, catalog) = (ctx.params, ctx.catalog);
        let year = civ_land::calendar_year(ctx.now.day_index());
        let mut net_kg = 0.0;
        let mut out = Vec::new();
        for f in self.fields_of(ctx.land, x.id) {
            let Some(crop) = catalog.crops.get(usize::from(f.crop)) else {
                continue;
            };
            let (ha, expected) = (f.area_ha(), f.expected_kg_per_ha(crop, year));
            net_kg += ha * (expected * params.farm.plan_yield_share - crop.seed_kg_per_ha).max(0.0);
            let Some((walk, near, trip)) = way(f.rect.centre_m()) else {
                continue;
            };
            let foot = Self::foot_h_per_kg(ctx, crop, walk);
            let sheaf = sheaf_of(crop);
            out.push((
                Crop {
                    near,
                    kg: ha * expected * (1.0 - crop.left_share).max(0.0),
                    sheaf,
                    lies_h: trip.map_or(foot, |t| cart_h_per_kg(def, sheaf, t).min(foot)),
                },
                foot,
            ));
        }
        let kcal = catalog
            .crops
            .get(params.farm.crop)
            .and_then(|c| catalog.goods.get(c.good))
            .map_or(0.0, |g| g.kcal_per_kg);
        let need = farm::need_grain_kg(x.members.len().max(1), params, kcal);
        if net_kg > need {
            for (c, _) in &mut out {
                c.kg *= need / net_kg;
            }
        }
        out
    }

    /// The way household `x` would gain most by laying for cart `def`, to bring home `crops`: for
    /// each load it might bring, the ways to its door and its fields eased where the ground does
    /// not take that load, less those fields whose easing costs more than it spares; the one whose
    /// hours spared over the years a way lasts most exceed the hours of laying it. `None` where
    /// none does, where the content has no work on ways, where part of it lies beyond that work's
    /// walk, and while someone is laying a way there.
    fn easing_for(
        &self,
        ctx: &Ctx,
        x: &Household,
        def: &VehicleDef,
        (haul, tree): (&HaulField, &EaseTree),
        terrain: &Terrain,
        crops: &[(Crop, f64)],
    ) -> Option<Easing> {
        let work = ctx
            .catalog
            .activities
            .iter()
            .find(|a| a.behavior == Behavior::Way)?;
        let (_, hearth) = Self::hauls_from(ctx, x);
        let pace = ctx.params.nav.tobler_ms(0.0);
        let lasts = ctx.land_params.way_works.passing_life_years;
        let empty = def.wheels(0.0, pace);
        let res = takes(ctx, hearth, empty);
        let door = cells_near(terrain, x.home);
        let from: Vec<(u32, f64)> = cells_near(terrain, hearth);
        let hearth_m = |c: Option<&u32>| {
            c.and_then(|c| from.iter().find(|(d, _)| d == c))
                .map_or(0.0, |f| f.1)
        };
        let mut best: Option<(f64, Easing)> = None;
        for (i, share) in LOADS.iter().enumerate() {
            let load_kg = def.payload_kg * share;
            let loaded = def.wheels(load_kg, pace);
            let cart = (&loaded, &empty);
            // The way from the hearth to its door, loaded that way.
            let to_door = if haul.to_door(i, &door) {
                Eased {
                    seconds: 0.0,
                    runs: Vec::new(),
                }
            } else {
                let Some((mut cells, _)) = tree.way_from(&door) else {
                    continue;
                };
                cells.reverse();
                let Some(w) = terrain.eased_way(cart, &res, &cells, &BTreeSet::new()) else {
                    continue;
                };
                w
            };
            let laid: BTreeSet<u32> = to_door.runs.iter().flatten().copied().collect();
            // And from each field, with the hours a year it spares.
            let mut fields: Vec<(f64, Eased)> = crops
                .iter()
                .filter_map(|(c, _)| {
                    let (cells, leg_m) = tree.way_from(&c.near)?;
                    let w = terrain.eased_way(cart, &res, &cells, &laid)?;
                    let trip = Trip {
                        load_kg,
                        seconds: w.seconds + leg_s(cart, leg_m + hearth_m(cells.last())),
                    };
                    let gain = c.kg * (c.lies_h - cart_h_per_kg(def, c.sheaf, trip));
                    (gain > 0.0).then_some((gain, w))
                })
                .collect();
            let weigh = |fields: &[(f64, Eased)]| {
                let runs = laid_once(std::iter::once(&to_door).chain(fields.iter().map(|f| &f.1)));
                let metres: f64 = runs.iter().map(|r| terrain.laid_m(r)).sum();
                let easing = Easing {
                    runs,
                    work_h: metres * way_h_m(ctx),
                    saves_h_year: fields.iter().map(|f| f.0).sum(),
                };
                (easing.saves_h_year * lasts - easing.work_h, easing)
            };
            let mut now = weigh(&fields);
            // Without the field whose easing costs most beyond what it spares, while that is more.
            while fields.len() > 1 {
                let mut without: Option<(usize, (f64, Easing))> = None;
                for k in 0..fields.len() {
                    let mut left = fields.clone();
                    left.remove(k);
                    let w = weigh(&left);
                    if w.0 > without.as_ref().map_or(now.0, |b| b.1.0) {
                        without = Some((k, w));
                    }
                }
                let Some((k, w)) = without else {
                    break;
                };
                fields.remove(k);
                now = w;
            }
            if !now.1.runs.is_empty() && now.0 > best.as_ref().map_or(0.0, |b| b.0) {
                best = Some(now);
            }
        }
        let (_, easing) = best?;
        let walk_m = f64::from(work.max_walk_minutes) * 60.0 * pace;
        let to_lay = easing.runs.iter().all(|r| {
            r.first().is_some_and(|&c| {
                let at = cell_centre(ctx.map, c as usize);
                f64::from((at.0 - x.home.0).hypot(at.1 - x.home.1)) <= walk_m
            })
        });
        let being_laid = easing.runs.iter().flatten().any(|&c| {
            ctx.land.ways.at(c).any(|k| {
                ctx.land.ways.list[k]
                    .segments
                    .iter()
                    .any(|s| s.built_m + 1e-3 < s.corridor_m && s.cells.contains(&c))
            })
        });
        (to_lay && !being_laid).then_some(easing)
    }

    /// The cart household `x`, holding `stores`, would make for its harvests alone, if one is
    /// worth it, and the hours a year it would spare: with none made or being made, where someone
    /// of it knows how and it holds the tool, what it spares over the cart's life, its way's
    /// laying and its timber's coming by (at `costs`, the household's own) taken off, must be more
    /// than its making takes.
    pub(crate) fn harvest_cart_wanted(
        &self,
        ctx: &Ctx,
        x: &Household,
        stores: &[f64],
        costs: &dyn Fn() -> Vec<Option<f64>>,
    ) -> Option<(usize, f64)> {
        let (vehicle, def) = Self::harvest_cart(ctx)?;
        let held = |g: usize| stores.get(g).copied().unwrap_or(0.0);
        let able = !x.members.is_empty()
            && def
                .technique
                .is_none_or(|t| self.household_knows(&x.members, t))
            && def.tool.is_none_or(|t| held(t) >= decide::MIN_TOOL)
            && ctx.land.carts.of(x.id).next().is_none();
        if !able {
            return None;
        }
        let worth = self.weigh_harvest_cart(ctx, x, (vehicle, def))?;
        let saves = worth.net_h_year(ctx.land_params.way_works.passing_life_years);
        let life = def.life_years.max(1e-9);
        if saves * life <= def.labour_h {
            return None;
        }
        // Timber it can put no figure on is not to be had, unless it lies in store.
        let timber_h = match costs().get(def.good).copied().flatten() {
            Some(h) => h * def.material_kg,
            None if held(def.good) >= def.material_kg => 0.0,
            None => return None,
        };
        let saves = saves - timber_h / life;
        (saves * life > def.labour_h).then_some((vehicle, saves))
    }

    /// The good the cart household `x` would make for its harvests is made of and the kilograms it
    /// takes, while one is worth making ([`Self::harvest_cart_wanted`]).
    pub(crate) fn harvest_cart_timber(
        &self,
        ctx: &Ctx,
        x: &Household,
        stores: &[f64],
        costs: &dyn Fn() -> Vec<Option<f64>>,
    ) -> Option<(usize, f64)> {
        let (v, _) = self.harvest_cart_wanted(ctx, x, stores, costs)?;
        let def = ctx.catalog.vehicles.get(v)?;
        Some((def.good, def.material_kg))
    }

    /// The households whose week it is weigh a cart for their harvests: those without one, whether
    /// to make one (begun with the day's other boats and carts, where its timber is in store); one
    /// with a cart at its door and no way under way, whether to lay a way for it.
    pub(super) fn review_harvest_carts(&mut self, ctx: &mut Ctx, day: i64) {
        if Self::harvest_cart(ctx).is_none() {
            return;
        }
        let review_days = i64::from(ctx.params.market.review_days.max(1));
        let due: Vec<PermanentId> = self
            .households
            .iter()
            .map(|(_, x)| x)
            .filter(|x| (x.id.get() as i64 + day).rem_euclid(review_days) == 0)
            .map(|x| x.id)
            .collect();
        for id in due {
            self.review_harvest_cart(ctx, id);
        }
    }

    /// Household `id` weighs a cart for its harvests now ([`Self::review_harvest_carts`]).
    fn review_harvest_cart(&mut self, ctx: &mut Ctx, id: PermanentId) {
        let Some(x) = self.household(id) else {
            return;
        };
        if let Some(cart) = Self::cart_at_door(ctx, x) {
            if Self::way_being_made(ctx, id).is_some() {
                return;
            }
            let easing = self.weigh_harvest_cart(ctx, x, cart).and_then(|w| w.easing);
            if let Some(e) = easing {
                Self::lay_eased(ctx, id, e);
            }
            return;
        }
        let stores = stores_now(x, ctx.now, ctx.params, &ctx.catalog.goods);
        let costs = || self.own_costs_of(ctx, x);
        if let Some((vehicle, saves)) = self.harvest_cart_wanted(ctx, x, &stores, &costs) {
            let door = cell_of(ctx.map, x.home) as u32;
            self.boat_wishes.push((id, vehicle, door, saves as f32));
        }
    }

    /// Household `id` weighs a cart for its harvests now, whatever the day, and begins it or lays
    /// a way for it: for tests.
    #[doc(hidden)]
    pub fn review_harvest_cart_for_tests(&mut self, ctx: &mut Ctx, id: PermanentId) {
        self.review_harvest_cart(ctx, id);
        self.begin_boats(ctx);
    }

    /// What a cart would be worth to household `id` for its harvests now: the hours a year it
    /// spares as the ground lies, and the hours of laying the way worth laying for it with the
    /// hours a year that spares: for tests.
    #[doc(hidden)]
    pub fn harvest_cart_worth_for_tests(
        &self,
        ctx: &Ctx,
        id: PermanentId,
    ) -> Option<(f64, Option<(f64, f64)>)> {
        let w = self.weigh_harvest_cart(ctx, self.household(id)?, Self::harvest_cart(ctx)?)?;
        Some((w.saves_h_year, w.easing.map(|e| (e.work_h, e.saves_h_year))))
    }

    /// Hours a kilogram of field `field`'s grain takes household `id` to bring home today, as those
    /// who carry it, their pay and their choices read it: for tests.
    #[doc(hidden)]
    pub fn carry_h_per_kg_for_tests(
        &self,
        ctx: &Ctx,
        id: PermanentId,
        field: PermanentId,
    ) -> Option<f64> {
        let hh = *self.hh_index.get(&id)?;
        self.carry_h_per_kg(ctx, hh, ctx.land.field_at(field)?)
    }

    /// Household `id` lays out the way `easing` for its cart: each run of its cells marked out as
    /// shaped earth a trail's tread wide, to be laid by its people's work. Its cart is reckoned
    /// from now on by the hours a year the way spares it, which each hour of laying is worth its
    /// share of.
    fn lay_eased(ctx: &mut Ctx, id: PermanentId, easing: Easing) {
        let day = ctx.now.day_index();
        for c in ctx
            .land
            .carts
            .list
            .iter_mut()
            .filter(|c| c.owner == id && c.made())
        {
            c.saves_h_year = easing.saves_h_year as f32;
        }
        ctx.land.carts.changed();
        for cells in easing.runs {
            let way = ctx.ids.allocate();
            ctx.land.ways.add(Way {
                id: way,
                begun: day,
                segments: vec![Segment {
                    cells,
                    corridor_m: TRAIL_TREAD_M as f32,
                    built_m: LAID_FROM_M,
                    usable_m: LAID_FROM_M,
                    surface: Surface::Shaped,
                    keeper: Keeper::Household(id),
                    kept: day,
                }],
                modes: WALK | CART,
                trips: 0.0,
                trips_day: day,
                rank: Rank::Lane,
                track: None,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_two_fields_share_is_laid_once() {
        let way = |runs: Vec<Vec<u32>>| Eased { seconds: 0.0, runs };
        let a = way(vec![vec![1, 2, 3], vec![9]]);
        let b = way(vec![vec![5, 2, 3, 4, 6]]);
        assert_eq!(
            laid_once([&a, &b].into_iter()),
            vec![vec![1, 2, 3], vec![9], vec![5], vec![4, 6]]
        );
        assert!(laid_once(std::iter::empty()).is_empty());
    }

    #[test]
    fn a_way_counts_for_a_cart_only_what_it_spares_beyond_its_laying() {
        let easing = |work_h: f64| Easing {
            runs: vec![vec![1]],
            work_h,
            saves_h_year: 5.0,
        };
        let worth = |easing| CartWorth {
            saves_h_year: 7.0,
            easing,
        };
        assert_eq!(worth(None).net_h_year(10.0), 7.0);
        assert_eq!(worth(Some(easing(20.0))).net_h_year(10.0), 10.0);
        assert_eq!(worth(Some(easing(80.0))).net_h_year(10.0), 7.0);
    }
}
