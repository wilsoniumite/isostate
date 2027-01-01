//! What grows and lives on the land (design page 5).
//!
//! Knows: for each tract its crops, herds, soil, standing timber, fish and wild animals,
//! this year's weather, and what is ripening.
//! Does not know: what becomes of a sack of wheat.
//! Decides, tract by tract and each on a day of its own: what to sow, how to feed the
//! soil, how many beasts to keep, what to fell or plant, what
//! machine to buy or hire, whether to clear wild ground. And village by village: which market to sell in.
//! Offers: crops, beasts, timber, fish. Wants: hands, tools, fertiliser, ground.
//! Writes: `tracts`, and its share of `uses` and `would_have`.
//!
//! # Where things are
//!
//! | | |
//! |---|---|
//! | `plot` | what is remembered of a tract |
//! | `lay` | what never changes about it: climate, slope, which crop suits |
//! | `sky`, `season` | the weather of each month; what a season makes of a crop |
//! | `soil`, `grow` | plant food; a day on every tract |
//! | `seed` | the corn that is kept back for the next sowing, bought, lent or eaten |
//! | `choose` | the farmer's year: every use of the ground asked what it would leave |
//! | `sells` | where a village sells, and its fields with it |
//! | `ground` | doing what was decided, and hearing what others did to the ground |
//! | `breaks` | new ground: who breaks it, with which hours, and when it is a field |
//! | `town` | the farms of a town: barn, ricks, pens, hands |
//! | `hands` | wages in corn, where there is more of it than of coin |
//! | `held` | families who work ground of their own: who holds what, and how it changes hands |
//! | `places` | promises of work, parted when land goes to another market |
//! | `week` | the town's week: prices, work to come, what to send for |
//! | `spades` | what hands use up of hoes, scythes and axes, and what is bought for it |
//! | `teams` | with what each kind of work is done, and which beasts and machines are bought for it: one sum |
//! | `taking` | what is new on the land, and which tracts have taken to it; who farms by what |
//! | `breed` | whether a grown young beast stays in the herd or is sold |
//! | `feed` | what a beast is worth its corn for, and how much of it is kept back |
//! | `winter` | what the herds live on while no grass grows, and where they go for it |
//! | `forest` | who holds a wood, and for how long he can wait |
//! | `dairy` | what is made up at the farm because it would not keep |
//! | `range` | herders and hunters beyond the last field |
//! | `estates` | farmland that is sold and mortgaged |
//! | `tools`, `prices`, `gather`, `yards`, `owners`, `sell` | one matter each |
//! | `open`, `show` | the first day, on which farmers think as on any other; the board and the cards |
//! | `almanac` | years of weather and harvests worked out without anybody living there |
//! | `afield` | who is at work where today, for the picture |
//!
//! # A day here
//!
//! Hands and machines go out on last night's needs. Every tract lives through a day. What
//! came in is threshed, fed, carted and entered in the books. The tracts whose day it is
//! decide. The towns whose weekday it is look round. Then each good, hour and loan that
//! meets today is asked and bid for.
//!
//! # Where a tract sells
//!
//! Where the village sells whose fields it is, and that is thought about once a year when the harvest is in ([`sells`]). Only a farm that lies by itself
//! decides alone. [`board::Call::District`] tells it. Nothing changes hands before that is
//! heard, here as little as elsewhere. Only the land of a town that has ended goes to the next
//! one at once: nobody can farm for a town that is not there, not even until tomorrow.
//!
//! # What should keep it from swinging
//!
//! Said where each cause is at work, and gathered here to be checked together: one tract in
//! 365 decides on a day; a field changes over only when its course ends; a crop that comes
//! again bears less; hectares differ; prices are believed only in part and mixed with three
//! years; barns and ricks sell what lets them last, and more only for a dearer price; herds
//! grow no faster than they breed; a field hires only as long as the hand brings in more than
//! the wage; no two promises of work run out together.

mod account;
mod almanac;
mod afield;
mod breaks;
mod breed;
mod choose;
mod dairy;
mod digs;
mod estates;
mod feed;
mod forest;
mod gather;
mod given;
mod grow;
mod ground;
mod hands;
mod held;
mod ice;
mod lay;
mod open;
mod over_sea;
mod owners;
mod places;
mod plot;
mod prices;
mod range;
mod rivers;
mod season;
mod seed;
mod sell;
mod sells;
mod show;
mod sky;
mod soil;
mod spades;
mod takes;
mod taking;
mod teams;
mod tools;
mod town;
mod week;
mod winter;
mod yards;

