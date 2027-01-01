//! Matter stays: where everything is that people dug, grew, made, wore out and left (design page 6; treaty
//! "Matter stays").
//!
//! The books count goods and know nothing of what these are made of. Here every run in the books, every tonne
//! dug and every wall that comes down is laid on the scales. What goes into a thing and does not come out with it
//! goes somewhere that has a name: onto a heap at that place, into the air, the soil or the rivers, into walls. So
//! the same tonnes of iron, lead and carbon are in the region on every day of its history, and only what they are
//! in changes. What is lost is order, and getting it back is work: a heap is laid out as a lode for
//! whoever digs (`Land::beds`, with [`land::Lode::heap`]), with its share of each stuff for a grade.
//!
//! Everything is in tonnes of stuffs (`facts::stuffs`). The sums are fractions, since nobody pays with them: what
//! changes hands is an [`Amount`] like any other.
//!
//! | Place | What it is |
//! |---|---|
//! | goods | in stores, houses, shops and barns, by what really went into those that lie there |
//! | walls | houses, works, machines that are fitted, ways |
//! | heaps | `Land::heaps`: the rubbish of a town, the tip of a works, the bank of a mine, a ruin |
//! | ground | the beds of ore that were there when the counting began |
//! | soil | fields and woods: what crops take, and dung, meals and rot give back |
//! | air, water | smoke and breath; what rain washes away |
//! | in hand | in vats, pits and kilns until it is ready |
//! | raised | dug today and brought home tomorrow |
//! | coin | struck from silver |
//! | outside | what somebody brought by the player's hand, or laid out on a first day |
//! | nowhere | what a recipe gives beyond what goes into it. It should be nought, and shows faults in the facts |

use crate::World;
use base::*;
use board::{Board, MatterPage, Tray};
use books::{BookAct, Rest, Why};
use facts::stuffs::{Falls, MOST_STUFFS, NOTHING, Row, StuffKind};
use facts::{Catalogue, How, Old, Origin};
use land::{Down, GroundAct, Heap, HeapPlace, Lode, OnFarm};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ways::{PieceWhat, WayAct};

base::givens! { pub GIVENS:
    /// Kilograms of a stuff in a heap below which nobody goes to look for it, and of a thing that is still whole.
    WORTH_A_LOOK = 1000.0, "kg", Chosen, "a cartload";
    WORTH_A_HAND = 50.0, "kg", Chosen, "a door, or as much as two carry";
    /// Of the clean ore that is broken, the part that the washing floor loses, where ore is lean enough to be
    /// washed. It lies on the bank with the rock.
    WASHED_AWAY = 0.1, "share", Unchecked, "the rest of `matter`'s SAVED";
    /// Tonnes of earth on a square metre that roots reach.
    TOPSOIL = 0.4, "t/m2", WorkedOut, "thirty centimetres at 1.3 t a cubic metre";
    /// Tonnes on a square metre of heap, for the ground it covers.
    HEAPED = 3.0, "t/m2", Chosen, "two metres high, loose";
}


/// Places other than goods and heaps, which are counted by themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(usize)]
pub enum Account { Ground, Soil, Air, Water, Walls, InHand, Raised, Coin, Outside, Nowhere }
pub const ACCOUNTS: [&str; 10] = ["ground", "soil", "air", "water", "walls", "in_hand", "raised", "coin", "outside", "nowhere"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum To { Of(Account), Heap(HeapPlace) }

/// What really went into the measures of a good that lie there now.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Kind { measures: f64, row: Vec<f64>, /// Tonnes of it that had been something else before.
    old: f64 }

