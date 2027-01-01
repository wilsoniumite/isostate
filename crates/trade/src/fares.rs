//! What a carter, a bargeman, a train and a lorry cost (design page 8, "Changing carriers").
//!
//! A kilometre of a journey is a small share of the vehicle, the waiting for the coin laid
//! out on it, the hands with it, and its feed or fuel, all at the prices of the place. The
//! way home, half empty, is already in what a carrier `carries` (see facts/ways.toml); the
//! days on which nothing is under way are paid for here.

use crate::carrier::Carrier;
use crate::common::{Common, heads, line, usual_for, wage};
use crate::given::*;
use crate::manger::Manger;
use base::*;
use board::{Look, Takes};
use facts::{Carrier as Kind, Catalogue, Medium, Task, Ware};
use serde::{Deserialize, Serialize};
use ways::{Rate, Rates};

/// Nobody: no carrier of that kind takes people.
pub(crate) const NOBODY: u8 = u8::MAX;
/// What a tonne-kilometre is said to cost where no carrier is known. Where a railway comes
/// through a town that has never heard of one, the carriers of the other towns go there
/// ([`from_elsewhere`]).
pub(crate) const NO_WAY: f64 = 1.0e6;

/// One town's carriers on one kind of way: whom they would send and what it comes to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Fare {
    pub rate: Rate,
    /// Everything it takes had a price.
    pub sure: bool,
    /// Kilometres in a day, and metres along that cost as much as one metre up.
    pub km_day: f32,
    pub climb: f32,
    pub carries_t: f32,
    /// Hands' hours for a tonne-kilometre, waiting not counted, and to put a tonne on or take
    /// it off.
    pub hours_km: f32,
    pub hours_load: f32,
    /// Which of the kind's carriers takes people who pay for a seat, and how many; pounds and hours
    /// for a kilometre in it. The rate above is for whoever does what costs him least, and that may
    /// be to walk.
    pub rider: u8,
    pub seats: f32,
    pub seat_km: f32,
    pub seat_hours: f32,
    /// Whom he would buy a vehicle for when he needs one more, for loads and for people, and does that one cost less with its price than what stands
    /// in the yard costs without? Then he wants it for all that he carries.
    pub buys: [u8; 2],
    pub better: [bool; 2],
    /// Does anything that could go there stand in the yard, or with a neighbour who would lend it? Where not the carrier above is the one he would buy.
    pub stands: [bool; 2],
}

impl Fare {
    /// What whoever wants to travel finds with another carrier.
    pub fn of_people(&mut self, other: &Fare) {
        (self.rider, self.seats, self.seat_km, self.seat_hours) = (other.rider, other.seats, other.seat_km, other.seat_hours);
        let (r, o) = (&mut self.rate, &other.rate);
        (r.person_km, r.hours_km, r.hours_load, r.weary, r.person_among, r.hours_among) = (o.person_km, o.hours_km, o.hours_load, o.weary, o.person_among, o.hours_among);
    }
}

/// What somebody reckoning a fare can see.
pub(crate) struct Sees<'a> {
    pub price: &'a dyn Fn(GoodId) -> Option<f64>,
    pub wage: &'a dyn Fn(TradeId) -> f64,
    pub knows: &'a dyn Fn(IdeaId) -> bool,
    /// Does a law let it go without these trades?
    pub may: &'a dyn Fn(&[TradeId]) -> bool,
    /// Pounds, and hours of hands, for an hour of loading on this medium.
    pub load: &'a dyn Fn(Medium) -> (f64, f64),
    /// Is there such a vehicle in the yard already?
    pub has: &'a dyn Fn(GoodId) -> bool,
    /// Or would a neighbour lend him one ([`lent`])?
    pub lent: &'a dyn Fn(GoodId) -> bool,
    pub hour: f64,
    pub patience: f64,
    pub work_days: f64,
    pub under_way: f64,
    pub keeps: f64,
    pub haul_km: f64,
    /// What an hour in a seat is worth to a traveller, and how many times that one on foot.
    pub time: f64,
    pub weary: f64,
    pub change_hours: f64,
    /// What somebody weighs who travels with a bag.
    pub person_t: f64,
    /// Which part of the work each beast does ([`Manger::drawn`]). Nought of all of them: the yard is empty, and he
    /// would buy whichever comes cheapest.
    pub drawn: &'a [f64],
    pub manger: &'a Manger,
    /// Years for which a beast serves, and pounds that the butcher gives for it then.
    pub beast: &'a dyn Fn(GoodId) -> Option<(f64, f64)>,
    /// Hours more that a kilometre between houses takes at some pace.
    pub among: &'a dyn Fn(f64) -> f64,
}

