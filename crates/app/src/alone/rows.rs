//! What one row of each list stands for: people to a group, people in its streets to a market, hands to a works, hectares to a tract.
//!
//! A day costs by its rows and not by its people. Where a list grows and what it holds does not, each row is worth less and costs as
//! much, and nobody sees it in a year that takes half a second longer than the last: of the 76 markets of a country that was played to
//! 1854 two in three had hardly anybody in their streets, for fifty years. So each list is weighed near the beginning and at the end,
//! with what one row costs a day, and it says so where a row has come to stand for less than half of what it did.
//!
//! Near the beginning is the last evening of the first year. The first evening lays a country out in fewer rows than it then lives in: five
//! times as many benches stand after a year as were planned, and whoever held against that would be warned every time.

use super::Command;
use super::args::Args;
use super::names::written;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use super::stopwatch::{self, Sheet};
use base::*;
use board::{ProjectState, WorksLine, WorksState};
use std::collections::BTreeMap;
use world::World;
use world::books::{Leased, Terms};

pub(crate) const ROWS: Command = Command {
    name: "rows",
    short: "how many rows each list has, what one of them stands for, now and at the start, and what it costs a day",
    help: concat!(
        "
iso-run rows: begins a region, lives it to a year, and prints for each list how many of its rows live and what one of them
stands for, on the mean and in the middle one, beside the same at the end of the first year. `iso-run run --stopwatch` ends with
the same table. If less than two years are lived it stands beside the first evening, which lays a country out in fewer rows
than it soon has.

  iso-run rows --quick --number 7 --cut 120,160 --to 1760
  iso-run rows --game FOLDER --take-up FILE --days 5 --against FILE     a country that is grown, beside itself when it was young

  hollow is how many stand for less than half of what the middle one did then. Under the table it says so where
  a row, on the mean or in the middle, has come to stand for less than half of what it did.
  The last columns are millionths of a second a day for one row: all steps together that go through the list, and which those are.

  --to YEAR           lives until the end of the year before it (default 1760)
  --days N            lives so many days instead; with 0 only the first evening is looked at
  --against FILE      a world that was put away (`iso-run run --keep-at`), to hold it against
  --work              goes by what each thread did and not by the clock (`iso-run run --help`)
",
        setup_help!()
    ),
    run,
};

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1760)?;
    let days: Option<i32> = args.text("days")?.map(|t| t.parse().map_err(|e| format!("--days {t}: {e}"))).transpose()?;
    let (work, against) = (args.flag("work"), args.text("against")?);
    args.done()?;
    let mut start = against.as_ref().map(|file| World::fetch(&std::fs::read(file).map_err(|e| format!("{file}: {e}"))?).map(|w| Rows::of(&w)).map_err(|e| format!("{file}: {e}"))).transpose()?;
    let mut world = begin(&setup)?;
    let begun = world.today();
    if start.is_none() { start = Some(Rows::of(&world)); }
    let last = days.map_or_else(|| Day::of(to, Month(0), 1), |n| world.today() + 1 + n);
    let mut watched = Sheet::default();
    stopwatch::start(work);
    while world.today() + 1 < last {
        world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        let ends = world.today() + 1 >= last;
        if world.today().is_year_end() || ends { watched.year(world.today().year(), false); }
        if against.is_none() && !ends && is_first_year(begun, world.today()) { start = Some(Rows::of(&world)); }
    }
    if let Some(start) = start { Rows::of(&world).print(&start, &watched, world.today() - begun); }
    idle(&world);
    Ok(())
}

/// Has the first year that was lived from its beginning just come to its end?
pub(crate) fn is_first_year(begun: Day, today: Day) -> bool { today.is_year_end() && (360..725).contains(&(today - begun)) }

/// One list: how long it is, what each of its living rows stands for, the least first, in what, and the steps of a day that go through it.
struct List { name: &'static str, long: usize, each: Vec<f64>, of: &'static str, steps: &'static [&'static str] }

impl List {
    fn mean(&self) -> f64 { self.each.iter().sum::<f64>() / self.each.len().max(1) as f64 }
    fn middle(&self) -> f64 { self.each.get(self.each.len() / 2).copied().unwrap_or(0.0) }
    fn below(&self, least: f64) -> usize { self.each.partition_point(|x| *x < least) }
}

/// Hands who work there, masters among them.
fn hands(w: &WorksLine, day: f64) -> f64 { f64::from(w.hands) + f64::from(w.own.sits) / day }

