//! A town of so many people in a year, put into a region for a picture (`iso-run view --town`).
//!
//! The region is the one that was begun; its villages, fields and other towns stay as they are.
//! One of its towns is taken away and laid out anew by the code that lays towns in a game, age by
//! age up to the year, with what was known in each. Beside its streets it has what such a town
//! would have had: churches, schools, a station with its line, and works that make what so many
//! people buy.
//!
//! Nothing of it is lived in, and nobody reckons with it. What a game would have found out for
//! itself is said here in a few tables; only pictures are made from them.

use super::figures::town;
use super::landscapes::Made;
use super::names::unknown;
use base::geo::Bounds;
use base::*;
use board::{Board, CouncilLine, Output, Power, SentBy, WorksLine, WorksState};
use facts::{BuildKind, Catalogue, Medium, Travels, Ware};
use land::{GroundAct, GroundDone, Land, SiteUse, Use, Wet};
use record::Sight;
use std::sync::Arc;
use ways::{LineAsk, NodeWhat, PieceWhat, WayAct, WayDone, Ways};
use world::{Sample, SampleYard, Stands, Usual};

/// "20000,1900", and which town of the region gives its place.
#[derive(Clone, Debug)]
pub(crate) struct Asked { pub people: f64, pub year: i32, pub site: Option<String>, pub luck: u64 }

impl Asked {
    pub fn from(text: &str, site: Option<String>, luck: u64) -> Result<Asked, String> {
        let wrong = || format!("--town wants PEOPLE,YEAR and not \"{text}\"");
        let (people, year) = text.split_once(',').ok_or_else(wrong)?;
        let (people, year) = (people.trim().parse::<f64>().map_err(|_| wrong())?, year.trim().parse::<i32>().map_err(|_| wrong())?);
        if !(100.0..=2.0e6).contains(&people) || !(1700..=2050).contains(&year) { return Err("--town takes 100 to 2,000,000 people and a year from 1700 to 2050".to_string()); }
        Ok(Asked { people, year, site, luck })
    }
}

/// What towns had in common: the build, since when, to how many people one of the usual size, how
/// many people a town had to have before it built one, and where it was put. Whatever stands in the
/// middle stands there once, as large as so many people need it, and a large town has more of them
/// for its quarters.
const IN_COMMON: [(&str, i32, f64, f64, Stands); 13] = [
    ("church", 1300, 2200.0, 0.0, Stands::Quarter),
    ("market_hall", 1560, 9000.0, 1500.0, Stands::Middle),
    ("town_hall", 1690, 30_000.0, 3500.0, Stands::Middle),
    ("bank_house", 1790, 12_000.0, 6000.0, Stands::Middle),
    ("workhouse", 1836, 18_000.0, 8000.0, Stands::Edge),
    ("school", 1848, 2800.0, 1000.0, Stands::Quarter),
    ("park", 1852, 4000.0, 9000.0, Stands::Edge),
    ("water_works", 1858, 10_000.0, 9000.0, Stands::Water),
    ("hospital", 1864, 40_000.0, 12_000.0, Stands::Edge),
    ("library", 1885, 40_000.0, 15_000.0, Stands::Middle),
    ("sewage_works", 1892, 10_000.0, 15_000.0, Stands::Water),
    ("university", 1905, 120_000.0, 120_000.0, Stands::Edge),
    ("care_home", 1960, 15_000.0, 10_000.0, Stands::Quarter),
];

/// Metres from the middle within which everything old is taken away.
fn reach_m(a: &Asked) -> f64 {
    let each_m2 = match a.year { ..1850 => 45.0, 1850..1920 => 55.0, 1920..1980 => 95.0, _ => 150.0 };
    350.0 + (a.people * each_m2 / std::f64::consts::PI).sqrt()
}