/// A vehicle's kilometre, taken apart. For the fare and for the card.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Kilometre {
    pub hands: f64,
    pub burns: f64,
    pub vehicle: f64,
    pub waiting: f64,
    pub keeps: f64,
    pub hands_h: f64,
    /// Hours, and days on the road.
    pub hours: f64,
    pub days: f64,
    pub sure: bool,
    /// What of `burns` and of `waiting` is for the beasts themselves, and is it only their price that nobody knows?
    pub beast: [f64; 2],
    only_beast: bool,
}
impl Kilometre {
    pub fn whole(&self) -> f64 { self.hands + self.burns + self.vehicle + self.waiting + self.keeps }
    fn add(&mut self, k: &Kilometre, part: f64) {
        let mine = [&mut self.hands, &mut self.burns, &mut self.vehicle, &mut self.waiting, &mut self.keeps, &mut self.hands_h, &mut self.hours, &mut self.days];
        for (x, y) in mine.into_iter().zip([k.hands, k.burns, k.vehicle, k.waiting, k.keeps, k.hands_h, k.hours, k.days]) { *x += y * part; }
        self.beast = [0, 1].map(|n| self.beast[n] + k.beast[n] * part);
        self.sure &= k.sure;
    }
    /// The same with beasts that cost less, so that all of it comes to no more than `most`. What they eat stays what it is.
    fn beasts_for(mut self, most: f64, keeps: f64) -> Kilometre {
        let beast = self.beast[0] + self.beast[1];
        let less = ((self.whole() - most) / (1.0 + keeps)).clamp(0.0, beast);
        if less <= 0.0 { return self; }
        self.burns -= self.beast[0] * less / beast;
        self.waiting -= self.beast[1] * less / beast;
        self.keeps -= less * keeps;
        self.beast = self.beast.map(|b| b * (1.0 - less / beast));
        self.sure |= self.only_beast;
        self
    }
}

/// A kilometre of the carrier at this place in the facts, as this yard would drive it: with the beasts that stand there, each for its
/// part of the way.
pub(crate) fn driven(sees: &Sees, kind: usize, at: usize, c: &Kind) -> Kilometre {
    let teams = sees.manger.teams(kind, at);
    if teams.is_empty() { return kilometre(sees, c); }
    let all = || teams.iter().map(|t| kilometre(sees, t));
    let work: f64 = sees.drawn.iter().zip(teams).map(|w| w.0).sum();
    if work <= 0.0 { return all().min_by(|a, b| b.sure.cmp(&a.sure).then(a.whole().total_cmp(&b.whole()))).unwrap_or_else(|| kilometre(sees, c)); }
    // A horse that is past work is followed by whatever does its work for least by then. So the beast costs him no more than would make up for what
    // the best of the others saves, though a horse should fetch a hundred pounds this week. What it eats it eats: as long as that was taken from
    // the others too, oats seemed worth nothing to whoever had horses, and with oxen for sale in a town its horses stood before empty mangers.
    let best = all().filter(|k| k.sure).min_by(|a, b| a.whole().total_cmp(&b.whole()));
    let mut mean = Kilometre { sure: true, ..Kilometre::default() };
    for (k, part) in all().zip(sees.drawn).filter(|x| *x.1 > 0.0) {
        mean.add(&best.map_or(k, |b| k.beasts_for(b.whole(), sees.keeps)), part / work);
    }
    mean
}

