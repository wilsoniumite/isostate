//! Houses that are built to let: what a room brings beside what one costs, how many rooms stand empty and
//! how many are wanted, what is begun and what of it is ever finished, and the coin that lies in it.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::{ProjectState, ProjectWhat};
use books::{Leased, Terms};
use std::collections::{BTreeMap, BTreeSet};
use world::World;

pub(crate) const HOUSING: Command = Command {
    name: "housing",
    short: "what a room lets for beside what one costs to build, and what becomes of the houses that are begun",
    help: concat!(
        "
iso-run housing: lives a region and says every few months, for all of it: rooms, how many of them stand
empty and how many are wanted in vain; what a room lets for in a year, what it has to bring for a new house
to pay, what one costs to build and what it is worth to its builder; the houses begun, finished and given up since the last
count, those that stand open and since when; how many a year that is for a hundred houses that stand; the
coin at sites and in plans; and how many people have no roof. Means over towns are weighed by their rooms.

  iso-run housing --quick --number 5 --cut 120,160 --before 0 --to 1753

  --to YEAR           lives until the end of the year before it (default 1753)
  --every N           months from one count to the next (default 6)
  --towns             a line for every town
  --kinds             a line for every kind of house in the streets and in the lanes: begun, finished, given up and open since the first day
  --rows N            the N rows that have stood open longest: how far they are, what they wait for and what is in the purse
  --edits FILE        changes made on the way
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let to: i32 = args.number("to", 1753)?;
        let every: u32 = args.number("every", 6)?.max(1);
        let (towns, kinds, rows): (bool, bool, usize) = (args.flag("towns"), args.flag("kinds"), args.number("rows", 0)?);
        let edits = Edits::from(args)?;
        args.done()?;
        let mut world = begin(&setup)?;
        let last = Day::of(to, Month(0), 1);
        let mut was = Homes::of(&world, &Homes::default());
        // Prices and leases are there from the first week on.
        let (mut months, mut days) = (0, 0);
        while world.today() + 1 < last {
            let due = edits.on(world.today() + 1, &world);
            world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))?;
            days += 1;
            if world.today().is_month_end() { months += 1; }
            let counts = days == 14 || world.today().is_month_end() && months % every == 0 || world.today() + 1 >= last;
            if counts { was = tell(&world, &was, towns, kinds); oldest(&world, rows); }
        }
        Ok(())
    },
};

/// Houses in streets by what has become of them, since the first day.
#[derive(Clone, Default)]
struct Homes { day: Option<Day>, begun: u32, paper: u32, finished: u32, given_up: u32, by: BTreeMap<(bool, BuildId), [u32; 4]>, open: Vec<(i32, u32)>, places: [Place; 2], over: BTreeSet<ProjectId> }

/// The houses in the streets of the towns, or in the lanes of their villages: how many were ordered, finished and given up, and for how many days those
/// were on the way that were finished, and those that stand open.
#[derive(Clone, Default)]
struct Place { begun: u32, finished: u32, given_up: u32, took: Vec<(i32, u32)>, open: Vec<(i32, u32)> }

/// Months within which half of so many houses were ready, or for which half of them have stood open.
fn half_of(days: &[(i32, u32)]) -> f64 {
    let mut all = days.to_vec();
    all.sort_unstable();
    let (whole, mut sum) = (all.iter().map(|d| d.1).sum::<u32>(), 0);
    all.iter().find(|d| { sum += d.1; sum * 2 >= whole }).map_or(0.0, |d| d.0 as f64 / rate::MONTH)
}

