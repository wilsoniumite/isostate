//! Many histories side by side, read in a short table each.
//!
//! ```text
//! isostate-core report [--seeds 1-8 | 1,2,5] [--start settled|landfall|both] [--end-year Y]
//!                      [--jobs N] [--csv FILE]
//! ```
//!
//! plays each planet on each start asked for, several at once, and prints for
//! each history its figures at every fiftieth year and the last, then the run's
//! own: whether the money check held, the slowest year in processor seconds,
//! and, once for all, the process's peak memory. Where history gives a range
//! for a figure (`data/history_ranges.toml`, each with its source), the range
//! is printed beside it. It is for reading: it fails only when a run stops,
//! which is also what an unbalanced month of money does (`sim::check_money`).

use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde::Deserialize;

use crate::params::{Params, Rules};
use crate::sim::{self, Sim};

pub const USAGE: &str = "usage: isostate-core report [--seeds 1-8 | 1,2,5] [--start settled|landfall|both] [--end-year Y]
                            [--jobs N] [--csv FILE] [--island NAME=VALUE[,NAME=VALUE...]]
                         (plays the planets side by side and prints a short table of each history;
                         --island lays the same settings on every planet, as lat=55,lon=10 puts each
                         region's middle there: docs/rules/land.md, \"The island's settings\")";

/// The island's settings every history of the run is played with (`--island`).
static ISLAND: std::sync::OnceLock<crate::island::Island> = std::sync::OnceLock::new();

/// The figures read every year, in the table's order: name, heading.
pub const FIGURES: [(&str, &str); 16] = [
    ("people", "people"),
    ("town_share", "in towns"),
    ("real_wage", "real wage"),
    ("output_head", "output/head"),
    ("towns", "towns"),
    ("goods_made", "goods made"),
    ("works", "works"),
    ("hungry_months", "hungry mo"),
    ("merchant_debt", "merch debt"),
    ("rail_km", "rail km"),
    ("coal_head", "coal/head"),
    // how well people live, and what follows from it: schooling goes by the living, and
    // births by schooling (docs/rules/births.md)
    ("living", "living"),
    ("wage_grain", "wage/grain"),
    ("food_share", "food/budget"),
    ("school", "school yrs"),
    ("children", "children/w"),
];

/// Grain a head comes last: the table's seventeenth column.
pub const GRAIN: (&str, &str) = ("grain_head", "grain/head");

/// The share of the hands that work the land (farm, pasture, meadow and woods, the sectors that do not dig),
/// the table's eighteenth column: history's ruler for how many one hand on the land feeds.
pub const LAND: (&str, &str) = ("ag_share", "on land");

/// One history's year: the figures of `FIGURES`, then grain a head and the share on the land.
#[derive(Clone, Debug, PartialEq)]
pub struct Year {
    pub year: i64,
    pub v: [f64; 18],
    pub cpu_seconds: Option<f64>,
}

/// One history played: its planet, its start, its years, and why it stopped if it did.
#[derive(Clone, Debug)]
pub struct History {
    pub seed: u64,
    pub start: String,
    pub years: Vec<Year>,
    pub stopped: Option<String>,
    /// The ores (goods.md, piece 4): what the region's mines dug, and every
    /// good made where an ore it needs was never dug (`Ores`).
    pub ores: Ores,
    /// The crops and the fish (goods.md, piece 5) in the first year and the
    /// last (`Crops`).
    pub crops: Vec<Crops>,
}

/// What the land grew in a year (goods.md, piece 5): the squares each tilled
/// sector and the boats worked, what each made, the cereals the grain's land
/// grew, and the grain an acre in bushels, history's ruler.
#[derive(Clone, Debug, Default)]
pub struct Crops {
    pub year: i64,
    /// Each tilled sector and the fishery: its name, the squares of 2 km it
    /// works (shares of squares summed; the fishery's landings), and the loads
    /// its good made in the year.
    pub sectors: Vec<(String, f64, f64)>,
    /// The grain's land by the cereal that fits each square best, its share.
    pub cereals: Vec<(String, f64)>,
    /// The grain an acre of the grain's land, bushels of 27.2 kg (60 lb of wheat).
    pub bushels_acre: f64,
}

/// Acres in a square of 2 km.
const SQUARE_ACRES: f64 = 400.0 / 0.404_686;

/// A bushel of wheat, kg (60 lb).
const BUSHEL_KG: f64 = 27.216;

impl Crops {
    /// The year just played.
    pub fn read(sim: &Sim) -> Crops {
        let (st, c) = (&sim.st, &sim.content);
        let made = |g: usize| (0..st.T_max).map(|t| st.town_prod_year[(t, g)]).sum::<f64>();
        let mut out = Crops { year: sim.year - 1, ..Crops::default() };
        let worked = |s: usize| (0..st.N).map(|cell| if st.lam.rows > s { st.lam[(s, cell)] } else { 0.0 }).sum::<f64>();
        let crops = isostate_matter::crop_climate::crops();
        let mut cereal = vec![0.0; crops.len()];
        for s in (0..c.NS).filter(|&s| c.tilled(s) || c.sector_field[s] == crate::world::FISH) {
            let g = c.sector_good[s];
            let squares = if c.sector_field[s] == crate::world::FISH {
                crate::mines::row(st, s).map_or(0.0, |r| (0..st.N).filter(|&cell| st.mine_opened[r * st.N + cell] != 0).count() as f64)
            } else {
                worked(s)
            };
            out.sectors.push((c.sector_name[s].clone(), squares, made(g)));
            if c.sector_field[s] == "fertility" {
                for cell in 0..st.N {
                    let lam = if st.lam.rows > s { st.lam[(s, cell)] } else { 0.0 };
                    let fits: Vec<f64> = st.world.crops.iter().map(|f| f.field[cell]).collect();
                    if lam > 0.0 && fits.len() == crops.len() {
                        if let (_, Some(k)) = crate::globeland::grain_climate(&fits) {
                            cereal[k] += lam;
                        }
                    }
                }
                let acres = squares * SQUARE_ACRES;
                let kg = made(g) * c.unit_t[g].unwrap_or(0.0181) * 1000.0;
                out.bushels_acre = if acres > 0.0 { kg / BUSHEL_KG / acres } else { f64::NAN };
            }
        }
        let all: f64 = cereal.iter().sum();
        out.cereals = (0..crops.len()).filter(|&k| cereal[k] > 0.0).map(|k| (crops[k].name.clone(), cereal[k] / all)).collect();
        out.cereals.sort_by(|a, b| b.1.total_cmp(&a.1));
        out
    }

    /// The year's line.
    pub fn line(&self) -> String {
        let sectors: Vec<String> = self.sectors.iter().map(|(n, sq, q)| format!("{n} {sq:.0} sq {q:.0} loads")).collect();
        let cereals: Vec<String> = self.cereals.iter().map(|(n, s)| format!("{n} {:.0}%", 100.0 * s)).collect();
        format!("  crops {}: {}; the grain's land {}; grain {:.1} bushels an acre", self.year, sectors.join(", "), if cereals.is_empty() { "none".into() } else { cereals.join(", ") }, self.bushels_acre)
    }
}

/// What the mines dug in a history, and what was made without them.
#[derive(Clone, Debug, Default)]
pub struct Ores {
    /// The grounds the region holds.
    pub grounds: Vec<String>,
    /// Each ore dug by a mine (a sector that digs a ground), with the tonnes-loads raised to the end and
    /// the first year it was raised.
    pub dug: Vec<(String, f64, i64)>,
    /// A town made a good whose every maker buys an ore that no mine of the region had raised by then,
    /// or steel before any iron ore was raised: each once, with its first year.
    pub faults: Vec<String>,
}

impl Ores {
    /// The year's reading: what the mines raised, and what was made without them.
    fn read(&mut self, sim: &Sim) {
        let (st, c) = (&sim.st, &sim.content);
        if self.grounds.is_empty() {
            self.grounds = st.world.ores.iter().map(|o| o.ground.clone()).collect();
        }
        let made = |g: usize| (0..st.T_max).map(|t| st.town_prod_year[(t, g)]).sum::<f64>();
        // the ores: the goods of the sectors that dig a ground
        let ores: Vec<usize> = (0..c.NS).filter(|&s| c.sector_digs[s] && crate::world::is_ground(&c.sector_field[s])).map(|s| c.sector_good[s]).collect();
        for &g in &ores {
            let q = made(g);
            let name = &c.good_name[g];
            match self.dug.iter_mut().find(|d| &d.0 == name) {
                Some(d) => d.1 += q,
                None if q > 0.0 => self.dug.push((name.clone(), q, sim.year)),
                None => {}
            }
        }
        let dug = |g: usize| self.dug.iter().any(|d| d.0 == c.good_name[g] && d.1 > 0.0);
        let mut faults = Vec::new();
        for g in 0..c.G {
            // (every method that makes it, the named output or another of its run's)
            let makers: Vec<usize> = (0..c.M).filter(|&m| c.method_outputs[m].iter().any(|o| o.0 == g && o.1 > 0.0)).collect();
            if makers.is_empty() || ores.contains(&g) {
                continue;
            }
            // (a crumb made is nothing made, as the price rule reads it: a works asking a crumb of an ore
            // is filled whole, prices.rs, "A crumb is no shortage")
            for t in (0..st.T_max).filter(|&t| st.town_prod_year[(t, g)] > crate::prices::UNIT_CRUMB) {
                let lacks: Vec<usize> = ores.iter().copied().filter(|&o| makers.iter().all(|&m| c.m_in[(m, o)] > 0.0) && !dug(o)).collect();
                if let Some(&o) = lacks.first() {
                    faults.push(format!("{} made in town {t} with no {} dug: {:.3} loads", c.good_name[g], c.good_name[o], st.town_prod_year[(t, g)]));
                }
            }
        }
        if let (Some(steel), Some(iron_ore)) = (c.good_name.iter().position(|n| n == "steel"), c.good_name.iter().position(|n| n == "iron_ore")) {
            if made(steel) > crate::prices::UNIT_CRUMB && !dug(iron_ore) {
                faults.push("steel made with no iron ore dug".into());
            }
        }
        for f in faults {
            let key = f.split(':').next().unwrap_or(&f).to_string();
            if !self.faults.iter().any(|x| x.starts_with(&key)) {
                self.faults.push(format!("{f} ({})", sim.year));
            }
        }
    }

    /// The history's line of it.
    pub fn line(&self) -> String {
        let dug: Vec<String> = self.dug.iter().map(|(n, q, y)| format!("{n} {q:.0} from {y}")).collect();
        format!(
            "  ores: {} grounds held ({}); dug: {}; made without its ore dug: {}",
            self.grounds.len(),
            self.grounds.join(", "),
            if dug.is_empty() { "none".into() } else { dug.join(", ") },
            if self.faults.is_empty() { "nothing".into() } else { self.faults.join("; ") }
        )
    }
}

/// A range history gives for a figure in a year, as `data/history_ranges.toml` writes it.
#[derive(Clone, Debug, Deserialize)]
pub struct Range {
    pub figure: String,
    pub year: i64,
    /// The figure as a multiple of its value in the first year, where the range is one.
    #[serde(default)]
    pub times_first: bool,
    pub low: f64,
    pub high: f64,
    pub source: String,
}

#[derive(Deserialize)]
struct RangeFile {
    range: Vec<Range>,
}

pub fn ranges() -> Vec<Range> {
    let text = include_str!("../../../data/history_ranges.toml");
    toml::from_str::<RangeFile>(text).expect("data/history_ranges.toml reads").range
}

fn index(figure: &str) -> Option<usize> {
    FIGURES.iter().chain([&GRAIN, &LAND]).position(|(n, _)| *n == figure)
}

/// The year just played, read off the state and the monthly series. `hungry` is
/// how many of its months had a group under the famine line.
pub fn read_year(sim: &Sim, hungry: usize, cpu_seconds: Option<f64>) -> Year {
    let (st, C) = (&sim.st, &sim.content);
    let s = &st.series;
    let t1 = sim.t;
    let months = |name: &str| -> &[f64] { s.index.get(name).map_or(&[][..], |&k| &s.data[k][t1.saturating_sub(12)..t1]) };
    let mean = |name: &str| { let m = months(name); if m.is_empty() { f64::NAN } else { m.iter().sum::<f64>() / m.len() as f64 } };
    let last = |name: &str| months(name).last().copied().unwrap_or(f64::NAN);
    let pop = mean("pop");
    let mut made = vec![false; C.G];
    for f in (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_K[f] > 0.0) {
        for &(g, _) in &C.method_outputs[st.method(f)] {
            made[g] = true;
        }
    }
    // what the merchants owe: their purses below nothing, and the debts booked
    // against their lenders (money::pay, docs/rules/money.md)
    let debt: f64 = st.merch_cash.iter().map(|&c| (-c).max(0.0)).sum::<f64>() + crate::money::merchants_owe(st).iter().sum::<f64>();
    let a_head = |name: &str| months(name).iter().sum::<f64>() / pop;
    Year {
        year: sim.year - 1,
        v: [
            last("pop"),
            mean("urban_share"),
            mean("real_wage"),
            mean("gdp_pc"),
            last("towns"),
            made.iter().filter(|&&m| m).count() as f64,
            // works (L): a counted works counts its shops
            (0..st.F_count).filter(|&f| st.f_alive[f]).map(|f| st.shops(f)).sum::<f64>(),
            hungry as f64,
            debt / st.money_now.max(f64::MIN_POSITIVE),
            last("rail_km"),
            a_head("out_coal"),
            // the budget a head over the cost of a bare living; how many months of one head's
            // grain a month's wage buys
            mean("real_income"),
            mean("wage") / (mean("price_grain") * C.subsistence[0]),
            mean("budget_food"),
            last("ages_school"),
            last("ages_children"),
            a_head("out_grain"),
            mean("ag_share"),
        ],
        cpu_seconds,
    }
}

/// Whether some group somewhere ate under the famine line in the month just played.
fn hungry_month(sim: &Sim) -> bool {
    let st = &sim.st;
    st.engel.meals.month.hungry > 0.0
}

/// The parameters of planet `seed` on a start, to `end_year`, as `run` makes them.
pub fn params(seed: u64, start: &str, end_year: Option<i64>) -> Result<Params, String> {
    let mut P = Rules::Game.params();
    crate::landfall::set_start(&mut P, start)?;
    P.seed = seed;
    if end_year.is_some() {
        P.end_year = end_year;
    }
    if let Some(island) = ISLAND.get() {
        let _ = island.set(&mut P)?;
    }
    Ok(P)
}

/// One history, year by year.
pub fn play(seed: u64, start: &str, end_year: Option<i64>) -> History {
    let mut h = History { seed, start: start.to_string(), years: Vec::new(), stopped: None, ores: Ores::default(), crops: Vec::new() };
    let run = || -> Result<(), String> {
        let P = params(seed, start, end_year)?;
        let mut sim = sim::try_start(&P, Rules::Game.content())?;
        while sim.year <= sim.end_year {
            let cpu0 = thread_cpu_seconds();
            let mut hungry = 0;
            for month in 0..12 {
                sim::run_month(&mut sim, month).map_err(|e| format!("{}: {e}", sim.year))?;
                hungry += hungry_month(&sim) as usize;
            }
            sim::end_year(&mut sim);
            let cpu = thread_cpu_seconds().zip(cpu0).map(|(b, a)| b - a);
            h.years.push(read_year(&sim, hungry, cpu));
            h.ores.read(&sim);
            if h.crops.is_empty() || sim.year > sim.end_year {
                h.crops.push(Crops::read(&sim));
            }
        }
        Ok(())
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => h.stopped = Some(e),
        Err(p) => h.stopped = Some(p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "a panic".into())),
    }
    h
}