pub use almanac::{Almanac, Harvest, dunged};
pub use given::{FED, GIVENS};
pub use open::{ASKED, Country};

use base::keep::Unreadable;
use base::*;
use board::{Call, Card, Done, EditWhat, FieldsPages, Happening, Look, Night, OffLand, Opening, Part, Thing, Tray, WareLine, What};
use books::{BookAct, Why};
use facts::Ware;
use land::{GroundAct, Use};
use plot::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;
use town::*;

/// Could the farms of a town ever do this, in a yard or a kitchen of their own? By the rule they go
/// by.
pub fn could_run(facts: &facts::Catalogue, recipe: RecipeId) -> bool {
    facts.recipes.get(recipe).is_some_and(|r| lay::yard_of(facts, r).is_some() || dairy::made_at_the_farm(facts, r, given::SPOILS_SOON.value).is_some())
}

/// Is this something that a farmer has done to the ground, or a yard of a farm?
pub fn could_build(facts: &facts::Catalogue, build: BuildId) -> bool {
    lay::ON_THE_GROUND.iter().any(|name| facts.build(name) == Some(build)) || facts.recipes.rows().iter().any(|r| lay::yard_of(facts, r) == Some(build))
}

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Fields {
    // One row a tract. Rows of tracts that were cut up stay, empty.
    pub(crate) farms: Vec<Farm>,
    pub(crate) town_of: Vec<u32>,
    /// The day on which each farmer next decides.
    pub(crate) due: Vec<i32>,
    pub(crate) ground: Vec<Ground>,
    pub(crate) soils: Vec<Soil>,
    pub(crate) slots: Vec<[Slot; SLOTS]>,
    pub(crate) lives: Vec<Live>,
    pub(crate) woods: Vec<Woods>,
    /// Open water. Noted when a tract gets its row and kept, because the land only says who
    /// holds it now: a quay on its shore does not make a sea a field.
    pub(crate) water: Vec<bool>,
    /// One row a town.
    #[serde(serialize_with = "base::rows_by::<TownId, _, _>")]
    pub(crate) towns: Vec<TownFarm>,
    /// Cubic metres a second taken out for ditches, by reach.
    pub(crate) drawn: Vec<f32>,
    /// The river from which each tract has its water that has ditches, or a main ditch from afar: by tract.
    pub(crate) led: BTreeMap<u32, ReachId>,
    /// What each stretch carries beside what it carries in the mean of a usual year, the last
    /// days together; and which of them stand over their banks.
    #[serde(default)]
    pub(crate) runs: Vec<f32>,
    /// Cubic metres a second in each stretch today.
    #[serde(skip)]
    pub(crate) carries: Vec<f32>,
    /// How cold the water is on which boats go, by link, and that of every river, by reach.
    pub(crate) frost: Vec<Option<ways::Cold>>,
    pub(crate) river_frost: Vec<Option<ways::Cold>>,
    /// By tract: hectares and pounds a year that are lost for want of water in summer.
    #[serde(default)]
    pub(crate) thirst: std::collections::BTreeMap<u32, (f32, ByYear<f32>)>,
    #[serde(default)]
    pub(crate) floods: Vec<board::FloodLine>,
    /// Tracts to be held against the land's book tomorrow, because a turn was refused.
    pub(crate) again: Vec<u32>,
    /// Hands whose land has come under another town, and whose promises follow; and what the farms of
    /// a town had promised to whom on its last evening.
    pub(crate) places: Vec<places::Places>,
    pub(crate) left: Vec<(Day, GroupId, DealId, Key)>,
    /// Ground that is being broken, by tract, and stays what it was until then.
    pub(crate) breaks: BTreeMap<u32, Vec<breaks::Break>>,
    /// What was felled and cleared lately, by tract, for whoever draws it.
    pub(crate) lately: Vec<afield::Lately>,
    /// Who does what of the new things in each town, counted once a month, and the day of that.
    pub(crate) uses: Vec<(Day, Vec<board::UseLine>)>,
    #[serde(skip)]
    pub(crate) lay: lay::Lay,
    /// The same for a world that was fetched only to be looked at and has not lived a day.
    #[serde(skip)]
    pub(crate) looked: OnceLock<lay::Lay>,
    /// Evenings since an old country was laid out on which its farms have not yet sat down over their
    /// week: on the second of them, when purse and barn are full, all of them do.
    #[serde(skip)]
    pub(crate) laid: Option<u8>,
}

impl Fields {
    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Self { open::open(look, opening, tray) }

