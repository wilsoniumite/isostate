//! Rivers that rise, the walls and dams that hold them back, and what lies in the streets of the
//! towns: gas, wires, water and drains.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run;
use super::setup::{Setup, setup_help};
use base::*;
use std::collections::BTreeMap;
use world::World;

pub(crate) const WATER: Command = Command {
    name: "water",
    short: "follows floods, river walls, dams and the pipes and wires of the towns",
    help: concat!(
        "
iso-run water: lives a region for some years and says for each of them which rivers came over
their banks, how high and at what cost, which walls and dams stand, and what lies in the streets of
the towns.

  iso-run water --quick --number 7 --cut 120,160 --before 0 --years 5
  iso-run water --quick --number 7 --cut 120,160 --before 0 --years 3 --edits gas.toml --all

  --years N           lives so many years (default 5)
  --edits FILE        changes made on the way, as for `iso-run run`
  --all               a line for every flood, on the day it goes back
  --current           at the end of every year: every way of making current in each town, with what stops it, and
                      the best valley for a power dam by what a megawatt hour fetches there
  --ice               month by month what boats could load on each river, lake and lane, beside a
                      usual year, and when ice shut them
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let years: i32 = args.number("years", 5)?;
        let edits = Edits::from(args)?;
        let all = args.flag("all");
        let ice = args.flag("ice");
        let current = args.flag("current");
        args.done()?;
        let mut world = run::begin(&setup)?;
        let mut kept = Seen::default();
        let rivers = world.land().reaches.iter().filter(|(_, r)| !r.tidal).count();
        println!("{} stretches of river, {:.0} km of them, half of them over {:.1} m wide", rivers, world.land().reaches.iter().map(|(_, r)| r.line.length_m()).sum::<f64>() / 1000.0, middle(world.land().reaches.iter().map(|(_, r)| r.wide_m).collect()));
        if ice { say_usual(&world); }
        dug(&world);
        for _ in 0..years {
            let mut year = Year::default();
            let mut months: BTreeMap<LinkId, [[f32; 2]; 12]> = BTreeMap::new();
            loop {
                let day = world.today() + 1;
                let changes = edits.on(day, &world);
                world.day(&changes).map_err(|why| run::why_stopped(&why, &setup, world.board()))?;
                year.look(&world, &mut kept, all);
                if ice { boats(&world, &mut months); }
                if ice && day.is_month_end() { say_month(&world); }
                if day.is_year_end() { break; }
            }
            year.say(&world, rivers);
            if current { of_current(&world); }
            dug(&world);
            if ice { say_boats(&world, &months); }
        }
        nets(&world);
        Ok(())
    },
};

/// What has been dug so that the land bears more.
fn dug(world: &World) {
    let farms: Vec<Vec<(String, f64)>> = world.board().towns_alive().map(|(t, _)| world.thinks(Party::Farms(t))).collect();
    let of = |what: &str| farms.iter().flatten().filter(|t| t.0 == what).map(|t| t.1).sum::<f64>();
    let board = world.board();
    let villages = board.villages_alive().filter(|(_, v)| v.people > 0).count();
    let without = board.villages_alive().filter(|(_, v)| v.people > 0).filter(|(id, _)| board.wells.as_ref().is_some_and(|w| w.binary_search(id).is_err())).count();
    println!("  {}  {villages} villages, {without} of them without a well", written(world.today()));
    println!(
        "  {}  {:.0} ha ploughed; {:.0} ha drained, of {:.0} that are wet; {:.0} of them behind banks, of {:.0} lower than the river, {:.0} with pumps; {:.0} ha watered, {:.0} of them far from the river; {:.0} ha of terraces",
        written(world.today()), of("ground.ploughed"), of("ground.drained"), of("ground.wet"), of("ground.low_drained"), of("ground.low"), of("ground.pumped"), of("ground.watered"), of("ground.led_far"), of("ground.stepped")
    );
}

fn middle(mut list: Vec<f32>) -> f32 {
    list.sort_by(f32::total_cmp);
    list.get(list.len() / 2).copied().unwrap_or(0.0)
}

/// What stood when the last line about it was written.
#[derive(Default)]
struct Seen { metres: BTreeMap<(TownId, BuildId), f32>, walls: usize, dams: usize }

#[derive(Default)]
struct Year { over: BTreeMap<ReachId, f32>, floods: u32, held: u32, ha: f32, lost: f32 }

