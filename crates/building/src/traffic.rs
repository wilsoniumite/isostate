//! What moves between places, and what more would move if it were cheaper: last year's
//! loads as everybody can read them on the board, and a promoter's guess at the rest.
//!
//! Two causes keep promoters from running away with their own hopes. Loads are worth so
//! much at the door and no more, so trade grows by the price *there* and not by the
//! freight alone: cheap freight doubles the trade in coal and hardly touches that in
//! cloth. And whatever is already being laid between two towns is on the board, so nobody
//! reckons with traffic that another line is about to take.

use crate::{given, prices, roads};
use base::*;
use board::Look;
use cost::more::Market;
use facts::{Medium, Travels, Ware};
use serde::{Deserialize, Serialize};
use ways::Rate;

/// Tonnes and pounds of one good between two towns, both ways together.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Went { pub a: TownId, pub b: TownId, pub good: GoodId, pub tonnes: ByYear<f32>, pub coin: ByYear<f32> }

/// What went between every two towns that trade, good by good, in the last year, sorted, and moved on once a month. On the first day it is what the plan of an old
/// country has going between them in a year. Nobody has seen that go: it says what the roads of old were laid for, and no company is founded on it ([`Traffic::is_known`]).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Traffic {
    went: Vec<Went>,
    /// How many months of it somebody has seen go, up to a year.
    seen: u8,
}

/// Months that make a year of loads.
const YEAR: u8 = 12;

impl Traffic {
    /// What went in the last month, as if it did so all the year round.
    fn last_month(look: &Look) -> Vec<Went> {
        let flows = look.board.flows.iter().filter(|f| f.from != f.to);
        Traffic::by_good(flows.map(|f| Went { a: f.from.min(f.to), b: f.from.max(f.to), good: f.good, tonnes: (f.a_month.to_f64() * look.facts.goods[f.good].weight_t).a_year().kept(), coin: f.coin.a_year().kept() }).collect())
    }

    /// Another month has gone by, and what went in it takes the place of a twelfth of the year. The merchants tell only of the last month, and
    /// twelve of these are no year: droves of buffaloes and cattle that went by in one month, 48,000 tonnes a year if they had gone on, were what a railway was
    /// drawn up on for forty. Until a year has been seen each month counts as much as every other, and what was supposed before the first of them as much as one.
    pub fn a_month_on(&mut self, look: &Look) {
        self.seen = (self.seen + 1).min(YEAR);
        let month = 1.0 / (self.seen + 1).min(YEAR) as f32;
        let part = |w: &Went, of: f32| Went { tonnes: w.tonnes * of, coin: w.coin * of, ..*w };
        self.went = Traffic::by_good(self.went.iter().map(|w| part(w, 1.0 - month)).chain(Traffic::last_month(look).iter().map(|w| part(w, month))).collect());
        // What has shrunk to a sack is no trade any more. What weighs nothing went by a wire.
        self.went.retain(|w| w.tonnes.0 > 0.05 || w.tonnes.0 < -0.05);
    }

    /// Has a whole year of it been seen? Whoever lays a line for forty years waits for that. By the plan of the first day 31,000 tonnes of fruit a year went seventy
    /// kilometres to a town where it was no dearer; a canal was begun in the sixth week on loads like these, and a year later hardly any of them went.
    pub fn is_known(&self) -> bool { self.seen >= YEAR }
    /// What a trial has going there every day has gone there for a year as far as anybody is concerned.
    pub fn take_as_known(&mut self) { self.seen = YEAR; }
    /// For the years before the first day: what is supposed to have gone.
    pub fn supposed(went: Vec<Went>) -> Traffic { Traffic { went, seen: 0 } }

    /// One row for each good between each two towns, sorted.
    pub fn by_good(mut all: Vec<Went>) -> Vec<Went> {
        all.sort_by_key(|w| (w.a, w.b, w.good));
        all.dedup_by(|new, old| {
            let same = (new.a, new.b, new.good) == (old.a, old.b, old.good);
            if same {
                old.tonnes += new.tonnes;
                old.coin += new.coin;
            }
            same
        });
        all
    }

