//! What everybody in trade can know: which goods belong together, how far it is, when
//! things come in, what is on the road already and how many deal in it.

use crate::given::*;
use crate::legs::{Homeward, Inn, Leg};
use crate::mouths::as_far_as_used;
use crate::seasons::Seasons;
use base::*;
use board::{LivesOn, Look, WareLine};
use facts::{Catalogue, LoanKind, Measure, RoomKind, Task, Travels, Ware};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use ways::Rates;

pub(crate) const WEEKS_IN_YEAR: f64 = 365.0 / 7.0;
pub(crate) const MONTH: i32 = 30;
/// The board counts the last thirty days as a month.
pub(crate) const WEEKS_IN_MONTH: f64 = 30.0 / 7.0;
pub(crate) const NO_FAMILY: u8 = u8::MAX;

/// Goods that one merchant deals in together: a family of design page 7.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Family {
    pub name: String,
    pub goods: Vec<GoodId>,
    /// Some of it can be had with nothing that has to be found out first.
    pub early: bool,
    /// How large a part of what people want it is, for the first day only.
    pub weight: f64,
}

/// One good in one town, as all merchants together stand to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Crowd {
    /// How many shelves there are for it.
    pub shelves: u16,
    /// What is on the road to this town.
    pub road: f64,
    /// What merchants bought here in the last thirty days, and what they would have bought and did not get,
    /// counted as the board counts its months; and both since the last market.
    pub takes: f32,
    pub vain: f32,
    pub new: [f32; 2],
}

/// A load that some merchant has sent to a town. Where it left everybody saw it go; elsewhere they hear of it with the news from there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Load { pub to: TownId, pub good: GoodId, pub from: TownId, pub sent: Day, pub comes: Day, pub by: MerchantId, pub trip: u32, pub much: f32 }

impl Load {
    /// The order in which they are kept: whoever asks for those of one good to one town finds them side by side.
    pub fn key(&self) -> (TownId, GoodId, TownId, Day, MerchantId, u32) { (self.to, self.good, self.from, self.sent, self.by, self.trip) }
}

/// What a merchant has heard of the loads of all merchants that go to a town.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Coming {
    /// Measures a week that are to come in until his own could be there, beyond what came in a week in the month before the last price that he
    /// has heard from there: that price has the usual loads in it, and not these.
    pub more: f64,
    /// The part of a gap for which he goes: he shares it with all who have sent any of it there in that month or since, as far as he has heard.
    pub part: f64,
}

/// Whoever carries for a town.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Hauler {
    pub purse: PurseId,
    pub at: u32,
    /// Days that a load waits, and a drove.
    pub wait_days: f32,
    pub drove_days: f32,
}