impl Kind {
    /// Of so many measures, where `in_all` are taken before the ledger is written again: which part of all that lay there goes with them, and how many measures are beyond that.
    fn shares(&self, measures: f64, in_all: f64) -> (f64, f64) {
        let in_all = in_all.max(measures).max(self.measures);
        (measures / in_all, measures * (1.0 - self.measures / in_all))
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Ledger {
    /// Days lived, until it began.
    lived: u32,
    /// The day on which the counting began.
    since: Option<Day>,
    /// By [`Account`], and then by stuff.
    now: Vec<Vec<f64>>,
    start: Vec<Vec<f64>>,
    /// Goods and heaps on that day.
    start_goods: Vec<f64>,
    start_heaps: Vec<f64>,
    kinds: Vec<Kind>,
    places: BTreeMap<HeapPlace, HeapId>,
    /// Which bed stands for which ore in which heap; and beds whose heap is gone, by their ore.
    lodes: BTreeMap<(HeapId, OreId), BedId>,
    spare: BTreeMap<OreId, Vec<BedId>>,
    /// Measures of each good that came out of heaps: in a year, gliding, and ever since.
    won: Vec<[f64; 2]>,
    /// And of each that were dug at all, out of heaps and out of the ground: in a year, gliding in step with those.
    dug: Vec<f64>,
    /// Pounds for one of each good, on the mean of the towns that sell it; without end where nobody does. Once a month.
    worth: Vec<f64>,
    /// Tonnes of everything that ever went over the scales.
    moved: f64,
    /// Tonnes that came out of the making of each good and had never gone in.
    faults: BTreeMap<GoodId, f64>,
}

/// Runs of one kind in one place on one day: the same goods for the same reason, by whomever.
#[derive(Clone, Debug)]
struct Lot { who: Party, town: TownId, why: Why, rest: Rest, takes: Vec<(GoodId, f64)>, gives: Vec<(GoodId, f64)>, of: Vec<(GoodId, f64)> }

/// What one thread has noted of the runs that it carried out, by what they are alike in.
#[derive(Default)]
pub(crate) struct Lots {
    by: BTreeMap<u64, Lot>,
    /// What families ate, burnt and wore out at home: neither the stuff of their benches nor the seed of their fields.
    pub homes: BTreeMap<GoodId, i64>,
}

impl Lots {
    /// In the order of the threads' work, which is the same on every machine.
    pub fn join(&mut self, other: Lots) {
        for (good, much) in other.homes { *self.homes.entry(good).or_default() += much; }
        for (key, lot) in other.by {
            match self.by.get_mut(&key) {
                None => { self.by.insert(key, lot); }
                Some(l) => for (sums, more) in [(&mut l.takes, lot.takes), (&mut l.gives, lot.gives), (&mut l.of, lot.of)] {
                    for (sum, x) in sums.iter_mut().zip(more) { sum.1 += x.1; }
                },
            }
        }
    }
}

const WHYS: [Why; 12] = [Why::Grown, Why::Dug, Why::Made, Why::UsedUp, Why::Eaten, Why::Burnt, Why::Built, Why::Spoiled, Why::Lost, Why::Scrapped, Why::ByHand, Why::Moved];

/// What the scales have to see on a day. Lent to every thread.
#[derive(Clone, Copy)]
pub(crate) struct Scales<'a> { facts: &'a Catalogue, board: &'a Board, ledger: &'a Ledger, on: bool }

/// What one thread has weighed.
#[derive(Default)]
pub(crate) struct Slip { to: Vec<(To, Box<Row>)>, goods: BTreeMap<GoodId, (f64, f64, Box<Row>)>, faults: BTreeMap<GoodId, f64>, moved: f64 }

impl Slip {
    fn put(&mut self, to: To, row: &Row, times: f64) {
        if row.iter().all(|x| *x == 0.0) { return; }
        let n = self.to.iter().position(|x| x.0 == to).unwrap_or_else(|| {
            self.to.push((to, Box::new(NOTHING)));
            self.to.len() - 1
        });
        for (a, b) in self.to[n].1.iter_mut().zip(row) { *a += b * times; }
    }
    fn falls(&mut self, here: HeapPlace, falls: &Falls) {
        self.put(To::Heap(here), &falls.here, 1.0);
        self.put(To::Of(Account::Air), &falls.air, 1.0);
        self.put(To::Of(Account::Soil), &falls.soil, 1.0);
        self.put(To::Of(Account::Nowhere), &falls.nowhere, 1.0);
    }
    fn fault(&mut self, good: GoodId, nowhere: &Row) {
        let tonnes: f64 = nowhere.iter().map(|x| x.abs()).sum();
        if tonnes > 0.0 { *self.faults.entry(good).or_default() += tonnes; }
    }
    fn good(&mut self, good: GoodId, measures: f64, old: f64, row: &Row) {
        let g = self.goods.entry(good).or_insert_with(|| (0.0, 0.0, Box::new(NOTHING)));
        g.0 += measures;
        g.1 += old;
        for (a, b) in g.2.iter_mut().zip(row) { *a += b; }
    }
}

impl<'a> Scales<'a> {
    pub fn of(facts: &'a Catalogue, board: &'a Board, ledger: &'a Ledger) -> Scales<'a> { Scales { facts, board, ledger, on: ledger.since.is_some() } }

    /// Where the leavings of somebody in a town lie: behind his works, if that has ground of its own.
    fn here(&self, who: Party, town: TownId) -> HeapPlace {
        match who {
            Party::Works(w) if self.board.works.get(w).is_some_and(|l| l.site.is_some()) => HeapPlace::Works(w),
            _ => HeapPlace::Town(town),
        }
    }

    /// What so many measures of a good are made of, and how many tonnes of that were something else before. `in_all` is what is taken of it by everybody before the ledger is written again.
    ///
    /// A good that is made and used up on one day leaves a few crumbs in the evening, and thousands of times as much is taken the next day. Of what lay there everybody gets his share, once, and whatever is beyond
    /// that came in since and is as such a thing usually is. It was reckoned as crumbs a thousand times over, and with them whatever was wrong about the crumbs: from some grams of soap in 1763 came a heap of
    /// waste heavier than the planet, and nobody who looked for a pit beside it ever came to an end.
    fn made_of(&self, good: GoodId, measures: f64, in_all: f64) -> (Row, f64) {
        let mut row = NOTHING;
        let Some(k) = self.ledger.kinds.get(good.index()).filter(|k| k.measures > 1e-6) else {
            self.board.stuffs.add(&mut row, good, measures);
            return (row, 0.0);
        };
        let (part, beyond) = k.shares(measures, in_all);
        if beyond > 0.0 { self.board.stuffs.add(&mut row, good, beyond); }
        for (a, b) in row.iter_mut().zip(&k.row) { *a += b * part; }
        (row, k.old * part)
    }

    /// A run in the books, of which so large a share was done. It is only noted down here: a hundred families that eat the same bread in the
    /// same town are weighed together in the evening ([`Scales::weigh`]).
    #[allow(clippy::too_many_arguments)]
    pub fn run(&self, who: Party, town: TownId, why: Why, rest: &Rest, takes: &[(GoodId, Amount)], gives: &[(GoodId, Amount)], share: f64, lots: &mut Lots) {
        if share <= 0.0 { return; }
        if matches!(who, Party::Group(_)) && matches!(why, Why::Eaten | Why::Burnt | Why::UsedUp) {
            for (g, a) in takes { *lots.homes.entry(*g).or_default() += (a.0.max(0) as f64 * share) as i64; }
        }
        if !self.on { return; }
        // Whole grains, as the books moved them.
        let much = |a: &Amount| (a.0.max(0) as f64 * share).floor() / ONE as f64;
        let of: &[(GoodId, Amount)] = if let Rest::OutOf(of) = rest { of } else { &[] };
        let place = match self.here(who, town) { HeapPlace::Works(w) => 1 << 32 | w.0 as u64, _ => town.0 as u64 };
        let kind = match rest { Rest::Usual => 0, Rest::InHand => 1, Rest::OutOf(_) => 2, Rest::Stands => 3, Rest::Replaces => 4, Rest::TakenOut => 5, Rest::Coined => 6 };
        let word = match why { Why::Bought(w) => 100 + w.0 as u64, why => WHYS.iter().position(|w| *w == why).unwrap_or(WHYS.len()) as u64 };
        let mut key = Key(place).and(kind << 8 | word);
        for list in [takes, gives, of] {
            for (g, _) in list { key = key.and(g.0 as u64); }
            key = key.and(u64::MAX);
        }
        let lot = lots.by.entry(key.0).or_insert_with(|| {
            let none = |list: &[(GoodId, Amount)]| list.iter().map(|x| (x.0, 0.0)).collect();
            Lot { who, town, why, rest: if let Rest::OutOf(_) = rest { Rest::OutOf(Vec::new()) } else { rest.clone() }, takes: none(takes), gives: none(gives), of: none(of) }
        });
        for (sums, list) in [(&mut lot.takes, takes), (&mut lot.gives, gives), (&mut lot.of, of)] {
            for (sum, (_, a)) in sums.iter_mut().zip(list) { sum.1 += much(a); }
        }
    }

    /// Weighs what was noted down on a day.
    pub fn weigh(&self, lots: &Lots) -> Slip {
        let mut slip = Slip::default();
        let mut taken = vec![0.0; self.facts.goods.len()];
        for (g, n) in lots.by.values().flat_map(|l| l.takes.iter().chain(&l.of)) { taken[g.index()] += n.max(0.0); }
        for l in lots.by.values() { self.lot(l, &taken, &mut slip); }
        slip
    }

    fn lot(&self, l: &Lot, taken: &[f64], slip: &mut Slip) {
        let Lot { who, town, why, rest, takes, gives, of } = l;
        let (who, town, why) = (*who, *town, *why);
        let t = &*self.board.stuffs;
        let weighs = |g: &GoodId| self.facts.goods[*g].weight_t > 0.0;
        // What burns and is used up was burnt, whatever word whoever used it up had for it. So is what a pit takes that burns, for its engines, its lamps and its
        // fires: all but the props, which go on lying there. What went into peat that has yet to dry is in hand until then, whatever it was.
        let is_burnt = |g: GoodId| self.facts.goods[g].burns.is_some() && (why == Why::UsedUp || why == Why::Dug && *rest != Rest::InHand && Some(g) != self.facts.good(facts::load::TIMBER));
        let (mut left, mut burnt, mut old, mut all) = (NOTHING, NOTHING, 0.0, 0.0);
        for (g, a) in takes.iter().filter(|x| weighs(&x.0)) {
            let n = *a;
            if n <= 0.0 { continue; }
            let (row, was_old) = self.made_of(*g, n, taken[g.index()]);
            slip.good(*g, -n, -was_old, &row.map(|x| -x));
            let into = if is_burnt(*g) { &mut burnt } else { &mut left };
            for (a, b) in into.iter_mut().zip(&row) { *a += b; }
            let tonnes = n * self.facts.goods[*g].weight_t;
            old += was_old;
            all += tonnes;
            slip.moved += tonnes;
        }
        let here = self.here(who, town);
        let comes: Vec<(GoodId, f64)> = gives.iter().filter(|x| weighs(&x.0)).map(|(g, a)| (*g, *a)).filter(|x| x.1 > 0.0).collect();
        slip.moved += comes.iter().map(|(g, n)| self.facts.goods[*g].weight_t * n).sum::<f64>();
        let how = match rest {
            Rest::InHand => return slip.put(To::Of(Account::InHand), &left, 1.0),
            Rest::Coined => return slip.put(To::Of(Account::Coin), &left, 1.0),
            Rest::OutOf(_) => {
                for (g, a) in of.iter().filter(|x| weighs(&x.0)) {
                    let (row, was_old) = self.made_of(*g, *a, taken[g.index()]);
                    slip.put(To::Of(Account::InHand), &row, -1.0);
                    let into = if is_burnt(*g) { &mut burnt } else { &mut left };
                    for (a, b) in into.iter_mut().zip(&row) { *a += b; }
                    old += was_old;
                    all += a * self.facts.goods[*g].weight_t;
                }
                How::Made
            }
            Rest::Stands => {
                slip.put(To::Of(Account::Walls), &left, 1.0);
                for (g, n) in comes {
                    let row = t.row_of([(g, n)]);
                    slip.put(To::Of(Account::Walls), &row, -1.0);
                    slip.good(g, n, n * self.facts.goods[g].weight_t, &row);
                }
                return;
            }
            Rest::Replaces | Rest::TakenOut => How::Worn,
            Rest::Usual => match why {
                Why::Eaten => How::Eaten,
                Why::Burnt => How::Burnt,
                Why::Made if takes.is_empty() => How::Grown,
                Why::Made if gives.is_empty() => How::Worn,
                Why::Made => How::Made,
                Why::Grown => How::Grown,
                Why::Built => {
                    slip.put(To::Of(Account::Walls), &left, 1.0);
                    How::Made
                }
                _ => How::Worn,
            },
        };
        if why == Why::Built && *rest == Rest::Usual { left = NOTHING; }
        // What comes out with nothing going in has a place that it comes from.
        let main = gives.first().map(|g| g.0);
        let from = |g: GoodId| match why {
            _ if *rest == Rest::TakenOut => Some(To::Of(Account::Walls)),
            // Only its ore was counted on the day on which it was broken. What else came up with it is out of the same hole.
            Why::Dug => Some(To::Of(if Some(g) == main { Account::Raised } else { Account::Ground })),
            Why::Scrapped => Some(To::Heap(here)),
            _ if takes.is_empty() && how != How::Grown && !matches!(rest, Rest::OutOf(_)) => Some(To::Of(Account::Outside)),
            _ => None,
        };
        for (g, n) in comes {
            let tonnes = n * self.facts.goods[g].weight_t;
            if let Some(from) = from(g) {
                let row = t.row_of([(g, n)]);
                slip.put(from, &row, -1.0);
                // Dug out of a heap or out of the ground: `raised` tells which, by what is in it (`dug`).
                let was_old = if why == Why::Scrapped || *rest == Rest::TakenOut { tonnes } else if why == Why::Dug { tonnes * self.ledger.won_of(g) } else { 0.0 };
                slip.good(g, n, was_old, &row);
            } else if how == How::Grown {
                let row = t.row_of([(g, n)]);
                slip.falls(here, &t.falls(&row.map(|x| -x), How::Grown));
                slip.good(g, n, 0.0, &row);
            } else {
                let before = left;
                let mut row = t.becomes(&mut left, g, n);
                // Fire brick of cut stone is stone: what is always the same and yet has too little of it going in is as much
                // of it as there is, and for the rest what did go in.
                if let ([(only, _)], true) = (takes.as_slice(), how == How::Made) && self.is_poorer(*only, &left) {} else if t.lacks(&left) && t.is_earth(g) {
                    left = before;
                    row = t.becomes_mixed(&mut left, g, n);
                }
                // What is left of something worn out is old stuff through and through; and what is made of some old
                // iron and some new is old by so much.
                let was_old = if how == How::Worn { tonnes } else if all > 0.0 { tonnes * (old / all).clamp(0.0, 1.0) } else { 0.0 };
                slip.good(g, n, was_old, &row);
            }
        }
        if burnt.iter().any(|x| *x != 0.0) { slip.falls(here, &t.falls(&burnt, How::Burnt)); }
        if left.iter().all(|x| *x == 0.0) { return; }
        // Ores that hold a little of another are gone over, and only that is picked out: what is left of the tonnes on the
        // table is the same ore, poorer in it.
        if let ([(g, _)], How::Made) = (takes.as_slice(), how) && self.is_poorer(*g, &left) {
            slip.good(*g, 0.0, 0.0, &left);
            return;
        }
        let falls = t.falls(&left, how);
        if let Some(main) = gives.first().or(takes.first()) { slip.fault(main.0, &falls.nowhere); }
        slip.falls(here, &falls);
    }

    /// Would what lies there of a good still be all there if this were left with it, though some of it is below nought?
    fn is_poorer(&self, good: GoodId, left: &Row) -> bool {
        let Some(k) = self.ledger.kinds.get(good.index()).filter(|k| k.measures > 1e-6) else { return false };
        let solid = |n: usize| self.facts.stuffs.all.rows().get(n).is_some_and(|s| s.kind == StuffKind::Solid);
        left.iter().enumerate().any(|(n, x)| *x < 0.0 && solid(n)) && left.iter().zip(&k.row).enumerate().all(|(n, (x, there))| !solid(n) || *x >= 0.0 || there + x >= 0.0)
    }
}

impl Ledger {
    fn add(&mut self, to: Account, row: &Row, times: f64) { for (a, b) in self.now[to as usize].iter_mut().zip(row) { *a += b * times; } }

