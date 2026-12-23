//! Changing the world by hand: which edit is open on which card, what has been picked for
//! it so far, and what is being laid on the map.
//!
//! Nothing here changes anything. It ends in an [`EditWhat`], and the game does the rest.

use crate::later::Later;
use base::*;
use board::{EditWhat, Thing};
use facts::{BuildKind, Catalogue, TurnsBy, Ware};
use land::{Shape, Use};
use record::Sight;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;
use ways::{LineAsk, LinePlan, LinePrices};

/// An edit that is open on a card.
#[derive(Clone, Debug)]
pub(crate) struct Tool {
    pub thing: Thing,
    /// Which of the edits that stand on such a card: "coin", "goods", "teach".
    pub what: String,
    pub good: Option<GoodId>,
    pub idea: Option<IdeaId>,
    pub recipe: Option<RecipeId>,
    pub build: Option<BuildId>,
    pub kind: Option<WayKindId>,
    pub ore: Option<OreId>,
    pub ground: Option<Use>,
    pub town: Option<TownId>,
    pub whom: u8,
    pub size: f32,
    pub amount: Amounted,
    /// What was typed to find a good, an idea or a recipe.
    pub find: String,
    pub text: String,
}

/// From the short list, or typed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Amounted { Nothing, Times(f64), Just(f64) }

/// The short list (design page 18): a tenth more, double, half, none.
pub(crate) const SHORT_LIST: [(&str, f64); 5] = [("amount.tenth_more", 1.1), ("amount.double", 2.0), ("amount.tenth_less", 0.9), ("amount.half", 0.5), ("amount.none", 0.0)];

impl Tool {
    pub fn new(thing: Thing, what: String) -> Tool {
        Tool {
            thing,
            what,
            good: None,
            idea: None,
            recipe: None,
            build: None,
            kind: None,
            ore: None,
            ground: None,
            town: None,
            whom: 2,
            size: 1.0,
            amount: Amounted::Nothing,
            find: String::new(),
            text: String::new(),
        }
    }
    /// "x1.1" from the list, "=1200" or "1200" typed.
    pub fn pick_amount(&mut self, written: &str) {
        let number = |s: &str| s.trim().replace([',', ' '], "").parse::<f64>().ok().filter(|n| n.is_finite());
        self.amount = match written.strip_prefix('x') {
            Some(times) => number(times).map_or(Amounted::Nothing, Amounted::Times),
            None => {
                self.text = written.to_string();
                number(written).map_or(Amounted::Nothing, Amounted::Just)
            }
        };
        if matches!(self.amount, Amounted::Times(_)) { self.text.clear(); }
    }
}

impl Amounted {
    /// What it comes to, beside what there is now.
    pub fn of(self, now: f64) -> Option<f64> {
        match self {
            Amounted::Nothing => None,
            Amounted::Times(t) => Some(now * t),
            Amounted::Just(n) => Some(n),
        }
    }
}