pub(crate) fn put(sight: &Sight, a: &Asked) -> Result<(Arc<Sight>, Spot), String> {
    let all = &*sight.facts;
    let givens = Givens::default();
    let id = match &a.site {
        Some(name) => town(&sight.board, name).ok_or_else(|| unknown("town", name, sight.board.towns_alive().map(|(_, t)| t.name.clone())))?,
        None => sight.board.towns_alive().max_by_key(|(_, t)| t.people).map(|t| t.0).ok_or("no town stands here")?,
    };
    let day = Day::of(a.year, Month(5), 15);
    let mut land = (*sight.land).clone();
    let mut ways = (*sight.ways).clone();
    let mut board = (*sight.board).clone();
    let at = board.towns[id].middle;
    let chance = Chance::new(a.luck).who(board.towns[id].key).why("a town to look at");
    let reach = reach_m(a);

    clear(&mut land, &mut board, id, at, reach, sight.day);
    learn(all, &mut board, a.year);
    mend_roads(all, &land, &mut ways, &board, id, a.year, sight.day);
    let roads = roads_from(&ways, &board, id, at, day);
    let rail = if a.year >= 1845 { railway(all, &land, &mut ways, at, a, chance, sight.day) } else { None };
    if a.year >= 1845 && rail.is_none() { eprintln!("no railway found its way past the town"); }
    let barriers: Vec<(Line, f64)> = rail.iter().flat_map(|r| r.lines.iter().map(|l| (l.clone(), 12.0))).collect();

    // Its yards: first what it has in common, then its works.
    let mut yards: Vec<SampleYard> = Vec::new();
    let shape = Sample { at, people: a.people, year: a.year, chance, roads: roads.clone(), barriers: Vec::new(), kept: Vec::new(), yards: &[] };
    let grew_to = |people: f64| (1300..=a.year).find(|y| world::people_in(&shape, *y) >= people);
    for (key, since, each, from, stands) in IN_COMMON {
        let Some(what) = all.build(key) else { continue };
        let b = &all.builds[what];
        let whole = a.people / each;
        // Of churches and schools there is one to a quarter; the rest are larger instead.
        let many = if key == "church" { (a.people / 3300.0).powf(0.85).round().max(1.0) } else if matches!(stands, Stands::Quarter) { (whole / 1.6).round().max(1.0) } else { (whole / 4.0).ceil().max(1.0) };
        // One great one for the whole town, and to each quarter of a large one a smaller of its own.
        let once = matches!(stands, Stands::Middle);
        let quarters = if once { match key { "town_hall" => 0.0, "bank_house" => (a.people / 30_000.0).floor(), _ => (a.people / 70_000.0).floor() } } else { 0.0 };
        let many = if once { 1.0 + quarters.min(12.0) } else { many };
        for n in 0..many as usize {
            // The second when there were people enough for a second.
            let Some(year) = grew_to((from + (a.people - from).max(0.0) * n as f64 / many).max(1.0)).map(|y| y.max(since + chance.why(key).nth(n as i64).below(18) as i32)).filter(|y| *y <= a.year) else { continue };
            let size = if once { if n == 0 { whole.powf(0.6).clamp(b.sizes[0].max(0.6), b.sizes[1].min(if key == "bank_house" { 2.0 } else { 7.0 })) } else { 0.8 } } else { (whole / many).clamp(b.sizes[0], b.sizes[1].min(3.0)) };
            let stands = if key == "church" && n == 0 { Stands::Middle } else if once && n > 0 { Stands::Quarter } else { stands };
            yards.push(SampleYard { year: if key == "church" && n == 0 { 1300 } else { year }, what, m2: (b.floor_m2 + b.yard_m2) * size, stands });
        }
    }
    let common = yards.len();
    // The country round it buys here as well.
    let (works, shops) = world::of_an_age(all, &givens, a.people * 1.8, a.year);
    // Whoever writes and reckons sits in the middle of the town, and is reckoned with there.
    let clerks = |w: &Usual| all.builds[w.build].kind == BuildKind::Office;
    let works: Vec<(Usual, i32)> = works.into_iter().filter(|w| !clerks(w)).take(((a.people / 700.0) as usize).clamp(2, 170)).enumerate().map(|(n, w)| (w, began(all, &w, a.year, chance.why("a works").nth(n as i64)))).collect();
    let by_water = land.boats_within(at, 900.0).is_some() || land.river_from(at).is_some_and(|r| r.1 < 700.0);
    for (w, year) in &works {
        let b = &all.builds[w.build];
        let wet = by_water && (*year < 1830 || b.kind == BuildKind::Water || chance.why("a wharf").nth(w.recipe.index() as i64).happens(0.3));
        yards.push(SampleYard { year: *year, what: w.build, m2: (b.floor_m2 + b.yard_m2) * w.size, stands: if wet { Stands::Water } else { Stands::Edge } });
    }

    let asked = Sample { at, people: a.people, year: a.year, chance, roads, barriers, kept: rail.iter().map(|r| r.station.clone()).collect(), yards: &yards };
    let begun = crate::pace::now();
    let world::Laidout { streets, kept, premises, bridges, .. } = world::sample(&land, all, &givens, day, &asked);
    let over = bridges.iter().filter(|l| bridge(all, &land, &mut ways, l, a.year, sight.day)).count();
    if !bridges.is_empty() { eprintln!("    {over} bridges of its own"); }

    let took = begun.elapsed().as_secs_f64();

    // All of it into the books, as if it had been done in its year.
    let (mut built_m2, mut metres, mut rooms, mut houses) = (0.0, 0.0, 0.0, 0u32);
    let mut kinds: std::collections::BTreeMap<&str, (u32, f64, i32, i32)> = std::collections::BTreeMap::new();
    for s in streets {
        let laid = Day::of(s.laid, Month(3), 1);
        let long = s.line.length_m();
        let Ok(GroundDone::Street(street)) = land.act(GroundAct::LayStreet { town: id, line: s.line, plan: s.plan, half_m: s.half_m, deep_m: s.deep_m }, laid) else { continue };
        metres += long;
        for mut h in s.houses {
            let b = &all.builds[h.build];
            h.owner = Party::Council(id);
            built_m2 += (b.floor_m2 + b.yard_m2) * h.count as f64;
            rooms += b.rooms * h.count as f64;
            houses += h.count;
            let of = kinds.entry(b.name.as_str()).or_insert((0u32, 0.0, i32::MAX, i32::MIN));
            *of = (of.0 + h.count, of.1 + b.rooms * h.count as f64, of.2.min(h.built), of.3.max(h.built));
            let _ = land.act(GroundAct::House { street, houses: h }, laid);
        }
    }
    board.councils.rows_mut()[id.index()] = CouncilLine { stands: true, public: Vec::new(), lamps: lamp(all, a.year), water: ramp(a.year, 1858, 1900) as f32, drains: ramp(a.year, 1892, 1930) as f32, ..board.councils[id].clone() };
    let mut stood = 0;
    for (n, k) in kept {
        let public = n < common;
        let b = &all.builds[k.what];
        let level_m = land.ground_work(&k.edge, b.weighs_t_m2, all).level_m;
        let works_id = board.works.next_id();
        let (holder, what) = if public { (Party::Council(id), if b.floor_m2 <= 0.0 { SiteUse::Park } else { SiteUse::Public(k.what) }) } else { (Party::Works(works_id), SiteUse::Works) };
        let Ok(GroundDone::Site(site)) = land.act(GroundAct::Take { holder, what, edge: k.edge, gate: k.gate, level_m, town: Some(id) }, Day::of(k.built.max(1000), Month(4), 1)) else { continue };
        stood += 1;
        if public { board.councils.rows_mut()[id.index()].public.push((k.what, site, k.built as i16)); } else {
            let (w, year) = &works[n - common];
            board.works.add(line_of(all, id, w, *year, a.year, Some(site), board.firms.next_id(), chance));
        }
    }
    let (mut tallest, mut desks) = (0, 0.0);
    for p in &premises {
        let works_id = board.works.next_id();
        let b = &all.builds[p.what];
        let level_m = land.ground_work(&p.edge, b.weighs_t_m2, all).level_m;
        let since = Day::of(p.built, Month(4), 1);
        let Ok(GroundDone::Site(site)) = land.act(GroundAct::Take { holder: Party::Works(works_id), what: SiteUse::Works, edge: p.edge.clone(), gate: p.gate, level_m, town: Some(id) }, since) else { continue };
        let Some((recipe, r)) = all.recipes.iter().filter(|(_, r)| r.plant == Some(p.what)).min_by_key(|(_, r)| r.knows.iter().map(|i| all.ideas[*i].year).max().unwrap_or(0)) else { continue };
        // So many of its kind as its floors would make, at the usual height of one.
        let usual = b.floor_m2 * (b.storeys[0].max(1) + b.storeys[1].max(1)) as f64 / 2.0;
        let size = p.floor_m2 / usual.max(1.0);
        let w = Usual { recipe, build: p.what, size, hands: p.floor_m2 / 18.0, runs_a_month: size * r.runs_a_year / 12.0 };
        let mut line = line_of(all, id, &w, p.built, a.year, Some(site), board.firms.next_id(), chance);
        line.parts = vec![(p.what, p.built as i16, size as f32)];
        line.heap.clear();
        board.works.add(line);
        (tallest, desks) = (tallest.max(p.storeys), desks + p.floor_m2);
    }
    if !premises.is_empty() { eprintln!("    {} shops and offices with {:.0} m2 of floor, up to {tallest} storeys", premises.len(), desks); }
    if let Some(r) = &rail {
        let _ = land.act(GroundAct::Take { holder: Party::State, what: SiteUse::Station, edge: r.station.clone(), gate: r.gate, level_m: land.height(r.gate), town: Some(id) }, Day::of(1846, Month(4), 1));
    }
    if let Some(r) = &rail { let (x, y) = r.gate.km(); eprintln!("    its station stands at {x:.2},{y:.2}"); }
    if rail.is_some() { sidings(all, &land, &mut ways, &board, id, day); }
    keep_shop(all, &mut board, id, shops);
    drive(all, &mut board, id, a);
    travel(all, &mut ways, &board, id, a, day);
    plough_on(&mut board, a.year);
    town_ground(&mut land, id, at, reach, day);
    let t = &mut board.towns[id];
    // Whatever small market stood there: a sea wall, a council and a grey ground are a town's.
    t.what = board::Market::Town;
    (t.people, t.built_m2, t.streets_m, t.rooms) = (a.people as u32, built_m2 as i64, metres as f32, rooms as u32);
    board.day = day;
    eprintln!("a town of {:.0} in {}, in the place of {}: {houses} houses in {:.1} km of streets on {:.2} km2, {stood} yards; laid out in {:.1} s", a.people, a.year, t.name, metres / 1000.0, built_m2 / 1.0e6, took);
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
    for (name, (n, r, from, to)) in kinds { eprintln!("    {:>3.0} in 100 rooms  {n:>6} {name}, {from} to {to}", 100.0 * r / rooms.max(1.0)); }
    Ok((Arc::new(Sight { day, facts: sight.facts.clone(), land: Arc::new(land), ways: Arc::new(ways), board: Arc::new(board) }), at))
}

