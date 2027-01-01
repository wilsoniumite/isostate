//! What a country makes of its ways: every line that somebody thought of and what spoke
//! against it, and the life of every way that somebody laid, from the plan to the weeds.
//!
//! In a poor country nothing is laid for a century, and rightly. So one kind can be tried at a
//! time: the trial stands in for what the country lacks, the idea, the law, coin in the purses,
//! rails to be bought and something to carry, and leaves everything else to those who decide.

use super::Command;
use super::args::Args;
use super::edits::Edits;
use super::figures;
use super::names::{Plain, unknown, written};
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use crate::pace::now;
use base::*;
use board::{Board, Edit, EditWhat, Happening, ProjectState, ProjectWhat, Thing, What};
use facts::{Catalogue, Medium};
use std::collections::BTreeMap;
use world::{Carts, EndOfIt, Fair, Thought, World};

pub(crate) const WAYS: Command = Command {
    name: "ways",
    short: "which lines somebody thought of, and the life of every way that was laid",
    help: concat!(
        "
iso-run ways: lives a region and tells of its ways: what was planned, by whom and why, how the
work came on, what passed on them, what was mended, bettered and closed. At the end, every line
that somebody there would think of, with the sum and what speaks against it.

  iso-run ways --quick --number 7 --cut 120,160 --before 0 --to 1752
  iso-run ways --quick --number 7 --cut 120,160 --before 0 --trial railway --years 5

  --to YEAR           lives until the end of the year before it (default 1752)
  --years N           so many years instead
  --edits FILE        changes made on the way; `iso-run edits --help`
  --why TOWN          only what this town thinks of, all of it; without it the best of each town
  --best KIND         the best lines for a kind of way, all towns together, and how the sum was done: what it costs in
                      pounds and in hours of common work a metre, what goes there and what would. Can be given several times
  --top N             so many of them (default 10)
  --walk N            and the first N of them are walked, whoever had walked them before: what one would really come to
  --quiet             without what happens on the way
  --net               how many ways of each kind there are at first and at last, and how long
  --trial KIND        a kind of way by its name in the facts. Stands in for what the country lacks:
                      its ideas and those of what goes on it are known, the law lets somebody lay
                      it, everything can be had at what it costs, hands too, people and halls have
                      coin, and loads and travellers go every day between two towns
  --all               in a trial too, tells of ways of every kind
  --tonnes N          a day each way (default by the kind)
  --people N          a day each way
  --between A,B       the two towns (default: two large ones at a middling distance)
  --camera \"NAME WORDS\"   a picture of the last day, or with --yearly of the end of every year: a
                      name and the words of `view` from --at to --pace. Can be given several times.
                      \"--at way\" looks at the longest way that somebody laid, \"--at way:canal\" at
                      the longest of that kind and \"--at end:airway\" at where that begins
  --out FOLDER        where the pictures go (default: here)
  --stall GOOD,TOWN   what this good did at its stall there every week it met
  --draw KIND,A,B     on the last day: the line that the player would be shown between two towns, with
                      its cost and what it would be good for. Can be given several times
  --stops YEAR        from then on nothing goes there any more
",
        setup_help!()
    ),
    run,
};

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let edits = Edits::from(args)?;
    let to = args.number("to", 1752)?;
    let years: Option<i32> = args.text("years")?.map(|y| y.parse::<i32>().map_err(|e| format!("--years {y}: {e}"))).transpose()?;
    let why = args.text("why")?;
    let quiet = args.flag("quiet");
    let net = args.flag("net");
    let best = args.texts("best")?;
    let top: usize = args.number("top", 10)?;
    let walk: usize = args.number("walk", 0)?;
    let every = args.flag("all");
    let mut asked = args.text("trial")?.map(|kind| Asked::new(&setup.facts, &kind)).transpose()?;
    let (tonnes, people) = (args.numbers("tonnes")?.map(|n| n[0]), args.numbers("people")?.map(|n| n[0]));
    let between = args.text("between")?;
    let stops: Option<i32> = args.text("stops")?.map(|y| y.parse::<i32>().map_err(|e| format!("--stops {y}: {e}"))).transpose()?;
    let stall = args.text("stall")?;
    let cameras = args.texts("camera")?;
    let drawn = args.texts("draw")?;
    let out = std::path::PathBuf::from(args.text("out")?.unwrap_or_else(|| ".".to_string()));
    let yearly = args.flag("yearly");
    args.done()?;
    if let Some(a) = &mut asked {
        a.tonnes = tonnes.unwrap_or(a.tonnes);
        a.people = people.unwrap_or(a.people);
    }

    let mut world = begin(&setup)?;
    let to = years.map_or(to, |y| (world.today() + 1).year() + y);
    let b = world.land().region.outline.bounds();
    println!("The region is {:.0} by {:.0} km round {:.2},{:.2}", (b.hi.m().0 - b.lo.m().0) / 1000.0, (b.hi.m().1 - b.lo.m().1) / 1000.0, setup.region.middle.lat, setup.region.middle.lon);
    let mut trial = match asked {
        None => None,
        Some(a) => {
            let ends = match between {
                None => None,
                Some(text) => {
                    let (a, b) = text.split_once(',').ok_or("--between wants two towns with a comma between them")?;
                    let find = |n: &str| figures::town(world.board(), n.trim()).ok_or_else(|| unknown("town", n, world.board().towns_alive().map(|t| t.1.name.clone())));
                    Some([find(a)?, find(b)?])
                }
            };
            let trial = Trial::new(a, &world, ends)?;
            let [a, b] = trial.ends.map(|t| &world.board().towns[t]);
            let at = |t: &board::TownLine| { let (east, north) = t.middle.km(); format!("{} ({east:.1}, {north:.1})", t.name) };
            println!("{:.0} t and {:.0} people a day go from {} to {}, {:.0} km as the crow flies, and as many back", trial.asked.tonnes, trial.asked.people, at(a), at(b), a.middle.far(b.middle) / 1000.0);
            Some(trial)
        }
    };
    if net { lie(&world, &setup); }
    let stall = stall.map(|text| {
        let (good, town) = text.split_once(',').ok_or("--stall wants a good and a town with a comma between them")?;
        let at = figures::town(world.board(), town.trim()).ok_or_else(|| unknown("town", town, world.board().towns_alive().map(|t| t.1.name.clone())))?;
        Ok::<_, String>((at, super::names::ware(&setup.facts, good.trim())?))
    }).transpose()?;
    if let Some(at) = stall { world.listen(Some(world::Ear::new(Vec::new(), vec![at]))); }
    let mut watch = Watched { only: if every { None } else { trial.as_ref().map(|t| t.asked.kind) }, ..Watched::default() };
    let begun = now();
    let mut stopped = None;
    while world.today() + 1 < Day::of(to, Month(0), 1) {
        let day = world.today() + 1;
        if stops == Some(day.year()) && day.of_year() == 0 { if let Some(t) = &mut trial { t.stop(&setup.facts); } }
        let mut today = edits.on(day, &world);
        if let Some(t) = &mut trial { today.extend(t.morning(&mut world)); }
        match world.day(&today) {
            Ok(done) => watch.hear(&world, &setup, &done.happenings, !quiet),
            Err(why) => {
                stopped = Some(why_stopped(&why, &setup, world.board()));
                break;
            }
        }
        if let Some((town, good)) = stall { super::follow::stall(&world, &setup, town, good); }
        if yearly && world.today().is_year_end() { pictures(&world, &cameras, &out)?; }
        if world.today().is_year_end() {
            if !quiet { standing(&world, &setup); }
            if net || !quiet { ground(&world, &setup); }
            eprintln!("    {} in {:.0} s", world.today().year(), begun.elapsed().as_secs_f64());
        }
    }
    println!("\nWays that somebody laid and that lie there on {}", written(world.today()));
    standing(&world, &setup);
    if !yearly { pictures(&world, &cameras, &out)?; }
    if net { lie(&world, &setup); }
    for text in &drawn { draw(&world, &setup, text)?; }
    if !best.is_empty() {
        fires(&world, &setup);
        founded(&world, &setup);
        for kind in &best { the_best(&world, &setup, kind, top, walk)?; }
        return stopped.map_or(Ok(()), Err);
    }
    thoughts(&world, &setup, why.as_deref())?;
    quays(&world, &setup);
    trams(&world);
    println!("\nWhat the councils save for");
    for (town, what, cost, laid, since) in world.councils_save_for() { println!("  {:<16} {what}: {cost:.0} pounds, {laid:.0} laid by since {}", world.board().towns[town].name, written(since)); }
    loads(&world, &setup);
    about(&world, &setup);
    stopped.map_or(Ok(()), Err)
}