/// Works by what they make: how many stand, in how many of them hardly anybody works, how those are said to stand, and for how many years they have.
pub(crate) fn idle(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let day = world.usual_day();
    let mut by: std::collections::BTreeMap<String, (usize, f64, usize, [usize; 6], f64, usize)> = Default::default();
    for (_, w) in board.works.iter().filter(|(_, w)| w.state != board::WorksState::Gone) {
        let what = w.now.makes.first().map_or("nothing".to_string(), |m| facts.goods[facts.recipes[m.recipe].main()].name.clone());
        let n = hands(w, day);
        for key in [what, "ALL".to_string()] {
            let e = by.entry(key).or_default();
            (e.0, e.1) = (e.0 + 1, e.1 + n);
            if n < 0.2 { e.2 += 1; e.3[w.state as usize] += 1; e.4 += f64::from(board.day - w.since) / rate::YEAR; e.5 += (w.own.shops > 0.0) as usize; }
        }
    }
    let mut all: Vec<_> = by.into_iter().collect();
    all.sort_by_key(|x| std::cmp::Reverse(x.1.2));
    println!("\n  works by what they make{:>16}{:>10}{:>12}   rising running slack cold derelict   years so   small shops", "all", "hands", "idle ones");
    for (what, (n, h, idle, s, years, small)) in all.into_iter().take(30) { println!("  {what:<24}{n:>15}{h:>10.0}{idle:>12}   {:>6}{:>8}{:>6}{:>5}{:>9}   {:>8.1}   {small:>8}", s[0], s[1], s[2], s[3], s[4], years / idle.max(1) as f64); }
}

/// All lists on one evening.
pub(crate) struct Rows { day: Day, lists: Vec<List> }

