//! Matter mended (docs/designs/matter-mended.md): every switch of the era on together, read against
//! history's rulers, each line beside the same line with every switch off, and each switch turned off in turn
//! from all on (turn off, don't cut).
//!
//!   cargo run --profile work -p isostate-matter --example mended -- [--land FILE] [--out DIR] [--quick]
//!
//! Without `--land` the region is the generic endowment over 40,000 km2 and the command prints the whole list:
//! the ten works of the railway's price list (`core_card`'s section) and the bridge (`core_bridge`), which do
//! not hang on a region, then the history run's lines. With `--land FILE` (a land-N.bin that
//! `crust_planets --lands DIR` keeps) the region is that played area and only the run's lines are printed.
//! `--quick` runs all off, all on and all on with the reach off, and leaves out the other turn-offs.
//! `--rungs` turns `p.era.rungs` on in every variant that has `tasks` on, and in the bridge's `--set`s with
//! them, and nothing else: each use's quality read from its ladder (docs/designs/pit-machines.md).
//!
//! "All on" is `--set p.era.tasks=1 --set p.era.plant=1 --set p.era.carting=1 --set p.era.back=1 --set
//! p.era.reach=1 --set p.era.drilling=1` (tasks turns hand on) at `p.era.r` 0.06; the tending machines stay
//! off, as the game's own switch does. Every number is matter's measure through `src/rulers.rs` and the other
//! pieces' own functions; the rulers are lines of `data/rulers.toml` marked read, never targets.

#[path = "core_card.rs"]
#[allow(dead_code)]
mod core_card;
#[path = "core_bridge.rs"]
#[allow(dead_code)]
mod core_bridge;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use isostate_matter::draught;
use isostate_matter::era;
use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::picture::Image;
use isostate_matter::principles::{self, Settings};
use isostate_matter::rulers::{self, Measures};
use isostate_matter::sites_land::Land;
use isostate_matter::worlds::{self, Setup};
use isostate_matter::Data;

/// The route's switches, in the order they are turned off.
const SWITCHES: [&str; 6] = ["tasks", "plant", "carting", "back", "reach", "drilling"];

/// A Mcal in MJ, and matter's wheat a kilogram in Mcal (living.rs's `write_food`: "3.4 Mcal a kilogram of
/// wheat"; draught.toml: matter's wheat stands for the horse's oats).
const MCAL_MJ: f64 = 4.184;
const GRAIN_MCAL_KG: f64 = 3.4;

/// The variants: a name and the switches on (with `rungs`, `p.era.rungs` too wherever `tasks` is on).
fn variants(quick: bool, rungs: bool) -> Vec<(String, Settings)> {
    let set = |on: &[&str], r: f64| -> Settings {
        let mut s = Settings::default();
        for k in on {
            s.set(&format!("era.{k}"), 1.0).unwrap();
        }
        if rungs && s.era.tasks {
            s.set("era.rungs", 1.0).unwrap();
        }
        s.set("era.r", r).unwrap();
        s
    };
    let mut v = vec![("all off".to_string(), set(&[], 0.06)), ("all on".to_string(), set(&SWITCHES, 0.06))];
    let off = |k: &str| -> Vec<&str> { SWITCHES.iter().copied().filter(|x| *x != k).collect() };
    if quick {
        v.push(("reach off".into(), set(&off("reach"), 0.06)));
        return v;
    }
    // tasks off: hand stays on (the hand pass's hours), the machines of the tasks rule go
    v.push(("tasks off".into(), set(&[&off("tasks")[..], &["hand"]].concat(), 0.06)));
    v.push(("hand and tasks off".into(), set(&off("tasks"), 0.06)));
    for k in ["plant", "carting", "back", "reach", "drilling"] {
        v.push((format!("{k} off"), set(&off(k), 0.06)));
    }
    v.push(("all on, r 0.12".into(), set(&SWITCHES, 0.12)));
    v
}

/// One run's lines.
#[derive(Clone, Debug, Default)]
struct Run {
    name: String,
    years: Vec<i32>,
    me: Vec<Measures>,
    /// food and fodder at their heat, GJ a head, by decade (fault 4's like-for-like line); and hay, kg a head
    lfl_gj: Vec<f64>,
    hay_kg: Vec<f64>,
    /// draught by maker and work at a shaft by maker, MJ a head, by decade; farmland fed to horses, ha a head
    draught: Vec<BTreeMap<String, f64>>,
    work: Vec<BTreeMap<String, f64>>,
    horse_ha: Vec<f64>,
    rounds: Vec<usize>,
    unmet: Vec<usize>,
    books: f64,
    short: f64,
    shorts: Vec<f64>,
    /// in a decade whose balance falls short by more than 1e-3, the good worst short on the menu as built
    short_good: Vec<String>,
    nan_prices: usize,
    atoms: f64,
    secs: f64,
    /// the ten works' medians (own long, own short, cheapest long, cheapest short), how many of ten outside
    /// 0.33 to 3 (own, long day), and the bridge's (good, year, matter, history)
    works: [f64; 4],
    works_out: usize,
    works_range: (f64, f64),
    bridge: Vec<(String, i64, f64, f64)>,
}