    /// Of what is dug of a good, the part that comes out of heaps these days.
    fn won_of(&self, good: GoodId) -> f64 { self.dug.get(good.index()).filter(|dug| **dug > 0.0).map_or(0.0, |dug| (self.won[good.index()][0] / dug).clamp(0.0, 1.0)) }

    /// So many measures of a good were dug.
    fn digs(&mut self, good: GoodId, much: f64, out_of_a_heap: bool) {
        self.dug[good.index()] += much;
        if out_of_a_heap { for sum in &mut self.won[good.index()] { *sum += much; } }
    }

    /// A month goes by for what is counted by the year.
    fn fades(&mut self) { for sum in self.won.iter_mut().map(|w| &mut w[0]).chain(&mut self.dug) { *sum *= 1.0 - rate::MONTH_IN_YEARS; if *sum < 1e-9 { *sum = 0.0; } } }
}

/// What was dug today: which bed, and how many tonnes really came of it.
pub(crate) type Digs = Vec<(BedId, [Amount; 3])>;

/// What becomes of walls today: what comes down, where somebody goes on building with what lies there, and what families fetched
/// from the woods and the fields for a house of their own.
pub(crate) struct Walls { pub fell: Vec<Fell>, pub taken_up: Vec<(HeapPlace, f64)>, pub fetched: Row }

/// Something that came down: where it lies now, whose it is and what it was.
pub(crate) struct Fell { place: HeapPlace, at: Spot, town: Option<TownId>, owner: Party, goods: Vec<Down> }

/// What so many of a build were built of, part by part, and how much of its life each part has before it when it
/// is so many years old: of each part the way with the material that it shows, or else the one that costs least of what is sold in
/// the country (`worth`, pounds each). Nobody has a beam of aluminium in his roof because that stands first in the list.
pub(crate) fn built_of(facts: &Catalogue, worth: &[f64], build: BuildId, material: Option<MaterialId>, many: f64, age: f64) -> Vec<Down> {
    let Some(b) = facts.builds.get(build) else { return Vec::new() };
    let cost = |w: &facts::PartWay| w.goods.iter().map(|(g, a)| a * worth.get(g.index()).copied().unwrap_or(f64::INFINITY)).sum::<f64>();
    b.parts
        .iter()
        .filter_map(|p| p.ways.iter().find(|w| material.is_some() && w.material == material).or_else(|| p.ways.iter().min_by(|a, b| cost(a).total_cmp(&cost(b)))))
        .flat_map(|w| w.goods.iter().map(move |(g, a)| Down { good: *g, measures: a * many, sound: if w.years > 0.0 { (1.0 - age / w.years).clamp(0.0, 1.0) as f32 } else { 1.0 } }))
        .collect()
}

/// Everything that comes down today by what is on the trays, looked up while it still stands.
pub(crate) fn comes_down(world: &World, trays: &[Tray]) -> Walls {
    let (mut out, mut taken_up, mut fetched) = (Vec::new(), Vec::new(), NOTHING);
    if world.ledger.since.is_none() { return Walls { fell: out, taken_up, fetched }; }
    let (land, facts, year, worth) = (&world.land, &world.facts, world.day.year(), world.ledger.worth.as_slice());
    let nearest = |at: Spot| world.board.nearest_town(at, |_| true);
    let houses = |h: &land::Houses, count: u32| built_of(facts, worth, h.build, h.material, count.min(h.count) as f64, (year - h.built).max(0) as f64);
    for (who, _, act) in trays.iter().flat_map(|t| &t.ground) {
        match act {
            GroundAct::Pile { place, at, town, owner, goods } => out.push(Fell { place: *place, at: *at, town: *town, owner: *owner, goods: goods.clone() }),
            GroundAct::TakeUp { place, share } => taken_up.push((*place, share.clamp(0.0, 1.0) as f64)),
            // A family puts it up out of what lies on its ground. What is made, a door or nails, it had bought, and that is in the books.
            GroundAct::House { houses: h, .. } | GroundAct::OnFarm { what: OnFarm::Put(h), .. } if facts.builds.get(h.build).is_some_and(|b| b.own_hands) => {
                for d in built_of(facts, worth, h.build, h.material, h.count as f64, 0.0) { if facts.find.raw[d.good] { world.board.stuffs.add(&mut fetched, d.good, d.measures); } }
            }
            GroundAct::Unhouse { street, row, count } => {
                let Some(s) = land.streets.get(*street) else { continue };
                let Some(h) = s.houses.iter().find(|h| h.row() == *row) else { continue };
                out.push(Fell { place: HeapPlace::Town(s.town), at: Spot::default(), town: Some(s.town), owner: if *who == Party::Nobody { h.owner } else { *who }, goods: houses(h, *count) });
            }
            GroundAct::Fall { street, row, count } => {
                let Some(s) = land.streets.get(*street) else { continue };
                let Some(h) = s.houses.iter().find(|h| h.row() == *row) else { continue };
                out.push(Fell { place: HeapPlace::Town(s.town), at: Spot::default(), town: Some(s.town), owner: h.owner, goods: houses(h, *count) });
            }
            GroundAct::EndStreet { street } => {
                let Some(s) = land.streets.get(*street).filter(|s| s.gone.is_none()) else { continue };
                for h in &s.houses { out.push(Fell { place: HeapPlace::Town(s.town), at: Spot::default(), town: Some(s.town), owner: h.owner, goods: houses(h, h.count) }); }
            }
            GroundAct::OnFarm { tract, what: OnFarm::Fall { row, count } } => {
                let Some(t) = land.tracts.get(*tract) else { continue };
                let Some(h) = t.homes.iter().find(|h| h.row() == *row) else { continue };
                let Some(town) = world.board.tracts.get(*tract).and_then(|l| l.market).or_else(|| nearest(t.middle)) else { continue };
                out.push(Fell { place: HeapPlace::Town(town), at: Spot::default(), town: Some(town), owner: h.owner, goods: houses(h, *count) });
            }
            // A hall, a school or a station that is given up. What a works was built of its owner piles up himself.
            GroundAct::Leave { site, .. } => {
                let Some(s) = land.sites.get(*site).filter(|s| s.gone.is_none()) else { continue };
                let land::SiteUse::Public(_) = s.what else { continue };
                let look = look!(world);
                let Some((build, size)) = world.parts.building.built_there(&look, *site) else { continue };
                out.push(Fell { place: HeapPlace::Site(*site), at: s.gate, town: s.town, owner: s.holder, goods: built_of(facts, worth, build, None, size, world.day.years_since(s.since)) });
            }
            _ => {}
        }
    }
    for (_, _, act) in trays.iter().flat_map(|t| &t.ways) {
        // A way that is only left has its rails taken up, and its bridges stand.
        let (link, left) = match act { WayAct::Close { link } => (link, false), WayAct::Leave { link } => (link, true), _ => continue };
        let Some(l) = world.ways.links.get(*link).filter(|l| l.closed.is_none()) else { continue };
        let at = l.line.at(l.line.length_m() / 2.0).map_or(l.line.0[0], |m| m.0);
        let Some(town) = nearest(at) else { continue };
        out.push(Fell { place: HeapPlace::Town(town), at: Spot::default(), town: Some(town), owner: l.owner, goods: way_of(facts, worth, l, !left, world.day.years_since(l.opened)) });
    }
    Walls { fell: out, taken_up, fetched }
}

fn way_of(facts: &Catalogue, worth: &[f64], l: &ways::Link, bridges: bool, age: f64) -> Vec<Down> {
    let kind = &facts.way_kinds[l.kind];
    let mut goods: Vec<Down> = kind.metre.iter().flat_map(|(b, many)| built_of(facts, worth, *b, None, many * l.length_m * l.lanes.max(1) as f64, age)).collect();
    for p in l.pieces.iter().filter(|_| bridges) {
        let over = match p.what {
            PieceWhat::Bridge => p.by.or(kind.bridge),
            PieceWhat::Viaduct => kind.viaduct,
            _ => None,
        };
        if let Some(b) = over { goods.extend(built_of(facts, worth, b, p.material, (p.to_m - p.from_m).max(0.0) as f64, age)); }
    }
    goods
}

/// The things that somebody can take out of a wall as they are: every good that has an ore of its own in a ruin.
fn comes_out_whole(facts: &Catalogue) -> BTreeSet<GoodId> { facts.ores.rows().iter().filter(|o| o.old == Some(Old::Whole)).map(|o| o.good).collect() }

impl World {
    pub(crate) fn ledger_waits(&mut self) -> bool {
        self.ledger.lived += 1;
        self.ledger.since.is_none() && self.ledger.lived >= 3
    }