/// What the next click on the map puts down.
#[derive(Clone, Debug)]
pub(crate) enum Placing {
    Town { people: u32 },
    Works { recipe: RecipeId, size: f32 },
    Public { build: BuildId, size: f32 },
    /// Two ends, one after the other.
    Way { kind: WayKindId, from: Option<Spot> },
    /// Painted over the ground: ores, woods, soil and its height, and nothing else.
    Brush { stroke: Stroke, wide_m: f64, points: Vec<Spot> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stroke { Ore { ore: OreId, grade: f32, thick_m: f32, top_m: f32 }, TakeOre, Cover(Use), Soil(f32), Shape(Shape) }

/// The widths a brush can have, in metres.
pub(crate) const BRUSHES: [f64; 4] = [300.0, 1000.0, 3000.0, 8000.0];

impl Stroke {
    /// What a painted outline becomes. Taking ore away names each bed under it.
    pub fn edits(self, edge: Ring, sight: &Sight) -> Vec<EditWhat> {
        match self {
            Stroke::Ore { ore, grade, thick_m, top_m } => {
                let origin = sight.facts.ores.get(ore).and_then(|o| o.formed.first()).map(|f| f.origin);
                origin.map(|origin| EditWhat::LayOre { ore, origin, edge, top_m, thick_m, grade }).into_iter().collect()
            }
            Stroke::TakeOre => sight.land.beds.iter().filter(|(_, b)| b.edge.overlaps(&edge)).map(|(bed, _)| EditWhat::TakeOre { bed }).collect(),
            Stroke::Cover(what) => vec![EditWhat::Cover { edge, what }],
            Stroke::Soil(times) => vec![EditWhat::Soil { edge, times }],
            Stroke::Shape(to) => vec![EditWhat::Shape { edge, to }],
        }
    }
}

/// The outline of a stroke: a strip along it with round ends, or a round patch where the
/// brush was only set down.
pub(crate) fn painted(points: &[Spot], wide_m: f64) -> Option<Ring> {
    let first = *points.first()?;
    let r = wide_m / 2.0;
    // Points closer than half the brush only make the outline cross itself.
    let mut line = vec![first];
    for p in points {
        if line.last().is_some_and(|l| l.far(*p) >= r) { line.push(*p); }
    }
    let round = |middle: Spot, from: f64, turn: f64, steps: i32| -> Vec<Spot> {
        (0..=steps).map(|i| middle.step(from + turn * f64::from(i) / f64::from(steps), r)).collect()
    };
    if line.len() < 2 {
        let mut ring = round(first, 0.0, maths::TAU, 20);
        ring.pop();
        return Some(Ring(ring));
    }
    let angle = |a: Spot, b: Spot| maths::atan2(f64::from(b.y) - f64::from(a.y), f64::from(b.x) - f64::from(a.x));
    let n = line.len();
    let (start, end) = (angle(line[0], line[1]), angle(line[n - 2], line[n - 1]));
    let quarter = maths::PI / 2.0;
    let mut ring = Vec::new();
    // Along the right side, round the far end, back along the left side, round the near end.
    ring.extend(round(line[0], start + quarter, 2.0 * quarter, 8));
    for i in 1..n - 1 { ring.push(line[i].step(angle(line[i - 1], line[i + 1]) - quarter, r)); }
    ring.extend(round(line[n - 1], end - quarter, 2.0 * quarter, 8));
    for i in (1..n - 1).rev() { ring.push(line[i].step(angle(line[i - 1], line[i + 1]) + quarter, r)); }
    Some(Ring(ring))
}

// ---------------------------------------------------------------- a way, seen before it is built

/// The line that a way would take, looked for on a thread of its own.
pub(crate) struct Preview {
    pub kind: WayKindId,
    pub ends: [Spot; 2],
    pub coming: Option<Later<Option<(LinePlan, f64)>>>,
    /// The plan and about what it costs. None once it is known that there is none.
    pub plan: Option<Option<(LinePlan, f64)>>,
}

impl Preview {
    pub fn start(sight: &Arc<Sight>, kind: WayKindId, ends: [Spot; 2]) -> Preview {
        let sight = sight.clone();
        let coming = Later::start(move || {
            let prices = Prices::of(&sight, ends[0])?;
            // Every build the region knows.
            let known = sight.facts.builds.iter().filter(|(_, b)| b.knows.iter().all(|i| prices.knows(*i))).map(|(id, _)| id).collect();
            // Asked as `building` asks when the edit is carried out, or another line would be
            // built than the one that was shown: the cheapest to build, whatever it costs.
            let ask = LineAsk { kind, from: ends[0], to: ends[1], use_km: 0.0, use_m_up: 0.0, reuse: false, most: f64::INFINITY, known };
            let plan = sight.ways.find_line(&sight.land, &sight.facts, &ask, &prices)?;
            let cost = prices.bill(&plan);
            Some((plan, cost))
        });
        Preview { kind, ends, coming: Some(coming), plan: None }
    }
}

/// What a year's waiting is worth to most who build: a material that lasts is worth more by
/// that much. The builder goes by the patience of whoever pays.
const WAITING: f64 = 0.1;

/// What digging and building cost about, by the board of the nearest town: goods at their
/// price there or their cost, hours at the wage of whoever does them, lifting by whatever
/// lifts most cheaply. The builder's own bill is made when the edit is carried out, with its
/// interest and its ground. This one is for choosing a line and for seeing whether it is a
/// matter of hundreds or of millions.
struct Prices<'a> {
    sight: &'a Sight,
    town: TownId,
    /// The lowest wage paid here, by the hour, and a kilowatt hour of whatever lifts.
    wage: f64,
    kwh: f64,
    /// One of each build. The line finder asks for the same few many thousand times.
    reckoned: RefCell<BTreeMap<BuildId, f64>>,
}

impl<'a> Prices<'a> {
    fn of(sight: &'a Sight, near: Spot) -> Option<Prices<'a>> {
        let town = crate::naming::nearest_town(sight, near)?;
        // A wheel needs a stream, and a mill a hill: neither comes along with a line.
        let kwh = power(sight, town, &[TurnsBy::Beast, TurnsBy::Steam, TurnsBy::Engine]);
        Some(Prices { sight, town, wage: least_wage(sight, town), kwh, reckoned: RefCell::default() })
    }
    fn knows(&self, idea: IdeaId) -> bool { self.sight.board.towns_alive().any(|(t, _)| self.sight.board.knows(t, idea)) }

    /// One of a build, each part of it made of what is cheapest to own: by what it costs for
    /// each year that it lasts.
    fn one(&self, id: BuildId) -> f64 {
        if let Some(known) = self.reckoned.borrow().get(&id) { return *known; }
        let it = self.reckon(id);
        self.reckoned.borrow_mut().insert(id, it);
        it
    }
    fn reckon(&self, id: BuildId) -> f64 {
        let Some(b) = self.sight.facts.builds.get(id) else { return 0.0 };
        let work = |hours: &[facts::Hours]| hours.iter().map(|h| h.hours * hour(self.sight, self.town, h.trade).unwrap_or(self.wage)).sum::<f64>();
        let mut sum = work(&b.hours);
        for part in &b.parts {
            let ways = part.ways.iter().map(|w| {
                let goods: Vec<Option<f64>> = w.goods.iter().map(|(g, n)| price(self.sight, self.town, *g).map(|p| p * n)).collect();
                let out_of_reach = goods.iter().any(Option::is_none) || !w.knows.iter().all(|i| self.knows(*i));
                let coin = goods.into_iter().flatten().sum::<f64>() + work(&w.hours) + w.power_kwh.max(0.0) * self.kwh;
                (out_of_reach, coin / maths::annuity(WAITING, w.years.max(0.5)), coin)
            });
            // What nobody sells or knows how to make comes last, whatever it seems to cost.
            sum += ways.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))).map_or(0.0, |w| w.2);
        }
        sum
    }

    fn bill(&self, plan: &LinePlan) -> f64 {
        let all = &self.sight.facts;
        let mut sum = self.metre(plan.kind) * plan.length_m;
        for (rock, m3) in &plan.work.cut_m3 { sum += self.dig(*rock) * m3; }
        sum += self.fill() * plan.work.fill_m3;
        if let Some(k) = all.way_kinds.get(plan.kind) {
            for p in &plan.pieces {
                use ways::PieceWhat::*;
                let (metres, up) = (f64::from(p.to_m - p.from_m).max(1.0), f64::from(p.high_m.max(0.0)));
                let build = match p.what {
                    Bridge => k.bridge.or(k.viaduct),
                    Viaduct => k.viaduct.or(k.bridge),
                    Tunnel => k.tunnel,
                    Lock => k.lock,
                    Ferry => k.ferry,
                    Level | Cutting | Bank | Ford => None,
                };
                let Some(build) = build else { continue };
                // A lock and a ferry are counted by the one and not by the metre.
                sum += self.crossing(build, up) * if matches!(p.what, Lock | Ferry) { 1.0 } else { metres };
            }
        }
        let strip_m2 = plan.length_m * all.way_kinds.get(plan.kind).map_or(5.0, |k| k.wide_m);
        let middle = plan.line.0.get(plan.line.0.len() / 2).copied().unwrap_or_default();
        sum + strip_m2 * self.ground(middle).unwrap_or(0.0)
    }
}

