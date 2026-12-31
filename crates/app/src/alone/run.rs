//! A game run without anybody looking: its figures, its books, how long each year took, and
//! what brought it to a stop if something did.

use super::Command;
use super::args::Args;
use super::counted::Counts;
use super::edits::Edits;
use super::figures::{Column, Marks, Paper, Row, USUAL, short};
use super::names::{Plain, Telling, written};
use super::rows::{self, Rows};
use super::setup::{Setup, setup_help};
use super::stopwatch::{self, Sheet as Watched};
use crate::pace::now;
use base::*;
use board::{Board, Edit, EditWhat};
use record::Sight;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use world::books::Terms;
use world::{Stopped, World};

pub(crate) const RUN: Command = Command {
    name: "run",
    short: "plays a game to a year and prints its figures",
    help: concat!(
        "
iso-run run: begins a region, lives it to a year, and prints a line for each year on the way.

  iso-run run --to 1800
  iso-run run --number 3 --to 1900 --figure price:wheat --figure real_wage --out a.csv
  iso-run run --to 1850 --edits change.toml --marks --out b.csv

  --to YEAR           lives until the end of the year before it (default 1760)
  --days N            lives so many days instead, and prints the last of them
  --hours X           lives no longer than so many hours by the clock, and ends with the year that is
                      going on then. Whoever is slower lives fewer years and not other ones
  --not-slower X      ends with the year in which a head takes X times as long as at the beginning, and
                      puts the country away beside the sheet, to be looked at. (Without it a run only
                      says so, in a line that begins with SLOWER.)
  --keep-at Y,Y       puts the whole country away as it stands when these years begin, as FILE-YEAR.world
                      beside the sheet, for --take-up; and beside it all that was told until then, as
                      FILE-YEAR.record, for `iso-run never`
  --figure NAME       a column; `iso-run figures` lists them. Can be given several times.
                      Without any, the usual fourteen
  --also NAME         a column beside the usual ones
  --every N           prints only every Nth year; the file has them all
  --lines FILE        writes what stood on every stall in every week
  --told FILE         writes how often each thing was told in a year, and what corn lay in the stores at the end of each month
  --out FILE          writes a sheet, for `iso-run compare` and for spreadsheets; and beside it
                      FILE.vitals.csv, one line of counts for each year: how the country does by the
                      goals of its first century, what is out of joint, and whether the program stays
                      well. A game that is played has the same in its folder. Where a figure is a mean
                      over the months that file has the whole year's, and the sheet has December's
  --marks             a fingerprint of the whole region at the end of each year. Two runs
                      are the same history for as long as theirs agree. With --out two more: of
                      all that the record tells, which stays when the same things are only kept in
                      another form; and of what it tells of towns and the region, which stays
                      when works or families are numbered anew. What each figure said in each
                      month goes into FILE.told. `tools/alike.sh` holds two programs together by them
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
  --news X            tells what happened, from this weight up (1 is ordinary)
  --books             at the end: coin, the largest payments, goods made and used, and what still stands
                      in the books of those who are no more
  --limits            at the end: every limit that decided something, and how often
  --first GOOD,GOOD   at the end, for each town that has none: what somebody would come to who
                      thought of being the first to make it there. With --wishes, also what the
                      homes of each town would give for what they cannot have
  --wishes
  --towns             at the end: every town, and what the land is used for: crops, beasts, grass
  --works             at the end: how works stand, what the idle ones lack, and what the others ended of
  --ideas             at the end, for every idea: who knows it, who goes by it and why the rest do not
  --stopwatch         how long each step of the beginning and of a day took, how often it was taken and how often
                      it asked for memory, for every year that is printed and for the mean of
                      them, how much memory the program held, what a kept year weighs, how long the
                      lists are and what one row of each stands for, now and at the end of the first year
                      (`iso-run rows`), and the slowest days of all with what each of them waited for.
                      A year is then kept at its end, as the game keeps it.
                      The second column is the longest single time of each day, added up over the
                      days: where many are taken side by side everybody waits for that one.
                      A day's steps are taken one after another; the parts of some are taken
                      side by side, and what several threads need for a part is added up. The first day after
                      --take-up is left out: what was not kept is worked out on it. Set
                      RAYON_NUM_THREADS=1 for the work alone
  --film N            with --stopwatch: writes down who did what on the Nth day, every single step with
                      its thread and its times, into film.csv (`tools/film.py` shows it)
  --work              the stopwatch goes by what each thread did and not by the clock. For
                      comparing two programs while others are at work on the computer, with
                      RAYON_NUM_THREADS=1
  --apart             the nine parts act and hear one after another, each with all threads:
                      which of them can use several
",
        setup_help!()
    ),
    run,
};

pub(crate) const CHECK: Command = Command {
    name: "check",
    short: "does it work at all? A small planet and five years",
    help: "
iso-run check: makes a coarse planet, begins a region on it, and lives five years. The books
are checked at the end of every month, as always. Says in which step it failed, if it did.

  iso-run check
  iso-run check --all      instead: the smoke tests, with a line for each. This is the whole of what
                           has to work after every change. Four copies of the program share them,
                           with eight threads each or as many as RAYON_NUM_THREADS says; each takes
                           the next that nobody has, the longest first. Some six minutes on 24 threads,
                           and up to twenty where others are at work on the computer.
                           `smoke.sh` and `smoke.ps1` build it first
  iso-run check --only picture
                           those of them with this word in their name, one after another
",
    run: |args| {
        let (only, turns, every) = (args.text("only")?, args.flag("turns"), args.flag("all"));
        let well = match &only {
            Some(word) => Some(super::smoke::all(word)),
            // One of the four copies.
            None if turns => Some(super::smoke::turns()),
            None => every.then(super::smoke::side_by_side),
        };
        if let Some(well) = well {
            args.done()?;
            return if well { Ok(()) } else { Err("Something that has to work does not.".to_string()) };
        }
        args.done()?;
        let words = ["--quick", "--to", "1755", "--before", "3", "--books", "--limits"].map(str::to_string).to_vec();
        run(&mut Args::new(words))?;
        println!("\nIt starts, a region can be begun, and it got through five years.");
        Ok(())
    },
};