impl Year {
    fn look(&mut self, world: &World, kept: &mut Seen, all: bool) {
        let (board, facts, day) = (world.board(), world.facts(), world.today());
        for f in board.floods.iter().filter(|f| f.over == Some(day)) {
            self.floods += 1;
            self.held += u32::from(f.held);
            self.ha += f.ha;
            self.lost += f.lost;
            let most = self.over.entry(f.reach).or_default();
            *most = most.max(f.peak_m);
            if all {
                let r = &world.land().reaches[f.reach];
                let (x, y) = r.line.at(r.line.length_m() / 2.0).map_or((0.0, 0.0), |m| m.0.m());
                println!("    {}  at {:.1},{:.1} a river {:.0} m wide stood {:.2} m over its banks for {} days: {:.0} ha, {:.0} pounds of crops{}", written(f.began), x / 1000.0, y / 1000.0, r.wide_m, f.peak_m, day - f.began, f.ha, f.lost, if f.held { ", behind its wall" } else { "" });
            }
        }
        for n in &board.nets {
            let was = kept.metres.entry((n.town, n.build)).or_default();
            if n.metres != *was {
                println!("    {}  {} in {}: {:.1} km in {} streets, before {:.0} homes, {:.0}% of the town and {:.0}% of its villages; {:.2} pounds a year for a home", written(day), facts.builds[n.build].name, board.towns[n.town].name, n.metres / 1000.0, n.streets.len(), n.homes, n.reach[0] * 100.0, n.reach[1] * 100.0, n.charge);
                *was = n.metres;
            }
        }
        if board.walls.len() != kept.walls {
            if board.walls.len() < kept.walls { println!("    {}  a wall is no wall any more; {} stand", written(day), board.walls.len()); }
            if let Some(w) = board.walls.iter().max_by_key(|w| w.since).filter(|_| board.walls.len() > kept.walls) {
                let r = &world.land().reaches[w.reach];
                let m = w.stands.map_or(r.line.length_m() / 2.0, |(m, _)| (m[0] + m[1]) as f64 / 2.0);
                let near = r.line.at(m).map(|m| m.0).unwrap_or_default();
                let (x, y) = near.m();
                println!("    {}  at {:.1},{:.1} a wall of {:.1} km, {:.1} m high, {}", written(day), x / 1000.0, y / 1000.0, w.metres / 1000.0, w.high_m, w.town.map_or("along the fields".to_string(), |t| format!("before {}", board.towns[t].name)));
            }
            kept.walls = board.walls.len();
        }
        let dams = world.land().lakes.iter().filter(|(_, l)| l.dam.is_some()).count();
        if dams != kept.dams {
            if let Some((_, l)) = world.land().lakes.iter().filter(|(_, l)| l.dam.is_some()).last() {
                let (x, y) = l.edge.middle().m();
                println!("    {}  {dams} lakes behind dams, the last of {:.0} ha at {:.1},{:.1}", written(day), l.edge.area_m2() / 10_000.0, x / 1000.0, y / 1000.0);
            }
            kept.dams = dams;
        }
    }

    fn say(&self, world: &World, rivers: usize) {
        let peaks: Vec<f32> = self.over.values().copied().collect();
        let most = peaks.iter().copied().fold(0.0, f32::max);
        println!(
            "{}  {} floods on {} stretches, {:.0}% of all; half of them under {:.2} m, the highest {:.2} m; {} held by walls; {:.0} ha, {:.0} pounds of crops; {} walls",
            world.today().year(), self.floods, self.over.len(), 100.0 * self.over.len() as f64 / rivers.max(1) as f64, middle(peaks), most, self.held, self.ha, self.lost, world.board().walls.len()
        );
    }
}

/// What a boat could load on each water today, and whether ice stopped it.
fn boats(world: &World, months: &mut BTreeMap<LinkId, [[f32; 2]; 12]>) {
    let (day, m) = (world.today(), world.today().month().0 as usize);
    let days = day.month().days() as f32;
    for (id, l) in world.ways().links.iter().filter(|(_, l)| l.closed.is_none()) {
        let Some(w) = l.water else { continue };
        let of = &mut months.entry(id).or_insert([[0.0; 2]; 12])[m];
        of[0] += w.today as f32 / 255.0 / days;
        if w.today == 0 { of[1] += 1.0; }
    }
}