pub(crate) fn kilometre(sees: &Sees, c: &Kind) -> Kilometre {
    let speed = c.km_an_hour.max(0.01);
    let mut others = true;
    let mut k = Kilometre { sure: true, hours: 1.0 / speed, days: 1.0 / (speed * c.hours_a_day.max(0.1)), ..Kilometre::default() };
    for (trade, n) in &c.crew {
        let hours = n / speed;
        k.hands_h += hours;
        // They are paid for the days on which they wait as well.
        k.hands += hours / sees.under_way * (sees.wage)(*trade);
    }
    for (good, n) in &c.burns {
        match ((sees.price)(*good), (sees.beast)(*good)) {
            // A beast is not burnt. It stands in the yard for years, half of what was paid for it is tied up in the mean, and
            // when it is past work the butcher gives something for it: for an ox most of what it cost.
            (Some(p), Some((years, killed))) => {
                let [worn, waits] = [(p - killed.min(p)) * n, sees.patience * 0.5 * (p + killed.min(p)) * n * years];
                k.beast = [k.beast[0] + worn, k.beast[1] + waits];
                k.burns += worn;
                k.waiting += waits;
            }
            (Some(p), None) => k.burns += p * n,
            (None, Some(_)) => (k.sure, k.only_beast) = (false, true),
            (None, None) => (k.sure, others) = (false, false),
        }
    }
    if let Some(vehicle) = c.vehicle {
        match (sees.price)(vehicle) {
            Some(p) => {
                k.vehicle = p / c.life_km.max(1.0);
                // On average it is half worn, and half of what was paid is still tied up.
                let a_year = speed * c.hours_a_day.max(0.1) * sees.work_days * sees.under_way;
                k.waiting += sees.patience * p * 0.5 / a_year;
            }
            None => (k.sure, others) = (false, false),
        }
    }
    if !k.sure {
        // What has no price yet is taken to cost as much again as everything else.
        let guess = (k.hands + k.burns + k.vehicle).max(sees.hour / speed);
        k.burns += guess;
        k.only_beast &= others;
        if k.only_beast { k.beast[0] += guess; }
    }
    k.keeps = (k.hands + k.burns + k.vehicle + k.waiting) * sees.keeps;
    k
}

/// The best carrier for loads and the best for people, on every kind of way: of those for which there is a vehicle to hand, and where there is none of all
/// of them.
pub(crate) fn fares(sees: &Sees, all: &Catalogue) -> Vec<Fare> {
    all.way_kinds.iter().map(|(id, kind)| fare(sees, id.index(), kind)).collect()
}

/// The carriers of a kind of way whose vehicles stand in the yard, for loads or for people, by what a kilometre costs with them beside what is paid for.
pub(crate) fn in_yard(sees: &Sees, place: usize, kind: &facts::WayKind, people: bool) -> Vec<u8> {
    let carries = |c: &Kind| if people { c.seats } else { c.carries_t };
    // A coach takes a parcel along, and nobody sends corn by it, unless nothing but coaches goes there at all.
    let for_people = |c: &Kind| c.seats * sees.person_t > c.carries_t;
    let parcels = people || kind.carriers.iter().all(for_people);
    let mut all: Vec<(f64, u8)> = kind.carriers.iter().enumerate().filter(|(_, c)| carries(c) > 0.0 && (parcels || !for_people(c)) && c.vehicle.is_some_and(|v| (sees.has)(v)) && goes_here(sees, c)).map(|(at, c)| {
        let k = driven(sees, place, at, c);
        let time = if people { k.hours * sees.time } else { 2.0 * c.load_hours_t * (sees.load)(kind.medium).0 / sees.haul_km };
        ((k.whole() - k.vehicle - k.waiting) / carries(c) + time + if k.sure { 0.0 } else { NO_WAY }, at as u8)
    }).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    // Of two that go with the same vehicle the better one takes all that it could do.
    let mut seen: Vec<Option<GoodId>> = Vec::new();
    all.retain(|(_, at)| { let v = kind.carriers[*at as usize].vehicle; let new = !seen.contains(&v); seen.push(v); new });
    all.into_iter().map(|a| a.1).collect()
}

fn goes_here(sees: &Sees, c: &Kind) -> bool { c.knows.iter().all(|i| (sees.knows)(*i)) && (sees.may)(&c.spares) }