/// What goes from town to town, what it costs, and by what it goes.
fn loads(world: &World, setup: &Setup) {
    let board = world.board();
    println!("\nWhat went from town to town in the last month, and what a tonne costs on the way with its tolls; and who went, and what that costs him with his hours");
    println!("{:<16}{:<16}{:>12}{:>9}{:>8}  {:<58}{:>10}{:>9}  by", "from", "to", "t a month", "pounds", "km", "by", "people", "pounds");
    for (a, from) in board.towns_alive() {
        for (b, to) in board.towns_alive().filter(|t| t.0 != a) {
            let Some(route) = board.routes.get(a).and_then(|r| r.loads.get(b)).and_then(Option::as_ref) else { continue };
            let tonnes: f64 = board.flows.iter().filter(|f| f.from == a && f.to == b).map(|f| f.a_month.to_f64().0 * setup.facts.goods[f.good].weight_t).sum::<f64>().max(0.0);
            let by = |route: &ways::Route| {
                let mut by: Vec<(WayKindId, f64)> = Vec::new();
                for l in route.links.iter().filter_map(|l| world.ways().links.get(l.0)) {
                    match by.iter_mut().find(|k| k.0 == l.kind) { Some(k) => k.1 += l.length_m, None => by.push((l.kind, l.length_m)) }
                }
                by.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                let by: Vec<String> = by.iter().take(3).map(|(k, m)| format!("{} {:.0} km", setup.facts.way_kinds[*k].name, m / 1000.0)).collect();
                if by.is_empty() { "open ground".to_string() } else { by.join(", ") }
            };
            // Those who set out from the one for the other. They come home by the same way.
            let people: ByMonth<f32> = board.travels.iter().filter(|t| t.from == a && t.to == b).map(|t| t.a_month).sum();
            let goes = board.routes.get(a).and_then(|r| r.people.get(b)).and_then(Option::as_ref);
            println!("{:<16}{:<16}{tonnes:>12.2}{:>9.3}{:>8.0}  {:<58}{people:>10.1}{:>9.3}  {}", from.name, to.name, route.tonne, route.km, by(route), goes.map_or(0.0, |r| r.tonne), goes.map_or(String::new(), by));
        }
    }
}

/// How people get about, and what everybody says that a line, a mine or a large works comes to.
fn about(world: &World, setup: &Setup) {
    let board = world.board();
    println!("\nHow people get about: kilometres an hour over all their ways, the share they ride, kilometres a head in a year, pounds for a kilometre, and where the hours go");
    println!("{:<16}{:>8}{:>8}{:>10}{:>9}{:>11}{:>8}{:>8}{:>8}{:>9}{:>10}", "", "people", "km/h", "rides", "km", "pounds", "work", "market", "school", "the rest", "seat km/h");
    for (id, t) in board.towns_alive() {
        let a = board.living.get(id).map(|l| l.about).unwrap_or_default();
        let seat = board.carters.get(id).map_or(0.0, |c| c.seat_kmh);
        println!("{:<16}{:>8}{:>8.2}{:>10.4}{:>9.0}{:>11.6}{:>8.2}{:>8.2}{:>8.2}{:>9.2}{:>10.1}", t.name, t.everybody(), a.kmh, a.rides, a.km, a.pays, a.goes[0], a.goes[1], a.goes[2], a.goes[3], seat);
    }
    println!("\nWho could pay for something large: coin of the people, what of it they would put into one thing that earned without end, and what the banks have, own and have lent");
    println!("{:<16}{:>12}{:>12}{:>12}{:>12}{:>12}", "", "people have", "would put in", "in tills", "own", "lent");
    for (id, t) in board.towns_alive() {
        let (mut has, mut puts) = (0.0, 0.0);
        for (_, g) in board.groups_alive().filter(|(_, g)| g.town == id && g.gone.is_none()) { (has, puts) = (has + g.coin.to_f64(), puts + g.stakes as f64); }
        let banks = |of: &dyn Fn(&board::BankLine) -> Coin| board.banks.iter().filter(|(_, b)| b.town == id && b.serves()).map(|(_, b)| of(b).to_f64()).sum::<f64>();
        println!("{:<16}{has:>12.0}{puts:>12.0}{:>12.0}{:>12.0}{:>12.0}", t.name, banks(&|b| b.till), banks(&|b| b.own), banks(&|b| b.lent));
    }
    if board.came_to.is_empty() { return; }
    println!("\nWhat people say that a bill comes to, and how many were ever finished");
    for c in &board.came_to {
        let name = match c.sort { board::WorkSort::Way(k) => setup.facts.way_kinds[k].name.clone(), board::WorkSort::Mine => "mine".to_string(), board::WorkSort::Works => "large works".to_string() };
        println!("  {name:<18}{:>6.2} times{:>5}", c.times, c.built);
    }
}

/// What each council makes of rails in its streets.
fn trams(world: &World) {
    let board = world.board();
    println!("\nTrams: how long a line would be, how many would ride in a day, what the fares would leave in a year, what it costs, what the council could pay, and what speaks against it");
    for (town, line) in board.towns_alive() {
        let t = world.tram_thought(town);
        println!("  {:<16} {:>5.1} km {:>7.0} a day {:>8.0} a year for {:>9.0}, could pay {:>9.0}  {:?}", line.name, t.sum.km, t.sum.a_day, t.sum.takes, t.sum.cost, t.bears, t.end);
    }
}

/// Every waterside, what lies there, and what its council makes of a quay.
fn quays(world: &World, setup: &Setup) {
    let board = world.board();
    println!("\nQuays: what comes to each town by water in a year, what a quay, a dock or a port would save it, what one costs, what the council could pay, and what speaks against it; and what stands there");
    for (town, line) in board.towns_alive() {
        let q = world.quay_thought(town);
        let stands: Vec<String> = world.land().sites.iter().filter(|(_, s)| s.gone.is_none() && s.what == land::SiteUse::Harbour && s.town == Some(town)).map(|(id, s)| {
            let what = world.built_there(id).map_or("a quay of old".to_string(), |(b, size)| format!("{} of {size:.0}", setup.facts.builds[b].name));
            let node = world.ways().nodes.iter().find(|(_, n)| n.what == ways::NodeWhat::Quay(id)).map(|n| &n.1.links);
            let lands: f64 = node.map_or(0.0, |links| links.iter().filter_map(|l| world.ways().links.get(*l)).filter(|l| l.closed.is_none() && matches!(world.facts().way_kinds[l.kind].medium, Medium::Sea | Medium::River)).map(|l| l.a_day()[0]).sum());
            format!("{what} since {} ({lands:.1} t a day over it)", s.since.year())
        }).collect();
        println!("  {:<16} {:>9.0} t {:>9.0} a year for {:>9.0}, could pay {:>9.0}  {:?}  {}", line.name, q.tonnes, q.gains, q.cost, q.bears, q.end, stands.join(", "));
        let at = |s: Spot| { let (x, y) = s.km(); format!("{x:.2},{y:.2} ({:.1} km from the middle)", s.far(line.middle) / 1000.0) };
        for (s, tonnes, quay) in &q.lands { println!("      {tonnes:>9.0} t a year change at {}, {}", at(*s), if *quay { "over a quay" } else { "on the bare bank" }); }
        for (id, s) in world.land().sites.iter().filter(|(_, s)| s.gone.is_none() && s.what == land::SiteUse::Harbour && s.town == Some(town)) {
            let Some((n, node)) = world.ways().nodes.iter().find(|(_, n)| n.what == ways::NodeWhat::Quay(id)) else { println!("      the quay at {} has no place on any way", at(s.gate)); continue };
            let to = node.links.iter().filter_map(|l| world.ways().links.get(*l)).filter(|l| l.closed.is_none()).map(|l| { let there = if l.ends[0] == n { l.ends[1] } else { l.ends[0] }; format!("{} {:.1} km to {:?} at {}", setup.facts.way_kinds[l.kind].name, l.length_m / 1000.0, world.ways().nodes[there].what, at(world.ways().nodes[there].at)) }).collect::<Vec<_>>();
            println!("      a quay at {}: {}", at(node.at), to.join("; "));
        }
    }
}

