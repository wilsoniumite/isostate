//! Whose roof is over whom: who rents, who lives in a house of his own on a farm or in a street, who has
//! none at all, and what stands empty.

use super::{Command, figures};
use super::names::{self, written};
use super::run;
use super::setup::{Setup, setup_help};
use base::*;
use board::{DIES_OF, Edit, EditWhat, LivesOn};
use std::collections::BTreeMap;
use world::World;

pub(crate) const ROOFS: Command = Command {
    name: "roofs",
    short: "who rents, who has a house of his own, who has no roof, and what stands empty",
    help: concat!(
        "
iso-run roofs: lives a region and says every few months, for all of it and town by town, how many
people rent, how many live in houses of their own on the farms and in the streets, how many have no
roof and since when; rooms and those of them that stand empty; the houses on the farms by what they
are; and how many died in the last year because they had no roof.

  iso-run roofs --quick --number 7 --cut 120,160 --before 0 --to 1755
  iso-run roofs --quick --number 7 --before 0 --start new --to 1752

  --to DAY            stops before it (default 1751-01)
  --every N           months from one count to the next (default 3)
  --towns             a line for every town, and those of its villages where somebody has no roof
  --kinds             a line for each way of living
  --give GOOD:N,...   puts so much of a good into every town each month, as the player could: to see what
                      a thing that nobody makes holds up
  --people N --on DAY [--into TOWN]
                      so many people more come to a town on that day, as the player could let them (the largest,
                      if none is named): to see what becomes of those for whom there is no room
  --where N           at the end, N places with the most cabins built since the first day, and N with the
                      most old farmhouses, in kilometres from the middle as `iso-run view --at` takes them
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let to = args.text("to")?.map(|t| names::day(&t)).transpose()?.unwrap_or(Day::of(calendar::FIRST_YEAR + 1, Month(0), 1));
        let every: u32 = args.number("every", 3)?;
        let (towns, kinds) = (args.flag("towns"), args.flag("kinds"));
        let places: usize = args.number("where", 0)?;
        let given: Vec<(GoodId, f64)> = args.text("give")?.unwrap_or_default().split(',').filter(|x| !x.is_empty()).map(|x| {
            let (good, n) = x.split_once(':').ok_or_else(|| format!("{x} is not GOOD:N"))?;
            Ok((setup.facts.good(good).ok_or_else(|| format!("there is no good {good}"))?, n.parse().map_err(|_| format!("{n} is no number"))?))
        }).collect::<Result<_, String>>()?;
        let people: i32 = args.number("people", 0)?;
        let into = args.text("into")?;
        let on = args.text("on")?.map(|t| names::day(&t)).transpose()?;
        args.done()?;
        let mut world = run::begin(&setup)?;
        let from = (world.today() + 1).year();
        count(&world, &setup.facts, from, towns, kinds);
        let mut months = 0;
        while world.today() + 1 < to {
            let day = world.today() + 1;
            let mut gives: Vec<Edit> = if world.today().is_month_end() { world.board().towns_alive().flat_map(|(town, _)| given.iter().map(move |(good, n)| Edit { day, what: EditWhat::GiveGoods { town, good: *good, amount: Amount::from_f64(*n) }, off: false })).collect() } else { Vec::new() };
            if on == Some(day) {
                let largest = || world.board().towns_alive().max_by_key(|(id, t)| (t.everybody(), std::cmp::Reverse(*id))).map(|t| t.0);
                let town = match &into { Some(name) => figures::town(world.board(), name), None => largest() }.ok_or("there is no such town for them")?;
                gives.push(Edit { day, what: EditWhat::People { town, people }, off: false });
            }
            world.day(&gives).map_err(|why| run::why_stopped(&why, &setup, world.board()))?;
            if !world.today().is_month_end() { continue; }
            months += 1;
            if months % every == 0 { count(&world, &setup.facts, from, towns, kinds); }
        }
        for (what, new) in [("cabins", true), ("old farmhouses", false)] {
            let mut most: Vec<(u32, Spot, String)> = world.land().tracts.iter().filter(|(_, t)| !t.homes.is_empty()).map(|(_, t)| {
                let of = |h: &&land::Houses| (h.built >= from) == new;
                (t.homes.iter().filter(of).map(|h| h.count).sum(), t.middle, t.homes.iter().map(|h| format!("{} {} of {}{}", h.count, setup.facts.builds[h.build].name, h.built, if h.empty > 0 { format!(" ({} empty)", h.empty) } else { String::new() })).collect::<Vec<_>>().join(", "))
            }).collect();
            most.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            if places > 0 { println!("\n  Most {what}"); }
            for (n, at, is) in most.into_iter().take(places) { println!("    {n:>3} at {:.2},{:.2}: {is}", at.x as f64 / 100_000.0, at.y as f64 / 100_000.0); }
        }
        Ok(())
    },
};