fn fare(sees: &Sees, place: usize, kind: &facts::WayKind) -> Fare {
    let (hour, hands) = (sees.load)(kind.medium);
    let mut best = Fare { rate: Rate { tonne_km: NO_WAY, person_km: NO_WAY, hours_km: 1.0, ..Rate::default() }, rider: NOBODY, buys: [NOBODY; 2], km_day: 10.0, carries_t: 1.0, ..Fare::default() };
    // What he asks goes by what he can go with today. What somebody has heard of and nobody here has is a reason to buy one, and none to stand still beside a
    // sound cart: as long as the newest engine was taken for the one that stands in the yard, every yard with an older one counted as having none.
    let to_hand = |c: &Kind| c.vehicle.is_none_or(|v| (sees.has)(v) || (sees.lent)(v));
    let known = || kind.carriers.iter().filter(|c| goes_here(sees, c));
    let stands = [known().any(|c| c.carries_t > 0.0 && to_hand(c)), known().any(|c| c.seats > 0.0 && c.vehicle.is_some() && to_hand(c))];
    let mut least = f64::INFINITY;
    let mut quickest = f64::INFINITY;
    let mut seated = f64::INFINITY;
    // With the price of a vehicle, as whoever buys one reckons, and the same of the one he goes with today without what is paid for.
    let (mut anew, mut today) = ([f64::INFINITY; 2], [f64::INFINITY; 2]);
    for (at, c) in kind.carriers.iter().enumerate() {
        if !goes_here(sees, c) { continue; }
        let k = driven(sees, place, at, c);
        let speed = 1.0 / k.hours.max(1e-6);
        // Between houses the hands and the coin in the vehicle are out for longer.
        let longer = if kind.medium == Medium::Road { (sees.among)(speed) } else { 0.0 };
        let slower = (k.hands + k.waiting) * speed * longer * (1.0 + sees.keeps);
        // Whoever cannot get what it takes is chosen only where nobody can.
        let far = if k.sure { 0.0 } else { NO_WAY };
        // A vehicle in the yard is paid for. A new kind has to be cheaper than running it.
        let paid = if c.vehicle.is_some_and(|v| (sees.has)(v)) { k.vehicle + k.waiting } else { 0.0 };
        if c.carries_t > 0.0 {
            let tonne_km = k.whole() / c.carries_t;
            let load = c.load_hours_t * hour;
            let whole = far + tonne_km * sees.haul_km + 2.0 * load;
            let asks = whole - paid / c.carries_t * sees.haul_km;
            if whole < anew[0] { (anew[0], best.buys[0]) = (whole, at as u8); }
            if asks < least && (to_hand(c) || !stands[0]) {
                (least, today[0]) = (asks, asks);
                best.rate.carrier = at as u8;
                best.rate.tonne_km = tonne_km;
                best.rate.tonne_m_up = tonne_km * c.climb.max(0.0) / 1000.0;
                best.rate.tonne_load = load;
                best.rate.tonne_among = slower / c.carries_t;
                best.sure = k.sure;
                best.km_day = (1.0 / k.days.max(1e-6)) as f32;
                best.climb = c.climb.max(0.0) as f32;
                best.carries_t = c.carries_t as f32;
                best.hours_km = (k.hands_h / c.carries_t) as f32;
                best.hours_load = (c.load_hours_t * hands) as f32;
            }
        }
        if c.seats > 0.0 {
            // On foot costs nothing but time, and everybody can. But an hour of it is a longer hour.
            let on_foot = c.vehicle.is_none();
            if !on_foot {
                let whole = far + k.whole() / c.seats + sees.time / speed;
                if whole < anew[1] { (anew[1], best.buys[1]) = (whole, at as u8); }
                if !to_hand(c) && stands[1] { continue; }
            }
            let person_km = if on_foot { 0.0 } else { k.whole() / c.seats };
            let asks = far + person_km + sees.time / speed * if on_foot { sees.weary } else { 1.0 };
            if asks < quickest {
                quickest = asks;
                best.rate.person_km = person_km;
                best.rate.hours_km = 1.0 / speed;
                (best.rate.hours_among, best.rate.person_among) = (longer, if on_foot { 0.0 } else { slower / c.seats });
                best.rate.weary = if on_foot { sees.weary } else { 1.0 };
                // On foot one is already there.
                best.rate.hours_load = if on_foot { 0.0 } else { sees.change_hours };
            }
            // Somebody with more coin than time takes a seat where others walk.
            if !on_foot && asks - paid / c.seats < seated {
                (seated, today[1]) = (asks - paid / c.seats, asks - paid / c.seats);
                best.rider = at as u8;
                best.seats = c.seats as f32;
                (best.seat_km, best.seat_hours) = (person_km as f32, (1.0 / speed) as f32);
            }
        }
    }
    best.stands = stands;
    best.better = [0, 1].map(|n| stands[n] && anew[n] < today[n]);
    if quickest == f64::INFINITY && least < f64::INFINITY {
        // Nobody rides here; whoever must, goes along with a load.
        best.rate.person_km = best.rate.tonne_km;
        best.rate.hours_km = 24.0 / best.km_day.max(1.0) as f64;
        best.rate.hours_load = sees.change_hours;
    }
    best
}