    /// Everything that can be worked out again is, and new tracts and towns get their rows.
    fn wake(&mut self, look: &Look) {
        self.looked.take();
        self.lay.wake(look, &self.water);
        if self.farms.len() < look.land.tracts.len() { ground::new_rows(self, look); }
    }

    /// The lay of the land for whoever only looks: a card of a year gone by is asked of a world
    /// in which nobody acts.
    pub(crate) fn lie(&self, look: &Look) -> &lay::Lay {
        if !self.lay.place.is_empty() { return &self.lay; }
        self.looked.get_or_init(|| {
            let mut lay = lay::Lay::default();
            lay.wake(look, &self.water);
            lay
        })
    }

    /// A row for a town that has begun since, and a purse to be opened for it.
    fn new_town(&mut self, look: &Look, town: TownId, tray: &mut Tray) {
        while self.towns.len() <= town.index() {
            // Towns are numbered as they are founded, so a gap is one we have not heard of.
            let mut empty = TownFarm::new(Key::default(), &self.lay);
            empty.alive = false;
            self.towns.push(empty);
        }
        if self.towns[town.index()].alive { return; }
        let key = prices::town_key(look, town).unwrap_or_else(|| key_of("town").and(town.0 as u64));
        // Its farmers bring along what they knew and believed in the town where they sold
        // until yesterday. On land that never sold anywhere it is the nearest town's.
        let stands = |id: TownId| id != town && self.towns.get(id.index()).is_some_and(|t| t.alive);
        let old = look.board.towns.get(town).map(|t| t.middle).and_then(|at| {
            let before = look.land.tract_at(at).and_then(|t| self.town_of.get(t.index())).map(|t| TownId(*t));
            before.filter(|id| stands(*id)).or_else(|| look.board.nearest_town(at, stands))
        });
        let mut tf = old.map_or_else(|| TownFarm::new(key, &self.lay), |old| self.towns[old.index()].begins_with_its_own(key, &self.lay));
        tf.common_open = owners::common_open(look, town);
        tf.told = look.day;
        if old.is_none() { prices::look_round(look, &self.lay, town, &mut tf, true); }
        self.towns[town.index()] = tf;
        tray.book(Party::Farms(town), TAG_OPEN, BookAct::Open { owner: Party::Farms(town), town });
    }

    /// The purse and the barn of a town's farms are open. The old country brings its coin
    /// and its stores; a new town has only what comes along with its tracts.
    fn opened(&mut self, look: &Look, town: TownId, purse: PurseId, store: StoreId, gone: &mut ground::Gone, leases: &mut BTreeMap<TownId, owners::Notary>, tray: &mut Tray) {
        let Some(tf) = self.towns.get_mut(town.index()) else { return };
        (tf.purse, tf.store) = (Some(purse), Some(store));
        let first = tf.first.take();
        let mut lords: Vec<(owners::Lease, f32)> = Vec::new();
        for (was, share) in std::mem::take(&mut tf.follows) {
            let (Some(old), Some(new)) = (self.towns.get(was as usize), self.towns.get(town.index())) else { continue };
            ground::pass_on(look, TownId(was), old, new, share.min(1.0) as f64, gone, tray);
            // Nobody pays twice for one field: what goes along is off the leases of the old farms today.
            let theirs = owners::leases(look, Party::Farms(TownId(was)));
            for l in &theirs { leases.entry(TownId(was)).or_insert_with(|| owners::Notary::of(TownId(was))).less(look, l.to, (l.m2 as f64 * share.min(1.0) as f64) as i64); }
            lords.extend(theirs.into_iter().map(|l| (l, share.min(1.0))));
        }
        if !lords.is_empty() && let Some(tf) = self.towns.get(town.index()) {
            leases.entry(town).or_insert_with(|| owners::Notary::of(town)).along(lords, owners::is_let(tf));
        }
        let Some(first) = first else { return };
        let who = Party::Farms(town);
        tray.book(who, TAG_PAY, BookAct::Coin { purse, coin: Coin::from_f64(first.coin as f64) });
        let gives: Vec<(GoodId, Amount)> = first.stores.iter().map(|(g, n)| (*g, Amount::from_f64(*n as f64))).filter(|(_, n)| n.is_some()).collect();
        tray.book(who, TAG_DAILY, BookAct::Run { store, takes: Vec::new(), gives, why: Why::Grown, rest: books::Rest::Usual });
    }

