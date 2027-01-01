//! A way as the player draws it: the line that would be laid between the spots he has pointed at,
//! what it would cost, and what it would be good for.
//!
//! The screens ask for a [`Sketch`] while he draws, and the edit asks for the same sketch when it is
//! carried out. So what is laid is what was shown. A sketch changes nothing and remembers nothing:
//! it is made from the board alone, on whichever thread has the time.

use crate::company::{self, Leg, Stop, Venture};
use crate::project::{Also, Reckons};
use crate::promote::Payer;
use crate::traffic::{self, Case, Traffic};
use crate::{Building, begin, given, links, prices, roads, water};
use base::*;
use board::{Look, Plan, ProjectWhat};
use ways::{LineAsk, LinePlan, NodeWhat};

/// Whoever draws a line to the middle of a town, or as near to it as this, means the town.
const IN_TOWN_M: f64 = 400.0;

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
    /// The four sorts of work in it: earth, whatever carries it over and through, its surface, and
    /// the stations, basins and lakes that belong to it.
    pub parts: [f64; 4],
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
    /// What it would be worth to whoever laid it, by the income of a year less its upkeep, and by what it leaves to those along it, who put in coin for that.
    pub worth: f64,
    pub(crate) gains: Option<board::Gains>,
    /// What is built along with it.
    pub(crate) also: Vec<Also>,
    /// Nobody here knows yet how to lay it. Then the prices are what it costs in hours where
    /// everybody does.
    pub ahead: bool,
}

impl Sketch {
    /// Would somebody lay it for what it brings?
    pub fn pays_off(&self) -> bool { self.layer != Layer::Nobody && self.worth >= self.cost + self.ground }
}

/// The line through a row of spots. None where the finder finds none between two of them.
fn line_through(look: &Look, town: TownId, kind: WayKindId, points: &[Spot], use_km: f64, use_m_up: f64) -> Option<LinePlan> {
    let seen = cost::Prices::new(*look, town).unasked();
    let known = roads::known_builds(look, town);
    let find = |points: &[Spot]| {
        let [from, via @ .., to] = points else { return None };
        // Whoever draws a line wants it there, and not along the old road beside it.
        let ask = LineAsk { rough: false, shuns: Vec::new(), kind, from: *from, via: via.to_vec(), to: *to, use_km, use_m_up, reuse: false, most: f64::INFINITY, known: known.clone() };
        look.ways.find_line(look.land, look.facts, &ask, &seen)
    };
    if let Some(line) = find(points) { return Some(line); }
    // A hand points at a hill and not at the one spot on it that rails can get to. So where no line
    // leads to a spot itself, it is brought as near to it as it will go.
    let mut there = vec![*points.first()?];
    for to in &points[1..] {
        let from = there[there.len() - 1];
        if from.far(*to) < 1.0 { continue; }
        let near = |m: f64| (0..8).map(move |i| to.step(maths::TAU * i as f64 / 8.0, m)).filter_map(|s| find(&[from, s])).min_by(|a, b| a.guess.total_cmp(&b.guess));
        let next = find(&[from, *to]).or_else(|| near(80.0)).or_else(|| near(250.0))?;
        there.push(*next.line.0.last()?);
    }
    find(&there)
}

