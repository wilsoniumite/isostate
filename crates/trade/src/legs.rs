//! How far it is. Routes over the whole net are looked for town by town, each on a day of
//! its own; what a merchant keeps of them is a short list of towns worth thinking about.

use crate::common::{Common, alive, heads, wage};
use crate::fares::{Fare, NOBODY, NO_WAY, from_elsewhere};
use crate::given::*;
use base::*;
use board::Look;
use facts::{Medium, Travels};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use ways::{Carted, Detours, Rate, Rates, Reaching, Route, RoutesFrom, When};

/// The same way in the other direction, as the same carriers would do it: what was uphill is downhill. The tolls are those of the leg.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Side {
    /// Pounds for a tonne, tolls left out.
    pub tonne: f32,
    pub days: f32,
    pub hours: f32,
    pub on: Vec<(WayKindId, f32, f32)>,
}

/// From one town to another, as the carriers of the first would do it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Leg {
    pub to: u32,
    /// Through a pipe: for what else would go in tank wagons, and nothing else.
    pub pipe: bool,
    /// Pounds for a tonne, everything counted, and the tolls in it.
    pub tonne: f32,
    pub toll: f32,
    pub km: f32,
    pub days: f32,
    /// Hands' hours for a tonne, all the way.
    pub hours: f32,
    /// How many times as hard the way is as an empty one in good repair, when it was last looked for. What
    /// carriers ask changes more often than that, and says nothing about the road.
    pub felt: f32,
    /// What a tonne was to cost by the route that this was reckoned from, on the day on which it was found.
    pub found: f64,
    /// Kilometres on each kind of way, climbing, mud and crowding put in as length; and how
    /// often a tonne is put on or taken off there.
    pub on: Vec<(WayKindId, f32, f32)>,
    /// Pounds of it for putting a tonne on and taking it off.
    pub put_on: f32,
    pub home: Side,
    /// Only for pipes, and for the way round by the roads. All others are on the board.
    pub links: Vec<(LinkId, bool)>,
    /// What `tonne` is in each month of a usual year, where ice or low water make a difference to it:
    /// by the usual way while boats go there, and by one that is always open while they do not.
    pub by_month: Option<Box<[f32; 12]>>,
    /// The water on its way that freezes first. A load that is caught there waits for the thaw.
    pub ice: Option<LinkId>,
}

/// Where a sack could go and what that costs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Way {
    /// Pounds for one measure.
    pub pounds: f64,
    pub weeks: f64,
    /// Days of those that it waits for a cart or a boat.
    pub waits: f64,
    /// The town whose carriers take it: that from which it goes, or that to which it goes.
    pub by: TownId,
    /// It goes on a cart that would go home half empty.
    pub home: bool,
    /// It goes round by the roads, for want of a train or a boat with room ([`Common::round`]).
    pub round: bool,
    /// Which place on the cart it has: 0 for whoever waits his turn, and a dearer one before him ([`PLACES`]).
    pub place: u8,
    /// How many measures they would promise somebody today.
    pub room: f64,
    /// The water that would hold it up if it froze.
    pub ice: Option<LinkId>,
}

/// What it takes with the carriers of one of the two towns to bring a tonne from the one to the other today, whatever it is: worked out once
/// in the morning for everybody who sends anything that day. What is left to each is what his goods weigh, and how much he loses by waiting.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Taken {
    by: TownId,
    home: bool,
    round: bool,
    ice: Option<LinkId>,
    /// Hands' hours for a tonne where the room is one of hours. None where it is one of tonnes.
    hours: Option<f64>,
    /// Each place on the cart, those who wait their turn first; and how many of them there are.
    places: [Place; PLACES],
    count: usize,
}
#[derive(Clone, Copy, Debug, Default)]
struct Place { tonne: f64, weeks: f64, waits: f64, room: f64 }

/// Those who could take it: the carriers of the town from which it goes, the carts of the other that go home, and those that come for it; and the first and the
/// last of them round by the roads. For a load, and for cattle.
#[derive(Clone, Debug)]
pub(crate) struct Asked { carts: [Option<Taken>; WAYS], droves: [Option<Taken>; WAYS], pipe: bool }
const WAYS: usize = 5;

/// Places on the cart: whoever loses much by waiting gives more for his and goes before the others.
pub(crate) const PLACES: usize = 5;
/// What is given for each, as times of the fare that is asked, that of whoever waits his turn first.
pub(crate) fn places(look: &Look) -> [f64; PLACES] { [1.0, look.given(&PLACE_SECOND), look.given(&PLACE_THIRD), look.given(&PLACE_FOURTH), look.given(&PLACE_FIRST)] }

/// How a town's carriers stand to one kind of way: by place on the cart, the days that a load waits which is handed in today, and the hands'
/// hours of loads that they would still take on; and how many times its cost they ask there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Inn {
    pub wait_days: [f32; PLACES],
    pub room_h: [f32; PLACES],
    pub dear: f32,
    /// It is vehicles that are lacking there, and not hands: one more would bring more loads.
    pub few: bool,
}

/// Carts that go home from a town half empty: what part of the fare they ask of a load for the way, how many tonnes more they would
/// promise somebody today, and how long the next of them is off.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Homeward { pub from: u32, pub part: f32, pub room_t: f32, pub wait_days: f32 }