    /// The counting begins on the third evening: by then all that belongs to an old country has been laid out.
    pub(crate) fn begin_to_weigh(&mut self) {
        if self.ledger.since.is_some() { return; }
        let stuffs = std::sync::Arc::clone(&self.board.stuffs);
        let n = stuffs.all.len();
        assert!(n <= MOST_STUFFS, "more stuffs than there is room for");
        let t = &*stuffs;
        let mut now = vec![vec![0.0; MOST_STUFFS]; ACCOUNTS.len()];
        let mut kinds = vec![Kind { measures: 0.0, row: vec![0.0; MOST_STUFFS], old: 0.0 }; self.facts.goods.len()];
        for (_, s) in self.books.stores() { for (g, a) in &s.goods { kinds[g.index()].measures += a.to_f64(); } }
        for (g, k) in kinds.iter_mut().enumerate() { k.row = t.row_of([(GoodId::new(g), k.measures)]).to_vec(); }
        self.ledger.worth = self.what_is_sold();
        now[Account::Walls as usize] = self.stands_by_bill().to_vec();
        now[Account::InHand as usize] = t.row_of(self.parts.works.in_hand()).to_vec();
        let mut ground = NOTHING;
        for l in self.land.beds.rows().iter().filter(|l| l.heap.is_none()) {
            let ore = &self.facts.ores[l.bed.ore];
            let w = self.facts.goods[ore.good].weight_t.max(1e-12);
            t.add(&mut ground, ore.good, l.left.iter().map(|a| a.to_f64()).sum::<f64>() / w);
        }
        now[Account::Ground as usize] = ground.to_vec();
        // The earth that roots reach, so that there is something for crops to take from.
        let earth = self.land.tracts.rows().iter().filter(|x| x.into.is_empty() && !x.is_water()).map(|x| x.edge.area_m2()).sum::<f64>() * self.givens.get(&TOPSOIL);
        for (name, share) in EARTH {
            if let Some((id, _)) = t.all.iter().find(|s| s.1.name == name) { now[Account::Soil as usize][id.index()] = earth * share; }
        }
        self.ledger = Ledger { since: Some(self.day), start: now.clone(), now, start_goods: Vec::new(), start_heaps: vec![0.0; MOST_STUFFS], kinds, won: vec![[0.0; 2]; self.facts.goods.len()], dug: vec![0.0; self.facts.goods.len()], worth: std::mem::take(&mut self.ledger.worth), ..Ledger::default() };
        self.ledger.start_goods = self.row_of_goods().to_vec();
        // What old houses had left in the grass before anybody counted.
        let mut fell: Vec<Fell> = Vec::new();
        for (_, s) in self.land.streets.iter().filter(|(_, s)| s.gone.is_none()) {
            for f in &s.fallen {
                let goods = built_of(&self.facts, &self.ledger.worth, f.build, f.material, f.count as f64, (f.fell.year() - f.built).max(0) as f64);
                fell.push(Fell { place: HeapPlace::Town(s.town), at: Spot::default(), town: Some(s.town), owner: Party::Council(s.town), goods });
            }
        }
        if !fell.is_empty() {
            for f in fell { self.pile(f); }
            // They were on no list of what stands.
            let heaps = self.row_of_heaps();
            for (a, h) in self.ledger.now[Account::Walls as usize].iter_mut().zip(&heaps) { *a += h; }
            self.ledger.start_heaps = heaps.to_vec();
            self.ledger.start = self.ledger.now.clone();
        }
        self.month_of_heaps();
    }