impl Run {
    fn at(&self, y: i32) -> Option<usize> {
        self.years.iter().position(|&d| d == y)
    }
    fn get(&self, y: i32, k: &str) -> f64 {
        self.at(y).and_then(|j| self.me[j].get(k)).unwrap_or(f64::NAN)
    }
    fn oil_gas(&self, y: i32) -> f64 {
        self.at(y).map(|j| self.me[j].energy.get("oil").copied().unwrap_or(0.0) + self.me[j].energy.get("gas").copied().unwrap_or(0.0)).unwrap_or(f64::NAN)
    }
    /// The years from a tenth of ships' hulls in iron and steel to six tenths (first decade at or past each).
    fn hull_years(&self) -> (Option<i32>, Option<i32>) {
        let first = |t: f64| self.years.iter().zip(&self.me).find(|(_, m)| m.iron_hull_share >= t).map(|x| *x.0);
        (first(0.1), first(0.6))
    }
    /// Iron and steel a head against each read point within ten years: (point year, decade, matter, history).
    fn iron(&self) -> Vec<(i32, i32, f64, f64)> {
        let mut v = Vec::new();
        for r in rulers::table().ruler.iter().filter(|r| r.is_compared() && r.measure == "iron_steel_kg") {
            for (y, h) in r.points() {
                if let Some(j) = rulers::nearest(&self.years, y) {
                    v.push((y, self.years[j], self.me[j].iron_kg + self.me[j].steel_kg, h));
                }
            }
        }
        v.sort_by_key(|x| x.0);
        v
    }
    /// Coal's hours a tonne, the whole chain's (the price, rents in), against each read point: (point year, decade,
    /// matter, history, key). The chain, since `rulers::measures` reads the row's own hours on the menu as built.
    fn coal(&self) -> Vec<(i32, i32, f64, f64, String)> {
        let mut v = Vec::new();
        for r in rulers::table().ruler.iter().filter(|r| r.is_compared() && r.kind == "coal") {
            for (y, h) in r.points() {
                if let Some(j) = rulers::nearest(&self.years, y) {
                    v.push((y, self.years[j], self.me[j].coal_hours_chain, h, r.key.clone()));
                }
            }
        }
        v.sort_by_key(|x| x.0);
        v
    }
}

fn setup(s: &Settings, land: Option<&Land>) -> Setup {
    worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), land, s)
}

/// Food and fodder at their heat, MJ, from a decade's activities (fault 4): energy_by_source's total less
/// muscle's work, plus the food made (its unit is the Mcal) and the horses' grain at matter's wheat's heat. Hay
/// has no heat in the crate and is left out; its kilograms are returned.
fn like_for_like(e: &Setup, v: &Solve, en_total: f64, muscle: f64) -> (f64, f64) {
    let m = &e.m;
    let foods: Vec<usize> = ["prod:food:cereal", "prod:food:animal", "prod:food:kept"].iter().filter_map(|k| m.good(k)).collect();
    let mut food_mcal = 0.0;
    let (mut grain, mut hay) = (0.0, 0.0);
    let t = draught::table();
    let (_, _, _, g_d, h_d) = draught::horse(&t.horse_draught);
    let (_, _, _, oats_share) = draught::fed(&t.horse_draught);
    let k = 1.0 / (1.0 - oats_share);
    let (_, _, _, g_g, h_g) = draught::horse(&t.horse_gin);
    for (r, row) in m.rows.iter().enumerate() {
        if v.x[r] <= 0.0 {
            continue;
        }
        for &(g, q) in &row.outs {
            if foods.contains(&g) {
                food_mcal += q * v.x[r];
            }
        }
        if row.name == draught::HORSE_DRAUGHT.0 {
            grain += v.x[r] * g_d * k;
            hay += v.x[r] * h_d * k;
        } else if row.name == isostate_matter::rules::HORSE_GIN.0 {
            grain += v.x[r] * g_g;
            hay += v.x[r] * h_g;
        }
    }
    (en_total - muscle + food_mcal * MCAL_MJ + grain * GRAIN_MCAL_KG * MCAL_MJ, hay)
}