impl LinePrices for Prices<'_> {
    fn dig(&self, rock: RockId) -> f64 { self.sight.facts.rocks.get(rock).map_or(1.0, |r| r.dig_hours_m3.max(0.2)) * self.wage }
    fn fill(&self) -> f64 { 0.5 * self.wage }
    fn metre(&self, kind: WayKindId) -> f64 {
        self.sight.facts.way_kinds.get(kind).map_or(0.0, |k| k.metre.iter().map(|(b, n)| n * self.one(*b)).sum())
    }
    fn crossing(&self, build: BuildId, high_m: f64) -> f64 {
        let kinds = self.sight.facts.way_kinds.rows();
        if kinds.iter().any(|k| k.ferry == Some(build)) { return self.one(build); }
        // How high the build in the facts stands, or how far that lock lifts.
        let usual = self.sight.facts.builds.get(build).map_or(0.0, |b| b.high_m.max(0.0));
        if kinds.iter().any(|k| k.lock == Some(build)) { return self.one(build) * if usual > 0.0 { (high_m / usual).max(0.4) } else { 1.0 }; }
        // The foot of a pier carries all that stands on it: a crossing of twice the height
        // takes more than twice as much.
        let grows = |high: f64| 1.0 + high / 10.0 + (high / 25.0) * (high / 25.0);
        self.one(build) * grows(high_m) / grows(usual)
    }
    fn ground(&self, at: Spot) -> Option<f64> {
        let tract = self.sight.land.tract_at(at)?;
        // A field sells for about as many years' rent as people ask a tenth for waiting.
        let rent = self.sight.board.tracts.get(tract).map_or(0.0, |t| f64::from(t.rent.max(0.0)));
        Some(rent * 10.0 / 10_000.0)
    }
}

/// What can turn the wheels of a works that has no stream.
pub(crate) const IN_A_WORKS: [TurnsBy; 5] = [TurnsBy::Beast, TurnsBy::Wind, TurnsBy::Steam, TurnsBy::Engine, TurnsBy::Wire];