    fn what_is_sold(&self) -> Vec<f64> {
        let towns: Vec<TownId> = self.board.towns_alive().map(|t| t.0).filter(|t| t.index() < self.board.wares.rows()).collect();
        self.facts.goods.ids().map(|g| {
            let ware = self.facts.find.good_ware[g];
            let (sum, many) = towns.iter().filter_map(|t| { let l = &self.board.wares[(*t, ware)]; l.slow.or(l.going).or(l.price) }).fold((0.0, 0.0), |a, p| (a.0 + p.to_f64(), a.1 + 1.0));
            if many > 0.0 { sum / many } else { f64::INFINITY }
        }).collect()
    }

    fn row_of_goods(&self) -> Row {
        let mut row = NOTHING;
        for k in &self.ledger.kinds { for (a, b) in row.iter_mut().zip(&k.row) { *a += b; } }
        row
    }

    fn row_of_heap(&self, h: &Heap) -> Row {
        let mut row = self.board.stuffs.row_of(h.whole.iter().copied());
        for (a, b) in row.iter_mut().zip(&h.stuffs) { *a += b; }
        row
    }

    fn row_of_heaps(&self) -> Row {
        let mut row = NOTHING;
        for h in self.land.heaps.rows() { for (a, b) in row.iter_mut().zip(self.row_of_heap(h)) { *a += b; } }
        row
    }

    /// What everything that stands is built of, counted anew from the bills of what stands there today.
    pub(crate) fn stands_by_bill(&self) -> Row {
        let (t, facts, worth) = (&*self.board.stuffs, &*self.facts, self.ledger.worth.as_slice());
        let look = look!(self);
        let mut row = NOTHING;
        let mut add = |list: Vec<Down>| for d in list { t.add(&mut row, d.good, d.measures); };
        for s in self.land.streets.rows().iter().filter(|s| s.gone.is_none()) { for h in &s.houses { add(built_of(facts, worth, h.build, h.material, h.count as f64, 0.0)); } }
        for x in self.land.tracts.rows().iter().filter(|x| x.into.is_empty()) { for h in &x.homes { add(built_of(facts, worth, h.build, h.material, h.count as f64, 0.0)); } }
        for (id, s) in self.land.sites.iter().filter(|(_, s)| s.gone.is_none()) {
            if !matches!(s.what, land::SiteUse::Public(_)) { continue; }
            if let Some((build, size)) = self.parts.building.built_there(&look, id) { add(built_of(facts, worth, build, None, size, 0.0)); }
        }
        for (id, l) in self.ways.links.iter().filter(|(_, l)| l.closed.is_none()) { if !self.ways.is_natural(id) { add(way_of(facts, worth, l, true, 0.0)); } }
        for (g, n) in self.parts.works.stands(&look) { t.add(&mut row, g, n); }
        row
    }

    /// Beyond the last houses of a town, on the side on which they end soonest: nobody carts ashes further than he has to. Never into
    /// the water, unless there is nothing else.
    fn outside(&self, town: TownId, middle: Spot, key: Key) -> Spot {
        const SIDES: usize = 12;
        const BEYOND_M: f64 = 110.0;
        let built = self.board.towns.get(town).map_or(0.0, |t| t.built_m2.max(0) as f64);
        let most = 3.0 * maths::sqrt(built / maths::PI) + 200.0;
        let corners: Vec<Spot> = self.land.streets.rows().iter().filter(|s| s.town == town && s.gone.is_none()).flat_map(|s| s.line.0.iter().copied()).filter(|s| s.far(middle) < most).collect();
        let turn = Chance::new(self.seed).who(key).why("where the rubbish goes").unit();
        let side = |k: usize| {
            let angle = maths::TAU * (k as f64 + turn) / SIDES as f64;
            let (x, y) = (maths::cos(angle), maths::sin(angle));
            let (mx, my) = middle.km();
            // How far the houses go on that side, in a strip as wide as the heap and the yards beside it.
            let out = corners.iter().map(|c| { let (cx, cy) = c.km(); (((cx - mx) * x + (cy - my) * y) * 1000.0, (((cy - my) * x - (cx - mx) * y) * 1000.0).abs()) }).filter(|c| c.1 < 1.5 * BEYOND_M).map(|c| c.0).fold(0.0, f64::max) + BEYOND_M;
            let at = middle.step(angle, out);
            let dry = self.land.tract_at(at).and_then(|t| self.land.tracts.get(t)).is_some_and(|t| !t.is_water()) && self.land.under(at).is_some_and(|u| u.wet == land::Wet::Dry);
            (dry, out, at)
        };
        let all: Vec<(bool, f64, Spot)> = (0..SIDES).map(side).collect();
        all.iter().filter(|s| s.0).min_by(|a, b| a.1.total_cmp(&b.1)).or(all.first()).map_or(middle, |s| s.2)
    }

    /// The heap at a place, laid there today if there was none.
    fn heap_at(&mut self, place: HeapPlace, at: Spot, town: Option<TownId>, owner: Party) -> HeapId {
        if let Some(id) = self.ledger.places.get(&place) { return *id; }
        let middle = |t: TownId| self.board.towns.get(t).map(|t| (t.middle, t.key));
        let (at, town, key) = match place {
            HeapPlace::Town(t) => {
                let (m, key) = middle(t).unwrap_or((at, Key(t.0 as u64)));
                (self.outside(t, m, key), Some(t), key)
            }
            HeapPlace::Works(w) => {
                let l = self.board.works.get(w);
                (l.and_then(|l| self.land.sites.get(l.site?)).map_or(at, |s| s.gate), l.map(|l| l.town), Key(w.0 as u64))
            }
            HeapPlace::Bank(b) => {
                let l = &self.land.beds[b];
                let digs = self.board.works.rows().iter().find(|w| w.lode.as_ref().is_some_and(|x| *x == b)).and_then(|w| Some((self.land.sites.get(w.site?)?.gate, w.town)));
                let digs = digs.or_else(|| self.board.commons.iter().find(|c| c.bed == b).map(|c| (c.at, c.town)));
                (digs.map_or(l.edge.middle(), |d| d.0), digs.map(|d| d.1), l.bed.key)
            }
            HeapPlace::Ruin(p) => (at, town, Key(p.0 as u64)),
            HeapPlace::Site(s) => (at, town, Key(s.0 as u64)),
        };
        // On dry ground: where the side a town drew lies in the sea it is thrown down nearer by.
        let dry = |s: Spot| self.land.tract_at(s).and_then(|t| self.land.tracts.get(t)).is_some_and(|t| !t.is_water());
        let at = if dry(at) { at } else { town.and_then(middle).map_or(at, |m| [0.75, 0.5, 0.25].iter().map(|x| m.0.toward(at, *x)).find(|s| dry(*s)).unwrap_or(m.0)) };
        let key = key.and(key_of("heap").0).and(match place { HeapPlace::Town(_) => 0, HeapPlace::Works(_) => 1, HeapPlace::Bank(_) => 2, HeapPlace::Ruin(_) => 3, HeapPlace::Site(_) => 4 });
        let id = self.land.heaps.add(Heap { key, place, at, town, owner, since: self.day, stuffs: vec![0.0; MOST_STUFFS], whole: Vec::new() });
        self.ledger.places.insert(place, id);
        id
    }

    /// Takes something out of the walls and lays it on its heap: whole what is sound and came out in one piece, the rest as what it is
    /// made of.
    fn pile(&mut self, f: Fell) {
        let whole = comes_out_whole(&self.facts);
        let id = self.heap_at(f.place, f.at, f.town, f.owner);
        let stuffs = std::sync::Arc::clone(&self.board.stuffs);
        let t = &*stuffs;
        for d in f.goods.iter().filter(|d| d.measures > 0.0) {
            let row = t.row_of([(d.good, d.measures)]);
            self.ledger.add(Account::Walls, &row, -1.0);
            let out = if whole.contains(&d.good) { d.measures * t.whole(d.good) * d.sound.clamp(0.0, 1.0) as f64 } else { 0.0 };
            let mut slip = Slip::default();
            slip.falls(f.place, &t.falls(&row.map(|x| x * (1.0 - out / d.measures)), How::Worn));
            self.settle_slip(slip);
            if out > 0.0 {
                let h = &mut self.land.heaps[id];
                match h.whole.iter_mut().find(|w| w.0 == d.good) { Some(w) => w.1 += out, None => h.whole.push((d.good, out)) }
            }
        }
    }

