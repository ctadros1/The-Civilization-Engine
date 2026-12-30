//! The ledger (ADR-0006 §3): every movement of goods between holders (households, firms and
//! polities, ADR-0013 §4) is one operation that moves exact quantities and carries its channel. A
//! transfer that cannot be covered does not happen, so stores are never driven below zero, and
//! over all holders goods are conserved: a transfer counts as given by one holder and received by
//! the other (see `Population::transfer`).

use civ_core::{PermanentId, SimTime};

/// Why goods moved between holders (ADR-0006 §3; research 08-06 §1.1, 08-11 §1.1). Codes are
/// part of saves and the boundary: never renumber.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Channel {
    /// Need-based help, with no debt kept (research 08-11 §1.1).
    Gift = 1,
    /// A kill shared out among a settlement's households.
    Share = 2,
    /// A new household's share of what its people's households held.
    Allocation = 3,
    /// What a household that is no more leaves to the household its people join.
    Inherit = 4,
    /// Goods for goods.
    Barter = 5,
    /// Goods for the settlement's commodity money.
    Sale = 6,
    /// A firm's owners put goods in or draw them out (slice J).
    Owner = 7,
    /// Wages a firm pays for work (slice J).
    Wage = 8,
    /// A tenant's share of a let field's grain to its holder (slice K, ADR-0007 §3).
    Rent = 9,
    /// A household's share of its threshed grain into its polity's common store (ADR-0013 §4).
    Levy = 10,
    /// Food from a polity's common store to a household that asked (ADR-0013 §4).
    Relief = 11,
    /// Food taken from a household's store without its leave (M4b slice AA, ADR-0015 §2).
    Take = 12,
    /// Food given back to a household that was taken from, as it demanded or a gathering found
    /// (ADR-0015 §5).
    Restitution = 13,
    /// Food to a household taken from beyond what was taken, as a gathering's finding imposed
    /// (M4b slice AB; research 09-07 §1.2).
    Compensation = 14,
    /// Food to the polity's common store, as a gathering's finding imposed (M4b slice AB).
    Fine = 15,
    /// Food a taker's household paid a watcher to say nothing (M4b slice AC, ADR-0015 §6).
    Bribe = 16,
    /// A member's household's share of its threshing to its faction's store (M4c slice AH,
    /// ADR-0017 §2).
    Dues = 17,
    /// Goods a polity's store set aside for a payment an agreement owes, and handed over to the
    /// other's store (M5c slice AV, ADR-0020 §7).
    Agreement = 18,
    /// Goods a member's household owes the polity's store on what it bought at another
    /// settlement's door, as a duty imposes (M7c slice BV, ADR-0026 §1).
    Duty = 19,
    /// Food the keeper of a polity's store drew from it for their own household (M7c slice BY,
    /// ADR-0026 §4).
    Diverted = 20,
    /// Goods a household lent another, to be repaid (M7d slice CA, ADR-0027 §1).
    Lent = 21,
    /// Goods a household repaid on what it was lent (M7d slice CA).
    Repaid = 22,
    /// Metal, and the fuel to strike it, a household brought to its polity's mint (M7d slice
    /// CE2b, ADR-0027 §6).
    Mint = 23,
    /// A load in transit unloaded into its owner's store (M8b slice CO, ADR-0029 §3).
    Carried = 24,
    /// What a household paid a polity's store for a plan's parcel, once (M8c slice CU, ADR-0030
    /// §4).
    GroundFee = 25,
    /// A year's ground rent paid a polity's store for a plan's parcel (M8c slice CU, ADR-0030 §4).
    GroundRent = 26,
    /// The share of what was ground that a mill's owner keeps for grinding (M10a slice DR).
    Toll = 27,
    /// The share of another household's goods a line's keeper keeps for carrying them on its
    /// train (M10b slice DX).
    Freight = 28,
    /// What a rider pays a train's operator for a ride (M10b slice DX, fourth part).
    Fare = 29,
    /// What a household pays a gasworks for the gas its burners burned, by the meter (M10b slice
    /// DY, fourth part).
    Gas = 30,
    /// What a household pays someone of another for tending its ill on its call, a day's fee
    /// for each day of care (M10c slice DZ, second part; ADR-0035 §2).
    Fee = 31,
    /// Goods a household leaves with another to keep under its roof, taken back, and the
    /// keeper's fee taken from them (M10d slice EG, second part; ADR-0027 §4).
    Custody = 32,
    /// Notes presented at their issuer's door and the good they are redeemed in (M10d slice EH;
    /// brief m10-money §9).
    Redeemed = 33,
    /// What a household pays a station for the current its home was served, by the meter (M11a,
    /// fifth part; ADR-0036 §6).
    Wire = 34,
    /// What a household pays an office for a telegram it hands in (M11c; ADR-0036 §8).
    Telegraph = 35,
    /// What a household on a refuse round pays its keeper for a call, in food (M11f, third part;
    /// ADR-0038 §4).
    Refuse = 36,
}

