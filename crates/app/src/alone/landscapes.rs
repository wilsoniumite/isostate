//! Twelve small landscapes, made up by hand, and a line looked for on each
//! (`comparison/ground-and-ways.md`, 4). They say only whether a sensible line is found: one
//! that goes from the one end to the other, no steeper than such a way can be, not twice
//! through one place, not through a yard or a lake, and not by the moon. What it costs there
//! is made up as well, so nothing here says anything about a region.

use super::Command;
use super::setup::work_out;
use crate::pace::now;
use base::geo::cross;
use base::*;
use facts::{Catalogue, Medium};
use land::{GroundAct, GroundDone, Holding, Houses, Land, Pond, Reach, ReachEnd, SiteUse, StreetPlan, Terrain, Tract, Use, Wet};
use planet::{LatLon, Region};
use std::sync::Arc;
use ways::{LineAsk, LinePlan, LinePrices, NodeWhat, PieceWhat, WayAct, WayDone, Ways};

pub(crate) const LINES: Command = Command {
    name: "lines",
    short: "looks for a line on thirteen small made-up landscapes",
    help: "
iso-run lines: lays a road, a railway or a canal over thirteen small landscapes made up by hand: a
flat field, a hill, a lake, a yard in the way and so on. Prints how long each line is, what is
on it and how long the looking took, and whether it is a sensible one.

  iso-run lines
  iso-run lines --only yard       those with this word in their name
  iso-run lines --draw            and a map of each, in letters

  --facts FOLDER      reads the facts there, and not those the program carries
",
    run: |args| {
        let only = args.text("only")?;
        let draw = args.flag("draw");
        let facts = Arc::new(work_out(args)?.catalogue);
        args.done()?;
        let mut wrong = 0;
        for (name, _) in LANDSCAPES.iter().filter(|l| only.as_ref().is_none_or(|o| l.0.contains(o.as_str()))) {
            let seen = look_at(name, &facts, draw);
            println!("{name}");
            for line in &seen.told { println!("    {line}"); }
            for fault in &seen.faults { println!("    NOT SENSIBLE: {fault}"); }
            wrong += usize::from(!seen.faults.is_empty());
        }
        if wrong > 0 { return Err(format!("on {wrong} of them no sensible line was found")); }
        Ok(())
    },
};

/// What came of one landscape.
pub(crate) struct Seen { pub told: Vec<String>, pub faults: Vec<String> }

type Trial = fn(&mut Ground) -> Result<(), String>;

pub(crate) static LANDSCAPES: [(&str, Trial); 13] = [
    ("a flat field", flat),
    ("a hill, for a quiet road and a busy one", hill),
    ("a slope of one in four, for carts", steep),
    ("a slope twice too steep for a railway", railway_up),
    ("a lake in the way", lake),
    ("a river that winds three times across the line", river),
    ("an old road that is to be made better", old_road),
    ("a canal over a small rise", canal),
    ("a canal up a steep bank", canal_up),
    ("a yard in the way", yard),
    ("a town on a hill", town_on_hill),
    ("a pit on a hill, up which wagons go on a rope", pit_on_hill),
    ("a road and a railway that are given up, and rails laid again", dead_line),
];

/// Lays a landscape out and looks for its lines. Where none is found, that is a fault too.
pub(crate) fn look_at(name: &str, facts: &Arc<Catalogue>, draw: bool) -> Seen {
    let Some((_, trial)) = LANDSCAPES.iter().find(|l| l.0 == name) else {
        return Seen { told: Vec::new(), faults: vec![format!("there is no landscape {name}")] };
    };
    let mut ground = Ground { facts: facts.clone(), land: Land::default(), ways: Ways::default(), told: Vec::new(), faults: Vec::new(), draw };
    if let Err(why) = trial(&mut ground) { ground.faults.push(why); }
    Seen { told: ground.told, faults: ground.faults }
}

// ---------------------------------------------------------------- the thirteen

fn flat(g: &mut Ground) -> Result<(), String> {
    g.lie(&|_, _| 20.0);
    let p = g.line("a made road", "gravel_road", (-4000.0, 0.0), (4000.0, 0.0), QUIET, 1.01)?;
    g.want(p.work.cut_m3.iter().map(|c| c.1).sum::<f64>() < p.length_m, "it digs in a flat field");
    Ok(())
}

/// A round hill of 150 metres and three kilometres across.
fn hill(g: &mut Ground) -> Result<(), String> {
    g.lie(&|x, y| 20.0 + 150.0 * bump(x, y, 1500.0));
    let quiet = g.line("a quiet road", "gravel_road", (-3500.0, 0.0), (3500.0, 0.0), QUIET, 1.5)?;
    let busy = g.line("a busy road", "gravel_road", (-3500.0, 0.0), (3500.0, 0.0), BUSY, 1.5)?;
    g.want(quiet.guess <= busy.guess * 1.001, "the quiet road costs more to build than the busy one");
    Ok(())
}