    /// Whoever goes on building takes back what lies there.
    fn take_up(&mut self, place: HeapPlace, share: f64) {
        let Some(id) = self.ledger.places.get(&place).copied() else { return };
        let row = self.row_of_heap(&self.land.heaps[id]);
        self.ledger.add(Account::Walls, &row, share);
        let h = &mut self.land.heaps[id];
        h.stuffs.iter_mut().for_each(|x| *x *= 1.0 - share);
        h.whole.iter_mut().for_each(|w| w.1 *= 1.0 - share);
    }

    /// Enters in the ledger what was weighed.
    pub(crate) fn settle_slip(&mut self, slip: Slip) {
        self.ledger.moved += slip.moved;
        for (g, t) in slip.faults { *self.ledger.faults.entry(g).or_default() += t; }
        for (to, row) in slip.to {
            match to {
                To::Of(a) => self.ledger.add(a, &row, 1.0),
                To::Heap(place) => {
                    let id = self.heap_at(place, Spot::default(), None, Party::Nobody);
                    let h = &mut self.land.heaps[id];
                    let mut short = NOTHING;
                    for ((a, b), s) in h.stuffs.iter_mut().zip(row.iter()).zip(short.iter_mut()) {
                        *a += b;
                        if *a < 0.0 { (*s, *a) = (*a, 0.0); }
                    }
                    // Old iron out of a wall may be sold on the day before the wall is entered here.
                    self.ledger.add(Account::Walls, &short, 1.0);
                }
            }
        }
        for (g, (n, old, row)) in slip.goods {
            let k = &mut self.ledger.kinds[g.index()];
            k.measures += n;
            k.old = (k.old + old).max(0.0);
            for (a, b) in k.row.iter_mut().zip(row.iter()) { *a += b; }
        }
    }

    /// In the evening, when all of the day has been weighed: of what is sold out no crumbs are left.
    pub(crate) fn sweep(&mut self) {
        for g in 0..self.ledger.kinds.len() {
            let k = &mut self.ledger.kinds[g];
            if k.measures > 1e-6 || k.measures == 0.0 && k.row.iter().all(|x| *x == 0.0) { continue; }
            let mut crumb = NOTHING;
            for (c, x) in crumb.iter_mut().zip(&mut k.row) { *c = std::mem::take(x); }
            k.old = 0.0;
            if k.measures.abs() < 1e-3 { k.measures = 0.0; }
            self.ledger.add(Account::Nowhere, &crumb, 1.0);
            let tonnes: f64 = crumb.iter().map(|x| x.abs()).sum();
            if tonnes > 1e-3 { *self.ledger.faults.entry(GoodId::new(g)).or_default() += tonnes; }
        }
    }

    /// What was dug today comes out of its bed or its heap, and barren rock with it.
    pub(crate) fn weigh_digs(&mut self, digs: Digs) {
        if self.ledger.since.is_none() { return; }
        let (facts, stuffs) = (std::sync::Arc::clone(&self.facts), std::sync::Arc::clone(&self.board.stuffs));
        let t = &*stuffs;
        for (bed, out) in digs {
            let Some(l) = self.land.beds.get(bed) else { continue };
            let (ore, heap, grades) = (&facts.ores[l.bed.ore], l.heap, l.bed.grade);
            let weight = facts.goods[ore.good].weight_t.max(1e-12);
            let tonnes: f64 = out.iter().map(|a| a.to_f64()).sum();
            if tonnes <= 0.0 { continue; }
            let row = t.row_of([(ore.good, tonnes / weight)]);
            self.ledger.add(Account::Raised, &row, 1.0);
            let mut slip = Slip::default();
            match (heap, &ore.old) {
                (Some(h), Some(Old::Whole)) => {
                    let there = self.land.heaps[h].whole.iter_mut().find(|w| w.0 == ore.good);
                    let took = there.map_or(0.0, |w| { let t = w.1.min(tonnes / weight); w.1 -= t; t });
                    // Somebody had gone on building with it since it was last counted: it comes out of his walls.
                    let short = t.row_of([(ore.good, tonnes / weight - took)]);
                    self.ledger.add(Account::Walls, &short, -1.0);
                }
                (Some(h), Some(Old::Out(of))) => {
                    let mut took = NOTHING;
                    for (s, n) in of { took[s.index()] += n * tonnes; }
                    let place = self.land.heaps[h].place;
                    slip.put(To::Heap(place), &took, -1.0);
                    // Rust is more than the iron in it: what is over goes up the chimney or lies there still.
                    for (a, b) in took.iter_mut().zip(&row) { *a -= b; }
                    slip.falls(place, &t.falls(&took, How::Made));
                }
                _ => {
                    self.ledger.add(Account::Ground, &row, -1.0);
                    let flows = matches!(facts.goods[ore.good].travels, facts::Travels::Tank | facts::Travels::Pipe);
                    if !flows {
                        let mut rock = NOTHING;
                        for (a, g) in out.iter().zip(grades).filter(|x| x.1 > 0.0) {
                            let a = a.to_f64();
                            rock[self.stone().index()] += a * (1.0 / g as f64 - 1.0);
                            if g < 0.3 { t.add(&mut rock, ore.good, a / weight * self.givens.get(&WASHED_AWAY)); }
                        }
                        self.ledger.add(Account::Ground, &rock, -1.0);
                        slip.falls(HeapPlace::Bank(bed), &t.falls(&rock, How::Worn));
                    }
                }
            }
            self.ledger.digs(ore.good, tonnes / weight, heap.is_some());
            self.settle_slip(slip);
        }
    }

    fn stone(&self) -> StuffId { self.facts.stuffs.all.iter().find(|s| s.1.name == "stone").map_or(StuffId(0), |s| s.0) }

    /// What came down, and what was taken up again.
    pub(crate) fn weigh_walls(&mut self, walls: Walls) {
        for f in walls.fell { self.pile(f); }
        for (p, share) in walls.taken_up { self.take_up(p, share); }
        if walls.fetched.iter().all(|x| *x == 0.0) { return; }
        self.ledger.add(Account::Walls, &walls.fetched, 1.0);
        let facts = std::sync::Arc::clone(&self.facts);
        // Clay, stone and sand out of the ground; what grew, out of the soil and the air.
        let (mut dug, mut grown) = (NOTHING, NOTHING);
        for (id, s) in facts.stuffs.all.iter() { if s.kind == StuffKind::Solid { dug[id.index()] = walls.fetched[id.index()]; } else { grown[id.index()] = -walls.fetched[id.index()]; } }
        self.ledger.add(Account::Ground, &dug, -1.0);
        let falls = facts.stuffs.falls(&grown, How::Grown);
        for (a, r) in [(Account::Soil, &falls.soil), (Account::Air, &falls.air), (Account::Soil, &falls.here), (Account::Nowhere, &falls.nowhere)] { self.ledger.add(a, r, 1.0); }
    }

    /// Ore that the player lays or takes away comes from outside.
    pub(crate) fn by_hand_into_the_ground(&mut self, ore: OreId, tonnes: f64) {
        if self.ledger.since.is_none() { return; }
        let good = self.facts.ores[ore].good;
        let row = self.board.stuffs.row_of([(good, tonnes / self.facts.goods[good].weight_t.max(1e-12))]);
        self.ledger.add(Account::Ground, &row, 1.0);
        self.ledger.add(Account::Outside, &row, -1.0);
    }