impl Channel {
    /// Every channel, in code order.
    pub const ALL: [Channel; 36] = [
        Channel::Gift,
        Channel::Share,
        Channel::Allocation,
        Channel::Inherit,
        Channel::Barter,
        Channel::Sale,
        Channel::Owner,
        Channel::Wage,
        Channel::Rent,
        Channel::Levy,
        Channel::Relief,
        Channel::Take,
        Channel::Restitution,
        Channel::Compensation,
        Channel::Fine,
        Channel::Bribe,
        Channel::Dues,
        Channel::Agreement,
        Channel::Duty,
        Channel::Diverted,
        Channel::Lent,
        Channel::Repaid,
        Channel::Mint,
        Channel::Carried,
        Channel::GroundFee,
        Channel::GroundRent,
        Channel::Toll,
        Channel::Freight,
        Channel::Fare,
        Channel::Gas,
        Channel::Fee,
        Channel::Custody,
        Channel::Redeemed,
        Channel::Wire,
        Channel::Telegraph,
        Channel::Refuse,
    ];

    /// The channel with this code.
    pub fn from_code(code: u8) -> Option<Channel> {
        Channel::ALL.into_iter().find(|c| *c as u8 == code)
    }

    /// Plain-English label.
    pub fn label(self) -> &'static str {
        match self {
            Channel::Gift => "gift",
            Channel::Share => "share",
            Channel::Allocation => "household share",
            Channel::Inherit => "inheritance",
            Channel::Barter => "barter",
            Channel::Sale => "sale",
            Channel::Owner => "owner",
            Channel::Wage => "wage",
            Channel::Rent => "rent",
            Channel::Levy => "levy",
            Channel::Relief => "relief",
            Channel::Take => "taking",
            Channel::Restitution => "restitution",
            Channel::Compensation => "compensation",
            Channel::Fine => "fine",
            Channel::Bribe => "payment to say nothing",
            Channel::Dues => "dues",
            Channel::Agreement => "agreement",
            Channel::Duty => "duty",
            Channel::Diverted => "diverted",
            Channel::Lent => "lent",
            Channel::Repaid => "repaid",
            Channel::Mint => "brought to the mint",
            Channel::Carried => "carried home",
            Channel::GroundFee => "ground fee",
            Channel::GroundRent => "ground rent",
            Channel::Toll => "toll",
            Channel::Freight => "freight",
            Channel::Fare => "fare",
            Channel::Gas => "gas by the meter",
            Channel::Fee => "fee for care",
            Channel::Custody => "kept for another",
            Channel::Redeemed => "redeemed",
            Channel::Wire => "current by the meter",
            Channel::Telegraph => "telegram",
            Channel::Refuse => "refuse round fee",
        }
    }
}

/// One leg of a transfer: `amount` of good `good` (in its unit) from household `from` to
/// household `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    /// The household that gives.
    pub from: PermanentId,
    /// The household that receives.
    pub to: PermanentId,
    /// The good, by index in the catalog's goods.
    pub good: usize,
    /// How much, in the good's unit.
    pub amount: f64,
}