#[derive(Default, Clone, Copy)]
struct Heads { all: f64, farms: f64, own: f64, lets: f64, roofless: f64, rooms: f64, homes: f64 }

impl Heads {
    fn add(&mut self, g: &board::GroupLine) {
        let n = (g.women + g.men + g.children) as f64;
        let (none, rooms) = (g.roofless as f64, g.rooms.max(1e-6) as f64);
        let roofed = n - none;
        self.all += n;
        self.roofless += none;
        self.farms += roofed * g.farm_rooms as f64 / rooms;
        self.own += roofed * (g.own_rooms - g.farm_rooms).max(0.0) as f64 / rooms;
        self.lets += roofed * (g.rooms - g.own_rooms).max(0.0) as f64 / rooms;
        self.rooms += g.rooms as f64;
        self.homes += (g.women + g.men) as f64 / 1.8;
    }
    fn line(&self) -> String {
        let part = |x: f64| 100.0 * x / self.all.max(1.0);
        format!("{:>8.0} people: {:>5.1} in 100 on farms, {:>5.1} in their own house in a street, {:>5.1} rent, {:>5.1} without a roof ({:.0}); {:.2} rooms a head", self.all, part(self.farms), part(self.own), part(self.lets), part(self.roofless), self.roofless, self.rooms / self.all.max(1.0))
    }
}