/// Two kilometres up at one in four: 500 metres of climbing, which at one in seven takes three
/// kilometres and a half.
fn steep(g: &mut Ground) -> Result<(), String> {
    g.lie(&|x, _| 20.0 + 0.25 * (x + 1000.0).clamp(0.0, 2000.0));
    g.line("a cart road", "dirt_road", (-1500.0, 0.0), (1500.0, 0.0), QUIET, 2.5)?;
    Ok(())
}

fn railway_up(g: &mut Ground) -> Result<(), String> {
    g.lie(&|x, _| 20.0 + 0.05 * (x + 2500.0).clamp(0.0, 5000.0));
    g.line("a railway", "railway", (-4500.0, 0.0), (4500.0, 0.0), BUSY, 3.0)?;
    Ok(())
}

fn lake(g: &mut Ground) -> Result<(), String> {
    // Three kilometres across and up to twenty metres deep.
    let edge = Ring((0..48).map(|n| Spot::default().step(n as f64 * std::f64::consts::TAU / 48.0, 1500.0)).collect());
    g.land.lakes.add(Pond { key: Key(1), edge, level_m: 20.0, salt: false, dam: None, since: LONG_AGO });
    g.lie_wet(&|x, y| { let r = (x * x + y * y).sqrt(); if r < 1500.0 { 20.0 - 20.0 * (1.0 - r / 1500.0) } else { 20.5 + (r - 1500.0) / 400.0 } }, &|x, y| if x * x + y * y < 1500.0 * 1500.0 { Wet::Lake(LakeId(0)) } else { Wet::Dry });
    g.line("a made road", "gravel_road", (-3000.0, 200.0), (3000.0, 200.0), QUIET, 1.6)?;
    g.line("a railway", "railway", (-3000.0, 200.0), (3000.0, 200.0), BUSY, 1.8)?;
    Ok(())
}

fn river(g: &mut Ground) -> Result<(), String> {
    // It comes from the north, swings right across the straight line twice and goes on south.
    let line = Line(vec![m(-800.0, 7000.0), m(-900.0, 1500.0), m(-700.0, -900.0), m(-200.0, -1000.0), m(0.0, 0.0), m(200.0, 1000.0), m(700.0, 900.0), m(900.0, -1500.0), m(800.0, -7000.0)]);
    g.land.reaches.add(Reach { key: Key(2), line, down: None, ends: ReachEnd::LeavesRegion, flow: [20.0; 12], wide_m: 25.0, deep_m: 2.0, fall_m: 5.0, tidal: false, salt: false });
    g.lie(&|_, _| 20.0);
    let p = g.line("a made road", "gravel_road", (-3000.0, 0.0), (3000.0, 0.0), QUIET, 1.8)?;
    let course = &g.land.reaches[ReachId(0)].line.0;
    let over = p.line.0.windows(2).map(|a| course.windows(2).filter(|b| cross(a[0], a[1], b[0], b[1])).count()).sum::<usize>();
    let built = p.pieces.iter().filter(|q| matches!(q.what, PieceWhat::Bridge | PieceWhat::Viaduct | PieceWhat::Ford | PieceWhat::Ferry)).count();
    g.told.push(format!("it meets the river {over} times"));
    g.want(p.climb_m[0] < 5.0, "it goes up and down in flat country");
    g.want(over == 1, "it goes over the river more often than it must");
    g.want(built >= 1, "nothing carries it over the river");
    // Whatever is laid on the course of an old way comes over the river too: where that has a bridge by that bridge, though its line is dead, and else as anything would.
    for (y, old, has, new, dead) in [(3000.0, "dirt_road", PieceWhat::Ferry, "gravel_road", false), (-3000.0, "dirt_road", PieceWhat::Bridge, "gravel_road", false), (-5000.0, "railway", PieceWhat::Bridge, "railway", true)] {
        let (from, to) = ((-3000.0, y), (3000.0, y + 700.0));
        let mut p = g.line("an old way", old, from, to, QUIET, 1.8)?;
        // A boat goes from bank to bank, and a bridge five metres further on either side.
        if has == PieceWhat::Ferry { for q in p.pieces.iter_mut().filter(|q| q.what == PieceWhat::Bridge) { (q.what, q.from_m, q.to_m, q.high_m) = (has, q.from_m + 5.0, q.to_m - 5.0, 2.0); } }
        let first = g.ways.links.len();
        g.open(p, from, to)?;
        if dead { for link in g.ways.links.ids().skip(first).collect::<Vec<_>>() { g.ways.act(WayAct::Leave { link }, LONG_AGO).map_err(|e| format!("it could not be left: {e:?}"))?; } }
        let ask = g.ask(new, from, to, QUIET, true)?;
        let p = g.look_for("a new one on it", &ask, 1.8)?;
        let first = g.ways.links.len();
        g.open(p, from, to)?;
        let over: Vec<PieceWhat> = g.ways.links.rows()[first..].iter().filter(|l| l.closed.is_none()).flat_map(|l| &l.pieces).map(|q| q.what).filter(|q| matches!(q, PieceWhat::Bridge | PieceWhat::Ford | PieceWhat::Ferry)).collect();
        g.told.push(format!("the old {old} had a {has:?} there, and the new {new} has {over:?}"));
        g.want(over.len() == 1 && (has != PieceWhat::Bridge || over[0] == has), &format!("the {new} that was laid on the old {old} goes through the river as if it were dry land"));
    }
    Ok(())
}