/// Services a merchant's desk takes: hands at the counter, clerks, letters.
pub(crate) const SERVICES: usize = 3;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Common {
    /// The day on which the region was laid out.
    pub begun: Day,
    pub families: Vec<Family>,
    pub family_of: Table<GoodId, u8>,
    /// Tonnes that one measure takes up on a cart, tonnes that it pays for, and hours at a
    /// counter to sell it.
    pub load_t: Table<GoodId, f32>,
    pub pays_t: Table<GoodId, f32>,
    pub counter_h: Table<GoodId, f32>,
    pub seasons: Seasons,
    /// What stands in for what in a horse's manger.
    pub manger: crate::manger::Manger,
    pub crowd: Cross<TownId, GoodId, Crowd>,
    /// Every load of the last weeks, in the order of where they go and what they are.
    pub loads: Vec<Load>,
    /// From each town to those a merchant there keeps an eye on.
    pub legs: Table<TownId, Vec<Leg>>,
    /// By town and then by town: what a tonne costs by ways that are open all the year, where the usual
    /// one is not.
    pub always: Table<TownId, Vec<(TownId, f32)>>,
    /// By town and kind of way: the part of the usual ways to other towns on which ice stops the boats.
    pub rests: Table<TownId, Vec<f32>>,
    /// What each water on which boats go was like when it last made a difference to anybody, and the day
    /// on which one of them became better than it was.
    pub waters: Vec<(LinkId, f32)>,
    pub thaws: Option<Day>,
    /// Towns whose boats lie in the ice.
    pub iced: BTreeSet<TownId>,
    /// What the carriers of a town say at the inn, by kind of way; and what they ask in other towns for a place on a cart that goes home.
    pub inns: Table<TownId, Vec<Inn>>,
    pub homeward: Table<TownId, Vec<Homeward>>,
    pub haulers: Table<TownId, Option<Hauler>>,
    /// What all of that comes to today for a tonne between each two towns ([`crate::legs::Asked`]), by the first and then the second. Made
    /// anew every morning; where there is none yet it is reckoned when somebody asks.
    #[serde(skip)]
    pub asked: Vec<Vec<Option<Box<crate::legs::Asked>>>>,
    /// The cheapest way from each town to all others, over whatever towns lie between ([`crate::mouths`]).
    pub far: Table<TownId, Vec<crate::mouths::Far>>,
    /// What stands beside what on the stalls, and what each town used of all of it in the last month. Made anew every morning.
    #[serde(skip)]
    pub beside: crate::beside::Beside,
    #[serde(skip)]
    pub used: Cross<TownId, WantId, f32>,
    /// What ideas make of the weeks kept in store, town by town.
    pub store_weeks: Table<TownId, f32>,
    /// Goods that were for sale or asked for anywhere last month.
    pub stirs: Table<GoodId, bool>,
    pub rates: Rates,
    /// The same without what carriers ask more while carts are short: for whoever goes with a cart of his own.
    pub costs: Rates,
    /// What goes in a day between the towns and their own country, link by link, as it was when
    /// the ways to market were last looked over.
    pub carted: Vec<ways::Carted>,
    /// The carriers last named to the ways, by kind of way.
    pub named: Vec<u8>,
    /// By the player.
    pub forbidden: BTreeSet<(TownId, GoodId)>,
    /// Towns whose ways have to be looked over at the next chance.
    pub stale: BTreeSet<TownId>,
    /// When it was last looked up which market lies nearest to every field, and whether a way
    /// has opened since.
    pub swept: Option<Day>,
    pub new_ways: bool,

    pub services: [Option<GoodId>; SERVICES],
    pub journeys: Option<GoodId>,
    pub labourer: Option<TradeId>,
    pub shop_room: Option<WareId>,
    pub safe_loan: Option<WareId>,

    /// Those in each town who have not enough to eat, and how badly, as of last week.
    pub hungry: Table<TownId, Vec<(GroupId, f64)>>,

    /// Set when somebody has no owner; then the people who might be one are looked up, and
    /// remembered until somebody asks again.
    pub seeks_owners: bool,
    pub owners: Table<TownId, Vec<(GroupId, f64)>>,
}

impl Common {
    pub fn new(look: &Look) -> Common {
        let all = look.facts;
        let south = look.land.region.middle.lat < 0.0;
        let mut c = Common {
            begun: look.day,
            seasons: Seasons::first(all, south),
            manger: crate::manger::Manger::new(look),
            family_of: Table::filled(all.goods.len(), NO_FAMILY),
            load_t: Table::filled(all.goods.len(), 0.0),
            pays_t: Table::filled(all.goods.len(), 0.0),
            counter_h: Table::filled(all.goods.len(), 0.0),
            stirs: Table::filled(all.goods.len(), true),
            crowd: Cross::new(0, all.goods.len()),
            // Design page 7 names these services, so they are looked up by their names.
            services: [all.good("shopkeeping"), all.good("office_work"), all.good("post_telegrams")],
            journeys: all.good("passenger_travel"),
            labourer: usual_for(all, Task::Hauling),
            shop_room: Some(all.ware(Ware::Room(RoomKind::Shop))),
            safe_loan: Some(all.ware(Ware::Loan(LoanKind::Safe))),
            ..Common::default()
        };
        for (id, good) in all.goods.iter() {
            // The same reckoning as in `cost::carriage`, so that a founder and a merchant see
            // the same freight.
            let load = match good.travels {
                Travels::Pipe | Travels::OnFoot => good.weight_t,
                _ => good.weight_t.max(good.bulk_m3 / look.given(&cost::given::CART_M3).max(0.1)),
            };
            c.load_t[id] = load as f32;
            let walks = if good.travels == Travels::OnFoot { look.given(&cost::given::ON_FOOT) } else { 1.0 };
            c.pays_t[id] = (load * walks) as f32;
            c.counter_h[id] = counter_hours(look, good) as f32;
            if !keeps_a_night(good) {
                continue;
            }
            let at = match c.families.iter().position(|f| f.name == good.family) {
                Some(at) => at,
                None => {
                    c.families.push(Family { name: good.family.clone(), ..Family::default() });
                    c.families.len() - 1
                }
            };
            c.families[at].goods.push(id);
            c.family_of[id] = at as u8;
            c.families[at].early |= early(look, id);
        }
        // How much of a purse each family is after, as far as the wants tell.
        for (want, w) in all.wants.iter() {
            let after: Vec<usize> = (0..c.families.len())
                .filter(|f| c.families[*f].early && c.families[*f].goods.iter().any(|g| all.goods[*g].serves.iter().any(|(s, _)| *s == want)))
                .collect();
            for f in &after {
                c.families[*f].weight += w.weight.max(0.0) / after.len() as f64;
            }
        }
        let some = c.families.iter().map(|f| f.weight).sum::<f64>().max(1.0) / c.families.len().max(1) as f64;
        for f in &mut c.families {
            // Timber, iron and tools serve no want and are bought all the same.
            f.weight += some / 2.0;
        }
        c
    }