    /// The town whose farms a tract comes to when somebody says that it sells in this one. That
    /// may have been founded today, or have ended since it was chosen: then its farmers go to the
    /// next one, as they would have done with those of the town. Never to the one that is `ending`
    /// this evening.
    fn farms_of(&mut self, look: &Look, tract: TractId, to: TownId, ending: Option<TownId>, tray: &mut Tray) -> TownId {
        let ended = |t: TownId| look.board.towns.get(t).is_some_and(|t| t.gone.is_some());
        let at = self.lay.place.get(tract.index()).map(|p| p.at);
        let next = at.filter(|_| ended(to)).and_then(|at| look.board.towns_alive().filter(|(t, _)| Some(*t) != ending && self.towns.get(t.index()).is_some_and(|t| t.alive)).min_by(|a, b| at.far(a.1.middle).total_cmp(&at.far(b.1.middle)).then(a.0.cmp(&b.0))).map(|(t, _)| t));
        let to = next.unwrap_or(to);
        if !ended(to) && !self.towns.get(to.index()).is_some_and(|t| t.alive) { self.new_town(look, to, tray); }
        to
    }

    /// A tract sells in this town now.
    fn sells_in(&mut self, look: &Look, tract: TractId, to: TownId, gone: &mut ground::Gone, tray: &mut Tray) {
        let to = self.farms_of(look, tract, to, None, tray);
        ground::district(self, look, tract, to, gone, tray);
    }

    fn town_gone(&mut self, look: &Look, town: TownId, into: Option<TownId>, gone: &mut ground::Gone, tray: &mut Tray) {
        if town.index() >= self.towns.len() { return; }
        places::leave(self, look, town);
        // Each tract goes to whatever market is nearest to it now; those that have none in
        // reach go with the town.
        let theirs: Vec<usize> = (0..self.town_of.len()).filter(|i| self.town_of[*i] == town.0).collect();
        let mut goes: Vec<(TownId, f32)> = Vec::new();
        let mut moves: Vec<(TractId, TownId)> = Vec::new();
        for i in theirs {
            // A village goes as one, with its fields.
            let reach = choose::reach(look, look.board.asked_for(TractId(i as u32)));
            let next = [reach.near, reach.next].into_iter().flatten().map(|n| n.0).find(|t| *t != town && self.towns.get(t.index()).is_some_and(|t| t.alive));
            let Some(to) = next.or(into) else {
                self.town_of[i] = NOWHERE;
                continue;
            };
            // Those with no other market in reach go where the town did, and that may have ended too.
            let to = self.farms_of(look, TractId(i as u32), to, Some(town), tray);
            tray.call(Call::District { tract: TractId(i as u32), from: Some(town), to });
            moves.push((TractId(i as u32), to));
            let ha = farmed(&self.ground[i]);
            match goes.iter_mut().find(|g| g.0 == to) {
                Some(g) => g.1 += ha,
                None => goes.push((to, ha)),
            }
        }
        // Coin, corn and ricks go with the farmers, by what each of them farms. What they had
        // promised and what is over goes to one town.
        let mut old = std::mem::take(&mut self.towns[town.index()]);
        let mut left: f32 = goes.iter().map(|g| g.1).sum();
        for (to, ha) in goes.iter().filter(|g| g.1 > 0.0) {
            let Some(new) = self.towns.get_mut(to.index()) else { continue };
            let share = (ha / left).min(1.0);
            ground::pass_on(look, town, &old, new, share as f64, gone, tray);
            ground::hand_over(&mut old, new, [share; 2], *ha, look.day);
            left -= ha;
        }
        old.alive = false;
        old.first = None;
        // Nor is it the next best market of anybody.
        for farm in self.farms.iter_mut().filter(|f| f.beside.is_some_and(|b| b.0 == town)) { farm.beside = None; }
        let (in_corn, yards) = (std::mem::take(&mut old.in_corn), std::mem::take(&mut old.yards));
        self.towns[town.index()] = old;
        // Nobody farms for a town that is not there, not even until tomorrow. `towns` names the land
        // it knew to be the town's, and that comes to the same. But a farmer may have chosen this
        // market on the very day it was given up. Whoever would have it otherwise says so tomorrow.
        for (tract, to) in moves { ground::district(self, look, tract, to, gone, tray); }
        let heir = into.or_else(|| goes.iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|g| g.0));
        let mut old = std::mem::take(&mut self.towns[town.index()].small);
        if let Some(to) = heir {
            if let Some(new) = self.towns.get_mut(to.index()) {
                // What nobody took along who farms a hectare.
                held::hand_over(&mut old, &mut new.small, 1.0, look.day);
                new.in_corn.joins(&in_corn);
                yards::joins(new, yards);
            }
            tray.book(Party::Farms(town), TAG_DEAL, BookAct::PassOn { from: Party::Farms(town), to: Party::Farms(to), home: to });
            tray.ground(Party::Farms(town), TAG_DEAL, GroundAct::PassOn { from: Party::Farms(town), to: Party::Farms(to) });
        }
    }
}