    /// Everything between two towns.
    pub fn between(&self, a: TownId, b: TownId) -> &[Went] {
        let (a, b) = (a.min(b), a.max(b));
        let from = self.went.partition_point(|w| (w.a, w.b) < (a, b));
        &self.went[from..from + self.went[from..].partition_point(|w| (w.a, w.b) == (a, b))]
    }

    /// Any two towns that trade, with all the tonnes between them.
    pub fn pairs(&self) -> impl Iterator<Item = (TownId, TownId, f64)> + '_ { self.went.chunk_by(|x, y| (x.a, x.b) == (y.a, y.b)).map(|c| (c[0].a, c[0].b, c.iter().map(|w| w.tonnes.0 as f64).sum())) }

    /// The same as whoever has only the board sees it.
    pub fn on_the_board(look: &Look) -> Traffic { Traffic { went: look.board.goes_between.iter().map(|g| Went { a: g.towns[0], b: g.towns[1], good: g.good, tonnes: g.tonnes, coin: g.coin }).collect(), seen: YEAR } }
    pub fn lines(&self) -> impl Iterator<Item = board::GoesBetween> { self.went.iter().map(|w| board::GoesBetween { towns: [w.a, w.b], good: w.good, tonnes: w.tonnes, coin: w.coin }) }
}

/// Tonnes and pounds of all that is told of, as far as a medium takes it.
fn sum_of(look: &Look, went: &[Went], medium: Medium) -> [f64; 2] {
    went.iter().filter(|w| roads::takes(medium, look.facts.goods[w.good].travels)).fold([0.0; 2], |[t, c], w| [t + w.tonnes.0 as f64, c + w.coin.0 as f64])
}

/// A journey that somebody thinks of shortening.
#[derive(Clone, Copy, Debug, Default)]
pub struct Case {
    /// Tonnes and travellers a year now, and pounds a tonne is worth.
    pub tonnes: f64,
    pub people: f64,
    pub worth_t: f64,
    /// Pounds for a tonne and for a traveller, with their time, as they go now; and the hours it
    /// takes him.
    pub now: [f64; 2],
    pub hours: f64,
    pub hour: f64,
}

/// What it would be to go by a new way, before any toll: pounds for a tonne and for a traveller with
/// his time, and his hours.
#[derive(Clone, Copy, Debug, Default)]
pub struct Goes { pub pays: [f64; 2], pub hours: f64 }

/// What a new way would take in and save.
#[derive(Clone, Copy, Debug, Default)]
pub struct Takings {
    /// For each tonne-kilometre and traveller's kilometre.
    pub toll: [f64; 2],
    /// Pounds a year, of tolls, and what everybody saves beside them.
    pub tolls: f64,
    pub saves: f64,
    pub tonnes: f64,
    pub people: f64,
}