impl Common {
    fn one(&self, from: TownId, to: TownId, pipe: bool) -> Option<&Leg> { self.legs.get(from)?.iter().find(|l| l.to == to.0 && l.pipe == pipe) }
    /// The leg from one town to another, or, where only the other way is known, that one.
    pub fn leg(&self, from: TownId, to: TownId, pipe: bool) -> Option<&Leg> { self.one(from, to, pipe).or_else(|| self.one(to, from, pipe)) }

    /// The way round by the roads from one town to another as the carriers of one of the two reckon it, and whether they reckon it backwards. None where the usual way is one.
    fn by_road(&self, from: TownId, to: TownId, by: TownId) -> Option<(&Leg, bool)> {
        let one = |a: TownId, b: TownId| self.round.get(a)?.iter().find(|l| l.to == b.0);
        let (there, back) = (one(from, to).map(|l| (l, false)), one(to, from).map(|l| (l, true)));
        if by == from { there.or(back) } else { back.or(there) }
    }
    /// The way that a load goes on which some carriers have agreed with its owner.
    pub fn taken_by(&self, look: &Look, from: TownId, to: TownId, by: TownId, good: GoodId, round: bool) -> Option<(&Leg, bool)> {
        if round { self.by_road(from, to, by) } else { self.as_reckoned(look, from, to, by, good) }
    }
    /// What carriers ask, for whoever looks for the ways out of a town from which nobody drives on some of them: there nothing goes, whatever it would cost. As long as the sea stood
    /// in this list for a town without a ship its loads were to go by sea, had nobody to take them, and went round by the roads beside railways with empty trains. None where somebody drives
    /// everywhere, and for as long as no yard has been looked over.
    fn rates_of(&self, look: &Look, town: TownId) -> Option<Rates> {
        let drives = self.drives.get(town)?;
        let walks = |k: usize| look.facts.way_kinds.rows()[k].carriers.iter().any(|c| c.seats > 0.0 && c.vehicle.is_none());
        let shut = |k: usize, d: &crate::drives::Driver| [d.loads.is_none(), d.people.is_none() && !walks(k)];
        // Only what is on his way anyhow: nobody goes round a railway at the other end of the country.
        let stops = self.stops.get(town)?;
        if !drives.iter().zip(stops).enumerate().any(|(k, (d, s))| s.is_some() && shut(k, d) != [false; 2]) { return None; }
        let mut rates = self.rates.clone();
        for (k, (d, r)) in drives.iter().zip(rates.by_kind.rows_mut()).enumerate() {
            let [loads, people] = shut(k, d);
            if loads { r.tonne_km = NO_WAY; }
            if people { r.person_km = NO_WAY; }
        }
        Some(rates)
    }
    /// Does somebody drive for the carriers of a town on every kind of way that a leg goes over?
    fn is_driven(&self, by: TownId, on: &[(WayKindId, f32, f32)]) -> bool { self.drives.get(by).is_none_or(|d| on.iter().all(|on| d.get(on.0.index()).is_none_or(|d| d.loads.is_some()))) }

    /// Does what somebody has bought for himself in another town go home by the usual way, or round by the roads? None where nobody drives and there is no road: then he has it with
    /// him in the boat in which he came.
    pub fn goes_home(&self, look: &Look, from: TownId, to: TownId, good: GoodId) -> Option<bool> {
        let (leg, turned) = self.as_reckoned(look, from, to, from, good)?;
        if self.is_driven(from, if turned { &leg.home.on } else { &leg.on }) { return Some(false); }
        self.by_road(from, to, from).map(|_| true)
    }