/// A trade, as a settlement's market remembers it: `units` of `good` went from `seller` to
/// `buyer` for `paid` of `payment`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trade {
    /// When.
    pub at: SimTime,
    /// The household that sold.
    pub seller: PermanentId,
    /// The household that bought.
    pub buyer: PermanentId,
    /// What was sold, by index in the catalog's goods.
    pub good: u16,
    /// How much of it, in its unit.
    pub units: f32,
    /// What it was paid in.
    pub payment: u16,
    /// How much of that.
    pub paid: f32,
    /// Barter, or a sale for the settlement's money.
    pub channel: Channel,
    /// The buyer's settlement, when it is not the market's own (M5b slice AP, ADR-0019 §4).
    pub from: Option<PermanentId>,
}

/// Amounts of each good moved between households, by channel, since the counters began:
/// counters for reports, not world state, never saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transfers {
    by: Vec<Vec<f64>>,
}

impl Transfers {
    /// Counts `amount` of good `good` moved by `channel`.
    pub fn add(&mut self, channel: Channel, good: usize, amount: f64) {
        if amount == 0.0 || !amount.is_finite() {
            return;
        }
        let c = channel as usize;
        if self.by.len() <= c {
            self.by.resize(c + 1, Vec::new());
        }
        let row = &mut self.by[c];
        if row.len() <= good {
            row.resize(good + 1, 0.0);
        }
        row[good] += amount;
    }

    /// The amount of good `good` moved by `channel`.
    pub fn get(&self, channel: Channel, good: usize) -> f64 {
        self.by
            .get(channel as usize)
            .and_then(|row| row.get(good))
            .copied()
            .unwrap_or(0.0)
    }
}

/// One movement of goods between holders, as [`heard`] gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    /// Why it moved.
    pub channel: Channel,
    /// Who gave it.
    pub from: PermanentId,
    /// Who had it.
    pub to: PermanentId,
    /// What moved, by index in the catalog's goods.
    pub good: usize,
    /// How much of it, in its unit.
    pub amount: f64,
}

thread_local! {
    /// What this thread's worlds moved since it was last asked, while someone listens.
    static EAR: std::cell::RefCell<Option<Vec<Heard>>> = const { std::cell::RefCell::new(None) };
}

/// Begins to keep each movement of goods the worlds lived on this thread make, for a reading that
/// must know who had what from whom: [`Transfers`] counts by channel and good alone. It is no part
/// of any world, nothing in a world reads it, and while nobody listens nothing is kept.
pub fn listen() {
    EAR.with_borrow_mut(|e| *e = Some(Vec::new()));
}

/// Stops listening, and lets go of what was not yet asked for.
pub fn stop_listening() {
    EAR.with_borrow_mut(|e| *e = None);
}

/// What moved since [`listen`] or this was last called, in the order it moved (a trade is what was
/// sold and then what was paid): nothing, unless someone listens.
pub fn heard() -> Vec<Heard> {
    EAR.with_borrow_mut(|e| e.as_mut().map(std::mem::take).unwrap_or_default())
}

/// Goods moved: kept for whoever listens.
pub(crate) fn tell(moved: Heard) {
    EAR.with_borrow_mut(|e| {
        if let Some(kept) = e {
            kept.push(moved);
        }
    });
}

/// One stretch of work at a field, as [`heard_at_fields`] gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldWork {
    /// Who worked: someone of the field's household, or a hired hand.
    pub who: PermanentId,
    /// The household whose field it is.
    pub household: PermanentId,
    pub field: PermanentId,
    pub task: civ_land::FieldTask,
    /// Hours of a capable adult's work, as [`Margins::field_h`] counts them.
    pub hours: f64,
}

thread_local! {
    /// The work at fields of this thread's worlds since it was last asked, while someone listens.
    static FIELD_EAR: std::cell::RefCell<Option<Vec<FieldWork>>> =
        const { std::cell::RefCell::new(None) };
}

