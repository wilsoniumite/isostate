//! The bill of a thing, taken apart into the order in which it is needed: earth first,
//! then the parts in the order the facts list them (walls, roof, floors, machines). `cost`
//! says what goes in and how much; here it is only laid out in time.
//!
//! Two sorts of goods stand on a bill. Bricks are laid, and without them there is no wall.
//! And the builders' own machines use themselves up a little, with their coal and their
//! oats: some millionths of a steam shovel for a cellar. That is hire. Whoever has the
//! machine is paid for it, and where nobody has one the same earth is dug with spades. So
//! what the machines take never holds up a stage. It only says how many hours are saved.

use crate::prices;
use base::*;
use board::Look;
use cost::{Bill, Hired};
use facts::{Build, BuildPart, PartWay};
use land::GroundWork;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use ways::{LinePlan, PieceWhat};

pub const WEEKS_A_MONTH: f64 = 52.0 / 12.0;

/// One part of the work, that has to be nearly done before the next can begin.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stage {
    pub name: String,
    /// Where it is: 0 for the thing itself, and each station or basin that belongs to it a place of its
    /// own. What is at one place is done one after another, and gangs at two places are not in each
    /// other's way.
    pub place: u8,
    /// All that is laid in it, done or not.
    pub goods: Vec<(GoodId, f64)>,
    /// The hours of all of it, if the builders have the machines they were reckoned with.
    pub hours: Vec<(TradeId, f64)>,
    /// How long it takes when nothing is wanting.
    pub weeks: f64,
    pub done: f64,
    /// What those machines use up: a little of themselves, and what they burn and eat.
    pub wear: Vec<(GoodId, f64)>,
    /// The hours more that all of it takes without them.
    pub by_hand: Vec<(TradeId, f64)>,
    /// Which part of the machines' work falls to hands, as last looked at.
    pub lacks: f64,
    /// By how much it has turned out larger than it was drawn. All that stands above has it in it.
    pub more: f64,
}

impl Stage {
    pub fn is_done(&self) -> bool { self.done >= 0.9999 }

    /// `laid` says which goods of the bill stay in the work.
    fn of(look: &Look, town: TownId, name: &str, bill: &Bill, weeks: f64, laid: impl Fn(GoodId) -> bool) -> Stage {
        let (mut goods, mut wear) = (Vec::new(), Vec::new());
        for (good, n) in &bill.goods {
            let hire = worn(&bill.hired, *good).min(*n);
            if laid(*good) {
                goods.push((*good, n - hire));
                wear.push((*good, hire));
            } else {
                wear.push((*good, *n));
            }
        }
        let by_hand = by_hand(look, town, &bill.hired);
        Stage { name: name.to_string(), place: 0, goods: keep(&goods), hours: keep(&bill.hours), weeks: weeks.max(1.0), done: 0.0, wear: keep(&wear), by_hand, lacks: 0.0, more: 0.0 }
    }
    fn is_empty(&self) -> bool { self.goods.is_empty() && self.hours.is_empty() }

    /// The hours of all of it as things stand: what the machines cannot do is done by hand.
    pub fn hours_now(&self) -> Cow<'_, [(TradeId, f64)]> {
        if self.lacks <= 0.0 { return Cow::Borrowed(&self.hours); }
        let mut all = self.hours.clone();
        self.by_hand.iter().for_each(|(t, h)| put(&mut all, *t, h * self.lacks));
        Cow::Owned(all)
    }
}

/// Weeks until all of it is done, if nothing is wanting: as many as the place takes that takes longest.
pub fn weeks_left(stages: &[Stage]) -> f64 {
    let places = stages.iter().map(|s| s.place).max().unwrap_or(0);
    (0..=places).map(|p| stages.iter().filter(|s| s.place == p).map(|s| s.weeks * (1.0 - s.done).max(0.0)).sum::<f64>()).fold(0.0, f64::max)
}

