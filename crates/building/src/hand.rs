//! A way as the player draws it: the line that would be laid between the spots he has pointed at,
//! what it would cost, and what it would be good for.
//!
//! The screens ask for a [`Sketch`] while he draws, and the edit asks for the same sketch when it is
//! carried out. So what is laid is what was shown. A sketch changes nothing and remembers nothing:
//! it is made from the board alone, on whichever thread has the time.

use crate::company::{Leg, Venture};
use crate::project::Reckons;
use crate::promote::Payer;
use crate::traffic::{self, Case, Traffic, Waiting};
use crate::{Building, begin, given, links, prices, roads};
use base::*;
use board::{Look, Plan, ProjectWhat};
use land::GroundWork;
use ways::{LineAsk, LinePlan, Piece};

/// Who would lay such a way of his own accord, as the law stands there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer { Company, County, Nobody }

/// A way that lies on the map and not yet on the ground.
#[derive(Clone, Debug)]
pub struct Sketch {
    pub line: Box<LinePlan>,
    /// Pounds for goods and hands, for the ground and whoever stands there, and to keep it for a
    /// year; and the weeks it would take.
    pub cost: f64,
    pub ground: f64,
    pub upkeep: f64,
    pub weeks: f64,
    /// The three sorts of work in it: earth, whatever carries it over and through, its surface.
    pub parts: [f64; 3],
    /// Somebody will not sell his ground, and a court would have to say that he must.
    pub court: bool,
    /// The towns at its ends. The same one twice where it leads from nowhere to nowhere.
    pub towns: [TownId; 2],
    /// Tonnes and travellers that go between them in a year now, and that would go by it.
    pub now: [f64; 2],
    pub then: [f64; 2],
    /// Pounds for a tonne and a traveller with his time: as they go now, and by it without a toll.
    pub pays: [f64; 2],
    pub would: [f64; 2],
    /// Pounds a year: the most that tolls could bring, and what everybody together saves if it is
    /// free.
    pub tolls: f64,
    pub saves: f64,
    pub toll: [Price; 2],
    pub layer: Layer,
    /// What it would be worth to whoever laid it, by the income of a year less its upkeep.
    pub worth: f64,
    /// Nobody here knows yet how to lay it. Then the prices are what it costs in hours where
    /// everybody does.
    pub ahead: bool,
}

impl Sketch {
    /// Would somebody lay it for what it brings?
    pub fn pays_off(&self) -> bool { self.layer != Layer::Nobody && self.worth >= self.cost + self.ground }
}

/// The line through a row of spots, from each to the next by the finder and all of them one way.
/// None where it finds none between two of them.
fn line_through(look: &Look, town: TownId, kind: WayKindId, points: &[Spot], use_km: f64, use_m_up: f64) -> Option<LinePlan> {
    let seen = cost::Prices::new(*look, town).unasked();
    let known = roads::known_builds(look, town);
    let mut whole: Option<LinePlan> = None;
    let mut from = *points.first()?;
    // Whoever draws a line wants it there, and not along the old road beside it.
    let find = |from: Spot, to: Spot| look.ways.find_line(look.land, look.facts, &LineAsk { kind, from, to, use_km, use_m_up, reuse: false, most: f64::INFINITY, known: known.clone() }, &seen);
    for to in &points[1..] {
        if from.far(*to) < 1.0 { continue; }
        // A hand points at a hill and not at the one spot on it that rails can get to. So where no
        // line leads to the spot itself, it is brought as near to it as it will go.
        let near = |m: f64| (0..8).map(move |i| to.step(maths::TAU * i as f64 / 8.0, m)).filter_map(|s| find(from, s)).min_by(|a, b| a.guess.total_cmp(&b.guess));
        let next = find(from, *to).or_else(|| near(80.0)).or_else(|| near(250.0))?;
        from = *next.line.0.last()?;
        whole = Some(match whole { Some(w) => joined(w, next), None => next });
    }
    whole.filter(|w| w.line.0.len() > 1)
}