/// The good that falls shortest in a solve, read on the menu as built (with a pass on, the year's inputs differ a
/// little): its name and its shortfall over its throughput.
fn worst_short(e: &Setup, v: &Solve) -> String {
    let m = &e.m;
    let mut made = vec![0.0; m.goods.len()];
    let mut taken = v.demand.clone();
    for (r, row) in m.rows.iter().enumerate() {
        if v.x[r] <= 0.0 {
            continue;
        }
        for &(g, q) in &row.outs {
            made[g] += v.x[r] * q;
        }
        for &(g, q) in &row.ins {
            taken[g] += v.x[r] * q;
        }
    }
    let mut worst = (0.0, usize::MAX);
    for g in 0..m.goods.len() {
        let t = made[g].max(taken[g]);
        if t > 0.0 && taken[g] > made[g] {
            let s = (taken[g] - made[g]) / t;
            if s > worst.0 {
                worst = (s, g);
            }
        }
    }
    if worst.1 == usize::MAX { "none on the built menu".into() } else { format!("{} {:.3}, its demand {}", m.goods[worst.1].name, worst.0, fmt(v.demand[worst.1])) }
}

fn run_one(name: &str, s: &Settings, land: Option<&Land>, works_and_bridge: bool) -> Run {
    let t = Instant::now();
    let e = setup(s, land);
    let opts = Opts { era: s.era.clone(), ..Opts::default() };
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &opts);
    let secs = t.elapsed().as_secs_f64();
    let mut r = Run { name: name.into(), secs, atoms: history::atoms(&e.m, e.d.el.n()), ..Run::default() };
    let farm: Vec<usize> = e.m.sites.iter().enumerate().filter(|(_, x)| x.name == "farmland").map(|x| x.0).collect();
    for v in &solves {
        let n = history::people(v.year);
        let me = rulers::measures(&e, v);
        let en = history::energy_by_source(&e.m, &v.p, &v.x);
        let tot: f64 = en.values().sum();
        let (lfl, hay) = like_for_like(&e, v, tot, en.get("muscle").copied().unwrap_or(0.0));
        let (mut dr, mut wk) = (BTreeMap::new(), BTreeMap::new());
        let mut ha = 0.0;
        for (ri, row) in e.m.rows.iter().enumerate() {
            if v.x[ri] <= 0.0 {
                continue;
            }
            let main = e.m.goods[row.main].name.as_str();
            if main == "draught" {
                *dr.entry(row.name.clone()).or_insert(0.0) += v.x[ri] * row.out_of(row.main) / n;
            } else if main == "work" && (row.class == "work" || row.class == "engine") {
                *wk.entry(row.name.clone()).or_insert(0.0) += v.x[ri] * row.out_of(row.main) / n;
            }
            if row.name == draught::HORSE_DRAUGHT.0 || row.name == isostate_matter::rules::HORSE_GIN.0 {
                ha += row.sites.iter().filter(|s| farm.contains(&s.0)).map(|s| s.1).sum::<f64>() * v.x[ri] / n;
            }
        }
        r.years.push(v.year);
        r.me.push(me);
        r.lfl_gj.push(lfl / n / 1000.0);
        r.hay_kg.push(hay / n);
        r.draught.push(dr);
        r.work.push(wk);
        r.horse_ha.push(ha);
        r.rounds.push(v.rounds);
        r.unmet.push(v.unmet.len());
        r.books = r.books.max(v.books.0).max(v.books.1);
        r.short = r.short.max(v.short);
        r.shorts.push(v.short);
        r.short_good.push(if v.short > 1e-3 { worst_short(&e, v) } else { String::new() });
        r.nan_prices += v.p.p.iter().filter(|x| x.is_nan()).count();
    }
    if works_and_bridge {
        let mut sink = |_: String| {};
        let d = Data::load(isostate_matter::World::default());
        let works = core_card::ten_works(&d, s, &mut sink);
        let med = |f: &dyn Fn(&core_card::Priced) -> f64| -> f64 {
            let mut v: Vec<f64> = works.iter().map(f).collect();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let n = v.len();
            if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
        };
        r.works = [med(&|p| p.ratios(&p.own).0), med(&|p| p.ratios(&p.own).1), med(&|p| p.ratios(&p.cheap).0), med(&|p| p.ratios(&p.cheap).1)];
        let own: Vec<f64> = works.iter().map(|p| p.ratios(&p.own).0).collect();
        r.works_out = own.iter().filter(|x| !(**x >= 0.33 && **x <= 3.0)).count();
        r.works_range = (own.iter().cloned().fold(f64::INFINITY, f64::min), works.iter().map(|p| p.ratios(&p.own).1).fold(0.0, f64::max));
        let mut args: Vec<String> = Vec::new();
        for k in ["hand", "tasks", "plant", "carting", "back", "reach", "drilling"] {
            let on = match k {
                "hand" => s.era.hand,
                "tasks" => s.era.tasks,
                "plant" => s.era.plant,
                "carting" => s.era.carting,
                "back" => s.era.back,
                "reach" => s.era.reach,
                _ => s.era.drilling,
            };
            if on {
                args.push("--set".into());
                args.push(format!("p.era.{k}=1"));
            }
        }
        if s.era.rungs {
            args.push("--set".into());
            args.push("p.era.rungs=1".into());
        }
        args.push("--set".into());
        args.push(format!("p.era.r={}", s.era.r));
        let b = core_bridge::run(&args);
        r.bridge = b.lines.iter().map(|l| (l.good.clone(), l.year, l.matter.unwrap_or(f64::NAN), l.history.unwrap_or(f64::NAN))).collect();
    }
    eprintln!("  {name}: {:.1} s", t.elapsed().as_secs_f64());
    r
}