impl Homes {
    fn of(world: &World, was: &Homes) -> Homes {
        let mut h = Homes { day: Some(world.today()), over: was.over.clone(), ..Homes::default() };
        for (n, place) in h.places.iter_mut().enumerate() { place.took.clone_from(&was.places[n].took); }
        for (id, p) in world.board().projects.iter() {
            let ProjectWhat::Homes { build, count, street, .. } = p.what else { continue };
            let lane = street.is_some_and(|s| world.board().rooms_of(s) == facts::RoomKind::Lane);
            let place = &mut h.places[lane as usize];
            place.begun += count;
            match p.state {
                ProjectState::Finished => {
                    place.finished += count;
                    // On which day is not written down, so it is as fine as the counts are.
                    if h.over.insert(id) { place.took.push((world.today() - p.since, count)); }
                }
                ProjectState::GivenUp => place.given_up += count,
                _ => place.open.push((world.today() - p.since, count)),
            }
            let by = h.by.entry((lane, build)).or_default();
            (h.begun, by[0]) = (h.begun + count, by[0] + count);
            if p.state == ProjectState::Waiting || p.state == ProjectState::GivenUp && !p.has_walls() { h.paper += count; }
            match p.state {
                ProjectState::Finished => (h.finished, by[1]) = (h.finished + count, by[1] + count),
                ProjectState::GivenUp => (h.given_up, by[2]) = (h.given_up + count, by[2] + count),
                ProjectState::Waiting | ProjectState::Rising | ProjectState::Stopped => {
                    by[3] += count;
                    h.open.push((world.today() - p.since, count));
                }
            }
        }
        h.open.sort_unstable();
        h
    }
    fn stand_open(&self) -> u32 { self.open.iter().map(|o| o.1).sum() }
    /// Months for which half of the houses that stand open have done so.
    fn half_open_for(&self) -> f64 {
        let (all, mut sum) = (self.stand_open(), 0);
        self.open.iter().find(|o| { sum += o.1; sum * 2 >= all }).map_or(0.0, |o| o.0 as f64 / rate::MONTH)
    }
}

/// The rows that have stood open longest.
fn oldest(world: &World, many: usize) {
    if many == 0 { return; }
    let (board, facts) = (world.board(), world.facts());
    let mut rows: Vec<_> = world.sites_wait().into_iter().filter_map(|w| { let p = board.projects.get(w.0)?; if let ProjectWhat::Homes { build, count, street, .. } = p.what { Some((p, w, build, count, street)) } else { None } }).collect();
    rows.sort_by_key(|r| (r.0.since, r.1.0));
    println!("    ordered      town              houses                         done  spent   to pay   purse  hands  state     waits for");
    for (p, w, build, count, street) in rows.into_iter().take(many) {
        let has: f64 = world.books().purses_of(Party::Project(w.0)).iter().map(|p| world.books().coin(*p).to_f64()).sum();
        let at = street.map_or(String::new(), |s| format!("street {}", s.0));
        println!("    {:<12} {:<17} {:>3} {:<25} {:>5.0}% {:>6.0} {:>7.0} {:>8.0} {:>6.1}  {:<9} {} {at}", written(p.since), board.towns[w.1].name, count, facts.builds[build].name, 100.0 * p.share_done, p.spent.to_f64(), w.3, has, p.hands, format!("{:?}", p.state), w.2.map_or("-", |g| facts.goods[g].name.as_str()));
    }
}

/// Street by street: rooms that are let there, and those in which no owner lives.
fn let_out(world: &World) -> BTreeMap<StreetId, [f64; 2]> {
    let mut out: BTreeMap<StreetId, [f64; 2]> = BTreeMap::new();
    for (_, d) in world.books().deals() { if let Terms::Lease { what: Leased::Rooms { street, rooms }, .. } = d.terms { out.entry(street).or_default()[0] += rooms as f64; } }
    for (street, [_, there]) in &mut out {
        let Some(s) = world.land().streets.get(*street).filter(|s| s.gone.is_none()) else { continue };
        *there = s.houses.iter().map(|h| cost::rooms_in(world.facts(), h.build, h.storeys) * h.for_others() as f64).sum();
    }
    out
}

