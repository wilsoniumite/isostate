//! Many histories side by side, read in a short table each.
//!
//! ```text
//! isostate-core report [--seeds 1-8 | 1,2,5] [--start half|settled|landfall|both|all] [--end-year Y]
//!                      [--jobs N] [--csv FILE] [--nudge X] [--island NAME=VALUE,...]
//! ```
//!
//! plays each planet on each start asked for, several at once, and prints for
//! each history its figures at every fiftieth year and the last, then the run's
//! own: whether the money check held, the slowest year by the clock, and, once
//! for all, the process's peak memory. Where history gives a range
//! for a figure (`data/history_ranges.toml`, each with its source), the range
//! is printed beside it. It is for reading: it fails only when a run stops,
//! which is also what an unbalanced month of money does (`sim::check_money`).
//!
//! A year is timed by the clock, since the core works part of it on threads
//! of its own (`threads`), whose processor time the history's thread does not
//! count; the processor's seconds of that thread are kept beside. The clock
//! counts whatever else the machine does: to time the years, play one history
//! at a time (`--jobs 1`) on a quiet machine.

use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use serde::Deserialize;

use crate::params::{Params, Rules};
use crate::sim::{self, Sim};

pub const USAGE: &str = "usage: isostate-core report [--seeds 1-8 | 1,2,5] [--start half|settled|landfall|both|all] [--end-year Y]
                            [--jobs N] [--csv FILE] [--nudge X] [--island NAME=VALUE[,NAME=VALUE...]]
                         (plays the planets side by side and prints a short table of each history;
                         --island lays the same settings on every planet, as lat=55,lon=10 puts each
                         region's middle there: docs/rules/land.md, \"The island's settings\")";

/// The island's settings every history of the run is played with (`--island`).
static ISLAND: std::sync::OnceLock<crate::island::Island> = std::sync::OnceLock::new();

/// The figures read every year, in the table's order: name, heading. The real
/// wage is what a wage buys as the game's own chart shows it, the linked wage
/// (`real_wage_linked`, docs/rules/gauges.md), whose basket follows what is
/// bought; the basket fixed in 1750 is the twentieth column (`BASKET`).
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
    ("living", "living/head"),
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

/// Allen's welfare ratio on the bare-bones basket, the table's nineteenth column: a hand's
/// pay for a year over the cost of a family's three baskets and 5% for rent, at the
/// year's prices (basket.rs; docs/rules/engel.md, "Allen's reading"). `living` is the
/// game's own reading, a head's budget over the floors a head.
pub const ALLEN: (&str, &str) = ("allen", "Allen ratio");

/// The wage over the basket the households and owners bought in the warm-up's
/// last month, priced every month after (`real_wage`, observer.rs), the
/// table's twentieth column. It was the table's real wage until 20 December
/// 2026. By 1900 it prices what nobody buys any more (docs/rules/gauges.md):
/// on planet 1's settled start, wool and services, 42% of that basket's cost
/// in 1750 and none of what was bought in 1900, were 69% of it; on planet 2's
/// landing, timber was 84% of it in 1960 (devlog, 20 December 2026).
pub const BASKET: (&str, &str) = ("basket_1750", "1750 basket");

/// The table's columns after `FIGURES`, in order.
pub const MORE: [&(&str, &str); 4] = [&GRAIN, &LAND, &ALLEN, &BASKET];

/// One history's year: the figures of `FIGURES`, then grain a head, the share on the land, Allen's ratio
/// and the wage over the basket of 1750; and the seconds it took to play, the processor's on the
/// history's own thread, where the platform says, and the clock's, which count the core's threads too.
#[derive(Clone, Debug, PartialEq)]
pub struct Year {
    pub year: i64,
    pub v: [f64; 20],
    pub cpu_seconds: Option<f64>,
    pub clock_seconds: Option<f64>,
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
    /// The reckoning (docs/rules/reckoning.md) at every fiftieth year and the
    /// last: a line of what grain, cloth and iron cost to make, and the widest gaps.
    pub reckoned: Vec<(i64, String)>,
    /// In 1760, every fiftieth year and the last: the roads' length, and
    /// the price over what they cost to make of `OVER_COST`'s goods (`roads_and_cost`).
    pub roads: Vec<String>,
    /// The plans' own returns (`plans::Book`), in words.
    pub plans: String,
    /// Medicine's ideas (docs/rules/people.md): the year each was found and what it
    /// waited on, and life at birth every fiftieth year (`medicine_line`).
    pub medicine: String,
    /// How long gaps last (`Spells`): the years of each spell over twice the
    /// reckoned price, the open ones counted to the last year.
    pub spells: Vec<i64>,
    /// Supply watches (`supply::Watch`, docs/designs/supply.md, piece 1): in
    /// 1760, every fiftieth year and the last, every town's ways of getting
    /// each good against what was bought; and the plans read at the price they leave.
    pub supply: Vec<String>,
    pub supply_plans: String,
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
    /// The iron trades (`IRON_WORKS`): the first year a works of each stood at work.
    pub first_works: Vec<(String, i64)>,
}

/// The methods whose first works the ores' line names: the iron trades, from
/// the bloomery to the coke furnace.
pub const IRON_WORKS: [&str; 4] = ["bloomery", "charcoal_furnace", "coke_furnace", "crucible_steel"];

impl Ores {
    /// The year's reading: what the mines raised, and what was made without them.
    fn read(&mut self, sim: &Sim) {
        let (st, c) = (&sim.st, &sim.content);
        if self.grounds.is_empty() {
            self.grounds = st.world.ores.iter().map(|o| o.ground.clone()).collect();
        }
        let made = |g: usize| (0..st.T_max).map(|t| st.town_prod_year[(t, g)]).sum::<f64>();
        for f in (0..st.f_alive.len()).filter(|&f| st.f_alive[f] && st.f_K[f] > 0.0) {
            let name = &c.method_name[st.method(f)];
            if IRON_WORKS.contains(&name.as_str()) && !self.first_works.iter().any(|w| &w.0 == name) {
                self.first_works.push((name.clone(), sim.year - 1));
            }
        }
        // the ores: the goods of the sectors that dig a ground
        let ores: Vec<usize> = (0..c.NS).filter(|&s| c.sector_digs[s] && crate::world::is_ground(&c.sector_field[s])).map(|s| c.sector_good[s]).collect();
        for &g in &ores {
            let q = made(g);
            let name = &c.good_name[g];
            match self.dug.iter_mut().find(|d| &d.0 == name) {
                Some(d) => d.1 += q,
                None if q > 0.0 => self.dug.push((name.clone(), q, sim.year - 1)),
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
        let works: Vec<String> = IRON_WORKS.iter().map(|n| format!("{n} {}", self.first_works.iter().find(|w| w.0 == *n).map_or("-".to_string(), |w| w.1.to_string()))).collect();
        format!(
            "  ores: {} grounds held ({}); dug: {}; made without its ore dug: {}\n  iron works first at work: {}",
            self.grounds.len(),
            self.grounds.join(", "),
            if dug.is_empty() { "none".into() } else { dug.join(", ") },
            if self.faults.is_empty() { "nothing".into() } else { self.faults.join("; ") },
            works.join(", ")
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
    FIGURES.iter().chain(MORE).position(|(n, _)| *n == figure)
}

/// The year just played, read off the state and the monthly series. `hungry` is
/// how many of its months had a group under the famine line, and `baskets` its
/// months' sums of Allen's baskets.
pub fn read_year(sim: &Sim, hungry: usize, baskets: &crate::basket::Sums, cpu_seconds: Option<f64>) -> Year {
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
    // what a wage buys, as the game's chart shows it: the linked wage, or the
    // basket of 1750 in a run that keeps no linked one (`observer::wage_series`)
    let real = mean(crate::observer::wage_series(&sim.params, s));
    Year {
        year: sim.year - 1,
        v: [
            last("pop"),
            mean("urban_share"),
            real,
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
            baskets.bare_ratio(),
            mean("real_wage"),
        ],
        cpu_seconds,
        clock_seconds: None,
    }
}

/// Whether some group somewhere ate under the famine line in the month just played.
fn hungry_month(sim: &Sim) -> bool {
    let st = &sim.st;
    st.engel.meals.month.hungry > 0.0
}

/// `--nudge X`: the issue of money, `money.growth`, times 1 + X, a change
/// that means nothing, to measure how far two games a nudge apart part.
static NUDGE: AtomicU64 = AtomicU64::new(0);

/// The parameters of planet `seed` on a start, to `end_year`, as `run` makes them.
pub fn params(seed: u64, start: &str, end_year: Option<i64>) -> Result<Params, String> {
    let mut P = Rules::Game.params();
    P.money.growth *= 1.0 + f64::from_bits(NUDGE.load(Ordering::Relaxed));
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
    let mut h = History { seed, start: start.to_string(), years: Vec::new(), stopped: None, ores: Ores::default(), crops: Vec::new(), reckoned: Vec::new(), roads: Vec::new(), plans: String::new(), spells: Vec::new(), medicine: String::new(), supply: Vec::new(), supply_plans: String::new() };
    let run = || -> Result<(), String> {
        let P = params(seed, start, end_year)?;
        crate::plans::listen(true);
        let mut book = crate::plans::Book::default();
        let mut spells = Spells::default();
        let mut watch = crate::supply::Watch::default();
        let mut sim = sim::try_start(&P, Rules::Game.content())?;
        while sim.year <= sim.end_year {
            let (cpu0, clock0) = (thread_cpu_seconds(), std::time::Instant::now());
            let mut hungry = 0;
            let mut baskets = crate::basket::Sums::default();
            for month in 0..12 {
                sim::run_month(&mut sim, month).map_err(|e| format!("{}: {e}", sim.year))?;
                hungry += hungry_month(&sim) as usize;
                baskets.add_month(&sim.st, &sim.content, &sim.params);
            }
            sim::end_year(&mut sim);
            let (cpu, clock) = (thread_cpu_seconds().zip(cpu0).map(|(b, a)| b - a), clock0.elapsed().as_secs_f64());
            h.years.push(Year { clock_seconds: Some(clock), ..read_year(&sim, hungry, &baskets, cpu) });
            h.ores.read(&sim);
            if h.crops.is_empty() || sim.year > sim.end_year {
                h.crops.push(Crops::read(&sim));
            }
            let year = sim.year - 1;
            crate::plans::note_machines(&sim.st, &sim.content, &sim.params, year, &sim.st.pexp);
            let notes = crate::plans::take();
            watch.year(&sim.st, &sim.content, &sim.params, year, &notes);
            book.add(notes);
            book.add_realized(year, crate::plans::realized(&sim.st, &sim.content));
            spells.year(&sim, year);
            if year % 50 == 0 || year == 1760 || sim.year > sim.end_year {
                h.roads.push(roads_and_cost(&sim, year));
                h.supply.push(watch.lines(&sim.st, &sim.content));
                h.supply_plans = watch.plan_lines(&sim.st, &sim.content);
            }
            if year % 50 == 0 || sim.year > sim.end_year {
                if let Some(text) = reckoned(&sim) {
                    h.reckoned.push((year, text));
                }
            }
            if year % 50 == 0 || sim.year > sim.end_year {
                h.plans = book.lines(&sim.st, &sim.content) + &spells.lines(&sim);
                h.spells = spells.lengths(sim.year);
                h.medicine = medicine_line(&sim);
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
    let heads: Vec<&str> = FIGURES.iter().chain(MORE).map(|(_, head)| *head).collect();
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
    let slow = h.years.iter().filter_map(|y| y.clock_seconds.map(|s| (s, y.year, y.cpu_seconds))).max_by(|a, b| a.0.total_cmp(&b.0));
    let money = match &h.stopped {
        Some(e) if e.contains("money") => format!("money check FAILED: {e}"),
        Some(e) => format!("STOPPED: {e}"),
        None => "money check held every month".into(),
    };
    let processor = |cpu: Option<f64>| cpu.map_or(String::new(), |c| format!(" ({c:.2} s of processor on the history's own thread)"));
    let _ = writeln!(out, "  {money}; slowest year {}", slow.map_or("-".into(), |(s, y, cpu)| format!("{y}, {s:.2} s by the clock{}", processor(cpu))));
    let _ = writeln!(out, "{}", h.ores.line());
    for c in &h.crops {
        let _ = writeln!(out, "{}", c.line());
    }
    for line in &h.roads {
        let _ = writeln!(out, "{line}");
    }
    for (_, text) in &h.reckoned {
        out.push_str(text);
    }
    out.push_str(&h.plans);
    for text in &h.supply {
        out.push_str(text);
    }
    out.push_str(&h.supply_plans);
    out.push_str(&h.medicine);
    out
}

/// Medicine's ideas in the year just closed: for each, the year it was found
/// (or `-`), each parent's year, and how far the island has come to each good
/// it waits on; then life at birth in every fiftieth year since 1850.
pub fn medicine_line(sim: &Sim) -> String {
    let (st, C) = (&sim.st, &sim.content);
    let year = |t: usize| if crate::tech::parent_known(st, C, t) && st.tech_year[t] < 0 { "known".to_string() } else if st.tech_year[t] >= 0 { st.tech_year[t].to_string() } else { "-".into() };
    let mut out = String::from("  medicine:");
    for t in (0..C.NT).filter(|&t| crate::ages::is_cure(C, t)) {
        let _ = write!(out, " {} {}", C.tech_name[t], year(t));
        let parents: Vec<String> = C.tech_needs.get(t).map_or(&[][..], |v| &v[..]).iter().map(|&p| format!("{} {}", C.tech_name[p], year(p))).collect();
        let goods: Vec<String> = (0..C.G).filter(|&g| st.disc_X0[(t, g)] > 0.0).map(|g| format!("{} {:.2}", C.good_name[g], crate::tech::made_for(st, C, t, g) / st.disc_X0[(t, g)])).collect();
        if !parents.is_empty() || !goods.is_empty() {
            let _ = write!(out, " (after {})", parents.into_iter().chain(goods).collect::<Vec<_>>().join(", "));
        }
        out.push(';');
    }
    let lives: Vec<String> = st.ages.years.iter().filter(|a| a.year >= 1850 && a.year % 50 == 0).map(|a| format!("{} {:.1}", a.year, a.life)).collect();
    let _ = writeln!(out, " life at birth {}", if lives.is_empty() { "-".into() } else { lives.join(", ") });
    // the tree's ideas the Matter world lays on their causes (docs/rules/tree.md): the year each was found
    let found: Vec<String> = TREE_IDEAS.iter().filter_map(|n| C.tech_name.iter().position(|t| t == n)).map(|t| format!("{} {}", C.tech_name[t], year(t))).collect();
    let _ = writeln!(out, "  ideas: {}", found.join(", "));
    out
}

/// The tree's ideas of `data/content.toml` that the game plays (docs/rules/tree.md, "The Matter world"), in
/// the order of history's years, whose years the report prints beside medicine's.
pub const TREE_IDEAS: [&str; 48] = [
    "hoist", "engine_works", "steam_brewery", "pottery_works", "textile_mill", "edge_tool_works", "machine_shop", "steam_sawmill",
    "machine_paper", "railway", "farm_machinery", "gasworks", "contract_builders", "rolling_mill", "alkali_works", "cement_works",
    "hot_blast", "tool_factory", "sheet_glass", "combine", "care_homes", "emporium", "engineering_works", "steel_rolling",
    "bessemer", "continuous_kiln", "ammonia_soda", "tank_furnace", "office_machines", "electrical_works", "coal_power_station",
    "offices", "cutter", "tractor", "electric_drive", "steel_frame", "managed_woodland", "motor_vehicle", "nitrogen_works",
    "moving_line", "breeding", "oil_from_coal", "office_computing", "automatic_machine", "industrial_robot", "lights_out_line",
    "models", "canal",
];

/// The goods whose price over cost the report prints each fiftieth year: meat
/// and milk, and the opening's plant loop (tools, the bricks and wrought iron
/// a smithy waits on, the lumber of a bloomery's plant, and tool steel).
pub const OVER_COST: [&str; 7] = ["meat", "milk", "tools", "bricks", "bar_iron", "lumber", "mat_tool_steel"];

/// The roads' length in the year just closed, and the price of each good of
/// `OVER_COST` over what it costs to make (`reckoning::Year::gap` plus one), the
/// mean of the towns that made it weighted by what each made.
pub fn roads_and_cost(sim: &Sim, year: i64) -> String {
    let (st, C) = (&sim.st, &sim.content);
    let road = st.road.iter().filter(|&&r| r > 1).count() as f64 * 2.0;
    let mut line = format!("  {year}: roads {road:.0} km");
    // the canals open, by their cells' steps and on their courses; the drawn roads over water,
    // by how they cross it; and the bridges built (docs/rules/canals.md, crossings.md)
    let w = st.world.W;
    let step = |a: usize, b: usize| if a % w != b % w && a / w != b / w { 2.0 * std::f64::consts::SQRT_2 } else { 2.0 };
    let canal: f64 = st.cn.links.iter().map(|l| step(l.a, l.b)).sum::<f64>() + 0.0;
    let courses: Vec<&crate::courses::Course> = st.cn.links.iter().filter_map(|l| crate::traffic::link(w, l.a, l.b)).filter_map(|(o, s)| st.cn.courses.get(&((o * 4 + s) as u32))).collect();
    let coursed: f64 = courses.iter().map(|c| 2.0 * crate::canals::course_size(c).0).sum::<f64>() + 0.0;
    let locks: usize = courses.iter().map(|c| crate::canals::lock_count(c)).sum();
    let rise: f64 = courses.iter().map(|c| crate::canals::course_size(c).1).sum::<f64>() + 0.0;
    // (and what the courses come to in cells of level cut, as the bill reads them: length,
    // earth, the houses a cut takes and the locks, `canals::promoted`)
    let houses: f64 = courses.iter().map(|c| crate::canals::course_houses(st, c)).sum::<f64>() + 0.0;
    let lock = crate::canals::lock_price(st, &sim.params) as f64 / crate::canals::LOCK_RISE_M as f64;
    let bill: f64 = courses.iter().map(|c| { let (len, rise) = crate::canals::course_size(c); len + crate::canals::course_earth(st, c) + rise * lock }).sum::<f64>() + crate::canals::TOWN as f64 * houses;
    let _ = write!(line, "; canals {canal:.0} km by cells, {coursed:.0} km on courses, {} links, {locks} locks, {rise:.0} m of locks, {:.1} km through houses, {bill:.0} cells of cut", st.cn.links.len(), 2.0 * houses);
    let (mut bridged, mut forded, mut ferried) = (0, 0, 0);
    for (li, l) in st.xs.table.links.iter().enumerate().filter(|(_, l)| l.n > 0) {
        let drawn = crate::traffic::link(w, l.a as usize, l.b as usize).is_some_and(|(o, s)| st.wc.drawn.get(o * 4 + s).copied().unwrap_or(false));
        if drawn {
            if st.xs.built[li] != crate::crossings::NOT_BUILT {
                bridged += 1;
            } else if l.ferry {
                ferried += 1;
            } else {
                forded += 1;
            }
        }
    }
    let built = st.xs.bridges.iter().filter(|b| !b.inherited);
    let _ = write!(line, "; drawn roads over water {bridged} bridged, {forded} forded, {ferried} ferried; {} bridges built for {:.0}", built.clone().count(), built.map(|b| b.cost).sum::<f64>() + 0.0);
    let (Some(y), Some(rec), Some(made)) = (
        crate::reckoning::last(st),
        st.acct.hist.n.checked_sub(1).and_then(|n| st.acct.year(n)),
        crate::accounts::GOODS_FIELDS.iter().position(|&n| n == "made"),
    ) else {
        return line;
    };
    for name in OVER_COST {
        let Some(&g) = C.good_index.get(name) else { continue };
        let (mut w, mut x) = (0.0, 0.0);
        for t in (0..st.T_max.min(st.town_active.len())).filter(|&t| st.town_active[t]) {
            let q = rec.goods[(t * C.G + g) * crate::accounts::KG + made] as f64;
            if let (Some(gap), true) = (y.gap(C.G, t, g), q > 0.0) {
                w += q;
                x += q * (1.0 + gap);
            }
        }
        if w > 0.0 {
            let _ = write!(line, "; {name} {:.2} times its cost", x / w);
        }
    }
    line
}

/// The goods the report reads the reckoning of.
pub const RECKONED: [&str; 3] = ["grain", "cloth", "iron"];

/// Working days in a month of the wage, to write a price as days of work.
/// Picked by hand: six days a week.
pub const DAYS_A_MONTH: f64 = 25.0;

/// The reckoning of the year just closed, in words: for grain, cloth and
/// iron, the reckoned price where each was made (weighted by what each town
/// made), its four parts, and the days of the town's wage it costs; then the
/// five widest gaps between the market and the reckoning. None while it is off.
pub fn reckoned(sim: &Sim) -> Option<String> {
    let (st, C) = (&sim.st, &sim.content);
    let y = crate::reckoning::last(st)?;
    let b = &st.acct;
    let rec = b.year(b.hist.n.checked_sub(1)?)?;
    let G = C.G;
    let made = crate::accounts::GOODS_FIELDS.iter().position(|&n| n == "made")?;
    let wage = crate::accounts::TOWN_FIELDS.iter().position(|&n| n == "wage")?;
    let towns: Vec<usize> = (0..st.T_max.min(st.town_active.len())).filter(|&t| st.town_active[t]).collect();
    let mut out = format!("  reckoned {}:", y.year);
    for name in RECKONED {
        let Some(&g) = C.good_index.get(name) else { continue };
        let (mut w, mut p, mut x, mut days) = (0.0, 0.0, [0.0; 4], 0.0);
        for &t in &towns {
            let q = rec.goods[(t * G + g) * crate::accounts::KG + made] as f64;
            let (Some(r), true) = (y.at(G, t, g), q > 0.0) else { continue };
            let parts = y.parts_at(G, t, g);
            let wt = rec.towns[t * crate::accounts::KT + wage] as f64;
            w += q;
            p += q * r;
            for j in 0..4 {
                x[j] += q * parts[j];
            }
            if wt > 0.0 {
                days += q * r / (wt / DAYS_A_MONTH);
            }
        }
        if w > 0.0 {
            let pc = |v: f64| format!("{:.0}%", 100.0 * v / p);
            let _ = write!(out, " {name} {:.3} (hours {}, ground {}, waiting {}, carriage {}; {:.2} days' wage);", p / w, pc(x[0]), pc(x[1]), pc(x[2]), pc(x[3]), days / w);
        } else {
            let _ = write!(out, " {name} not made;");
        }
    }
    out.push('\n');
    let rk = &st.reckoning;
    let (pairs, goods) = crate::reckoning::makeable_unpriced(st, C);
    let _ = writeln!(
        out,
        "  gaps close at {:.3} a year (one over the median spell; {} closed, {} open); a plan earns {:.0}% of a gap; makeable with no reckoned price: {pairs} town-goods, {goods} goods",
        rk.speed,
        rk.closed.len(),
        rk.open.iter().filter(|&&f| f >= 0).count(),
        100.0 * crate::plans::gap_share(sim.params.hurdle, sim.params.depreciation, rk.speed)
    );
    let gaps = crate::reckoning::widest_gaps(st, C, 5);
    if !gaps.is_empty() {
        let _ = write!(out, "  widest gaps {}:", y.year);
        for g in gaps {
            let town = st.town_name.get(g.town).map_or("?", |s| s.as_str());
            let from = crate::reckoning::from_words(st, C, y.from[g.town * G + g.good]);
            let _ = write!(out, " {} at {town} {:+.0}% ({:.3} against {:.3}, {from});", C.good_name[g.good], 100.0 * g.gap, g.market, g.reckoned);
        }
        out.push('\n');
    }
    Some(out)
}

/// What all the histories come to: the last year's figures across them, and the slowest year.
pub fn summary(hs: &[History]) -> String {
    let mut out = format!("{} histories, {} stopped\n", hs.len(), hs.iter().filter(|h| h.stopped.is_some()).count());
    for (k, (name, _)) in FIGURES.iter().chain(MORE).enumerate() {
        let v: Vec<f64> = hs.iter().filter_map(|h| h.years.last()).map(|y| y.v[k]).filter(|x| x.is_finite()).collect();
        if v.is_empty() {
            continue;
        }
        let (lo, hi) = (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        let _ = writeln!(out, "  {name:<14} last year: mean {:>10}, least {:>10}, most {:>10}", cell(k, v.iter().sum::<f64>() / v.len() as f64), cell(k, lo), cell(k, hi));
    }
    let mut spells: Vec<i64> = hs.iter().flat_map(|h| h.spells.iter().copied()).collect();
    if !spells.is_empty() {
        spells.sort();
        let q = |f: f64| spells[((spells.len() - 1) as f64 * f).round() as usize];
        let _ = writeln!(out, "  gaps over 2x   all histories: {} spells, years median {}, ninth tenth {}, most {}", spells.len(), q(0.5), q(0.9), q(1.0));
    }
    let slow = hs.iter().flat_map(|h| h.years.iter().filter_map(move |y| y.clock_seconds.map(|s| (s, y.year, h.seed, &h.start)))).max_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((s, y, seed, start)) = slow {
        let _ = writeln!(out, "  slowest year: {y} on planet {seed}, {start}, {s:.2} s by the clock");
    }
    if let Some(m) = peak_memory() {
        let _ = writeln!(out, "  peak memory: {:.0} MB", m as f64 / 1e6);
    }
    out
}

/// Every year of every history, one row each.
pub fn csv(hs: &[History]) -> String {
    let mut out = String::from("seed,start,year");
    for (name, _) in FIGURES.iter().chain(MORE) {
        out.push(',');
        out.push_str(name);
    }
    out.push_str(",cpu_seconds,clock_seconds\n");
    for h in hs {
        for y in &h.years {
            let _ = write!(out, "{},{},{}", h.seed, h.start, y.year);
            for x in y.v {
                let _ = write!(out, ",{x}");
            }
            let secs = |s: Option<f64>| s.map_or(String::new(), |s| format!("{s:.3}"));
            let _ = writeln!(out, ",{},{}", secs(y.cpu_seconds), secs(y.clock_seconds));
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
    let (mut seeds, mut starts, mut end_year, mut csv_file) = (vec![7u64], vec!["half".to_string()], None, None::<String>);
    let mut jobs = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--seeds" => seeds = parse_seeds(&value("--seeds")?)?,
            "--start" => {
                starts = match value("--start")?.as_str() {
                    "both" => vec!["settled".into(), "landfall".into()],
                    "all" => crate::landfall::STARTS.iter().map(|w| w.to_string()).collect(),
                    w => vec![w.to_string()],
                }
            }
            "--nudge" => NUDGE.store(value("--nudge")?.parse::<f64>().map_err(|e| format!("--nudge: {e}"))?.to_bits(), Ordering::Relaxed),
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
        // the real wage (the linked one) and the wage over the basket of 1750 are both
        // read, and both start near one
        assert!((y.v[2] - 1.0).abs() < 0.5 && (y.v[19] - 1.0).abs() < 0.5, "{y:?}");
        let text = table(&h, &ranges());
        assert!(text.contains("planet 7, settled") && text.contains("money check held"), "{text}");
        // every year timed by the clock, and the slowest read by it
        assert!(h.years.iter().all(|y| y.clock_seconds.is_some_and(|s| s > 0.0)), "{:?}", h.years);
        assert!(text.contains("s by the clock"), "{text}");
        assert!(text.contains("real wage") && text.contains("1750 basket"), "{text}");
        assert_eq!(csv(std::slice::from_ref(&h)).lines().count(), 4);
        assert!(summary(&[h]).starts_with("1 histories, 0 stopped"));
    }
}

/// How long gaps last: each town and good whose market price stood at more
/// than twice its reckoned price (docs/rules/reckoning.md) is a spell of years,
/// from the first year over to the first year under, or to the end. The ten
/// widest say how their market stood the year each was widest: the stock in
/// months of sales and shipments, the works that make it and their use, and
/// the anchor of the merchants' price against its ceiling (docs/rules/prices.md).
#[derive(Clone, Debug, Default)]
pub struct Spells {
    /// (town, good) -> (first year, widest gap, the market that year)
    open: std::collections::BTreeMap<(usize, usize), (i64, f64, String)>,
    /// (town, good, first year, first year under, widest gap, the market)
    closed: Vec<(usize, usize, i64, i64, f64, String)>,
}

impl Spells {
    /// Read the year's reckoning.
    pub fn year(&mut self, sim: &Sim, year: i64) {
        let (st, C) = (&sim.st, &sim.content);
        let Some(y) = crate::reckoning::last(st) else { return };
        for t in (0..st.T_max.min(st.town_active.len())).filter(|&t| st.town_active[t]) {
            for g in 0..C.G {
                let gap = y.gap(C.G, t, g).unwrap_or(f64::NAN);
                if gap > 1.0 {
                    let e = self.open.entry((t, g)).or_insert((year, 0.0, String::new()));
                    if gap > e.1 {
                        e.1 = gap;
                        e.2 = market_words(sim, t, g);
                    }
                } else if let Some((from, widest, words)) = self.open.remove(&(t, g)) {
                    self.closed.push((t, g, from, year, widest, words));
                }
            }
        }
        // a town gone closes its spells
        let gone: Vec<(usize, usize)> = self.open.keys().copied().filter(|&(t, _)| !st.town_active.get(t).copied().unwrap_or(false)).collect();
        for k in gone {
            let (from, widest, words) = self.open.remove(&k).unwrap();
            self.closed.push((k.0, k.1, from, year, widest, words));
        }
    }

    /// The years of every spell, the open ones counted to `end`.
    pub fn lengths(&self, end: i64) -> Vec<i64> {
        self.closed.iter().map(|s| s.3 - s.2).chain(self.open.values().map(|o| end - o.0)).collect()
    }

    /// In words: how many, how long, and the ten widest.
    pub fn lines(&self, sim: &Sim) -> String {
        let end = sim.year;
        let mut all: Vec<(usize, usize, i64, i64, f64, &str, bool)> = self.closed.iter().map(|s| (s.0, s.1, s.2, s.3, s.4, s.5.as_str(), false)).collect();
        all.extend(self.open.iter().map(|(&(t, g), (from, widest, words))| (t, g, *from, end, *widest, words.as_str(), true)));
        if all.is_empty() {
            return String::new();
        }
        let mut len: Vec<i64> = all.iter().map(|s| s.3 - s.2).collect();
        len.sort();
        let q = |f: f64| len[((len.len() - 1) as f64 * f).round() as usize];
        let mut out = format!("  gaps over 2x: {} spells, years median {} ninth tenth {} most {}, {} still open\n", all.len(), q(0.5), q(0.9), q(1.0), self.open.len());
        all.sort_by(|a, b| b.4.total_cmp(&a.4));
        for s in all.iter().take(10) {
            let town = sim.st.town_name.get(s.0).map_or("?", |x| x.as_str());
            let _ = writeln!(out, "    {} at {town}: {:.0}x at its widest, {} to {}{} ({} years); {}", sim.content.good_name[s.1], 1.0 + s.4, s.2, s.3, if s.6 { " open" } else { "" }, s.3 - s.2, s.5);
        }
        out
    }
}

/// How town `t`'s market for good `g` stands: the stock in months of sales
/// and shipments, the works that make it and their use, and the anchor
/// against the ceiling.
fn market_words(sim: &Sim, t: usize, g: usize) -> String {
    let (st, C, P) = (&sim.st, &sim.content, &sim.params);
    let months = st.inv[(t, g)] / st.outflow[(t, g)].max(1e-12);
    let ceiling = crate::longrun::ceiling(st, P, C, g);
    let works: Vec<String> = (0..st.F_count)
        .filter(|&f| st.f_alive[f] && st.f_town[f] == t && st.f_steps[f].iter().any(|m| C.method_outputs[m].iter().any(|o| o.0 == g)))
        .map(|f| format!("{:.2}", st.f_u[f]))
        .collect();
    format!(
        "stock {:.3}, {} months of sales; made {:.3} in the year; works at use [{}]; anchor {:.2} of the ceiling, price {:.2} of the anchor",
        st.inv[(t, g)],
        if months < 1e4 { format!("{months:.1}") } else { "no".into() },
        st.town_prod_year[(t, g)],
        works.join(" "),
        st.price_anchor[(t, g)] / ceiling,
        st.price[(t, g)] / st.price_anchor[(t, g)]
    )
}