/// Two lines of which the second begins where the first ends.
fn joined(mut a: LinePlan, b: LinePlan) -> LinePlan {
    let from = a.length_m as f32;
    a.line.0.extend(b.line.0.iter().skip(1));
    a.level_m.extend(b.level_m.iter().skip(1));
    for p in b.pieces {
        match a.pieces.last_mut().filter(|l| l.what == p.what && l.material == p.material && matches!(p.what, ways::PieceWhat::Level | ways::PieceWhat::Bank | ways::PieceWhat::Cutting)) {
            Some(last) => {
                last.to_m = p.to_m + from;
                last.high_m = last.high_m.max(p.high_m);
            }
            None => a.pieces.push(Piece { from_m: p.from_m + from, to_m: p.to_m + from, ..p }),
        }
    }
    a.length_m += b.length_m;
    for i in 0..2 { a.climb_m[i] += b.climb_m[i]; }
    a.work = both(a.work, b.work);
    a.on.extend(b.on);
    a.on.sort_unstable();
    a.on.dedup();
    a.guess += b.guess;
    a
}

fn both(mut a: GroundWork, b: GroundWork) -> GroundWork {
    let moved = |w: &GroundWork| w.cut_m3.iter().map(|c| c.1).sum::<f64>().min(w.fill_m3);
    let (ma, mb) = (moved(&a), moved(&b));
    let carried = a.carried_m * ma + b.carried_m * mb;
    for (rock, m3) in b.cut_m3 {
        match a.cut_m3.iter_mut().find(|c| c.0 == rock) { Some(c) => c.1 += m3, None => a.cut_m3.push((rock, m3)) }
    }
    a.fill_m3 += b.fill_m3;
    let all = moved(&a);
    a.carried_m = if all > 0.0 { carried / all } else { 0.0 };
    a.over_t += b.over_t;
    a.piles_m += b.piles_m;
    a.walls_m.extend(b.walls_m);
    a.drained_m2 += b.drained_m2;
    a.level_m = (a.level_m + b.level_m) / 2.0;
    a.clears.extend(b.clears);
    a
}