/// What goes between two towns now, and what it costs.
pub fn case(look: &Look, traffic: &Traffic, a: TownId, b: TownId) -> Option<Case> {
    let (ta, tb) = (look.board.towns.get(a)?, look.board.towns.get(b)?);
    let [pair_t, pair_coin] = sum_of(look, traffic.between(a, b), Medium::Road);
    let hour = roads::travellers_hour(look, a);
    let routes = look.board.routes.get(a);
    let loads = routes.and_then(|r| r.loads.get(b)).and_then(Option::as_ref);
    let people = routes.and_then(|r| r.people.get(b)).and_then(Option::as_ref);
    let km = ta.middle.far(tb.middle) / 1000.0 * look.given(&given::WINDS);
    // Where nothing leads, over open ground with a pack animal.
    let open = &look.board.rates.open;
    let now_t = loads.map_or(open.tonne_km * km + 2.0 * open.tonne_load, |r| r.tonne);
    let now_p = people.map_or(open.person(hour) * km, |r| r.tonne);
    let hours = people.map_or(open.hours_km * km, |r| r.hours as f64);
    // What passes all along the present way, wherever it comes from, is what the quietest
    // stretch of it sees, but for the carts that go to market there. Those are on every stretch,
    // and nowhere the same ones.
    let least = |links: &[(LinkId, bool)], of: fn(&ways::Link) -> f32| {
        links.iter().filter_map(|(l, _)| look.ways.links.get(*l)).map(of).fold(f32::INFINITY, f32::min)
    };
    let turns = look.given(&given::WOULD_TURN) * rate::YEAR;
    let passes = |r: Option<&ways::Route>, of: fn(&ways::Link) -> f32| match r {
        Some(r) if !r.links.is_empty() => least(&r.links, of) as f64 * turns,
        _ => 0.0,
    };
    let tonnes = passes(loads, |l| l.through_a_day()[0] as f32).max(pair_t);
    let people = passes(people, |l| l.through_a_day()[1] as f32);
    let worth_t = if pair_t > 0.0 { pair_coin / pair_t } else { now_t };
    // What is used while ice has shut the way was brought before, and has lain for half of that time.
    let shut = loads.map_or(0.0, |r| shut_a_year(look, r));
    let now_t = now_t + shut * shut / 2.0 * worth_t * look.given(&cost::WAITING);
    (now_t > 0.0 || now_p > 0.0).then_some(Case { tonnes, people, worth_t, now: [now_t, now_p], hours, hour })
}

/// The same for somebody who thinks of an airfield at both ends. On a road most of those who pass get off at
/// the next town, and nobody gets off an aeroplane on the way: so only those count who go from the one town
/// to the other.
pub fn case_by_air(look: &Look, traffic: &Traffic, a: TownId, b: TownId, by_road: Case) -> Case {
    let all = &look.board.travels;
    let goes = |from: TownId, to: TownId| all.binary_search_by_key(&(from, to), |t| (t.from, t.to)).map_or(ByMonth::NONE, |i| all[i].a_month.to_f64());
    // Whoever goes there comes home again.
    Case { tonnes: sum_of(look, traffic.between(a, b), Medium::Air)[0], people: ((goes(a, b) + goes(b, a)) * 2.0).a_year().0, ..by_road }
}

/// Which part of a usual year boats cannot go on this way.
fn shut_a_year(look: &Look, route: &ways::Route) -> f64 {
    let waters = || route.links.iter().filter_map(|(id, _)| look.ways.links.get(*id)?.water);
    (0..12).map(|m| 1.0 - waters().map(|w| w.open[m] as f64 / 255.0).fold(1.0, f64::min)).sum::<f64>() / 12.0
}

impl Case {
    /// What goes only a part of the way, where so much goes all of it. On the road both pass by.
    pub fn less(&self, whole: &Case) -> Case { Case { tonnes: (self.tonnes - whole.tonnes).max(0.0), people: (self.people - whole.people).max(0.0), ..*self } }
}

impl Takings {
    pub fn add(&mut self, other: &Takings) {
        self.tolls += other.tolls;
        self.saves += other.saves;
        self.tonnes = self.tonnes.max(other.tonnes);
        self.people = self.people.max(other.people);
    }
}