/// What a kilowatt hour of turning or lifting costs in a town: by bare hands, or by a beast or
/// an engine of these kinds that is to be had there, with its wear and its waiting, whoever
/// minds it, and what it eats, burns or draws from a wire.
pub(crate) fn power(sight: &Sight, town: TownId, by: &[TurnsBy]) -> f64 {
    let all = &sight.facts;
    let wage = least_wage(sight, town);
    let of = |g: GoodId| price(sight, town, g).filter(|p| *p > 0.0);
    let heat = |g: GoodId| Some(of(g)? / all.goods.get(g)?.burns.filter(|b| b.mj > 0.0)?.mj);
    let engine = |id: GoodId, t: &facts::Turns| -> Option<f64> {
        if t.kw <= 0.0 || t.life_hours <= 0.0 || t.year_hours <= 0.0 { return None; }
        let a_year = t.year_hours * t.kw;
        let owning = of(id)? * (1.0 / maths::annuity(WAITING, t.life_hours / t.year_hours) + t.upkeep_share.max(0.0) * t.year_hours / t.life_hours);
        let fed = if t.by == TurnsBy::Wire {
            // Sold by the megawatt hour.
            of(all.good("electricity")?)? / 1000.0 / Some(t.uses).filter(|u| *u > 0.0)?
        } else if t.uses > 0.0 {
            let cheapest = |list: &mut dyn Iterator<Item = GoodId>| list.filter_map(heat).fold(f64::INFINITY, f64::min);
            let mj = if t.feed.is_empty() { cheapest(&mut all.goods.ids()) } else { cheapest(&mut t.feed.iter().copied()) };
            Some(mj * 3.6 / t.uses).filter(|x| x.is_finite())?
        } else {
            let eaten: Option<f64> = all.goods.get(id)?.uses.iter().map(|(g, n)| Some(of(*g)? * n)).sum();
            eaten? / a_year
        };
        Some(owning / a_year + fed + t.minding.max(0.0) * wage / t.kw)
    };
    let sold = all.goods.iter().filter_map(|(id, g)| {
        let t = g.turns.as_ref().filter(|t| by.contains(&t.by))?;
        engine(id, t)
    });
    sold.fold(wage / facts::HAND_KW.value.max(1e-3), f64::min)
}

/// The lowest wage by the hour that is paid in a town, or anywhere in the region where nobody
/// has been paid there yet.
fn least_wage(sight: &Sight, town: TownId) -> f64 {
    let least = |town: TownId| sight.facts.trades.ids().filter_map(|t| hour(sight, town, t)).fold(f64::INFINITY, f64::min);
    let here = least(town);
    if here.is_finite() { return here; }
    let anywhere = sight.board.towns_alive().map(|(t, _)| least(t)).fold(f64::INFINITY, f64::min);
    if anywhere.is_finite() { anywhere } else { 0.0 }
}

/// What a good costs in a town: its price, or the lowest at which it is on sale if nobody
/// has bought any yet, or else what it would cost to make there.
pub(crate) fn price(sight: &Sight, town: TownId, good: GoodId) -> Option<f64> {
    let b = &sight.board;
    if town.index() >= b.wares.rows() { return None; }
    let ware = *sight.facts.find.good_ware.get(good)?;
    let on_sale = b.price(town, ware).or(b.wares[(town, ware)].next);
    on_sale.map(Price::to_f64).or_else(|| (town.index() < b.costs.rows()).then(|| b.costs[(town, good)].cost.map(Price::to_f64)).flatten())
}

/// An hour of a trade in a town.
pub(crate) fn hour(sight: &Sight, town: TownId, trade: TradeId) -> Option<f64> {
    if town.index() >= sight.board.wares.rows() { return None; }
    sight.board.price(town, *sight.facts.find.trade_ware.get(trade)?).map(Price::to_f64).filter(|p| *p > 0.0)
}

// ---------------------------------------------------------------- what can be picked

/// The kinds of way that somebody can build: roads, canals, railways, not rivers.
pub(crate) fn buildable(all: &Catalogue) -> impl Iterator<Item = WayKindId> + '_ { all.way_kinds.iter().filter(|(_, k)| !k.metre.is_empty() && !k.carriers.is_empty()).map(|(id, _)| id) }

pub(crate) fn public_builds(all: &Catalogue) -> impl Iterator<Item = BuildId> + '_ { all.builds.iter().filter(|(_, b)| b.kind == BuildKind::Public).map(|(id, _)| id) }

/// Goods that a town can be given or that it can be forbidden to trade: whatever travels.
pub(crate) fn tradable(all: &Catalogue) -> impl Iterator<Item = GoodId> + '_ {
    all.wares.rows().iter().filter_map(|w| match w { Ware::Good(g) => Some(*g), _ => None }).filter(|g| !matches!(all.goods[*g].travels, facts::Travels::Never | facts::Travels::Signal))
}