/// A track that goes round about, and the same as a made road.
fn old_road(g: &mut Ground) -> Result<(), String> {
    g.lie(&|x, y| 20.0 + 60.0 * bump(x, y, 1200.0));
    let (from, to) = ((-3500.0, 0.0), (3500.0, 0.0));
    let track = g.line("a track", "dirt_road", from, to, QUIET, 1.4)?;
    let old = track.line.clone();
    g.open(track, from, to)?;
    let ask = g.ask("gravel_road", from, to, QUIET, true)?;
    let p = g.look_for("a made road on it", &ask, 1.4)?;
    let on: f64 = p.line.0.windows(2).filter(|w| old.nearest(w[0]).is_some_and(|n| n.2 <= 12.0)).map(|w| w[0].far(w[1])).sum();
    g.told.push(format!("{:.0} in a hundred of it lie on the old one", 100.0 * on / p.length_m));
    g.want(on >= 0.6 * p.length_m, "it leaves the old road for most of the way");
    // The same again finds that nothing is left to build.
    g.open(p, from, to)?;
    let again = g.ways.find_line(&g.land, &g.facts, &ask, &Made { facts: &g.facts, land: &g.land });
    g.want(again.as_ref().is_none_or(|p| p.length_m < 100.0), "asked again, it would build the same road beside itself");
    Ok(())
}

fn canal(g: &mut Ground) -> Result<(), String> {
    g.lie(&|x, _| 20.0 + 6.0 * (1.0 - (x / 1000.0) * (x / 1000.0)).max(0.0));
    let p = g.line("a canal", "canal", (-3000.0, 0.0), (3000.0, 0.0), BUSY, 1.5)?;
    // Its bed is a metre and a half deep and wider than a road. Half of it is dug on the level, and the rest stands between its banks.
    let dug = p.work.cut_m3.iter().map(|c| c.1).sum::<f64>() / p.length_m;
    g.told.push(format!("{dug:.0} cubic metres are dug for each metre of it"));
    g.want((5.0..60.0).contains(&dug), "nobody digs its bed, or digs far too much");
    Ok(())
}

/// Up a bank of one in twelve, sixty metres high, one lock follows the other, as at Bingley.
fn canal_up(g: &mut Ground) -> Result<(), String> {
    g.lie(&|x, _| 20.0 + (x + 360.0).clamp(0.0, 720.0) / 12.0);
    let up = g.line("a canal up a steep bank", "canal", (-3000.0, 0.0), (3000.0, 0.0), BUSY, 1.5)?;
    g.want(up.pieces.iter().any(|p| p.what == PieceWhat::Lock), "it climbs without a lock");
    Ok(())
}

fn yard(g: &mut Ground) -> Result<(), String> {
    g.lie(&|_, _| 20.0);
    let edge = Ring::rectangle(m(0.0, 0.0), 300.0, 200.0, 0.0);
    g.land
        .act(GroundAct::Take { holder: Party::State, what: SiteUse::Works, edge: edge.clone(), gate: m(0.0, -100.0), level_m: 20.0, town: None }, LONG_AGO)
        .map_err(|e| format!("the yard could not be laid out: {e:?}"))?;
    for (name, kind, use_) in [("a made road", "gravel_road", QUIET), ("a railway", "railway", BUSY)] {
        let p = g.line(name, kind, (-2500.0, 10.0), (2500.0, 10.0), use_, 1.2)?;
        g.want(p.climb_m[0] < 1.0, "it goes up and down in flat country");
        // Half its width and a margin has to lie between, or nobody can stake it out.
        let wide = g.facts.way_kinds[p.kind].wide_m;
        g.want(!p.line.strip(wide).overlaps(&edge), "it takes ground of the yard");
    }
    Ok(())
}