/// The best toll and what comes of it, if a tonne and a traveller could go so beside the toll. `loads`
/// say how many tonnes would go at a price.
///
/// Travellers have the hours of the day and no more. A journey that takes a third of the time is
/// made three times as often at the most: whoever is there sooner goes again, or further, and is
/// not away from home for longer than before (`cost::hours_out`). That is what the first railways saw,
/// two and a half to four times as many as had gone by coach.
pub fn takings(look: &Look, case: &Case, new: Goes, km: f64, loads: &Loads) -> Takings {
    let (new, hours) = (new.pays, new.hours);
    let mut out = Takings::default();
    let trips = look.given(&given::TRIPS_BEND);
    let tonnes_at = |pays: f64| if pays >= case.now[0] { 0.0 } else { loads.at(pays) };
    let as_often = if hours > 0.0 && case.hours > 0.0 { case.hours / hours } else { f64::INFINITY };
    let people_at = |pays: f64| if pays >= case.now[1] { 0.0 } else { case.people * maths::pow(case.now[1] / pays.max(1e-9), trips).min(as_often) };
    let mut free = [0.0; 2];
    for (i, at) in [&tonnes_at as &dyn Fn(f64) -> f64, &people_at].into_iter().enumerate() {
        let off = case.now[i] - new[i];
        if !off.is_finite() || off <= 0.0 || km <= 0.0 { continue; }
        // Tolls from a tenth of what is saved to nearly all of it, and the one that brings most.
        let (mut best, mut toll, mut many) = (0.0, 0.0, 0.0);
        // Where one end has none and the keenest offers a fortune for the first, the best toll lies far below a tenth of that.
        let finer: &[f64] = if i == 0 && !loads.by_line.is_empty() { &[0.05, 0.025, 0.0125, 0.006, 0.003] } else { &[] };
        for part in (1..10).map(|tenth| tenth as f64 / 10.0).chain(finer.iter().copied()) {
            let t = off * part;
            let n = at(new[i] + t);
            if n * t > best { (best, toll, many) = (n * t, t, n); }
        }
        out.toll[i] = toll / km;
        out.tolls += best;
        if i == 0 { out.tonnes = many } else { out.people = many }
        free[i] = at(new[i]) * off;
    }
    // For a road that nobody pays at the gate for, everybody keeps what it saves.
    out.saves = (free[0] + free[1]) * 0.5 + (case.tonnes * (case.now[0] - new[0]).max(0.0) + case.people * (case.now[1] - new[1]).max(0.0)) * 0.5;
    if !out.saves.is_finite() { out.saves = out.tolls; }
    out
}

/// One good between two towns.
#[derive(Clone, Copy, Debug)]
struct Load {
    good: GoodId,
    /// Tonnes a year that go now.
    goes: f64,
    /// What a tonne costs where it is cheap.
    cheap: f64,
    /// Pounds a tonne between the two prices, as far as a fare keeps them apart, and the price where it is dear.
    gap: f64,
    dear: f64,
    /// Tonnes a year used there.
    uses: f64,
    /// Megajoules in a tonne of it, if it is a fuel; and whether it is the second of the two towns where it is dear.
    holds: f64,
    to_b: bool,
}

/// Something that comes by a pipe or a wire and by nothing else, and the two markets between which such a line would lie: where it is cheap and where it is dear.
#[derive(Clone)]
struct ByLine {
    from: Market,
    to: Market,
    weighs: f64,
    /// What one costs to make where it is dear.
    most: f64,
}

impl ByLine {
    /// Tonnes a year that would go for so many pounds each: what the one end would still take at what it costs at the other and the fare. With every tonne that goes it gets dearer here and cheaper there, and the line can ask no more than what is left between the two.
    ///
    /// Thirty-five pipes between the towns of one country had promised eight million pounds of tolls a year and took four hundred thousand. They had been reckoned by the gap of the day before they were laid, or where nobody had any by what the
    /// keenest offered for the first tonne, times all that would be used there.
    fn goes(&self, pays: f64) -> f64 {
        let fare = pays.max(0.0) * self.weighs;
        let (mut lo, mut hi) = (self.from.price, self.to.best().min(self.most) - fare);
        if hi <= lo || lo <= 0.0 { return 0.0; }
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if self.from.spares(mid) < self.to.room(mid + fare) { lo = mid } else { hi = mid }
        }
        (self.from.spares(hi).min(self.to.room(lo + fare)).at_least_none() * self.weighs).a_year().0
    }
}