/// What a thing is to be had for by a carrier who reckons his fares. Where not one whole boat was sold in a month, what somebody gave for a splinter of one says nothing of what a boat
/// costs, and it is what one costs to make here if that is more: a fare that was reckoned with barges at seven pounds could never pay for one at forty, so no bargeman bought any, and loads
/// waited for years beside a new canal.
fn to_be_had_for(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let has = cost::to_have(look, town, good).filter(|p| *p > 0.0);
    if look.facts.goods[good].measure != facts::Measure::Piece || line(look, town, look.facts.ware(Ware::Good(good))).sold.to_f64().0 >= 1.0 { return has; }
    let made = if town.index() < look.board.costs.rows() { look.board.costs[(town, good)].cost.map(Price::to_f64) } else { None };
    has.into_iter().chain(made).reduce(f64::max)
}

/// Would a neighbour lend it to a carrier whose own is broken, or who has none? He can lend what a family can own: something that costs no more than hands like his earn in a
/// year, by what it has cost for years. That is a cart, a pack horse, and one day a motor car; no engine, no steamer, no ship and no lorry. Whoever lacks one of those gives the load
/// to the carriers of the next town that have one ([`crate::drives`]).
pub(crate) fn lent(look: &Look, common: &Common, town: TownId, vehicle: GoodId) -> bool {
    let costs = line(look, town, look.facts.ware(Ware::Good(vehicle))).slow.map(Price::to_f64).or_else(|| cost::to_have(look, town, vehicle));
    costs.is_some_and(|c| c <= wage(look, common, town, common.labourer) * cost::year_hours(look, town).0)
}

/// Can loads go on a kind of way with what any carrier has or can borrow? Everywhere else somebody has to have an engine, a ship or a lorry.
pub(crate) fn by_anybody(look: &Look, common: &Common, town: TownId, kind: usize) -> bool {
    look.facts.way_kinds.rows()[kind].carriers.iter().any(|c| c.carries_t > 0.0 && c.vehicle.is_none_or(|v| lent(look, common, town, v)) && c.knows.iter().all(|i| town.index() < look.board.known.rows() && look.board.knows(town, *i)))
}

/// What the carriers of one town see. Calls `with` with it, because it borrows closures.
pub(crate) fn seen_from<R>(look: &Look, common: &Common, town: TownId, patience: f64, has: &dyn Fn(GoodId) -> bool, drawn: &[f64], with: impl FnOnce(&Sees) -> R) -> R {
    let hour = wage(look, common, town, common.labourer);
    let by_hand = |trade: Option<TradeId>| trade.map(|t| cost::hour(look, town, t, Task::Hauling, patience)).filter(|h| h.cost > 0.0);
    // One hour of loading, by whatever mixture of backs, cranes and forklifts is cheapest here.
    let (pounds, hands) = by_hand(common.labourer).map_or((hour, 1.0), |h| (h.cost, h.hands));
    let load = |m: Medium| {
        let times = look.board.effects.times(Some(town), "carry.load_hours", Some(medium_name(m)));
        let hall = look.board.councils.get(town).map_or(0.0, |c| c.market as f64);
        let times = times * (1.0 - look.given(&STALLS_SAVE) * hall);
        (pounds * times, hands * times)
    };
    let butcher = |g: GoodId| common.manger.beast(g).map_or(0.0, |b| b.killed.iter().map(|(k, n)| line(look, town, look.facts.ware(Ware::Good(*k))).going.map_or(0.0, Price::to_f64) * n).sum());
    with(&Sees {
        drawn,
        manger: &common.manger,
        beast: &|g| common.manger.beast(g).map(|_| (cost::works_years(look, g).unwrap_or(1.0), butcher(g))),
        price: &|g| common.manger.costs(g, |g| to_be_had_for(look, town, g)).or(look.facts.is_kit(g).then_some(0.0)),
        wage: &|t| wage(look, common, town, Some(t)),
        knows: &|i| town.index() < look.board.known.rows() && look.board.knows(town, i),
        may: &|spares| cost::may_spare(look, town, spares),
        load: &load,
        has,
        lent: &|g| lent(look, common, town, g),
        hour,
        patience,
        work_days: cost::WORK_DAYS,
        under_way: look.given(&UNDER_WAY),
        keeps: look.given(&KEEPS),
        haul_km: look.given(&HAUL_KM),
        time: cost::travel_hour(look, hour),
        weary: cost::weary(look.givens),
        change_hours: look.given(&CHANGE_HOURS),
        person_t: look.given(&PERSON_T),
        among: &|kmh| cost::slower_among(look.givens, kmh),
    })
}