/// How much water there is on which boats go, and in which months of a usual year.
fn say_usual(world: &World) {
    let mut kinds: BTreeMap<WayKindId, (f64, [f64; 12])> = BTreeMap::new();
    for (_, l) in world.ways().links.iter().filter(|(_, l)| l.water.is_some()) {
        let k = kinds.entry(l.kind).or_default();
        k.0 += l.length_m / 1000.0;
        for m in 0..12 { k.1[m] += l.boats[m] as f64 / 2.55 * l.length_m / 1000.0; }
    }
    for (k, (km, months)) in kinds { println!("  {:.0} km of {}, on which boats load in 100, January to December: {}", km, world.facts().way_kinds[k].name, months.map(|m| format!("{:.0}", m / km)).join(" ")); }
}

/// What went by water and by land this month, and what somebody lays in for the weeks to come.
fn say_month(world: &World) {
    let (board, facts, ways) = (world.board(), world.facts(), world.ways());
    let mut by: BTreeMap<WayKindId, [f64; 2]> = BTreeMap::new();
    for (_, l) in ways.links.iter().filter(|(_, l)| l.closed.is_none()) {
        let k = by.entry(l.kind).or_default();
        // Without the carts of the farms, which only go to their own market.
        k[0] += (l.tonnes[0] + l.tonnes[1] - l.near[0]).max(0.0) as f64 * l.length_m / 1000.0;
        k[1] += if l.water.is_some_and(|w| w.today == 0) { l.length_m / 1000.0 } else { 0.0 };
    }
    let went: Vec<String> = by.iter().filter(|(_, k)| k[0] >= 0.5).map(|(k, x)| format!("{} {:.0} t km a day{}", facts.way_kinds[*k].name, x[0], if x[1] > 0.0 { format!(" ({:.0} km under ice)", x[1]) } else { String::new() })).collect();
    let detours: usize = board.detours.rows().iter().map(|d| d.loads.iter().filter(|r| r.1.as_ref().is_none_or(|r| !r.links.iter().any(|l| ways.links[l.0].water.is_some()))).count()).sum();
    let mut lines: Vec<(f64, String)> = board
        .ahead
        .iter()
        .filter_map(|l| {
            let w = board.wares[(l.town, facts.ware(facts::Ware::Good(l.good)))];
            let uses = w.used.to_f64().0.max(w.sold.to_f64().0) * rate::WEEK / rate::MONTH;
            let price = w.price?.to_f64();
            let most = l.by_month.iter().copied().fold(0.0, f32::max);
            (uses > 0.0).then(|| ((most - l.today).max(0.0) as f64 * l.part as f64 * uses, format!("{} in {}: to bring it costs {:.0}% of its price today and {:.0}% in the worst month; {:.0}% of it comes so; {:.1} weeks lie there", facts.goods[l.good].name, board.towns[l.town].name, 100.0 * l.today as f64 / price, 100.0 * most as f64 / price, l.part * 100.0, w.stored.to_f64() / uses)))
        })
        .collect();
    lines.sort_by(|a, b| b.0.total_cmp(&a.0));
    // Weeks of sale on each shelf, as they are and as the merchant means it for the winter. Every shelf counts alike.
    let (mut laid, mut has, mut shelves) = (0.0, 0.0, 0.0);
    for n in 0.. {
        let who = Party::Merchant(MerchantId(n));
        if world.books().purses_of(who).is_empty() { break; }
        let thinks = world.thinks(who);
        let of = |shelf: &str, what: &str| thinks.iter().find(|t| t.0 == format!("{shelf}.{what}")).map_or(0.0, |t| t.1);
        for shelf in thinks.iter().filter_map(|t| t.0.strip_suffix(".laid")).filter(|s| of(s, "seasonal") > 0.0) {
            let weeks = |much: f64| (much / of(shelf, "sells").max(1.0e-9)).min(52.0);
            laid += weeks(of(shelf, "laid"));
            has += weeks(of(shelf, "has"));
            shelves += 1.0;
        }
    }
    println!("  {}  {}; {detours} ways between towns lead round the ice; on shelves that are filled by water lie {:.1} weeks, and {:.1} are meant for the months in which it is shut", written(world.today()), went.join(", "), has / f64::max(shelves, 1.0), laid / f64::max(shelves, 1.0));
    for (_, l) in lines.iter().take(4) { println!("      {l}"); }
}