/// What ground costs whoever lays a line over it: what a hectare of the farms of each town leaves, what fields let for there, and
/// the crop that is most of it with what it sells for.
fn ground(world: &World, setup: &Setup) {
    let (board, facts) = (world.board(), &setup.facts);
    println!("  What a hectare leaves its farmers in a year on {} (the mean by the hectares, and the dearest tenth), and what farmland lets for; the crops with most of that", written(world.today()));
    for (town, line) in board.towns_alive() {
        let mut tracts: Vec<(f64, f64, &board::TractLine)> = board.tracts.iter().filter(|(_, t)| t.market == Some(town)).map(|(_, t)| (t.rent.to_f64().0, t.crops.iter().map(|c| c.1 as f64).sum::<f64>(), t)).filter(|t| t.1 > 0.0).collect();
        let all: f64 = tracts.iter().map(|t| t.1).sum();
        if all <= 0.0 { continue; }
        tracts.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mean = tracts.iter().map(|t| t.0 * t.1).sum::<f64>() / all;
        let mut dearest = (0.0, 0.0);
        for t in &tracts { if dearest.1 < all * 0.1 { dearest = (dearest.0 + t.0 * t.1, dearest.1 + t.1); } }
        let lets = Some(&board.wares[(town, facts.ware(facts::Ware::Ground(facts::GroundKind::Farm)))]).and_then(|l| l.price.or(l.slow)).map_or(0.0, |p| p.to_f64() * 10_000.0);
        // Its own part of what each crop is worth, by the hectares it has on the tracts that leave most.
        let mut crops: BTreeMap<CropId, (f64, f64)> = BTreeMap::new();
        for t in &tracts { for (c, ha) in &t.2.crops { let row = crops.entry(*c).or_default(); *row = (row.0 + *ha as f64, row.1 + *ha as f64 * t.0); } }
        let mut crops: Vec<(CropId, (f64, f64))> = crops.into_iter().collect();
        crops.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
        let crops: Vec<String> = crops.iter().take(4).map(|(c, (ha, _))| {
            let sells = facts.crops[*c].gives.first().map(|g| (g.0, Some(&board.wares[(town, facts.ware(facts::Ware::Good(g.0)))]).and_then(|l| l.price.or(l.slow)).map_or(0.0, |p| p.to_f64())));
            format!("{} {ha:.0} ha{}", facts.crops[*c].name, sells.map(|(g, p)| format!(" at {p:.3} a {}", facts.goods[g].name)).unwrap_or_default())
        }).collect();
        // Of the dearest: sales, work, carriage and the rest.
        let parts = tracts.first().map_or([ByYear::NONE; 4], |t| t.2.rent_parts);
        let on_it = tracts.first().map_or(String::new(), |t| t.2.crops.iter().map(|(c, ha)| format!("{ha:.1} ha {}", facts.crops[*c].name)).chain(t.2.herds.iter().map(|(h, n)| format!("{n:.0} {}", facts.herds[*h].name))).collect::<Vec<_>>().join(", "));
        println!("    {:<16} {mean:>10.2} {:>10.2} {lets:>10.2}  {}; the dearest {parts:.2?} with {on_it}", line.name, dearest.0 / f64::max(dearest.1, 1e-9), crops.join(", "));
    }
}

/// What the screens would show of a way between two towns.
fn draw(world: &World, setup: &Setup, text: &str) -> Result<(), String> {
    let [kind, a, b] = text.split(',').map(str::trim).collect::<Vec<_>>()[..] else { return Err("--draw wants a kind of way and two towns with commas between them".to_string()) };
    let id = *setup.facts.find.way_kind.get(kind).ok_or_else(|| unknown("kind of way", kind, setup.facts.find.way_kind.keys().cloned()))?;
    let find = |n: &str| figures::town(world.board(), n).ok_or_else(|| unknown("town", n, world.board().towns_alive().map(|t| t.1.name.clone())));
    let points = [find(a)?, find(b)?].map(|t| world.board().towns[t].middle);
    let begun = now();
    let seen = world::Seen { day: world.today(), facts: world.facts(), givens: world.givens(), board: world.board(), land: world.land(), ways: world.ways(), seed: world.seed() };
    let sketch = world::sketch(&seen, id, &points);
    println!("\nA {kind} from {a} to {b}, drawn by hand in {:.2} s", begun.elapsed().as_secs_f64());
    let Some(s) = sketch else {
        println!("  no such way can go there");
        return Ok(());
    };
    let of = |w: ways::PieceWhat| s.line.pieces.iter().filter(|p| p.what == w).map(|p| (p.to_m - p.from_m) as f64).sum::<f64>();
    println!("  {:.1} km, up {:.0} m and {:.0} m; {:.0} m of bridges and viaducts, {:.0} m of tunnel", s.line.length_m / 1000.0, s.line.climb_m[0], s.line.climb_m[1], of(ways::PieceWhat::Bridge) + of(ways::PieceWhat::Viaduct), of(ways::PieceWhat::Tunnel));
    println!("  costs {:.0} pounds (earth {:.0}, over and under {:.0}, surface {:.0}, stations and basins {:.0}) and {:.0} for the ground{}, {:.0} a year to keep, {:.0} weeks", s.cost, s.parts[0], s.parts[1], s.parts[2], s.parts[3], s.ground, if s.court { ", by a court" } else { "" }, s.upkeep, s.weeks);
    println!("  {:.0} t and {:.0} travellers a year go now at {:.3} and {:.3}; by it {:.0} and {:.0} at {:.3} and {:.3} and the toll", s.now[0], s.now[1], s.pays[0], s.pays[1], s.then[0], s.then[1], s.would[0], s.would[1]);
    println!("  tolls {:.0} a year, everybody together saves {:.0}; worth {:.0} to {:?}{}", s.tolls, s.saves, s.worth, s.layer, if s.ahead { "; nobody here knows yet how to lay it" } else { "" });
    Ok(())
}