    /// The leg a good would take: oil by pipe or in tank wagons, whichever is cheaper, all
    /// else by the ordinary ways.
    pub fn goes(&self, look: &Look, from: TownId, to: TownId, good: GoodId) -> Option<&Leg> { self.goes_by(look, good, |pipe| self.leg(from, to, pipe).filter(|l| self.is_pumped(from, l))) }
    /// A pipe without pumps is none, and oil goes in tank wagons.
    fn is_pumped(&self, by: TownId, l: &Leg) -> bool { !l.pipe || self.is_driven(by, &l.on) }
    fn goes_by<'a>(&self, look: &Look, good: GoodId, leg: impl Fn(bool) -> Option<&'a Leg>) -> Option<&'a Leg> {
        match look.facts.goods[good].travels {
            Travels::Never | Travels::Wire | Travels::Signal => None,
            Travels::Pipe => leg(true),
            Travels::Tank => match (leg(true), leg(false)) {
                (Some(p), Some(w)) => Some(if p.tonne <= w.tonne { p } else { w }),
                (p, w) => p.or(w),
            },
            Travels::Loose | Travels::Sacks | Travels::Boxed | Travels::OnFoot => leg(false),
        }
    }
    /// The way from one town to another as the carriers of one of the two reckon it, and whether they reckon it backwards.
    pub fn as_reckoned(&self, look: &Look, from: TownId, to: TownId, by: TownId, good: GoodId) -> Option<(&Leg, bool)> {
        let there = || self.goes_by(look, good, |pipe| self.one(from, to, pipe).filter(|l| self.is_pumped(by, l))).map(|l| (l, false));
        let back = || self.goes_by(look, good, |pipe| self.one(to, from, pipe).filter(|l| self.is_pumped(by, l))).map(|l| (l, true));
        if by == from { there().or_else(back) } else { back().or_else(there) }
    }

    /// To bring one measure of a good from here to there, by whoever does it best: `worth` is what it fetches there in pounds. None where it
    /// cannot go. Of those who have room today the best, and where nobody has, whoever would be.
    pub fn way(&self, look: &Look, from: TownId, to: TownId, good: GoodId, worth: f64) -> Option<Way> {
        let ways = self.by_worth(look, from, to, good, worth);
        let crumb = look.given(&HANDFUL_T) / (self.load_t[good] as f64).max(1e-9);
        ways.iter().flatten().find(|w| w.room >= crumb).or(ways[0].as_ref()).copied()
    }

    /// Everybody who could take it, the best first.
    ///
    /// Carters of both towns are on that road, and those of the other one go home again, half empty as a rule. So whoever sends
    /// something asks at the inn for them too. On the way home they take a load for less; and where that is
    /// full, or his own carters ask more or have no cart free for weeks, they come for it with an empty one. A letter has to go there first, and a cart to come.
    pub fn ways(&self, look: &Look, from: TownId, to: TownId, good: GoodId, worth: f64) -> impl Iterator<Item = Way> { self.by_worth(look, from, to, good, worth).into_iter().flatten() }
    /// The same as a short row, the empty places last: asked some ten thousand times a day, so it keeps nothing in memory.
    fn by_worth(&self, look: &Look, from: TownId, to: TownId, good: GoodId, worth: f64) -> [Option<Way>; WAYS] {
        let g = &look.facts.goods[good];
        // What a measure loses in a week on the way or at the inn: whoever has silk there wants it gone sooner than whoever has bricks.
        let loses = worth.max(0.0) * (look.given(&cost::WAITING) / rate::WEEKS_IN_YEAR + 7.0 * g.spoils_a_day);
        let rush = look.given(&RUSH);
        let mut all = match self.asked(from, to).filter(|a| !a.pipe && !matches!(g.travels, Travels::Never | Travels::Wire | Travels::Signal | Travels::Pipe)) {
            Some(asked) => {
                let (pays, load) = (self.pays_t[good] as f64, (self.load_t[good] as f64).max(1e-9));
                let crumb = look.given(&HANDFUL_T) / load;
                let by = if g.travels == Travels::OnFoot { &asked.droves } else { &asked.carts };
                std::array::from_fn(|n| by[n].as_ref().map(|t| t.for_a_measure(pays, load, crumb, rush, loses)))
            }
            None => {
                let theirs = |home: bool| if g.travels == Travels::Pipe { None } else { self.way_by(look, from, to, to, good, home, false, loses) };
                let round = |by: TownId| if matches!(g.travels, Travels::Pipe | Travels::OnFoot) { None } else { self.way_by(look, from, to, by, good, false, true, loses) };
                [self.way_by(look, from, to, from, good, false, false, loses), theirs(true), theirs(false), round(from), round(to)]
            }
        };
        let clears = look.given(&CLEARS_DAYS);
        let felt = |w: &Way| w.pounds * (1.0 + rush * w.weeks) + loses * w.weeks + if w.waits > clears { NO_WAY } else { 0.0 };
        all.sort_by(|a, b| match (a, b) {
            (Some(a), Some(b)) => felt(a).total_cmp(&felt(b)),
            (a, b) => b.is_some().cmp(&a.is_some()),
        });
        all
    }

    /// The same with the carriers of one of the two; `home` with their carts that go back there anyhow.
    #[allow(clippy::too_many_arguments)]
    fn way_by(&self, look: &Look, from: TownId, to: TownId, by: TownId, good: GoodId, home: bool, round: bool, loses: f64) -> Option<Way> {
        let (leg, turned) = self.taken_by(look, from, to, by, good, round)?;
        if by != from && leg.pipe { return None; }
        let load = (self.load_t[good] as f64).max(1e-9);
        let on_foot = look.facts.goods[good].travels == Travels::OnFoot;
        Some(self.taken(look, (leg, turned), from, by, home, round, on_foot)?.for_a_measure(self.pays_t[good] as f64, load, look.given(&HANDFUL_T) / load, look.given(&RUSH), loses))
    }

    /// What the carriers of one of the two ask for a tonne on a way that they reckon so, whatever it is; or, `on_foot`, their drovers.
    #[allow(clippy::too_many_arguments)]
    fn taken(&self, look: &Look, (leg, turned): (&Leg, bool), from: TownId, by: TownId, home: bool, round: bool, on_foot: bool) -> Option<Taken> {
        let (tonne, days, hours, on) = if turned { (leg.home.tonne, leg.home.days, leg.home.hours, &leg.home.on) } else { (leg.tonne - leg.toll, leg.days, leg.hours, &leg.on) };
        let (tonne, put_on) = (tonne.max(0.0) as f64, leg.put_on.min(tonne.max(0.0)) as f64);
        let hauler = self.hauler(by)?;
        // Where nobody has an engine or a ship there is a way all the same, without room for a sack ([`Inn`]): whoever would send something there by the only way that there is says so, and somebody
        // hears that a ship is wanted. As long as it was no way at all a land beyond the sea had no merchant, no ship, and nobody who missed one.
        let said = self.inns.get(by).map_or(&[][..], |inns| inns.as_slice());
        let inns = || on.iter().filter_map(|on| said.get(on.0.index()));
        // What is asked because carts are short is asked neither of a drover nor for a cart that goes home empty.
        let dear = inns().fold(1.0, |m: f64, w| m.max(w.dear as f64));
        let toll = leg.toll as f64;
        let one = |place: Place| { let mut places = [Place::default(); PLACES]; places[0] = place; places };
        if on_foot {
            if home { return None; }
            // Cattle walk. Somebody walks behind them, and they wait for a drover.
            let (wait, days) = (hauler.drove_days as f64, leg.km as f64 / look.given(&DROVE_KM_HOUR) / look.given(&DROVE_HOURS));
            let comes = if by == from { 0.0 } else { days };
            let place = Place { tonne: tonne / dear * (1.0 + look.given(&RUSH) * wait / 7.0) + toll, weeks: (days + wait + comes) / 7.0, waits: wait, room: f64::INFINITY };
            return Some(Taken { by, home, round, ice: leg.ice, hours: None, places: one(place), count: 1 });
        }
        // Whoever comes to the inn is not the only one that day.
        let share = look.given(&ONE_SENDER);
        if home {
            // Nothing comes home on a way on which nobody drives.
            if !self.is_driven(by, on) { return None; }
            let h = self.homeward.get(by)?.iter().find(|h| h.from == from.0)?;
            let asks = (tonne - put_on) / dear * h.part as f64 + put_on;
            let place = Place { tonne: asks + toll, weeks: (days + h.wait_days) as f64 / 7.0, waits: h.wait_days as f64, room: share * h.room_t as f64 };
            return Some(Taken { by, home, round, ice: leg.ice, hours: None, places: one(place), count: 1 });
        }
        let comes = if by == from { 0.0 } else { days as f64 };
        // Each place on the cart costs more than the one behind it, and leaves sooner. It waits where most is waiting on its way.
        let gives = places(look);
        let at = |n: usize| {
            let (wait, room_h) = inns().fold((0.0, f64::INFINITY), |m: (f64, f64), w| (m.0.max(w.wait_days[n] as f64), m.1.min(w.room_h[n] as f64)));
            Place { tonne: tonne * gives[n] + toll, weeks: (days as f64 + wait + comes) / 7.0, waits: wait, room: share * room_h }
        };
        Some(Taken { by, home, round, ice: leg.ice, hours: Some(hours as f64), places: std::array::from_fn(at), count: PLACES })
    }

    fn asked(&self, from: TownId, to: TownId) -> Option<&Asked> { self.asked.get(from.index())?.get(to.index())?.as_deref() }

    /// Every morning, when the carriers have said what they ask and the ways are known: what a tonne takes between each two towns of
    /// which somebody in one keeps an eye on the other.
    pub fn ask_at_inns(&mut self, look: &Look) {
        let towns = self.legs.len();
        let mut all: Vec<Vec<Option<Box<Asked>>>> = vec![vec![None; towns]; towns];
        for from in self.legs.ids() {
            for to in self.legs.ids().filter(|to| *to != from) {
                let (there, back) = (self.one(from, to, false).map(|l| (l, false)), self.one(to, from, false).map(|l| (l, true)));
                if there.is_none() && back.is_none() { continue; }
                let all_who = |on_foot: bool| {
                    let with = |by: TownId, home: bool| self.taken(look, if by == from { there.or(back)? } else { back.or(there)? }, from, by, home, false, on_foot);
                    let round = |by: TownId| if on_foot { None } else { self.taken(look, self.by_road(from, to, by)?, from, by, false, true, false) };
                    [with(from, false), with(to, true), with(to, false), round(from), round(to)]
                };
                let pipe = self.one(from, to, true).or_else(|| self.one(to, from, true)).is_some();
                all[from.index()][to.index()] = Some(Box::new(Asked { carts: all_who(false), droves: all_who(true), pipe }));
            }
        }
        self.asked = all;
    }
}