fn say_boats(world: &World, months: &BTreeMap<LinkId, [[f32; 2]; 12]>) {
    let line = |list: &[f32; 12]| list.iter().map(|x| format!("{:>4.0}", x)).collect::<String>();
    let mut rows: Vec<(LinkId, &ways::Link, ways::Water)> = world.ways().links.iter().filter(|(id, _)| months.contains_key(id)).filter_map(|(id, l)| Some((id, l, l.water?))).collect();
    rows.sort_by(|a, b| (a.1.kind, b.1.length_m).partial_cmp(&(b.1.kind, a.1.length_m)).unwrap_or(std::cmp::Ordering::Equal));
    println!("  what boats load, in 100 of a full load, and days under ice, January to December");
    let mut kinds: BTreeMap<WayKindId, (f64, [[f32; 12]; 4])> = BTreeMap::new();
    for (n, (id, l, w)) in rows.iter().enumerate() {
        let seen = &months[id];
        let of = [w.open.map(|x| x as f32 / 2.55), l.boats.map(|x| x as f32 / 2.55), seen.map(|x| x[0] * 100.0), seen.map(|x| x[1])];
        let k = kinds.entry(l.kind).or_default();
        k.0 += l.length_m;
        for i in 0..4 { for m in 0..12 { k.1[i][m] += of[i][m] * l.length_m as f32; } }
        if n % (rows.len() / 12).max(1) != 0 { continue; }
        let (x, y) = l.line.at(l.length_m / 2.0).map_or((0.0, 0.0), |m| m.0.m());
        println!("  {} at {:.1},{:.1}, {:.0} km, {:.1} m deep", world.facts().way_kinds[l.kind].name, x / 1000.0, y / 1000.0, l.length_m / 1000.0, w.deep_m);
        for (name, list) in ["usually open", "usual load", "load now", "days of ice"].iter().zip(&of) { println!("    {name:<13}{}", line(list)); }
    }
    for (kind, (long, sums)) in &kinds {
        println!("  all of {}, {:.0} km", world.facts().way_kinds[*kind].name, long / 1000.0);
        for (name, list) in ["usually open", "usual load", "load now", "days of ice"].iter().zip(sums) { println!("    {name:<13}{}", line(&list.map(|x| x / *long as f32))); }
    }
}

