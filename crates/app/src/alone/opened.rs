//! A game that somebody played, taken apart: what it began with, all its record, and any state of it that is kept, as
//! plain tables for other programs; and its states put away for the commands that go on from one.

use super::Command;
use super::json;
use super::unmade::first_prices;
use super::worth::put_away;
use base::*;
use game::Opened;
use record::{At, Figure, MeasureId, Over, measures};
use std::io::Write;
use std::path::{Path, PathBuf};
use world::{Takes, World};

pub(crate) const OPENED: Command = Command {
    name: "opened",
    short: "takes a game that was played apart: its record and any state of it as tables, and its states for --take-up",
    help: "
iso-run opened FOLDER: opens the folder of a kept game and only reads in it. It has to be of the same form as this program.

  --out FOLDER        where everything goes
  --record            the whole record: a file for each figure in figures/, happenings.json, measures.json
  --facts             the facts of the game, facts/
  --state YEAR,YEAR   the state on the last evening of each of these years, or `last`: state-YEAR/, a file for each page
                      of the board, of the books and of what every part remembers, and plants, ventures, shops and yards
  --live YEAR,..      lives it again from its first evening, with all that its player did, up to the last of these years, and
                      puts the evening before each away as YEAR.world. Says each year how many people there are and how many
                      there were, and writes a line of counts for it into vitals.csv
  --put-away YEAR,..  the same states as YEAR.world, for `--take-up` with `--game FOLDER`

iso-run opened FOLDER --play DAYS: goes on with it as the game itself does when a player opens it, for so many days, and
leaves it. That writes into the folder, so give it a copy; it refuses one where the game keeps its own. For seeing before a
version is given out whether games of earlier ones go on in it.

A figure file holds rows of 24 bytes: kind of place, three numbers of it (all u32), year (i32; the month, 1 to 12, in the
upper half where it is one of a month), value (f32). Kinds: 0 region, 1 town, 2 tract, 3 link, 4 works, 5 group, 6 bank,
7 bed, 8 ware, 9 town and ware, 10 town and idea, 11 idea, 12 from, to, ware, 13 town and living, 14 group and want.
",
    run,
};

fn row(at: At) -> [u32; 4] {
    match at {
        At::Region => [0, 0, 0, 0],
        At::Town(t) => [1, t.0, 0, 0],
        At::Tract(t) => [2, t.0, 0, 0],
        At::Link(t) => [3, t.0, 0, 0],
        At::Works(t) => [4, t.0, 0, 0],
        At::Group(t) => [5, t.0, 0, 0],
        At::Bank(t) => [6, t.0 as u32, 0, 0],
        At::Bed(t) => [7, t.0, 0, 0],
        At::Ware(w) => [8, w.index() as u32, 0, 0],
        At::TownWare(t, w) => [9, t.0, w.index() as u32, 0],
        At::TownIdea(t, w) => [10, t.0, w.index() as u32, 0],
        At::Idea(w) => [11, w.index() as u32, 0, 0],
        At::Between(a, b, w) => [12, a.0, b.0, w.index() as u32],
        At::Living(t, k) => [13, t.0, k as u32, 0],
        At::GroupWant(g, w) => [14, g.0, w.index() as u32, 0],
    }
}