/// What a way of a kind through these spots would be. `ahead` says that the board shown is one on
/// which everybody knows everything, because here nobody knows yet how to lay such a thing.
pub fn sketch(look: &Look, kind: WayKindId, points: &[Spot], ahead: bool) -> Option<Sketch> {
    let (first, last) = (*points.first()?, *points.last()?);
    let town = links::town_near(look, first)?;
    let k = look.facts.way_kinds.get(kind)?;
    let other = links::town_near(look, last)?;
    let traffic = Traffic::count(look);
    let years = maths::annuity(look.given(&cost::WAITING), look.given(&given::RECKONS));
    let rate = roads::rate(look, town, kind);
    let case = if town == other { None } else { traffic::case(look, &traffic, town, other) };
    // What goes by wire or pipe alone waits for it; other goods go by the road already.
    let by_line = matches!(k.medium, facts::Medium::Pipe | facts::Medium::Wire);
    let case = case.map(|c| if by_line { Waiting::for_line(look, &traffic, town, other, k.medium, &c) } else { (c, Waiting::between(look, town, other, k.medium, c.now[0])) });
    let (use_km, use_m_up) = match (&case, &rate) {
        (Some((c, _)), Some(r)) => ((c.tonnes * r.tonne_km + c.people * (r.person_km + r.hours_km * c.hour)) * years, c.tonnes * r.tonne_m_up * years),
        _ => (0.0, 0.0),
    };
    let line = line_through(look, town, kind, points, use_km, use_m_up)?;
    let (first, last) = (*line.line.0.first()?, *line.line.0.last()?);

    let climb = (line.climb_m[0] + line.climb_m[1]) as f64 / 2.0;
    let km = line.length_m / 1000.0;
    // From where it ends the rest of the way into each town goes by cart.
    let ends = [(town, first), (other, last)];
    let rest = ends.iter().filter_map(|(t, s)| look.board.towns.get(*t).map(|t| t.middle.far(*s) / 1000.0)).sum::<f64>() / 2.0;
    let none = Case { tonnes: 0.0, people: 0.0, worth_t: 0.0, now: [0.0; 2], hour: 0.0 };
    let (would, takings) = match (&case, &rate) {
        (Some((c, w)), Some(r)) => {
            let new = traffic::with_ends(look, town, r, k.medium, km + if k.medium == facts::Medium::Road { rest * 2.0 } else { 0.0 }, climb, c.hour, rest);
            (new, traffic::takings(look, c, new, km, &|p| w.at(p)))
        }
        _ => ([0.0; 2], traffic::Takings::default()),
    };
    let case = case.map_or(none, |c| c.0);
    let plan = plan_of(town, line, [first, last]);
    let drawn = begin::draw(look, town, &plan, &[])?;
    let works = [match &plan.what { ProjectWhat::Way { line, .. } => line.work.clone(), _ => return None }];
    let (ground, court) = match begin::asks(look, &plan, &works) {
        Some((pays, court)) => (pays, court),
        None => (crate::ground::right_of_way(look, town, &works, Party::Nobody), true),
    };
    let coin = |name: &str| -> f64 {
        let hours = |s: &crate::bill::Stage| s.hours.iter().map(|(t, h)| prices::wage(look, town, *t) * h).sum::<f64>();
        let goods = |s: &crate::bill::Stage| s.goods.iter().chain(&s.wear).map(|(g, n)| prices::good(look, town, *g).unwrap_or(0.0) * n).sum::<f64>();
        drawn.stages.iter().filter(|s| s.name == name).map(|s| hours(s) + goods(s)).sum()
    };
    let parts = ["earth", "over and under", "surface"].map(coin);
    // With their share of what is on no gang's list: sheds, overseers, and the waiting.
    let sum = parts.iter().sum::<f64>();
    let parts = parts.map(|c| if sum > 0.0 { c * drawn.coin / sum } else { 0.0 });
    let weeks: f64 = drawn.stages.iter().map(|s| s.weeks).sum();
    let me = Building::default();
    let layer = match me.payer(look, town, k) { Some(Payer::Company) => Layer::Company, Some(Payer::State) => Layer::County, None => Layer::Nobody };
    let brings = if layer == Layer::County { takings.saves } else { takings.tolls };
    let worth = me.hope(look, town, brings - drawn.upkeep, weeks).worth();
    let ProjectWhat::Way { line, .. } = plan.what else { return None };
    Some(Sketch {
        line,
        cost: drawn.coin,
        ground,
        upkeep: drawn.upkeep,
        weeks,
        parts,
        court,
        towns: [town, other],
        now: [case.tonnes, case.people],
        then: [takings.tonnes, takings.people],
        pays: case.now,
        would,
        tolls: takings.tolls,
        saves: takings.saves,
        toll: takings.toll.map(Price::from_f64),
        layer,
        worth,
        ahead,
    })
}

fn plan_of(town: TownId, line: LinePlan, ends: [Spot; 2]) -> Plan {
    Plan {
        for_whom: Party::Nobody,
        purse: PurseId(0),
        town,
        what: ProjectWhat::Way { line: Box::new(line), lanes: 1, ends },
        plot: None,
        cost: Coin::NONE,
        a_year: Coin::NONE,
        own: Coin::NONE,
        why: Said::new("building.why.by_hand"),
    }
}

impl Building {
    /// The player's line, put before whoever would lay such a thing for what it brings.
    pub(crate) fn propose(&self, look: &Look, s: Sketch, ends: [Spot; 2]) -> Option<(Venture, Payer)> {
        let k = look.facts.way_kinds.get(s.line.kind)?;
        let payer = self.payer(look, s.towns[0], k)?;
        let brings = if payer == Payer::State { s.saves } else { s.tolls };
        let hope = self.hope(look, s.towns[0], brings, s.weeks);
        let why = Said::new("building.why.proposed").with(Arg::WayKind(s.line.kind));
        let toll = if payer == Payer::State { [Price::default(); 2] } else { s.toll };
        let leg = Leg {
            towns: s.towns,
            ends,
            cost: s.cost + s.ground,
            weeks: s.weeks,
            a_year: brings - s.upkeep,
            toll,
            lanes: 1,
            also: Vec::new(),
            instead_of: None,
            reckons: Reckons { grows: hope.grows, patience: hope.patience },
            line: *s.line,
        };
        Some((Venture { home: s.towns[0], medium: k.medium, leg, later: Vec::new(), why, by: None }, payer))
    }
}