/// Pictures of the region as it stands, by cameras as `view` writes them.
fn pictures(world: &World, cameras: &[String], out: &std::path::Path) -> Result<(), String> {
    if cameras.is_empty() { return Ok(()); }
    let sight = std::sync::Arc::new(super::run::sight(world));
    let mut painter = draw::Painter::without_window(super::planet::fine()).map_err(|e| e.0)?;
    let mut stage = scene::Stage::usual();
    // The way that is looked at: the longest there is, of the kind that is named.
    let longest = |kind: Option<&str>, middle: bool| {
        let is = |l: &ways::Link| kind.is_none_or(|k| world.facts().way_kinds[l.kind].name == k);
        let (_, l) = made(world).filter(|(_, l)| l.closed.is_none() && is(l)).max_by(|a, b| a.1.length_m.total_cmp(&b.1.length_m))?;
        l.line.at(if middle { l.length_m / 2.0 } else { 0.0 }).map(|s| s.0.km())
    };
    for line in cameras {
        let line: String = line
            .split(' ')
            .map(|word| {
                let (what, kind) = word.split_once(':').map_or((word, None), |(w, k)| (w, Some(k)));
                if !matches!((what, kind), ("way", _) | ("end", Some(_))) { return word.to_string(); }
                longest(kind, what == "way").map_or("0,0".to_string(), |(x, y)| format!("{x},{y}"))
            })
            .collect::<Vec<_>>()
            .join(" ");
        let camera = super::view::of_line(&line)?;
        let file = out.join(format!("{}-{}.png", camera.name, world.today().year()));
        super::planet::save(&file, &super::view::photograph(&mut painter, &mut stage, &record::Record::default(), &sight, &camera, [1600, 900])?)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- the trial

/// What is to be tried, before there is a world.
pub(crate) struct Asked { pub kind: WayKindId, pub tonnes: f64, pub people: f64 }

impl Asked {
    /// A busy way of its time: some tens of tonnes a day on a road, some hundreds on rails or water.
    pub fn new(facts: &Catalogue, name: &str) -> Result<Asked, String> {
        let kind = *facts.find.way_kind.get(name).ok_or_else(|| unknown("kind of way", name, facts.find.way_kind.keys().cloned()))?;
        let k = &facts.way_kinds[kind];
        if k.metre.is_empty() { return Err(format!("nobody lays a {name}; it is there or it is not")); }
        let first = |of: &dyn Fn(&facts::Carrier) -> bool| k.carriers.iter().filter(|c| of(c)).map(|c| c.fills_t_day).fold(f64::INFINITY, f64::min);
        let tonnes = match k.medium {
            // A wire is dear by its length and carries for next to nothing, so it is laid for much.
            Medium::Wire => first(&|c| c.carries_t > 0.0) * 2.0 / 3.0,
            Medium::Road => first(&|c| c.carries_t > 0.0) / 20.0,
            _ => first(&|c| c.carries_t > 0.0).min(2000.0) / 10.0,
        };
        let people = if matches!(k.medium, Medium::Road | Medium::Rail) { first(&|c| c.seats > 0.0).min(2000.0) / 10.0 } else { 0.0 };
        Ok(Asked { kind, tonnes, people })
    }
}

/// Everything that a country has to have before one kind of way is worth laying, given to it.
pub(crate) struct Trial { asked: Asked, pub ends: [TownId; 2], fair: Fair, begun: bool }

impl Trial {
    pub fn new(asked: Asked, world: &World, ends: Option<[TownId; 2]>) -> Result<Trial, String> {
        let ends = ends.or_else(|| pair(world.board())).ok_or("there are no two towns to join")?;
        let facts = world.facts();
        let mut fair = Fair::new(Vec::new());
        let mut years = needed(facts, asked.kind).into_iter().map(|i| facts.ideas[i].year).collect::<Vec<_>>();
        years.push(calendar::FIRST_YEAR);
        // What it is made of is sold as in the years when it was first laid, and somewhat later.
        fair.knows_by(years.into_iter().max().unwrap_or(calendar::FIRST_YEAR) + 20);
        // What goes by wire or pipe alone is made in the one town and wanted in the other.
        let by = match facts.way_kinds[asked.kind].medium { Medium::Wire => Some(facts::Travels::Wire), Medium::Pipe => Some(facts::Travels::Pipe), _ => None };
        if by.is_none() { fair.send(vec![Carts { from: ends[0], to: ends[1], tonnes: asked.tonnes, people: asked.people }]); }
        let alone: Vec<GoodId> = facts.goods.iter().filter(|(_, g)| Some(g.travels) == by).map(|g| g.0).collect();
        for good in &alone {
            for (town, _) in world.board().towns_alive() { fair.in_town(town, *good, if town == ends[0] { 1.0 } else { 0.0 }); }
            let weighs = if facts.goods[*good].weight_t > 0.0 { facts.goods[*good].weight_t } else { 1.0 };
            fair.wants(ends[1], *good, asked.tonnes * 7.0 / alone.len() as f64 / weighs);
        }
        Ok(Trial { asked, ends, fair, begun: false })
    }

    pub fn stop(&mut self, facts: &Catalogue) {
        self.fair.send(Vec::new());
        for good in facts.goods.ids() { self.fair.wants(self.ends[1], good, 0.0); }
    }

    /// What is given before the first day is lived: the ideas, the law and coin.
    pub fn morning(&mut self, world: &mut World) -> Vec<Edit> {
        let day = world.today() + 1;
        self.fair.open(world);
        // Nobody waits here until a year of it has been seen.
        if !self.begun { world.take_loads_as_known(); }
        let (facts, board) = (world.facts().clone(), world.board());
        let towns: Vec<(TownId, f64)> = board.towns_alive().map(|(t, l)| (t, l.everybody().max(200) as f64)).collect();
        let mut out = Vec::new();
        let mut put = |what: EditWhat| out.push(Edit { day, what, off: false });
        if !std::mem::replace(&mut self.begun, true) {
            for idea in needed(&facts, self.asked.kind) { for (town, _) in &towns { put(EditWhat::Teach { town: *town, idea }); } }
            for (law, answer) in laws(&facts, facts.way_kinds[self.asked.kind].medium) { put(EditWhat::Law { law, answer }); }
            let each = if facts.way_kinds[self.asked.kind].medium == Medium::Road { COIN_A_HEAD } else { 4.0 * COIN_A_HEAD };
            put(EditWhat::GiveCoin { to: Party::State, coin: Coin::from_f64(COIN_STATE) });
            for (town, people) in &towns {
                // To those who have most already. They put coin into ventures; in everybody's hands it
                // would only drive up what a field and a loaf cost.
                let rich = board.groups.iter().filter(|(_, g)| g.town == *town && g.gone.is_none()).max_by(|a, b| a.1.income.iter().map(|x| x.0).sum::<f32>().total_cmp(&b.1.income.iter().map(|x| x.0).sum::<f32>()).then(b.0.cmp(&a.0))).map(|g| g.0);
                if let Some(rich) = rich { put(EditWhat::GiveCoin { to: Party::Group(rich), coin: Coin::from_f64(people * each) }); }
                put(EditWhat::GiveCoin { to: Party::Council(*town), coin: Coin::from_f64(people * COIN_COUNCIL) });
            }
        }
        out
    }
}

/// Pounds for each head of a town that its richest get on the first day of a trial, four times as
/// many for what is dearer than a road, their council for each of them, and the state. Whether
/// people have the coin is not what is tried here.
const COIN_A_HEAD: f64 = 10.0;
const COIN_COUNCIL: f64 = 1.0;
const COIN_STATE: f64 = 100_000.0;

/// Every idea without which a kind of way cannot be laid, crossed over or gone upon by its oldest
/// carrier, with those that these come from.
fn needed(facts: &Catalogue, kind: WayKindId) -> Vec<IdeaId> {
    let k = &facts.way_kinds[kind];
    let mut all: Vec<IdeaId> = k.knows.clone();
    let builds = k.metre.iter().map(|m| m.0).chain([k.bridge, k.viaduct, k.tunnel, k.lock, k.ferry, k.rope].into_iter().flatten());
    let stops = facts.builds.iter().filter(|(_, b)| k.medium == Medium::Rail && b.kind == facts::BuildKind::WayPiece && b.knows == k.knows).map(|b| b.0);
    for b in builds.chain(stops) { all.extend(&facts.builds[b].knows); }
    let year = |i: &IdeaId| facts.ideas[*i].year;
    let oldest = |of: &dyn Fn(&facts::Carrier) -> bool| k.carriers.iter().filter(|c| of(c)).min_by_key(|c| c.knows.iter().map(year).max().unwrap_or(0)).map(|c| c.knows.clone());
    all.extend(oldest(&|c| c.carries_t > 0.0).into_iter().chain(oldest(&|c| c.seats > 0.0)).flatten());
    let mut at = 0;
    while at < all.len() {
        for before in facts.ideas[all[at]].after.clone() { if !all.contains(&before) { all.push(before); } }
        at += 1;
    }
    all.sort_unstable();
    all.dedup();
    all.sort_by_key(year);
    all
}

/// Roads are a toll company's, except for the one that no company lays; and a court may force a
/// sale, as it might for every canal and railway in its time.
fn laws(facts: &Catalogue, medium: Medium) -> Vec<(LawId, u8)> {
    let of = |law: &str, sets: &str, to: f64| {
        let id = *facts.find.law.get(law)?;
        let answer = facts.laws[id].answers.iter().position(|a| a.effects.iter().any(|e| e.what == sets && e.to == Some(to)))?;
        Some((id, answer as u8))
    };
    let mut out: Vec<(LawId, u8)> = of("house_in_the_way", "law.force_sale", 1.0).into_iter().collect();
    if medium == Medium::Road { out.extend(of("roads", "law.roads", 1.0)); }
    out
}

/// Two towns with many people, not so near that one walks and not so far that nobody asks.
fn pair(board: &Board) -> Option<[TownId; 2]> {
    let all: Vec<(TownId, Spot, f64)> = board.towns_alive().map(|(id, t)| (id, t.middle, t.everybody() as f64)).collect();
    let mut best: Option<(f64, [TownId; 2])> = None;
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let km = a.1.far(b.1) / 1000.0;
            // Nobody in between, or the line would be for them.
            let between = all.iter().any(|c| c.0 != a.0 && c.0 != b.0 && c.1.far(a.1) + c.1.far(b.1) < km * 1200.0);
            if !(12.0..=60.0).contains(&km) || between { continue; }
            let score = (a.2 * b.2).sqrt() / km;
            if best.is_none_or(|x| score > x.0) { best = Some((score, [a.0, b.0])); }
        }
    }
    best.map(|b| b.1)
}

// ---------------------------------------------------------------- one of each