fn bad(e: impl std::fmt::Display) -> String { e.to_string() }

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let folder = PathBuf::from(args.next().ok_or("which game? The folder of one")?);
    if let Some(days) = args.text("play")? { args.done()?; return play(&folder, days.parse().map_err(bad)?); }
    let out = PathBuf::from(args.text("out")?.ok_or("--out FOLDER is wanted")?);
    let (record, facts) = (args.flag("record"), args.flag("facts"));
    let days = |t: Option<String>, g: &Opened| -> Result<Vec<(String, Day)>, String> {
        let mut all = Vec::new();
        for w in t.iter().flat_map(|t| t.split(',')) {
            let day = if w == "last" { g.states().last().map(|s| s.0).ok_or("nothing is kept")? } else { Day::of(w.trim().parse::<i32>().map_err(bad)? + 1, Month(0), 1) - 1 };
            all.push((w.trim().to_string(), day));
        }
        Ok(all)
    };
    let (states, away) = (args.text("state")?, args.text("put-away")?);
    let live: Vec<i32> = args.numbers("live")?.unwrap_or_default().into_iter().map(|y| y as i32).collect();
    args.done()?;
    let g = Opened::open(&folder).map_err(bad)?;
    std::fs::create_dir_all(&out).map_err(bad)?;
    let b = &g.game.beginning;
    println!("{}: planet {}, region round {:?}, start {:?}, full {}, settlers {}, luck {}, {} years before, from {}", g.game.name, g.game.planet.name, g.game.region.middle, b.start, b.full, b.settlers, b.seed, b.years_before, b.year);
    println!("planet settings that are not the usual ones:");
    let usual = planet::Settings::default();
    for k in planet::knobs() { let (a, b) = ((k.get)(&g.game.planet.settings), (k.get)(&usual)); if a != b { println!("  {} {a} (usually {b})", k.name); } }
    println!("givens changed: {:?}", g.game.givens.changed().collect::<Vec<_>>());
    for h in &g.game.histories { println!("history {:?} from {:?}, {:?}: {} edits", h.id, h.from, h.what, h.edits.len()); for e in &h.edits { println!("  {e:?}"); } }
    for (day, left) in g.states() { println!("state of {}{}", super::names::written(day), if left { ", where it was left" } else { "" }); }
    json::file(&out.join("begun.json"), &(&g.game.region, &g.game.beginning, &g.game.givens, &g.game.notes, &g.game.histories, &g.game.planet.settings)).map_err(bad)?;
    if facts { json::apart(&out, "facts", &*g.game.facts).map_err(bad)?; }
    if record { figures(&g, &out)?; }
    for (name, day) in days(states, &g)? { state(&g.world(day).map_err(bad)?, &out.join(format!("state-{name}")))?; }
    if !live.is_empty() { again(&g, &live, &out)?; }
    let away = days(away, &g)?;
    if !away.is_empty() {
        let first = g.states().first().ok_or("nothing is kept")?.0;
        let first = first_prices(&g.world(first).map_err(bad)?, &g.game.facts);
        for (name, day) in away { put_away(&g.world(day).map_err(bad)?, &first, &out.join(format!("{name}.world")))?; }
    }
    Ok(())
}

fn play(folder: &Path, days: i32) -> Result<(), String> {
    use super::view::{run_to, wait};
    let whole = std::fs::canonicalize(folder).map_err(bad)?;
    if whole.starts_with(std::fs::canonicalize(game::Shelf::usual().folder).unwrap_or_default()) && !game::Shelf::usual().folder.as_os_str().is_empty() { return Err("that is where the game keeps its own: take a copy".to_string()); }
    let player = game::Player::load(folder).map_err(bad)?;
    let there = wait(&player, "the kept day", |p| p.sight())?;
    println!("opened on {}, {} towns", super::names::written(there.day), there.board.towns_alive().count());
    let end = there.day + days;
    run_to(&player, end)?;
    let then = wait(&player, "the last day", |p| p.sight().filter(|s| s.day >= end))?;
    println!("went on to {}, {} towns", super::names::written(then.day), then.board.towns_alive().count());
    if let Some((day, what)) = player.standing().let_pass { println!("a note did not add up on {}, and it went on: {}", super::names::written(day), what.join("; ")); }
    player.end();
    Ok(())
}

fn again(g: &Opened, keep: &[i32], out: &Path) -> Result<(), String> {
    let begun = std::time::Instant::now();
    let mut world = g.world(g.states().first().ok_or("nothing is kept")?.0).map_err(bad)?;
    let first = first_prices(&world, &g.game.facts);
    let edits = &g.game.history(g.played).ok_or("it was not played")?.edits;
    let record = g.record().ok_or("no record is kept")?;
    let people = Figure::of("all_people", At::Region).ok_or("no such figure")?;
    let last = Day::of(keep.iter().copied().max().unwrap_or(0), Month(0), 1) - 1;
    let mut counts = super::counted::Counts::begin(&world, Some(out.join(game::vitals::FILE)));
    while world.today() < last {
        let day = world.today() + 1;
        let due: Vec<board::Edit> = edits.iter().filter(|e| !e.off && e.day == day).cloned().collect();
        let done = world.day(&due).map_err(|why| format!("it stopped on {}: {:?}", super::names::written(why.day), why.others))?;
        counts.evening(&world, done.happenings);
        if !day.is_year_end() { continue; }
        let now: f64 = world.board().towns_alive().map(|t| f64::from(t.1.everybody())).sum();
        println!("{} {now} people, and then {:?}; {:.0} s", day.year(), record.yearly(people).iter().find(|y| y.0 == day.year()).and_then(|y| y.1), begun.elapsed().as_secs_f64());
        if keep.contains(&(day.year() + 1)) { put_away(&world, &first, &out.join(format!("{}.world", day.year() + 1)))?; }
    }
    counts.end();
    Ok(())
}

