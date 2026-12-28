//! Everything that a group of households remembers, sorted by what becomes of it when the group is cut in two, when two become one, and
//! when one begins.
//!
//! | | Cut in two | Two become one | One begins with people of another |
//! |---|---|---|---|
//! | [`Sums`]: what all of them have, use and do together | each side has its part by heads | added up | as large a part as they were of the other |
//! | [`Means`]: what is true of one of them, taken all in all | both go on with the same | blended by heads | the same |
//! | [`Habits`]: what they go by | both go on with the same | whoever comes falls in with those who are there | the same |
//! | [`Holds`]: what stands in the books in their name | goes whole, with the promise | one list | nothing yet: the promises come after them |
//! | [`Days`]: when they last did something | both go on with the same | of those who are there | the same |
//! | [`Coming`]: what is on its way to a group without a purse | stays | | nothing |
//!
//! Beside these stands in [`crate::group::Group`] itself what tells one group from another, its people, and what they have lived through, which
//! has a rule of its own ([`judging::Lived`]).

use crate::cures::Healed;
use crate::group::{Able, Held, Slot, WantNow, Week};
use crate::kit::{Kit, LEVELS};
use crate::making::Bench;
use crate::own::Own;
use crate::placed::{AtBank, Placed, PutIn};
use base::*;
use serde::{Deserialize, Serialize};

/// What all of a group have, use and do together: rooms, bread for a week, pounds a year. With twice the people it is twice as much.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Sums {
    pub wants: Vec<WantNow>,
    pub slots: Vec<Slot>,
    pub able: Able,
    /// What it does on ground of its own, and has from there.
    pub own: Own,
    /// Houses of its own among its rooms, and those of its people who have no roof ([`crate::roofs`]).
    pub roofs: crate::roofs::Roofs,
    pub benches: Vec<Bench>,
    /// All rooms it lives in, and those of them that it will still have in a month.
    pub rooms: f32,
    pub lasting: f32,
    /// Of the lasting ones those that it rents, in the streets of the town and in the lanes of its villages.
    pub leased: [f32; 2],
    /// Grown people it takes to eat as much as it does.
    pub mouths: f32,
    /// Hours of housework a day that things and services give back.
    pub spared: f32,
    /// Units of help in the house bought on the spot since the last week was added up.
    pub helped: f32,
    /// Kilograms of tobacco smoked since its people were last counted.
    pub smokes: f32,
    /// By level of school: months of it to be bought in a year, and those bought since its people were last counted.
    pub school_need: [f32; LEVELS],
    pub school_had: [f32; LEVELS],
    /// Of students: months at a university that are paid for and not yet shared out among them
    /// ([`crate::studies`]).
    pub places: f32,

    /// Coin at hand and with a bank, less what belongs to the benches, as of the last look.
    pub last_coin: Coin,
    pub week: Week,
    /// Pounds a year for the whole group, slowly, by where they came from.
    pub income: [f32; 5],
    pub rent: f32,
    /// Pounds a year that go without anything bought: taxes, help for kin.
    pub taken: f32,
    /// Tonnes that the carrier brought out to its people in the villages or took to town for
    /// them, and has not been paid for yet.
    pub carried_t: f32,
    /// Pounds a year that it pays him, slowly.
    pub freight: f32,
    /// Pounds a year that it means to spend, as it last reckoned.
    pub spends: f32,
    /// Pounds that it would have in the drawer ([`crate::stores`]).
    pub drawer: f32,
}

/// What is true of one of them, taken all in all: how well he lives, how much of his trade he has. With twice the people it is the same.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Means {
    /// How much of the trade its people have, 0 to 1, and which share of the women and of
    /// the men have learnt it at all.
    pub skill: f32,
    pub learnt: [f32; 2],
    pub school: f32,
    /// How well it lives, and how well its people lived as children: what each of them really
    /// buys, in bare livings of the first year, by prices linked from year to year
    /// ([`crate::living`]).
    pub life: f32,
    pub childhood: f32,
    /// How well it has lived over the last years. A year worse than that puts children off.
    pub usual: f32,
    /// Food eaten beside the least a body can live on, over some weeks. 1 is the least.
    pub body: f32,
    pub hungry_months: f32,
    /// What it has had of everything that heals, by place in `Kit::heals`.
    pub healed: Vec<Healed>,
    /// And of everything that is used up, year by year. Only for its card.
    pub table: crate::table::Table,
    /// What each grown person smoked in a year, some years ago and a generation ago: kilograms.
    pub smoked: [f32; 2],
    /// The part of it that came from the country or over the sea and has not met what goes about in
    /// a town.
    pub fresh: f32,
    /// The part of its people who sleep in the streets of the town.
    pub inside: f32,
    /// The part of its people whose work is in the town, and the part whose work is out there ([`crate::near`]).
    pub near: [f32; 2],
    /// Children that each couple would have had by now and has not, for want of food or in a bad
    /// year. They come when it is over.
    pub put_off: f32,
    /// The part of its couples that has as many children as it wants and no more.
    pub plans: f32,
    /// Children a couple here would like to see grow up, and what each of them costs beside what a
    /// couple has. Thought over once a year.
    pub wish: f32,
    pub child_costs: f32,
    /// The share of its grown people who died since things were last handed down.
    pub died: f32,
}