/// The years a table shows: the first, every fiftieth, and the last.
pub fn marks(years: &[Year]) -> Vec<usize> {
    let n = years.len();
    (0..n).filter(|&i| i == 0 || i + 1 == n || years[i].year % 50 == 0).collect()
}

fn cell(k: usize, v: f64) -> String {
    if !v.is_finite() {
        return "-".into();
    }
    match k {
        1 | 8 | 13 | 17 => format!("{:.1}%", 100.0 * v),
        0 | 4..=7 | 9 => format!("{v:.0}"),
        _ => format!("{v:.2}"),
    }
}

/// The table of one history, with history's ranges where it has them.
pub fn table(h: &History, ranges: &[Range]) -> String {
    let mut out = format!("planet {}, {}\n", h.seed, h.start);
    let heads: Vec<&str> = FIGURES.iter().chain([&GRAIN, &LAND]).map(|(_, head)| *head).collect();
    let _ = writeln!(out, "{:>5} {}", "year", heads.iter().map(|x| format!("{x:>12}")).collect::<String>());
    let marked = marks(&h.years);
    let mut from = 0;
    for &i in &marked {
        let mut v = h.years[i].v;
        // hungry months are counted over the years since the row above
        v[7] = h.years[from..=i].iter().map(|y| y.v[7]).sum();
        from = i + 1;
        let _ = writeln!(out, "{:>5} {}", h.years[i].year, v.iter().enumerate().map(|(k, &x)| format!("{:>12}", cell(k, x))).collect::<String>());
    }
    for r in ranges {
        let (Some(k), Some(y)) = (index(&r.figure), h.years.iter().find(|y| y.year == r.year)) else { continue };
        let first = h.years[0].v[k];
        let v = if r.times_first { y.v[k] / first } else { y.v[k] };
        let what = if r.times_first { format!("{} {} / {}", r.figure, r.year, h.years[0].year) } else { format!("{} {}", r.figure, r.year) };
        let side = if v < r.low { "below" } else if v > r.high { "above" } else { "inside" };
        let _ = writeln!(out, "  history: {what} = {v:.2}, range {} to {}, {side} ({})", r.low, r.high, r.source);
    }
    let slow = h.years.iter().filter_map(|y| y.cpu_seconds.map(|s| (s, y.year))).max_by(|a, b| a.0.total_cmp(&b.0));
    let money = match &h.stopped {
        Some(e) if e.contains("money") => format!("money check FAILED: {e}"),
        Some(e) => format!("STOPPED: {e}"),
        None => "money check held every month".into(),
    };
    let _ = writeln!(out, "  {money}; slowest year {}", slow.map_or("-".into(), |(s, y)| format!("{y}, {s:.2} s of processor")));
    let _ = writeln!(out, "{}", h.ores.line());
    for c in &h.crops {
        let _ = writeln!(out, "{}", c.line());
    }
    out
}