/// Begins to keep each stretch of field work the worlds lived on this thread do, for a reading that
/// must know who worked: [`Margins::field_h`] counts by task alone. As with [`listen`], it is no
/// part of any world, nothing in a world reads it, and while nobody listens nothing is kept.
pub fn listen_at_fields() {
    FIELD_EAR.with_borrow_mut(|e| *e = Some(Vec::new()));
}

/// Stops listening at the fields, and lets go of what was not yet asked for.
pub fn stop_listening_at_fields() {
    FIELD_EAR.with_borrow_mut(|e| *e = None);
}

/// The field work done since [`listen_at_fields`] or this was last called, in the order it was
/// done: nothing, unless someone listens.
pub fn heard_at_fields() -> Vec<FieldWork> {
    FIELD_EAR.with_borrow_mut(|e| e.as_mut().map(std::mem::take).unwrap_or_default())
}

/// Field work done: kept for whoever listens.
pub(crate) fn tell_at_fields(done: FieldWork) {
    FIELD_EAR.with_borrow_mut(|e| {
        if let Some(kept) = e {
            kept.push(done);
        }
    });
}

/// What the harvest's margins gave since the counters began (§8 18, first): reaping hired and
/// grain gleaned, for the dashboard's report. Counters for reports, not world state, never saved;
/// no decision reads them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Margins {
    /// Times a hired reaper was paid for a session on another household's field.
    pub reapings: u32,
    /// Hours of a capable adult's reaping those sessions gave.
    pub reaped_h: f64,
    /// What they were paid, kilograms of the crops' grain.
    pub reaped_paid_kg: f64,
    /// Grain gleaned, kilograms, by those who could earn the harvest wage (§8 17, fourth, slice
    /// 2: of an age to work for hire) and by the others.
    pub gleaned_able_kg: f64,
    pub gleaned_other_kg: f64,
    /// Hours of a capable adult's work carrying sheaves home took (own and hired: the loads'
    /// walks and loading), and the grain carried, kilograms (the owner's choice of 2026-11-30).
    pub carried_h: f64,
    pub carried_kg: f64,
    /// Grain lost in sheaves left lying at the field, kilograms.
    pub sheaves_lost_kg: f64,
    /// Hours of a capable adult's field work given, by task in [`civ_land::FieldTask::ALL`]'s
    /// order (own and hired): what sessions gave, which may pass what the task took (carrying's
    /// took `carried_h`).
    pub field_h: [f64; 7],
    /// Sessions of work for hire paid as agreed at the offer, by [`WageKind`] (the fixed-wage
    /// candidate, ADR-0006 §5 as amended 2026-12-16).
    pub agreed: [AgreedWages; WageKind::ALL.len()],
    /// Prepared fields with sowing done kept at their sowing window's close as a sown share
    /// (`docs/briefs/partial-sowing.md` §5.3), and the hectares under those shares.
    pub sowing_kept: u32,
    pub sowing_kept_ha: f64,
    /// Seed sown into prepared ground that lapsed at its window's close (less than a minute's
    /// sowing, [`civ_land::KEPT_SOWING_H`]), kilograms.
    pub sowing_lapsed_seed_kg: f64,
}

/// Work for hire, by what the session was taken up for: field work by its task when offered,
/// or work at a workshop. Indexes [`Margins::agreed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WageKind {
    Reap = 0,
    Carry = 1,
    Thresh = 2,
    /// Preparing ground and sowing, offered together.
    Sow = 3,
    Workshop = 4,
}

impl WageKind {
    /// Every kind, in index order.
    pub const ALL: [WageKind; 5] = [
        WageKind::Reap,
        WageKind::Carry,
        WageKind::Thresh,
        WageKind::Sow,
        WageKind::Workshop,
    ];

