//! Changing the world by hand: which edit is open on which card, what has been picked for
//! it so far, and what is being laid on the map.
//!
//! Nothing here changes anything. It ends in an [`EditWhat`], and the game does the rest.

use crate::later::Later;
use base::*;
use board::{EditWhat, Thing};
use facts::{BuildKind, Catalogue, TurnsBy, Ware};
use game::{Game, HistoryId, Player, Sketch};
use land::{Shape, Use};
use record::Sight;
use std::sync::Arc;

/// An edit that is open on a card.
#[derive(Clone, Debug)]
pub(crate) struct Tool {
    pub thing: Thing,
    /// Which of the edits that stand on such a card: "coin", "goods", "teach".
    pub what: String,
    /// Where on the screen its form stands, if it was opened there and not on the card.
    pub at: Option<[f32; 2]>,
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
            at: None,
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
    /// From the first spot to wherever the pointer is, by those that lie between.
    Way { kind: WayKindId, points: Vec<Spot> },
    /// Painted over the ground: ores, woods, soil and its height, and nothing else.
    Brush { stroke: Stroke, wide_m: f64, points: Vec<Spot> },
    /// A line round a piece of country, that changes nothing: it is to be a place with its sums.
    Area { points: Vec<Spot> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stroke { Ore { ore: OreId, grade: f32, thick_m: f32, top_m: f32 }, TakeOre, Cover(Use), Soil(f32), Shape(Shape) }

/// The widths a brush can have, in metres.
pub(crate) const BRUSHES: [f64; 4] = [300.0, 1000.0, 3000.0, 8000.0];

impl Stroke {
    /// What a painted outline becomes. Taking ore away names each bed under it that has any left, and nothing that lies in a heap.
    pub fn edits(self, edge: Ring, sight: &Sight) -> Vec<EditWhat> {
        match self {
            Stroke::Ore { ore, grade, thick_m, top_m } => {
                let origin = sight.facts.ores.get(ore).and_then(|o| o.formed.first()).map(|f| f.origin);
                origin.map(|origin| EditWhat::LayOre { ore, origin, edge, top_m, thick_m, grade }).into_iter().collect()
            }
            Stroke::TakeOre => sight.land.beds.iter().filter(|(_, b)| b.heap.is_none() && b.left.iter().any(|t| t.is_some()) && b.edge.overlaps(&edge)).map(|(bed, _)| EditWhat::TakeOre { bed }).collect(),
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

/// The way that lies between the spots drawn so far, looked for on a thread of its own: the same
/// line that is laid when the edit is carried out, with its bill and what it would be good for.
pub(crate) struct Preview {
    pub kind: WayKindId,
    /// What was asked for last. While the pointer goes on, what is shown lags a little behind.
    pub points: Vec<Spot>,
    pub coming: Option<Later<Option<Arc<Sketch>>>>,
    /// None until something is known; then what lies there, or that nothing can.
    pub plan: Option<Option<Arc<Sketch>>>,
    /// Both ends are fixed, and it waits to be built.
    pub done: bool,
}

impl Preview {
    /// `shown` is the history of which the region is on show.
    pub fn start(game: Arc<Game>, shown: HistoryId, sight: &Arc<Sight>, kind: WayKindId, points: Vec<Spot>, done: bool) -> Preview {
        let mut it = Preview { kind, points: Vec::new(), coming: None, plan: None, done };
        it.ask(game, shown, sight, points);
        it
    }

    /// Asks for another line. What was found last stands until this one has come.
    pub fn ask(&mut self, game: Arc<Game>, shown: HistoryId, sight: &Arc<Sight>, points: Vec<Spot>) {
        self.points = points.clone();
        let (sight, kind) = (sight.clone(), self.kind);
        self.coming = Some(Later::start(move || Player::sketch(&game, shown, &sight, kind, &points).map(Arc::new)));
    }

    pub fn sketch(&self) -> Option<&Arc<Sketch>> { self.plan.as_ref()?.as_ref() }

    /// Spots along the line that is shown, for whoever lays it. The edit is worked out on the day it
    /// takes effect, by the prices of that day, and between two crossings that cost nearly the same
    /// it could choose the other. So it is told where the line goes: every few kilometres, wherever it
    /// lies on the ground, since a line is held to the height of the ground where it has to go by.
    pub fn goes_by(&self) -> Vec<Spot> {
        const EVERY_M: f64 = 2500.0;
        // While the last line is still being looked for, the one that is shown is another.
        let Some(s) = self.sketch().filter(|_| self.coming.is_none()) else {
            return self.points.get(1..self.points.len().saturating_sub(1)).unwrap_or_default().to_vec();
        };
        let long = s.line.length_m;
        let on_the_ground = |at: f64| s.line.pieces.iter().any(|p| p.what == ways::PieceWhat::Level && f64::from(p.from_m) + 50.0 <= at && at <= f64::from(p.to_m) - 50.0);
        let (mut out, mut at, mut last) = (Vec::new(), EVERY_M / 2.0, 0.0);
        while at < long - EVERY_M / 2.0 {
            if at - last >= EVERY_M / 2.0 && on_the_ground(at) {
                out.extend(s.line.line.at(at).map(|x| x.0));
                last = at;
                at += EVERY_M;
            } else {
                at += 100.0;
            }
        }
        out
    }
}

/// What a year's waiting is worth to most who build: a material that lasts is worth more by
/// that much. The builder goes by the patience of whoever pays.
const WAITING: f64 = 0.1;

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
    let on_sale = b.wares[(town, ware)].went_for().or(b.wares[(town, ware)].next);
    on_sale.map(Price::to_f64).or_else(|| (town.index() < b.costs.rows()).then(|| b.costs[(town, good)].shown.cost.map(Price::to_f64)).flatten())
}

/// An hour of a trade in a town.
pub(crate) fn hour(sight: &Sight, town: TownId, trade: TradeId) -> Option<f64> {
    if town.index() >= sight.board.wares.rows() { return None; }
    sight.board.went_for(town, *sight.facts.find.trade_ware.get(trade)?).map(Price::to_f64).filter(|p| *p > 0.0)
}

// ---------------------------------------------------------------- what can be picked

/// The kinds of way that somebody can build: roads, canals, railways, not rivers.
pub(crate) fn buildable(all: &Catalogue) -> impl Iterator<Item = WayKindId> + '_ { all.way_kinds.iter().filter(|(_, k)| !k.metre.is_empty() && !k.carriers.is_empty()).map(|(id, _)| id) }

pub(crate) fn public_builds(all: &Catalogue) -> impl Iterator<Item = BuildId> + '_ { all.builds.iter().filter(|(_, b)| b.kind == BuildKind::Public).map(|(id, _)| id) }

/// Goods that a town can be given or that it can be forbidden to trade: whatever travels.
pub(crate) fn tradable(all: &Catalogue) -> impl Iterator<Item = GoodId> + '_ {
    all.wares.rows().iter().filter_map(|w| match w { Ware::Good(g) => Some(*g), _ => None }).filter(|g| !matches!(all.goods[*g].travels, facts::Travels::Never | facts::Travels::Signal))
}