/// The smallest amount that can be bought or laid. What is wanted below that is not there
/// for anybody to miss.
pub const UNIT: f64 = 1.0 / ONE as f64;
/// Nor is the last ten-thousandth of what a stage takes. Nobody sends to market for four grams of
/// straw, and whoever did, with forty hands standing by, would name a price that nobody else in
/// the town could live with.
pub const CRUMB: f64 = 1.0e-4;

fn keep<I: Copy>(list: &[(I, f64)]) -> Vec<(I, f64)> {
    list.iter().filter(|x| x.1 >= UNIT).copied().collect()
}

/// Is this a stuff that walls, banks and linings are made of, or mixed with? Peat and straw
/// are too, but where nobody asked for them they are burnt under a boiler.
fn is_stuff(look: &Look, good: GoodId) -> bool {
    let burns = look.facts.goods.get(good).is_some_and(|g| g.burns.is_some());
    look.facts.good(facts::load::TIMBER) == Some(good)
        // Hard rock is blasted (design page 8).
        || look.facts.good("explosives") == Some(good)
        || (!burns && look.facts.materials.iter().any(|(_, m)| m.good == good || m.with.iter().any(|w| w.0 == good)))
}

/// Does some part of one of these builds ask for it?
fn is_named(look: &Look, builds: &[BuildId], good: GoodId) -> bool {
    builds.iter().filter_map(|b| look.facts.builds.get(*b)).flat_map(|b| &b.parts).flat_map(|p| &p.ways).any(|w| w.goods.iter().any(|g| g.0 == good))
}

/// How much of a good on a bill is no more than the wear of a hired machine.
fn worn(hired: &[Hired], good: GoodId) -> f64 { hired.iter().filter(|h| h.machine == good).map(|h| h.worn).sum() }

/// The hours more that hands need where the machines on a bill are not to be hired. Whoever
/// would have minded them works along with the rest, and what would only have driven another
/// machine is not wanted without it.
fn by_hand(look: &Look, town: TownId, hired: &[Hired]) -> Vec<(TradeId, f64)> {
    let helper = |g: GoodId| look.facts.helpers.iter().find(|h| h.good == g && prices::knows(look, town, &h.knows));
    // How long a machine runs on the job can be read from what is worn of it. Where people have
    // only just heard of it that is longer, and it is minded for as long as it runs.
    let runs = |x: &Hired, h: &facts::Helper| x.worn * h.life_hours / (1.0 + h.upkeep_share).max(0.01);
    let kwh: f64 = hired.iter().filter_map(|x| helper(x.machine).map(|h| runs(x, h) * h.power_kwh)).sum();
    let mut driven = kwh / look.given(&facts::HAND_KW).max(1e-3);
    let mut out = Vec::new();
    for x in hired {
        let (trade, hours) = x.instead;
        let more = match helper(x.machine) {
            Some(h) => (hours - runs(x, h) * h.minding.iter().map(|m| m.hours).sum::<f64>()).max(0.0),
            None => {
                let spared = driven.min(hours);
                driven -= spared;
                hours - spared
            }
        };
        if more > 0.0 { put(&mut out, trade, more); }
    }
    out
}

/// A thing's stages, and the bill they come from.
#[derive(Clone, Debug, Default)]
pub struct Drawn {
    pub stages: Vec<Stage>,
    pub coin: f64,
    pub upkeep: f64,
    pub made_of: Vec<(String, Option<MaterialId>)>,
    /// What some of it would rather have been of ([`Bill::rather`]).
    pub rather: Vec<(GoodId, f64, f64)>,
}

impl Drawn {
    pub fn add(&mut self, other: Drawn) {
        self.stages.extend(other.stages);
        self.coin += other.coin;
        self.upkeep += other.upkeep;
        self.made_of.extend(other.made_of);
        self.rather.extend(other.rather);
    }
}