/// Before the board is written for the first time: what is known to all, at a first wage.
pub(crate) fn first(look: &Look) -> Rates {
    let hour = look.given(&cost::given::FIRST_WAGE);
    // Such a plan knows horses alone.
    let manger = Manger::default();
    let sees = Sees {
        drawn: &[],
        manger: &manger,
        beast: &|_| None,
        price: &|_| None,
        wage: &|_| hour,
        knows: &|_| false,
        may: &|_| true,
        load: &|_| (hour, 1.0),
        has: &|_| false,
        lent: &|_| true,
        hour,
        patience: look.given(&cost::WAITING),
        work_days: cost::WORK_DAYS,
        under_way: look.given(&UNDER_WAY),
        keeps: look.given(&KEEPS),
        haul_km: look.given(&HAUL_KM),
        time: cost::travel_hour(look, hour),
        weary: cost::weary(look.givens),
        change_hours: look.given(&CHANGE_HOURS),
        person_t: look.given(&PERSON_T),
        among: &|kmh| cost::slower_among(look.givens, kmh),
    };
    let fares = fares(&sees, look.facts);
    rates(look, fares.iter().map(|f| f.rate).collect())
}

/// Tonne-kilometres a year that carriers of an old country are used to on the round out to the
/// villages, for so many who live there. What goes from town to town is in the plan.
pub(crate) fn first_rounds(look: &Look, villagers: f64) -> f64 { villagers * look.given(&FIRST_ROUNDS) }

/// What one tonne takes for each kilometre on the roads that carts have worn, at the first prices:
/// what is worn out and burnt, and the hours of the hands. They are paid for the days on which
/// they wait for a load as well.
pub(crate) fn usual_carts(look: &Look) -> Takes<f64> {
    let hour = look.given(&cost::given::FIRST_WAGE);
    // Such a plan knows horses alone.
    let manger = Manger::default();
    let sees = Sees {
        drawn: &[],
        manger: &manger,
        beast: &|_| None,
        price: &|g| cost::to_have(look, TownId(0), g).filter(|p| *p > 0.0).or(look.facts.is_kit(g).then_some(0.0)),
        wage: &|_| hour,
        knows: &|i| look.board.known.rows() > 0 && look.board.knows(TownId(0), i),
        may: &|_| true,
        load: &|_| (hour, 1.0),
        has: &|_| false,
        lent: &|_| true,
        hour,
        patience: look.given(&cost::WAITING),
        work_days: cost::WORK_DAYS,
        under_way: look.given(&UNDER_WAY),
        keeps: look.given(&KEEPS),
        haul_km: look.given(&HAUL_KM),
        time: cost::travel_hour(look, hour),
        weary: cost::weary(look.givens),
        change_hours: look.given(&CHANGE_HOURS),
        person_t: look.given(&PERSON_T),
        among: &|kmh| cost::slower_among(look.givens, kmh),
    };
    let kinds = look.facts.way_kinds.rows();
    let fares = fares(&sees, look.facts);
    let Some(k) = worn_road(look, &fares) else { return Takes::default() };
    let Some(c) = kinds[k].carriers.get(fares[k].rate.carrier as usize) else { return Takes::default() };
    let km = 1.0 / c.carries_t.max(1e-6);
    // Whatever costs least in the trough, as in any yard later on ([`Manger`]).
    let trough = cost::feed(look.facts, look.givens);
    let mut out = Takes { goods: c.burns.iter().flat_map(|(g, n)| trough.by_price(look.givens, *g, n * km, sees.price)).collect(), hours: Vec::new() };
    if let Some(v) = c.vehicle { out.goods.push((v, km / c.life_km.max(1.0))); }
    out.hours = c.crew.iter().map(|(t, n)| (*t, n / c.km_an_hour.max(0.01) * km / look.given(&UNDER_WAY))).collect();
    // Put on at one end and taken off at the other.
    if let Some(hand) = usual_for(look.facts, Task::Hauling) { out.hours.push((hand, 2.0 * c.load_hours_t / look.given(&HAUL_KM))); }
    out
}