impl Rows {
    pub fn of(world: &World) -> Rows {
        let (board, land, ways, books, facts) = (world.board(), world.land(), world.ways(), world.books(), world.facts());
        let mut lists: Vec<List> = Vec::new();
        let mut put = |name, long, mut each: Vec<f64>, of, steps| { each.sort_by(f64::total_cmp); lists.push(List { name, long, each, of, steps }); };

        let groups = board.groups.rows();
        put("groups", groups.len(), groups.iter().filter(|g| g.gone.is_none()).map(|g| f64::from(g.women + g.men + g.children)).collect(), "people", &["act/people", "hear/people", "night/post/people"]);
        let benches: Vec<f64> = super::benches::seats(world).iter().filter(|s| s.makes.is_some()).map(|s| s.worked).collect();
        put("benches", benches.len(), benches, "hours worked a week", &["act/people/a week of a household/the bench"]);

        put("markets", board.towns.len(), board.towns_alive().map(|t| f64::from(t.1.people)).collect(), "people in its streets", &["markets", "act/towns", "hear/towns", "night/post/towns"]);
        put("villages", board.villages.len(), board.villages.rows().iter().filter(|v| v.stands()).map(|v| f64::from(v.everybody())).collect(), "people", &["act/towns/villages day"]);
        let stalls: Vec<f64> = board.towns_alive().filter(|t| t.0.index() < board.wares.rows()).flat_map(|(t, _)| facts.goods.ids().map(move |g| (t, g))).filter_map(|(t, g)| {
            let l = &board.wares[(t, facts.ware(facts::Ware::Good(g)))];
            (l.sold.is_some() || l.offered.is_some() || l.lacking().is_some()).then(|| l.sold.to_f64().0 * l.price.or(l.slow).map_or(0.0, Price::to_f64))
        }).collect();
        put("stalls", board.wares.rows() * facts.goods.len(), stalls, "pounds of a good sold a month", &["markets"]);
        put("streets", land.streets.len(), land.streets.rows().iter().filter(|s| s.gone.is_none()).map(|s| s.houses.iter().map(|h| f64::from(h.count)).sum()).collect(), "houses", &["act/towns/streets day"]);
        let homes = || land.streets.rows().iter().filter(|s| s.gone.is_none()).flat_map(|s| &s.houses).chain(land.tracts.rows().iter().filter(|t| t.into.is_empty()).flat_map(|t| &t.homes));
        put("rows of houses", homes().count(), homes().map(|h| f64::from(h.count)).collect(), "houses", &["act/towns/streets day", "act/towns/farms day"]);

        // Hours of a working day.
        let day = world.usual_day();
        let stands = |s: WorksState| !matches!(s, WorksState::Derelict | WorksState::Gone);
        let works = board.works.rows();
        put("works", works.len(), works.iter().filter(|w| stands(w.state)).map(|w| hands(w, day)).collect(), "hands", &["act/works", "hear/works", "night/post/works"]);
        let of_firm = |f: &board::FirmLine| f.works.iter().filter_map(|w| board.works.get(*w)).filter(|w| stands(w.state)).map(|w| hands(w, day)).sum();
        put("firms", board.firms.len(), board.firms.rows().iter().filter(|f| f.gone.is_none()).map(of_firm).collect(), "hands", &["act/works/owners", "act/works/large decisions"]);

        let shops = world.shops();
        put("merchants", shops.len(), shops.iter().map(|s| s.sells).collect(), "pounds sold a year", &["act/trade/houses"]);
        put("their shelves", shops.iter().map(|s| s.shelves as usize).sum(), shops.iter().flat_map(|s| (0..s.shelves).map(|_| s.sells / f64::from(s.shelves))).collect(), "pounds sold a year", &["act/trade/houses/mind"]);
        let yards = world.yards();
        put("carriers' lines", yards.len(), yards.iter().map(|y| y.km).collect(), "tonne-kilometres a day", &["act/trade/carriers"]);
        let mut goes: BTreeMap<(TownId, TownId), f64> = board.towns_alive().flat_map(|a| board.towns_alive().map(move |b| ((a.0, b.0), 0.0))).filter(|(k, _)| k.0 != k.1).collect();
        for f in &board.flows { if let Some(x) = goes.get_mut(&(f.from, f.to)) { *x += f.coin.to_f64().0; } }
        put("pairs of markets", board.routes.len() * board.routes.len(), goes.into_values().collect(), "pounds of goods sent a month", &["act/trade/routes to all towns"]);

        let tracts = || land.tracts.rows().iter().filter(|t| t.into.is_empty());
        let ha = |m2: i64| m2 as f64 / 1.0e4;
        put("tracts", land.tracts.len(), tracts().map(|t| ha(t.area_m2)).collect(), "hectares", &["act/fields", "hear/fields", "night/post/fields"]);
        put("holdings", tracts().map(|t| t.held.len()).sum(), tracts().flat_map(|t| &t.held).map(|h| ha(h.m2)).collect(), "hectares", &["act/towns/tracts day"]);
        put("families' fields", board.holdings.len(), board.holdings.iter().map(|h| f64::from(h.ha)).filter(|x| *x > 0.0).collect(), "hectares", &["act/people/a week of a household/their own ground"]);
        put("sites", land.sites.len(), land.sites.rows().iter().filter(|s| s.gone.is_none()).map(|s| ha(s.on.iter().map(|o| o.1).sum())).collect(), "hectares", &["act/building/sites minded"]);

        let rises = |s: ProjectState| matches!(s, ProjectState::Waiting | ProjectState::Rising | ProjectState::Stopped);
        put("projects", board.projects.len(), board.projects.rows().iter().filter(|p| rises(p.state)).map(|p| p.bill.to_f64()).collect(), "pounds of its bill", &["act/building/every plan by itself"]);
        put("ways", ways.links.len(), ways.links.rows().iter().filter(|l| l.closed.is_none()).map(|l| l.length_m / 1000.0).collect(), "kilometres", &["act/building/links minded", "act/trade/routes to all towns", "act/trade/houses/the nearest markets of all land"]);
        put("nets", board.nets.len(), board.nets.iter().map(|n| f64::from(n.homes)).collect(), "homes", &["act/building/nets minded", "act/building/what lies in the streets"]);
        put("banks", board.banks.len(), board.banks.rows().iter().filter(|b| b.gone.is_none()).map(|b| b.lent.to_f64()).collect(), "pounds lent", &["act/banks", "hear/banks", "night/post/banks"]);

        let [purses, stores, promises] = books.rows();
        put("purses", purses, books.purses().map(|p| p.1.coin.to_f64()).collect(), "pounds", &[]);
        let worth = world.first_worth();
        put("stores", stores, books.stores().map(|s| s.1.goods.iter().map(|(g, a)| a.to_f64() * worth[g.index()]).sum()).collect(), "pounds of goods at the prices of 1750", &["morning/spoiling", "what sours"]);
        let mut by: [Vec<f64>; 8] = Default::default();
        for (_, d) in books.deals() {
            let (kind, much) = match &d.terms {
                Terms::Job { hours_a_day, .. } => (0, hours_a_day.to_f64() / day),
                Terms::Lease { what: Leased::Rooms { rooms, .. }, .. } => (1, f64::from(*rooms)),
                Terms::Lease { a_month, .. } => (2, a_month.to_f64().0 * 12.0),
                Terms::Loan { owed, .. } => (3, owed.to_f64()),
                Terms::Savings { owed } => (4, owed.to_f64()),
                Terms::Trust { owed, .. } => (5, owed.to_f64()),
                Terms::Owned { parts, .. } => (6, f64::from(*parts) / 10.0),
                Terms::Supply { .. } | Terms::Dues { .. } => (7, d.a_year().0),
            };
            by[kind].push(much);
        }
        const KINDS: [(&str, &str); 8] = [("work", "hands"), ("leases of rooms", "rooms"), ("leases of land", "pounds a year"), ("loans", "pounds owed"), ("savings", "pounds"), ("goods on trust", "pounds"), ("shares", "in 100 of the whole"), ("supplies and dues", "pounds a year")];
        put("promises, all", promises, by.iter().flatten().map(|_| 1.0).collect(), "promise", &["morning/what falls due"]);
        for ((name, of), each) in KINDS.into_iter().zip(by) { put(name, each.len(), each, of, &[]); }
        Rows { day: world.today(), lists }
    }