/// Years that the parts of a thing last on the whole, as it was drawn up. Nobody reckons
/// further than `most`, however long a wall stands.
pub fn life(look: &Look, build: BuildId, made_of: &[(String, Option<MaterialId>)], most: f64) -> Option<f64> {
    let b = look.facts.builds.get(build).filter(|b| !b.parts.is_empty())?;
    let years = |p: &BuildPart| {
        let of = made_of.iter().find(|m| m.0 == p.name).map(|m| m.1);
        p.ways.iter().find(|w| Some(w.material) == of).or(p.ways.first()).map_or(p.years, |w| cost::lasts(look.facts, p, w))
    };
    Some(b.parts.iter().map(|p| years(p).min(most)).sum::<f64>() / b.parts.len() as f64)
}

/// Which of the ways to make a part the bill was reckoned with.
fn way_of<'a>(part: &'a BuildPart, bill: &Bill) -> Option<&'a PartWay> {
    let of = bill.made_of.iter().find(|m| m.0 == part.name).map(|m| m.1);
    part.ways.iter().find(|w| Some(w.material) == of).or_else(|| part.ways.first())
}

/// Ground made ready on a plot.
pub fn earth(look: &Look, town: TownId, work: &GroundWork) -> Drawn {
    let bill = cost::ground(look, town, work);
    let stage = Stage::of(look, town, "earth", &bill, bill.months * WEEKS_A_MONTH, |g| is_stuff(look, g));
    Drawn { coin: bill.coin, upkeep: bill.upkeep.0, made_of: Vec::new(), rather: bill.rather, stages: if stage.is_empty() { Vec::new() } else { vec![stage] } }
}

/// Something built, without its ground. None when it is not known how, or something it
/// needs is not to be had. Whoever waits gladly builds of what lasts, so it matters who asks.
pub fn built(look: &Look, town: TownId, build: BuildId, size: f64, patience: f64) -> Option<Drawn> {
    let b = look.facts.builds.get(build)?;
    let bill = cost::build_by(look, town, build, size, patience)?;
    let months = if bill.months > 0.0 { bill.months } else { b.months * maths::cbrt(size) };
    let weeks = months * WEEKS_A_MONTH;
    Some(Drawn { stages: in_order(look, town, b, &bill, size, weeks), coin: bill.coin, upkeep: bill.upkeep.0, made_of: bill.made_of, rather: bill.rather })
}

/// The metres of a mine's shaft that the bill of its plant does not know. They come first.
pub fn shaft(look: &Look, town: TownId, build: BuildId, size: f64, deep_m: f64) -> Option<Drawn> {
    let bill = cost::shaft(look, town, build, size, deep_m)?;
    if bill.coin <= 0.0 { return Some(Drawn::default()); }
    let named = |g: GoodId| is_stuff(look, g) || is_named(look, &[build], g);
    let stage = Stage::of(look, town, "shaft", &bill, bill.months * WEEKS_A_MONTH, named);
    Some(Drawn { coin: bill.coin, stages: vec![stage], ..Drawn::default() })
}

