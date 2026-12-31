//! One line of counts for each year that anybody lives, with somebody at the screen or without: how a country does by the goals of a first century, whether
//! anything is out of joint, and whether the program stays well.
//!
//! A game lasts a hundred years and more, and what goes wrong in it takes decades: a price that runs away, a year that takes six times as long
//! as the first, books full of the purses of the dead. All of these figures were there and none stood where somebody looked. So they stand together in one short
//! file, `vitals.csv`, beside whatever was lived: in the folder of a game, and beside the sheet of `iso-run run`. That of a game says of each line which
//! history it tells of. A history that parted from another has no lines of its own for the years before.
//!
//! The goals come first and hunger is one figure among others: people take in the land, new ways are used as they come, works are built and run, people
//! are drawn out of the fields. Nothing in the game goes by any of it, and no figure is a target.

use crate::HistoryId;
use base::*;
use facts::{Catalogue, Ware};
use record::{At, Figure, MeasureId, Record, WHOLE};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use world::{Counts, Dwelling, Rows, World};

pub const FILE: &str = "vitals.csv";

/// What a figure is measured by when somebody asks whether it has grown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Per {
    /// A share, a number of times, a level: it is what it is.
    Itself,
    /// An amount: twice the people have twice as much of it.
    Head,
    /// Rows of the books: twice the families, works and firms want twice as many.
    Living,
}

/// What it tells of. The first four are the goals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of { Land, NewWays, Works, OutOfTheFields, Guard, Health }