/// Everything that goes between two towns, and everything that would if a tonne went for less: goods that are cheap in one and dear in the other. Each good is
/// reckoned by its own price. Coal that costs a pound where it is burnt, eighty hundredths of it for the cart, becomes three times as cheap by a boat, and a beast at
/// eight pounds hardly cheaper; as long as both stood in one sum, by the mean of what all loads are worth, no promoter ever saw what a boat is for.
#[derive(Clone)]
pub struct Loads {
    goods: Vec<Load>,
    /// Of these, by their place in the list, what comes by a line alone.
    by_line: Vec<(usize, ByLine)>,
    /// What is burnt at either end ([`fires`]).
    burnt: [Vec<(GoodId, f64, f64)>; 2],
    /// Tonnes that pass here from elsewhere, and pounds that one of them is worth.
    passing: [f64; 2],
    /// What a tonne pays now that goes by other means. That is the ceiling for all that could go by a cart: a tonne of gas is worth thousands, and as long as whatever else would go by the same pipe was thought to pay as much, a
    /// pipe for two hundred tonnes of oil and wine promised half a million pounds a year.
    by_cart: f64,
    /// What a tonne pays now.
    now: f64,
    /// Of what a place uses, the part that would come from a cheaper one; and how strongly trade grows by the price at the door.
    share: f64,
    bends: f64,
    /// Tonnes a year that the way itself lets pass, however little they pay: a canal takes no more boats than the water at its top will lock through.
    most: f64,
}

/// What people would pay for a thing that nobody has there: what those offered who went without, or
/// half as much again as it costs elsewhere.
fn offered(line: &board::WareLine, elsewhere: f64) -> f64 { line.would_pay().unwrap_or(0.0).max(elsewhere * 1.5) }

/// What has usually been paid, each market by what was sold there, as in a bill: at the last mark somebody who gave a fortune for the last nail would call for a
/// railway.
fn usual(l: &board::WareLine) -> Option<Price> { l.going.or(l.slow).filter(|_| l.price.is_some()) }

/// What is sold for its heat alone, with the megajoules in a tonne of it: what warms a room and does nothing else for anybody, and what is dug and burns. Timber burns
/// too, and is bought for beams; and oil for a lamp costs forty times what its heat would.
fn is_burnt(look: &Look, id: GoodId, g: &facts::Good) -> Option<f64> {
    let b = g.burns.as_ref().filter(|_| g.weight_t > 0.0 && g.serves.len() <= 1)?;
    (!g.serves.is_empty() || look.facts.ores.iter().any(|(_, o)| o.old.is_none() && o.good == id)).then(|| b.mj / g.weight_t)
}

/// All that is burnt in a town in a year, by fuel: megajoules, and pounds that one of them costs there.
fn fires(look: &Look, town: TownId) -> Vec<(GoodId, f64, f64)> {
    let of = |(id, g): (GoodId, &facts::Good)| {
        let holds = is_burnt(look, id, g)?;
        let line = prices::line(look, town, look.facts.ware(Ware::Good(id)))?;
        let mj = line.use_usual.a_year().0 * g.weight_t * holds;
        (mj > 0.0).then_some((id, mj, usual(line)?.to_f64() / (g.weight_t * holds)))
    };
    look.facts.goods.iter().filter_map(of).collect()
}