/// The bill has the sums, the facts have the parts. Each good goes to the parts that ask
/// for it, by how much they ask, so that the stages add up to the bill.
fn in_order(look: &Look, town: TownId, b: &Build, bill: &Bill, size: f64, weeks: f64) -> Vec<Stage> {
    let ways: Vec<(&BuildPart, Option<&PartWay>)> = b.parts.iter().map(|p| (p, way_of(p, bill))).collect();
    if ways.is_empty() { return vec![Stage::of(look, town, "all", bill, weeks, |g| is_stuff(look, g))]; }
    // Hours that belong to no part (fetching, fitting) are spread over all of them.
    let whole: f64 = b.hours.iter().map(|h| h.hours).sum::<f64>() * size;
    let heavy: Vec<f64> = ways
        .iter()
        .map(|(p, w)| {
            let own: f64 = w.map_or(0.0, |w| w.hours.iter().map(|h| h.hours).sum::<f64>()) * p.grows.at(size);
            own + (whole / ways.len() as f64).max(1.0)
        })
        .collect();
    let all: f64 = heavy.iter().sum();
    let mut stages: Vec<Stage> = ways
        .iter()
        .zip(&heavy)
        .map(|((p, _), h)| Stage {
            name: p.name.clone(),
            goods: Vec::new(),
            hours: keep(&bill.hours.iter().map(|(t, n)| (*t, n * h / all)).collect::<Vec<_>>()),
            weeks: (weeks * h / all).max(0.5),
            ..Stage::default()
        })
        .collect();
    for (good, whole) in &bill.goods {
        let hire = worn(&bill.hired, *good).min(*whole);
        let asks: Vec<f64> = ways
            .iter()
            .map(|(p, w)| w.map_or(0.0, |w| w.goods.iter().filter(|g| g.0 == *good).map(|g| g.1).sum::<f64>()) * p.grows.at(size))
            .collect();
        let sum: f64 = asks.iter().sum();
        // What no part names (coal for the shovel, worn gearing) goes with the hours.
        let (laid, used) = if sum > 0.0 { (whole - hire, hire) } else { (0.0, *whole) };
        for (i, stage) in stages.iter_mut().enumerate() {
            let laid = if sum > 0.0 { laid * asks[i] / sum } else { 0.0 };
            if laid >= UNIT { stage.goods.push((*good, laid)); }
            let used = used * heavy[i] / all;
            if used >= UNIT { stage.wear.push((*good, used)); }
        }
    }
    let more = by_hand(look, town, &bill.hired);
    for (stage, h) in stages.iter_mut().zip(&heavy) { stage.by_hand = more.iter().map(|(t, n)| (*t, n * h / all)).collect(); }
    stages
}

/// A line: its earth, then what carries it over and through, then what lies on top. The
/// plan is for one track or lane, and each further one is laid beside it. Where it only betters
/// a way of some kind, `had`, what lies there of that serves the new one too.
pub fn way(look: &Look, town: TownId, plan: &LinePlan, lanes: u8, had: Option<WayKindId>) -> Option<Drawn> {
    let kind = look.facts.way_kinds.get(plan.kind)?;
    let whole = cost::way(look, town, plan)?;
    let earth = cost::ground(look, town, &plan.work);
    let mut top = Bill::default();
    let mut there = Bill::default();
    for (build, n) in &kind.metre {
        let lies = had.and_then(|h| look.facts.way_kinds.get(h)).and_then(|h| h.metre.iter().find(|m| m.0 == *build)).map_or(0.0, |m| m.1.min(*n));
        if *n > lies { top.add(&cost::build(look, town, *build, (n - lies) * plan.length_m)?); }
        if lies > 0.0 { there.add(&cost::build(look, town, *build, lies * plan.length_m)?); }
    }
    let over = less(&less(&less(&whole, &earth), &top), &there);
    let more = top.times(lanes.max(1) as f64 - 1.0);
    // Gangs stand all along the line, and the bill knows how long they take together. Each
    // kind of work has its share of that by its hours.
    let hours = |b: &Bill| b.hours.iter().map(|h| h.1).sum::<f64>();
    let all = hours(&whole).max(1e-9);
    let weeks = |b: &Bill| whole.months * WEEKS_A_MONTH * hours(b) / all;
    // Bridges are written at several heights, so beside what the kind names itself any
    // stuff that a wall can be made of counts as laid.
    let named: Vec<BuildId> = kind.metre.iter().map(|m| m.0).chain([kind.bridge, kind.viaduct, kind.tunnel, kind.lock, kind.ferry, kind.rope].into_iter().flatten()).chain(kind.wider.iter().copied()).collect();
    let laid = |g: GoodId| is_stuff(look, g) || is_named(look, &named, g);
    let mut stages = vec![
        Stage::of(look, town, "earth", &earth, weeks(&earth), |g| is_stuff(look, g)),
        Stage::of(look, town, "over and under", &over, weeks(&over), laid),
        Stage::of(look, town, "surface", &top, weeks(&top), laid),
        Stage::of(look, town, "surface", &more, weeks(&more), laid),
    ];
    stages.retain(|s| !s.is_empty());
    // The bill of a way has its land in it. Whoever stands there is asked and paid apart.
    let coin = (whole.coin - whole.parts.ground as f64 - there.coin).max(0.0) + more.coin;
    Some(Drawn { stages, coin, upkeep: (whole.upkeep + more.upkeep).0, made_of: whole.made_of, rather: whole.rather })
}