struct Asked {
    to: i32,
    days: Option<i32>,
    hours: Option<f64>,
    not_slower: Option<f64>,
    film: Option<i32>,
    keep_at: Vec<i32>,
    every: i32,
    columns: Vec<Column>,
    out: Option<PathBuf>,
    marks: bool,
    edits: Edits,
    news: Option<f32>,
    books: bool,
    limits: bool,
    first: Vec<GoodId>,
    wishes: bool,
    towns: bool,
    works: bool,
    ideas: bool,
    stopwatch: bool,
    work: bool,
    apart: bool,
    lines: super::lines::Lines,
}

impl Asked {
    fn from(args: &mut Args, facts: &facts::Catalogue) -> Result<Asked, String> {
        let mut names = args.texts("figure")?;
        if names.is_empty() { names = USUAL.map(str::to_string).to_vec(); }
        names.extend(args.texts("also")?);
        Ok(Asked {
            to: args.number("to", 1760)?,
            days: args.text("days")?.map(|t| t.parse::<i32>().map_err(|e| format!("--days {t}: {e}"))).transpose()?,
            hours: args.text("hours")?.map(|t| t.parse::<f64>().map_err(|e| format!("--hours {t}: {e}"))).transpose()?,
            not_slower: args.text("not-slower")?.map(|t| t.parse::<f64>().map_err(|e| format!("--not-slower {t}: {e}"))).transpose()?,
            film: args.text("film")?.map(|t| t.parse::<i32>().map_err(|e| format!("--film {t}: {e}"))).transpose()?,
            keep_at: args.numbers("keep-at")?.unwrap_or_default().into_iter().map(|y| y as i32).collect(),
            every: args.number("every", 1)?.max(1),
            columns: names.iter().map(|n| Column::read(n, facts)).collect::<Result<_, _>>()?,
            out: args.text("out")?.map(PathBuf::from),
            marks: args.flag("marks"),
            edits: Edits::from(args)?,
            news: args.text("news")?.map(|t| t.parse::<f32>().map_err(|e| format!("--news {t}: {e}"))).transpose()?,
            books: args.flag("books"),
            limits: args.flag("limits"),
            first: args.text("first")?.map_or(Ok(Vec::new()), |t| {
                t.split(',').map(|n| facts.good(n.trim()).ok_or_else(|| super::names::unknown("good", n, facts.find.good.keys().cloned()))).collect::<Result<_, _>>()
            })?,
            wishes: args.flag("wishes"),
            towns: args.flag("towns"),
            works: args.flag("works"),
            ideas: args.flag("ideas"),
            stopwatch: args.flag("stopwatch"),
            work: args.flag("work"),
            apart: args.flag("apart"),
            lines: super::lines::Lines::begin(args.text("lines")?.map(PathBuf::from), args.text("told")?.map(PathBuf::from))?,
        })
    }
}

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let mut asked = Asked::from(args, &setup.facts)?;
    args.done()?;
    if (!asked.keep_at.is_empty() || asked.not_slower.is_some()) && asked.out.is_none() { return Err("--keep-at puts them beside the sheet: say --out FILE".to_string()); }

    base::watch::set_apart(asked.apart);
    if asked.stopwatch { stopwatch::start(asked.work); }
    let begun = now();
    let mut world = begin(&setup)?;
    let mut watched = Watched::default();
    if asked.stopwatch { stopwatch::beginning(); }
    let mut start = asked.stopwatch.then(|| (world.today(), Rows::of(&world)));
    eprintln!("the region stands after {:.1} s: {} towns, {} people", begun.elapsed().as_secs_f64(), world.board().towns_alive().count(), people(world.board()));

    let mut paper = Paper { heads: asked.columns.iter().map(|c| c.text.clone()).collect(), rows: Vec::new() };
    print_head(&paper.heads);
    let mut counts = Counts::begin(&world, asked.out.as_ref().map(|out| out.with_extension("vitals.csv")));
    let last = asked.days.map_or_else(|| Day::of(asked.to, Month(0), 1), |n| world.today() + 1 + n);
    let (mut living, mut keeping) = (0.0, 0.0);
    let mut slower = stopwatch::Slower::default();
    let mut waking = setup.take_up.is_some();
    let began = world.today();
    let mut stopped = None;
    let mut said = Vec::new();
    let prices = if asked.keep_at.is_empty() && asked.not_slower.is_none() { Vec::new() } else { super::worth::prices_of(&world, &setup)? };
    while world.today() + 1 < last {
        let day = world.today() + 1;
        let edits = asked.edits.on(day, &world);
        let films = asked.film.is_some_and(|n| day - began == n);
        base::watch::film(films);
        let at = now();
        let lived = world.day(&edits);
        living += at.elapsed().as_secs_f64();
        // On its first day a country that was put away works out once what it had not kept, and all threads wait for it. That is no part of any other day.
        if films {
            let mut film = String::from("thread,from_us,to_us,step\n");
            for s in base::watch::shots() { film.push_str(&format!("{},{:.1},{:.1},{}\n", s.thread, s.from as f64 / 1e3, s.to as f64 / 1e3, s.name)); }
            std::fs::write("film.csv", film).map_err(|e| e.to_string())?;
        }
        if asked.stopwatch { if std::mem::take(&mut waking) { base::watch::take(); } else { watched.day(day); } }
        let done = match lived {
            Ok(done) => done,
            Err(why) => {
                // Where the time of a year went that was not lived to its end.
                if asked.stopwatch { watched.year(day.year(), true); }
                stopped = Some(why);
                break;
            }
        };
        if !edits.is_empty() { counts.record.edited(day); }
        if let Some(least) = asked.news { tell(&done.happenings, least, &setup, world.board()); }

        let at = now();
        asked.lines.evening(&world, &done.happenings);
        counts.evening(&world, done.happenings);
        keeping += at.elapsed().as_secs_f64();

        if day.is_year_end() || asked.days.is_some() && day + 1 >= last {
            let row = Row {
                year: day.year(),
                seconds: living,
                mark: asked.marks.then(|| Marks::of(&world, &counts.record, day.year(), &mut said)),
                values: asked.columns.iter().map(|c| c.value(&counts.record, world.board(), day)).collect(),
            };
            let print = (row.year - calendar::FIRST_YEAR) % asked.every == 0 || day + 1 >= last;
            if print { print_row(&row); }
            if asked.stopwatch {
                // At the end of a year it was written already.
                if !day.is_year_end() { drop(world.keep_year()); }
                watched.year(row.year, print);
                if let Some((begun, first)) = &mut start && rows::is_first_year(*begun, day) && day + 1 < last { *first = Rows::of(&world); }
            }
            let times = slower.year(row.seconds, people(world.board()));
            if let Some(times) = times { slower.tell(row.year, times); }
            let too_slow = times.zip(asked.not_slower).is_some_and(|(times, most)| times >= most);
            paper.rows.push(row);
            living = 0.0;
            if (too_slow || asked.keep_at.contains(&(day.year() + 1))) && day.is_year_end() && let Some(out) = &asked.out {
                let name = out.file_stem().unwrap_or_default().to_string_lossy();
                let file = out.with_file_name(format!("{name}-{}.world", day.year() + 1));
                super::worth::put_away(&world, &prices, &file)?;
                super::planet::save(&super::never::beside(&file), &keep::to_bytes(&counts.record))?;
            }
            if too_slow { break; }
            if asked.hours.is_some_and(|h| begun.elapsed().as_secs_f64() > h * 3600.0) { break; }
        }
    }

    // What there is, is written, also when it came to a stop: that is when it is wanted.
    if let Some(out) = &asked.out {
        paper.write(out)?;
        if asked.marks { Paper::write_told(out, &said)?; }
    }
    asked.lines.end()?;
    if asked.days.is_none() { speed(&paper, keeping); }
    counts.end();
    if let Some((begun, first)) = start {
        watched.end();
        stopwatch::weighs(&world);
        Rows::of(&world).print(&first, &watched, world.today() - begun);
    }
    if asked.towns {
        towns(world.board());
        land(&world, &setup);
    }
    if asked.works {
        println!("\nHow works stand");
        for l in world.how_works_stand() { println!("  {l}"); }
        cottages(&world);
    }
    if asked.books { books(&world, &setup); }
    if asked.limits { limits(); }
    for good in &asked.first { first(&world, *good); }
    if asked.wishes { wishes(&world); }
    if asked.ideas { ideas(&world); }
    match stopped {
        None => Ok(()),
        Some(why) => Err(why_stopped(&why, &setup, world.board())),
    }
}