fn ramp(year: i32, from: i32, to: i32) -> f64 { ((year - from) as f64 / (to - from) as f64).clamp(0.0, 1.0) }

/// Takes away the old town, and the villages, yards and farms that will be under the new one.
fn clear(land: &mut Land, board: &mut Board, id: TownId, at: Spot, reach: f64, day: Day) {
    let round = Bounds::of(&[at]).grown(reach);
    let streets: Vec<StreetId> = land.streets.iter().filter(|(_, s)| s.gone.is_none() && s.line.0.iter().any(|p| p.far(at) < reach)).map(|s| s.0).collect();
    for street in streets { let _ = land.act(GroundAct::EndStreet { street }, day - 1); }
    for site in land.sites_in(&round, day) {
        if matches!(land.sites[site].what, SiteUse::Way(_)) || land.sites[site].edge.middle().far(at) > reach { continue; }
        let _ = land.act(GroundAct::Leave { site, to: (Use::Idle, Party::Nobody) }, day - 100 * 365);
        for (_, w) in board.works.iter_mut() { if w.site == Some(site) { (w.site, w.state) = (None, WorksState::Gone); } }
    }
    for (_, w) in board.works.iter_mut() { if w.town == id { (w.site, w.state, w.how_many) = (None, WorksState::Gone, 0); } }
}