/// The road that carts wear for themselves, where a tonne goes cheapest.
pub(crate) fn worn_road(look: &Look, fares: &[Fare]) -> Option<usize> {
    let kinds = look.facts.way_kinds.rows();
    (0..fares.len())
        .filter(|k| kinds[*k].worn && kinds[*k].medium == Medium::Road && fares[*k].rate.tonne_km < NO_WAY)
        .min_by(|a, b| fares[*a].rate.tonne_km.total_cmp(&fares[*b].rate.tonne_km).then(a.cmp(b)))
}

/// What carriers ask over the whole region, for the board: the carrier that most of them
/// send, at the mean by ratio of what those ask who send it. A town counts by what its carriers carry on that kind of way, and
/// where nobody carries anything on it yet, by its people. By its people alone the bargemen of towns without a canal, who asked what a boat would cost
/// them, made nine tenths of the fare on the only canal there was: loads were sent by it at a fifth of what its own bargemen asked, and paid twice
/// what the cart beside it took.
///
/// Or, `at_cost`, what it costs them, without what they ask more while carts are short. That is what a farmer goes by who takes his own corn
/// and timber to market with his own team.
pub(crate) fn usual(look: &Look, common: &Common, carriers: &[Carrier], at_cost: bool) -> Rates {
    let plain = |c: &Carrier| c.fares.iter().zip(&c.work).map(|(f, w)| {
        let (mut f, dear) = (*f, if at_cost && f.rate.tonne_km < NO_WAY { (w.dear as f64).max(1.0) } else { 1.0 });
        (f.rate.tonne_km, f.rate.tonne_m_up) = (f.rate.tonne_km / dear, f.rate.tonne_m_up / dear);
        f
    }).collect::<Vec<Fare>>();
    let there = || carriers.iter().filter(|c| c.gone.is_none() && !c.fares.is_empty());
    let ask: Vec<(f64, Vec<Fare>)> = there().map(|c| (1.0 + heads(look, c.town), plain(c))).collect();
    if ask.is_empty() {
        return if at_cost { common.costs.clone() } else { common.rates.clone() };
    }
    let kinds = (0..look.facts.way_kinds.len())
        .map(|k| {
            let carried: Vec<f64> = there().map(|c| c.work.get(k).map_or(0.0, |w| w.km as f64)).collect();
            let somebody = carried.iter().any(|km| *km > 0.0);
            let ask = || ask.iter().zip(&carried).map(|((heads, fares), km)| (if somebody { *km } else { *heads }, fares)).filter(|a| a.0 > 0.0);
            let mut votes: Vec<(u8, bool, f64)> = Vec::new();
            for (w, fares) in ask() {
                let f = &fares[k];
                let known = f.rate.tonne_km < NO_WAY;
                match votes.iter_mut().find(|v| v.0 == f.rate.carrier && v.1 == known) {
                    Some(v) => v.2 += w,
                    None => votes.push((f.rate.carrier, known, w)),
                }
            }
            // Where anybody can carry, those who cannot have no say.
            votes.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.total_cmp(&a.2)).then(a.0.cmp(&b.0)));
            let (carrier, known, _) = votes[0];
            let those: Vec<(f64, Rate)> = ask().map(|(w, fares)| (w, fares[k].rate)).filter(|(_, r)| r.carrier == carrier && (r.tonne_km < NO_WAY) == known).collect();
            let whole = those.iter().map(|x| x.0).sum::<f64>().max(f64::MIN_POSITIVE);
            // By ratio, as people think of prices: one town in which a horse costs what a manor does makes no way dearer in the others.
            let mean = |of: &dyn Fn(&Rate) -> f64| {
                if those.iter().any(|(_, r)| of(r) <= 0.0) { return those.iter().map(|(w, r)| w * of(r)).sum::<f64>() / whole; }
                maths::exp(those.iter().map(|(w, r)| w * maths::ln(of(r))).sum::<f64>() / whole)
            };
            Rate {
                carrier,
                tonne_km: mean(&|r| r.tonne_km),
                tonne_m_up: mean(&|r| r.tonne_m_up),
                tonne_load: mean(&|r| r.tonne_load),
                person_km: mean(&|r| r.person_km),
                hours_km: mean(&|r| r.hours_km),
                hours_load: mean(&|r| r.hours_load),
                weary: mean(&|r| r.weary.max(1.0)),
                tonne_among: mean(&|r| r.tonne_among),
                person_among: mean(&|r| r.person_among),
                hours_among: mean(&|r| r.hours_among),
            }
        })
        .collect();
    rates(look, kinds)
}