pub(crate) fn begin(setup: &Setup) -> Result<World, String> {
    if let Some(file) = &setup.take_up {
        let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let mut world = World::fetch(&bytes).map_err(|e| format!("{}: {e}", file.display()))?;
        if setup.anew { world.go_by(setup.facts.clone())?; }
        let mut changes: Vec<EditWhat> = setup.givens.changed().map(|(key, value)| EditWhat::Given { key: key.to_string(), value }).collect();
        // The history has begun already, so another luck is one coin in another purse.
        if setup.beginning.seed > 1 { changes.push(EditWhat::OneCoin { luck: setup.beginning.seed }); }
        if !changes.is_empty() {
            let day = world.today() + 1;
            let edits: Vec<Edit> = changes.into_iter().map(|what| Edit { day, what, off: false }).collect();
            world.day(&edits).map_err(|why| why_stopped(&why, setup, &Board::default()))?;
        }
        return Ok(world);
    }
    let telling = Telling::new(setup.names());
    World::begin(&setup.planet, &setup.region, setup.facts.clone(), &setup.beginning, setup.givens.clone(), &telling)
        .map_err(|why| format!("the region could not be begun.\n{}", why_stopped(&why, setup, &Board::default())))
}

/// A copy of what may be seen, as the game hands it to the screens.
pub(crate) fn sight(world: &World) -> Sight {
    let _step = watch!("a sight copied");
    let land = {
        let _step = watch!("a sight copied/land");
        Arc::new(world.land().clone())
    };
    let ways = {
        let _step = watch!("a sight copied/ways");
        Arc::new(world.ways().clone())
    };
    let _board = watch!("a sight copied/board");
    Sight { day: world.today(), facts: world.facts().clone(), land, ways, board: Arc::new(world.board().clone()) }
}