/// A street along the top of a hill, full of houses. The line has to end at its near end.
fn town_on_hill(g: &mut Ground) -> Result<(), String> {
    g.lie(&|x, y| 20.0 + 60.0 * bump(x, y, 900.0));
    let line = Line(vec![m(-150.0, 0.0), m(0.0, 20.0), m(150.0, 0.0)]);
    let street = match g.land.act(GroundAct::LayStreet { town: TownId(0), line, plan: StreetPlan::Lane, half_m: 4.0, deep_m: 36.0 }, LONG_AGO) {
        Ok(GroundDone::Street(id)) => id,
        other => return Err(format!("the street could not be laid: {other:?}")),
    };
    let house = g.facts.builds.iter().find(|(_, b)| b.rooms > 0.0).map(|(id, _)| id).ok_or("there is no house among the facts")?;
    let houses = Houses { build: house, material: None, built: 1700, storeys: 2, count: 30, empty: 0, own: 0, owner: Party::State, worn: [0; 2] };
    g.land.act(GroundAct::House { street, houses }, LONG_AGO).map_err(|e| format!("no house could be built: {e:?}"))?;
    g.line("a made road", "gravel_road", (-4000.0, -1500.0), (-150.0, 0.0), QUIET, 1.5)?;
    Ok(())
}

/// High ground 150 metres above the plain, with a slope of one in five before it. A train would have to
/// begin to climb six kilometres before it.
fn pit_on_hill(g: &mut Ground) -> Result<(), String> {
    g.lie(&|x, _| 20.0 + 0.2 * (x - 2500.0).clamp(0.0, 750.0));
    for (name, from, to) in [("a branch to the pit", (-4000.0, 0.0), (3400.0, 0.0)), ("the same from its other end", (3400.0, 0.0), (-4000.0, 0.0))] {
        let p = g.line(name, "railway", from, to, BUSY, 1.4)?;
        let ropes: Vec<_> = p.pieces.iter().filter(|q| q.what == PieceWhat::Rope).collect();
        g.want(ropes.len() == 1 && (40.0..170.0).contains(&ropes[0].high_m), "no wagon goes up on a rope");
        g.want(ropes.first().is_none_or(|r| if from.0 < 0.0 { r.to_m as f64 > p.length_m - 1.0 } else { r.from_m < 1.0 }), "the rope does not end at the pit");
    }
    // Over flat country nobody builds an engine house.
    let p = g.line("a railway over the plain", "railway", (-6000.0, 2000.0), (1500.0, 1000.0), BUSY, 1.1)?;
    g.want(p.pieces.iter().all(|q| q.what != PieceWhat::Rope), "wagons go on a rope in flat country");
    // When the pit is given up its line becomes a path, and nobody waits for an engine on a path.
    let (from, to) = ((-4000.0, 0.0), (3400.0, 0.0));
    let p = g.line("the branch once more", "railway", from, to, BUSY, 1.4)?;
    // Another line along the side of the hill meets the slope halfway up and at its height, and no train
    // turns off there.
    let (a, b) = ((3000.0, -2500.0), (3000.0, 2500.0));
    let along = LinePlan { line: Line(vec![m(a.0, a.1), m(b.0, b.1)]), level_m: vec![120.0; 2], pieces: Vec::new(), length_m: 5000.0, climb_m: [0.0; 2], on: Vec::new(), ..p.clone() };
    g.open(p, from, to)?;
    g.open(along, a, b)?;
    let ropes = g.ways.links.iter().flat_map(|(_, l)| &l.pieces).filter(|q| q.what == PieceWhat::Rope).count();
    g.want(ropes == 1, "a line that crosses the rope has cut it in two");
    let rails: Vec<LinkId> = g.ways.links.ids().collect();
    for link in rails { g.ways.act(WayAct::Leave { link }, LONG_AGO + 1).map_err(|e| format!("it could not be left: {e:?}"))?; }
    let path: Vec<&ways::Link> = g.ways.links.iter().map(|l| l.1).filter(|l| l.closed.is_none()).collect();
    let (any, roped) = (!path.is_empty(), path.iter().any(|l| l.pieces.iter().any(|q| q.what == PieceWhat::Rope)));
    g.want(any && !roped, "whoever walks along the dead line waits for the engine of the rope");
    Ok(())
}

/// People walk along a dead line for as long as there are any, and rails lie on its bed again when somebody
/// lays them. Along a dead road they walk too, and carts go there as they did before anybody made it.
fn dead_line(g: &mut Ground) -> Result<(), String> {
    g.lie(&|x, y| 20.0 + 25.0 * bump(x, y, 1500.0));
    let (from, to) = ((-4000.0, 0.0), (4000.0, 0.0));
    let mut day = LONG_AGO + 1;
    left_alone(g, &mut day, "a made road", ["gravel_road", "dirt_road"], from, to)?;
    let bed = left_alone(g, &mut day, "a railway", ["railway", "path"], from, to)?;
    let ask = g.ask("railway", from, to, BUSY, true)?;
    let again = g.look_for("a railway again", &ask, 1.3)?;
    let on: f64 = again.line.0.windows(2).filter(|w| bed.nearest(w[0]).is_some_and(|n| n.2 <= 12.0)).map(|w| w[0].far(w[1])).sum();
    g.told.push(format!("{:.0} in a hundred of it lie on the old bed", 100.0 * on / again.length_m));
    g.want(on >= 0.8 * again.length_m, "it does not use the old bed");
    Ok(())
}