impl Asked {
    /// Pounds for a tonne and days, by whoever takes it for least and whenever he has room for it.
    pub fn least(&self) -> Option<(f64, f64)> { self.carts.iter().flatten().map(|t| (t.places[0].tonne, t.places[0].weeks * 7.0)).min_by(|a, b| a.0.total_cmp(&b.0)) }
}

impl Taken {
    /// For a measure that pays for so many tonnes and takes up so many: the place on the cart that is worth most to somebody who loses so much a week.
    /// `crumb` is the least that is worth a place, in measures.
    #[inline]
    fn for_a_measure(&self, pays: f64, load: f64, crumb: f64, rush: f64, loses: f64) -> Way {
        let at = |n: usize| {
            let p = &self.places[n];
            let room = match self.hours { Some(hours) => p.room / (hours * load).max(1e-9), None => p.room / load };
            Way { pounds: p.tonne * pays, weeks: p.weeks, waits: p.waits, by: self.by, home: self.home, round: self.round, place: n as u8, room, ice: self.ice }
        };
        if self.count == 1 { return at(0); }
        let mut best: Option<(f64, usize)> = None;
        for n in 0..self.count {
            let w = at(n);
            if w.room < crumb { continue; }
            let felt = w.pounds * (1.0 + rush * w.weeks) + loses * w.weeks;
            if best.is_none_or(|b| felt.total_cmp(&b.0).is_lt()) { best = Some((felt, n)); }
        }
        at(best.map_or(self.count - 1, |b| b.1))
    }
}