fn less(a: &Bill, b: &Bill) -> Bill {
    fn off<I: Copy + PartialEq>(a: &[(I, f64)], b: &[(I, f64)]) -> Vec<(I, f64)> {
        a.iter().map(|(i, n)| (*i, (n - b.iter().filter(|x| x.0 == *i).map(|x| x.1).sum::<f64>()).max(0.0))).collect()
    }
    let hired = a
        .hired
        .iter()
        .map(|h| {
            let (mut worn, mut coin, mut hours) = (h.worn, h.coin, h.instead.1);
            for x in b.hired.iter().filter(|x| x.machine == h.machine && x.instead.0 == h.instead.0) {
                worn -= x.worn;
                coin -= x.coin;
                hours -= x.instead.1;
            }
            Hired { machine: h.machine, worn: worn.max(0.0), coin: coin.max(0.0), instead: (h.instead.0, hours.max(0.0)) }
        })
        .collect();
    Bill { goods: off(&a.goods, &b.goods), hired, hours: off(&a.hours, &b.hours), coin: (a.coin - b.coin).max(0.0), ..Bill::default() }
}

/// What a thing takes in a year to stay as it is: of each part as much as wears away, and
/// the hands that mind it. It is mended with what somebody so patient built it of.
pub fn wear(look: &Look, town: TownId, build: BuildId, size: f64, minded: bool, patience: f64) -> Option<Stage> {
    let b = look.facts.builds.get(build)?;
    let bill = cost::build_by(look, town, build, size, patience)?;
    let mut goods: Vec<(GoodId, f64)> = Vec::new();
    let mut hours: Vec<(TradeId, f64)> = Vec::new();
    for part in &b.parts {
        let Some(way) = way_of(part, &bill) else { continue };
        let a_year = part.grows.at(size) / cost::lasts(look.facts, part, way).max(0.5);
        way.goods.iter().for_each(|(g, n)| put(&mut goods, *g, n * a_year));
        way.hours.iter().for_each(|h| put(&mut hours, h.trade, h.hours * a_year));
    }
    if minded {
        // A crew grows with the size to the two thirds; metres of way are each minded alone.
        let hands = if b.kind == facts::BuildKind::WayPiece { size } else { facts::Grows::Skin.at(size) };
        b.crew.iter().for_each(|h| put(&mut hours, h.trade, h.hours * hands));
    }
    Some(Stage { name: "upkeep".to_string(), goods: keep(&goods), hours: keep(&hours), weeks: 52.0, ..Stage::default() })
}

/// Which build carries a way over or through, and whether it is counted by the one.
pub fn carried_by(kind: &facts::WayKind, piece: &ways::Piece) -> Option<(BuildId, bool)> {
    match piece.what {
        PieceWhat::Bridge => piece.by.or(kind.bridge).map(|b| (b, false)),
        PieceWhat::Viaduct => kind.viaduct.map(|b| (b, false)),
        PieceWhat::Tunnel => kind.tunnel.map(|b| (b, false)),
        PieceWhat::Lock => kind.lock.map(|b| (b, true)),
        PieceWhat::Ferry => kind.ferry.map(|b| (b, true)),
        PieceWhat::Rope => kind.rope.map(|b| (b, true)),
        PieceWhat::Level | PieceWhat::Cutting | PieceWhat::Bank | PieceWhat::Ford | PieceWhat::OpenSea => None,
    }
}

pub fn put<I: Copy + PartialEq, T: std::ops::AddAssign>(list: &mut Vec<(I, T)>, what: I, n: T) {
    match list.iter_mut().find(|x| x.0 == what) {
        Some(x) => x.1 += n,
        None => list.push((what, n)),
    }
}