/// Lays such a line and gives it up. What it leaves behind has to be there while somebody goes on it, and no longer. Gives its course.
fn left_alone(g: &mut Ground, day: &mut Day, name: &str, [kind, leaves]: [&str; 2], from: (f64, f64), to: (f64, f64)) -> Result<Line, String> {
    let p = g.line(name, kind, from, to, BUSY, 1.3)?;
    let bed = p.line.clone();
    let first = g.ways.links.len();
    g.open(p, from, to)?;
    let of_it: Vec<LinkId> = g.ways.links.ids().skip(first).collect();
    for link in &of_it { g.ways.act(WayAct::Leave { link: *link }, *day).map_err(|e| format!("{name} could not be left: {e:?}"))?; }
    let standing = |g: &Ground| -> Vec<LinkId> { g.ways.links.iter().filter(|(_, l)| l.closed.is_none()).map(|l| l.0).collect() };
    let track = standing(g);
    let long: f64 = track.iter().map(|l| g.ways.links[*l].length_m).sum();
    g.told.push(format!("{long:.0} m of {leaves} are left of it"));
    g.want(of_it.iter().all(|l| g.ways.links[*l].closed.is_some()), &format!("it is still {name}"));
    g.want((long - bed.length_m()).abs() < 50.0 && track.iter().all(|l| g.facts.find.way_kind.get(leaves) == Some(&g.ways.links[*l].kind)), &format!("no {leaves} lies where {name} was"));
    // Twenty people a day keep it open for ten years, and in another twenty without them it grows over.
    for (walks, weeks) in [(true, 520), (false, 1040)] {
        for _ in 0..weeks {
            *day = *day + 7;
            if walks { for l in &track { let _ = g.ways.act(WayAct::Pass { link: *l, forth: true, tonnes: 0.0, people: 140.0, near: true }, *day); } }
            let _ = g.ways.act(WayAct::Weather { days: 7 }, *day);
        }
        g.want(standing(g).is_empty() != walks, &format!("{leaves}: {}", if walks { "people walk on it and it has grown over" } else { "nobody walks on it and it is still there" }));
    }
    Ok(bed)
}

// ---------------------------------------------------------------- made-up ground

const LONG_AGO: Day = Day(-100_000);
/// From the middle to the edge of the region, and how far the surface goes on beyond.
const HALF_M: f64 = 7000.0;
const BEYOND_M: f64 = 1000.0;
/// Metres between two points of the surface.
const NET_M: f64 = 100.0;

/// Pounds that a kilometre and a metre up are worth over the life of a way: some carts a day,
/// and a hundred waggons.
const QUIET: (f64, f64) = (300.0, 15.0);
const BUSY: (f64, f64) = (20_000.0, 1_500.0);

fn m(x: f64, y: f64) -> Spot { Spot::from_m(x, y) }

/// A round hill: 1 in the middle, 0 from so far away on, smooth at both.
fn bump(x: f64, y: f64, wide: f64) -> f64 {
    let r = ((x * x + y * y).sqrt() / wide).min(1.0);
    0.5 + 0.5 * maths::cos(r * std::f64::consts::PI)
}

/// Every ten metres along a line.
fn stations(line: &Line) -> Vec<Spot> { (0..=(line.length_m() / 10.0) as usize).filter_map(|n| line.at(n as f64 * 10.0)).map(|s| s.0).collect() }

pub(crate) struct Ground { facts: Arc<Catalogue>, land: Land, ways: Ways, told: Vec<String>, faults: Vec<String>, draw: bool }

impl Ground {
    fn lie(&mut self, high: &dyn Fn(f64, f64) -> f64) { self.lie_wet(high, &|_, _| Wet::Dry) }