    /// Every morning.
    pub fn wake(&mut self, look: &Look) {
        self.asked.clear();
        if !self.beside.is_ready() { self.beside = crate::beside::Beside::new(look); }
        self.used = self.beside.used(look, look.board.towns.len());
        if !self.manger.is_ready() { self.manger = crate::manger::Manger::new(look); }
        let towns = look.board.towns.len();
        self.crowd.grow_to(towns);
        self.legs.grow_to(towns, Vec::new());
        self.always.grow_to(towns, Vec::new());
        self.rests.grow_to(towns, Vec::new());
        self.haulers.grow_to(towns, None);
        self.store_weeks.grow_to(towns, 1.0);
        // A seventh of the towns each day.
        for (town, weeks) in self.store_weeks.iter_mut() {
            if (town.0 as i32 - look.day.0).rem_euclid(7) == 0 {
                *weeks = look.board.effects.times(Some(town), "stores.weeks", None) as f32;
            }
        }
        // And a thirtieth of the goods.
        for (good, stirs) in self.stirs.iter_mut() {
            if (good.0 as i32 - look.day.0).rem_euclid(30) == 0 {
                let ware = look.facts.ware(Ware::Good(good));
                *stirs = look.board.towns.ids().any(|t| {
                    let l = line(look, t, ware);
                    // A good that is new is on sale before anybody has bought any.
                    l.price.is_some() || l.next.is_some() || l.lacking().is_some()
                });
            }
        }
        // So long as somebody may still hear of it, and a month beyond that.
        let old = look.day - (look.board.oldest_news().ceil() as i32 + MONTH);
        self.loads.retain(|l| l.comes > old);
        self.seasons.day(look);
        crate::thieves::look_for_hungry(look, self);
        if self.seeks_owners {
            self.owners = owners(look);
            self.seeks_owners = false;
        }
    }

    /// In the evening: what merchants themselves bought and asked for at the stalls that stood today goes into the month, as
    /// all that was sold there does on the board.
    pub fn stalls_close(&mut self, look: &Look) {
        for (town, _) in look.board.towns_alive().filter(|t| t.0.index() < self.crowd.rows()).collect::<Vec<_>>() {
            for good in look.facts.goods.ids() {
                let c = &mut self.crowd[(town, good)];
                if (c.takes > 0.0 || c.vain > 0.0 || c.new != [0.0; 2]) && look.meets(town, look.facts.ware(Ware::Good(good))) {
                    let stays = 1.0 - 7.0 / 30.0;
                    (c.takes, c.vain) = (c.takes * stays + c.new[0], c.vain * stays + (c.new[1] - c.new[0]).max(0.0));
                    c.new = [0.0; 2];
                }
            }
        }
    }