fn figures(g: &Opened, out: &Path) -> Result<(), String> {
    let record = g.record().ok_or("no record is kept")?;
    std::fs::create_dir_all(out.join("figures")).map_err(bad)?;
    let (first, last) = (record.first().ok_or("it is empty")?, record.last().ok_or("it is empty")?);
    println!("record from {} to {}; {} happenings", super::names::written(first), super::names::written(last), record.happenings().len());
    json::file(&out.join("happenings.json"), record.happenings()).map_err(bad)?;
    let list: Vec<(String, String, String, String, String, bool)> = measures().iter().map(|m| (m.key.to_string(), format!("{:?}", m.over), format!("{:?}", m.unit), format!("{:?}", m.months), format!("{:?}", m.places), m.two.is_some())).collect();
    json::file(&out.join("measures.json"), &list).map_err(bad)?;
    // The end of every year, and of every month where months are kept.
    let mut days: Vec<(i32, Day)> = Vec::new();
    for year in first.year()..=last.year() {
        let end = Day::of(year + 1, Month(0), 1) - 1;
        if end <= last { days.push((year, end)); }
        for m in 0..12 {
            let end = if m == 11 { Day::of(year + 1, Month(0), 1) } else { Day::of(year, Month(m + 1), 1) } - 1;
            if m < 11 && end <= last && record.has_month(end) { days.push((year | (m as i32 + 1) << 16, end)); }
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let fault = std::sync::Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..24 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(m) = measures().get(i) else { return };
                if let Err(e) = one(&record, i, m, &days, out) { *fault.lock().unwrap() = Some(format!("{}: {e}", m.key)); }
            });
        }
    });
    fault.into_inner().unwrap().map_or(Ok(()), Err)
}

fn one(all: &record::Record, i: usize, m: &record::Measure, days: &[(i32, Day)], out: &Path) -> std::io::Result<()> {
    let id = MeasureId(i as u16);
    // A year that has its months as well is still told as a year.
    let years = all.by_years();
    let mut to = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(out.join("figures").join(format!("{}.rows", m.key)))?);
    for &(when, day) in days {
        // Of the many small places a year is enough.
        let many = matches!(m.over, Over::Tracts | Over::Groups | Over::GroupWants | Over::Pairs | Over::Links);
        if when > 1 << 16 && many { continue; }
        let record = if when > 1 << 16 { all } else { &years };
        let mut all = record.everywhere(id, At::Region, day);
        if let Over::GroupWants = m.over { all.clear(); }
        if matches!(m.over, Over::TownWares | Over::TownIdeas | Over::Livings) {
            let towns: Vec<TownId> = record.everywhere(MeasureId::of("people").unwrap(), At::Region, day).into_iter().filter_map(|a| match a.0 { At::Town(t) => Some(t), _ => None }).collect();
            for t in towns { all.extend(record.everywhere(id, At::Town(t), day)); }
        }
        if matches!(m.over, Over::Tracts | Over::Works | Over::Groups | Over::Banks) { all.extend(record.by_town(id, day).into_iter().map(|(t, v)| (At::Town(t), v))); }
        if m.over != Over::Region && let Some(v) = record.value(Figure { measure: id, at: At::Region }, day) { all.push((At::Region, v)); }
        for (at, v) in all {
            for n in row(at) { to.write_all(&n.to_le_bytes())?; }
            to.write_all(&when.to_le_bytes())?;
            to.write_all(&v.to_le_bytes())?;
        }
    }
    to.flush()
}

struct Down<'a>(&'a Path, Option<String>);
impl Takes for Down<'_> {
    fn take<T: serde::Serialize>(&mut self, name: &str, what: &T) { if let Err(e) = json::apart(self.0, name, what) { self.1 = Some(format!("{name}: {e}")); } }
}

/// Every page of the board, of the books and of what the parts remember, as tables in a folder.
pub(super) fn state(world: &World, out: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(bad)?;
    let mut down = Down(out, None);
    world.hand_over(&mut down);
    if let Some(e) = down.1 { return Err(e); }
    json::file(&out.join("plants.json"), &world.plants()).map_err(bad)?;
    json::file(&out.join("ventures.json"), &world.ventures()).map_err(bad)?;
    json::file(&out.join("shops.json"), &world.shops()).map_err(bad)?;
    json::file(&out.join("yards.json"), &world.yards()).map_err(bad)?;
    json::file(&out.join("seats.json"), &super::benches::seats(&world)).map_err(bad)?;
    json::file(&out.join("how_works_stand.json"), &world.how_works_stand()).map_err(bad)?;
    println!("{} is laid out in {}", super::names::written(world.today()), out.display());
    Ok(())
}