    /// Lays the surface: a net of squares, each cut in two. One tract holds all of it.
    fn lie_wet(&mut self, high: &dyn Fn(f64, f64) -> f64, wet: &dyn Fn(f64, f64) -> Wet) {
        let far = HALF_M + BEYOND_M;
        let n = (2.0 * far / NET_M) as usize + 1;
        let mut t = Terrain::default();
        for y in 0..n {
            for x in 0..n {
                let (x, y) = (x as f64 * NET_M - far, y as f64 * NET_M - far);
                t.points.push(m(x, y));
                t.height_m.push(high(x, y) as f32);
                t.water.push(wet(x, y));
            }
        }
        let many = t.points.len();
        t.rock = vec![RockId(0); many];
        t.cover_m = vec![2.0; many];
        t.soil = vec![128; many];
        t.damp = vec![60; many];
        for y in 0..n - 1 {
            for x in 0..n - 1 {
                let a = (y * n + x) as u32;
                let (b, c, d) = (a + 1, a + n as u32, a + n as u32 + 1);
                for corners in [[a, b, d], [a, d, c]] {
                    let inside = corners.iter().all(|c| { let (x, y) = t.points[*c as usize].m(); x.abs() <= HALF_M && y.abs() <= HALF_M });
                    t.triangles.push(corners);
                    t.tract.push(if inside { TractId(0) } else { Terrain::NOWHERE });
                }
            }
        }
        let edge = Ring(vec![m(-HALF_M, -HALF_M), m(HALF_M, -HALF_M), m(HALF_M, HALF_M), m(-HALF_M, HALF_M)]);
        let area = edge.area_m2() as i64;
        self.land.region = Region { middle: LatLon { lat: 0.0, lon: 0.0 }, outline: edge.clone() };
        self.land.radius_km = 1000.0;
        self.land.terrain = Arc::new(t);
        self.land.tracts.add(Tract {
            key: Key(3),
            edge,
            area_m2: area,
            middle: m(0.0, 0.0),
            beside: Vec::new(),
            rock: RockId(0),
            soil: 0.5,
            slope: 0.0,
            height_m: 20.0,
            wet: 0.2,
            warmth_c: [10.0; 12],
            rain_mm: [60.0; 12],
            river: None,
            by_sea: false,
            old_land: 0,
            held: vec![Holding { what: Use::Wild, m2: area, holder: Party::Nobody, since: LONG_AGO }],
            homes: Vec::new(),
            from: None,
            since: LONG_AGO,
            into: Vec::new(),
        });
        self.land.wake();
        self.ways = Ways::from_water(&self.land, &self.facts);
    }

    fn ask(&self, kind: &str, from: (f64, f64), to: (f64, f64), use_: (f64, f64), reuse: bool) -> Result<LineAsk, String> {
        let kind = *self.facts.find.way_kind.get(kind).ok_or_else(|| format!("there is no way of the kind {kind}"))?;
        let k = &self.facts.way_kinds[kind];
        let known = [k.bridge, k.viaduct, k.tunnel, k.lock, k.ferry, k.rope].into_iter().flatten().collect();
        Ok(LineAsk { rough: false, shuns: Vec::new(), kind, from: m(from.0, from.1), via: Vec::new(), to: m(to.0, to.1), use_km: use_.0, use_m_up: use_.1, reuse, most: f64::INFINITY, known })
    }

    /// Looks for a new line and sees whether it is a sensible one, at the most so many times
    /// as long as the straight one.
    fn line(&mut self, name: &str, kind: &str, from: (f64, f64), to: (f64, f64), use_: (f64, f64), longer: f64) -> Result<LinePlan, String> {
        let ask = self.ask(kind, from, to, use_, false)?;
        self.look_for(name, &ask, longer)
    }

    fn look_for(&mut self, name: &str, ask: &LineAsk, longer: f64) -> Result<LinePlan, String> {
        let begun = now();
        let plan = self.ways.find_line(&self.land, &self.facts, ask, &Made { facts: &self.facts, land: &self.land });
        let took = begun.elapsed().as_secs_f64() * 1000.0;
        let plan = plan.ok_or_else(|| format!("no line was found for {name}, after {took:.0} ms"))?;
        let mut on: Vec<String> = Vec::new();
        for what in [PieceWhat::Cutting, PieceWhat::Bank, PieceWhat::Bridge, PieceWhat::Viaduct, PieceWhat::Tunnel, PieceWhat::Lock, PieceWhat::Ford, PieceWhat::Ferry, PieceWhat::Rope] {
            let (many, long) = plan.pieces.iter().filter(|p| p.what == what).fold((0, 0.0), |(n, l), p| (n + 1, l + p.to_m - p.from_m));
            if many > 0 { on.push(format!("{many} {what:?} {long:.0} m")); }
        }
        let steepest = steepest(&plan);
        self.told.push(format!("{name}: {:.0} m for {:.0}, up {:.0} and down {:.0}, one in {:.0} at the steepest; {}; {took:.0} ms", plan.length_m, ask.from.far(ask.to), plan.climb_m[0], plan.climb_m[1], 1.0 / steepest.max(1e-6), if on.is_empty() { "all on the level ground".to_string() } else { on.join(", ") }));
        self.judge(name, ask, &plan, longer, steepest);
        if self.draw {
            self.told.push(self.map(&plan.line));
            self.told.push(self.profile(&plan));
        }
        Ok(plan)
    }