#[derive(Debug)]
pub struct Vital { pub key: &'static str, pub of: Of, pub per: Per }
const fn v(key: &'static str, of: Of, per: Per) -> Vital { Vital { key, of, per } }

/// In the order of the columns. What bears the name of a measure of the record is that measure for the whole region.
pub static LIST: &[Vital] = &[
    // Hectares under the plough, and the share of all land that nobody uses.
    v("field_land", Of::Land, Per::Head),
    v("wild_land", Of::Land, Per::Itself),
    v("towns", Of::Land, Per::Head),
    // Ideas that some town knows; those by which somebody does his work; and of all the work that ideas known on the spot could change, the share that is done by them.
    v("ideas_anywhere", Of::NewWays, Per::Itself),
    v("ideas_used", Of::NewWays, Per::Itself),
    v("ideas_do", Of::NewWays, Per::Itself),
    // Hands beside wheels that something turns.
    v("power_water", Of::NewWays, Per::Head),
    v("power_wind", Of::NewWays, Per::Head),
    v("power_steam", Of::NewWays, Per::Head),
    v("power_engine", Of::NewWays, Per::Head),
    v("power_wire", Of::NewWays, Per::Head),
    // Works that stand, small shops among them; those at which somebody is at work tonight; hands; and what they do of what they could.
    v("works_count", Of::Works, Per::Head),
    v("works_run", Of::Works, Per::Head),
    v("works_hands", Of::Works, Per::Head),
    v("in_use", Of::Works, Per::Itself),
    // Pounds a year that go into what is built, and the share that is of all that is made.
    v("investment", Of::Works, Per::Head),
    v("investment_share", Of::Works, Per::Itself),
    // The share of all people who live off the land, by what they are called; of all hours of work those that go to fields, beasts and woods, whoever gives them; how many people
    // there are for each whose work that is, by hours, himself among them; and the share who live in the streets of a town.
    v("off_the_land", Of::OutOfTheFields, Per::Itself),
    v("land_hours_share", Of::OutOfTheFields, Per::Itself),
    v("each_feeds", Of::OutOfTheFields, Per::Itself),
    v("in_towns", Of::OutOfTheFields, Per::Itself),
    // What an hour of work makes, on the land and off it, in pounds of the first year: whether hands can be spared.
    v("output_hour", Of::OutOfTheFields, Per::Itself),
    // The share who have their work in the streets of a town, wherever they sleep. And of all people the share who sleep there and work there, and of those who sleep there and
    // walk out to the land: a town of sleepers is none. People in the largest town.
    v("work_in_towns", Of::OutOfTheFields, Per::Itself),
    v("live_by_work", Of::OutOfTheFields, Per::Itself),
    v("town_ploughs", Of::OutOfTheFields, Per::Itself),
    v("largest_town", Of::OutOfTheFields, Per::Itself),
    v("all_people", Of::Guard, Per::Itself),
    // Pounds a head and year at the prices of the first year: all that families ate, burnt, wore out and had done for them, their own bread too. Empty for the years since a
    // kept game was opened, for what was used in the first year is not kept.
    v("homes_use", Of::Guard, Per::Itself),
    v("hungry", Of::Guard, Per::Head),
    v("deaths", Of::Guard, Per::Head),
    v("price_level", Of::Guard, Per::Itself),
    // Pounds a year for a room in the streets of the towns and for one in the lanes on their land, and what a room has to let for if a new one is to pay. Rooms in both, and
    // those that were finished since the first day and that were given up half built.
    v("rent_in_streets", Of::Guard, Per::Itself),
    v("rent_in_lanes", Of::Guard, Per::Itself),
    v("rent_to_build", Of::Guard, Per::Itself),
    v("rooms_in_streets", Of::Guard, Per::Head),
    v("rooms_in_lanes", Of::Guard, Per::Head),
    // Of those in the streets the ones in houses that a mason and a joiner have built: a town of turf huts is none.
    v("rooms_of_masons", Of::OutOfTheFields, Per::Head),
    v("built_in_streets", Of::Guard, Per::Head),
    v("built_in_lanes", Of::Guard, Per::Head),
    v("left_in_streets", Of::Guard, Per::Head),
    v("left_in_lanes", Of::Guard, Per::Head),
    // Of a thousand people who sleep in the streets of a town, how many died in the year, and of a thousand on the land.
    v("dead_in_streets", Of::Guard, Per::Itself),
    v("dead_on_land", Of::Guard, Per::Itself),
    // Of the good that is dearest beside what it costs and once went for, how many times that. Its name stands in the last column.
    v("dearest", Of::Guard, Per::Itself),
    // Of all coin, the share that has not moved for a year where it should.
    v("coin_lies", Of::Guard, Per::Itself),
    // Seconds of one processor for a day of this country. Others at work on the computer make them up to twice as many, though far less than those by the clock.
    v("thread_seconds", Of::Health, Per::Head),
    // Seconds by the clock for a day, while it is worked out and shown. From these the page on which a game begins says what a year will take (`pace`).
    v("day_seconds", Of::Health, Per::Head),
    // Megabytes of the state that is kept at the end of the year, before they are pressed.
    v("year_mb", Of::Health, Per::Head),
    // Families, works, firms, merchants, sites, banks and towns that are there today, and what the books have for them: rows, those that stand, and those that belong
    // to somebody who is gone.
    v("living", Of::Health, Per::Head),
    v("purse_rows", Of::Health, Per::Living),
    v("purses", Of::Health, Per::Living),
    v("purses_gone", Of::Health, Per::Living),
    v("purses_gone_empty", Of::Health, Per::Living),
    v("store_rows", Of::Health, Per::Living),
    v("stores", Of::Health, Per::Living),
    v("stores_gone", Of::Health, Per::Living),
    v("stores_gone_empty", Of::Health, Per::Living),
    v("promise_rows", Of::Health, Per::Living),
    v("promises", Of::Health, Per::Living),
    v("promises_gone", Of::Health, Per::Living),
];

/// What only the world can say, counted on the last evening of a year. The rest is asked of the record as soon as that has the month.
#[derive(Clone, Debug)]
pub struct Counted {
    pub day: Day,
    pub counts: Counts,
    /// Measures of each good that families used at home, by the year.
    pub homes: Vec<f64>,
    /// The same in the first year that was counted, how many people there were at its end, and which year that was.
    pub homes_first: (Vec<f64>, f64, i32),
    pub dwelling: Dwelling,
    pub works_run: f64,
    /// What a kept state weighs, where one was written.
    pub bytes: Option<usize>,
    /// Seconds of all threads for a day, on the mean of those lived since this was last counted.
    pub seconds: Option<f64>,
    /// And seconds by the clock.
    pub by_the_clock: Option<f64>,
}

/// Counts from one year's end to the next.
#[derive(Clone, Debug)]
pub struct Counting { since: Day, worked: Option<f64>, clock: f64, homes: Vec<f64>, first: Option<(Vec<f64>, f64, i32)> }

impl Counting {
    /// From the evening on which a world is there to be lived on. Like [`Counting::year`] it is called on the threads that the world works on.
    pub fn begin(world: &World) -> Counting { Counting { since: world.today(), worked: worked(), clock: 0.0, homes: world.used_at_home(), first: None } }

    /// A day has taken so many seconds by the clock. What a slow speed makes it wait before the next one is none of them.
    pub fn day(&mut self, seconds: f64) { self.clock += seconds; }

    /// `aside` are seconds that the same threads worked meanwhile for somebody else than the world.
    pub fn year(&mut self, world: &World, bytes: Option<usize>, aside: f64) -> Counted {
        use board::WorksState::{Running, Slack};
        let now = worked();
        let days = world.today() - self.since;
        let seconds = now.zip(self.worked).filter(|_| days > 0).map(|(b, a)| (b - a - aside).max(0.0) / f64::from(days));
        let by_the_clock = Some(self.clock / f64::from(days.max(1))).filter(|s| *s > 0.0);
        let homes: Vec<f64> = world.used_at_home().iter().zip(&self.homes).map(|(now, then)| (now - then) * rate::YEAR / f64::from(days.max(1))).collect();
        let people = || world.board().groups.rows().iter().filter(|g| g.gone.is_none()).map(|g| f64::from(g.women + g.men + g.children)).sum();
        let homes_first = self.first.take().unwrap_or_else(|| (homes.clone(), people(), world.today().year()));
        let works_run = world.board().works.rows().iter().filter(|w| matches!(w.state, Running | Slack)).map(|w| f64::from(w.how_many)).fold(0.0, |a, b| a + b);
        let counted = Counted { day: world.today(), counts: world.counts(), homes, homes_first: homes_first.clone(), dwelling: world.dwelling(), works_run, bytes, seconds, by_the_clock };
        // Counting itself is no part of the next year.
        *self = Counting { first: Some(homes_first), ..Counting::begin(world) };
        counted
    }
}

/// One year of one life.
#[derive(Clone, Debug, PartialEq)]
pub struct Year { pub year: i32, pub values: Vec<Option<f64>>, pub dearest: String }

impl Year {
    /// The record has to have the last month of the year already.
    pub fn of(record: &Record, facts: &Catalogue, c: &Counted) -> Year {
        // Asked for the last day of a year, a record that still has the months speaks of December.
        let (record, day) = (&record.by_years(), c.day);
        let figure = |key: &str, at: At| Figure::of(key, at).and_then(|f| record.value(f, day)).map(f64::from);
        let all = |key: &str| MeasureId::of(key).map_or(Vec::new(), |m| record.everywhere(m, At::Region, day));
        let sum = |list: &[(At, f32)]| list.iter().fold(0.0, |a, x| a + f64::from(x.1));
        let people = figure("all_people", At::Region);
        let of_people = |x: Option<f64>| x.zip(people).filter(|p| p.1 > 0.0).map(|(x, p)| x / p);
        let (could, does) = (sum(&all("idea_could")), all("idea_does"));
        let off_the_land = of_people(figure("living_people", At::Living(WHOLE, board::LivesOn::Land as u8)));
        let dearest = dearest(record, facts, day);
        // How much more a head uses than in the first year: once by the prices of that year, once by those of now, and the middle of the two (Fisher's index), in pounds of the first
        // year. By the old prices alone, with sugar at 400 pounds and books at 1,800, a head of 1775 used 3.7 times as much as in 1750, and by the new ones once and a fifth.
        // The old prices are those of the first year, and so have to be the amounts. Where the counting began later they are those of another year, and held against them a head of 1801
        // used what the old prices alone say.
        let homes = record.first().zip(people).filter(|(first, people)| *people > 0.0 && c.homes_first.2 == first.year()).map(|(first, people)| {
            let rise = prices(record, day).zip(prices(record, first)).map_or(1.0, |(now, then)| now / then);
            let (then, now) = (by_ware(record, "price", first), by_ware(record, "price", day));
            let (was, were) = (&c.homes_first.0, c.homes_first.1.max(1.0));
            let [mut used_then, mut used_now, mut old_then, mut old_now] = [0.0f64; 4];
            for ((g, n), n_then) in facts.goods.ids().zip(&c.homes).zip(was) {
                let w = facts.find.good_ware[g];
                let (a, b) = (then.get(&w).copied(), now.get(&w).copied());
                let (Some(p_then), Some(p_now)) = (a.or(b.map(|p| p / rise)), b.or(a.map(|p| p * rise))) else { continue };
                let (n, n_then) = (n.max(0.0) / people, n_then.max(0.0) / were);
                (used_then, used_now, old_then, old_now) = (used_then + n * p_then, used_now + n * p_now, old_then + n_then * p_then, old_now + n_then * p_now);
            }
            if old_now > 0.0 { maths::sqrt(old_then * used_then * used_now / old_now) } else { used_then }
        });
        let books = |key: &str, r: &Rows, of: &str| match key.strip_prefix(of) {
            Some("_rows") => Some(r.all),
            Some("s") => Some(r.stand),
            Some("s_gone") => Some(r.gone),
            Some("s_gone_empty") => Some(r.empty),
            _ => None,
        };
        let values = LIST.iter().map(|v| match v.key {
            "towns" => Some(c.counts.towns as f64),
            "ideas_do" => (could > 0.0).then(|| sum(&does) / could),
            "works_run" => Some(c.works_run),
            "off_the_land" => off_the_land,
            "each_feeds" => figure("feeds", At::Region),
            "homes_use" => homes,
            "in_towns" => of_people(figure("people", At::Region)),
            "work_in_towns" => of_people(Some(c.dwelling.work_there)),
            "live_by_work" => of_people(Some(c.dwelling.sleep_there[0])),
            "town_ploughs" => of_people(Some(c.dwelling.sleep_there[1])),
            "largest_town" => Some(c.dwelling.largest),
            "rent_in_streets" => Some(c.dwelling.rents[0]),
            "rent_in_lanes" => Some(c.dwelling.rents[1]),
            "rent_to_build" => Some(c.dwelling.has_to_bring),
            "rooms_in_streets" => Some(c.dwelling.rooms[0]),
            "rooms_in_lanes" => Some(c.dwelling.rooms[1]),
            "rooms_of_masons" => Some(c.dwelling.of_masons),
            "built_in_streets" => Some(c.dwelling.finished[0]),
            "built_in_lanes" => Some(c.dwelling.finished[1]),
            "left_in_streets" => Some(c.dwelling.given_up[0]),
            "left_in_lanes" => Some(c.dwelling.given_up[1]),
            "dead_in_streets" => Some(c.dwelling.died[0]),
            "dead_on_land" => Some(c.dwelling.died[1]),
            "dearest" => dearest.map(|d| d.0),
            "coin_lies" => figure("coin_stuck", At::Region).zip(figure("money_base", At::Region)).filter(|c| c.1 > 0.0).map(|(stuck, all)| stuck / all),
            "thread_seconds" => c.seconds,
            "day_seconds" => c.by_the_clock,
            "year_mb" => c.bytes.map(|b| b as f64 / 1e6),
            "living" => Some(c.counts.living as f64),
            key => books(key, &c.counts.purses, "purse").or(books(key, &c.counts.stores, "store")).or(books(key, &c.counts.promises, "promise")).map_or_else(|| figure(key, At::Region), |n| Some(n as f64)),
        }).collect();
        Year { year: day.year(), values, dearest: dearest.map_or(String::new(), |d| facts.goods[d.1].name.replace(',', " ")) }
    }

    pub fn get(&self, key: &str) -> Option<f64> { LIST.iter().position(|v| v.key == key).and_then(|i| self.values[i]) }

    fn line(&self) -> String {
        let cells: Vec<String> = self.values.iter().map(|v| v.map_or(String::new(), short)).collect();
        format!("{},{},{}\n", self.year, cells.join(","), self.dearest)
    }
}

/// Five figures that count, and no more: somebody may read this.
fn short(v: f64) -> String {
    // How many places it has before the point, or noughts behind it.
    let power: i32 = format!("{v:e}").split('e').nth(1).and_then(|p| p.parse().ok()).unwrap_or(0);
    let places = if v == 0.0 { 0 } else { (4 - power).clamp(0, 9) as usize };
    let text = format!("{v:.places$}");
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}

/// The good whose price of the year lies furthest above what it costs to make, and how many times that is; or above what it went for in the first year, with the rise of all
/// prices taken out, if that is more. For the cost says little by itself: what falls off beside something else, or grows wild, costs next to nothing and goes for many
/// hundred times that in any year. So the first year has none. What runs away within it, the alarm of `iso-run check` sees, which knows the prices of the first morning.
fn dearest(record: &Record, facts: &Catalogue, day: Day) -> Option<(f64, GoodId)> {
    let first = record.first().filter(|f| f.year() < day.year())?;
    let rise = prices(record, day).zip(prices(record, first)).map_or(1.0, |(now, then)| now / then);
    let (costs, was) = (by_ware(record, "cost", day), by_ware(record, "price", first));
    by_ware(record, "price", day).into_iter().filter_map(|(w, p)| {
        let Ware::Good(good) = facts.wares[w] else { return None };
        let costs = costs.get(&w).copied()?.max(was.get(&w).map_or(0.0, |p| p * rise));
        (costs > 0.0).then(|| (p / costs, good))
    }).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
}

/// A figure of the record for each ware in the whole region.
fn by_ware(record: &Record, key: &str, day: Day) -> BTreeMap<WareId, f64> {
    MeasureId::of(key).map_or(Vec::new(), |m| record.everywhere(m, At::Region, day)).into_iter().filter_map(|(at, v)| if let At::Ware(w) = at { Some((w, f64::from(v))) } else { None }).collect()
}

/// How high all prices stand.
fn prices(record: &Record, day: Day) -> Option<f64> { record.value(Figure { measure: MeasureId::of("price_level")?, at: At::Region }, day).map(f64::from).filter(|l| *l > 0.0) }

fn head() -> String { format!("year,{},dearest_good\n", LIST.iter().map(|v| v.key).collect::<Vec<_>>().join(",")) }

/// A whole life as it stands in the file.
pub fn sheet(years: &[Year]) -> String { head() + &years.iter().map(Year::line).collect::<String>() }

/// One year more of a history behind those that are there. What it had lived of that year and later is no more; the years of another history stay, since it can be
/// taken up again where it was left. `own` is the first year of this one that it did not share with another: what stands there before that under its number was lived by
/// one that the player has dropped, whose number was given again.
pub fn put(path: &Path, history: HistoryId, own: i32, year: &Year) -> io::Result<()> {
    let there = std::fs::read_to_string(path).unwrap_or_default();
    let mut text = format!("history,{}", head());
    // Another version may have had other columns, and those of today are not theirs.
    if let Some(rows) = there.strip_prefix(&text) {
        let is_no_more = |l: &str| {
            let mut cells = l.split(',').map(|n| n.parse::<i64>().ok());
            let (of, y) = (cells.next().flatten(), cells.next().flatten());
            of.zip(y).is_none_or(|(of, y)| of == i64::from(history.0) && !(i64::from(own)..i64::from(year.year)).contains(&y))
        };
        for l in rows.lines().filter(|l| !is_no_more(l)) { text.extend([l, "\n"]); }
    }
    std::fs::write(path, text + &format!("{},{}", history.0, year.line()))
}

/// The years that a file tells of: which, how many people there were, and the seconds by the clock that a day took them.
pub fn days(path: &Path) -> Vec<(i32, f64, f64)> {
    let there = std::fs::read_to_string(path).unwrap_or_default();
    let mut lines = there.lines();
    let columns: Vec<&str> = lines.next().unwrap_or_default().split(',').collect();
    let [Some(year), Some(people), Some(day)] = ["year", "all_people", "day_seconds"].map(|k| columns.iter().position(|c| *c == k)) else { return Vec::new() };
    lines.filter_map(|l| {
        let cells: Vec<&str> = l.split(',').collect();
        let number = |i: usize| cells.get(i).and_then(|c| c.parse::<f64>().ok());
        Some((number(year)? as i32, number(people)?, number(day)?))
    }).collect()
}

// ---------------------------------------------------------------- what grew

/// The books of a new country settle in its first years, so growth is counted from the last evening of the tenth.
const SETTLED: usize = 10;
/// Half as much again for each head within ten years is more than anything here should grow.
const FAST: f64 = 1.5;
const DECADE: i32 = 10;

/// How much more there is of something for each head, or for each who lives, than there was.
#[derive(Clone, Copy, Debug)]
pub struct Grew {
    pub what: &'static Vital,
    /// The years held against one another, and what there was for each head or each who lives.
    pub years: [i32; 2],
    pub each: [f64; 2],
    /// By more than half within some ten years.
    pub fast: bool,
}
impl Grew { pub fn times(&self) -> f64 { self.each[1] / self.each[0] } }

/// Of all that should stay as it is for each head, or for each who lives, what grew most. That steam and fields and works grow is what a country is for,
/// so the goals are not among them.
pub fn grew(years: &[Year]) -> Vec<Grew> {
    let Some(last) = years.last() else { return Vec::new() };
    let from = if years.len() > SETTLED { SETTLED - 1 } else { 0 };
    // The clock tells of the computer as much as of the program: whoever begins four builds beside a game would find that its days have grown.
    let mut all: Vec<Grew> = LIST.iter().enumerate().filter(|(_, v)| (v.of == Of::Health && v.key != "day_seconds") || v.key == "price_level").filter_map(|(i, what)| {
        let each = |y: &Year| {
            let by = match what.per { Per::Itself => Some(1.0), Per::Head => y.get("all_people"), Per::Living => y.get("living") };
            y.values[i].zip(by).filter(|x| x.1 > 0.0).map(|(v, by)| v / by)
        };
        let lived: Vec<(i32, f64)> = years[from..].iter().filter_map(|y| each(y).map(|v| (y.year, v))).filter(|x| x.1 > 0.0).collect();
        let (first, end) = (lived.first()?, lived.last()?);
        let fast = lived.iter().any(|a| lived.iter().any(|b| b.0 > a.0 && b.0 - a.0 <= DECADE && b.1 > FAST * a.1));
        (end.0 == last.year && end.0 > first.0).then_some(Grew { what, years: [first.0, end.0], each: [first.1, end.1], fast })
    }).collect();
    all.sort_by(|a, b| b.times().total_cmp(&a.times()));
    all
}

// ---------------------------------------------------------------- the work of threads

/// Seconds that the threads of this pool have been at work since they began, all of them together. None where the system does not say.
pub fn worked() -> Option<f64> { rayon::broadcast(|_| of_this_thread()).into_iter().sum() }

#[cfg(target_os = "windows")]
fn of_this_thread() -> Option<f64> {
    use core::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut c_void;
        fn GetThreadTimes(thread: *mut c_void, begun: *mut u64, ended: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    }
    let mut t = [0u64; 4];
    let [begun, ended, kernel, user] = &mut t;
    // SAFETY: the handle stands for the thread that asks. A time of the system is two halves of four bytes, the lower first, as a u64 is on every computer that Windows runs on.
    let told = unsafe { GetThreadTimes(GetCurrentThread(), begun, ended, kernel, user) };
    // In ten millionths of a second.
    (told != 0).then(|| (t[2] + t[3]) as f64 / 1e7)
}

#[cfg(target_os = "linux")]
fn of_this_thread() -> Option<f64> {
    // Its first figure is the time on a processor, in billionths of a second.
    std::fs::read_to_string("/proc/thread-self/schedstat").ok()?.split(' ').next()?.parse::<u64>().ok().map(|n| n as f64 / 1e9)
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn of_this_thread() -> Option<f64> { None }

#[cfg(test)]
mod tests {
    use super::*;

    /// A history is left for another and taken up again. The other one has written over none of its lines.
    #[test]
    fn each_history_keeps_its_lines() {
        let path = std::env::temp_dir().join(format!("isostate counts of {}.csv", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let write = |history: u32, own: i32, year: i32| {
            // People and seconds, so that they are read back.
            let values = LIST.iter().map(|v| Some(if v.key == "all_people" { f64::from(history * 10_000 + year as u32) } else { 1.0 })).collect();
            put(&path, HistoryId(history), own, &Year { year, values, dearest: "tea".to_string() }).unwrap();
        };
        let there = || days(&path).into_iter().map(|d| (d.0, d.1)).collect::<Vec<(i32, f64)>>();
        for year in 1750..1755 { write(0, i32::MIN, year); }
        for year in 1752..1754 { write(1, 1752, year); }
        write(0, i32::MIN, 1755);
        // And one that is lived again itself loses what it had lived of these years.
        write(1, 1752, 1753);
        let first = there();
        // It is dropped, and the next one that parts has its number.
        write(1, 1754, 1754);
        let then = there();
        let _ = std::fs::remove_file(&path);
        assert_eq!(first, [(1750, 1750.0), (1751, 1751.0), (1752, 1752.0), (1753, 1753.0), (1754, 1754.0), (1752, 11752.0), (1755, 1755.0), (1753, 11753.0)]);
        assert_eq!(then, [(1750, 1750.0), (1751, 1751.0), (1752, 1752.0), (1753, 1753.0), (1754, 1754.0), (1755, 1755.0), (1754, 11754.0)]);
    }
}