/// Everybody knows by now what was found out by then.
fn learn(all: &Catalogue, board: &mut Board, year: i32) {
    for town in (0..board.known.rows()).map(TownId::new) {
        for (idea, i) in all.ideas.iter() {
            if i.year <= year && idea.index() < board.known.columns() { board.known[(town, idea)].skill = 1.0; }
        }
    }
    // On each kind of way goes the best of those that have been known for a while: an engine is
    // not on every line in the year it is thought of.
    const COMES_YEARS: i32 = 25;
    for (kind, k) in all.way_kinds.iter() {
        let best = (0..k.carriers.len()).filter(|c| k.carriers[*c].knows.iter().all(|i| all.ideas[*i].year <= year - COMES_YEARS) && k.carriers[*c].carries_t > 0.0).last();
        if let (Some(r), Some(c)) = (board.rates.by_kind.get_mut(kind), best) { r.carrier = c as u8; }
    }
}

fn mend_roads(all: &Catalogue, land: &Land, ways: &mut Ways, board: &Board, id: TownId, year: i32, day: Day) {
    let key = match year { ..1790 => return, 1790..1912 => "gravel_road", _ => "paved_road" };
    let Some(kind) = all.find.way_kind.get(key).copied() else { return };
    let links: Vec<LinkId> = ways.links_in(&Bounds::of(&[board.towns[id].middle]).grown(30_000.0), day).into_iter().filter(|l| all.way_kinds.get(ways.links[*l].kind).is_some_and(|k| k.medium == Medium::Road)).collect();
    for link in links { let _ = ways.act(WayAct::Better { link, kind }, day); }
    // Nobody drives through a river on a made road: where the old track waded there is a bridge by now.
    const NEAR_M: f64 = 6000.0;
    let k = &all.way_kinds[kind];
    let wades = |pieces: &[ways::Piece]| pieces.iter().any(|p| matches!(p.what, PieceWhat::Ford | PieceWhat::Ferry));
    let near = ways.links_in(&Bounds::of(&[board.towns[id].middle]).grown(NEAR_M), day);
    for link in near {
        let l = &ways.links[link];
        if l.kind != kind || !wades(&l.pieces) { continue; }
        let (ends, long) = (l.ends, l.length_m as f64);
        let [from, to] = ends.map(|n| ways.nodes[n].at);
        let ask = LineAsk { shuns: Vec::new(), kind, from, via: Vec::new(), to, use_km: 1.0e6, use_m_up: 900.0, reuse: false, most: f64::INFINITY, known: [k.bridge, k.viaduct].into_iter().flatten().collect() };
        let Some(plan) = ways.find_line(land, all, &ask, &Made { facts: all, land }) else { continue };
        // Over a bay the ferry goes on.
        const EACH_M: f64 = 8.0;
        let by_sea = (0..=(plan.length_m / EACH_M) as usize).filter_map(|n| land.wet(plan.line.at(n as f64 * EACH_M)?.0)).any(|w| matches!(w, Wet::Sea | Wet::Lake(_)));
        if wades(&plan.pieces) || by_sea || plan.length_m > 1.5 * long { continue; }
        let _ = ways.act(WayAct::Close { link }, day - 1);
        let _ = ways.act(WayAct::Open { plan: Box::new(plan), ends, owner: Party::State, lanes: 2 }, day);
    }
}

/// The roads that end in the town, each from there outward.
fn roads_from(ways: &Ways, board: &Board, id: TownId, at: Spot, day: Day) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    let node = board.towns[id].node;
    for l in ways.nodes.get(node).map_or(Vec::new(), |n| n.links.clone()) {
        let l = &ways.links[l];
        if l.closed.is_some_and(|c| c <= day) || l.line.0.len() < 2 { continue; }
        let mut line = l.line.clone();
        if line.0[line.0.len() - 1].far(at) < line.0[0].far(at) { line.0.reverse(); }
        // Two that leave it side by side are one road there.
        let Some((s, _)) = line.at(500.0) else { continue };
        if out.iter().any(|o| o.nearest(s).is_some_and(|n| n.2 < 130.0)) { continue; }
        out.push(line);
    }
    out
}

struct Rail { lines: Vec<Line>, station: Ring, gate: Spot }