pub(crate) fn why_stopped(why: &Stopped, setup: &Setup, board: &Board) -> String {
    let mut text = format!("It stopped on {}.", written(why.day));
    if !why.faults.is_empty() { text.push_str(" The books do not balance:"); }
    let names = Plain { board: Some(board), ..setup.names() };
    for f in why.faults.iter().take(40) {
        let good = f.good.map(|g| format!(", {}", names.facts.goods[g].name)).unwrap_or_default();
        let who = f.who.map(|w| format!(", {w:?}")).unwrap_or_default();
        text.push_str(&format!("\n  {}{who}{good}: by {} millionths", names.words.get(&f.what), f.by));
    }
    if why.faults.len() > 40 { text.push_str(&format!("\n  and {} more", why.faults.len() - 40)); }
    for other in &why.others { text.push_str(&format!("\n  {other}")); }
    text
}

fn people(board: &Board) -> u64 { board.groups.rows().iter().filter(|g| g.gone.is_none()).map(|g| u64::from(g.women) + u64::from(g.men) + u64::from(g.children)).sum() }

// ---------------------------------------------------------------- what is printed

/// Twelve letters and a space for each column.
fn print_head(heads: &[String]) {
    let cells: String = heads.iter().map(|h| format!(" {:>12}", h.chars().take(12).collect::<String>())).collect();
    println!("year       s{cells}");
}

fn print_row(row: &Row) {
    let cells: String = row.values.iter().map(|v| format!(" {:>12}", short(*v))).collect();
    let mark = row.mark.map(|m| format!("  {:016x}", m.exact)).unwrap_or_default();
    println!("{} {:>7.2}{cells}{mark}", row.year, row.seconds);
}

/// By the clock, so it says as much of who else is at work on the computer. Whether a year grows dearer for each head, `counted` says.
fn speed(paper: &Paper, keeping: f64) {
    let Some(slowest) = paper.rows.iter().max_by(|a, b| a.seconds.total_cmp(&b.seconds)) else { return };
    let all: f64 = paper.rows.iter().map(|r| r.seconds).sum();
    let many = paper.rows.len() as f64;
    println!("\n{many:.0} years in {all:.1} s, {:.2} s a year; the slowest, {}, took {:.2} s", all / many, slowest.year, slowest.seconds);
    println!("remembering them took {:.2} s a year beside that", keeping / many);
}

pub(crate) fn tell(happenings: &[board::Happening], least: f32, setup: &Setup, board: &Board) {
    let names = Plain { board: Some(board), ..setup.names() };
    for h in happenings.iter().filter(|h| h.weight >= least) {
        let because = h.because.as_ref().map(|b| format!(". {}", names.say(b))).unwrap_or_default();
        println!("    {}  {}{because}", written(h.day), names.say(&h.said));
    }
}

/// What the land of the region is used for: hectares of each crop, beasts of each kind, and how much
/// grass there is for them.
pub(crate) fn land(world: &World, setup: &Setup) {
    let (board, facts) = (world.board(), &setup.facts);
    let (mut crops, mut herds, mut uses): (BTreeMap<&str, f64>, BTreeMap<&str, (f64, f64)>, BTreeMap<String, f64>) = Default::default();
    for (id, t) in board.tracts.iter() {
        for (c, ha) in &t.crops { *crops.entry(&facts.crops[*c].name).or_default() += *ha as f64; }
        for (h, heads) in &t.herds {
            let kind = &facts.herds[*h];
            let row = herds.entry(&kind.name).or_default();
            *row = (row.0 + *heads as f64, row.1 + *heads as f64 * kind.eats_t * kind.grass * kind.mouths(kind.reared, 0.5));
        }
        if t.market.is_none() { continue; }
        for h in world.land().tracts.get(id).into_iter().flat_map(|t| &t.held).filter(|h| matches!(h.holder, Party::Farms(_))) { *uses.entry(format!("{:?}", h.what).to_lowercase()).or_default() += h.m2 as f64 / 1.0e4; }
    }
    let line = |list: Vec<(String, f64)>| { let mut list = list; list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0))); list.iter().filter(|x| x.1 >= 0.5).map(|(n, x)| format!("{n} {x:.0}")).collect::<Vec<_>>().join(", ") };
    println!("\nThe land, in hectares: {}", line(uses.clone().into_iter().collect()));
    println!("  under crops: {}", line(crops.into_iter().map(|(n, x)| (n.to_string(), x)).collect()));
    let eats: f64 = herds.values().map(|h| h.1).sum();
    println!("  beasts, grown: {}", line(herds.into_iter().map(|(n, x)| (n.to_string(), x.0)).collect()));
    let grass: f64 = ["pasture", "common"].iter().filter_map(|u| uses.get(*u)).sum();
    println!("  they and their young want {eats:.0} t of grass and hay a year, and there are {grass:.0} ha of pasture and common: {:.2} t a hectare (an English pasture gave a cow 2.8 to 3.0)", eats / grass.max(1.0));
}

fn towns(board: &Board) {
    let mut all: Vec<_> = board.towns_alive().collect();
    all.sort_by_key(|(id, t)| (std::cmp::Reverse(t.people), *id));
    println!("\n{:<20} {:>9} {:>8} {:>10} {:>9} {:>9}", "town", "people", "founded", "area, km2", "wage", "rooms empty");
    for (id, t) in all {
        let wage = board.living.get(id).map(|l| l.real_wage);
        println!("{:<20} {:>9} {:>8} {:>10.0} {:>9} {:>9}", t.name, t.people, t.founded.year(), t.area_km2, short(wage), t.rooms_empty);
    }
}