    pub fn crowd(&self, town: TownId, good: GoodId) -> Crowd {
        if town.index() < self.crowd.rows() { self.crowd[(town, good)] } else { Crowd::default() }
    }
    /// Loads that have been handed to the carriers take their places among the others at once: the page of a good asks for them in the evening too.
    /// All of a day together, since the list holds what has been under way for months.
    pub fn are_sent(&mut self, mut loads: Vec<Load>) {
        if loads.is_empty() { return; }
        loads.append(&mut self.loads);
        loads.sort_by_key(Load::key);
        self.loads = loads;
    }
    /// The place in the list of a load that goes from one town to another.
    pub fn load_of(&self, from: TownId, to: TownId, good: GoodId, by: MerchantId, trip: u32) -> Option<usize> {
        let first = self.loads.partition_point(|l| (l.to, l.good, l.from) < (to, good, from));
        self.loads[first..].iter().take_while(|l| (l.to, l.good, l.from) == (to, good, from)).position(|l| (l.by, l.trip) == (by, trip)).map(|n| first + n)
    }
    /// What a merchant who is at home in one town has heard of the loads that go to another, he who would send one that is so many weeks
    /// under way.
    ///
    /// Of his own town he knows what left it this morning. Of any other he knows what the last letter from there told, so two who see one gap
    /// from two sides both send, and in some weeks too much comes. What has come in by the day on which the price was written that he goes by is in
    /// that price already. Of the days for which no letter can have told him yet what comes from a town he takes it that as much comes as usual:
    /// that he has heard of no cart is no sign that none is on the way.
    pub fn coming(&self, look: &Look, home: TownId, me: MerchantId, to: TownId, good: GoodId, weeks: f64) -> Coming {
        let knows = |t: TownId| hears_until(look, home, t);
        let written = knows(to);
        let month = (written - self.begun).clamp(0, MONTH);
        let there = look.day + (weeks * 7.0).ceil() as i32;
        let mut others: Vec<MerchantId> = Vec::new();
        let mut of = |good: GoodId, count: bool| {
            let all = &self.loads[self.loads.partition_point(|l| (l.to, l.good) < (to, good))..];
            let all = &all[..all.partition_point(|l| (l.to, l.good) == (to, good))];
            let mut more = 0.0;
            for from in all.chunk_by(|a, b| a.from == b.from) {
                let known = knows(from[0].from);
                let (mut usual, mut comes, mut way) = (0.0, 0.0, 0);
                for l in from.iter().filter(|l| l.sent <= known && written - l.comes < month) {
                    way = way.max(l.comes - l.sent);
                    if l.comes <= written { usual += l.much as f64 } else if l.comes <= there { comes += l.much as f64 }
                    if count && l.by != me && !others.contains(&l.by) { others.push(l.by); }
                }
                // So many days after that price was written he can overlook: what left there last, as far as he has heard, is in by then.
                let sees = ((known + way).min(there) - written).max(0) as f64;
                more += comes - usual * sees / month.max(7) as f64;
            }
            more * 7.0 / (there - written).max(7) as f64
        };
        let mut more = of(good, true);
        // Whatever else is to stand beside it fills the same want.
        for (other, as_good) in self.beside.others(good) { more += of(other, false) * as_good; }
        // Before there has been a week of trade nobody can say what usually comes.
        Coming { more: if month < 7 { 0.0 } else { more.max(0.0) }, part: 1.0 / (others.len() + 1) as f64 }
    }
    /// Of all that is on its way to a town today, how much somebody has heard of who is at home in another; and all of it.
    pub fn heard_of(&self, look: &Look, home: TownId, to: TownId, good: GoodId) -> [f64; 2] {
        let knows = |t: TownId| hears_until(look, home, t);
        self.loads.iter().filter(|l| l.to == to && l.good == good && l.comes > look.day).fold([0.0; 2], |s, l| [s[0] + if l.sent <= knows(l.from) { l.much as f64 } else { 0.0 }, s[1] + l.much as f64])
    }
    /// What those who live in a town use of a good in a month, or buy where nobody knows that, and what they went
    /// without and would buy at so many pounds. A merchant is no customer to another merchant: if each took the bids of all others for people who go
    /// without, a hundred of them would buy up a heap of dung from one another that nobody has a field for. And who wanted a sack of
    /// something at a penny is no customer for it at a pound: everybody reads that on the board alike ([`WareLine::lacking_at`]).
    pub fn wanted(&self, l: &WareLine, at: f64) -> [f64; 2] {
        [l.used.to_f64().max((l.sold - l.carried).to_f64()).max(0.0), l.lacking_at(l.lacking_here(), at, None)]
    }
    pub fn crowd_mut(&mut self, town: TownId, good: GoodId) -> &mut Crowd {
        self.crowd.grow_to(town.index() + 1);
        &mut self.crowd[(town, good)]
    }
    pub fn hauler(&self, town: TownId) -> Option<Hauler> { self.haulers.get(town).copied().flatten() }
    pub fn is_forbidden(&self, town: TownId, good: GoodId) -> bool {
        !self.forbidden.is_empty() && self.forbidden.contains(&(town, good))
    }
    pub fn goods_of(&self, family: u8) -> impl Iterator<Item = GoodId> + '_ { self.families.get(family as usize).into_iter().flat_map(|f| f.goods.iter().copied()) }
    pub fn deals_in(&self, good: GoodId) -> bool { self.family_of.get(good).is_some_and(|f| *f != NO_FAMILY) }
}