/// A main line past the edge of the town as it was when railways came, with a station there.
fn railway(all: &Catalogue, land: &Land, ways: &mut Ways, at: Spot, a: &Asked, chance: Chance, day: Day) -> Option<Rail> {
    let kind = *all.find.way_kind.get(if a.year >= 1935 { "electric_railway" } else { "railway" })?;
    let k = &all.way_kinds[kind];
    let shape = Sample { at, people: a.people, year: a.year, chance, roads: Vec::new(), barriers: Vec::new(), kept: Vec::new(), yards: &[] };
    let then = world::people_in(&shape, 1845);
    let off = 90.0 + (then * 62.0 / std::f64::consts::PI).sqrt();
    let dry = |s: Spot| land.under(s).is_some_and(|u| u.wet == Wet::Dry && u.slope < 0.06);
    let known: Vec<BuildId> = [k.bridge, k.viaduct, k.tunnel].into_iter().flatten().collect();
    let turn = chance.why("on which side of the town").between(0.0, maths::TAU);
    // Past the town if there is a way, further out if need be; and at the end of a neck of land the
    // line ends there.
    let tries = [(true, 1.0), (true, 1.4), (false, 1.0), (false, 1.4)].into_iter().flat_map(|(on, times)| (0..24).map(move |i| (on, times, i)));
    for (on, times, i) in tries {
        let side = turn + maths::TAU * 0.382 * i as f64;
        // The way the platforms lie, their middle, and on which side of the line the station stands.
        let (along, s, beside) = if on { (side + maths::PI / 2.0, at.step(side, off * times), side + maths::PI) } else { (side, at.step(side, off * times + 170.0), side + maths::PI / 2.0) };
        if ![0.0, 120.0, -120.0].iter().all(|m| dry(s.step(along, *m)) && dry(s.step(along, *m).step(beside, -60.0)) && dry(s.step(along, *m).step(beside, 60.0))) { continue; }
        let end = |way: f64| (0..15).map(|n| s.step(along + way * 0.12 * ((n % 5) as f64 - 1.0), way * (16_000.0 - 900.0 * n as f64))).find(|e| dry(*e));
        let Some(from) = end(1.0) else { continue };
        let to = if on { end(-1.0) } else { None };
        if on && to.is_none() { continue; }
        let ask = |from: Spot, to: Spot| LineAsk { shuns: Vec::new(), kind, from, via: Vec::new(), to, use_km: 60_000.0, use_m_up: 900.0, reuse: false, most: f64::INFINITY, known: known.clone() };
        // Straight past the platforms, and only then wherever the ground is kind.
        let (p, q) = (s.step(along, 170.0), s.step(along, -170.0));
        let prices = Made { facts: all, land };
        let mut stops = vec![from, p, q];
        stops.extend(to);
        let Some(mut plans) = stops.windows(2).map(|w| ways.find_line(land, all, &ask(w[0], w[1]), &prices)).collect::<Option<Vec<_>>>() else { continue };
        // The finder knows where a line has to come, and not which way it has to run there: it is led
        // into the platforms on a curve. One that would have to turn back finds another place.
        let run = heading(p, q);
        if !lead_in(land, &mut plans[0], true, run) || (plans.len() > 2 && !lead_in(land, &mut plans[2], false, run)) { continue; }
        let node = |ways: &mut Ways, at: Spot| match ways.act(WayAct::Node { at, what: NodeWhat::Junction }, day) { Ok(WayDone::Node(n)) => Some(n), _ => None };
        let Some(nodes) = stops.iter().map(|s| node(ways, *s)).collect::<Option<Vec<_>>>() else { continue };
        let mut lines = Vec::new();
        for (n, plan) in plans.into_iter().enumerate() {
            lines.push(plan.line.clone());
            let _ = ways.act(WayAct::Open { plan: Box::new(plan), ends: [nodes[n], nodes[n + 1]], owner: Party::State, lanes: 2 }, day);
        }
        let deep = (24.0 + a.people.sqrt() * 0.09).min(90.0);
        let long = (170.0 + a.people.sqrt() * 0.3).min(330.0);
        let middle = s.step(beside, deep / 2.0 + 11.0);
        let station = Ring::rectangle(middle, long, deep, along);
        return Some(Rail { lines, station, gate: s.step(beside, deep + 11.0) });
    }
    None
}

/// A bridge that a town built from one of its streets to the other bank.
fn bridge(all: &Catalogue, land: &Land, ways: &mut Ways, line: &Line, year: i32, day: Day) -> bool {
    let key = match year { ..1790 => "dirt_road", 1790..1912 => "gravel_road", _ => "paved_road" };
    let Some(kind) = all.find.way_kind.get(key).copied() else { return false };
    let k = &all.way_kinds[kind];
    let (Some(from), Some(to)) = (line.0.first().copied(), line.0.last().copied()) else { return false };
    let ask = LineAsk { shuns: Vec::new(), kind, from, via: Vec::new(), to, use_km: 1.0e6, use_m_up: 900.0, reuse: false, most: f64::INFINITY, known: [k.bridge, k.viaduct].into_iter().flatten().collect() };
    let Some(plan) = ways.find_line(land, all, &ask, &Made { facts: all, land }) else { return false };
    // One that goes round by somewhere else is no bridge.
    if plan.length_m > 1.5 * from.far(to) + 10.0 { return false; }
    let mut node = |at: Spot| match ways.act(WayAct::Node { at, what: NodeWhat::Junction }, day) { Ok(WayDone::Node(n)) => Some(n), _ => None };
    let (Some(p), Some(q)) = (node(from), node(to)) else { return false };
    ways.act(WayAct::Open { plan: Box::new(plan), ends: [p, q], owner: Party::State, lanes: 2 }, day).is_ok()
}

fn heading(from: Spot, to: Spot) -> f64 { maths::atan2(to.y as f64 - from.y as f64, to.x as f64 - from.x as f64) }