impl Fields {
    /// The first of its pages, by what the markets of today have said of the stores. Merchants read it while the others are written.
    pub fn post_off_land(&self, night: &Night, off_land: &mut Table<TownId, Vec<OffLand>>, wares: &Cross<TownId, WareId, WareLine>) { *off_land = held::off_land(self, night, wares); }

    /// Its other pages of the board, when it is known how long a day of work is from tonight.
    pub fn post<'p>(&'p self, night: &Night, mine: &mut FieldsPages<'p>, hours: &cost::DayHours) {
        show::post(self, night, mine, hours.usual);
        mine.trust.extend(self.towns.iter().enumerate().filter(|(_, tf)| tf.alive && tf.trust.days > 0).map(|(t, tf)| (TownId(t as u32), tf.trust)));
        afield::post(self, night, mine, hours.usual);
    }
}

impl Part for Fields {
    fn name(&self) -> &'static str { "fields" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        self.wake(look);
        rivers::let_down(self, look);
        base::timed!("act/fields/ground looked at", ground::look_again(self, look, tray));
        base::timed!("act/fields/places", places::hand_over(self, look, tray));
        afield::fade(self);
        base::timed!("act/fields/hands", town::hands(self, look, tray));
        base::timed!("act/fields/new ground", breaks::day(self, look, tray));
        {
            let _step = watch!("act/fields/rivers");
            rivers::day(self, look, tray);
            ice::day(self, look, tray);
        }
        let sums = base::timed!("act/fields/growing", grow::day(self, look));
        base::timed!("act/fields/barns", town::barns(self, look, sums, tray));
        base::timed!("act/fields/where to sell", sells::evening(self, look, tray));
        base::timed!("act/fields/turns", ground::turns(self, look, tray));
        base::timed!("act/fields/sowing", seed::sow_others(self, look));
        base::timed!("act/fields/fields round", ground::fields_round(self, look));
        base::timed!("act/fields/week rounds", week::rounds(self, look, tray, false));
        base::timed!("act/fields/taking", taking::count(self, look));
        for (t, tf) in self.towns.iter_mut().enumerate().filter(|(_, t)| t.alive) { forest::tell(look, TownId(t as u32), &mut tf.kept_ha, tray); }
        for (t, tf) in self.towns.iter_mut().enumerate().filter(|(_, tf)| tf.alive && (tf.key.0 >> 8) % 7 == look.day.of_week() as u64) { sell::stand(look, TownId(t as u32), tf, tray); }
        base::timed!("act/fields/markets", sell::markets(self, look, tray));
    }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        self.wake(look);
        for (who, tag, answer) in &done.ground {
            if matches!(who, Party::Farms(_)) && *tag >= TAG_TRACT && answer.is_err() { self.again.push(*tag - TAG_TRACT); }
        }
        self.again.retain(|i| (*i as usize) < self.farms.len());
        let step = base::watch!("hear/fields/trades");
        // What goods brought in, less what was paid for others; and who had what the farms sold:
        // somebody in town, or the villages.
        // What families pay for ground is what the farms have of it.
        for r in done.received.iter().filter(|r| r.why == Why::Rent) {
            if let (Party::Group(_), Party::Farms(town)) = (r.from, r.to) && let Some(tf) = self.towns.get_mut(town.index()) { tf.took += r.coin.to_f64() as f32; }
        }
        let mut bought = vec![0.0f64; self.towns.len()];
        for t in &done.trades {
            let Some(Ware::Good(good)) = look.facts.wares.get(t.ware).copied() else { continue };
            if let Party::Farms(town) = t.buyer && let Some(sum) = bought.get_mut(town.index()) { *sum += t.coin.to_f64(); }
            for (who, sign) in [(t.seller, 1.0), (t.buyer, -1.0)] {
                if let Party::Farms(town) = who && let Some(tf) = self.towns.get_mut(town.index()) { tf.took += (sign * t.coin.to_f64()) as f32; }
            }
            if let Party::Farms(town) = t.seller && let (Some(tf), Some(k)) = (self.towns.get_mut(town.index()), self.lay.good(good)) {
                let n = t.amount.to_f64();
                tf.leaves(k as usize, n as f32, (n * look.board.out_there(t.buyer, look.land)) as f32);
            }
        }
        for (tf, coin) in self.towns.iter_mut().zip(bought).filter(|x| x.0.alive) { sell::buy(look, tf, coin); }
        drop(step);
        let step = base::watch!("hear/fields/hired");
        // What becomes of the leases of each town tonight.
        let mut leases: BTreeMap<TownId, owners::Notary> = BTreeMap::new();
        // Hands hired today are at work tomorrow.
        for t in 0..self.towns.len() {
            let tf = &mut self.towns[t];
            let town = TownId(t as u32);
            for trade in done.bought(Party::Farms(town)) {
                let kind = match look.facts.wares.get(trade.ware).copied() {
                    Some(Ware::Hours(kind)) => kind,
                    _ => continue,
                };
                let n = trade.amount.to_f64() as f32;
                hands::hired(look, town, tf, trade, tray);
                let had = tf.hire.iter_mut().find(|h| h.trade == kind).map_or(0.0, |h| { h.held += n; h.held - n });
                if Some(kind) == self.lay.ids.farmhand {
                    tf.hands += n;
                } else if let Some((_, skill)) = self.lay.ids.harvesters.filter(|h| h.0 == kind) {
                    tf.hands += (yards::leaves(tf, kind, had + n) - yards::leaves(tf, kind, had)) * skill;
                }
            }
        }
        drop(step);
        let step = base::watch!("hear/fields/calls");
        // Those of yesterday's land first: what comes today belongs to those who will be named tomorrow.
        let along: Vec<held::Goes> = done.calls.iter().filter_map(|c| if let Call::Along { from, to, town, share } = c { Some(held::Goes { from: *from, to: *to, town: *town, share: *share }) } else { None }).collect();
        held::along(self, look, &along);
        // And a new town has its part of the old purse before anybody else leaves that tonight.
        let mut gone = ground::Gone::new();
        for call in &done.calls {
            if let Call::Opened { owner: Party::Farms(town), purse, store } = call { self.opened(look, *town, *purse, *store, &mut gone, &mut leases, tray); }
        }
        for call in &done.calls {
            match call {
                Call::TownFounded { town } => self.new_town(look, *town, tray),
                Call::TownGone { town, into } => self.town_gone(look, *town, *into, &mut gone, tray),
                Call::District { tract, to, .. } => self.sells_in(look, *tract, *to, &mut gone, tray),
                Call::GroundSold { by, to, to_purse, town, m2, coin } => {
                    if let Some(tf) = self.towns.get_mut(town.index()).filter(|t| t.alive) { estates::sold(look, *town, tf, *by, *to, *to_purse, *m2, *coin, leases.entry(*town).or_insert_with(|| owners::Notary::of(*town)), tray); }
                }
                Call::GroundTaken { by, purse, from, town, coin } => {
                    if let Some(tf) = self.towns.get_mut(town.index()).filter(|t| t.alive) { estates::taken(look, *town, tf, [(*by, *purse), (*from, *purse)], *coin, leases.entry(*town).or_insert_with(|| owners::Notary::of(*town)), tray); }
                }
                Call::Split { tract, into } => ground::split(self, look, *tract, into),
                Call::Ground { from, to, share } => held::passes(self, *from, *to, *share),
                Call::Along { from, to, town, share } => places::come(self, look, *from, *to, *town, *share),
                Call::Came { from: None, to, people, .. } => ground::by_ship(self, look, *to, *people),
                Call::Claim { by, town, hours } => held::claim(self, look, *by, *town, *hours, tray),
                // For the farms of the town in which it stands now: those who ordered it may be no more.
                Call::Built { for_whom: Party::Farms(_), town, what, .. } => ground::built(self, look, *town, what),
                Call::GivenUp { for_whom: Party::Farms(_), town, what, .. } => ground::given_up(self, look, *town, what),
                _ => {}
            }
        }
        drop(step);
        let step = base::watch!("hear/fields/leases");
        for (town, notary) in leases {
            if let Some(tf) = self.towns.get(town.index()) { notary.write(look, tf, tray); }
        }
        drop(step);
        // In an old country the farms have always had tenants, owners and a plan for the week.
        self.laid = match self.laid.take() {
            Some(0) => Some(1),
            Some(_) => { week::rounds(self, look, tray, true); None }
            None => None,
        };
    }

    fn engage(&mut self, look: &Look, opening: &Opening, tray: &mut Tray) {
        sell::keeps(self, look, tray);
        sell::trades(self, look, opening, tray);
    }

    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool {
        self.wake(look);
        let by_hand = |tray: &mut Tray, of: Vec<Thing>, word: &'static str| {
            tray.tell(Happening { day: look.day, what: What::ByHand, of, at: None, said: Said::new(word), because: None, weight: 1.0 });
        };
        match edit {
            EditWhat::Harvest { town, times } => {
                if !self.towns.get(town.index()).is_some_and(|t| t.alive) { return false; }
                let times = (*times).max(0.0) as f32;
                for i in 0..self.slots.len() {
                    if self.town_of[i] != town.0 { continue; }
                    for s in self.slots[i].iter_mut().filter(|s| !s.is_free()) {
                        // What stands thins out or thickens; what is ripe is simply so much.
                        if s.stage == Stage::Ripe { s.gives *= times; } else { s.bears *= times; }
                    }
                }
                by_hand(tray, vec![Thing::Town(*town)], "fields.hand.harvest");
                true
            }
            EditWhat::Soil { edge, times } => {
                let times = times.max(0.0);
                for t in look.land.tracts_in(edge) {
                    if let Some(s) = self.soils.get_mut(t.index()) { (s.food, s.mould) = (s.food.map(|x| x * times), s.mould * times); }
                }
                by_hand(tray, Vec::new(), "fields.hand.soil");
                true
            }
            EditWhat::Cover { edge, what } => {
                let Some(to) = USES.iter().position(|u| u == what) else { return false };
                for t in look.land.tracts_in(edge) {
                    self.cover(look, t, to, share_within(look, t, edge), tray);
                }
                by_hand(tray, Vec::new(), "fields.hand.cover");
                true
            }
            _ => false,
        }
    }

    fn card(&self, look: &Look, thing: Thing) -> Option<Card> { show::card(self, look, thing) }

    fn thinks(&self, look: &Look, who: Party) -> Vec<(String, f64)> { show::thinks(self, look, who) }
    fn check(&self, look: &Look) -> Vec<String> {
        let mut out = Vec::new();
        let rows = self.farms.len();
        for (name, n) in [("town_of", self.town_of.len()), ("water", self.water.len()), ("due", self.due.len()), ("ground", self.ground.len()), ("soils", self.soils.len()), ("slots", self.slots.len()), ("lives", self.lives.len()), ("woods", self.woods.len())] {
            if n != rows { out.push(format!("fields: {name} has {n} rows for {rows} tracts")); }
        }
        if !out.is_empty() { return out; }
        for i in 0..rows {
            let sound = self.ground[i].iter().chain(&self.soils[i].food).chain([&self.soils[i].mould, &self.soils[i].foul, &self.soils[i].stirred]).chain(&self.woods[i].ages).chain(&self.woods[i].rows).all(|x| x.is_finite() && *x >= -0.01)
                && self.lives[i].herds.iter().all(|h| h.heads.is_finite() && h.heads >= 0.0)
                && self.slots[i].iter().all(|s| s.stands.is_finite() && s.gives.is_finite());
            if !sound { out.push(format!("fields: tract {i} holds a number that is none")); }
            let used: f32 = self.slots[i][..FIELDS_KEPT].iter().map(Slot::takes).sum();
            if used > self.ground[i][PLOUGH] * 1.02 + 1.0 { out.push(format!("fields: tract {i} has {used} ha of crops on {} ha of ploughland", self.ground[i][PLOUGH])); }
            let t = self.town_of[i];
            if t != NOWHERE && farmed(&self.ground[i]) > 0.1 && !self.towns.get(t as usize).is_some_and(|t| t.alive) { out.push(format!("fields: tract {i} is farmed for town {t}, which is not there (it ended on {:?}; the tract has sold there since {:?})", look.board.towns.get(TownId(t)).map(|t| t.gone), self.farms[i].sells_since)); }
        }
        for (i, list) in &self.breaks {
            let sound = list.iter().all(|b| b.ha.is_finite() && b.ha >= 0.0 && b.left.is_finite() && b.left >= 0.0 && b.left <= b.ha * b.each * 1.01 + 1.0);
            if !sound || self.farms.get(*i as usize).is_none_or(|f| f.gone) { out.push(format!("fields: of the ground that is being broken on tract {i} more work is left than it takes, or the tract is gone: {list:?}")); }
        }
        for (t, tf) in self.towns.iter().enumerate().filter(|(_, t)| t.alive) {
            let sound = tf.prices.iter().chain(&tf.ripe).chain(&tf.ricks).chain(&tf.gate).chain(&tf.pens).chain(&tf.hold).chain(&tf.held_at).chain(&tf.pays).chain(tf.tools.iter().chain(&tf.olds).flat_map(|t| [&t.cost, &t.worth])).all(|x| x.is_finite() && *x >= 0.0);
            if !sound { out.push(format!("fields: the farms of town {t} hold a number that is none")); }
            let ones = [("what winter fodder carries", tf.winters.carries), ("what is lent for the winter", tf.winters.lent), ("what beasts find", tf.winters.finds), ("what guests graze", tf.winters.visited), ("what is let", tf.let_share)];
            let of_each = tf.rears.iter().map(|x| ("the young that are reared", *x)).chain(tf.churned.iter().map(|x| ("the milk that is churned", *x)));
            if let Some((what, x)) = of_each.chain(ones).find(|(_, x)| !(0.0..=1.0001).contains(x)) { out.push(format!("fields: a share on the farms of town {t} ({what}) is {x}")); }
            held::check(t, tf, &mut out);
            if tf.store.is_some_and(|s| look.books.store(s).town != TownId(t as u32)) { out.push(format!("fields: the barn of town {t} stands in another town")); }
        }
        out.truncate(40);
        out
    }

    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name)) {
        base::leaves::names(self, each);
        // These lists hold towns and land by bare numbers, which say nothing of what they are.
        #[derive(Serialize)]
        struct ByNumber { town_of: Table<TractId, TownId>, follows: Vec<TownId>, led: Vec<TractId>, thirst: Vec<TractId>, again: Vec<TractId>, breaks: Vec<TractId> }
        let tracts = |of: &mut dyn Iterator<Item = &u32>| of.map(|t| TractId(*t)).collect();
        let by = ByNumber { town_of: Table::from_vec(self.town_of.iter().map(|t| TownId(*t)).collect()), follows: self.towns.iter().flat_map(|t| t.follows.iter().map(|x| TownId(x.0))).collect(), led: tracts(&mut self.led.keys()), thirst: tracts(&mut self.thirst.keys()), again: tracts(&mut self.again.iter()), breaks: tracts(&mut self.breaks.keys()) };
        base::leaves::names(&by, each);
    }
    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> { *self = base::keep::from_bytes(bytes)?; Ok(()) }
}