fn count(world: &World, facts: &facts::Catalogue, since_year: i32, towns: bool, kinds: bool) {
    let (board, land) = (world.board(), world.land());
    let mut all = Heads::default();
    let mut of: BTreeMap<TownId, Heads> = BTreeMap::new();
    let mut by: BTreeMap<LivesOn, Heads> = BTreeMap::new();
    let mut since: Option<Day> = None;
    for (_, g) in board.groups_alive() {
        all.add(g);
        of.entry(g.town).or_default().add(g);
        by.entry(g.lives_on).or_default().add(g);
        since = match (since, g.roofless_since) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) };
    }
    println!("\n{}  {}", written(world.today()), all.line());
    if let Some(d) = since { println!("    some have had none since {}", written(d)); }
    let died = |id: TownId, what: &str| board.living.get(id).map_or(0.0, |l| l.dead_of[DIES_OF.iter().position(|d| *d == what).unwrap_or(0)].to_f64().0);
    let dead: f64 = board.towns_alive().map(|(t, _)| died(t, "no_roof")).sum();
    let cold: f64 = board.towns_alive().map(|(t, _)| died(t, "cold")).sum();
    let all: f64 = board.towns_alive().filter_map(|(t, _)| board.living.get(t)).map(|l| l.dead_of.iter().map(|n| n.to_f64().0).sum::<f64>()).sum();
    println!("    died within a year for want of a roof {dead:.0}, of cold {cold:.0}, of everything {all:.0}");
    // What stands on houses that somebody bought to live in, and how it is paid off.
    let books = world.books();
    let (mut many, mut owed, mut behind) = (0, 0.0, 0);
    for (g, _) in board.groups_alive() {
        for d in books.owes(Party::Group(g)).into_iter().map(|d| books.deal(d)).filter(|d| d.ended.is_none()) {
            let books::Terms::Loan { owed: o, against: books::Pledge::Houses(_), .. } = &d.terms else { continue };
            (many, owed, behind) = (many + 1, owed + o.to_f64(), behind + (d.missed > 0) as u32);
        }
    }
    let offered: usize = board.houses_for_sale.iter().map(|(_, l)| l.len()).sum();
    let mut prices: Vec<f32> = board.houses_for_sale.iter().flat_map(|(_, l)| l.iter().map(|h| h.price / h.rooms.max(0.1))).collect();
    prices.sort_by(f32::total_cmp);
    println!("    {many} loans of {owed:.0} pounds stand on houses, {behind} of them behind; {offered} rows are for sale, at {:.2} pounds a room in the middle", prices.get(prices.len() / 2).copied().unwrap_or(0.0));
    // Rooms in the streets, and houses on the farms.
    let (mut rooms, mut empty, mut own) = ([0.0f64; 2], [0.0f64; 2], [0.0f64; 2]);
    for (id, s) in land.streets.iter().filter(|(_, s)| s.gone.is_none()) {
        let lane = board.lane_of.get(id).copied().flatten().is_some() as usize;
        for h in &s.houses {
            let each = cost::rooms_in(facts, h.build, h.storeys);
            rooms[lane] += each * h.count as f64;
            empty[lane] += each * h.empty as f64;
            own[lane] += each * h.own as f64;
        }
    }
    for (n, what) in ["streets of the towns", "lanes of the villages"].into_iter().enumerate() {
        println!("    {what}: {:.0} rooms, {:.1} in 100 of them empty, in {:.1} the owner lives", rooms[n], 100.0 * empty[n] / rooms[n].max(1.0), 100.0 * own[n] / rooms[n].max(1.0));
    }
    // A house in which its owner is said to live, and he belongs to another market: nobody would live there.
    let elsewhere: u32 = land.streets.iter().filter(|(_, s)| s.gone.is_none()).flat_map(|(_, s)| s.houses.iter().map(move |h| (s.town, h))).filter(|(town, h)| h.own > 0 && !matches!(h.owner, Party::Group(g) if board.groups.get(g).is_some_and(|l| l.gone.is_none() && l.town == *town))).map(|x| x.1.own).sum();
    if elsewhere > 0 { println!("    in {elsewhere} houses of the streets their owner is said to live and belongs to another market"); }
    let mut built: BTreeMap<BuildId, [u32; 3]> = BTreeMap::new();
    for h in land.tracts.iter().flat_map(|(_, t)| &t.homes) {
        let x = built.entry(h.build).or_default();
        *x = [x[0] + h.count, x[1] + h.empty, x[2] + if h.built >= since_year { h.count } else { 0 }];
    }
    let list: Vec<String> = built.iter().map(|(b, [n, e, new])| format!("{n} {} ({e} empty, {new} built since {since_year})", facts.builds[*b].name)).collect();
    println!("    on the farms: {}", if list.is_empty() { "nothing".to_string() } else { list.join(", ") });
    let (mut rising, mut done, mut bill, mut stopped) = (0, 0.0, 0.0, 0);
    let mut ended = [0u32; 2];
    let mut lacks: BTreeMap<String, u32> = BTreeMap::new();
    for (id, p) in board.projects.iter() {
        let board::ProjectWhat::Farmhouse { count, .. } = p.what else { continue };
        match p.state {
            board::ProjectState::Finished => ended[0] += count,
            board::ProjectState::GivenUp => ended[1] += count,
            state => {
                if state == board::ProjectState::Stopped { for g in short_of(world, id, facts) { *lacks.entry(g).or_default() += count; } }
                (rising, done, bill, stopped) = (rising + count, done + p.share_done as f64 * count as f64, bill + p.bill.to_f64(), stopped + (state == board::ProjectState::Stopped) as u32 * count);
            }
        }
    }
    println!("    masons: {rising} farmhouses rising, {:.0} in 100 done, bills of {bill:.0} pounds, {stopped} at a stand; {} finished and {} given up since the first day", 100.0 * done / f64::from(rising.max(1)), ended[0], ended[1]);
    if !lacks.is_empty() { println!("      waiting for {}", lacks.iter().map(|(g, n)| format!("{g} ({n} houses)")).collect::<Vec<_>>().join(", ")); }
    if kinds { for (k, h) in &by { println!("      {:<9} {}", format!("{k:?}"), h.line()); } }
    if !towns { return; }
    for (t, h) in &of {
        let line = &board.towns[*t];
        println!("  {:<18} {}, rooms {} with {} empty, {} died of no roof, sale {}", line.name, h.line(), line.rooms, line.rooms_empty, died(*t, "no_roof").round(), board.houses_for_sale.get(*t).map_or(0, |l| l.len()));
        for c in board.cabins.get(*t).into_iter().flatten() {
            println!("        could build {}: {:.0} hours or {:.2} pounds, {:.0} a year to keep, {:.2} pounds a year colder, {:.0} years", facts.builds[c.build].name, c.hours, c.coin, c.keep, c.colder, c.years);
        }
        for (_, v) in board.villages.iter().filter(|(_, v)| v.stands() && v.town == Some(*t) && v.roofless > 0).take(6) {
            println!("        {}: {} in its lanes, {} on the farms, {} without a roof", v.name, v.people, v.on_farms, v.roofless);
        }
    }
}

/// What a building that stands still is waiting for, by its card.
fn short_of(world: &World, id: ProjectId, facts: &facts::Catalogue) -> Vec<String> {
    let blocks = world.card(board::Thing::Project(id)).map_or_else(Vec::new, |c| c.blocks);
    blocks.iter().filter_map(|b| match b {
        board::Block::Fact(f) => match &f.value { board::Value::Thing(board::Thing::Good(g)) => Some(facts.goods[*g].name.clone()), _ => None },
        _ => None,
    }).collect()
}