    /// What has rotted, soured and evaporated since the books showed so much: it goes to the soil and the air.
    pub(crate) fn weigh_spoiled(&mut self, went: &[i64]) {
        if self.ledger.since.is_none() { return; }
        let facts = std::sync::Arc::clone(&self.facts);
        let mut slip = Slip::default();
        {
            let scales = Scales::of(&facts, &self.board, &self.ledger);
            for ((g, now), was) in self.books.tally().goods.iter().zip(went) {
                let n = (now.went.0 - was) as f64 / ONE as f64;
                if n <= 0.0 || facts.goods[g].weight_t <= 0.0 { continue; }
                let (row, old) = scales.made_of(g, n, n);
                slip.good(g, -n, -old, &row.map(|x| -x));
                let falls = facts.stuffs.falls(&row, How::Eaten);
                slip.put(To::Of(Account::Soil), &falls.soil, 1.0);
                slip.put(To::Of(Account::Soil), &falls.here, 1.0);
                slip.put(To::Of(Account::Air), &falls.air, 1.0);
                slip.put(To::Of(Account::Nowhere), &falls.nowhere, 1.0);
            }
        }
        self.settle_slip(slip);
    }
    pub(crate) fn went(&self) -> Vec<i64> { self.books.tally().goods.rows().iter().map(|t| t.went.0).collect() }

    /// Once a month: rust, rot and rain; whose each heap is; and what each holds is laid out for whoever digs.
    pub(crate) fn month_of_heaps(&mut self) {
        if self.ledger.since.is_none() { return; }
        let stuffs = std::sync::Arc::clone(&self.board.stuffs);
        let t = &*stuffs;
        let whole = |g: GoodId| t.lies_years(g);
        let half = |years: f64| 1.0 - maths::exp(-maths::ln(2.0) * rate::MONTH_IN_YEARS / years);
        for id in self.land.heaps.ids() {
            let h = &mut self.land.heaps[id];
            let place = h.place;
            // A door that has lain in the wet is wood and glass.
            let mut broken = NOTHING;
            for (g, n) in &mut h.whole {
                let years = whole(*g);
                if !years.is_finite() { continue; }
                let gone = *n * half(years);
                *n -= gone;
                t.add(&mut broken, *g, gone);
            }
            h.whole.retain(|w| w.1 > 1e-9);
            let mut slip = Slip::default();
            slip.falls(place, &t.falls(&broken, How::Worn));
            for (s, stuff) in t.all.iter().filter(|(_, s)| s.lies_years > 0.0) {
                let gone = h.stuffs[s.index()] * half(stuff.lies_years);
                if gone <= 0.0 { continue; }
                let mut row = NOTHING;
                row[s.index()] = gone;
                slip.put(To::Heap(place), &row, -1.0);
                if let Some(into) = stuff.into {
                    // So much of the new stuff that the element is still all there; the air gives and takes the rest.
                    let (e, share) = stuff.holds.iter().enumerate().take(facts::stuffs::REST).max_by(|a, b| a.1.total_cmp(b.1)).unwrap_or((0, &0.0));
                    let made = gone * share / t.all[into].holds[e].max(1e-9);
                    let mut new = NOTHING;
                    new[into.index()] = made;
                    slip.put(To::Heap(place), &new, 1.0);
                    row[into.index()] -= made;
                    slip.falls(place, &t.falls(&row, How::Made));
                } else if stuff.kind == StuffKind::Washes || stuff.kind == StuffKind::Solid {
                    slip.put(To::Of(Account::Water), &row, 1.0);
                } else {
                    slip.falls(place, &t.falls(&row, How::Eaten));
                }
            }
            self.settle_slip(slip);
        }
        for id in self.land.heaps.ids() {
            let owner = self.whose(id);
            self.land.heaps[id].owner = owner;
            // Where the town is no more it lies in the country of the next one.
            let h = &self.land.heaps[id];
            if h.town.is_none_or(|t| self.board.towns.get(t).is_none_or(|t| t.gone.is_some())) {
                let market = self.land.tract_at(h.at).and_then(|t| self.board.tracts.get(t)).and_then(|t| t.market);
                self.land.heaps[id].town = market;
            }
            self.lay_open(id);
        }
        self.ledger.fades();
        self.ledger.worth = self.what_is_sold();
        self.board.matter = self.page_of_matter();
        self.board.look_at_beds(&self.land);
    }

    /// A heap belongs to whoever holds the ground on which it lies.
    fn whose(&self, id: HeapId) -> Party {
        let h = &self.land.heaps[id];
        let there = |p: Party| p != Party::Nobody && !self.books.purses_of(p).is_empty();
        match h.place {
            HeapPlace::Town(t) if there(Party::Council(t)) => return Party::Council(t),
            HeapPlace::Works(w) if there(Party::Works(w)) => return Party::Works(w),
            HeapPlace::Ruin(_) | HeapPlace::Site(_) if there(h.owner) => return h.owner,
            _ => {}
        }
        let Some(tract) = self.land.tract_at(h.at).and_then(|t| self.land.tracts.get(t)) else { return Party::Nobody };
        tract.held.iter().filter(|h| h.holder != Party::Nobody).max_by_key(|h| (h.m2, std::cmp::Reverse(h.holder))).map_or(Party::Nobody, |h| h.holder)
    }

    /// What lies in a heap of the good of an old ore, in tonnes, and what share of the heap that is.
    pub(crate) fn lies_of(&self, h: &Heap, ore: &facts::Ore, all: f64) -> Option<(f64, f64)> {
        let weight = self.facts.goods[ore.good].weight_t;
        match ore.old.as_ref()? {
            Old::Whole => Some((h.whole_of(ore.good) * weight, 0.9)),
            Old::Out(of) => {
                let tonnes = of.iter().map(|(s, n)| h.stuffs[s.index()] / n).fold(f64::INFINITY, f64::min);
                (tonnes.is_finite() && all > 0.0).then_some((tonnes, (tonnes / all).clamp(0.0, 1.0)))
            }
        }
    }

    /// Lays a heap out as so many lodes at the surface, one for each thing that could be had of it.
    fn lay_open(&mut self, id: HeapId) {
        let facts = std::sync::Arc::clone(&self.facts);
        let least = [&WORTH_A_LOOK, &WORTH_A_HAND].map(|g| self.givens.get(g) / 1000.0);
        let h = self.land.heaps[id].clone();
        let all = h.tonnes(&|g| facts.goods[g].weight_t);
        let wide = maths::sqrt((all / self.givens.get(&HEAPED) / maths::PI).max(9.0));
        for (ore_id, ore) in facts.ores.iter().filter(|(_, o)| o.old.is_some()) {
            let had = self.ledger.lodes.get(&(id, ore_id)).copied();
            let (tonnes, grade) = self.lies_of(&h, ore, all).unwrap_or((0.0, 0.0));
            // Nobody has a way of finding it where it is thinner than any way was written for.
            let found = facts.find.made_by[ore.good].iter().any(|r| facts.recipes[*r].digs == Some(ore_id) && facts.recipes[*r].lies.is_some_and(|l| l.holds(facts::Origin::LeftByPeople, 0.0, grade)));
            let least = least[usize::from(ore.old == Some(Old::Whole))];
            let worth = tonnes >= if had.is_some() { 0.1 * least } else { least } && found;
            if !worth {
                if let Some(bed) = had {
                    self.land.beds[bed].left = [Amount::NONE; 3];
                    if tonnes <= 0.0 {
                        self.ledger.lodes.remove(&(id, ore_id));
                        self.ledger.spare.entry(ore_id).or_default().push(bed);
                    }
                }
                continue;
            }
            let ring = || {
                let luck = Chance::new(self.seed).who(h.key).why("the foot of the heap");
                Ring((0..8).map(|k| h.at.step(maths::TAU * k as f64 / 8.0, wide * luck.nth(k).between(0.85, 1.2))).collect())
            };
            let left = [Amount::NONE, Amount::from_f64(tonnes), Amount::NONE];
            let bed = match had {
                Some(bed) => bed,
                None => {
                    let (region, radius) = (&self.land.region, self.land.radius_km);
                    let bed = planet::Bed {
                        key: h.key.and(ore.key.0),
                        ore: ore_id,
                        origin: Origin::LeftByPeople,
                        age: 0,
                        middle: region.to_way(h.at, radius),
                        edge: Vec::new(),
                        top_m: 0.0,
                        dips_m_km: 0.0,
                        dips_to: 0.0,
                        thick_m: 2.0,
                        grade: [grade as f32; 3],
                        tonnes: [0.0, tonnes, 0.0],
                        shows: true,
                    };
                    let lode = Lode { bed, edge: ring(), level_m: 0.0, had_t: tonnes, left, heap: Some(id) };
                    // The number of one whose heap is long gone is given again, or a history of cities would fill the list.
                    let bed = match self.ledger.spare.get_mut(&ore_id).and_then(Vec::pop) {
                        Some(bed) => {
                            self.land.beds[bed] = lode;
                            bed
                        }
                        None => self.land.beds.add(lode),
                    };
                    self.ledger.lodes.insert((id, ore_id), bed);
                    bed
                }
            };
            let grown = self.land.beds[bed].edge.area_m2() < 0.5 * maths::PI * wide * wide;
            let edge = grown.then(ring);
            let l = &mut self.land.beds[bed];
            (l.left, l.had_t, l.bed.grade, l.bed.tonnes) = (left, tonnes, [grade as f32; 3], [0.0, tonnes, 0.0]);
            if let Some(edge) = edge { l.edge = edge; }
        }
    }