/// By how much a line turns at the sharpest of its bends.
fn sharpest(line: &Line) -> f64 {
    let turn = |w: &[Spot]| {
        let ([ax, ay], [bx, by]) = ([(w[1].x - w[0].x) as f64, (w[1].y - w[0].y) as f64], [(w[2].x - w[1].x) as f64, (w[2].y - w[1].y) as f64]);
        maths::atan2(ax * by - ay * bx, ax * bx + ay * by).abs()
    };
    line.0.windows(3).filter(|w| w[0].far(w[1]) > 1.0 && w[1].far(w[2]) > 1.0).map(turn).fold(0.0, f64::max)
}

/// Every kind of way that hands can lay, put down by the player's hand from town to town with a bend
/// on the way, looked at, and taken up again. Says how many kilometres of each there were, or what
/// was wrong with one.
pub(crate) fn one_of_each(world: &mut World, facts: &Catalogue) -> Result<String, String> {
    let mut pairs: Vec<(f64, [TownId; 2])> = Vec::new();
    let towns: Vec<(TownId, Spot)> = world.board().towns_alive().map(|(t, l)| (t, l.middle)).collect();
    for (i, a) in towns.iter().enumerate() { pairs.extend(towns[i + 1..].iter().map(|b| (a.1.far(b.1), [a.0, b.0]))); }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let kinds: Vec<WayKindId> = facts.way_kinds.iter().filter(|(_, k)| !k.metre.is_empty()).map(|k| k.0).collect();
    let middle = |t: TownId| towns.iter().find(|x| x.0 == t).map_or(Spot::default(), |x| x.1);
    let mut told = Vec::new();
    // One after another, each between the nearest two towns between which there is a line for it.
    for kind in kinds {
        let name = &facts.way_kinds[kind].name;
        let before = world.ways().links.len();
        let (mut laid, mut drawn) = (None, world.today());
        for (far, [a, b]) in pairs.iter().take(6) {
            // Drawn round to one side, where there is land; else straight on.
            let straight = maths::atan2((middle(*b).y - middle(*a).y) as f64, (middle(*b).x - middle(*a).x) as f64);
            let aside = [0.12, -0.12].map(|s| middle(*a).toward(middle(*b), 0.5).step(straight + maths::PI / 2.0, far * s));
            let via: Vec<Spot> = aside.into_iter().find(|s| world.land().tract_at(*s).is_some()).into_iter().collect();
            drawn = world.today() + 1;
            let edit = Edit { day: drawn, what: EditWhat::Way { kind, from: middle(*a), via, to: middle(*b), offered: false }, off: false };
            world.day(&[edit]).map_err(|why| format!("{why:?}"))?;
            for _ in 0..8 { world.day(&[]).map_err(|why| format!("{why:?}"))?; }
            let new: Vec<LinkId> = world.ways().links.iter().skip(before).filter(|(_, l)| l.kind == kind && l.closed.is_none()).map(|l| l.0).collect();
            if !new.is_empty() { laid = Some(new); break; }
        }
        let Some(new) = laid else { return Err(format!("{name}: nothing was laid between any two of the nearest towns")) };
        for id in &new {
            let l = &world.ways().links[*id];
            // What is stored is what somebody draws: a height for every bend, no leap, and what
            // carries it told in order from one end to the other.
            let leap = l.line.0.windows(2).map(|w| w[0].far(w[1])).fold(0.0, f64::max);
            let long = l.line.length_m();
            let ordered = l.pieces.windows(2).all(|w| w[0].to_m <= w[1].from_m + 1.0) && l.pieces.iter().all(|p| p.from_m <= p.to_m && p.to_m as f64 <= long + 2.0);
            if l.line.0.len() < 2 || l.level_m.len() != l.line.0.len() || !l.level_m.iter().all(|m| m.is_finite()) || leap > 1500.0 || !ordered {
                return Err(format!("{name} L{}: {} bends, {} heights, the longest straight {leap:.0} m of {long:.0}, pieces in order: {ordered} ({})", id.0, l.line.0.len(), l.level_m.len(), l.pieces.iter().map(|p| format!("{:?} {:.1} to {:.1}", p.what, p.from_m, p.to_m)).collect::<Vec<_>>().join(", ")));
            }
        }
        // Nothing on rails turns on the spot, and no barge does. Such a line goes round in short
        // straight pieces, at its bend in the middle as well.
        let sharp = new.iter().map(|l| sharpest(&world.ways().links[*l].line)).fold(0.0, f64::max);
        if facts.way_kinds[kind].tightest_m >= 50.0 && sharp > 0.25 { return Err(format!("{name}: turns by {:.0} degrees on one spot", sharp.to_degrees())); }
        // Rails and water lie on ground of their own, through a town as well, and whatever stood there has gone.
        if matches!(facts.way_kinds[kind].medium, facts::Medium::Rail | facts::Medium::Canal) && facts.way_kinds[kind].wide_m >= 5.0 {
            let (own, theirs, all) = new.iter().map(|l| on_whose_ground(world, *l, drawn)).fold((0.0, 0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1, s.2 + x.2));
            if theirs > 60.0 || own < all * 0.9 { return Err(format!("{name}: of {all:.0} m above ground {own:.0} lie on its own ground, and {theirs:.0} on what is somebody else's")); }
        }
        told.push(format!("{name} {:.0} km", new.iter().map(|l| world.ways().links[*l].length_m).sum::<f64>() / 1000.0));
        // And up again.
        let edits: Vec<Edit> = new.iter().map(|l| Edit { day: world.today() + 1, what: EditWhat::Close { thing: Thing::Link(*l) }, off: false }).collect();
        world.day(&edits).map_err(|why| format!("{why:?}"))?;
        world.day(&[]).map_err(|why| format!("{why:?}"))?;
        if let Some(l) = new.iter().find(|l| world.ways().links[**l].closed.is_none()) { return Err(format!("{name} L{} was told to close and did not", l.0)); }
    }
    told.push(through_a_yard(world, facts, &pairs)?);
    Ok(told.join(", "))
}

/// A railway is drawn through the middle of somebody's yard: the yard goes, and the line has its ground there as everywhere.
fn through_a_yard(world: &mut World, facts: &Catalogue, pairs: &[(f64, [TownId; 2])]) -> Result<String, String> {
    let (Some(kind), Some(&(_, [a, b]))) = (facts.way_kinds.iter().find(|(_, k)| k.name == "railway").map(|k| k.0), pairs.first()) else { return Ok("no railway".to_string()) };
    let [from, to] = [a, b].map(|t| world.board().towns[t].middle);
    let straight = Line(vec![from, to]);
    let long = from.far(to);
    // Those nearest to the straight line between the two, well away from both ends. Where the ground of one bears no railway the next is taken: that is no fault of the yard.
    const TRIED: usize = 5;
    let mut yards: Vec<(f64, SiteId)> = world
        .land()
        .sites
        .iter()
        .filter(|(_, s)| s.gone.is_none() && matches!(s.what, land::SiteUse::Works | land::SiteUse::Mine | land::SiteUse::Pit) && s.edge.middle().far(from).min(s.edge.middle().far(to)) > long * 0.2)
        .filter_map(|(id, s)| Some((straight.nearest(s.edge.middle())?.2, id)))
        .collect();
    yards.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
    if yards.is_empty() { return Err("there is no yard between the two nearest towns".to_string()); }
    let mut why = String::new();
    for (_, yard) in yards.into_iter().take(TRIED).filter(|y| world.land().sites[y.1].gone.is_none()).collect::<Vec<_>>() {
        match through_this_yard(world, kind, [from, to], yard)? { Ok(told) => return Ok(told), Err(not) => why = not }
    }
    Err(why)
}