/// Goods that somebody can carry and that outlast the night after a market. What goes by wire
/// or pipe needs no merchant: towns that are joined are one market for it (`TREATIES.md`, 14).
fn keeps_a_night(good: &facts::Good) -> bool {
    !matches!(good.travels, Travels::Never | Travels::Wire | Travels::Pipe | Travels::Signal) && good.spoils_a_day < 0.4999
}

/// Can some of it be had with what is known on the first day?
fn early(look: &Look, good: GoodId) -> bool {
    let all = look.facts;
    let known = |ideas: &[IdeaId]| ideas.iter().all(|i| look.board.known.rows() > 0 && look.board.knows(TownId(0), *i));
    all.find.made_by.get(good).is_some_and(|r| r.iter().any(|r| known(&all.recipes[*r].knows)))
        || all.crops.iter().any(|(_, c)| known(&c.knows) && c.gives.iter().any(|g| g.0 == good))
        || all.herds.iter().any(|(_, h)| known(&h.knows) && (h.good == good || h.gives.iter().chain(&h.killed).any(|g| g.0 == good)))
}

/// The trade that does a task where nobody else is named.
pub(crate) fn usual_for(all: &Catalogue, task: Task) -> Option<TradeId> {
    all.trades.iter().find(|(_, t)| t.usual_for.contains(&task)).map(|(id, _)| id)
}

fn counter_hours(look: &Look, good: &facts::Good) -> f64 {
    if good.serves.is_empty() {
        return 0.0;
    }
    let at_once = match good.travels {
        Travels::Loose => look.given(&BUYS_LOOSE_KG),
        Travels::Sacks | Travels::Tank => look.given(&BUYS_SACKS_KG),
        Travels::Boxed => look.given(&BUYS_BOXED_KG),
        Travels::OnFoot => 0.0,
        Travels::Pipe | Travels::Wire | Travels::Signal | Travels::Never => return 0.0,
    };
    // A clock is one purchase whatever it weighs.
    let purchases = if good.measure == Measure::Piece || at_once <= 0.0 { 1.0 } else { good.weight_t * 1000.0 / at_once };
    purchases * look.given(&COUNTER_MINUTES) / 60.0
}

/// Whoever might own a shop in each town: people of business if there are any, else people
/// of property, else whoever has saved, else anybody. By how many they are.
fn owners(look: &Look) -> Table<TownId, Vec<(GroupId, f64)>> {
    let rank = |l: LivesOn| match l {
        LivesOn::Business => 0,
        LivesOn::Property => 1,
        LivesOn::Savings => 2,
        LivesOn::Office | LivesOn::Shopwork | LivesOn::Land => 3,
        LivesOn::Study => u8::MAX - 1,
    };
    let mut best: Table<TownId, u8> = Table::filled(look.board.towns.len(), u8::MAX);
    let mut found: Table<TownId, Vec<(GroupId, f64)>> = Table::filled(look.board.towns.len(), Vec::new());
    for (id, g) in look.board.groups_alive() {
        let heads = (g.women + g.men) as f64;
        if g.gone.is_some() || heads <= 0.0 || g.town.index() >= found.len() {
            continue;
        }
        let r = rank(g.lives_on);
        if r < best[g.town] {
            best[g.town] = r;
            found[g.town].clear();
        }
        if r == best[g.town] {
            found[g.town].push((id, heads));
        }
    }
    found
}