impl Loads {
    /// Between two towns by a medium. `case` says what a tonne pays now, and how much passes in all.
    pub fn between(look: &Look, traffic: &Traffic, a: TownId, b: TownId, medium: Medium, case: &Case) -> Loads {
        let mut goods = Vec::new();
        let mut lines = Vec::new();
        let now = case.now[0];
        let went = traffic.between(a, b);
        // Everybody who buys there, from the town and from the land round it.
        let heads = |t: TownId| look.board.towns.get(t).map_or(1.0, |t| (t.people + t.country).max(1) as f64);
        let burnt = if matches!(medium, Medium::Pipe | Medium::Wire) { Default::default() } else { [fires(look, a), fires(look, b)] };
        for (id, g) in look.facts.goods.iter() {
            if g.weight_t < 0.0 || !roads::takes(medium, g.travels) { continue; }
            let ware = look.facts.ware(Ware::Good(id));
            let (Some(la), Some(lb)) = (prices::line(look, a, ware), prices::line(look, b, ware)) else { continue };
            let by_line = matches!(g.travels, Travels::Pipe | Travels::Wire | Travels::Signal);
            // A megawatt hour weighs nothing and is counted as a tonne on its wire.
            let weighs = if g.weight_t > 0.0 { g.weight_t } else { 1.0 };
            let goes = went.binary_search_by_key(&id, |w| w.good).map_or(0.0, |i| went[i].tonnes.0 as f64);
            // What nobody has bought yet may be on sale all the same: a power station that stands
            // idle for want of a wire.
            let (pa, pb) = if by_line { (la.price.or(la.next), lb.price.or(lb.next)) } else { (usual(la), usual(lb)) };
            // What is bought there to be used, in a usual month of the last year: a stall is empty in one month and full in another, and twelve Januaries are no year.
            let bought = |l: &board::WareLine| if by_line { l.used } else { l.use_usual }.to_f64();
            // Where nobody has it: of a thing that comes by a line alone, half of what is used here, head for head, at half as much again, is what one may hope for, or
            // what they offer for it in vain. Of anything that a cart could bring nobody knows what they would take, but that a fuel would do the work of others.
            let none_there = |here: &board::WareLine, there: &board::WareLine, x: Price, heads: f64| if by_line { (offered(there, x.to_f64()), here.used.to_f64() * heads * 0.5) } else { (0.0, ByMonth::NONE) };
            let (cheap, dear, uses, to_b) = match (pa, pb) {
                (Some(x), Some(y)) if x <= y => (x.to_f64(), y.to_f64(), bought(lb), true),
                (Some(x), Some(y)) => (y.to_f64(), x.to_f64(), bought(la), false),
                (Some(x), None) => { let (dear, uses) = none_there(la, lb, x, heads(b) / heads(a)); (x.to_f64(), dear, uses, true) }
                (None, Some(y)) => { let (dear, uses) = none_there(lb, la, y, heads(a) / heads(b)); (y.to_f64(), dear, uses, false) }
                (None, None) => continue,
            };
            // Whoever stands at the stall and gets none is no guess, where it could not come before, as far as he would give so much for it.
            // A gap wider than the fare is one that merchants are about to close.
            let gap = (dear - cheap) / weighs;
            let gap = if by_line { gap } else { gap.min(now) };
            if by_line {
                let (here, there) = if to_b { (la, lb) } else { (lb, la) };
                // A line has to be better than making it there. Some few paid 2,200 pounds for a thousand cubic metres of gas in a town where a works of its own would have made it for fifteen: they would not have gone on doing so for as long as a pipe lies.
                let end = if to_b { b } else { a };
                let made = if end.index() < look.board.costs.rows() { let c = &look.board.costs[(end, id)]; c.earnest.into_iter().chain(c.cost).map(Price::to_f64).min_by(f64::total_cmp) } else { None };
                let most = made.unwrap_or(f64::INFINITY);
                // What stands idle for want of a line is offered and not sold.
                let from = Market::new(look, cheap, here.used.to_f64(), here.sold.max(here.offered).max(here.used).to_f64(), Vec::new());
                let to = if (if to_b { pb } else { pa }).is_some() {
                    let price = dear.min(most).max(cheap);
                    Market::new(look, price, there.used.to_f64() * maths::pow(dear / price, look.given(&cost::given::BENDS)), there.sold.to_f64(), cost::more::without(look, there, id).into_iter().collect())
                } else {
                    // Where nobody has any they would come to use half of what is used here, head for head, if it cost half as much again; and those who ask for it already count for no more than as many again.
                    let as_here = here.used.to_f64() * if to_b { heads(b) / heads(a) } else { heads(a) / heads(b) } * 0.5;
                    let would = cost::more::Curve(vec![(cheap * 3.0, as_here * 0.5), (cheap * 1.5, as_here), (cheap, as_here * 1.5)]);
                    Market::new(look, 0.0, ByMonth::NONE, ByMonth::NONE, std::iter::once(would).chain(cost::more::asked(there, there.needed_for_years().min(as_here))).collect())
                };
                let line = ByLine { from, to, weighs, most };
                let gap = (line.to.best().min(most) - cheap) / weighs;
                if gap <= 0.0 || line.goes(0.0) <= 0.0 { continue; }
                lines.push((goods.len(), line));
                goods.push(Load { good: id, goes, cheap: cheap / weighs, gap, dear: dear.max(cheap) / weighs, uses: (uses * weighs).a_year().0, holds: 0.0, to_b });
                continue;
            }
            let holds = is_burnt(look, id, g).filter(|_| !by_line && cheap > 0.0).unwrap_or(0.0);
            if goes <= 0.0 && (gap <= 0.0 || !uses.is_some()) && holds <= 0.0 { continue; }
            goods.push(Load { good: id, goes, cheap: cheap / weighs, gap: gap.max(0.0), dear: dear.max(cheap) / weighs, uses: (uses * weighs).a_year().0, holds, to_b });
        }
        let known: f64 = goods.iter().map(|l| l.goes).sum();
        Loads { goods, by_line: lines, burnt, passing: [(case.tonnes - known).max(0.0), case.worth_t], by_cart: now, now, share: look.given(&given::WOULD_COME), bends: look.given(&given::TRADE_BENDS), most: f64::INFINITY }
    }