/// What all the histories come to: the last year's figures across them, and the slowest year.
pub fn summary(hs: &[History]) -> String {
    let mut out = format!("{} histories, {} stopped\n", hs.len(), hs.iter().filter(|h| h.stopped.is_some()).count());
    for (k, (name, _)) in FIGURES.iter().chain([&GRAIN, &LAND]).enumerate() {
        let v: Vec<f64> = hs.iter().filter_map(|h| h.years.last()).map(|y| y.v[k]).filter(|x| x.is_finite()).collect();
        if v.is_empty() {
            continue;
        }
        let (lo, hi) = (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        let _ = writeln!(out, "  {name:<14} last year: mean {:>10}, least {:>10}, most {:>10}", cell(k, v.iter().sum::<f64>() / v.len() as f64), cell(k, lo), cell(k, hi));
    }
    let slow = hs.iter().flat_map(|h| h.years.iter().filter_map(move |y| y.cpu_seconds.map(|s| (s, y.year, h.seed, &h.start)))).max_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((s, y, seed, start)) = slow {
        let _ = writeln!(out, "  slowest year: {y} on planet {seed}, {start}, {s:.2} s of processor");
    }
    if let Some(m) = peak_memory() {
        let _ = writeln!(out, "  peak memory: {:.0} MB", m as f64 / 1e6);
    }
    out
}

/// Every year of every history, one row each.
pub fn csv(hs: &[History]) -> String {
    let mut out = String::from("seed,start,year");
    for (name, _) in FIGURES.iter().chain([&GRAIN, &LAND]) {
        out.push(',');
        out.push_str(name);
    }
    out.push_str(",cpu_seconds\n");
    for h in hs {
        for y in &h.years {
            let _ = write!(out, "{},{},{}", h.seed, h.start, y.year);
            for x in y.v {
                let _ = write!(out, ",{x}");
            }
            let _ = writeln!(out, ",{}", y.cpu_seconds.map_or(String::new(), |s| format!("{s:.3}")));
        }
    }
    out
}

/// `1-8`, `1,2,5` or `3`.
pub fn parse_seeds(s: &str) -> Result<Vec<u64>, String> {
    let mut out = Vec::new();
    for part in s.split(',').map(str::trim) {
        let num = |x: &str| x.parse::<u64>().map_err(|e| format!("--seeds {s:?}: {e}"));
        match part.split_once('-') {
            Some((a, b)) => out.extend(num(a)?..=num(b)?),
            None => out.push(num(part)?),
        }
    }
    if out.is_empty() {
        return Err(format!("--seeds {s:?}: no planet"));
    }
    Ok(out)
}

pub fn main_with_args(args: &[String]) -> Result<(), String> {
    let (mut seeds, mut starts, mut end_year, mut csv_file) = (vec![7u64], vec!["settled".to_string()], None, None::<String>);
    let mut jobs = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--seeds" => seeds = parse_seeds(&value("--seeds")?)?,
            "--start" => {
                starts = match value("--start")?.as_str() {
                    "both" => vec!["settled".into(), "landfall".into()],
                    w => vec![w.to_string()],
                }
            }
            "--end-year" => end_year = Some(value("--end-year")?.parse().map_err(|e| format!("--end-year: {e}"))?),
            "--jobs" => jobs = value("--jobs")?.parse().map_err(|e| format!("--jobs: {e}"))?,
            "--csv" => csv_file = Some(value("--csv")?),
            "--island" => {
                let island = crate::island::Island::parse(&value("--island")?)?;
                ISLAND.set(island).map_err(|_| "--island is given once".to_string())?;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown option {other:?}\n{USAGE}")),
        }
    }
    let work: Vec<(u64, String)> = seeds.iter().flat_map(|&s| starts.iter().map(move |w| (s, w.clone()))).collect();
    for (s, w) in &work {
        params(*s, w, end_year)?;
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Option<History>>> = Mutex::new(vec![None; work.len()]);
    std::thread::scope(|scope| {
        for _ in 0..jobs.clamp(1, work.len()) {
            scope.spawn(|| {
                while let Some((seed, start)) = work.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let h = play(*seed, start, end_year);
                    let i = work.iter().position(|(s, w)| s == seed && w == start).unwrap();
                    eprintln!("planet {seed}, {start}: {}", h.stopped.as_deref().unwrap_or("done"));
                    done.lock().unwrap()[i] = Some(h);
                }
            });
        }
    });
    let hs: Vec<History> = done.into_inner().unwrap().into_iter().flatten().collect();
    let rs = ranges();
    for h in &hs {
        println!("{}", table(h, &rs));
    }
    print!("{}", summary(&hs));
    if let Some(f) = csv_file {
        std::fs::write(&f, csv(&hs)).map_err(|e| format!("--csv {f}: {e}"))?;
    }
    match hs.iter().find(|h| h.stopped.is_some()) {
        Some(h) => Err(format!("planet {}, {}, stopped: {}", h.seed, h.start, h.stopped.as_deref().unwrap_or(""))),
        None => Ok(()),
    }
}