// ---------------------------------------------------------------- reading the board

/// A ware in a town. A town founded today has no line yet.
pub(crate) fn line(look: &Look, town: TownId, ware: WareId) -> WareLine {
    if town.index() < look.board.wares.rows() && ware.index() < look.board.wares.columns() { look.board.wares[(town, ware)] } else { WareLine::default() }
}
/// The same in another town, as a merchant who is at home here has heard of it: the last market of which a letter has
/// come (`board::Hearing`). Where he has a desk his man there goes by what he sees himself.
pub(crate) fn heard(look: &Look, home: TownId, there: TownId, ware: WareId) -> WareLine { look.board.ware_heard(home, LivesOn::Business, there, ware) }

/// Weeks until a letter from one town is in the other, the shorter the more go to and fro, and nought by a wire. Where no news
/// goes at all it is as long as a letter ever took.
pub(crate) fn letter_weeks(look: &Look, from: TownId, to: TownId) -> f64 {
    look.board.news_takes(to, LivesOn::Business, from).unwrap_or_else(|| look.board.oldest_news()) / 7.0
}

/// The last day of which a merchant who is at home in one town knows what left another: of his own he has seen it today.
fn hears_until(look: &Look, home: TownId, town: TownId) -> Day { if town == home { look.day } else { letters_until(look, town, home) } }

/// The last day of which letters from one town have come to the other. What was read once stays known when the way is cut.
pub(crate) fn letters_until(look: &Look, from: TownId, to: TownId) -> Day {
    let by_now = look.day - (letter_weeks(look, from, to) * 7.0).round() as i32;
    look.board.heard_until(to, LivesOn::Business, from).map_or(by_now, |d| d.max(by_now))
}

/// What a merchant takes a thing to be worth in a town: what was paid there in the last month. Where the last
/// market had none he hears what those offered who went home without, and reckons with the middle between that and what it
/// costs to have by now in his own town, like everybody ([`WareLine::would_pay`]). A town in which nobody has bought any for a month and nobody asks for it has no price at
/// all, whatever people remember of one. And never more than it can bring to somebody who uses it, there or further on: what was paid
/// beyond that was paid by merchants who looked at one another ([`crate::mouths`]).
pub(crate) fn goes_for(look: &Look, own: TownId, good: GoodId, l: &WareLine) -> Option<f64> {
    let goes = if l.price.is_some() { l.going.or(l.price).map(Price::to_f64) }
        else if l.turned_away.is_some() { judging::would_pay(l.keenest(), l.was(cost::to_have(look, own, good))).map(|w| w.0) }
        else { l.going.map(Price::to_f64) };
    goes.map(|g| as_far_as_used(l, g))
}
pub(crate) fn price_of(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    line(look, town, look.facts.ware(Ware::Good(good))).price.map(Price::to_f64).filter(|p| *p > 0.0)
}
/// What an hour of a trade costs here, or of common work where no trade is named. There is one
/// answer to that for everybody ([`cost::wage`]).
pub(crate) fn wage(look: &Look, common: &Common, town: TownId, trade: Option<TradeId>) -> f64 {
    trade.or(common.labourer).map_or_else(|| look.given(&cost::given::FIRST_WAGE), |t| cost::wage(look, town, t))
}
pub(crate) fn alive(look: &Look, town: TownId) -> bool { look.board.towns.get(town).is_some_and(|t| t.gone.is_none()) }
/// Everybody who buys and sells in a town, those on its land with those within it.
pub(crate) fn heads(look: &Look, town: TownId) -> f64 { look.board.towns.get(town).map_or(0.0, |t| t.people as f64 + t.country as f64) }

/// The weekday on which a ware meets in a town, asked of the look so that there is one rule.
pub(crate) fn weekday(look: &Look, town: TownId, ware: WareId) -> u8 {
    if town.index() >= look.board.towns.len() {
        return 0;
    }
    look.market_day(town, ware) as u8
}