/// Looks for the ways out of some towns, all of them at once. `travels` says for what.
///
/// Beside them, where there are some ways on which nobody drives for a town, those that it would have if somebody did.
pub(crate) fn search(look: &Look, common: &Common, towns: &[TownId], travels: Travels, when: When) -> Vec<(TownId, RoutesFrom, Option<RoutesFrom>)> {
    let nodes: Vec<NodeId> = look.board.towns.iter().map(|(_, t)| t.node).collect();
    towns
        .par_iter()
        .map(|town| {
            let hour = cost::travel_hour(look, wage(look, common, *town, common.labourer));
            let by = |rates: &Rates| look.ways.routes_from(nodes[town.index()], &nodes, rates, travels, hour, when, look.facts);
            let Some(rates) = common.rates_of(look, *town).filter(|_| travels != Travels::Pipe) else { return (*town, by(&common.rates), None) };
            let (mut goes, would) = (by(&rates), by(&common.rates));
            // Where there is no other way it is told how one would go, and nobody does.
            for (there, other) in [(&mut goes.loads, &would.loads), (&mut goes.people, &would.people)] {
                for (r, other) in there.rows_mut().iter_mut().zip(other.rows()) { if r.is_none() { *r = other.clone(); } }
            }
            (*town, goes, Some(would))
        })
        .collect()
}

/// Where the loads and the people of a town would come on to each kind of way, if somebody drove there; and the legs of the ways by which loads would go for less than they do, if somebody here had an
/// engine, a boat or a ship for it. By those he knows what he loses by having none ([`crate::carrier::Work::lost`]).
pub(crate) fn hopes(look: &Look, common: &Common, from: TownId, usual: &RoutesFrom, would: Option<&RoutesFrom>) -> (Vec<Option<NodeId>>, Vec<Leg>) {
    let mut stops = vec![None; look.facts.way_kinds.len()];
    let mut note = |r: &Route| for l in r.links.iter().filter_map(|(id, _)| look.ways.links.get(*id)) { stops[l.kind.index()].get_or_insert(l.ends[0]); };
    usual.loads.rows().iter().chain(usual.people.rows()).flatten().for_each(&mut note);
    let Some(would) = would else { return (stops, Vec::new()) };
    would.loads.rows().iter().chain(would.people.rows()).flatten().for_each(&mut note);
    let fares = common.fares_of(from);
    let hopes = would.loads.iter().filter(|(to, _)| *to != from && alive(look, *to)).filter_map(|(to, r)| {
        let (r, usual) = (r.as_ref().filter(|r| r.tonne.is_finite())?, usual.loads.get(to)?.as_ref()?);
        let l = leg(look, common, &fares, &[], to, r, false);
        (r.tonne < usual.tonne && !common.is_driven(from, &l.on)).then_some(l)
    }).collect();
    (stops, hopes)
}

/// What a tonne costs from a town to every other by ways that are open all the year, for those to which
/// the usual way is not.
pub(crate) fn always(look: &Look, common: &Common, from: TownId, routes: &RoutesFrom) -> Vec<(TownId, f32)> {
    let to: Vec<TownId> = routes.loads.iter().filter(|(t, _)| look.board.towns.get(*t).is_some_and(|t| t.gone.is_none())).filter(|(_, r)| r.as_ref().is_some_and(|r| has_seasons(look, r))).map(|r| r.0).collect();
    if to.is_empty() { return Vec::new(); }
    let nodes: Vec<NodeId> = look.board.towns.iter().map(|(_, t)| t.node).collect();
    let found = look.ways.loads_from(nodes[from.index()], &nodes, &common.rates, Travels::Sacks, When::Always, look.facts);
    to.into_iter().filter_map(|t| Some((t, found.get(t)?.as_ref()?.tonne as f32))).collect()
}

/// Is there water on this way that is not the same all the year?
fn has_seasons(look: &Look, route: &Route) -> bool {
    route.links.iter().filter_map(|(id, _)| look.ways.links.get(*id)?.water).any(|w| w.open.iter().chain(&w.loads).any(|m| *m != u8::MAX))
}

/// What a tonne costs by the usual way in each month of a usual year, beside `always`, for which it goes
/// by ways that are always open. None where every month is as good as the others.
fn by_month(look: &Look, common: &Common, usual: &Route, always: Option<f64>) -> Option<Box<[f32; 12]>> {
    if !has_seasons(look, usual) { return None; }
    // An island that only boats reach goes without until the thaw. What that is worth to whoever waits there
    // nobody can say; it is more than any freight.
    const NO_OTHER: f64 = 20.0;
    let always = always.unwrap_or(usual.tonne * NO_OTHER);
    let mut out = Box::new([0.0f32; 12]);
    for (m, costs) in out.iter_mut().enumerate() {
        let (mut more, mut open) = (0.0, 1.0f64);
        for (id, _) in &usual.links {
            let Some(l) = look.ways.links.get(*id).filter(|l| l.water.is_some()) else { continue };
            let (felt, goes) = l.in_month(m);
            more += (felt - l.felt as f64) * l.to_go_m() / 1000.0 * common.rates.by_kind.get(l.kind).map_or(0.0, |r| r.tonne_km);
            open = open.min(goes);
        }
        let by_water = (usual.tonne + more).max(0.0).min(always.max(usual.tonne));
        *costs = maths::lerp(always.max(usual.tonne), by_water, open) as f32;
    }
    let (least, most) = out.iter().fold((f32::INFINITY, 0.0f32), |a, c| (a.0.min(*c), a.1.max(*c)));
    (most > 1.1 * least).then_some(out)
}