/// What they go by: what they think a coin worth, how long they send a child to school, what they look for when they have no work.
/// It is thought over anew now and then, and until then whoever founds a group goes on as he did, and whoever comes to one does as they do there.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Habits {
    /// The logarithm of what a coin more is worth to it (units of worth a pound).
    pub ln_worth: f64,
    pub poor: bool,
    /// What a pound more would save it in a year, beside what it asks for waiting, if it has not enough for all that
    /// it would keep ([`crate::stores`]).
    pub tight: f32,
    /// The age to which it means to keep its children at school, and by level of school the share of what it needs that was had lately.
    pub school_to: f32,
    pub school_got: [f32; LEVELS],
    /// Share of its homes in which each gate is open, by place in `Kit::gates`.
    pub gates: Vec<f32>,
    /// The trade it takes up when its own has no place, and for whoever has none.
    pub other: Option<TradeId>,
    /// And the one that its women take up: not always the same, for a wheel asks for no strength and
    /// nobody keeps them from it.
    pub hers: Option<TradeId>,
    /// What an hour of rest is worth to it beside what it is to whoever is at work all the year, 0 to 1.
    pub rests: f32,
    /// Pounds that an hour at the bench has brought lately.
    pub bench_hour: f32,
    /// Weeks that hands have been looking for work.
    pub idle_weeks: f32,
    /// The part of its homes from which somebody goes to another town for what is bought seldom.
    pub goes: f32,
    /// The town to which some of them mean to go for work ([`crate::season`]).
    pub away: Option<crate::season::Away>,
    /// Its childhood is known. The first people of a region are given theirs when they have
    /// lived for a year and it can be told how they really live.
    pub grew: bool,
}

/// What stands in the books in their name, as it was at the last look, once a week: promises and coin that is out. A promise belongs to one of
/// them and goes with him whole.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Holds {
    pub jobs: Vec<Held>,
    /// Whoever is in its own service, and lives in its house ([`crate::servants`]).
    pub servants: Vec<Held>,
    pub leases: Vec<DealId>,
    /// Streets in which it lets rooms to others.
    pub lets: Vec<StreetId>,
    /// Small shops of their own in the town ([`crate::shop`]).
    pub shops: Vec<crate::shop::Shop>,
    /// Has shares, ground or houses that bring something in.
    pub owns: bool,
    /// Coin that is out with others, and coin that was put into something since the last look ([`crate::placed`]).
    pub placed: Vec<Placed>,
    pub put_in: Vec<PutIn>,
    /// What lies with banks for them, and what banks owe it in all.
    pub at_bank: Vec<AtBank>,
    pub savings: Vec<DealId>,
    pub saved: Coin,
    /// Pounds of interest a year on what others owe it: stock of the state, above all.
    pub lends: f32,
    /// What others owe it in all, if they pay.
    pub lent: Coin,
    /// How the benches stand with those who sell it stuff, and how much coin is due to them within the month.
    pub trust: board::TrustLine,
    pub bound: f32,
    /// Coin in the purse that belongs to the benches and not to the family ([`crate::making::turns_over`]).
    pub turns: f32,
}

/// When they last did something that is done now and then.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Days {
    pub since: Day,
    pub counted: Day,
    pub reckoned: Day,
    pub looked_round: Day,
    pub thought: Day,
    /// The last day on which its line on the board changed.
    pub touched: Day,
}

/// What is on its way to a group that has only just begun.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Coming {
    /// Coin and goods it is to be given when its purse opens. Only on the first day.
    pub first: Option<Coin>,
    pub fed_first: bool,
    /// What stands in its house on the first day, and lies beside its bench.
    pub given: Vec<(GoodId, Amount)>,
    /// The day on which its first coin arrives. It does not reckon before that.
    pub coin_comes: Option<Day>,
    /// The day on which its things come over from the group that its people were part of, when their
    /// land has gone to another market ([`crate::along`]). Until then it goes on as before.
    pub unpacks: Option<Day>,
}

impl Sums {
    pub fn new(kit: &Kit) -> Sums {
        Sums {
            wants: vec![WantNow::default(); kit.wants.len()],
            slots: vec![Slot::default(); kit.slots.len()],
            able: Able::default(),
            own: Own::default(),
            roofs: Default::default(),
            benches: Vec::new(),
            rooms: 0.0,
            lasting: 0.0,
            leased: [0.0; 2],
            mouths: 0.0,
            spared: 0.0,
            helped: 0.0,
            smokes: 0.0,
            school_need: [0.0; LEVELS],
            school_had: [0.0; LEVELS],
            places: 0.0,
            last_coin: Coin::NONE,
            week: Week::default(),
            income: [0.0; 5],
            rent: 0.0,
            taken: 0.0,
            carried_t: 0.0,
            freight: 0.0,
            spends: 0.0,
            drawer: 0.0,
        }
    }
}

impl Means {
    pub fn new(kit: &Kit, since: Day) -> Means {
        Means {
            skill: 1.0,
            learnt: [1.0; 2],
            school: 0.0,
            life: 1.5,
            childhood: 1.5,
            usual: 1.5,
            body: 1.4,
            hungry_months: 0.0,
            healed: vec![Healed::default(); kit.heals.len()],
            table: crate::table::Table::new(since),
            smoked: [0.0; 2],
            fresh: 0.0,
            inside: 0.0,
            near: [0.0; 2],
            put_off: 0.0,
            plans: 0.0,
            wish: 0.0,
            child_costs: 0.0,
            died: 0.0,
        }
    }
}

impl Habits {
    pub fn new(kit: &Kit) -> Habits {
        Habits {
            ln_worth: 0.0,
            poor: false,
            tight: 0.0,
            school_to: 0.0,
            school_got: [0.0; LEVELS],
            gates: vec![0.0; kit.gates.len()],
            other: kit.common,
            hers: None,
            rests: 0.5,
            bench_hour: 0.0,
            idle_weeks: 0.0,
            goes: 0.0,
            away: None,
            grew: true,
        }
    }
}

impl Days {
    pub fn new(since: Day) -> Days { Days { since, counted: since, reckoned: since, looked_round: since, thought: since, touched: since } }
}