/// How many of the bridge's goods with a read ruler are nearer history than with every switch off, by the
/// distance in the logarithm, at a year: (nearer, with a ruler, of all goods with a matter figure).
fn nearer(on: &Run, off: &Run, year: i64) -> (usize, usize, usize, Vec<String>) {
    let (mut n, mut ruled, mut all, mut which) = (0, 0, 0, Vec::new());
    for (good, y, m, h) in on.bridge.iter().filter(|b| b.1 == year) {
        if !m.is_finite() {
            continue;
        }
        all += 1;
        if !h.is_finite() {
            continue;
        }
        ruled += 1;
        let m0 = off.bridge.iter().find(|b| &b.0 == good && b.1 == *y).map(|b| b.2).unwrap_or(f64::NAN);
        if (m / h).ln().abs() < (m0 / h).ln().abs() {
            n += 1;
            which.push(good.clone());
        }
    }
    (n, ruled, all, which)
}

fn fmt(x: f64) -> String {
    if !x.is_finite() {
        return "-".into();
    }
    let a = x.abs();
    if a == 0.0 {
        "0".into()
    } else if a >= 1e5 || a < 1e-3 {
        format!("{x:.2e}")
    } else if a >= 100.0 {
        format!("{x:.0}")
    } else if a >= 1.0 {
        format!("{x:.2}")
    } else {
        format!("{x:.3}")
    }
}

/// The list's numbers of a run, by name, for the turn-offs' grid (each a single number).
fn line_values(r: &Run, off: &Run, with_works: bool) -> Vec<(&'static str, f64)> {
    let iron = r.iron();
    let within = iron.iter().filter(|x| (x.2 / x.3).ln().abs() <= 3f64.ln()).count() as f64;
    let hull = r.hull_years();
    let mut v = vec![
        ("iron and steel: points within 3x", within),
        ("oil and gas share 1870", r.oil_gas(1870)),
        ("hulls 0.1 to 0.6, years", match hull { (Some(a), Some(b)) => (b - a) as f64, _ => f64::NAN }),
        ("coal h/t (chain) 1750", r.get(1750, "coal_hours_chain")),
        ("coal h/t (chain) 1900", r.get(1900, "coal_hours_chain")),
        ("coal h/t (chain) 2000", r.get(2000, "coal_hours_chain")),
        ("energy GJ a head 1750", r.get(1750, "energy_gj")),
        ("food-and-fodder GJ 1750", r.at(1750).map(|j| r.lfl_gj[j]).unwrap_or(f64::NAN)),
        ("energy GJ a head 1900", r.get(1900, "energy_gj")),
        ("steel kg a head 1900", r.get(1900, "steel_kg")),
        ("horse share of draught 1900", r.at(1900).map(|j| {
            let t: f64 = r.draught[j].values().sum();
            r.draught[j].get(draught::HORSE_DRAUGHT.0).copied().unwrap_or(0.0) / t.max(1e-300)
        }).unwrap_or(f64::NAN)),
        ("unmet goods, all decades", r.unmet.iter().sum::<usize>() as f64),
        ("rounds, most in a decade", r.rounds.iter().copied().max().unwrap_or(0) as f64),
        ("run, s wall", r.secs),
    ];
    if with_works {
        v.insert(0, ("ten works own, median long day", r.works[0]));
        v.insert(1, ("ten works own, median short day", r.works[1]));
        v.insert(2, ("ten works cheapest, median long", r.works[2]));
        v.insert(3, ("bridge 1750: nearer of ruled", nearer(r, off, 1750).0 as f64));
        v.insert(4, ("bridge 1900: nearer of ruled", nearer(r, off, 1900).0 as f64));
    }
    v
}