/// The processor time this thread has had, in seconds, where the platform says (Windows).
#[cfg(windows)]
pub fn thread_cpu_seconds() -> Option<f64> {
    #[repr(C)]
    #[derive(Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut std::ffi::c_void;
        fn GetThreadTimes(thread: *mut std::ffi::c_void, created: *mut FileTime, ended: *mut FileTime, system: *mut FileTime, user: *mut FileTime) -> i32;
    }
    let (mut c, mut e, mut s, mut u) = (FileTime::default(), FileTime::default(), FileTime::default(), FileTime::default());
    // SAFETY: the handle is this thread's own pseudo-handle, and the four times are ours for the call
    let ok = unsafe { GetThreadTimes(GetCurrentThread(), &mut c, &mut e, &mut s, &mut u) };
    let secs = |f: &FileTime| ((u64::from(f.high) << 32) | u64::from(f.low)) as f64 * 1e-7;
    (ok != 0).then(|| secs(&s) + secs(&u))
}

#[cfg(not(windows))]
pub fn thread_cpu_seconds() -> Option<f64> {
    None
}

/// The most memory the process has held at once, in bytes, where the platform says.
#[cfg(windows)]
pub fn peak_memory() -> Option<usize> {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        faults: u32,
        peak_working_set: usize,
        rest: [usize; 7],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn K32GetProcessMemoryInfo(process: *mut std::ffi::c_void, counters: *mut Counters, cb: u32) -> i32;
    }
    let mut c = Counters { cb: std::mem::size_of::<Counters>() as u32, ..Default::default() };
    // SAFETY: the process's own pseudo-handle, and a struct of the size given, ours for the call
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    (ok != 0).then_some(c.peak_working_set)
}