impl Fields {
    /// Turns a share of a tract to one cover by the player's hand. What has walls stays.
    fn cover(&mut self, look: &Look, tract: TractId, to: usize, share: f32, tray: &mut Tray) {
        let i = tract.index();
        if share <= 0.0 || i >= self.farms.len() || self.farms[i].gone { return; }
        let town = if self.town_of[i] != NOWHERE { Some(TownId(self.town_of[i])) } else { choose::reach(look, tract).near.map(|n| n.0) };
        // Without a town in reach nobody could hold it but the wild.
        let Some(town) = town.or_else(|| (to == WILD).then_some(TownId(0))) else { return };
        for from in 0..COVERS {
            let ha = self.ground[i][from] * share;
            if from == to || ha < 0.05 { continue; }
            ground::turn(self, look, i, from, to, ha, town, tray);
        }
        let w = &mut self.woods[i];
        match USES[to] {
            Use::Wood | Use::Wild => {
                // A grown wood, or the wild as it was.
                let room = self.ground[i][WILD] + self.ground[i][WOOD] + self.ground[i][IDLE];
                let there: f32 = w.ages.iter().sum();
                w.ages[RIPE] += (room * self.lay.place[i].trees.max(if USES[to] == Use::Wood { 0.8 } else { 0.0 }) - there).max(0.0) * share;
            }
            Use::Planted => {
                w.plant = if w.plant == NONE { self.lay.place[i].kind } else { w.plant };
                let there: f32 = w.rows.iter().sum();
                w.rows[1] += (self.ground[i][PLANTED] - there).max(0.0);
            }
            _ => {
                let left = (1.0 - share).clamp(0.0, 1.0);
                for a in &mut w.ages { *a *= left; }
            }
        }
        self.due[i] = self.due[i].min(look.day.0 + 1);
    }
}

/// How much of a tract lies within an outline: spots strewn over it and counted.
fn share_within(look: &Look, tract: TractId, edge: &Ring) -> f32 {
    const ACROSS: i64 = 9;
    let Some(t) = look.land.tracts.get(tract) else { return 0.0 };
    let b = t.edge.bounds();
    let (mut all, mut within) = (0, 0);
    for y in 0..ACROSS {
        for x in 0..ACROSS {
            let at = |lo: i32, hi: i32, n: i64| (lo as i64 + (hi as i64 - lo as i64) * (2 * n + 1) / (2 * ACROSS)) as i32;
            let s = Spot::new(at(b.lo.x, b.hi.x, x), at(b.lo.y, b.hi.y, y));
            if !t.edge.holds(s) { continue; }
            all += 1;
            if edge.holds(s) { within += 1; }
        }
    }
    if all == 0 { 0.0 } else { within as f32 / all as f32 }
}