/// What a kind of way costs in a town whose own carriers know nobody for it: what it costs
/// in the region, and as many hands as the facts say.
pub(crate) fn from_elsewhere(look: &Look, rate: Rate, kind: WayKindId) -> Fare {
    let Some(c) = look.facts.way_kinds.get(kind).and_then(|k| k.carriers.get(rate.carrier as usize)) else {
        return Fare { rate, km_day: 25.0, carries_t: 1.0, rider: NOBODY, ..Fare::default() };
    };
    let speed = c.km_an_hour.max(0.01);
    let crew: f64 = c.crew.iter().map(|h| h.1).sum();
    let carries = c.carries_t.max(1e-6);
    Fare {
        rate,
        sure: true,
        km_day: (speed * c.hours_a_day.max(0.1)) as f32,
        climb: c.climb.max(0.0) as f32,
        carries_t: carries as f32,
        hours_km: (crew / speed / carries) as f32,
        hours_load: c.load_hours_t as f32,
        rider: NOBODY,
        seats: c.seats as f32,
        ..Fare::default()
    }
}

/// Adds what it costs where there is no way at all: as on the narrowest way that feet have
/// worn, and harder.
///
/// Whoever goes on a path, with a pack horse or a basket, goes on a road as well. Where oats
/// are so dear that no cart pays, loads go on somebody's back: along the road, and not through
/// the hedges beside it.
fn rates(look: &Look, mut kinds: Vec<Rate>) -> Rates {
    let path = look
        .facts
        .way_kinds
        .iter()
        .filter(|(_, k)| k.worn && k.medium == Medium::Road)
        .min_by(|a, b| a.1.wide_m.total_cmp(&b.1.wide_m).then(a.0.cmp(&b.0)))
        .map(|(id, _)| id);
    let mut open = path.and_then(|p| kinds.get(p.index()).copied()).unwrap_or(Rate { tonne_km: 1.0, person_km: 0.0, hours_km: 0.25, weary: cost::weary(look.givens), ..Rate::default() });
    if let Some(on_path) = path.and_then(|p| kinds.get(p.index()).copied()) {
        for (r, k) in kinds.iter_mut().zip(look.facts.way_kinds.rows()) {
            let walked = k.medium == Medium::Road && k.carriers.iter().any(|c| c.vehicle.is_none() && c.carries_t <= 0.0);
            if walked && on_path.tonne_km < r.tonne_km { (r.tonne_km, r.tonne_m_up, r.tonne_among) = (on_path.tonne_km, on_path.tonne_m_up, on_path.tonne_among); }
        }
    }
    let harder = look.given(&OPEN_HARDER);
    open.tonne_km *= harder;
    open.tonne_m_up *= harder;
    open.hours_km *= harder;
    Rates { by_kind: Table::from_vec(kinds), open }
}

pub(crate) fn medium_name(m: Medium) -> &'static str {
    match m {
        Medium::Road => "road",
        Medium::Rail => "rail",
        Medium::Canal => "canal",
        Medium::River => "river",
        Medium::Sea => "sea",
        Medium::Pipe => "pipe",
        Medium::Wire => "wire",
        Medium::Air => "air",
    }
}

/// Whoever loads where the facts name nobody.
pub(crate) fn loader(look: &Look, common: &Common) -> Option<TradeId> { common.labourer.or_else(|| usual_for(look.facts, Task::Hauling)) }