/// The same through one yard: what became of it, or why no railway could be laid there. An error where one was laid and is not as it should be.
fn through_this_yard(world: &mut World, kind: WayKindId, [from, to]: [Spot; 2], yard: SiteId) -> Result<Result<String, String>, String> {
    let (straight, long) = (Line(vec![from, to]), from.far(to));
    let before = world.ways().links.len();
    let drawn = world.today() + 1;
    let edit = Edit { day: drawn, what: EditWhat::Way { kind, from, via: vec![world.land().sites[yard].edge.middle()], to, offered: false }, off: false };
    let mut said: Vec<String> = Vec::new();
    for n in 0..13 {
        let done = world.day(if n == 0 { std::slice::from_ref(&edit) } else { &[] }).map_err(|why| format!("{why:?}"))?;
        said.extend(done.happenings.iter().map(|h| format!("{:?} {:?} because {:?}", h.what, h.said, h.because)));
    }
    let new: Vec<LinkId> = world.ways().links.iter().skip(before).filter(|(_, l)| l.kind == kind && l.closed.is_none()).map(|l| l.0).collect();
    if new.is_empty() {
        let s = &world.land().sites[yard];
        let of_ways: Vec<&String> = said.iter().filter(|s| s.to_lowercase().contains("way") || s.contains("ByHand") || s.contains("line")).take(12).collect();
        return Ok(Err(format!("no railway came through the yard: {:?} of {:.0} m2, {:.0} m from the straight line of {long:.0} m, gone since {:?}; still in hand: {:?}; told: {of_ways:?}", s.what, s.edge.area_m2(), straight.nearest(s.edge.middle()).map_or(0.0, |n| n.2), s.gone,
            world.board().projects.iter().filter(|(_, p)| format!("{:?}", p.what).contains("Way")).map(|(id, p)| format!("P{} {:?} since {:?}", id.0, p.state, p.since)).collect::<Vec<_>>())));
    }
    let (own, theirs, all) = new.iter().map(|l| on_whose_ground(world, *l, drawn)).fold((0.0, 0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1, s.2 + x.2));
    let stands = world.land().sites[yard].gone.is_none();
    if stands || theirs > 0.0 || own < all * 0.95 { return Err(format!("a railway through a yard: the yard stands {stands}; of {all:.0} m above ground {own:.0} are the line's, and on {theirs:.0} stands something else")); }
    Ok(Ok(format!("and a railway of {:.0} km through somebody's yard, which has gone", all / 1000.0)))
}

/// Metres of a line above ground that lie on ground entered as a way's, those on which something else stands that stood there before the line was drawn, and all of them. The yards at its ends are its own. A yard that somebody
/// staked out in the days in which it was laid is left out of the line's own ground (`building/ending.rs`), and was not there to be cleared.
fn on_whose_ground(world: &World, id: LinkId, drawn: Day) -> (f64, f64, f64) {
    const STEP_M: f64 = 10.0;
    let (l, land, day) = (&world.ways().links[id], world.land(), world.today());
    let long = l.line.length_m();
    let (mut own, mut theirs, mut all) = (0.0, 0.0, 0.0);
    let mut m = STEP_M;
    while m < long - STEP_M {
        let under = l.pieces.iter().any(|p| p.what == ways::PieceWhat::Tunnel && (p.from_m as f64..=p.to_m as f64).contains(&m));
        if let Some((at, _)) = l.line.at(m).filter(|_| !under) {
            all += STEP_M;
            let here = Ring(vec![at.step(0.0, 1.0), at.step(2.0, 1.0), at.step(4.0, 1.0)]).bounds();
            let on: Vec<(land::SiteUse, Day)> = land.sites_in(&here, day).into_iter().map(|s| &land.sites[s]).filter(|s| s.edge.holds(at)).map(|s| (s.what, s.since)).collect();
            let its = |s: &land::SiteUse| matches!(s, land::SiteUse::Way(_) | land::SiteUse::Station | land::SiteUse::Harbour | land::SiteUse::Reservoir);
            if on.iter().any(|s| its(&s.0)) { own += STEP_M; }
            if on.iter().any(|s| !its(&s.0) && s.1 < drawn) { theirs += STEP_M; }
        }
        m += STEP_M;
    }
    (own, theirs, all)
}

// ---------------------------------------------------------------- what is told

/// What is remembered of each line that was planned, to say when it has come further.
#[derive(Default)]
pub(crate) struct Watched {
    seen: BTreeMap<ProjectId, (ProjectState, i32)>,
    pub told: Vec<Happening>,
    /// Only ways of this kind are spoken of.
    pub only: Option<WayKindId>,
}

pub(crate) fn is_way(l: &board::ProjectLine) -> bool { matches!(l.what, ProjectWhat::Way { .. }) }

impl Watched {
    pub fn hear(&mut self, world: &World, setup: &Setup, told: &[Happening], aloud: bool) {
        let board = world.board();
        let names = Plain { board: Some(board), ..setup.names() };
        let day = world.today();
        for h in told {
            let ways = matches!(h.what, What::WayOpened | What::WayBettered | What::WayClosed) || matches!(h.what, What::ProjectStopped | What::CostsMore) && h.of.iter().any(|t| matches!(t, Thing::Project(p) if board.projects.get(*p).is_some_and(is_way)));
            let ours = self.only.is_none_or(|k| h.said.args.iter().any(|a| *a == Arg::WayKind(k)));
            if !ways || !ours { continue; }
            if aloud {
                let because = h.because.as_ref().map(|b| format!(". {}", names.say(b))).unwrap_or_default();
                println!("  {}  {}{because}", written(h.day), names.say(&h.said));
            }
            self.told.push(h.clone());
        }
        for (id, line) in board.projects.iter().skip(1).filter(|(_, l)| is_way(l)) {
            let ProjectWhat::Way { line: plan, lanes, .. } = &line.what else { continue };
            if self.only.is_some_and(|k| k != plan.kind) { continue; }
            let is_company = matches!(line.for_whom, Party::Project(p) if p == id);
            let tenth = (line.share_done * 4.0) as i32;
            let now = (line.state, tenth);
            // Once a quarter whoever stands still says why, and what it would take.
            let still = matches!(line.state, ProjectState::Waiting | ProjectState::Stopped) && (day - line.since) % 91 == 90;
            if self.seen.insert(id, now) == Some(now) && !still || !aloud { continue; }
            let kind = &setup.facts.way_kinds[plan.kind].name;
            let who = super::follow::called(world, setup, line.for_whom);
            if is_company {
                println!("  {}  P{} a company for a {kind}, {:.1} km from {}: {}", written(day), id.0, plan.length_m / 1000.0, board.towns[line.town].name, if tenth == 0 { "looks for owners" } else { "stands" });
            } else {
                let why = if line.state == ProjectState::GivenUp { given_up(world, &names, id) } else { String::new() };
                println!(
                    "  {}  P{} {kind} of {:.1} km, {lanes} lane(s), near {}, for {who}: {:?}, {:.0} % done, bill {:.0}, should bring {:.0} a year, {:.0} hands{why}",
                    written(day), id.0, plan.length_m / 1000.0, board.towns[line.town].name, line.state, line.share_done * 100.0, line.bill.to_f64(), line.a_year.to_f64(), line.hands
                );
                if let Some(text) = bill(world, &names, id) { println!("{text}"); }
            }
        }
    }
}

/// What is still to be paid for a way and to whom, what lies in its purse, and what it waits for.
fn bill(world: &World, names: &Plain, id: ProjectId) -> Option<String> {
    let (b, has, begins) = world.bill_of(id)?;
    let facts = world.facts();
    let sum = |list: &mut dyn Iterator<Item = f64>| list.sum::<f64>();
    let all = [b.ground, sum(&mut b.goods.iter().map(|g| g.2)), sum(&mut b.hands.iter().map(|h| h.2)), b.debts];
    let goods: Vec<String> = b.goods.iter().take(4).map(|(g, n, p)| format!("{} {n:.0} for {p:.0}", facts.goods[*g].name)).collect();
    let hands: Vec<String> = b.hands.iter().take(2).map(|(t, h, p)| format!("{} {h:.0} h for {p:.0}", facts.trades[*t].name)).collect();
    let waits = world.why_waits(id).map(|w| format!(" Waits: {}", names.say(w))).unwrap_or_default();
    let [fields, houses, yards] = b.clears;
    Some(format!("              has {has:.0}, begins with {begins:.0}; to pay: ground {:.0} (today {:.0} ha of fields {:.0}, houses {:.0}, yards and ways {:.0}), goods {:.0} ({}), hands {:.0} ({}), debts {:.0}; {:.0} weeks.{waits}", all[0], b.fields_ha, fields, houses, yards, all[1], goods.join(", "), all[2], hands.join(", "), all[3], b.weeks))
}

/// Why somebody let a plan go, as its card says it.
fn given_up(world: &World, names: &Plain, id: ProjectId) -> String {
    let blocks = world.card(Thing::Project(id)).map(|c| c.blocks).unwrap_or_default();
    let said = blocks.into_iter().find_map(|b| match b {
        board::Block::Fact(board::Fact { term, value: board::Value::Said(s), .. }) if term == Word::new("building.card.given_up") => Some(s),
        _ => None,
    });
    said.map_or(". Nobody says why".to_string(), |s| format!(". {}", names.say(&s)))
}

