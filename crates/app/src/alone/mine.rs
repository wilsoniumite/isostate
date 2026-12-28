//! One mine, year by year: how deep it has got, how poor its ore, what it brings up, how large
//! its hole and its tip are, and what happened to it.

use super::Command;
use super::names::{Plain, written};
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use crate::pace::now;
use base::*;
use board::{Board, Happening, Thing, WorksLine, WorksState};
use std::collections::BTreeMap;
use world::{Fair, World};

pub(crate) const MINE: Command = Command {
    name: "mine",
    short: "follows one mine from year to year",
    help: concat!(
        "
iso-run mine: lives a region to a year and tells the life of one mine in it, a line for each
year and whatever happened to it in between. Without --good or --name it is the one that brought
up most ore for its kind and was at work in most years.

  iso-run mine --quick --number 7 --before 0 --to 1800
  iso-run mine --quick --number 7 --before 0 --to 1800 --good black_coal
  iso-run mine --quick --number 7 --before 0 --to 1800 --list

  --to YEAR           lives until the end of the year before it (default 1790)
  --good NAME         the best mine of this good
  --name NAME         the mine of this name, or of this number in the list
  --list              all mines and rows of pits there ever were, and which of them had the
                      longest life, instead of one
  --fair              everything can be had and sold in every town at what it costs to make,
                      so that a mine can be watched while the rest of the country is not well
  --price GOOD=YEAR:TIMES[,YEAR:TIMES]
                      with --fair, so many times its cost from that year on. Can be given
                      several times: black_coal=1770:0.6,1785:1.5
  --commons           where the villages dig for themselves, on the last day; where people have dug and left; and
                      where the next tonne of what somebody always buys, such as silver ore, brings more than it costs
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let to: i32 = args.number("to", 1790)?;
        let good = args.text("good")?;
        let name = args.text("name")?;
        let turns = args.texts("price")?.iter().map(|t| Fair::turn(t, &setup.facts)).collect::<Result<Vec<_>, _>>()?;
        let mut fair = args.flag("fair").then(|| Fair::new(turns));
        let (list, commons) = (args.flag("list"), args.flag("commons"));
        args.done()?;
        let good = good.map(|g| setup.facts.good(&g).ok_or(format!("there is no good {g}"))).transpose()?;
        let mut world = begin(&setup)?;
        let mut lives: BTreeMap<WorksId, Life> = BTreeMap::new();
        let begun = now();
        let mut stopped = None;
        while world.today() + 1 < Day::of(to, Month(0), 1) {
            if let Some(fair) = &mut fair { fair.open(&mut world); }
            match world.day(&[]) {
                Ok(done) => {
                    for h in done.happenings {
                        if let Some(id) = h.of.iter().find_map(|t| if let Thing::Works(id) = t { Some(*id) } else { None }) { lives.entry(id).or_default().told.push(h); }
                    }
                }
                Err(why) => {
                    stopped = Some(why_stopped(&why, &setup, world.board()));
                    break;
                }
            }
            if world.today().is_year_end() {
                // Of one that has been gone for years the board has no more than a stone. What it dug stands in the years before.
                for (id, w) in world.board().works.iter().filter(|(_, w)| w.lode.is_some() && !w.now.is_over()) { lives.entry(id).or_default().years.push(year_of(w, world.board(), &setup, world.today().year())); }
                eprintln!("    {} in {:.0} s", world.today().year(), begun.elapsed().as_secs_f64());
            }
        }
        lives.retain(|_, l| !l.years.is_empty());
        let board = world.board();
        let names = Plain { board: Some(board), ..setup.names() };
        if commons { villages(&world, &setup); places_left(&world, &setup); }
        // The good that a mine was sunk for does not change.
        let of = |id: WorksId| lives[&id].years.last().map(|y| y.good);
        let mut best: Vec<WorksId> = lives.keys().copied().filter(|id| good.is_none_or(|g| of(*id) == Some(Some(g)))).collect();
        best.sort_by(|a, b| lives[b].worth_telling().total_cmp(&lives[a].worth_telling()).then(a.cmp(b)));
        if list { table(&best, &lives, &world, &setup); }
        let one = match &name {
            Some(n) => best.iter().copied().find(|id| board.works[*id].name == *n || id.0.to_string() == *n),
            None => best.first().copied(),
        };
        match one {
            Some(id) if !list => tell(id, &lives[&id], board, &names),
            None => println!("There was no such mine."),
            _ => {}
        }
        stopped.map_or(Ok(()), Err)
    },
};