/// What a way of a kind through these spots would be. `ahead` says that the board shown is one on
/// which everybody knows everything, because here nobody knows yet how to lay such a thing.
pub fn sketch(look: &Look, kind: WayKindId, points: &[Spot], ahead: bool) -> Option<Sketch> {
    let (first, last) = (*points.first()?, *points.last()?);
    let town = links::town_near(look, first)?;
    let k = look.facts.way_kinds.get(kind)?;
    let other = links::town_near(look, last)?;
    let traffic = Traffic::on_the_board(look);
    let years = maths::annuity(look.given(&cost::WAITING), look.given(&given::RECKONS));
    let rate = roads::rate(look, town, kind);
    let case = if town == other { None } else { traffic::case(look, &traffic, town, other) };
    let me = Building { stops: stops_there(look), traffic, ..Building::default() };
    let case = case.map(|c| me.loads(look, k.medium, town, other, c));
    let (use_km, use_m_up) = match (&case, &rate) {
        (Some((c, _)), Some(r)) => ((c.tonnes * r.tonne_km + c.people * r.person(c.hour)) * years, c.tonnes * r.tonne_m_up * years),
        _ => (0.0, 0.0),
    };
    // In a town it ends where such a line would end: at a station, a basin or the edge of the town,
    // and not in the market place.
    let mut points = points.to_vec();
    let mut also: Vec<Also> = Vec::new();
    let (tonnes, people) = case.as_ref().map_or((0.0, 0.0), |(c, l)| (l.at(c.now[0] * 0.5).max(c.tonnes), c.people));
    for (i, t) in [town, other].into_iter().enumerate() {
        let (at, next) = if i == 0 { (0, 1) } else { (points.len() - 1, points.len() - 2) };
        if points.len() < 2 || look.board.towns.get(t).is_none_or(|t| t.middle.far(points[at]) > IN_TOWN_M) { continue; }
        if let Some((spot, own)) = me.stop_in(look, k, t, points[next], tonnes, people, years, i as u8) {
            points[at] = spot;
            also.extend(own);
        }
    }
    let line = line_through(look, town, kind, &points, use_km, use_m_up)?;
    if k.medium == facts::Medium::Canal
        && let water::Feeds::Lake(dam) = water::feeder(look, town, &line, tonnes / rate::YEAR)
    {
        also.push(*dam);
    }
    let (first, last) = (*line.line.0.first()?, *line.line.0.last()?);

    let climb = (line.climb_m[0] + line.climb_m[1]) as f64 / 2.0;
    let km = line.length_m / 1000.0;
    // From where it ends the rest of the way into each town goes by cart.
    let ends = [(town, first), (other, last)];
    let rest = ends.iter().filter_map(|(t, s)| look.board.towns.get(*t).map(|t| t.middle.far(*s) / 1000.0)).sum::<f64>() / 2.0;
    let none = Case { tonnes: 0.0, people: 0.0, worth_t: 0.0, now: [0.0; 2], hours: 0.0, hour: 0.0 };
    let (would, takings) = match (&case, &rate) {
        (Some((c, l)), Some(r)) => {
            let new = traffic::with_ends(look, town, r, k.medium, km + if k.medium == facts::Medium::Road { rest * 2.0 } else { 0.0 }, climb, c.hour, [Some(rest); 2]);
            (new.pays, traffic::takings(look, c, new, km, l))
        }
        _ => ([0.0; 2], traffic::Takings::default()),
    };
    let case = case.map_or(none, |c| c.0);
    let plan = plan_of(town, line, [first, last]);
    let drawn = begin::draw(look, town, &plan, &also)?;
    let (_, _, works) = begin::lay_out(look, &plan, &also)?;
    let (ground, court) = match begin::asks(look, &plan, &works) {
        Some((pays, court)) => (pays, court),
        None => (crate::ground::right_of_way(look, town, &works, Party::Nobody), true),
    };
    let coin = |name: &str| -> f64 {
        let hours = |s: &crate::bill::Stage| s.hours.iter().map(|(t, h)| prices::hour(look, town, *t) * h).sum::<f64>();
        let goods = |s: &crate::bill::Stage| s.goods.iter().chain(&s.wear).map(|(g, n)| prices::good(look, town, *g).unwrap_or(0.0) * n).sum::<f64>();
        drawn.stages.iter().filter(|s| s.name == name).map(|s| hours(s) + goods(s)).sum()
    };
    let parts = ["earth", "over and under", "surface"].map(coin);
    // What stands at its ends is on lists of its own.
    let stands = drawn.stages.iter().map(|s| s.name.as_str()).filter(|n| !["earth", "over and under", "surface"].contains(n)).collect::<std::collections::BTreeSet<_>>().into_iter().map(coin).sum::<f64>();
    let parts = [parts[0], parts[1], parts[2], stands];
    // With their share of what is on no gang's list: sheds, overseers, and the waiting.
    let sum = parts.iter().sum::<f64>();
    let parts = parts.map(|c| if sum > 0.0 { c * drawn.coin / sum } else { 0.0 });
    let weeks = crate::bill::weeks_left(&drawn.stages);
    let layer = match me.payer(look, town, k) { Some(Payer::Company) => Layer::Company, Some(Payer::State) => Layer::County, None => Layer::Nobody };
    let brings = if layer == Layer::County { takings.saves } else { takings.tolls };
    // As of a line that a promoter has found (`Building::leg`): what goes by pipe or wire saves nobody any carting.
    let left = |i: usize| (case.now[i] - would[i] - takings.toll[i] * km).max(0.0);
    let gains = (layer == Layer::Company && town != other && !matches!(k.medium, facts::Medium::Pipe | facts::Medium::Wire)).then(|| board::Gains { towns: [town, other], tonne: left(0), person: left(1), was: case.now[0] });
    let worth = me.hope(look, town, brings - drawn.upkeep + company::beside(look, &gains), weeks).worth();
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
        gains,
        also,
        ahead,
    })
}