    /// The kind of field work offered as `task`, if it is offered for hire.
    pub fn of_task(task: civ_land::FieldTask) -> Option<WageKind> {
        use civ_land::FieldTask;
        match task {
            FieldTask::Reap => Some(WageKind::Reap),
            FieldTask::Carry => Some(WageKind::Carry),
            FieldTask::Thresh => Some(WageKind::Thresh),
            FieldTask::Prepare | FieldTask::Sow => Some(WageKind::Sow),
            _ => None,
        }
    }
}

/// What sessions of one kind of work for hire were promised and paid (research 08-10 §2.4:
/// wages promised, accrued and paid kept apart), counted only for sessions taken up on an
/// agreement. Pay is in units of the goods agreed (kilograms of grain for field work). Counters
/// for reports, never saved; no decision reads them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AgreedWages {
    /// Sessions taken up, and at acceptance the hours of their work steps and the pay those
    /// hours would earn at the agreed rate, as the worker weighed it.
    pub taken: u32,
    pub promised_h: f64,
    pub promised: f64,
    /// Sessions paid, the hours of a capable adult's work paid for, and the pay.
    pub paid_sessions: u32,
    pub paid_h: f64,
    pub paid: f64,
    /// What the rate read at the work (the rule before agreements) would have paid for the same
    /// hours, and the sessions where that rate or good differed from the agreed one.
    pub read_at_work: f64,
    pub drifted: u32,
    /// Pay the employer could not make at the agreed rate: field work stopped short of what the
    /// hand would otherwise have done, nothing owed; a workshop's wage owed as a claim.
    pub short: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_keep_their_codes() {
        for c in Channel::ALL {
            assert_eq!(Channel::from_code(c as u8), Some(c));
        }
        assert_eq!(Channel::from_code(0), None);
        assert_eq!(Channel::Sale as u8, 6);
    }

    #[test]
    fn moved_goods_are_counted_by_channel() {
        let mut m = Transfers::default();
        m.add(Channel::Gift, 2, 1.5);
        m.add(Channel::Gift, 2, 0.5);
        m.add(Channel::Barter, 0, 3.0);
        assert_eq!(m.get(Channel::Gift, 2), 2.0);
        assert_eq!(m.get(Channel::Barter, 0), 3.0);
        assert_eq!(m.get(Channel::Sale, 0), 0.0);
        assert_eq!(m.get(Channel::Gift, 9), 0.0);
    }
    #[test]
    fn goods_are_heard_only_while_someone_listens() {
        let id = |n| PermanentId::from_raw(n).expect("an id");
        let moved = Heard {
            channel: Channel::Gift,
            from: id(1),
            to: id(2),
            good: 3,
            amount: 4.0,
        };
        tell(moved);
        assert!(heard().is_empty(), "nobody listened");
        listen();
        tell(moved);
        tell(Heard {
            amount: 1.0,
            ..moved
        });
        assert_eq!(
            heard().iter().map(|m| m.amount).collect::<Vec<_>>(),
            [4.0, 1.0]
        );
        assert!(heard().is_empty(), "each is given once");
        tell(moved);
        stop_listening();
        assert!(heard().is_empty());
        tell(moved);
        assert!(heard().is_empty(), "and nobody listens now");
    }

    #[test]
    fn work_at_fields_is_heard_only_while_someone_listens_there() {
        let id = |n| PermanentId::from_raw(n).expect("an id");
        let done = FieldWork {
            who: id(1),
            household: id(2),
            field: id(3),
            task: civ_land::FieldTask::Prepare,
            hours: 4.0,
        };
        listen();
        tell_at_fields(done);
        assert!(heard_at_fields().is_empty(), "nobody listened there");
        listen_at_fields();
        let hired = FieldWork {
            who: id(9),
            hours: 1.5,
            ..done
        };
        tell_at_fields(done);
        tell_at_fields(hired);
        assert_eq!(heard_at_fields(), [done, hired]);
        assert!(heard_at_fields().is_empty(), "each is given once");
        assert!(heard().is_empty(), "no goods moved");
        tell_at_fields(done);
        stop_listening_at_fields();
        tell_at_fields(done);
        assert!(heard_at_fields().is_empty(), "and nobody listens now");
        stop_listening();
    }
}