fn nets(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let thirst = board.thirst.iter().fold((0.0, ByYear::NONE), |s, t| (s.0 + t.ha, s.1 + t.a_year));
    println!("\nFarmers would water {:.0} ha more along {} stretches of river that have no water for it in summer, and gain {:.0} pounds a year; {} lakes let water down to fields", thirst.0, board.thirst.len(), thirst.1, board.dams.len());
    let power = board.mills.iter().fold((0.0, 0.0), |s, (_, m)| (s.0 + m.kw, s.1 + m.taken_kw));
    println!("Mills share {:.0} kW of falling water and use {:.0} of it", power.0, power.1);
    println!("Lakes of towns: {}", if board.town_lakes.is_empty() { "none".to_string() } else { board.town_lakes.iter().map(|(t, m3)| format!("{:.1} million cubic metres for {}", m3 / 1.0e6, board.towns[*t].name)).collect::<Vec<_>>().join(", ") });
    let mut public: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, s) in world.land().sites.iter().filter(|(_, s)| s.gone.is_none()) { if let land::SiteUse::Public(b) = s.what { *public.entry(facts.builds[b].name.as_str()).or_default() += 1; } }
    if let Some((_, w)) = world.land().sites.iter().filter(|(_, s)| s.gone.is_none() && matches!(s.what, land::SiteUse::Public(b) if facts.builds[b].name == "well_shaft")).last() { println!("The last well is at {}", place(w.gate)); }
    println!("\nWhat is there for everybody: {}", public.iter().map(|(name, n)| format!("{n} {name}")).collect::<Vec<_>>().join(", "));
    // How many of each kind, and where the longest is.
    let mut bridges: BTreeMap<&str, (usize, f64, Spot)> = BTreeMap::new();
    for (_, l) in world.ways().links.iter().filter(|(_, l)| l.closed.is_none()) {
        for p in l.pieces.iter().filter(|p| p.what == ways::PieceWhat::Bridge) {
            let Some(b) = p.by.or(facts.way_kinds[l.kind].bridge) else { continue };
            let (long, at) = (f64::from(p.to_m - p.from_m), l.line.at(f64::from(p.from_m + p.to_m) / 2.0).map_or(Spot::default(), |m| m.0));
            let e = bridges.entry(facts.builds[b].name.as_str()).or_insert((0, 0.0, at));
            e.0 += 1;
            if long > e.1 { (e.1, e.2) = (long, at); }
        }
    }
    println!("Bridges: {}", bridges.iter().map(|(name, (n, long, at))| format!("{n} {name}, the longest of {long:.0} m at {}", place(*at))).collect::<Vec<_>>().join("; "));
    for (what, lines) in [("trams", &board.trams), ("buses", &board.buses)] {
        let mut by_town: BTreeMap<TownId, (usize, f64)> = BTreeMap::new();
        for l in lines { let t = by_town.entry(l.town).or_default(); (t.0, t.1) = (t.0 + 1, t.1 + l.km.to_f64().0); }
        println!("By {what}: {}", if by_town.is_empty() { "nobody".to_string() } else { by_town.iter().map(|(t, (n, km))| format!("{} {km:.0} km a day on {n} ways", board.towns[*t].name)).collect::<Vec<_>>().join(", ") });
    }
    // What comes out of the taps, and what the pails cost beside it.
    println!("\nWater works of the councils: what they could lift in a month with what the river has, mean to lift, and sold in the last one; what they ask for a measure; what one fetches at the market, by whom, and how much was wanted in vain");
    for p in world.pumps() {
        let name = &board.towns[p.town].name;
        let good = p.recipe.map(|r| facts.recipes[r].makes[0].0);
        let ware = good.map(|g| &board.wares[(p.town, facts.ware(facts::Ware::Good(g)))]);
        let price = |x: Option<Price>| x.map_or("-".to_string(), |p| format!("{:.2}", p.to_f64()));
        let burns: Vec<String> = p.goods.iter().map(|(g, m, lies)| format!("{} {m:.2} a month, {lies:.2} there at {}", facts.goods[*g].name, price(board.wares[(p.town, facts.ware(facts::Ware::Good(*g)))].price))).collect();
        println!(
            "  {name:<18} of {:.2} by {}: could {:.1}, means {:.1}, sold {:.1} at {:.2} or more, {:.0} in 100 of it done; the market {} for {:.1} used, {:.1} in vain; takes {}",
            p.size, p.recipe.map_or("nothing", |r| facts.recipes[r].name.as_str()), p.could, p.means, p.sold, p.least, p.share * 100.0, price(ware.and_then(|w| w.price)), ware.map_or(0.0, |w| w.used.to_f64().0), ware.map_or(0.0, |w| w.lacking().to_f64().0), burns.join("; ")
        );
    }
    println!("\nWhat lies in the streets");
    if board.nets.is_empty() { println!("  nothing"); }
    for n in &board.nets {
        let goods: Vec<GoodId> = facts.goods.iter().filter(|(_, g)| g.laid_as == Some(n.build)).map(|g| g.0).collect();
        let joined = board.living.get(n.town).map_or(0.0, |l| l.joined.iter().filter(|j| goods.contains(&j.0)).map(|j| j.1).fold(0.0, f32::max));
        println!("  {:<18} {:<22} {:>6.1} km {:>4} streets {:>7.0} homes before it, {:>4.0}% of all homes joined, {:?}", board.towns[n.town].name, facts.builds[n.build].name, n.metres / 1000.0, n.streets.len(), n.homes, joined * 100.0, n.owner);
    }
}

/// Kilometres from the middle of the region, as `iso-run view --at` takes them.
fn place(at: Spot) -> String {
    let (x, y) = at.km();
    format!("{x:.2},{y:.2}")
}

/// Every way of making current in each town and what stops it, and the best valley near by.
fn of_current(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    println!("\nCurrent, town by town");
    let Some(good) = facts.goods.iter().find(|(_, g)| g.is_current()).map(|g| g.0) else { return println!("  nobody makes any") };
    let price = |x: Option<Price>| x.map_or("-".to_string(), |p| format!("{:.3}", p.to_f64()));
    for (town, line) in board.towns_alive() {
        let w = &board.wares[(town, facts.ware(facts::Ware::Good(good)))];
        println!("  {}: a {} fetches {}, {:.0} used in a month and {:.0} in vain", line.name, facts.goods[good].name, price(w.price.or(w.slow)), w.used.to_f64(), w.lacking().to_f64());
        for v in world.valleys(town) {
            println!("      a valley at {}: {:.0} kW behind a wall of {:.0} m, a lake of {:.2} million m3, {:.0} pounds for what is drowned and {:.0} for a bank beyond the bill; all of it {:.0}, and {:.3} for a megawatt hour", place(v.at), v.kw, v.high_m, v.m3 / 1.0e6, v.drowned, v.beyond, v.cost, v.each);
        }
        for w in world.ways_to(town, good) { println!("      {:<8}{:<44} {}: {}", w.kind, facts.recipes[w.recipe].name, w.stops, w.says); }
    }
}