fn main() {
    let t_all = Instant::now();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let take = |args: &mut Vec<String>, k: &str| -> Option<String> {
        let i = args.iter().position(|a| a == k)?;
        let v = args.get(i + 1).cloned();
        args.drain(i..(i + 2).min(args.len()));
        v
    };
    let land: Option<Land> = take(&mut args, "--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let out = PathBuf::from(take(&mut args, "--out").unwrap_or_else(|| std::env::temp_dir().join("matter-mended").to_string_lossy().into_owned()));
    let quick = args.iter().any(|a| a == "--quick");
    let rungs = args.iter().any(|a| a == "--rungs");
    std::fs::create_dir_all(&out).ok();
    let region = match &land {
        Some(l) => format!("played area of seed {}", l.seed),
        None => "the generic endowment (40,000 km2)".to_string(),
    };
    let works = land.is_none();
    println!("matter mended: every switch on, beside every switch off and history's read rulers; region {region}");
    println!("all on: p.era.tasks (and hand), plant, carting, back, reach, drilling at r 0.06; tending off\n");

    if rungs {
        println!("--rungs: p.era.rungs on in every variant with tasks on (each use's quality from its ladder)\n");
    }
    let vars = variants(quick, rungs);
    let runs: Vec<Run> = vars.iter().map(|(n, s)| run_one(n, s, land.as_ref(), works)).collect();
    let (off, on) = (&runs[0], &runs[1]);
    let mut csv = String::from("run,line,value\n");

    // ------------------------------------------------------------------ the checks
    println!("== the checks, every decade 1750 to 2050 (each run)");
    for r in &runs {
        println!("  {:<20} atoms {:.1e} mol (the menu built; the passes add no atoms: tests/mended.rs checks the year's menu at steps); books {:.1e}; balance short {:.1e}; NaN prices {}; unmet goods {}; rounds {}; {:.1} s",
            r.name, r.atoms, r.books, r.short, r.nan_prices, r.unmet.iter().sum::<usize>(), r.rounds.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" "), r.secs);
        let bad: Vec<String> = r.years.iter().enumerate().filter(|(j, _)| r.shorts[*j] > 1e-3).map(|(j, y)| format!("{y} {} ({} rounds; {})", fmt(r.shorts[j]), r.rounds[j], r.short_good[j])).collect();
        if !bad.is_empty() {
            println!("  {:<20} the balance falls short by more than 1e-3 in: {}", "", bad.join(", "));
        }
    }
    if works {
        // the steps through era's entry, all on, at r 0.05 and 0.10: rounds to the fixed point, and atoms on each step's menu
        println!("\n== the recursion at each step, all on, through era's entry (rounds to no price moving by 1e-6 of itself; atoms on the step's menu)");
        for r in [0.05, 0.10] {
            let mut s = vars[1].1.clone();
            s.set("era.r", r).unwrap();
            let e = setup(&s, None);
            let mut parts = Vec::new();
            for cap in principles::steps() {
                let cap = era::step_capability(cap, &s.era);
                let at = era::step_prices(&e.m, &e.d, &e.pr, &cap);
                parts.push(format!("{} {} rounds{} atoms {:.0e}", cap.name, at.rounds, if at.settled { "" } else { " NOT settled" }, history::atoms(&at.menu, e.d.el.n())));
            }
            println!("  r {r}: {}", parts.join("; "));
        }
    }

    // ------------------------------------------------------------------ the list
    if works {
        println!("\n== the ten works of the railway's price list (card over list; the ruler: median within 0.5 to 2, none outside 0.33 to 3)");
        for r in [off, on] {
            println!("  {:<10} own material median {:.2} (long day) to {:.2} (short), range {:.2} to {:.2}, {} of 10 outside 0.33 to 3; the cheapest {:.2} to {:.2}",
                r.name, r.works[0], r.works[1], r.works_range.0, r.works_range.1, r.works_out, r.works[2], r.works[3]);
        }
        println!("  (core_card prints each work; Blea Moor's list figure is a floor)");
        println!("\n== the bridge: matter's hours a unit nearer history's than with every switch off (log distance), of the goods with a read ruler");
        for y in [1750i64, 1900] {
            let (n, ruled, all, which) = nearer(on, off, y);
            println!("  {y}: nearer on {n} of {ruled} goods with a read ruler ({}); {} of {all} goods have no read ruler (the route's 10 of 14 cannot be read)", which.join(", "), all - ruled);
            for (g, _, m, h) in on.bridge.iter().filter(|b| b.1 == y && b.3.is_finite()) {
                let m0 = off.bridge.iter().find(|b| &b.0 == g && b.1 == y).map(|b| b.2).unwrap_or(f64::NAN);
                println!("    {g}: all on {} h a unit, all off {}, history {}", fmt(*m), fmt(m0), fmt(*h));
            }
        }
    }
    println!("\n== iron and steel a head (kg), beside the read rulers (iron_steel_kg_us, pig_iron_kg_gb_1852)");
    for r in [off, on] {
        let v = r.iron();
        let within = v.iter().filter(|x| (x.2 / x.3).ln().abs() <= 3f64.ln()).count();
        let worst = v.iter().max_by(|a, b| (a.2 / a.3).ln().abs().partial_cmp(&(b.2 / b.3).ln().abs()).unwrap());
        println!("  {:<10} {}; within three times history's at {within} of {} points{}", r.name,
            v.iter().map(|x| format!("{} (decade {}) {} vs {}", x.0, x.1, fmt(x.2), fmt(x.3))).collect::<Vec<_>>().join(", "), v.len(),
            worst.map(|w| format!("; the worst {} at {} times", w.0, fmt(w.2 / w.3))).unwrap_or_default());
        let by: Vec<String> = r.years.iter().zip(&r.me).filter(|(y, _)| *y % 50 == 0).map(|(y, m)| format!("{y} {}", fmt(m.iron_kg + m.steel_kg))).collect();
        println!("             by fifty years: {}", by.join(", "));
    }
    println!("\n== oil and gas's share of energy in 1870, {region} (the ruler: under a tenth; England and Wales read 0.00037 of all energy, food in; NEVER met while matter's shallowest oil is at 1,000 m, fault 3)");
    for r in &runs {
        if r.name == "all off" || r.name == "all on" || r.name == "reach off" {
            println!("  {:<10} oil {} gas {} together {}", r.name, fmt(r.get(1870, "oil_share")), fmt(r.at(1870).map(|j| r.me[j].energy.get("gas").copied().unwrap_or(0.0)).unwrap_or(f64::NAN)), fmt(r.oil_gas(1870)));
        }
    }
    println!("\n== iron and steel hulls: the years from a tenth of hulls to six tenths (the ruler, 20 years or more, is unchecked: iron_hull_share has no read point, so not counted)");
    for r in [off, on] {
        let (a, b) = r.hull_years();
        println!("  {:<10} a tenth {}, six tenths {}: {} years (ruler unchecked)", r.name, a.map(|x| x.to_string()).unwrap_or("-".into()), b.map(|x| x.to_string()).unwrap_or("-".into()),
            match (a, b) { (Some(a), Some(b)) => (b - a).to_string(), _ => "-".into() });
    }
    println!("\n== coal's hours a tonne (bituminous, as mined, carted to the works where carting is on): the whole chain's, the price, beside the read coal lines");
    println!("   (the chain, since rulers::measures reads the row's own hours on the menu as built, so with hand, tasks or plant on the row's line misses the year's passes)");
    for r in [off, on] {
        println!("  {:<10} {}", r.name, r.coal().iter().map(|x| format!("{} ({}) {} vs {}", x.0, x.4, fmt(x.2), fmt(x.3))).collect::<Vec<_>>().join("; "));
        let by: Vec<String> = r.years.iter().zip(&r.me).filter(|(y, _)| *y % 50 == 0).map(|(y, m)| format!("{y} row {} chain {}", fmt(m.coal_hours_row), fmt(m.coal_hours_chain))).collect();
        println!("             {}", by.join(", "));
    }
    println!("\n== energy a head, GJ (energy_gj_ew, read: 35.3 in 1750, 50.8 in 1800, 91.3 in 1850, 151.7 in 1900; history counts food, fodder and fuel at their heat,");
    println!("   matter muscle's work and the heat each furnace delivers). Like for like (fault 4): matter's less muscle's work, plus food at its Mcal and the horses'");
    println!("   grain at matter's wheat's 3.4 Mcal a kg; hay has no heat in the crate and is left out (its kg a head given)");
    for r in [off, on] {
        for y in [1750, 1800, 1850, 1900] {
            let Some(j) = r.at(y) else { continue };
            let src: Vec<String> = r.me[j].energy.iter().filter(|x| *x.1 >= 0.0005).map(|(k, v)| format!("{k} {:.3}", v)).collect();
            println!("  {:<10} {y}: matter {} GJ, like for like {} GJ (hay {} kg a head left out); by source {}", r.name, fmt(r.me[j].energy_gj), fmt(r.lfl_gj[j]), fmt(r.hay_kg[j]), src.join(", "));
        }
    }
    println!("\n== draught and power by maker, MJ a head a year; farmland fed to horses, ha a head (fault 5: from 1860 the traction engine takes the draught,");
    println!("   where history's farm horses peaked in 1918; matter has no farm size and no lumpy machine)");
    for r in [off, on] {
        for y in [1750, 1800, 1850, 1860, 1870, 1900, 1920, 1950] {
            let Some(j) = r.at(y) else { continue };
            let d: Vec<String> = r.draught[j].iter().map(|(k, v)| format!("{k} {}", fmt(*v))).collect();
            let w: Vec<String> = r.work[j].iter().filter(|x| *x.1 > 1e-3).map(|(k, v)| format!("{k} {}", fmt(*v))).collect();
            println!("  {:<10} {y}: draught: {}; power: {}; horses' farmland {} ha a head", r.name, d.join(", "), w.join(", "), fmt(r.horse_ha[j]));
        }
    }
    for ru in &draught::table().ruler {
        println!("  the ruler, {}: {}", ru.name, ru.says);
    }

    // ------------------------------------------------------------------ swings
    println!("\n== swings (a line jumping by more than twice and coming back within twenty years), by run");
    for r in &runs {
        let mut found = Vec::new();
        for k in ["coal_hours_chain", "iron_steel_kg", "energy_gj", "oil_share", "steel_kg"] {
            let v: Vec<f64> = r.me.iter().map(|m| m.get(k).unwrap_or(f64::NAN)).collect();
            for j in 1..v.len().saturating_sub(1) {
                let (a, b) = (v[j - 1], v[j]);
                if !(a > 0.0 && b > 0.0) || ((b / a).ln().abs() < 2f64.ln()) {
                    continue;
                }
                for c in v.iter().skip(j + 1).take(2) {
                    if *c > 0.0 && (c / a).ln().abs() < 1.25f64.ln() {
                        found.push(format!("{k} in {} ({} to {} and back)", r.years[j], fmt(a), fmt(b)));
                        break;
                    }
                }
            }
        }
        println!("  {:<20} {}", r.name, if found.is_empty() { "none".into() } else { found.join("; ") });
    }

    // ------------------------------------------------------------------ the turn-offs
    let lines: Vec<Vec<(&str, f64)>> = runs.iter().map(|r| line_values(r, off, works)).collect();
    println!("\n== the list, run by run, and the change from all on (each switch turned off in turn; matter-dedup's key and matter-draught's place have no switch and are in every run)");
    let names: Vec<&str> = lines[1].iter().map(|x| x.0).collect();
    print!("  {:<34}", "line");
    for r in &runs {
        print!(" {:>13}", r.name.chars().take(13).collect::<String>());
    }
    println!();
    for (i, n) in names.iter().enumerate() {
        print!("  {:<34}", n);
        for (ri, r) in runs.iter().enumerate() {
            let v = lines[ri][i].1;
            print!(" {:>13}", fmt(v));
            let _ = writeln!(csv, "{},{},{}", r.name, n, v);
        }
        println!();
    }
    println!("  change from all on, the run's over all on (1 moves nothing):");
    for (i, n) in names.iter().enumerate() {
        print!("  {:<34}", n);
        for ri in 0..runs.len() {
            let (v, a) = (lines[ri][i].1, lines[1][i].1);
            print!(" {:>13}", if v == a { "1".to_string() } else { fmt(v / a) });
        }
        println!();
    }
    std::fs::write(out.join("mended.csv"), csv).ok();
    if works {
        grid_picture(&runs, &lines, &out.join("mended-turn-offs.png"));
        bridge_picture(off, on, &out.join("mended-bridge.png"));
    }
    println!("\nfiles in {}; the command took {:.1} s of wall time", out.display(), t_all.elapsed().as_secs_f64());
}