/// Every way that was made and not worn.
pub(crate) fn made<'a>(world: &'a World) -> impl Iterator<Item = (LinkId, &'a ways::Link)> + 'a {
    let kinds = &world.facts().way_kinds;
    world.ways().links.iter().filter(move |(id, l)| kinds.get(l.kind).is_some_and(|k| k.medium == facts::Medium::Air || !world.ways().is_natural(*id) && !k.worn))
}

/// The whole net, by kind: links and kilometres, and how many links are of each length.
fn lie(world: &World, setup: &Setup) {
    const UP_TO: [f64; 6] = [50.0, 200.0, 1000.0, 5000.0, 20_000.0, f64::INFINITY];
    let mut by: BTreeMap<WayKindId, (usize, f64, [usize; 6], f64)> = BTreeMap::new();
    for (_, l) in world.ways().links.iter().filter(|(_, l)| l.closed.is_none()) {
        let row = by.entry(l.kind).or_default();
        (row.0, row.1) = (row.0 + 1, row.1 + l.length_m / 1000.0);
        row.2[UP_TO.iter().position(|m| l.length_m <= *m).unwrap_or(5)] += 1;
        row.3 += l.among_km();
    }
    println!("\nEvery way that lies there on {}, by length: up to 50 m, 200 m, 1 km, 5 km, 20 km, and longer; and how much of it runs between houses", written(world.today()));
    for (kind, (many, km, lengths, among)) in by { println!("  {:<16} {many:>6} links {km:>8.0} km   {lengths:?} {among:>6.1} km", setup.facts.way_kinds[kind].name); }
}

fn standing(world: &World, setup: &Setup) {
    let mut any = false;
    for (id, l) in made(world) {
        any = true;
        let kind = &setup.facts.way_kinds[l.kind].name;
        let end = |n: NodeId| match world.ways().nodes[n].what {
            ways::NodeWhat::Town(t) => world.board().towns[t].name.clone(),
            other => {
                let by_road = |l: &LinkId| { let l = &world.ways().links[*l]; l.closed.is_none() && world.facts().way_kinds[l.kind].medium == Medium::Road };
                let stops = matches!(other, ways::NodeWhat::Station(_) | ways::NodeWhat::Quay(_));
                let alone = if stops && !world.ways().nodes[n].links.iter().any(by_road) { ", to which no road leads" } else { "" };
                // Whose yard it runs into, what goes in and out there, and whether that goes by this line.
                let yard = match other {
                    ways::NodeWhat::Gate(site) => world.board().works.iter().find(|(_, w)| w.site == Some(site)).map(|(w, line)| match world.by_the_gate(w) {
                        Some((t, r)) => format!(" of W{} {} ({:.1} t a day{})", w.0, line.name, t / rate::YEAR, if r.links.iter().any(|x| x.0 == id) { ", by it" } else { ", by another way" }),
                        None => format!(" of W{} {} (at rest)", w.0, line.name),
                    }),
                    _ => None,
                };
                format!("{}{alone}{}", format!("{other:?}").to_lowercase(), yard.unwrap_or_default())
            }
        };
        let per_day = |x: [f32; 2]| x[0] + x[1];
        let closed = l.closed.map(|d| format!(", closed {}{}", written(d), l.became.map_or(String::new(), |b| format!(" and became L{}", b.0)))).unwrap_or_default();
        // What is more than a line from town to town says so, and where it is.
        let names = Plain { board: Some(world.board()), ..setup.names() };
        let at = l.line.at(l.length_m / 2.0).map_or((0.0, 0.0), |s| s.0.km());
        let why = world.why_laid(id).map(|w| if w.word.0.starts_with("building.line.between") { format!("; at {:.2},{:.2}", at.0, at.1) } else { format!("; at {:.2},{:.2}: {}", at.0, at.1, names.say(w)) }).unwrap_or_default();
        let ropes: Vec<String> = l.pieces.iter().filter(|p| p.what == ways::PieceWhat::Rope).map(|p| { let at = l.line.at((p.from_m + p.to_m) as f64 / 2.0).map_or((0.0, 0.0), |s| s.0.km()); format!("; a rope of {:.0} m, {:.0} m up, at {:.2},{:.2}", p.to_m - p.from_m, p.high_m, at.0, at.1) }).collect();
        let locks: Vec<f32> = l.pieces.iter().filter(|p| p.what == ways::PieceWhat::Lock).map(|p| p.high_m).collect();
        let locks = if locks.is_empty() { String::new() } else { format!("; {} locks, {:.0} m in all, the highest of {:.1} m", locks.len(), locks.iter().sum::<f32>(), locks.iter().copied().fold(0.0, f32::max)) };
        let why = format!("{locks}{}{why}", ropes.concat());
        println!(
            "    {}  L{} {kind} {:.1} km, {} to {}, {}, opened {}{closed}; {:.1} t and {:.0} people a day, toll {:.4} and {:.4}, sound {:.2}, {} lane(s), full {:.2}{why}",
            written(world.today()), id.0, l.length_m / 1000.0, end(l.ends[0]), end(l.ends[1]), super::follow::called(world, setup, l.owner), written(l.opened),
            per_day(l.tonnes), per_day(l.people), l.toll[0].to_f64(), l.toll[1].to_f64(), l.sound, l.lanes, world.ways().full(id, &setup.facts)
        );
    }
    if !any { println!("    none"); }
    // A line is worth something only with an engine on it.
    for y in world.yards().iter().filter(|y| !matches!(setup.facts.way_kinds[y.way].medium, Medium::Road)) {
        let by = y.by.map_or(String::new(), |t| format!(", and with the vehicles of {}", world.board().towns[t].name));
        println!("    {}  carriers of {} on {}: {:.0} t km a day{by}, {:.0} in 100 of the vehicles for it, {:.0} t km a day found no room", written(world.today()), world.board().towns[y.town].name, setup.facts.way_kinds[y.way].name, y.km, 100.0 * y.sound, y.lost);
    }
}

/// Lines that were walked, by kind and year and what came of them; and how each company for ways stands.
fn founded(world: &World, setup: &Setup) {
    let (board, facts) = (world.board(), &setup.facts);
    let mut by: BTreeMap<(WayKindId, EndOfIt), Vec<i32>> = BTreeMap::new();
    for (kind, day, end) in world.lines_walked() { by.entry((kind, end)).or_default().push(day.year()); }
    println!("\nLines that were walked, the last time for each two places");
    for ((kind, end), mut years) in by { years.sort_unstable(); println!("  {:<14} {:<18} {}", facts.way_kinds[kind].name, format!("{end:?}"), years.iter().map(|y| y.to_string()).collect::<Vec<_>>().join(" ")); }
    println!("\nCompanies for ways: pounds asked for on the list, before the first spade, and come; the bill, what was spent, how much is done, and what is in hand");
    let names = Plain { board: Some(board), ..setup.names() };
    let n = |x: f64| figures::short(Some(x as f32));
    for c in world.way_companies_stand() {
        let towns = c.towns.map_or("-".to_string(), |t| t.map(|t| board.towns[t].name.clone()).join(" to "));
        let list = c.list.map_or(String::new(), |(wants, least, came)| format!("; list {} / {} / {}", n(wants), n(least), n(came)));
        println!("  {:<12} {towns:<28} since {} {:?} {}{list}; brings {} and {} beside, worth {}; bill {}, spent {}, {:.0}% done, {} in hand, {} links{}", facts.way_kinds[c.kind].name, written(c.since), c.standing, c.phase, n(c.brings[0]), n(c.brings[1]), n(c.brings[2]), n(c.bill), n(c.spent), c.done * 100.0, n(c.in_hand), c.links, c.why.map_or(String::new(), |w| format!("; {}", names.say(&w))));
        // What went between its two towns in the last year, by whatever way.
        let both = c.towns.map(|[a, b]| [a.min(b), a.max(b)]);
        let mut went: Vec<_> = world.board().goes_between.iter().filter(|g| Some(g.towns) == both).collect();
        went.sort_by(|a, b| b.tonnes.total_cmp(&a.tonnes).then(a.good.cmp(&b.good)));
        if !went.is_empty() {
            let goods: Vec<String> = went.iter().take(9).map(|g| format!("{} {}", n(g.tonnes.to_f64().0), facts.goods[g.good].name)).collect();
            println!("      between the two went {} t in the last year: {}", n(went.iter().map(|g| g.tonnes.to_f64().0).sum()), goods.join(", "));
        }
        let Some((id, (parts, _, first))) = c.project.and_then(|p| Some((p, world.bill_of(p)?))) else { continue };
        let goods: Vec<String> = parts.goods.iter().take(8).map(|(g, much, coin)| format!("{} {} for {}", n(*much), facts.goods[*g].name, n(*coin))).collect();
        let hands: Vec<String> = parts.hands.iter().take(5).map(|(t, hours, coin)| format!("{} hours of a {} for {}", n(*hours), facts.trades[*t].name, n(*coin))).collect();
        println!("      P{}: {} weeks left, {} to begin; still to be had: {}; {}", id.0, n(parts.weeks), n(first), goods.join(", "), hands.join(", "));
    }
}

/// What is burnt in each town, and what as much heat costs in each fuel: a canal carries coal to where wood is dearer than coal and its way.
fn fires(world: &World, setup: &Setup) {
    let (board, facts) = (world.board(), &setup.facts);
    println!("\nWhat is burnt: pounds a tonne, pence for a gigajoule, tonnes a year used, and bought by those who use it");
    for (town, line) in board.towns_alive() {
        println!("  {:<16} {} people in it, {} round it", line.name, line.people, line.country);
        for (id, g) in facts.goods.iter().filter(|(_, g)| g.burns.is_some() && g.weight_t > 0.0) {
            let l = &board.wares[(town, facts.ware(facts::Ware::Good(id)))];
            let (used, bought) = (l.used.to_f64().0 * g.weight_t * 12.0, l.use_usual.to_f64().0 * g.weight_t * 12.0);
            if used + bought < 20.0 { continue; }
            let price = l.going.or(l.slow).map(|p| p.to_f64() / g.weight_t);
            let mj = g.burns.as_ref().map_or(1.0, |b| b.mj) / g.weight_t;
            println!("      {:<14} {:>7} {:>7} {:>9} {:>9}", g.name, price.map_or("-".to_string(), |p| format!("{p:.2}")), price.map_or("-".to_string(), |p| format!("{:.2}", p / mj * 1000.0 * 240.0)), figures::short(Some(used as f32)), figures::short(Some(bought as f32)));
        }
    }
}

/// The best lines for one kind of way that anybody in the country could think of, with the sum behind each.
fn the_best(world: &World, setup: &Setup, kind: &str, top: usize, walk: usize) -> Result<(), String> {
    let board = world.board();
    let id = setup.facts.way_kinds.iter().find(|(_, k)| k.name == kind).map(|k| k.0).ok_or_else(|| format!("no kind of way is called {kind}"))?;
    let mut all: Vec<Thought> = board.towns_alive().flat_map(|(t, _)| world.thoughts_of_ways(t)).filter(|t| t.kind == id && t.km > 0.0).collect();
    all.sort_by(|a, b| (b.brings / b.cost.max(1.0)).total_cmp(&(a.brings / a.cost.max(1.0))));
    let mut seen: Vec<([TownId; 2], Option<WorksId>)> = Vec::new();
    all.retain(|t| {
        let pair = ([t.towns[0].min(t.towns[1]), t.towns[0].max(t.towns[1])], t.works);
        let new = !seen.contains(&pair);
        if new { seen.push(pair); }
        new
    });
    println!("\nThe best lines for a {kind} on {}, of {} that somebody could think of. Pounds; what they bring is by the year", written(world.today()), all.len());
    let n = |x: f64| if x.is_finite() { figures::short(Some(x as f32)) } else { "-".to_string() };
    for (n_th, t) in all.iter().take(top).enumerate() {
        let s = &t.sum;
        let from = &board.towns[t.towns[0]].name;
        let to = t.works.map_or_else(|| board.towns[t.towns[1]].name.clone(), |w| format!("W{} {}", w.0, board.works[w].name));
        let metres = t.km * 1000.0;
        println!(
            "  {from} to {to}, {:.1} km: brings {} ({} tolls, {} beside; {} saved if it were free), costs {}, {:.2} of it a year. {:?}{}",
            t.km, n(t.brings), n(s.tolls), n(s.beside), n(s.saves), n(t.cost), t.brings / t.cost.max(1e-9), t.end, t.walked.map_or(String::new(), |d| format!(", walked in {}", d.year()))
        );
        println!(
            "      a metre {:.2} bare, {:.1} times that, {:.0} hours; the ends {} ({:.0} hours a metre of line). An hour {:.4}. A tonne pays {:.2} now ({:.1} hours), {:.2} by it and {:.2} toll; {} tonnes a year now or at that toll. A traveller {:.2}, {:.2} and {:.2}; {}",
            s.metre, s.over, s.metre * s.over / s.hour.max(1e-9), n(s.ends), s.ends / metres / s.hour.max(1e-9), s.hour, t.now[0], t.now[0] / s.hour.max(1e-9), t.new[0], s.toll[0], n(t.loads[0]), t.now[1], t.new[1], s.toll[1], n(t.loads[1])
        );
        if n_th < walk && t.works.is_none() && let Some((long, climb, cost, a_year, end)) = world.walks_out(id, t.towns) {
            println!("      walked: {:.1} km, {climb:.0} m up and down, {} pounds ({:.0} hours a metre), leaves {} a year. {end:?}", long / 1000.0, n(cost), cost / long.max(1.0) / s.hour.max(1e-9), n(a_year));
        }
        for g in s.goods.iter().take(8) {
            println!("        {:<24} goes {:>8}, {:>8} at the toll, {:>8} at none; used there {:>8}; {:.2} a tonne cheaper, {:.2} where it is dear", setup.facts.goods[g.good].name, n(g.goes), n(g.then[0]), n(g.then[1]), n(g.used), g.gap, g.dear);
        }
    }
    Ok(())
}

fn thoughts(world: &World, setup: &Setup, why: Option<&str>) -> Result<(), String> {
    let board = world.board();
    let only = why.map(|n| figures::town(board, n).ok_or_else(|| unknown("town", n, board.towns_alive().map(|t| t.1.name.clone())))).transpose()?;
    println!("\nLines that somebody thinks of on {}, and what speaks against them. Pounds; a tonne and a traveller now, and there without a toll", written(world.today()));
    println!("{:<14} {:<14} {:<16} {:>6} {:>9} {:>9} {:>8} {:>8} {:>7} {:>7} {:>10} {:>11} {:>11}  {}", "from", "to", "kind", "km", "t/yr", "people/yr", "now, t", "there", "now, p", "there", "brings/yr", "costs", "purses", "");
    let mut ends: BTreeMap<(EndOfIt, WayKindId), usize> = BTreeMap::new();
    for (town, line) in board.towns_alive() {
        let mut all: Vec<Thought> = world.thoughts_of_ways(town);
        for t in &all { *ends.entry((t.end, t.kind)).or_default() += 1; }
        if only.is_some_and(|o| o != town) { continue; }
        all.retain(|t| t.km > 0.0);
        all.sort_by(|a, b| (b.brings / b.cost.max(1.0)).total_cmp(&(a.brings / a.cost.max(1.0))));
        if only.is_none() { all.truncate(2); }
        for t in &all {
            let to = t.works.map_or_else(|| board.towns[t.towns[1]].name.clone(), |w| format!("W{} {}", w.0, board.works[w].name));
            let n = |x: f64| if x.is_finite() { figures::short(Some(x as f32)) } else { "-".to_string() };
            println!(
                "{:<14} {:<14} {:<16} {:>6.1} {:>9} {:>9} {:>8} {:>8} {:>7} {:>7} {:>10} {:>11} {:>11}  {:?}{}",
                line.name, to, setup.facts.way_kinds[t.kind].name, t.km, n(t.loads[0]), n(t.loads[1]), n(t.now[0]), n(t.new[0]), n(t.now[1]), n(t.new[1]), n(t.brings), n(t.cost), n(t.bears), t.end, t.walked.map_or(String::new(), |d| format!(", when it was walked in {}", d.year()))
            );
        }
    }
    println!("\nHow far the thought got, all towns together");
    let mut by: BTreeMap<WayKindId, Vec<String>> = BTreeMap::new();
    for ((end, kind), many) in ends { by.entry(kind).or_default().push(format!("{end:?} {many}")); }
    for (kind, list) in by { println!("  {:<16} {}", setup.facts.way_kinds[kind].name, list.join(", ")); }
    Ok(())
}