fn books(world: &World, setup: &Setup) {
    let books = world.books();
    let tally = books.tally();
    println!("\nThe books on {}: they balance, or the run would have stopped", written(world.today()));
    println!("  coin at the start {:>14.2}   added since {:>14.2}", tally.coin_at_start.to_f64(), tally.coin_added.to_f64());
    println!("  promises that stand: {}", books.deals().count());
    // Whoever is no more is seen out of the books within a year and a day, and some weeks. If the second number grows from year to year something never ends.
    let [open, places] = [[books.purses().count(), books.stores().count()], [books.rows()[0], books.rows()[1]]];
    println!("  open purses and stores: {} and {}, in lists of {} and {}", open[0], open[1], places[0], places[1]);
    for (longer_than, word) in [(0, "in all"), (world::books::A_YEAR_AND_A_DAY + 21, "gone for more than a year")] {
        let l = world.left(longer_than);
        println!("  still in the books though they are no more, {word}: {}, with {} purses, {} stores, {} promises, {:.2} pounds of coin and {:.2} of debts", l.who, l.purses, l.stores, l.promises, l.coin.to_f64(), l.owes.to_f64());
    }

    println!("\n  The largest payments of the last thirty days, in pounds");
    let mut paid: BTreeMap<String, f64> = BTreeMap::new();
    for p in &world.board().paid { *paid.entry(format!("{:?} to {:?}, {}", p.from, p.to, why_of(&format!("{:?}", p.why)))).or_default() += p.coin.to_f64().0; }
    let mut paid: Vec<(String, f64)> = paid.into_iter().collect();
    paid.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    for (what, coin) in paid.iter().take(48) { println!("    {coin:>14.2}  {what}"); }

    let t = &world.board().treasury;
    println!("\n  The government in a month, in pounds: {:.0} in its chest, {:.0} owed", t.coin.to_f64(), t.owes.to_f64());
    for (head, list) in [("took", &t.took), ("spent", &t.spent)] {
        let mut list: Vec<_> = list.iter().filter(|x| x.1.is_some()).collect();
        list.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0));
        for (why, coin) in list.iter().take(8) {
            // `Bought(WareId(17))` says what was bought.
            let what = format!("{why:?}");
            let ware = what.strip_prefix("Bought(WareId(").and_then(|n| n.trim_end_matches(')').parse().ok()).map(WareId::new);
            let what = ware.map_or(what, |w| format!("bought {}", super::names::ware_name(&setup.facts, w)));
            println!("    {:>14.2}  {head}, {what}", coin.to_f64());
        }
    }

    debts(world, setup);
    on_trust(world, setup);

    println!("\n  Goods since the first day, by what they weigh: come, gone, there now, in tonnes");
    let mut goods: Vec<(f64, String)> = tally
        .goods
        .iter()
        .map(|(id, t)| {
            let good = &setup.facts.goods[id];
            let w = if good.weight_t > 0.0 { good.weight_t } else { 0.0 };
            let (came, went, there) = (t.came.to_f64() * w, t.went.to_f64() * w, (t.at_start + t.came - t.went).to_f64() * w);
            (came, format!("{:<22} {came:>14.1} {went:>14.1} {there:>12.1}", good.name))
        })
        .filter(|(came, _)| *came > 0.0)
        .collect();
    goods.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    for (_, line) in goods.iter().take(30) { println!("    {line}"); }
    println!("    {} kinds of goods in all", goods.len());
}

/// Goods that were had and not paid for yet: who waits for whom, and how it has gone so far.
fn on_trust(world: &World, setup: &Setup) {
    let (books, today) = (world.books(), world.today());
    let kind = |p: Party| match p {
        Party::Works(_) => "works",
        Party::Firm(_) => "firms",
        Party::Merchant(_) => "merchants",
        Party::Group(_) => "families",
        Party::Farms(_) => "farms",
        Party::Bank(_) => "banks",
        _ => "others",
    };
    // By who sold and who bought: how many, pounds, pounds that are behind, pounds times days that they run.
    let mut sums: BTreeMap<(&str, &str), [f64; 4]> = BTreeMap::new();
    let (mut passed_on, mut goods): (f64, BTreeMap<GoodId, f64>) = (0.0, BTreeMap::new());
    for (_, d) in books.deals() {
        let Terms::Trust { owed, good, backs } = &d.terms else { continue };
        let s = sums.entry((kind(d.to), kind(d.from))).or_default();
        let owed = owed.to_f64();
        s[0] += 1.0;
        s[1] += owed;
        if d.behind.is_some() { s[2] += owed; }
        s[3] += owed * d.until.map_or(0, |u| u - d.since) as f64;
        *goods.entry(*good).or_default() += owed;
        if !backs.is_empty() { passed_on += owed; }
    }
    println!("\n  Goods had on trust and not yet paid for, in pounds");
    for ((to, from), [n, owed, behind, days]) in &sums { println!("    {owed:>14.2}  {from} owe {to}, {n:.0} promises, {behind:.2} of it behind, given {:.0} days", days / owed.max(1e-9)); }
    let (mut gave, mut lost, mut kept, mut late, mut failed) = (0.0, 0.0, 0.0, 0.0, 0);
    for (_, n) in books.names() {
        gave += n.gave.to_f64();
        lost += n.lost.to_f64();
        kept += n.kept.to_f64();
        late += n.late.to_f64();
        if n.failed_on.is_some_and(|d| today - d < 365) { failed += 1; }
    }
    let mut waits: Vec<(f64, String)> = books.deals().filter_map(|(id, d)| match &d.terms {
        Terms::Trust { owed, good, .. } if d.missed > 0 => Some((owed.to_f64(), format!("D{} {:.2} for {}, since {}, asked for {} times: {} with {:.2} in the purse, to {}", id.0, owed.to_f64(), setup.facts.goods[*good].name, written(d.since), d.missed, super::follow::called(world, setup, d.from), books.can_pay(d.from_purse).to_f64(), super::follow::called(world, setup, d.to)))),
        _ => None,
    }).collect();
    waits.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("    {} promises, {:.2} pounds, were not paid on their day and still stand; the largest:", waits.len(), waits.iter().map(|l| l.0).sum::<f64>());
    for (_, l) in waits.iter().take(16) { println!("      {l}"); }
    let mut by: BTreeMap<&str, [f64; 5]> = BTreeMap::new();
    for (who, n) in books.names() {
        let s = by.entry(kind(who)).or_default();
        for (s, x) in s.iter_mut().zip([1.0, n.kept.to_f64(), n.late.to_f64(), n.gave.to_f64(), n.lost.to_f64()]) { *s += x; }
    }
    for (who, [n, kept, late, gave, lost]) in by { println!("    {n:.0} {who}: paid {kept:.0} on the day and {late:.0} not; gave {gave:.0} and lost {lost:.0}"); }
    println!("    {passed_on:>14.2}  of it passed on to others. By what people remember: {gave:.0} given, {lost:.0} lost; {kept:.0} paid on the day, {late:.0} not; {failed} could not pay on some day of the last year");
    let mut goods: Vec<(f64, GoodId)> = goods.into_iter().map(|(g, c)| (c, g)).collect();
    goods.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    println!("    for {}", goods.iter().take(12).map(|(c, g)| format!("{} {c:.0}", setup.facts.goods[*g].name)).collect::<Vec<_>>().join(", "));
}

