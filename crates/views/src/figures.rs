//! The country in figures: every line that somebody would look up who studies a country, on shelves; how a line can be
//! turned (its change, against a year one picks, against another line); when times were hard; and all of it as a sheet
//! to take away.
//!
//! A line more to look up is a word more in [`SHELVES`]. Its name, its sentence and its unit come from the record.

use base::*;
use facts::Ware;
use record::{At, Figure, Measure, MeasureId, Over, Record, Sight};

pub type Points = Vec<(Day, Option<f32>)>;

/// Lines of one kind, each with the word for whose books they stand in: "figures.from.banks".
pub struct Shelf { pub key: &'static str, pub lines: &'static [(&'static str, &'static str)] }

const fn shelf(key: &'static str, lines: &'static [(&'static str, &'static str)]) -> Shelf { Shelf { key, lines } }

pub const SHELVES: &[Shelf] = &[
    shelf("century", &[
        ("land_farmed", "land"), ("land_farmed_share", "land"), ("ideas_used", "works"), ("ideas_anywhere", "works"), ("investment", "payments"), ("investment_share", "payments"),
        ("land_hours_share", "folk"), ("land_people_share", "folk"), ("feeds", "folk"), ("town_share", "folk"), ("works_hands", "works"), ("works_share", "works"),
    ]),
    shelf("output", &[
        ("output", "stalls"), ("output_steady", "stalls"), ("output_head", "stalls"), ("output_head_steady", "stalls"), ("output_hour", "stalls"),
        ("income", "folk"), ("families_get", "payments"), ("wages_share", "folk"), ("saving", "payments"), ("saving_rate", "payments"), ("saving_share", "payments"),
        ("unequal_income", "folk"), ("unequal_wealth", "folk"),
    ]),
    shelf("prices", &[
        ("price_level", "stalls"), ("deflator", "stalls"), ("dearer", "stalls"), ("real_wage", "folk"), ("rent_paid", "folk"), ("room_rent", "stalls"), ("lane_rent", "stalls"), ("town_rent", "land"), ("carriage", "carriers"),
    ]),
    shelf("work", &[
        ("at_work", "folk"), ("without_work", "folk"), ("without_work_share", "folk"), ("land_people", "folk"), ("hours_worked", "folk"), ("land_hours", "folk"), ("work_hours", "folk"), ("worked_days", "folk"), ("wage", "folk"),
        ("hours_wanted", "stalls"), ("works_hands", "works"), ("power", "works"), ("schooled", "folk"),
    ]),
    shelf("money", &[
        ("money_base", "purses"), ("money_ready", "purses"), ("money_all", "purses"), ("turns_output", "purses"), ("turns_paid", "payments"), ("paid_all", "payments"), ("still_share", "purses"),
        ("coin_stuck", "purses"), ("deposits", "banks"), ("savings_shut", "banks"), ("lent", "banks"), ("loans_deposits", "banks"), ("bank_notes", "banks"), ("bank_own", "banks"), ("bank_lost", "banks"),
        ("savings_rate", "banks"), ("loan_rate", "banks"), ("venture_rate", "banks"), ("lent_anew", "payments"), ("banks_open", "banks"), ("banks_lend", "banks"), ("banks_venture", "banks"), ("debt_all", "purses"), ("debt_share", "purses"), ("on_trust", "purses"), ("on_trust_late", "purses"),
    ]),
    shelf("state", &[
        ("taxes", "state"), ("state_spends", "state"), ("treasury", "state"), ("state_owes", "state"), ("state_debt_share", "state"), ("state_hands", "state"), ("council_coin", "state"),
        ("council_rate", "state"), ("poor_rate", "state"), ("fed_by_parish", "state"), ("order", "state"), ("court", "state"),
    ]),
    shelf("people", &[
        ("all_people", "folk"), ("people", "folk"), ("growth", "folk"), ("births", "folk"), ("deaths", "folk"), ("born_to", "folk"), ("weddings", "folk"), ("lives_to", "folk"),
        ("children", "folk"), ("old", "folk"), ("settlers", "folk"), ("emigrants", "folk"), ("hungry", "folk"), ("died_hungry", "folk"), ("larder", "folk"), ("roofless", "folk"), ("own_roof", "folk"),
    ]),
    shelf("building", &[
        ("investment", "payments"), ("investment_share", "payments"), ("homes_begun", "builders"), ("building_bill", "builders"), ("building_hands", "builders"), ("rooms", "land"), ("rooms_empty", "land"),
        ("in_use", "works"), ("plants_shut", "works"), ("works_count", "works"), ("km_roads", "carriers"), ("km_canals", "carriers"), ("km_rails", "carriers"),
        ("carried_road", "carriers"), ("carried_river", "carriers"), ("carried_canal", "carriers"), ("carried_sea", "carriers"), ("carried_rail", "carriers"),
    ]),
];