/// Of the kilometres that lead to the towns a merchant here deals with in a usual year, on each kind of
/// way: the part on which ice stops the boats today. And the part of all of them.
pub(crate) fn rests(look: &Look, legs: &[Leg], routes: &RoutesFrom) -> (Vec<f32>, f32) {
    let mut km = vec![[0.0f64; 2]; look.facts.way_kinds.len()];
    let mut whole = 0.0;
    for route in legs.iter().filter(|l| !l.pipe).filter_map(|l| routes.loads.get(TownId(l.to))?.as_ref()) {
        for l in route.links.iter().filter_map(|(id, _)| look.ways.links.get(*id)) {
            whole += l.to_go_m();
            let Some(w) = l.water else { continue };
            km[l.kind.index()][0] += l.to_go_m();
            if w.today == 0 { km[l.kind.index()][1] += l.to_go_m(); }
        }
    }
    let shut: f64 = km.iter().map(|k| k[1]).sum();
    (km.into_iter().map(|[all, shut]| if all > 0.0 { (shut / all) as f32 } else { 0.0 }).collect(), if whole > 0.0 { (shut / whole) as f32 } else { 0.0 })
}

/// The legs by the roads, for loads that find no train and no boat.
pub(crate) fn rounds(look: &Look, common: &Common, fares: &[Fare], from: TownId, by: &[(TownId, Route)]) -> Vec<Leg> {
    let was = common.round.get(from).map_or(&[][..], |r| r.as_slice());
    by.iter().filter(|(to, _)| alive(look, *to)).map(|(to, route)| Leg { links: route.links.clone(), ..leg(look, common, fares, was, *to, route, false) }).collect()
}

/// For towns whose usual ways to others take an engine or a ship that no neighbour lends: how one gets there by roads alone.
pub(crate) fn roads_round(look: &Look, common: &Common, routes: &[(TownId, Arc<RoutesFrom>)]) -> Vec<(TownId, Vec<(TownId, Route)>)> {
    let nodes: Vec<NodeId> = look.board.towns.iter().map(|(_, t)| t.node).collect();
    routes.par_iter().map(|(from, usual)| {
        let shut: Vec<bool> = (0..look.facts.way_kinds.len()).map(|k| !cost::by_anybody(look, *from, WayKindId::new(k))).collect();
        let asks = |r: &Route| r.links.iter().filter_map(|(id, _)| look.ways.links.get(*id)).any(|l| shut[l.kind.index()]);
        let to: Vec<TownId> = usual.loads.iter().filter(|(t, r)| t != from && alive(look, *t) && r.as_ref().is_some_and(asks)).map(|r| r.0).collect();
        if to.is_empty() { return (*from, Vec::new()); }
        let mut rates = common.rates.clone();
        for (r, _) in rates.by_kind.rows_mut().iter_mut().zip(&shut).filter(|r| *r.1) { r.tonne_km = NO_WAY; }
        let found = look.ways.loads_from(nodes[from.index()], &nodes, &rates, Travels::Sacks, When::Usual, look.facts);
        (*from, to.into_iter().filter_map(|t| Some((t, found.get(t)?.as_ref().filter(|r| !asks(r) && r.tonne.is_finite())?.clone()))).collect())
    }).collect()
}

/// The towns a merchant here keeps an eye on: the cheapest to get to, and of those further
/// off the ones with most people for what it costs.
///
/// Which towns those are follows from the usual year; how one gets there and for how much is today's.
pub(crate) fn legs(look: &Look, common: &Common, fares: &[Fare], from: TownId, routes: &RoutesFrom, today: Option<&Detours>, pipe: bool) -> Vec<Leg> {
    let mut there: Vec<(TownId, &Route)> = routes
        .loads
        .iter()
        .filter(|(to, _)| *to != from && alive(look, *to))
        .filter_map(|(to, r)| r.as_ref().filter(|r| r.tonne.is_finite()).map(|r| (to, r)))
        .collect();
    there.sort_by(|a, b| a.1.tonne.total_cmp(&b.1.tonne).then(a.0.cmp(&b.0)));
    let near = (look.given(&NEAR_TOWNS).max(1.0) as usize).min(there.len());
    let mut far: Vec<(TownId, &Route)> = there.split_off(near);
    let pull = |t: &(TownId, &Route)| heads(look, t.0) / (t.1.tonne + 1e-6);
    far.sort_by(|a, b| pull(b).total_cmp(&pull(a)).then(a.0.cmp(&b.0)));
    far.truncate(look.given(&FAR_TOWNS).max(0.0) as usize);
    let none = Vec::new();
    let always = common.always.get(from).unwrap_or(&none);
    let was = common.legs.get(from).map_or(&[][..], |r| r.as_slice());
    there
        .into_iter()
        .chain(far)
        .filter_map(|(to, usual)| {
            let now = match today.and_then(|d| Some(&d.loads[d.loads.binary_search_by_key(&to, |t| t.0).ok()?].1)) {
                Some(other) => other.as_ref()?,
                None => usual,
            };
            let mut l = leg(look, common, fares, was, to, now, pipe);
            let sure = always.iter().find(|a| a.0 == to).map(|a| a.1 as f64);
            l.by_month = by_month(look, common, usual, sure);
            // In what the carriers of this town ask.
            let own = if now.tonne > 0.0 { l.tonne / now.tonne as f32 } else { 1.0 };
            for m in l.by_month.iter_mut().flat_map(|m| m.iter_mut()) { *m *= own; }
            let open = |id: &LinkId| look.ways.links.get(*id)?.water.map(|w| w.open.iter().map(|m| *m as u32).sum::<u32>()).filter(|sum| *sum < 12 * u8::MAX as u32);
            l.ice = now.links.iter().filter_map(|(id, _)| Some((open(id)?, *id))).min().map(|x| x.1);
            Some(l)
        })
        .collect()
}