    fn judge(&mut self, name: &str, ask: &LineAsk, plan: &LinePlan, longer: f64, steepest: f64) {
        let kind = self.facts.way_kinds[ask.kind].clone();
        let line = &plan.line.0;
        let mut wrong = Vec::new();
        let mut want = |holds: bool, what: String| if !holds { wrong.push(format!("{name}: {what}")) };
        want(line.len() >= 2 && line.len() == plan.level_m.len(), format!("{} spots and {} heights", line.len(), plan.level_m.len()));
        want(plan.level_m.iter().all(|z| z.is_finite()) && plan.guess.is_finite() && plan.guess > 0.0, "a number in it is none".to_string());
        // With an old way to go on, it may stop where it meets that.
        if let (Some(a), Some(b), false) = (line.first(), line.last(), ask.reuse) {
            want(a.far(ask.from) < 1.0 && b.far(ask.to) < 1.0, format!("it begins {:.0} m and ends {:.0} m from where it should", a.far(ask.from), b.far(ask.to)));
        }
        want((plan.length_m - plan.line.length_m()).abs() < 0.01 * plan.length_m + 5.0, format!("it says {:.0} m and is {:.0} m long", plan.length_m, plan.line.length_m()));
        want(plan.length_m <= longer * ask.from.far(ask.to), format!("{:.0} m is no sensible way over {:.0} m", plan.length_m, ask.from.far(ask.to)));
        // A canal climbs in its locks and nowhere else.
        let may = if kind.medium == Medium::Canal { 1.0 } else { kind.steepest };
        want(steepest <= may * 1.03 + 0.002, format!("it climbs one in {:.1}, and such a way can one in {:.1}", 1.0 / steepest, 1.0 / may));
        let twice = (0..line.len().saturating_sub(1)).find_map(|i| (i + 2..line.len() - 1).find(|j| cross(line[i], line[i + 1], line[*j], line[*j + 1])).map(|j| (i, j)));
        want(twice.is_none(), format!("it goes twice through one place: {}", twice.map_or(String::new(), |(i, j)| format!("spots {i} and {j} of {}, {:?} {:?} and {:?} {:?}", line.len(), line[i].m(), line[i + 1].m(), line[j].m(), line[j + 1].m()))));
        let mut along = plan.pieces.iter().map(|p| (p.from_m, p.to_m)).collect::<Vec<_>>();
        along.sort_by(|a, b| a.0.total_cmp(&b.0));
        want(along.windows(2).all(|w| w[1].0 >= w[0].1 - 1.0), "two of its pieces lie on each other".to_string());
        want(along.iter().all(|p| p.0 >= -1.0 && p.1 as f64 <= plan.length_m + 1.0 && p.1 >= p.0), "a piece of it lies beyond its end".to_string());
        for (n, s) in stations(&plan.line).iter().enumerate() {
            // A bank may cut off a corner where one could wade.
            if !self.land.lakes.iter().any(|(_, l)| l.edge.holds(*s) && self.land.height(*s) < l.level_m - 1.0) { continue; }
            let at = n as f32 * 10.0;
            let held = plan.pieces.iter().any(|p| p.from_m <= at + 10.0 && p.to_m >= at - 10.0 && matches!(p.what, PieceWhat::Bridge | PieceWhat::Viaduct | PieceWhat::Tunnel | PieceWhat::Ferry));
            if !held { want(false, "it lies in the lake".to_string()); break; }
        }
        self.faults.append(&mut wrong);
    }

    fn want(&mut self, holds: bool, what: &str) { if !holds { self.faults.push(what.to_string()); } }

    /// Lays a plan down as a way that stands.
    fn open(&mut self, plan: LinePlan, from: (f64, f64), to: (f64, f64)) -> Result<(), String> {
        let mut node = |at: (f64, f64)| match self.ways.act(WayAct::Node { at: m(at.0, at.1), what: NodeWhat::Junction }, LONG_AGO) {
            Ok(WayDone::Node(id)) => Ok(id),
            other => Err(format!("no end for the way: {other:?}")),
        };
        let ends = [node(from)?, node(to)?];
        self.ways.act(WayAct::Open { plan: Box::new(plan), ends, owner: Party::State, lanes: 1 }, LONG_AGO).map(|_| ()).map_err(|e| format!("the way could not be opened: {e:?}"))
    }