/// Who owes how much to whom and at what rate, what the banks think of it, and what is left lying
/// about that belongs to somebody who is no more.
fn debts(world: &World, setup: &Setup) {
    let (books, board) = (world.books(), world.board());
    let mut loans: Vec<(f64, String)> = books
        .deals()
        .filter_map(|(id, d)| match d.terms {
            Terms::Loan { lent, owed, rate, days, against, .. } if owed.is_some() => Some((
                owed.to_f64(),
                format!(
                    "{:>14.2} of {:>12.2} lent, {:>7.1}% a year for {:>5} days, since {}, {}missed {:>3}, D{} {} to {}, {against:?}",
                    owed.to_f64(), lent.to_f64(), rate.to_f64() * 100.0, days, written(d.since), if d.until.is_some() { "" } else { "rising, " }, d.missed, id.0,
                    super::follow::called(world, setup, d.from), super::follow::called(world, setup, d.to)
                ),
            )),
            _ => None,
        })
        .collect();
    loans.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    println!("\n  The largest of {} debts, in pounds", loans.len());
    for (_, line) in loans.iter().take(24) { println!("    {line}"); }

    println!("\n  Coin in all purses {:.2}, and notes of banks beside it {:.2}", books.purses().map(|(_, p)| p.metal().to_f64()).sum::<f64>(), books.all_paper().to_f64());
    // Who has lent to whom, and at what: neighbours through an attorney, and banks.
    let mut lenders: BTreeMap<String, (usize, f64, f64)> = BTreeMap::new();
    for (_, d) in books.deals() {
        if let Terms::Loan { owed, rate, kind, .. } = d.terms {
            let l = lenders.entry(format!("{} {kind:?}", format!("{:?}", d.to).split('(').next().unwrap_or(""))).or_default();
            *l = (l.0 + 1, l.1 + owed.to_f64(), l.2 + owed.to_f64() * rate.to_f64());
        }
    }
    println!("  Who has lent: loans, pounds owed, at what on the mean");
    for (who, (many, owed, by)) in lenders { println!("    {many:>7} {owed:>14.2} {:>6.2}%  {who}", 100.0 * by / owed.max(1e-9)); }
    let attorneys = board.banks.iter().filter(|(_, b)| b.gone.is_none() && b.door == board::Door::Notary).count();
    println!("\n  {attorneys} attorneys, and the banks: coin and others' notes, of that coin, own notes out, owed by borrowers, given up for lost of that, at other banks, owed to savers, own, asks");
    for (id, b) in board.banks.iter().filter(|(_, b)| b.gone.is_none() && b.door != board::Door::Notary) {
        let metal = books.purses_of(Party::Bank(id)).first().map_or(0.0, |p| books.metal(*p).to_f64());
        println!(
            "    {:>12.2} {:>12.2} {:>12.2} {:>14.2} {:>14.2} {:>12.2} {:>12.2} {:>14.2}  {:>6.1}% {:>6.1}%  {}{}",
            b.till.to_f64(), metal, b.notes.to_f64(), b.lent.to_f64(), b.doubt.to_f64(), b.to_banks.to_f64(), b.owes_savers.to_f64(), b.own.to_f64(), b.asks[0] * 100.0, b.asks[1] * 100.0,
            super::follow::called(world, setup, Party::Bank(id)), if b.door == board::Door::Shut { ", its doors are shut" } else if b.stopped { ", savers wait" } else { "" }
        );
    }

    // Houses: how many, and how far they are on the way from sound to fallen, those that are lived in
    // and those that stand empty.
    let (mut lived, mut empty, mut worn, mut fallen) = (0u64, 0u64, [0.0f64; 2], 0u64);
    for (_, s) in world.land().streets.iter().filter(|(_, s)| s.gone.is_none()) {
        for h in &s.houses {
            (lived, empty) = (lived + (h.count - h.empty) as u64, empty + h.empty as u64);
            worn[0] += h.worn[0] as f64 * (h.count - h.empty) as f64;
            worn[1] += h.worn[1] as f64 * h.empty as f64;
        }
        fallen += s.fallen.iter().map(|f| f.count as u64).sum::<u64>();
    }
    let share = |i: usize, n: u64| worn[i] / 10.0 / n.max(1) as f64;
    println!("\n  Houses: {lived} lived in, {:.0}% worn; {empty} empty, {:.0}% worn; walls of {fallen} that fell", share(0, lived), share(1, empty));

    let mut rising: Vec<_> = board.projects.iter().filter(|(_, p)| matches!(p.state, board::ProjectState::Waiting | board::ProjectState::Rising | board::ProjectState::Stopped)).collect();
    rising.sort_by(|a, b| b.1.bill.cmp(&a.1.bill).then(a.0.cmp(&b.0)));
    println!("\n  The dearest of {} things that are planned, rising or at a stand, in pounds", rising.len());
    for (id, p) in rising.iter().take(6) {
        use board::ProjectWhat::*;
        let build = match &p.what {
            Plant { build, .. } | Homes { build, .. } | Farmhouse { build, .. } | Public { build, .. } | Ground { build, .. } | Dam { build, .. } | Net { build, .. } => setup.facts.builds[*build].name.as_str(),
            Way { .. } => "a way",
            Bore { .. } => "a bore",
        };
        println!("    {:>14.2}  {:>3.0}% done  {build}, {}", p.bill.to_f64(), p.share_done * 100.0, super::follow::called(world, setup, Party::Project(*id)));
    }

    // Mines by their depth, those that are at work first; and works of more than one step.
    let mut mines: Vec<_> = board.works.iter().filter(|(_, w)| w.lode.is_some() && w.state != board::WorksState::Gone).collect();
    mines.sort_by(|a, b| (b.1.hands > 0.0).cmp(&(a.1.hands > 0.0)).then(b.1.depth_m.total_cmp(&a.1.depth_m)).then(a.0.cmp(&b.0)));
    let at_work = mines.iter().filter(|m| m.1.hands > 0.0).count();
    println!("\n  {} mines and pits, {at_work} at work, the deepest of them", mines.len());
    for (id, w) in mines.iter().take(6) {
        let digs = w.makes.first().map_or("", |m| setup.facts.recipes[m.recipe].name.as_str());
        println!("    {:>6.0} m  {:>6.1} hands  {:?}  {} {digs}", w.depth_m, w.hands, w.state, super::follow::called(world, setup, Party::Works(*id)));
    }
    let several: Vec<String> = board.works.iter().filter(|(_, w)| w.makes.len() > 1 && w.state != board::WorksState::Gone).map(|(id, w)| {
        let steps: Vec<&str> = w.makes.iter().map(|m| setup.facts.recipes[m.recipe].name.as_str()).collect();
        format!("W{} {}", id.0, steps.join(" + "))
    }).collect();
    println!("\n  {} works with more than one step under their roof", several.len());
    for line in several.iter().take(12) { println!("    {line}"); }

    let gone = world.gone();
    let kind = |who: Party| format!("{who:?}").split('(').next().unwrap_or("").to_string();
    let mut left: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    let mut add = |what: String, much: f64| {
        let l = left.entry(what).or_default();
        l.0 += 1;
        l.1 += much;
    };
    // Also those with nothing in them, which are what fills the books of an old country.
    let with = |empty: bool| if empty { " with nothing in them" } else { "" };
    for (_, p) in books.purses().filter(|(_, p)| gone(p.owner)) { add(format!("{}: purses{}, pounds", kind(p.owner), with(!p.coin.is_some())), p.coin.to_f64()); }
    for (_, s) in books.stores().filter(|(_, s)| gone(s.owner)) {
        add(format!("{}: stores{}, tonnes", kind(s.owner), with(s.goods.iter().all(|g| !g.1.is_some()))), s.goods.iter().map(|(g, a)| a.to_f64() * setup.facts.goods[*g].weight_t).sum());
    }
    for (_, d) in books.deals() {
        if let Terms::Loan { owed, .. } | Terms::Savings { owed } = d.terms {
            if gone(d.from) { add(format!("{}: owes, pounds", kind(d.from)), owed.to_f64()); }
            if gone(d.to) { add(format!("{}: is owed, pounds", kind(d.to)), owed.to_f64()); }
        }
    }
    for (_, s) in world.land().sites.iter().filter(|(_, s)| s.gone.is_none() && gone(s.holder)) { add(format!("{}: sites, square metres", kind(s.holder)), s.edge.area_m2()); }
    let mut purses: Vec<(f64, String)> = books
        .purses()
        .filter(|(_, p)| gone(p.owner) && p.coin.is_some())
        .map(|(_, p)| (p.coin.to_f64(), format!("{:?} of {:?}{}", p.owner, p.home, board.gone_since(p.owner).map_or(String::new(), |d| format!(", gone since {}", written(d))))))
        .collect();
    purses.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    println!("\n  What belongs to somebody who is no more");
    for (coin, whose) in purses.iter().take(8) { println!("    {coin:>22.2}  {whose}"); }
    if left.is_empty() { println!("    nothing"); }
    for (what, (many, much)) in left { println!("    {many:>7} {much:>14.2}  {what}"); }
}