/// The stations and quays that everybody can see on the ways.
fn stops_there(look: &Look) -> Vec<Stop> {
    let mut out = Vec::new();
    for (_, n) in look.ways.nodes.iter().filter(|(_, n)| n.gone.is_none()) {
        let (NodeWhat::Station(site) | NodeWhat::Quay(site)) = n.what else { continue };
        let leads = n.links.iter().filter_map(|l| look.ways.links.get(*l)).filter(|l| l.closed.is_none()).filter_map(|l| look.facts.way_kinds.get(l.kind)).map(|k| k.medium);
        let mut media: Vec<facts::Medium> = leads.filter(|m| matches!(m, facts::Medium::Rail | facts::Medium::Canal)).collect();
        media.sort_unstable();
        media.dedup();
        let Some(town) = links::town_near(look, n.at) else { continue };
        out.extend(media.into_iter().map(|medium| Stop { town, medium, spot: n.at, site: Some(site), at_works: false }));
    }
    out
}

fn plan_of(town: TownId, line: LinePlan, ends: [Spot; 2]) -> Plan {
    Plan {
        for_whom: Party::Nobody,
        purse: PurseId(0),
        town,
        what: ProjectWhat::Way { line: Box::new(line), lanes: 1, ends },
        plot: None,
        cost: Coin::NONE,
        a_year: ByYear::NONE,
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
        let engines = if payer == Payer::State { Vec::new() } else { crate::engines::first(self, look, s.towns[0], s.line.kind, s.towns, s.line.length_m / 1000.0, s.then)? };
        let trains = crate::engines::costs(look, s.towns[0], &engines);
        let leg = Leg {
            towns: s.towns,
            ends,
            cost: s.cost + s.ground + trains,
            // By as many weeks of it as anybody has to have in hand.
            first: (s.ground + s.cost * (look.given(&given::COVERED) / s.weeks.max(1.0)).min(1.0)).min(s.cost + s.ground) + trains,
            engines,
            upkeep: s.upkeep,
            weeks: s.weeks,
            a_year: brings - s.upkeep,
            toll,
            lanes: 1,
            also: s.also,
            instead_of: None,
            reckons: Reckons { grows: hope.grows, patience: hope.patience, beside: company::beside(look, &s.gains), uses: [0.0; 2] },
            gains: s.gains,
            line: *s.line,
        };
        Some((Venture { home: s.towns[0], medium: k.medium, leg, later: Vec::new(), why, by: None }, payer))
    }
}