    /// The same on a way that lets no more tonnes pass in a year than so many.
    pub fn no_more_than(&self, most: f64) -> Loads { Loads { most, ..self.clone() } }

    /// Of what goes now nobody knows more than how much it is and what a tonne of it is worth.
    pub fn only(look: &Look, case: &Case) -> Loads { Loads { goods: Vec::new(), by_line: Vec::new(), burnt: Default::default(), passing: [case.tonnes, case.worth_t], by_cart: case.now[0], now: case.now[0], share: 0.0, bends: look.given(&given::TRADE_BENDS), most: f64::INFINITY } }

    /// Tonnes a year that go for so much.
    pub fn at(&self, pays: f64) -> f64 {
        if pays >= self.now { return 0.0; }
        let ([passes, worth], now) = (self.passing, self.by_cart);
        let passes = if pays < now { passes * maths::pow((worth + now) / (worth + pays).max(1e-9), self.bends) } else { 0.0 };
        (passes + (0..self.goods.len()).map(|n| self.of(n, pays)).sum::<f64>()).min(self.most)
    }

    /// The same of one good.
    fn of(&self, n: usize, pays: f64) -> f64 {
        if let Some((_, line)) = self.by_line.iter().find(|x| x.0 == n) { return line.goes(pays); }
        if pays >= self.by_cart { return 0.0; }
        let l = &self.goods[n];
        // What goes already will cost at the dear end what it costs at the other and the new fare, and more of it is bought: but no more than is used there in all, and
        // that grows as people buy for the same coin what has become cheaper.
        let cheaper = if l.gap > pays { l.dear / (l.dear - l.gap + pays).max(1e-9) } else { 1.0 };
        let grown = (l.goes * maths::pow(cheaper, self.bends)).min(l.uses.max(l.goes) * cheaper);
        // And what does not go yet begins to where the gap is wider than the fare.
        let part = |gap: f64, dear: f64| (2.0 * (gap - pays) / dear.max(1e-9)).clamp(0.0, 1.0) * self.share;
        let begins = if l.gap > pays { l.uses * part(l.gap, l.dear) } else { 0.0 };
        // A fuel takes the place of whatever else is burnt there, as far as as much heat costs less. Of all that could come one does: that which gives most for its
        // price and its way.
        let each = |x: &Load| (x.cheap + pays) / x.holds;
        let first = l.holds > 0.0 && self.goods.iter().filter(|x| x.holds > 0.0 && x.to_b == l.to_b && x.good != l.good).all(|x| (each(l), l.good) < (each(x), x.good));
        let burnt = if first { self.burnt[usize::from(l.to_b)].iter().filter(|f| f.0 != l.good).map(|(_, mj, costs)| mj / l.holds * part(costs * l.holds - l.cheap, costs * l.holds)).sum() } else { 0.0 };
        grown.max(l.goes + begins) + burnt
    }