/// All that was bought is one line, whatever the good: `Bought(WareId(17))` is "Bought".
fn why_of(why: &str) -> &str { why.split('(').next().unwrap_or(why) }

/// Whether somebody would be the first to make a good, town by town.
fn first(world: &World, good: GoodId) {
    println!("\nBeing the first to make {}", world.facts().goods[good].name);
    for (town, t) in world.board().towns_alive() {
        let line = &world.board().wares[(town, world.facts().find.good_ware[good])];
        println!("  {} ({} people): {}", t.name, t.everybody(), if line.price.or(line.next).is_some() { format!("sold there at {}, {} a month", line.price.or(line.next).unwrap_or_default().to_f64(), line.sold.to_f64()) } else { "nobody sells it".to_string() });
        for l in world.first(town, good) { println!("      {l}"); }
    }
}

/// What the homes of each town would give for what they cannot have.
fn wishes(world: &World) {
    println!("\nWhat homes would give, by the year, for what they cannot have: pounds and how many");
    for (town, t) in world.board().towns_alive() {
        println!("  {} ({} people)", t.name, t.everybody());
        for w in world.board().wishes(town) {
            let steps: Vec<String> = w.steps.iter().map(|s| format!("{:.3}: {:.1}", s.pounds, s.many)).collect();
            println!("    {:<20} {}", world.facts().goods[w.good].name, steps.join("  "));
        }
    }
}