/// Of a good that somebody looks for by its name.
pub const OF_GOODS: &[&str] = &["price", "made", "used", "bought_many", "stored", "unmet", "dealers_short", "adds", "hours_in"];

/// One line to look up: a measure of the country and its towns, or of one ware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Series { pub measure: MeasureId, pub ware: Option<WareId> }

impl Series {
    pub fn of(key: &str) -> Option<Series> { MeasureId::of(key).map(|measure| Series { measure, ware: None }) }
    /// As a page keeps it: "output", or "price:12" for a ware.
    pub fn read(text: &str, wares: usize) -> Option<Series> {
        let (key, ware) = match text.split_once(':') { Some((key, n)) => (key, Some(n.parse::<u32>().ok().map(WareId).filter(|w| w.index() < wares)?)), None => (text, None) };
        let s = Series { measure: MeasureId::of(key)?, ware };
        (s.is_of_a_ware() == ware.is_some()).then_some(s)
    }
    pub fn write(&self) -> String { match self.ware { Some(w) => format!("{}:{}", self.about().key, w.0), None => self.about().key.to_string() } }
    pub fn about(&self) -> &'static Measure { self.measure.measure() }
    fn is_of_a_ware(&self) -> bool { matches!(self.about().over, Over::Wares | Over::TownWares) }
    /// Whose books it stands in.
    pub fn from(&self) -> &'static str { SHELVES.iter().flat_map(|s| s.lines).find(|l| l.0 == self.about().key).map_or("stalls", |l| l.1) }
    /// The figure for a town where it has one, and else for the country; and whether it is the town's.
    pub fn at(&self, town: Option<TownId>) -> (Figure, bool) {
        let at = match (town, self.ware, self.about().over) {
            (Some(t), Some(w), Over::TownWares) => At::TownWare(t, w),
            (_, Some(w), _) => At::Ware(w),
            (Some(t), None, Over::Towns | Over::Tracts | Over::Works | Over::Groups | Over::Banks) => At::Town(t),
            _ => At::Region,
        };
        (Figure { measure: self.measure, at }, town.is_some() && !matches!(at, At::Region | At::Ware(_)))
    }
}

/// The lines of a good, for whoever looks for it by its name.
pub fn of_good(sight: &Sight, good: GoodId) -> Vec<Series> {
    let ware = sight.facts.ware(Ware::Good(good));
    OF_GOODS.iter().filter_map(|k| MeasureId::of(k)).map(|measure| Series { measure, ware: Some(ware) }).collect()
}

// ---------------------------------------------------------------- turned

/// How a line is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turned { AsItIs, /** Beside a year before: 0.03 is three in a hundred more. */ Change, /** 100 in the mean of a year. */ From(i32) }