    /// The most that anybody would pay for a tonne to go: the widest gap there is.
    pub fn most(&self) -> f64 { self.goods.iter().map(|l| l.gap).fold(0.0, f64::max) }

    /// What a pipe or a wire between two towns would have to carry. Nothing goes there now
    /// by any other means, so whoever wants it pays up to the gap between the prices.
    pub fn for_line(look: &Look, traffic: &Traffic, a: TownId, b: TownId, medium: Medium, case: &Case) -> (Case, Loads) {
        let mut own = Case { tonnes: 0.0, people: 0.0, hours: 0.0, ..*case };
        let mut waits = Loads::between(look, traffic, a, b, medium, &own);
        own.now = [waits.most(), 0.0];
        if medium == Medium::Pipe {
            let [tonnes, coin] = sum_of(look, traffic.between(a, b), medium);
            own.tonnes = tonnes;
            own.worth_t = if tonnes > 0.0 { coin / tonnes } else { case.worth_t };
            own.now[0] = own.now[0].max(case.now[0]);
        }
        waits.now = own.now[0];
        (own, waits)
    }
}

/// One good between two towns, for whoever asks how a promoter reckoned: tonnes a year that go now and that are used where it is dear,
/// pounds a tonne between the two prices and at the dear end, and the tonnes that a promoter supposes would go at each of two fares.
#[derive(Clone, Copy, Debug)]
pub struct WouldGo { pub good: GoodId, pub goes: f64, pub used: f64, pub gap: f64, pub dear: f64, pub then: [f64; 2] }

impl Loads {
    /// Good by good, the most tonnes first.
    pub fn told(&self, pays: [f64; 2]) -> Vec<WouldGo> {
        let mut all: Vec<WouldGo> = self.goods.iter().enumerate().map(|(n, l)| WouldGo { good: l.good, goes: l.goes, used: l.uses, gap: l.gap, dear: l.dear, then: pays.map(|p| if p >= self.now { 0.0 } else { self.of(n, p) }) }).collect();
        all.sort_by(|x, y| y.then[1].total_cmp(&x.then[1]).then(x.good.cmp(&y.good)));
        all
    }
}

/// From one end to the other by a new way, with everything that is counted in what the journey costs
/// now: loads are taken on at one end and off at the other, and travellers wait for their coach. A way
/// that ends at a station needs a cart from there into the town besides, over so many kilometres
/// (`carts`), and there the load is taken off one and put on the other. Where the rails run into
/// the yard of a works nothing is carted, and it goes from the wagon to where it is wanted.
pub fn with_ends(look: &Look, town: TownId, rate: &Rate, medium: Medium, km: f64, climb_m: f64, hour: f64, carts: [Option<f64>; 2]) -> Goes {
    let mut goes = Goes { pays: roads::over(rate, km, climb_m, hour), hours: rate.hours_km * km };
    if matches!(medium, Medium::Pipe | Medium::Wire) { return goes; }
    goes.pays[0] += 2.0 * rate.tonne_load;
    goes.pays[1] += 2.0 * rate.hours_load * hour;
    goes.hours += 2.0 * rate.hours_load;
    if medium == Medium::Road { return goes; }
    if let Some(cart) = roads::cart_kind(look).and_then(|k| roads::rate(look, town, k)) {
        for last_km in carts.into_iter().flatten() {
            goes.pays[0] += cart.tonne_km * last_km + 2.0 * cart.tonne_load;
            goes.pays[1] += cart.person(hour) * last_km;
            goes.hours += cart.hours_km * last_km;
        }
    }
    goes
}