/// Bends the last stretch of a line, or its first, until it runs a given way at its end. False if that
/// would be no curve for a train, or would run through water that the line has no bridge for.
fn lead_in(land: &Land, plan: &mut ways::LinePlan, last: bool, run: f64) -> bool {
    const ROUND_M: f64 = 420.0;
    let long = plan.line.length_m();
    let Some((tip, before)) = (if last { plan.line.0.last().copied().zip(plan.line.at(long - 40.0)) } else { plan.line.0.first().copied().zip(plan.line.at(40.0)) }) else { return false };
    let own = if last { heading(before.0, tip) } else { heading(tip, before.0) };
    let turn = { let d = (own - run).rem_euclid(maths::TAU); d.min(maths::TAU - d) };
    if turn > 1.15 { return false; }
    if turn < 0.02 { return true; }
    let bend_m = (ROUND_M * turn * 1.3).clamp(80.0, long * 0.4);
    let from_m = if last { long - bend_m } else { bend_m };
    // Nothing but a bed on the land is moved.
    if plan.pieces.iter().any(|p| !matches!(p.what, PieceWhat::Level | PieceWhat::Bank | PieceWhat::Cutting) && if last { p.to_m as f64 > from_m - 20.0 } else { (p.from_m as f64) < from_m + 20.0 }) { return false; }
    let (Some((from, dir)), tip_dir) = (plan.line.at(from_m), run) else { return false };
    let (a, b) = if last { (from.step(dir, bend_m * 0.42), tip.step(tip_dir, -bend_m * 0.42)) } else { (tip.step(tip_dir, bend_m * 0.42), from.step(dir, -bend_m * 0.42)) };
    let (start, end) = if last { (from, tip) } else { (tip, from) };
    const STEPS: usize = 14;
    let curve: Vec<Spot> = (0..=STEPS).map(|k| {
        let t = k as f64 / STEPS as f64;
        let (p, q, r) = (start.toward(a, t), a.toward(b, t), b.toward(end, t));
        p.toward(q, t).toward(q.toward(r, t), t)
    }).collect();
    if curve.iter().any(|s| land.under(*s).is_none_or(|u| u.wet != Wet::Dry || u.slope > 0.1)) { return false; }
    // Heights and pieces keep their share of the way.
    let mut along = vec![0.0];
    for w in plan.line.0.windows(2) { along.push(along[along.len() - 1] + w[0].far(w[1])); }
    let level = |m: f64| {
        let i = along.partition_point(|a| *a <= m).clamp(1, along.len() - 1);
        let t = ((m - along[i - 1]) / (along[i] - along[i - 1]).max(1e-6)).clamp(0.0, 1.0);
        plan.level_m[i - 1] + (plan.level_m[i] - plan.level_m[i - 1]) * t as f32
    };
    let bent: Vec<(Spot, f32)> = curve.iter().enumerate().map(|(k, s)| { let t = k as f64 / STEPS as f64 * bend_m; (*s, level(if last { from_m + t } else { t })) }).collect();
    let kept = plan.line.0.iter().copied().zip(plan.level_m.iter().copied()).zip(&along).filter(|(_, m)| if last { **m < from_m - 1.0 } else { **m > from_m + 1.0 }).map(|x| x.0);
    let all: Vec<(Spot, f32)> = if last { kept.chain(bent).collect() } else { bent.into_iter().chain(kept).collect() };
    let now: f64 = curve.windows(2).map(|w| w[0].far(w[1])).sum();
    let moved = |m: f32| { let m = m as f64; (if last { if m <= from_m { m } else { from_m + (m - from_m) * now / bend_m } } else if m >= from_m { m + now - bend_m } else { m * now / bend_m }) as f32 };
    for p in &mut plan.pieces { (p.from_m, p.to_m) = (moved(p.from_m), moved(p.to_m)); }
    (plan.line, plan.level_m) = (Line(all.iter().map(|x| x.0).collect()), all.iter().map(|x| x.1).collect());
    plan.length_m = plan.line.length_m();
    true
}

/// The largest works near the line have a track of their own to the gate, if one can be laid there
/// between the houses.
fn sidings(all: &Catalogue, land: &Land, ways: &mut Ways, board: &Board, id: TownId, day: Day) {
    const MOST: usize = 6;
    const NEAR_M: f64 = 900.0;
    // Looked up each time, for a line that a siding has left is two from then on.
    let main = |ways: &Ways| -> Vec<LinkId> { ways.links_in(&Bounds::of(&[board.towns[id].middle]).grown(6000.0), day).into_iter().filter(|l| ways.links[*l].lanes > 1 && all.way_kinds.get(ways.links[*l].kind).is_some_and(|k| k.medium == Medium::Rail)).collect() };
    let mut works: Vec<(&WorksLine, Spot)> = board.works.iter().filter(|(_, w)| w.town == id && w.state == WorksState::Running).filter_map(|(_, w)| Some((w, land.sites.get(w.site?)?.gate))).collect();
    works.sort_by(|a, b| b.0.hands.total_cmp(&a.0.hands));
    let mut laid = 0;
    for (_, gate) in works {
        if laid >= MOST { break; }
        let near = main(ways).iter().filter_map(|l| ways.links[*l].line.nearest(gate).map(|n| (n.2, *l, n.1))).filter(|n| n.0 > 40.0 && n.0 < NEAR_M).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((far, link, along)) = near else { continue };
        let l = &ways.links[link];
        let (kind, long) = (l.kind, l.line.length_m());
        // It leaves the line well before the works, for no engine turns at a right angle.
        let from = [along - far * 1.3 - 120.0, along + far * 1.3 + 120.0].into_iter().find(|m| *m > 60.0 && *m < long - 60.0).and_then(|m| l.line.at(m)).map(|a| a.0);
        let Some(from) = from else { continue };
        let ask = LineAsk { shuns: Vec::new(), kind, from, via: Vec::new(), to: gate, use_km: 4000.0, use_m_up: 60.0, reuse: false, most: f64::INFINITY, known: Vec::new() };
        let Some(plan) = ways.find_line(land, all, &ask, &Made { facts: all, land }) else { continue };
        if plan.length_m > 4.0 * from.far(gate) { continue; }
        if !between_houses(land, &plan.line, gate, day) { continue; }
        let Ok(WayDone::Two(..) | WayDone::Node(_)) = ways.act(WayAct::Branch { link, at: from }, day) else { continue };
        let (Some(a), Ok(WayDone::Node(b))) = (ways.nodes.iter().filter(|(_, n)| n.gone.is_none()).min_by(|a, b| a.1.at.far(from).total_cmp(&b.1.at.far(from))).map(|n| n.0), ways.act(WayAct::Node { at: gate, what: NodeWhat::Junction }, day)) else { continue };
        if ways.act(WayAct::Open { plan: Box::new(plan), ends: [a, b], owner: Party::State, lanes: 1 }, day).is_ok() { laid += 1; }
    }
    eprintln!("    {laid} works have a siding");
}