/// Who knows each idea, who goes by it, by size of the user, and what keeps the rest: how much of the
/// work that it could change is done by it, in hands.
fn ideas(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let towns: Vec<TownId> = board.towns_alive().map(|t| t.0).filter(|t| t.index() < board.known.rows()).collect();
    println!("\nIdeas: how many of {} towns know it, how many times over it would pay (least and most), and for each kind of user", towns.len());
    println!("what share of the work small, middling and large ones do by it, of how many hands' work, and why the rest do not");
    for (id, i) in facts.ideas.iter() {
        let know = towns.iter().filter(|t| board.knows(**t, id)).count();
        if know == 0 { continue; }
        let pays: Vec<f32> = towns.iter().filter_map(|t| board.known[(*t, id)].pays).collect();
        let ends = if pays.is_empty() { "    ?".to_string() } else { format!("{:.1}-{:.1}", pays.iter().copied().fold(f32::INFINITY, f32::min), pays.iter().copied().fold(0.0, f32::max)) };
        println!("  {:<26} {:>5} {know:>3} towns  pays {ends}", i.name, i.year);
        for who in board::Users::EACH {
            let mut all = board::UseLine::new(id, who);
            for l in towns.iter().flat_map(|t| board.uses_of(*t, id)).filter(|l| l.who == who) {
                for s in 0..board::SIZES {
                    all.could[s] += l.could[s];
                    all.does[s] += l.does[s];
                    all.many[s] += l.many[s];
                    all.takers[s] += l.takers[s];
                }
                for (a, b) in all.not.iter_mut().zip(l.not) { *a += b; }
            }
            if all.could() <= 0.0 { continue; }
            let sizes: Vec<String> = (0..board::SIZES).filter(|s| all.could[*s] > 0.0).map(|s| format!("{} {:.0}% of {:.0} hands, {:.0} of {:.0}", ["small", "middling", "large"][s], 100.0 * all.does[s] / all.could[s], all.could[s], all.takers[s], all.many[s])).collect();
            let why: Vec<String> = board::WhyNot::EACH.iter().zip(all.not).filter(|w| w.1 > 0.5).map(|(w, n)| format!("{w:?} {n:.0}")).collect();
            println!("      {who:?}: {}   not: {}", sizes.join("; "), why.join(", "));
        }
    }
    // Works with a gate of their own differ in how well they are run. The small shops of a town are
    // counted together, and there the good and the bad are one.
    let mut trades: BTreeMap<GoodId, [Vec<f32>; 2]> = BTreeMap::new();
    for w in board.works.rows().iter().filter(|w| w.site.is_some()) {
        let Some(m) = w.makes.iter().max_by(|a, b| a.a_month.total_cmp(&b.a_month)) else { continue };
        let runs = matches!(w.state, board::WorksState::Running | board::WorksState::Slack);
        trades.entry(facts.recipes[m.recipe].main()).or_default()[usize::from(!runs)].push(m.skill);
    }
    println!("\nHow well works of one trade do it, 1 being as the recipe has it: those that run, and those that stand cold or are ruins");
    for (good, [mut run, cold]) in trades.into_iter().filter(|t| t.1[0].len() + t.1[1].len() > 2) {
        run.sort_by(f32::total_cmp);
        let mean = |l: &[f32]| if l.is_empty() { "      -".to_string() } else { format!("{:>7.2}", l.iter().sum::<f32>() / l.len() as f32) };
        let ends = run.first().zip(run.last()).map_or(String::new(), |(a, b)| format!("from {a:.2} to {b:.2}"));
        println!("  {:<22} {:>3} run {} {ends:<18} {:>3} do not {}", facts.goods[good].name, run.len(), mean(&run), cold.len(), mean(&cold));
    }
}

fn limits() {
    let mut hits = limit::hits();
    hits.sort_by_key(|(name, many)| (std::cmp::Reverse(*many), *name));
    println!("\nLimits that decided something. Each hides a cause that is missing.");
    if hits.is_empty() { println!("  none"); }
    for (name, many) in hits { println!("  {many:>12}  {name}"); }
}

/// Rows of houses that a firm has ordered for the hands of its works, and how far they have come.
fn cottages(world: &World) {
    let rows: Vec<_> = world.board().projects.iter().filter(|(_, p)| matches!((&p.what, p.for_whom), (board::ProjectWhat::Homes { .. }, Party::Firm(_)))).map(|x| x.1).collect();
    println!("  {} rows of cottages were ordered for the hands of a works", rows.len());
    for p in rows {
        let board::ProjectWhat::Homes { count, .. } = p.what else { continue };
        println!("    {count} houses in {}, wanted since {}: {:?}, {:.0} in 100 done, {:.0} of {:.0} pounds spent", world.board().towns[p.town].name, written(p.since), p.state, 100.0 * p.share_done, p.spent.to_f64(), p.bill.to_f64());
    }
}