/// The route was found by what carriers ask over the whole region, and knows how full, how
/// worn and how shallow every way is and where a boat finds a quay. So its price stands, and
/// is only turned into what the carriers of this town ask, who may pay other wages.
#[allow(clippy::too_many_arguments)]
fn leg(look: &Look, common: &Common, fares: &[Fare], was: &[Leg], to: TownId, route: &Route, pipe: bool) -> Leg {
    let mut l = Leg { to: to.0, pipe, km: route.km, found: route.tonne, ..Leg::default() };
    // How hard it was when this very route was found, if it was not looked for again today.
    let was_felt = was.iter().find(|l| l.to == to.0 && l.pipe == pipe && l.found == route.tonne).map(|l| l.felt as f64).filter(|f| *f > 0.0);
    let mut toll = 0.0;
    for link in route.links.iter().filter_map(|(id, _)| look.ways.links.get(*id)) { toll += link.toll[0].to_f64() * link.length_m / 1000.0; }
    // On new and empty ways: pounds by the region's rates, and by this town's, for the way there or the way home.
    #[derive(Default)]
    struct Sum { usual: f64, own: f64, put_on: f64, days: f64, hours: f64, on: Vec<(WayKindId, f64, f64)> }
    let along = |home: bool| {
        let mut s = Sum::default();
        let mut last: Option<(WayKindId, Medium)> = None;
        let mut loads: Vec<WayKindId> = Vec::new();
        for (id, forth) in &route.links {
            let Some(link) = look.ways.links.get(*id) else { continue };
            let kind = link.kind;
            let medium = look.facts.way_kinds[kind].medium;
            // Off the cart and onto the boat.
            match last {
                None => loads.push(kind),
                Some((k, m)) if m != medium => loads.extend([k, kind]),
                Some(_) => {}
            }
            last = Some((kind, medium));
            let f = here(look, common, fares, kind);
            let rate = common.rates.by_kind.get(kind).copied().unwrap_or(f.rate);
            let length = link.to_go_m() / 1000.0;
            let up = link.climb_m[usize::from(*forth == home)].max(0.0) as f64;
            let km = length + up * f.climb as f64 / 1000.0;
            s.usual += length * rate.tonne_km + up * rate.tonne_m_up;
            s.own += length * f.rate.tonne_km + up * f.rate.tonne_m_up;
            s.days += km / (f.km_day as f64).max(0.1);
            s.hours += km * f.hours_km as f64;
            note(&mut s.on, kind, km, 0.0);
        }
        loads.extend(last.map(|k| k.0));
        for kind in loads {
            let f = here(look, common, fares, kind);
            s.usual += common.rates.by_kind.get(kind).map_or(f.rate.tonne_load, |r| r.tonne_load);
            s.own += f.rate.tonne_load;
            s.put_on += f.rate.tonne_load;
            s.hours += f.hours_load as f64;
            s.days += look.given(&CHANGE_DAYS);
            note(&mut s.on, kind, 0.0, 1.0);
        }
        s
    };
    let (there, home) = (along(false), along(true));
    // How many times as hard the real way is as an empty one in good repair. It takes so many
    // times the hours and the feed as well, or the carriers would be paid for nothing.
    let felt = was_felt.unwrap_or(if there.usual > 0.0 { (route.tonne - toll).max(0.0) / there.usual } else { 0.0 });
    l.felt = felt as f32;
    let on = |s: &Sum| s.on.iter().map(|(k, a, b)| (*k, (a * felt) as f32, (b * felt) as f32)).collect::<Vec<_>>();
    if felt > 0.0 {
        l.tonne = (there.own * felt + toll) as f32;
        l.days = (there.days * felt) as f32;
        l.hours = (there.hours * felt) as f32;
        l.put_on = (there.put_on * felt) as f32;
        l.home = Side { tonne: (home.own * felt) as f32, days: (home.days * felt) as f32, hours: (home.hours * felt) as f32, on: on(&home) };
    } else {
        // No way between them but open ground: a pack horse goes, as the route has it.
        l.tonne = route.tonne as f32;
        l.days = (route.km as f64 * common.rates.open.hours_km / look.given(&DROVE_HOURS)) as f32;
        l.home = Side { tonne: l.tonne, days: l.days, ..Side::default() };
    }
    l.toll = toll as f32;
    l.on = on(&there);
    if pipe {
        l.links = route.links.clone();
    }
    l
}

/// What this town's carriers ask on a kind of way, or, where they know nobody for it, those
/// of the other towns.
fn here(look: &Look, common: &Common, fares: &[Fare], kind: WayKindId) -> Fare {
    fares.get(kind.index()).copied().filter(|f| f.rate.tonne_km < NO_WAY).unwrap_or_else(|| {
        let rate: Rate = common.rates.by_kind.get(kind).copied().unwrap_or_default();
        from_elsewhere(look, rate, kind)
    })
}

fn note(on: &mut Vec<(WayKindId, f64, f64)>, kind: WayKindId, km: f64, loads: f64) {
    match on.iter_mut().find(|o| o.0 == kind) {
        Some(o) => {
            o.1 += km;
            o.2 += loads;
        }
        None => on.push((kind, km, loads)),
    }
}