/// Whether a track runs through nobody's yard and across hardly a plot. Streets it may cross.
fn between_houses(land: &Land, line: &Line, gate: Spot, day: Day) -> bool {
    const EACH_M: f64 = 10.0;
    const MOST_M: f64 = 30.0;
    let around = line.bounds().grown(150.0);
    let (sites, streets) = (land.sites_in(&around, day), land.streets_in(&around, day));
    let mut on_plots = 0.0;
    for n in 1..(line.length_m() / EACH_M) as usize {
        let Some((s, _)) = line.at(n as f64 * EACH_M) else { break };
        if s.far(gate) < 25.0 { continue; }
        if sites.iter().any(|i| { let i = &land.sites[*i]; !matches!(i.what, SiteUse::Way(_)) && i.edge.holds(s) }) { return false; }
        // In a street it is only crossing; beside one it goes through somebody's house.
        let far = |t: &StreetId| { let t = &land.streets[*t]; t.line.nearest_within(s, (t.half_m + t.deep_m) as f64).map(|n| n.2 - t.half_m as f64) };
        let near: Vec<f64> = streets.iter().filter_map(far).collect();
        if !near.is_empty() && near.iter().all(|f| *f > 6.0) { on_plots += EACH_M; }
        if on_plots > MOST_M { return false; }
    }
    true
}

/// The year in which a works was built: sometime since anybody knew how, and more of them late.
fn began(all: &Catalogue, w: &Usual, year: i32, luck: Chance) -> i32 {
    let knows = all.recipes[w.recipe].knows.iter().chain(&all.builds[w.build].knows);
    let since = knows.map(|i| all.ideas[*i].year).max().unwrap_or(1700).max(year - 130);
    year - 1 - ((year - since - 1).max(0) as f64 * luck.unit().powf(1.6)) as i32
}

#[allow(clippy::too_many_arguments)]
fn line_of(all: &Catalogue, town: TownId, w: &Usual, built: i32, year: i32, site: Option<SiteId>, firm: FirmId, chance: Chance) -> WorksLine {
    let r = &all.recipes[w.recipe];
    let own = chance.why("what stands in a yard").nth(site.map_or(0, |s| s.0 as i64));
    let power = if r.power_kwh + r.electric_kwh <= 0.0 { Power::Hands } else { match year { ..1800 => Power::Water, 1800..1915 => Power::Steam, _ => Power::Wire } };
    // Some weeks of what goes in and of what comes out.
    let heap: Vec<(GoodId, f32)> = r.takes.iter().map(|t| (t.0, t.1 * 0.6)).chain(r.makes.iter().map(|m| (m.0, m.1 * 0.4))).filter(|g| g.1 > 0.0).map(|(g, n)| (g, (n * w.runs_a_month) as f32)).collect();
    // A works that has done well has added to itself.
    let grown = built < year - 35 && own.why("built on to").happens(0.55);
    let parts = if grown { vec![(w.build, built as i16, w.size as f32 * 0.55), (w.build, (built + 20 + own.why("when").below((year - built - 20).max(1) as u64) as i32) as i16, w.size as f32 * 0.45)] } else { vec![(w.build, built as i16, w.size as f32)] };
    WorksLine {
        key: key_of("a works to look at").and(site.map_or(0, |s| s.0 as u64)).and(w.recipe.0 as u64),
        name: String::new(),
        firm,
        town,
        site,
        how_many: 1,
        makes: vec![Output { recipe: w.recipe, a_month: (w.runs_a_month * r.makes[0].1) as f32, sent: match year { ..1920 => SentBy::Cart, _ => SentBy::Lorry }, skill: 1.0 }],
        plant: Some(w.build),
        size: w.size as f32,
        state: WorksState::Running,
        since: Day::of(built, Month(0), 1),
        parts,
        walls: Vec::new(),
        hands: w.hands as f32,
        busy: 0.85,
        heap,
        power,
        lode: None,
        depth_m: 0.0,
        grade: 0.0,
        dug_t: 0.0,
        hole_m3: 0.0,
        tip_m3: 0.0,
        earns: 0.0,
        broke: Default::default(),
        own: Default::default(),
    }
}