/// What a line said a year before one of its points. Nothing for the last one of a line told by its years while that year is not over: it stands for
/// twelve months, and those before them are in no point.
fn a_year_before(points: &Points, i: usize) -> Option<f32> {
    let then = points[i].0 - calendar::DAYS_IN_YEAR;
    let k = points.partition_point(|p| p.0 < then - 16);
    points.get(k).filter(|p| k < i && p.0 <= then + 16)?.1
}

pub fn turned(points: &Points, how: Turned) -> Points {
    match how {
        Turned::AsItIs => points.clone(),
        Turned::Change => points.iter().enumerate().map(|(i, p)| (p.0, p.1.zip(a_year_before(points, i)).filter(|(_, was)| *was > 0.0).map(|(is, was)| is / was - 1.0))).collect(),
        Turned::From(year) => {
            let of: Vec<f32> = points.iter().filter(|p| p.0.year() == year).filter_map(|p| p.1).collect();
            let mean = of.iter().sum::<f32>() / of.len().max(1) as f32;
            points.iter().map(|p| (p.0, p.1.filter(|_| mean > 0.0).map(|v| v / mean * 100.0))).collect()
        }
    }
}

/// The mean of the last twelve months at every month for which `least` of them are there: a line without its seasons. A month that is still going on has
/// the mean of those before it, or in its first week the last harvest would be gone and this one not yet in. A line is told by its months or
/// by its years from end to end (`Record::drawn`), and one told by its years consists of such means already, its last point too.
pub fn over_a_year(points: &Points, least: usize) -> Points {
    if points.get(1).is_some_and(|p| p.0 - points[0].0 > 45) { return points.clone(); }
    (0..points.len()).map(|i| {
        let (day, now) = points[i];
        let to = points[..=i].iter().rposition(|p| p.0.is_month_end()).unwrap_or(i);
        let from = points.partition_point(|p| p.0 <= points[to].0 - calendar::DAYS_IN_YEAR + 3);
        let of: Vec<f64> = points[from..=to].iter().filter_map(|p| p.1).map(f64::from).collect();
        (day, now.filter(|_| of.len() >= least).map(|_| (of.iter().sum::<f64>() / of.len() as f64) as f32))
    }).collect()
}

/// Is it a line that a harvest lifts every autumn, so that one would rather see it over twelve months?
pub fn has_seasons(s: Series) -> bool { matches!(s.about().key, "output" | "output_steady" | "output_head" | "output_head_steady" | "output_hour" | "turns_output") }

/// One line beside another, on the days that both know.
pub fn divided(a: &Points, b: &Points) -> Points {
    a.iter()
        .map(|(day, v)| {
            let by = b.binary_search_by_key(day, |p| p.0).ok().and_then(|i| b[i].1).filter(|b| *b != 0.0);
            (*day, v.zip(by).map(|(a, b)| a / b))
        })
        .collect()
}

/// What a line that is divided by another counts in. Pounds beside people are pounds for each; two of a kind are a ratio.
pub fn unit_of_divided(a: Unit, b: Unit) -> Unit {
    if a == b || (a == Unit::Pounds && b == Unit::PoundsAYear) || (a == Unit::PoundsAYear && b == Unit::Pounds) { return Unit::Ratio; }
    if b == Unit::Count && matches!(a, Unit::Pounds | Unit::PoundsAYear | Unit::Hours) { a } else { Unit::OfGood }
}

/// The last value that is known up to a day, when, and how far that lies above the year before.
pub fn last(points: &Points, upto: Day) -> Option<(Day, f32, Option<f32>)> {
    let i = points.iter().rposition(|p| p.0 <= upto && p.1.is_some())?;
    let now = points[i].1?;
    Some((points[i].0, now, a_year_before(points, i).filter(|was| *was > 0.0).map(|was| now / was - 1.0)))
}

// ---------------------------------------------------------------- hard times