    /// A line on its ground, in letters: `#` the line, `~` water, `@` walls, and digits
    /// for the height in tens of metres.
    fn map(&self, line: &Line) -> String {
        const WIDE: i32 = 100;
        const TALL: i32 = 36;
        let b = line.bounds().grown(400.0);
        let (lo, hi) = (b.lo.m(), b.hi.m());
        let scale = ((hi.0 - lo.0) / WIDE as f64).max((hi.1 - lo.1) / (2 * TALL) as f64);
        let mut text = "\n".to_string();
        for row in (0..TALL).rev() {
            let y = (lo.1 + hi.1) / 2.0 + (row - TALL / 2) as f64 * 2.0 * scale;
            text.push_str("      ");
            for column in 0..WIDE {
                let x = (lo.0 + hi.0) / 2.0 + (column - WIDE / 2) as f64 * scale;
                let at = m(x, y);
                let close = |l: &Line| l.nearest(at).is_some_and(|n| (n.0.m().0 - x).abs() <= scale / 2.0 && (n.0.m().1 - y).abs() <= scale);
                let round = base::geo::Bounds::of(&[at]);
                text.push(if close(line) { '#' }
                    else if self.land.sites_in(&round, Day(0)).iter().any(|s| self.land.sites[*s].edge.holds(at)) || self.land.streets.iter().any(|(_, s)| close(&s.line)) { '@' }
                    else if self.land.lakes.iter().any(|(_, l)| l.edge.holds(at)) || self.land.reaches.iter().any(|(_, r)| close(&r.line)) { '~' }
                    else { char::from_digit(((self.land.height(at) / 10.0) as u32).min(35), 36).unwrap_or('.') });
            }
            text.push('\n');
        }
        text
    }
}

impl Ground {
    /// Where the line lies more than a metre above or below the ground: along, off, and on what.
    fn profile(&self, plan: &LinePlan) -> String {
        let mut text = "off the ground:".to_string();
        let mut along = 0.0;
        for (n, s) in plan.line.0.iter().enumerate() {
            if n > 0 { along += plan.line.0[n - 1].far(*s); }
            let off = plan.level_m[n] - self.land.height(*s);
            let on = plan.pieces.iter().find(|p| p.from_m <= along as f32 && along as f32 <= p.to_m).map(|p| p.what);
            if off.abs() > 1.0 { text.push_str(&format!(" {along:.0} m {off:+.1} {on:?},")); }
        }
        text
    }
}

/// The steepest stretch of a line over at least twenty metres of it, but for slopes with a rope.
fn steepest(plan: &LinePlan) -> f64 {
    let mut along = vec![0.0f64];
    for w in plan.line.0.windows(2) { along.push(along[along.len() - 1] + w[0].far(w[1])); }
    let mut most = 0.0f64;
    let mut from = 0;
    for to in 1..along.len().min(plan.level_m.len()) {
        while along[to] - along[from + 1] >= 20.0 { from += 1; }
        let far = along[to] - along[from];
        let middle = ((along[to] + along[from]) / 2.0) as f32;
        if plan.pieces.iter().any(|p| p.what == PieceWhat::Rope && p.from_m - 20.0 <= middle && middle <= p.to_m + 20.0) { continue; }
        if far >= 20.0 { most = most.max((plan.level_m[to] - plan.level_m[from]).abs() as f64 / far); }
    }
    most
}

/// What things cost here, in pounds of about 1800 at two pence and a half for an hour. Made up:
/// only their order matters.
pub(super) struct Made<'a> { pub facts: &'a Catalogue, pub land: &'a Land }

/// The land as it is by now, whenever that is.
const NOW: Day = Day(i32::MAX);

impl LinePrices for Made<'_> {
    fn dig(&self, rock: RockId) -> f64 { 0.01 * (self.facts.rocks[rock].dig_hours_m3 + 0.5) }
    fn fill(&self) -> f64 { 0.012 }
    fn metre(&self, kind: WayKindId) -> f64 {
        let k = &self.facts.way_kinds[kind];
        match k.medium {
            Medium::Road if k.worn => 0.02,
            Medium::Road => 1.0,
            Medium::Rail => 8.0,
            _ => 4.0,
        }
    }
    fn crossing(&self, build: BuildId, high_m: f64) -> f64 {
        let is = |of: fn(&facts::WayKind) -> Option<BuildId>| self.facts.way_kinds.iter().any(|(_, k)| of(k) == Some(build));
        if is(|k| k.lock) { return 400.0 * high_m.max(1.0); }
        if is(|k| k.ferry) { return 300.0; }
        // An engine house and its engine, and so much for each metre of the slope.
        if is(|k| k.rope) { return 5000.0 + 4.0 * high_m; }
        if is(|k| k.tunnel) { return 60.0; }
        12.0 + 1.5 * high_m
    }
    fn ground(&self, at: Spot) -> Option<f64> {
        let here = base::geo::Bounds::of(&[at]);
        let walled = self.land.sites_in(&here, NOW).iter().any(|s| self.land.sites[*s].edge.holds(at));
        let lived_in = self.land.streets_in(&here.grown(30.0), NOW).iter().any(|s| self.land.streets[*s].line.nearest(at).is_some_and(|n| n.2 <= 30.0));
        (!walled && !lived_in).then_some(0.003)
    }
}