/// The turn-offs as a grid: switches across, the list's lines down, each cell the run's value over all on's on
/// a logarithm, red above, blue below, white where nothing moves.
fn grid_picture(runs: &[Run], lines: &[Vec<(&str, f64)>], path: &std::path::Path) {
    let rows = lines[1].len();
    let cols = runs.len();
    let (cw, ch, x0, y0) = (118usize, 30usize, 380usize, 120usize);
    let mut img = Image::new(x0 + cols * cw + 30, y0 + rows * ch + 80, [255, 255, 255]);
    img.text(20, 16, "EACH SWITCH TURNED OFF FROM ALL ON: EACH LINE'S VALUE OVER ALL ON'S", 3, [20, 20, 20]);
    img.text(20, 44, "RED: HIGHER, BLUE: LOWER, DARKEST AT TEN TIMES OR MORE; WHITE: NOTHING MOVES; GREY: NO NUMBER", 2, [90, 90, 90]);
    for (c, r) in runs.iter().enumerate() {
        img.text(x0 + c * cw + 4, y0 - 26, &r.name.to_uppercase().chars().take(16).collect::<String>(), 1, [40, 40, 40]);
    }
    for i in 0..rows {
        let y = y0 + i * ch;
        img.text(20, y + 10, &lines[1][i].0.to_uppercase(), 1, [40, 40, 40]);
        for c in 0..cols {
            let (v, a) = (lines[c][i].1, lines[1][i].1);
            let x = x0 + c * cw;
            let col = if !v.is_finite() || !a.is_finite() || a == 0.0 && v != 0.0 {
                [215, 215, 215]
            } else if v == a {
                [255, 255, 255]
            } else {
                let l = (v / a).abs().max(1e-12).log10().clamp(-1.0, 1.0);
                let k = (l.abs() * 200.0) as u8;
                if l > 0.0 { [255, 255 - k, 255 - k] } else { [255 - k, 255 - k, 255] }
            };
            img.rect(x as i64, y as i64, (x + cw - 2) as i64, (y + ch - 2) as i64, col);
            let txt = if v == a { "1".to_string() } else if a != 0.0 && v.is_finite() && a.is_finite() { fmt(v / a) } else { fmt(v) };
            img.text(x + 8, y + 10, &txt, 1, [30, 30, 30]);
        }
    }
    img.frame(x0 as i64, y0 as i64, (x0 + cols * cw) as i64, (y0 + rows * ch) as i64, [60, 60, 60]);
    img.save(path).ok();
    eprintln!("{}", path.display());
}