/// Years in which the country made less than in either of the two years before, in steady prices, joined where they follow one another.
///
/// By whole years, because a year has one harvest: two half years held against each other would make every winter a slump. Against two
/// years, because after one rich harvest a usual one is no misfortune. And by output alone: in a poor country somebody goes hungry in the
/// best of years. A year that is not over yet is left open.
pub fn hard_times(record: &Record) -> Vec<(Day, Day)> {
    let Some(figure) = Figure::of("output_steady", At::Region) else { return Vec::new() };
    let over = record.last().map_or(i32::MIN, |d| if d.is_year_end() { d.year() } else { d.year() - 1 });
    let years: Vec<(i32, f32)> = record.yearly(figure).into_iter().filter(|y| y.0 <= over).filter_map(|(y, v)| v.map(|v| (y, v))).collect();
    let mut out: Vec<(Day, Day)> = Vec::new();
    // In the first months of a country it is told what was made before anybody lived there, as whoever laid it out thought it was: with that
    // no year can be compared.
    for (i, (year, made)) in years.iter().enumerate().skip(2) {
        if years[(i - 2).max(1)..i].iter().any(|b| b.1 <= *made) { continue; }
        let (from, to) = (Day::of(*year, Month(0), 1), Day::of(year + 1, Month(0), 1));
        match out.last_mut() { Some(last) if last.1 == from => last.1 = to, _ => out.push((from, to)) }
    }
    out
}

// ---------------------------------------------------------------- to take away

/// A sheet of all lines: a row for each day that any of them knows, dates and numbers as spreadsheets read them.
pub fn sheet(names: &[String], lines: &[Points]) -> String {
    let quoted = |s: &String| if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.clone() };
    let mut out = String::from("date");
    for n in names { out.push(','); out.push_str(&quoted(n)); }
    out.push('\n');
    let mut days: Vec<Day> = lines.iter().flatten().filter(|p| p.1.is_some()).map(|p| p.0).collect();
    days.sort_unstable();
    days.dedup();
    for day in days {
        let d = day.date();
        out.push_str(&format!("{:04}-{:02}-{:02}", d.year, d.month.0 + 1, d.day));
        for l in lines {
            out.push(',');
            if let Some(v) = l.binary_search_by_key(&day, |p| p.0).ok().and_then(|i| l[i].1) { out.push_str(&v.to_string()); }
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn year_end(y: i32) -> Day { Day::of(y + 1, Month(0), 1) - 1 }

    /// A line told by its years ends with the mean of the last twelve months, in whatever month that is.
    #[test]
    fn a_line_of_years_is_over_a_year_already() {
        for months in 1..12 {
            let mut line: Points = (1800..1850).map(|y| (year_end(y), Some(y as f32))).collect();
            line.push((Day::of(1850, Month(months), 1) - 1, Some(5000.0)));
            assert_eq!(over_a_year(&line, 12), line);
            let (_, last, on_a_year) = last(&line, Day::of(1851, Month(0), 1)).unwrap();
            assert_eq!((last, on_a_year), (5000.0, None));
        }
    }

    #[test]
    fn months_become_the_mean_of_twelve() {
        let first = Day::of(1750, Month(0), 1).month_count();
        let month = |n: i32| Day::of_month_count(first + n + 1) - 1;
        // A harvest every August.
        let line: Points = (0..36).map(|n| (month(n), Some(if n % 12 == 7 { 120.0 } else { 0.0 }))).collect();
        let of = |least: usize| over_a_year(&line, least).into_iter().map(|p| p.1).collect::<Vec<_>>();
        assert_eq!(of(12), [vec![None; 11], vec![Some(10.0); 25]].concat());
        // In the middle of a month it is that of the last one that is over, in August as in May.
        for (n, v) in [(30, 0.0), (31, 60.0)] {
            let so_far = [&line[..n], &[(month(n as i32) - 20, Some(v))]].concat();
            assert_eq!(over_a_year(&so_far, 12).last().unwrap().1, Some(10.0));
        }
        // Or in the first year of as many as there are.
        assert_eq!(of(1)[6..8], [Some(0.0), Some(15.0)]);
    }
}