// ---------------------------------------------------------------- travellers

/// Where the people of a town travel to: many to a large town, few to a distant one. For every
/// kilometre of travel sold, so many go there; and as many come home on other days.
pub(crate) fn journeys(look: &Look, common: &Common, town: TownId) -> Vec<(TownId, f64)> {
    let to: Vec<(TownId, f64, f64)> = common
        .legs
        .get(town)
        .into_iter()
        .flatten()
        .filter(|l| !l.pipe && l.km > 0.0)
        .map(|l| (TownId(l.to), l.km as f64, heads(look, TownId(l.to)) / l.km as f64))
        .collect();
    let whole: f64 = to.iter().map(|t| t.2).sum();
    if whole <= 0.0 {
        return Vec::new();
    }
    to.into_iter().map(|(there, km, pull)| (there, pull / whole / km / 2.0)).collect()
}

/// How somebody who pays for a seat gets about from a town.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ride {
    /// Of each kilometre, how much goes over each kind of way.
    pub on: Vec<(usize, f64)>,
    /// Pounds for a kilometre, tolls left out, and kilometres in an hour from door to door.
    pub pays: f64,
    pub kmh: f64,
}

/// By the ways on which people here go to other towns. None where no seat is to be had on any of
/// them, or only one that is slower than one's feet.
pub(crate) fn rides(look: &Look, common: &Common, town: TownId, fares: &[Fare]) -> Option<Ride> {
    let mut on: Vec<(usize, f64)> = Vec::new();
    let (mut km, mut pays, mut hours) = (0.0, 0.0, 0.0);
    for (there, people) in journeys(look, common, town) {
        let Some(route) = look.board.person_goes(town, there) else { continue };
        // A tram goes no further than the last houses, and is paid for by the ride.
        let of_the_town = |id: &LinkId| look.board.trams.iter().any(|t| t.link == *id);
        let links: Vec<&ways::Link> = route.links.iter().filter(|(id, _)| !of_the_town(id)).filter_map(|(id, _)| look.ways.links.get(*id)).collect();
        // Nobody rides half of the way and walks the other half between two towns.
        let seat = |l: &ways::Link| fares.get(l.kind.index()).filter(|f| f.rider != NOBODY);
        if links.is_empty() || !links.iter().all(|l| seat(l).is_some()) { continue; }
        for l in &links {
            let Some(f) = seat(l) else { continue };
            let far = l.to_go_m() / 1000.0 * people;
            km += far;
            pays += far * f.seat_km as f64;
            hours += far * f.seat_hours as f64;
            match on.iter_mut().find(|o| o.0 == l.kind.index()) {
                Some(o) => o.1 += far,
                None => on.push((l.kind.index(), far)),
            }
        }
        hours += people * look.given(&CHANGE_HOURS);
    }
    if km <= 0.0 || hours <= 0.0 { return None; }
    on.iter_mut().for_each(|o| o.1 /= km);
    let ride = Ride { on, pays: pays / km, kmh: km / hours };
    (ride.kmh > look.given(&cost::WALKS_KMH)).then_some(ride)
}

/// What the owners of the ways on those journeys ask, for each kilometre of travel sold. The
/// carriers owe it for everybody they carry, so it is in the price of a seat.
pub(crate) fn person_toll(look: &Look, common: &Common, town: TownId) -> f64 {
    let toll = |links: &[(LinkId, bool)]| -> f64 {
        links.iter().filter_map(|(id, _)| look.ways.links.get(*id)).map(|l| l.toll[1].to_f64() * l.length_m / 1000.0).sum()
    };
    journeys(look, common, town)
        .into_iter()
        .filter_map(|(there, people)| Some(2.0 * people * toll(&look.board.person_goes(town, there)?.links)))
        .sum()
}

/// Which market lies nearest to every field. One sweep outward from all towns at once. And
/// what goes over each lane and road between the farms and villages and their towns in a day:
/// the farms' own carts, the carriers' round, and whoever walks to market.
///
/// By what a way costs and not by what carriers ask: a farmer has a cart and a team of his own. While carts were short and freight stood at three
/// times its cost, timber stayed in the woods because of it, and without timber nobody made a cart.
pub(crate) fn sweep(look: &Look, common: &Common) -> (Arc<Table<TractId, Reaching>>, Vec<Carted>) {
    let towns: Vec<(TownId, NodeId)> = look.board.towns_alive().map(|(id, t)| (id, t.node)).collect();
    // For each who lives in its villages: tonnes brought out and journeys to market, in a day.
    let each: Vec<[f64; 2]> = look
        .board
        .towns
        .iter()
        .map(|(id, t)| {
            let round = look.board.carters.get(id).map_or(ByDay::NONE, |c| c.a_month.a_day());
            [round.0, t.journeys.a_day().0].map(|x| x / t.country.max(1) as f64)
        })
        .collect();
    let sends = |tract: TractId| {
        let line = look.board.tracts.get(tract)?;
        let town = line.market.filter(|t| look.board.towns.get(*t).is_some_and(|t| t.gone.is_none()))?;
        let live = look.board.live.get(tract).map_or(0.0, |l| (l[0] + l[1]) as f64);
        let [brought, walk] = each[town.index()].map(|x| x * live);
        Some((town, [line.carts.a_day().0, brought, walk]))
    };
    let (reach, carted) = look.ways.reaching(look.land, &towns, &common.costs, look.facts, &sends);
    (Arc::new(reach), carted)
}