fn keep_shop(all: &Catalogue, board: &mut Board, id: TownId, shops: f64) {
    let Some((build, _)) = all.builds.iter().find(|(_, b)| b.kind == BuildKind::Shop) else { return };
    // A shop to some eighty people, if nobody can say.
    let many = if shops.is_finite() && shops > 1.0 { shops } else { board.towns[id].people as f64 / 80.0 };
    let (Some(recipe), firm) = (all.recipes.iter().find(|(_, r)| r.plant == Some(build)).map(|r| r.0), board.firms.next_id()) else { return };
    let w = Usual { recipe, build, size: 1.0, hands: 2.0, runs_a_month: 1.0 };
    let mut line = line_of(all, id, &w, 1800, 1800, None, firm, Chance::new(1));
    line.how_many = many as u32;
    board.works.add(line);
}

/// What burns in the lamps of a year.
fn lamp(all: &Catalogue, year: i32) -> Option<GoodId> {
    let by = match year { ..1760 => return None, 1760..1822 => None, 1822..1908 => Some(Travels::Pipe), _ => Some(Travels::Wire) };
    let light = all.want("light")?;
    all.goods.iter().filter(|(_, g)| g.serves.iter().any(|s| s.0 == light)).find(|(_, g)| match by { Some(t) => g.travels == t || g.uses.iter().any(|u| all.goods[u.0].travels == t), None => g.uses.is_empty() && !matches!(g.travels, Travels::Pipe | Travels::Wire) }).map(|g| g.0)
}

/// As many cars as people had: they are counted by how many were sold.
fn drive(all: &Catalogue, board: &mut Board, id: TownId, a: &Asked) {
    let a_head = match a.year { ..1920 => 0.0, 1920..1950 => 0.04, 1950..1965 => 0.08, 1965..1990 => 0.27, _ => 0.45 };
    if a_head <= 0.0 { return; }
    let cars: Vec<WareId> = all.goods.iter().filter(|(_, g)| g.family == "vehicle" && !g.serves.is_empty() && !g.uses.is_empty() && g.lasts_years > 0.0).filter_map(|(g, _)| all.find.good_ware.get(g).copied()).collect();
    let Some(ware) = cars.last().copied() else { return };
    let Ware::Good(g) = all.wares[ware] else { return };
    let people = a.people + board.towns[id].country as f64;
    board.wares[(id, ware)].sold = Amount::from_f64(a_head * people / 12.0 / all.goods[g].lasts_years);
}

/// Traffic as such a town would draw it.
fn travel(all: &Catalogue, ways: &mut Ways, board: &Board, id: TownId, a: &Asked, day: Day) {
    let at = board.towns[id].middle;
    let rail = |l: &ways::Link| all.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Rail);
    for link in ways.links_in(&Bounds::of(&[at]).grown(20_000.0), day) {
        if ways.is_natural(link) { continue; }
        let l = &mut ways.links[link];
        // A road out of a city is one of many, and most of what passes stays in the town.
        let busy = a.people.powf(0.6);
        let (tonnes, people) = if rail(l) { (busy * 2.0, busy * 5.0) } else { (busy * 0.35, busy * 2.2) };
        (l.tonnes, l.people, l.sound) = ([tonnes as f32; 2], [people as f32; 2], 1.0);
    }
}

/// Fewer hands, larger fields and more machines on the land.
fn plough_on(board: &mut Board, year: i32) {
    let (fields, hands, machines) = (1.0 + 5.0 * ramp(year, 1935, 2000), 1.0 - 0.9 * ramp(year, 1880, 1990), ramp(year, 1915, 1965));
    for (_, t) in board.tracts.iter_mut() {
        t.field_ha *= fields as f32;
        t.hands *= hands as f32;
        t.machines = t.machines.max(machines as f32);
    }
}

/// Fields under the new streets are fields no longer.
fn town_ground(land: &mut Land, id: TownId, at: Spot, reach: f64, day: Day) {
    const EACH_M: f64 = 35.0;
    let n = (reach / EACH_M) as i32;
    let mut taken: std::collections::BTreeMap<TractId, f64> = std::collections::BTreeMap::new();
    let (x, y) = at.m();
    for j in -n..=n {
        for i in -n..=n {
            let s = Spot::from_m(x + i as f64 * EACH_M, y + j as f64 * EACH_M);
            let near = Bounds::of(&[s]).grown(80.0);
            let on = land.streets_in(&near, day).into_iter().any(|t| { let t = &land.streets[t]; t.line.nearest_within(s, (t.half_m + t.deep_m) as f64).is_some() });
            if let (true, Some(t)) = (on, land.tract_at(s)) { *taken.entry(t).or_default() += EACH_M * EACH_M; }
        }
    }
    for (tract, m2) in taken {
        let held = land.tracts[tract].held.clone();
        let open: i64 = held.iter().filter(|h| !matches!(h.what, Use::Site | Use::Way | Use::Water)).map(|h| h.m2).sum();
        for h in held.iter().filter(|h| !matches!(h.what, Use::Site | Use::Way | Use::Water | Use::Town)) {
            let part = (h.m2 as f64 * (m2 / open.max(1) as f64).min(1.0)) as i64;
            let _ = land.act(GroundAct::Turn { tract, from: (h.what, h.holder), to: (Use::Town, Party::Council(id)), m2: part }, day);
        }
    }
}