fn tell(world: &World, was: &Homes, towns: bool, kinds: bool) -> Homes {
    let (board, facts, now) = (world.board(), world.facts(), Homes::of(world, was));
    let pays = world.rooms_pay();
    let all = |of: fn(&world::RoomsPay) -> f64| pays.iter().map(|x| of(&x.1)).sum::<f64>();
    let rooms = all(|x| x.rooms);
    let mean = |of: fn(&world::RoomsPay) -> f64| pays.iter().map(|x| of(&x.1) * x.1.rooms).sum::<f64>() / rooms.max(1.0);
    let (people, roofless) = board.groups_alive().fold((0u64, 0u64), |s, (_, g)| (s.0 + (g.women + g.men + g.children) as u64, s.1 + g.roofless as u64));
    println!("\n{}: {people} people, {roofless} of them without a roof", written(world.today()));
    println!("  rooms: {rooms:.0} in the streets of the towns, {:.1} in 100 empty; {:.0} are wanted at the old rents and not had", 100.0 * all(|x| x.empty) / rooms.max(1.0), all(|x| x.lacking));
    println!("  a room lets for {:.2} pounds a year ({:.2} on the mean of three years); a new one at the edge has to bring {:.2}. It costs {:.2} to build in {:.1} months and {:.2} a year to keep, is {:.2} a year better than the usual one, and is worth {:.2} to its builder", mean(|x| x.rent), mean(|x| x.slow), mean(|x| x.pays_from), mean(|x| x.costs), mean(|x| x.months), mean(|x| x.keep), mean(|x| x.better), mean(|x| x.worth));
    println!("  rooms that are being built: {:.0} go forward, {:.0} are at a stand, {:.0} are planned, {:.0} were given up half built; builders count with {:.0}", all(|x| x.rising), all(|x| x.still), all(|x| x.waiting), all(|x| x.given_up), all(|x| x.counted));
    // Rooms are let whole, so less than one is none.
    let (all_let, beyond, streets) = let_out(world).values().fold((0.0, 0.0, 0), |sum, [let_out, there]| { let over = let_out - there; (sum.0 + let_out, sum.1 + if over >= 1.0 { over } else { 0.0 }, sum.2 + (over >= 1.0) as u32) });
    println!("  of {all_let:.0} rooms that are let {beyond:.0} are not there, in {streets} streets and lanes");
    let stand: u32 = world.land().streets.iter().filter(|(_, s)| s.gone.is_none()).flat_map(|(_, s)| &s.houses).map(|h| h.count).sum();
    let years = was.day.map_or(1.0, |d| (world.today() - d).max(1) as f64 / rate::YEAR);
    let a_year = |n: u32| 100.0 * n as f64 / years / f64::from(stand.max(1));
    let (begun, finished, given_up) = (now.begun - was.begun, now.finished - was.finished, now.given_up - was.given_up);
    println!("  houses since the last count: {begun} begun, {finished} finished, {given_up} given up; in a year and for 100 of the {stand} that stand {:.1}, {:.1} and {:.1}", a_year(begun), a_year(finished), a_year(given_up));
    println!("  since the first day: {} begun, {} finished, {} given up, {} open, half of them for more than {:.0} months; {} of them never left the paper", now.begun, now.finished, now.given_up, now.stand_open(), now.half_open_for(), now.paper);
    for (place, x) in ["in the streets", "in the lanes"].into_iter().zip(&now.places) {
        println!("    {place:<15} {:>6} begun, {:>6} finished, half of them within {:.0} months; {:>6} given up; {:>6} open, half of them for more than {:.0}", x.begun, x.finished, half_of(&x.took), x.given_up, x.open.iter().map(|o| o.1).sum::<u32>(), half_of(&x.open));
    }
    let (mut coin, mut sites, mut plans) = (0.0, 0.0, 0.0);
    for (_, p) in world.books().purses() {
        let has = p.coin.to_f64();
        coin += has;
        let Party::Project(id) = p.owner else { continue };
        let Some(line) = board.projects.get(id).filter(|l| matches!(l.what, ProjectWhat::Homes { .. })) else { continue };
        match line.state { ProjectState::Waiting => plans += has, _ => sites += has }
    }
    println!("  coin: {coin:.0} pounds in all purses, {sites:.0} ({:.1} in 100) at houses that were begun and {plans:.0} ({:.1}) in plans for houses", 100.0 * sites / coin.max(1.0), 100.0 * plans / coin.max(1.0));
    if kinds {
        for ((lane, b), [begun, done, left, open]) in &now.by { println!("    {} {:<28} {begun:>7} begun {done:>7} finished {left:>7} given up {open:>7} open", if *lane { "lanes  " } else { "streets" }, facts.builds[*b].name); }
    }
    if towns {
        println!("    town                 rooms  empty lacking |   rent  slow  pays from | costs  keep better months worth | rising  still planned given up counted | best, and what one would wait for");
        for (id, x) in &pays {
            println!("    {:<18} {:>7.0} {:>6.0} {:>7.0} | {:>6.2} {:>5.2} {:>6.2} | {:>6.2} {:>5.2} {:>6.2} {:>4.1} {:>6.2} | {:>6.0} {:>6.0} {:>6.0} {:>6.0} {:>6.0} | {}{}", board.towns[*id].name, x.rooms, x.empty, x.lacking, x.rent, x.slow, x.pays_from, x.costs, x.keep, x.better, x.months, x.worth, x.rising, x.still, x.waiting, x.given_up, x.counted, x.best.map_or("-", |b| facts.builds[b].name.as_str()), x.waits.map_or(String::new(), |(g, months)| if months < 1200.0 { format!(", {} in {months:.0} months", facts.goods[g].name) } else { format!(", {}: nobody can say when", facts.goods[g].name) }));
        }
    }
    now
}