/// What is kept of each mine for a year.
struct Year { year: i32, state: WorksState, good: Option<GoodId>, way: String, hands: f32, depth_m: f32, grade: f32, dug_t: f64, hole_m3: f32, tip_m3: f32, price: Option<f64>, earns: f32 }

#[derive(Default)]
struct Life { years: Vec<Year>, told: Vec<Happening> }

impl Life {
    /// Years at work, and more for one that went deeper, stood still and was opened again.
    fn worth_telling(&self) -> f64 {
        let runs = |y: &Year| matches!(y.state, WorksState::Running | WorksState::Slack);
        let at_work = self.years.iter().filter(|y| runs(y)).count() as f64;
        let turns = self.years.windows(2).filter(|w| runs(&w[0]) != runs(&w[1])).count() as f64;
        let deep = |y: Option<&Year>| y.map_or(0.0, |y| y.depth_m as f64);
        at_work + 3.0 * turns + maths::sqrt((deep(self.years.last()) - deep(self.years.first())).max(0.0)) + if self.dug() > 0.0 { maths::ln(1.0 + self.dug()) * 0.1 } else { -1000.0 }
    }
    fn dug(&self) -> f64 { self.years.last().map_or(0.0, |y| y.dug_t) - self.years.first().map_or(0.0, |y| y.dug_t) }
}

fn year_of(w: &WorksLine, board: &Board, setup: &Setup, year: i32) -> Year {
    let facts = &setup.facts;
    let good = w.makes.first().map(|m| facts.recipes[m.recipe].main());
    let way = w.makes.iter().max_by(|a, b| a.a_month.total_cmp(&b.a_month)).map_or(String::new(), |m| {
        let r = &facts.recipes[m.recipe];
        format!("{} in {}", facts::load::plain_name(&r.name), r.plant.map_or("", |p| facts.builds[p].name.as_str()))
    });
    let price = good.and_then(|g| board.wares[(w.town, facts.find.good_ware[g])].price).map(|p| p.to_f64());
    Year { year, state: w.state, good, way, hands: w.hands, depth_m: w.depth_m, grade: w.grade, dug_t: w.dug_t, hole_m3: w.hole_m3, tip_m3: w.tip_m3, price, earns: w.earns }
}

/// Kilometres east and north of the middle, as `iso-run view --at` takes them.
fn at(spot: Spot) -> String { format!("{:.1},{:.1}", spot.x as f64 / 100_000.0, spot.y as f64 / 100_000.0) }

fn table(best: &[WorksId], lives: &BTreeMap<WorksId, Life>, world: &World, setup: &Setup) {
    let board = world.board();
    println!("{:>6} {:<14} {:<16} {:<16} {:>5} {:>8} {:>13} {:>9} {:>9} {:>6}  {:<10} {}", "number", "name", "good", "town", "years", "of them", "metres down", "tonnes", "hole m3", "hands", "at", "today");
    for id in best {
        let l = &lives[id];
        let (Some(first), Some(last)) = (l.years.first(), l.years.last()) else { continue };
        let runs = l.years.iter().filter(|y| matches!(y.state, WorksState::Running | WorksState::Slack)).count();
        let w = &board.works[*id];
        let good = l.years.iter().rev().find_map(|y| y.good).map_or("", |g| setup.facts.goods[g].name.as_str());
        println!(
            "{:>6} {:<14} {good:<16} {:<16} {:>5} {runs:>8} {:>13} {:>9} {:>9.0} {:>6.0}  {:<10} {:?}",
            id.0,
            if w.name.is_empty() { "(small pits)" } else { &w.name },
            board.towns[w.town].name,
            l.years.len(),
            format!("{:.0} to {:.0}", first.depth_m, last.depth_m),
            tonnes(l.dug()),
            last.hole_m3,
            l.years.iter().map(|y| y.hands).fold(0.0, f32::max),
            w.site.and_then(|s| world.land().sites.get(s)).map_or(String::new(), |s| at(s.gate)),
            w.state,
        );
    }
    println!("{} mines and rows of pits in all", best.len());
}