    // ------------------------------------------------------------ for whoever looks

    fn page_of_matter(&self) -> MatterPage {
        let t = &*self.board.stuffs;
        let places = [self.ledger.account(Account::Ground), self.ledger.account(Account::Soil), self.ledger.account(Account::Air), self.ledger.account(Account::Water), self.row_of_goods(), self.ledger.account(Account::Walls), self.row_of_heaps(), self.ledger.account(Account::Coin)];
        let old = self.ledger.kinds.iter().enumerate().map(|(g, k)| if k.measures > 1e-6 { (k.old / (k.measures * self.facts.goods[GoodId::new(g)].weight_t).max(1e-12)).clamp(0.0, 1.0) as f32 } else { 0.0 }).collect();
        MatterPage {
            on: Some(self.day),
            elements: places.iter().map(|p| t.bare(p).map(|x| x as f32).to_vec()).collect(),
            stuffs: places.iter().map(|p| p[..t.all.len()].iter().map(|x| *x as f32).collect()).collect(),
            old,
            won: self.ledger.won.iter().map(|w| (ByYear::of(w[0] as f32), w[1] as f32)).collect(),
        }
    }

    /// The whole ledger, for `iso-run matter --ledger` and the check.
    pub fn matter(&self) -> Option<Balance> {
        let l = &self.ledger;
        let t = &*self.board.stuffs;
        let since = l.since?;
        let mut rows: Vec<(&'static str, Row, Row)> = Vec::new();
        for (n, name) in ACCOUNTS.iter().enumerate() { rows.push((name, row(&l.start[n]), row(&l.now[n]))); }
        rows.insert(5, ("heaps", row(&l.start_heaps), self.row_of_heaps()));
        rows.insert(5, ("goods", row(&l.start_goods), self.row_of_goods()));
        // Counted again, good by good, from what lies in the stores: whatever the scales have not seen shows here.
        let mut there = vec![0.0; self.facts.goods.len()];
        for (_, s) in self.books.stores() { for (g, a) in &s.goods { there[g.index()] += a.to_f64(); } }
        let unseen = self
            .facts
            .goods
            .iter()
            .filter(|(_, g)| g.weight_t > 0.0)
            .map(|(id, g)| (g.name.clone(), (there[id.index()] - l.kinds[id.index()].measures) * g.weight_t, there[id.index()] * g.weight_t))
            .filter(|x| x.1.abs() > 1e-3)
            .collect();
        Some(Balance {
            since,
            elements: rows.iter().map(|(n, a, b)| (*n, t.bare(a), t.bare(b))).collect(),
            stuffs: rows.iter().map(|(n, a, b)| (*n, a[..t.all.len()].to_vec(), b[..t.all.len()].to_vec())).collect(),
            by_bill: self.stands_by_bill()[..t.all.len()].to_vec(),
            unseen,
            moved: l.moved,
            faults: l.faults.iter().map(|(g, t)| (self.facts.goods[*g].name.clone(), *t)).collect(),
            heaps: self.land.heaps.len(),
            won: self.facts.goods.iter().map(|(id, g)| (g.name.clone(), l.won[id.index()][1], l.won[id.index()][1] * g.weight_t)).filter(|x| x.1 > 0.0).collect(),
        })
    }
}

fn row(list: &[f64]) -> Row {
    let mut r = NOTHING;
    for (a, b) in r.iter_mut().zip(list) { *a = *b; }
    r
}

impl Ledger {
    fn account(&self, a: Account) -> Row { self.now.get(a as usize).map_or(NOTHING, |x| row(x)) }
}

/// What roots reach into, for the most part: shares of the watched stuffs in an ordinary loam.
const EARTH: [(&str, f64); 5] = [("sand", 0.55), ("clay", 0.35), ("limestone", 0.04), ("dung", 0.05), ("phosphate", 0.002)];

/// Where everything was and is, in tonnes.
pub struct Balance {
    pub since: Day,
    /// Each place, with the fourteen elements and the rest on the first day and now.
    pub elements: Vec<(&'static str, facts::stuffs::Bare, facts::stuffs::Bare)>,
    pub stuffs: Vec<(&'static str, Vec<f64>, Vec<f64>)>,
    /// The walls again, from the bills of what stands there.
    pub by_bill: Vec<f64>,
    /// Goods of which more or less lies in the stores than went over the scales: tonnes too many, and all there are.
    pub unseen: Vec<(String, f64, f64)>,
    pub moved: f64,
    /// Tonnes that came out of the making of each good and had never gone in: faults of the facts.
    pub faults: Vec<(String, f64)>,
    pub heaps: usize,
    /// What was won out of heaps: measures and tonnes.
    pub won: Vec<(String, f64, f64)>,
}

/// For the clerk who enters one act after another: what he has to remember of a run until he knows how much of it was done.
pub(crate) struct Weighed { who: Party, town: TownId, why: Why, rest: Rest, takes: Vec<(GoodId, Amount)>, gives: Vec<(GoodId, Amount)> }

impl Weighed {
    pub fn of(books: &books::Books, act: &BookAct) -> Option<Weighed> {
        let BookAct::Run { store, takes, gives, why, rest } = act else { return None };
        let s = books.get_store(*store)?;
        Some(Weighed { who: s.owner, town: s.town, why: *why, rest: rest.clone(), takes: takes.clone(), gives: gives.clone() })
    }
    pub fn on(self, scales: &Scales, share: f64, lots: &mut Lots) { scales.run(self.who, self.town, self.why, &self.rest, &self.takes, &self.gives, share, lots) }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Ledger};
    use base::*;

    /// Ten grams lay there, and a hundred families take a tonne each: together they have the ten grams once, and the rest came in since.
    #[test]
    fn a_crumb_is_shared_once_however_much_is_taken() {
        let crumb = Kind { measures: 1e-5, ..Kind::default() };
        let taken: Vec<(f64, f64)> = (0..100).map(|_| crumb.shares(1.0, 100.0)).collect();
        assert!((taken.iter().map(|t| t.0).sum::<f64>() - 1.0).abs() < 1e-9);
        assert!((taken.iter().map(|t| t.1).sum::<f64>() - (100.0 - 1e-5)).abs() < 1e-6);
        let plenty = Kind { measures: 200.0, ..Kind::default() };
        assert_eq!(plenty.shares(1.0, 100.0), (0.005, 0.0));
    }

    #[test]
    fn one_load_out_of_a_heap_makes_no_quarry_old() {
        let stone = GoodId(0);
        let mut ledger = Ledger { won: vec![[0.0; 2]], dug: vec![0.0], ..Ledger::default() };
        assert_eq!(ledger.won_of(stone), 0.0);
        ledger.digs(stone, 1.0, true);
        assert_eq!(ledger.won_of(stone), 1.0);
        ledger.digs(stone, 3.0, false);
        ledger.fades();
        assert_eq!((ledger.won_of(stone), ledger.won[0][1]), (0.25, 1.0));
    }
}