    /// The table: these lists, and what they were on the evening of `start`, with what the steps took that were `watched` over so many days.
    pub fn print(&self, start: &Rows, watched: &Sheet, days: i32) {
        println!("\n  what one row of each list stands for on {}, and what it did on {}", written(self.day), written(start.day));
        println!("  {:<18}{:>9}{:>9}{:>10}{:>10}{:>8}{:>10}{:>10}{:>10}  {:<46}{:>8}", "", "rows", "living", "one", "middle", "hollow", "living", "one", "middle", "of what", "us a day");
        let mut warns = Vec::new();
        for (l, was) in self.lists.iter().zip(&start.lists) {
            if l.long == 0 && was.long == 0 { continue; }
            let half = was.middle() / 2.0;
            // A step that nobody took stands there with a question mark: it has another name by now, or its day has not come.
            // The days that were measured had so many rows in the mean; those of a world that was put away long before had others.
            let many = if self.day - start.day <= days { (l.each.len() + was.each.len()) as f64 / 2.0 } else { l.each.len() as f64 };
            let each = days.max(1) as f64 * many.max(1.0);
            let steps: Vec<(&str, Option<f64>)> = l.steps.iter().map(|s| (*s, watched.of(s).map(|t| t * 1.0e6 / each))).collect();
            let all = steps.iter().filter_map(|s| s.1).reduce(|a, b| a + b).map_or(String::new(), |us| format!("{us:.1}"));
            let costs = if days == 0 || steps.is_empty() { String::new() } else { format!("{all:>8}  {}", steps.iter().map(|(name, us)| us.map_or(format!("{name} ?"), |us| format!("{name} {us:.1}"))).collect::<Vec<_>>().join(", ")) };
            println!("  {:<18}{:>9}{:>9}{:>10}{:>10}{:>8}{:>10}{:>10}{:>10}  {:<46}{costs}", l.name, l.long, l.each.len(), short(l.mean()), short(l.middle()), l.below(half), was.each.len(), short(was.mean()), short(was.middle()), l.of);
            if l.each.is_empty() || was.each.is_empty() { continue; }
            for (which, now, then) in [("on the mean", l.mean(), was.mean()), ("in the middle", l.middle(), was.middle())] {
                if now < then / 2.0 { warns.push(format!("{}: {which} one stands for {} {}, and stood for {}; there are {} and were {}", l.name, short(now), l.of, short(then), l.each.len(), was.each.len())); break; }
            }
        }
        if !warns.is_empty() { println!("\n  LESS THAN HALF OF WHAT IT WAS"); }
        for w in warns { println!("  ! {w}"); }
    }
}

/// Three figures or so, whatever its size.
fn short(x: f64) -> String {
    match x.abs() { a if a >= 1.0e6 => format!("{:.1}M", x / 1.0e6), a if a >= 100.0 => format!("{x:.0}"), a if a >= 1.0 => format!("{x:.1}"), a if a > 0.0 => format!("{x:.3}"), _ => "0".to_string() }
}