/// The bridge's goods at 1750 and 1900, matter's hours a unit over the game's, with every switch off (hollow)
/// and on (filled), on a logarithm; history's hours over the game's as a black bar where a read ruler gives one.
fn bridge_picture(off: &Run, on: &Run, path: &std::path::Path) {
    let goods: Vec<String> = {
        let mut v: Vec<String> = Vec::new();
        for b in &on.bridge {
            if !v.contains(&b.0) {
                v.push(b.0.clone());
            }
        }
        v
    };
    let (w, h) = (1300usize, 140 + goods.len() * 44);
    let mut img = Image::new(w, h, [255, 255, 255]);
    let (x0, x1) = (260i64, 1240i64);
    let lx = |r: f64| x0 + ((r.log10().clamp(-2.0, 2.0) + 2.0) / 4.0 * (x1 - x0) as f64) as i64;
    img.text(20, 16, "THE BRIDGE: MATTER ALL ON OVER MATTER ALL OFF, HOURS A UNIT (LOG); HISTORY OVER ALL OFF WHERE READ", 3, [20, 20, 20]);
    img.text(20, 42, "ROUND: 1750, SQUARE: 1900. BLACK BAR: HISTORY'S HOURS A UNIT (A READ RULER: COAL ONLY)", 2, [80, 80, 80]);
    let top = 80i64;
    let bottom = top + goods.len() as i64 * 44;
    for e in -2..=2 {
        let x = lx(10f64.powi(e));
        img.line(x, top, x, bottom, if e == 0 { [90, 90, 90] } else { [215, 215, 215] });
        img.text(x as usize - 10, bottom as usize + 8, &format!("{}", 10f64.powi(e)), 2, [60, 60, 60]);
    }
    for (gi, g) in goods.iter().enumerate() {
        let y = top + gi as i64 * 44 + 22;
        img.text(20, y as usize - 6, &g.to_uppercase().replace('_', " "), 3, [30, 30, 30]);
        for (yr, c, dy) in [(1750i64, [196u8, 90, 40], -8i64), (1900, [40, 90, 170], 8)] {
            let a = on.bridge.iter().find(|b| &b.0 == g && b.1 == yr);
            let b0 = off.bridge.iter().find(|b| &b.0 == g && b.1 == yr);
            let (Some(a), Some(b0)) = (a, b0) else { continue };
            if !(a.2.is_finite() && b0.2.is_finite() && b0.2 > 0.0) {
                continue;
            }
            let r = a.2 / b0.2;
            let x = lx(r);
            if yr == 1750 {
                for yy in -6i64..=6 {
                    for xx in -6i64..=6 {
                        if xx * xx + yy * yy <= 36 {
                            img.set((x + xx) as usize, (y + dy + yy) as usize, c);
                        }
                    }
                }
            } else {
                img.rect(x - 6, y + dy - 6, x + 6, y + dy + 6, c);
            }
            img.frame(lx(1.0) - 6, y + dy - 6, lx(1.0) + 6, y + dy + 6, c);
            if a.3.is_finite() {
                let xh = lx(a.3 / b0.2);
                img.rect(xh - 2, y + dy - 9, xh + 2, y + dy + 9, [0, 0, 0]);
            }
        }
    }
    img.save(path).ok();
    eprintln!("{}", path.display());
}