fn tell(id: WorksId, life: &Life, board: &Board, names: &Plain) {
    let w = &board.works[id];
    let bed = w.lode.map(|b| b.0.to_string()).unwrap_or_default();
    println!("\n{}, number {}, near {}, on bed {bed}", if w.name.is_empty() { "A row of small pits" } else { &w.name }, id.0, board.towns[w.town].name);
    println!("{:<5} {:<9} {:>6} {:>7} {:>6} {:>10} {:>11} {:>10} {:>9} {:>9} {:>9}  {}", "year", "", "hands", "metres", "ore %", "tonnes", "in all", "hole m3", "tip m3", "price", "earned", "way");
    let mut told = life.told.iter().peekable();
    let mut before = None;
    for y in &life.years {
        while let Some(h) = told.next_if(|h| h.day.year() <= y.year) {
            let because = h.because.as_ref().map(|b| format!(". {}", names.say(b))).unwrap_or_default();
            println!("      {}  {}{because}", written(h.day), names.say(&h.said));
        }
        let dug = before.map_or(0.0, |b: f64| y.dug_t - b);
        before = Some(y.dug_t);
        println!(
            "{:<5} {:<9} {:>6.0} {:>7.1} {:>6.2} {:>10} {:>11} {:>10.0} {:>9.0} {:>9} {:>9.0}  {}",
            y.year,
            format!("{:?}", y.state).to_lowercase(),
            y.hands,
            y.depth_m,
            y.grade * 100.0,
            tonnes(dug),
            tonnes(y.dug_t),
            y.hole_m3,
            y.tip_m3,
            y.price.map_or("-".to_string(), |p| format!("{p:.2}")),
            y.earns,
            y.way,
        );
    }
}

fn places_left(world: &World, setup: &Setup) {
    let (board, beds) = (world.board(), &world.land().beds);
    let name = |bed: BedId| &setup.facts.ores[beds[bed].bed.ore].name;
    println!("\nWhere people have dug and left\n{:<16} {:<16} {:>7} {:>10} {:>9} {:>9} {:>10} {:>9}  at", "town", "ore", "metres", "dug, t", "of the bed", "hole m3", "tip m3", "left, t");
    for (town, bed, spot, l) in world.left_places() {
        let was: f64 = beds[bed].bed.tonnes.iter().sum();
        println!("{:<16} {:<16} {:>7.0} {:>10} {:>9.2} {:>9.0} {:>10.0} {:>9}  {}", board.towns[town].name, name(bed), l.depth_m, tonnes(l.dug_t), l.dug_t / was.max(1.0), l.hole_m3, l.tip_m3, tonnes(beds[bed].left.iter().map(|a| a.to_f64()).sum()), at(spot));
    }
    println!("\nWhere the next tonne brings more than it costs, because somebody always buys what is made of it\n{:<16} {:<16} {:>7} {:>8} {:>10} {:>10}  at", "town", "ore", "metres", "ore %", "costs, £", "brings, £");
    for b in world.bonanzas().iter().take(40) { println!("{:<16} {:<16} {:>7.0} {:>8.3} {:>10.0} {:>10.0}  {}", board.towns[b.town].name, name(b.bed), b.deep_m, b.rock * 100.0, b.each, b.brings, at(b.at)); }
}

/// Tonnes, of silver ore as of coal.
fn tonnes(t: f64) -> String { if t.abs() < 0.0005 { "0".to_string() } else if t.abs() < 10.0 { format!("{t:.3}") } else { format!("{t:.0}") } }

fn villages(world: &World, setup: &Setup) {
    let board = world.board();
    println!("\nWhere the villages dig for themselves\n{:<16} {:<16} {:>7} {:>6} {:>9} {:>10} {:>9}  {}", "town", "good", "metres", "ore %", "cart, £/t", "hole m3", "tip m3", "at and whose ground");
    for c in &board.commons {
        let good = &setup.facts.goods[setup.facts.ores[world.land().beds[c.bed].bed.ore].good].name;
        println!("{:<16} {good:<16} {:>7.1} {:>6.1} {:>9.2} {:>10.0} {:>9.0}  {} {:?}", board.towns[c.town].name, c.depth_m, c.grade * 100.0, c.cart, c.hole_m3, c.tip_m3, at(c.at), c.owner);
    }
}