#[cfg(not(windows))]
pub fn peak_memory() -> Option<usize> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    line.split_whitespace().nth(1)?.parse::<usize>().ok().map(|kb| kb * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_read_as_lists_and_spans() {
        assert_eq!(parse_seeds("1-3,7").unwrap(), vec![1, 2, 3, 7]);
        assert!(parse_seeds("x").is_err());
    }

    #[test]
    fn every_range_names_a_figure_and_has_a_source() {
        let rs = ranges();
        assert!(!rs.is_empty());
        for r in rs {
            assert!(index(&r.figure).is_some(), "{}", r.figure);
            assert!(r.low <= r.high && !r.source.trim().is_empty(), "{}", r.figure);
        }
    }

    #[test]
    fn a_short_history_is_tabled_and_written() {
        let h = play(7, "settled", Some(1752));
        assert!(h.stopped.is_none(), "{:?}", h.stopped);
        assert_eq!(h.years.iter().map(|y| y.year).collect::<Vec<_>>(), vec![1750, 1751, 1752]);
        let y = &h.years[2];
        assert!(y.v[0] > 0.0 && y.v[4] >= 1.0 && y.v[6] >= 1.0, "{y:?}");
        let text = table(&h, &ranges());
        assert!(text.contains("planet 7, settled") && text.contains("money check held"), "{text}");
        assert_eq!(csv(std::slice::from_ref(&h)).lines().count(), 4);
        assert!(summary(&[h]).starts_with("1 histories, 0 stopped"));
    }
}
