//! Matter's labour by era (docs/designs/matter-labour.md): the history run on the generic endowment three ways
//! (every switch off; `p.era.hand`; `p.era.tasks`, machines taking tasks by the game's copied rule), and what
//! moved.
//!
//! cargo run --profile work -p isostate-matter --example labour -- [--set p.era.r=0.12] [--set p.era.tending=1]
//!     [--hoist-hands N] [--working-month] [--out DIR]
//!
//! `--set p.NAME=V` reach the menu and the run as in the history example; `p.era.hand` and `p.era.tasks` are set
//! by the example for its three runs, the rest (r, tending, plant and the others) are the command line's.
//! `--hoist-hands N` reads the hoist with N hands (222, matter-machines' lifting, is the bound); `--working-month`
//! takes Britain's working month of the era (data/rulers.toml) in place of 208 hours, a sensitivity.
//!
//! It prints, by decade: coal's hours a tonne (bituminous coal as mined, the ore the bridge's `counterpart`
//! reads) as the chosen row's own hours and the whole chain's, beside every coal ruler of data/rulers.toml;
//! hours a head by class, hand against tasks; machines' share of each class by place, with draught and power
//! at a shaft by maker; iron and steel and energy a head; the machines at work; the rows left in a mixed state.
//! Then the bridge's goods at the 1750 and 1900 steps through era's step entry, and the hoist's first share.
//! With --out DIR it writes labour-<r>.csv and the pictures (coal against the rulers, from every
//! labour-*.csv in DIR, so that a second rate run into the same DIR draws both; machines' share by class).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use isostate_matter::era::{self, Before, Carry, EraCtx, EraSettings};
use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::kinds::{self, Flag};
use isostate_matter::principles::{self, Settings};
use isostate_matter::{labour, machines, rulers, tasks, tasks_rule, worlds};

const SHOWN: [i32; 8] = [1750, 1800, 1850, 1870, 1900, 1950, 2000, 2050];

/// One decade of one run.
#[derive(Default, Clone)]
struct Dec {
    year: i32,
    coal_row: f64,
    coal_chain: f64,
    /// hours a head a year by class (haul, tend, clerk, judge, presence), and the machines' minders and interest
    class_h: [f64; 5],
    minders_h: f64,
    interest_h: f64,
    /// by place (labour::PLACES) and class: the hand hours of rows the rule reads, and those machines hold
    hand_at: [[f64; 5]; 9],
    held_at: [[f64; 5]; 9],
    /// MJ a head: draught by maker, power at a shaft by maker, and the tractor's own work in the field
    draught: BTreeMap<String, f64>,
    power: BTreeMap<String, f64>,
    tractor: f64,
    iron_steel_kg: f64,
    energy_gj: f64,
    /// rows the year allows with labour of the era and plant hours stated (no plant product taken), by kind
    mixed: BTreeMap<String, usize>,
    /// machines at work, by machine of the table
    at_work: Vec<f64>,
    /// rows of the machines' own chain that take machines (run and wear as hours), and of them those at work
    chain_rows: usize,
    chain_at_work: usize,
    hours_head: f64,
}

fn main() {
    let t_all = Instant::now();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut take = |key: &str, val: bool| -> Option<String> {
        let i = args.iter().position(|a| a == key)?;
        let v = if val { Some(args.remove(i + 1)) } else { None };
        args.remove(i);
        Some(v.unwrap_or_default())
    };
    let out = take("--out", true).map(PathBuf::from);
    let hoist_hands = take("--hoist-hands", true).map(|v| v.parse::<f64>().expect("--hoist-hands wants a number"));
    let working_month = take("--working-month", false).is_some();
    let sets: Vec<String> = args.windows(2).filter(|w| w[0] == "--set").map(|w| w[1].clone()).collect();
    let mut settings = Settings::default();
    for s in &sets {
        let (k, v) = s.strip_prefix("p.").and_then(|x| x.split_once('=')).expect("--set wants p.name=value");
        settings.set(k, v.parse().expect("a number")).unwrap_or_else(|e| panic!("{e}"));
    }
    let lo = labour::Opts { hoist_hands, working_month };
    labour::with_opts(lo, || run(settings, sets, out, lo, t_all));
}

fn run(settings: Settings, sets: Vec<String>, out: Option<PathBuf>, lo: labour::Opts, t_all: Instant) {
    let t = Instant::now();
    let e = worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None, &settings);
    let region = format!("the generic endowment ({:.0} km2)", e.land_km2);
    let r = settings.era.r;
    println!("matter's labour by era (docs/designs/matter-labour.md); Earth, {region}; menu {} goods, {} rows, built in {:.1} s", e.m.goods.len(),
        e.m.rows.len(), t.elapsed().as_secs_f64());
    println!("settings: {}; r = {r}; tending machines {}; hoist hands {:.2}{}; a worker-month {}", if sets.is_empty() { "as default".into() } else { sets.join(" ") },
        if settings.era.tending { "on" } else { "off" }, lo.hoist_hands.unwrap_or_else(labour::hoist_handling_hands),
        if lo.hoist_hands.is_some() { " (set)" } else { " (the handling around a lift)" }, if lo.working_month { "Britain's working month of the era" } else { "208 hours" });

    let base = EraSettings { hand: false, tasks: false, ..settings.era.clone() };
    let configs: [(&str, EraSettings); 3] = [
        ("off", base.clone()),
        ("hand", EraSettings { hand: true, ..base.clone() }),
        ("tasks", EraSettings { hand: true, tasks: true, ..base.clone() }),
    ];
    let coal = rulers::coal_good(&e).expect("bituminous coal");
    let mut runs: Vec<Vec<Dec>> = Vec::new();
    let mut secs = Vec::new();
    for (name, s) in &configs {
        let o = Opts { era: s.clone(), ..Opts::default() };
        let t = Instant::now();
        let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &o);
        secs.push(t.elapsed().as_secs_f64());
        let decs = replay(&e, &o, &solves, coal, *name == "off");
        println!("the run {name}: {} decades in {:.1} s of wall time, {} unmet goods in all", solves.len(), secs.last().unwrap(), solves.iter().map(|v| v.unmet.len()).sum::<usize>());
        runs.push(decs);
    }
    let (off, hand, tk) = (&runs[0], &runs[1], &runs[2]);
    let years: Vec<i32> = off.iter().map(|d| d.year).collect();
    let shown = |y: i32| SHOWN.contains(&y);

    println!("\n== coal's hours a tonne: bituminous coal as mined ({region}), the chosen row's own hours and the whole chain's");
    println!("  year |  off: row   chain |  hand: row   chain | tasks: row   chain");
    for j in 0..years.len() {
        if shown(years[j]) || years[j] % 20 == 0 {
            println!("  {} | {:>9} {:>7} | {:>10} {:>7} | {:>10} {:>7}", years[j], f(off[j].coal_row), f(off[j].coal_chain), f(hand[j].coal_row), f(hand[j].coal_chain), f(tk[j].coal_row),
                f(tk[j].coal_chain));
        }
    }
    println!("  beside every coal ruler of data/rulers.toml (matter at the nearest decade: hand's row, tasks' row and chain; ratio tasks' row over history):");
    for rl in rulers::table().ruler.iter().filter(|x| x.kind == "coal" && x.is_compared()) {
        for p in &rl.point {
            let h = rl.compared(p);
            let Some(j) = rulers::nearest(&years, p.year) else { continue };
            println!("    {} {}: history {}; matter {} hand {}, tasks {} (chain {}); tasks over history {}", rl.key, p.year, f(h), years[j], f(hand[j].coal_row), f(tk[j].coal_row),
                f(tk[j].coal_chain), f(tk[j].coal_row / h));
        }
    }

    println!("\n== hours a head a year by class: hand | tasks (the hours not held), and the machines' minders and interest");
    println!("  year |   haul    tend   clerk   judge presence |   haul    tend   clerk   judge presence  minders interest | all, hand  tasks");
    for j in 0..years.len() {
        if !shown(years[j]) {
            continue;
        }
        let (a, b) = (&hand[j], &tk[j]);
        println!("  {} | {:>6.1} {:>7.1} {:>7.1} {:>7.1} {:>8.1} | {:>6.1} {:>7.1} {:>7.1} {:>7.1} {:>8.1} {:>8.1} {:>8.2} | {:>9.1} {:>6.1}", years[j], a.class_h[0], a.class_h[1],
            a.class_h[2], a.class_h[3], a.class_h[4], b.class_h[0], b.class_h[1], b.class_h[2], b.class_h[3], b.class_h[4], b.minders_h, b.interest_h, a.hours_head, b.hours_head);
    }

    println!("\n== machines' share of each class's hand hours, by place (rows the rule reads; tasks run)");
    for (pi, pl) in labour::PLACES.iter().enumerate() {
        let any = tk.iter().any(|d| d.held_at[pi].iter().any(|x| *x > 0.0));
        if !any {
            println!("  {pl}: no machine holds anything in any decade");
            continue;
        }
        println!("  {pl}:  year   haul   tend  clerk  judge");
        for d in tk.iter().filter(|d| shown(d.year)) {
            let sh: Vec<String> = (0..4).map(|k| if d.hand_at[pi][k] > 0.0 { format!("{:>6.3}", d.held_at[pi][k] / d.hand_at[pi][k]) } else { "     -".into() }).collect();
            println!("        {}  {}", d.year, sh.join(" "));
        }
    }
    println!("  all places:  year   haul   tend  clerk  judge");
    for d in tk.iter().filter(|d| shown(d.year)) {
        let sh: Vec<String> = (0..4).map(|k| share_all(d, k)).map(|x| format!("{x:>6.3}")).collect();
        println!("        {}  {}", d.year, sh.join(" "));
    }
    println!("  beside it, MJ a head (tasks run): draught by maker | the tractor's own work in the field | power at a shaft by maker");
    for d in tk.iter().filter(|d| shown(d.year)) {
        let g = |m: &BTreeMap<String, f64>, k: &str| m.get(k).copied().unwrap_or(0.0);
        let sum_if = |m: &BTreeMap<String, f64>, t: &dyn Fn(&str) -> bool| m.iter().filter(|(k, _)| t(k)).map(|x| x.1).sum::<f64>();
        println!("    {}: man {:.1}, horse {:.1}, traction engine {:.1} | tractor {:.1} | gin {:.1}, water {:.1}, wind {:.1}, engines {:.1}, motor {:.1}, man {:.1}", d.year,
            g(&d.draught, "a man's draught"), g(&d.draught, "a horse's draught"), g(&d.draught, "a traction engine's draught"), d.tractor, g(&d.power, "a horse's work"),
            sum_if(&d.power, &|k| k.contains("water")), sum_if(&d.power, &|k| k.contains("wind")),
            sum_if(&d.power, &|k| (k.contains("engine") || k.contains("turbine")) && !k.contains("water") && !k.contains("wind")), g(&d.power, "a motor"), g(&d.power, "a man's work"));
    }

    println!("\n== iron and steel a head (kg a year) and energy a head (GJ a year), rulers.rs's arithmetic: off | hand | tasks");
    for j in 0..years.len() {
        if shown(years[j]) {
            println!("  {}: iron and steel {:.1} | {:.1} | {:.1};  energy {:.2} | {:.2} | {:.2}", years[j], off[j].iron_steel_kg, hand[j].iron_steel_kg, tk[j].iron_steel_kg, off[j].energy_gj,
                hand[j].energy_gj, tk[j].energy_gj);
        }
    }

    let table = machines::table();
    println!("\n== machines at work (tasks run), by machine: thousands");
    for d in tk.iter().filter(|d| shown(d.year)) {
        let parts: Vec<String> = d.at_work.iter().enumerate().filter(|x| *x.1 > 0.0).map(|(i, n)| format!("{} {:.2}", table[i].key, n / 1000.0)).collect();
        println!("  {}: {}; rows of the machines' own chain taking machines (run and wear as hours): {}, {} at work", d.year,
            if parts.is_empty() { "none".into() } else { parts.join(", ") }, d.chain_rows, d.chain_at_work);
    }

    println!("\n== rows in a mixed state (tasks run): the year allows them, their labour is of the era, their plant hours are stated (no plant product)");
    for d in tk.iter().filter(|d| [1750, 1850, 1900, 1950, 2000].contains(&d.year)) {
        let n: usize = d.mixed.values().sum();
        let parts: Vec<String> = d.mixed.iter().map(|(k, v)| format!("{k} {v}")).collect();
        println!("  {}: {n} rows: {}", d.year, parts.join(", "));
    }

    // the hoist's first share, at the run's r, read two ways
    println!("\n== the hoist in its year found (1850), at r = {r}");
    let as_run = if lo.hoist_hands.is_some() { "the hoist's hands as set" } else { "the handling around a lift" };
    for (label, hh) in [(as_run, lo.hoist_hands), ("matter-machines' 222 hands, a bound", Some(222.0))] {
        let o2 = labour::Opts { hoist_hands: hh, ..lo };
        labour::with_opts(o2, || hoist_line(&e, &configs[2].1, label));
    }

    // the bridge's goods at the 1750 and 1900 steps, through era's step entry
    println!("\n== the bridge's goods at the steps (matter's side; era::step_prices), hours a kg: tasks off (hand on) | tasks on");
    let mut pr_hand = e.pr.clone();
    pr_hand.settings.era = configs[1].1.clone();
    let mut pr_tasks = e.pr.clone();
    pr_tasks.settings.era = configs[2].1.clone();
    for step in ["1750", "1900"] {
        let cap_h = era::step_capability(principles::step(step), &configs[1].1);
        let cap_t = era::step_capability(principles::step(step), &configs[2].1);
        let a = era::step_prices(&e.m, &e.d, &pr_hand, &cap_h);
        let b = era::step_prices(&e.m, &e.d, &pr_tasks, &cap_t);
        println!("  step {step} (rounds {} and {}, settled {} and {}):", a.rounds, b.rounds, a.settled, b.settled);
        for good in BRIDGE {
            let Some((g, extra, label)) = counterpart(&e, good, step.parse().unwrap()) else { continue };
            let (x, y) = (a.p.p[g] + extra, b.p.p[g] + extra);
            println!("    {good:<10} {label:<45} {:>10} | {:>10}  ({})", f(x), f(y), if x.is_finite() && y.is_finite() { format!("{:+.1}%", (y / x - 1.0) * 100.0) } else { "-".into() });
        }
    }

    println!("\n== the run's time, wall: off {:.1} s, hand {:.1} s, tasks {:.1} s (the machine is shared; processor time in the notes)", secs[0], secs[1], secs[2]);
    if let Some(dir) = out {
        std::fs::create_dir_all(&dir).ok();
        let mut csv = String::from("year,off_row,off_chain,hand_row,hand_chain,tasks_row,tasks_chain,haul_share,tend_share,clerk_share,judge_share,hand_h_head,tasks_h_head\n");
        for j in 0..years.len() {
            let _ = writeln!(csv, "{},{},{},{},{},{},{},{},{},{},{},{},{}", years[j], off[j].coal_row, off[j].coal_chain, hand[j].coal_row, hand[j].coal_chain, tk[j].coal_row, tk[j].coal_chain,
                share_all(&tk[j], 0), share_all(&tk[j], 1), share_all(&tk[j], 2), share_all(&tk[j], 3), hand[j].hours_head, tk[j].hours_head);
        }
        let tag = format!("r{r}{}{}{}", if settings.era.tending { "-tending" } else { "" }, if lo.hoist_hands.is_some() { "-hoist" } else { "" }, if lo.working_month { "-month" } else { "" });
        std::fs::write(dir.join(format!("labour-{tag}.csv")), csv).ok();
        pictures(&dir, &tag, &years, hand, tk);
        println!("wrote labour-{tag}.csv and the pictures in {}", dir.display());
    }
    println!("the command took {:.1} s of wall time", t_all.elapsed().as_secs_f64());
}

/// The share of class k's hand hours machines hold, over every place.
fn share_all(d: &Dec, k: usize) -> f64 {
    let (h, x): (f64, f64) = (0..9).map(|p| (d.hand_at[p][k], d.held_at[p][k])).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    if h > 0.0 { x / h } else { 0.0 }
}

/// Each decade of a run, read again: the year's menu as the run had it (the same decade before and carry, so the
/// same menu to the bit), and what it shows.
fn replay(e: &worlds::Setup, o: &Opts, solves: &[Solve], coal: usize, is_off: bool) -> Vec<Dec> {
    let mut carry = Carry::default();
    let mut out = Vec::new();
    let of = kinds::of_menu(&e.m, &e.d, &e.pr);
    let ks = kinds::all();
    let mut plant_key = vec![false; e.m.goods.len()];
    for (k, &i) in &e.m.index {
        if k.starts_with("prod:plant:") {
            plant_key[i] = true;
        }
    }
    for (j, v) in solves.iter().enumerate() {
        let y = v.year;
        let cap = history::capability_with(y, &e.top, &o.era);
        let before = if j == 0 {
            let off = Opts { era: EraSettings { r: o.era.r, ..EraSettings::default() }, extra_demand: None, ..o.clone() };
            Before::from_solve(&history::solve_year(&e.m, &e.top, y, &off))
        } else {
            Before::from_solve(&solves[j - 1])
        };
        let snap = carry.clone();
        let cx = EraCtx { year: y, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s: &o.era, before: &before, carry: &snap };
        let ym = era::menu_at(&e.m, &cx);
        let n = history::people(y);
        let mut d = Dec { year: y, ..Dec::default() };
        let (row, chain) = rulers::hours_a_tonne(&ym, &v.p, coal);
        d.coal_row = row;
        d.coal_chain = chain;
        let me = rulers::measures(e, v);
        d.iron_steel_kg = me.get("iron_steel_kg").unwrap_or(f64::NAN);
        d.energy_gj = me.energy_gj;
        d.hours_head = ym.rows.iter().zip(&v.x).map(|(r, x)| x * r.labour).sum::<f64>() / n;
        if !is_off {
            let sp = tasks::split_with(&cx, &e.m, &of);
            let ts = if o.era.tasks { labour::takes_from(&cx, &e.m).0 } else { vec![None; e.m.rows.len()] };
            for (r, s) in sp.iter().enumerate() {
                let x = v.x[r];
                if !(x > 0.0) {
                    continue;
                }
                let Some(k) = s.kind else { continue };
                let pi = labour::PLACES.iter().position(|p| *p == labour::place_of(&ks[k])).unwrap();
                match &ts[r] {
                    Some(t) => {
                        for c in 0..5 {
                            d.class_h[c] += x * t.hand[c] * (1.0 - t.held[c]) / n;
                            d.hand_at[pi][c] += x * t.hand[c];
                            d.held_at[pi][c] += x * t.hand[c] * t.held[c];
                        }
                        d.minders_h += x * t.minders_h / n;
                        d.interest_h += x * t.interest_h / n;
                    }
                    None => {
                        for c in 0..5 {
                            d.class_h[c] += x * s.split[c] / n;
                            if labour::through_rule(&ks[k]) {
                                d.hand_at[pi][c] += x * s.split[c];
                            }
                        }
                    }
                }
            }
            for (r, rw) in ym.rows.iter().enumerate() {
                let Some(k) = of[r] else { continue };
                if v.allowed[r] && ks[k].flag == Flag::Schedule && rw.plant > 0.0 && !rw.ins.iter().any(|i| plant_key[i.0]) {
                    *d.mixed.entry(ks[k].name.clone()).or_insert(0) += 1;
                }
            }
            let took = snap.labour.took.lock().unwrap().clone().filter(|t| t.0 == y).map(|t| t.1).unwrap_or_default();
            d.at_work = labour::standing(&took, &v.x);
            let mut chain: Vec<usize> = took.iter().filter(|t| t.chain).map(|t| t.row).collect();
            chain.sort_unstable();
            chain.dedup();
            d.chain_rows = chain.len();
            d.chain_at_work = chain.iter().filter(|&&r| v.x[r] > 0.0).count();
        }
        // draught and power at a shaft by maker, as examples/draught.rs reads them
        let (dr, wk, ic) = (ym.good("draught").unwrap(), ym.good("work").unwrap(), ym.good("prod:work:ic").unwrap());
        for (r, rw) in ym.rows.iter().enumerate() {
            let x = v.x[r];
            if !(x > 0.0) {
                continue;
            }
            if rw.out_of(dr) > 0.0 {
                *d.draught.entry(rw.name.clone()).or_insert(0.0) += rw.out_of(dr) * x / n;
            }
            if rw.out_of(wk) > 0.0 {
                *d.power.entry(rw.name.clone()).or_insert(0.0) += rw.out_of(wk) * x / n;
            }
            if rw.class == "crop" {
                d.tractor += rw.in_of(ic) * x / n;
            }
        }
        carry.after_year(&cx, &ym, v);
        out.push(d);
    }
    out
}

/// The hoist at the 1850 decade's offers (the decade before priced by the history run with every switch off at
/// 1840, as the run's first decades see it): its unit cost, its effective quality and its share of hauling in the
/// works, and with it the electric drive's when found.
fn hoist_line(e: &worlds::Setup, s: &EraSettings, label: &str) {
    let rule = tasks_rule::rule();
    let table = machines::table();
    for (y, key) in [(1850, "hoist"), (1900, "electric_drive"), (1910, "electric_drive"), (1870, "coal_cutter"), (1920, "cutter")] {
        let off = Opts { era: EraSettings { r: s.r, ..EraSettings::default() }, ..Opts::default() };
        let before = Before::from_solve(&history::solve_year(&e.m, &e.top, y - 10, &off));
        let cap = history::capability_with(y, &e.top, s);
        let carry = Carry::default();
        let cx = EraCtx { year: y, at_step: false, cap: &cap, d: &e.d, pr: &e.pr, s, before: &before, carry: &carry };
        let of_ = labour::offers(&cx, &e.m);
        let mi = table.iter().position(|m| m.key == key).unwrap();
        let place = &table[mi].on[0];
        let at = labour::at_place(s, &rule, &table, &of_, labour::month_h(y), place);
        let u = rule.find(&table[mi].use_).unwrap();
        let k = rule.uses[u].class;
        let part = at.parts[k].iter().find(|p| p.0 == u).map(|p| p.2 - p.1).unwrap_or(0.0);
        match &of_[mi] {
            Some(o) => println!("  {label}: {key} in {y} ({place}), at the prices of {} with every switch off: hands {:.2}, a machine {:.0} h, run {:.1} h a month, quality {:.3}, a unit {:.5} of a worker-month; its part of {} {:.3}{}",
                y - 10, labour::hands_of(&table[mi]), o.value_h, o.run_h, o.quality, o.unit_cost / labour::month_h(y), tasks_rule::CLASSES[k], part,
                if at.machine[u] == Some(mi) { "" } else { " (not the use's machine here)" }),
            None => println!("  {label}: {key} in {y}: not offered (no price the decade before, or not found)"),
        }
    }
}

/// The bridge's goods (examples/core_bridge.rs's `counterpart`, read, not called: its goods and labels).
const BRIDGE: [&str; 13] = ["grain", "wool", "timber", "stone", "clay", "iron_ore", "coal", "charcoal", "iron", "steel", "bricks", "machinery", "rails"];

fn counterpart(e: &worlds::Setup, good: &str, year: i64) -> Option<(usize, f64, String)> {
    let (m, pr, d) = (&e.m, &e.pr, &e.d);
    let ore = |dep: &str| principles::shallow_typical(d, dep).and_then(|i| m.good(&format!("ore:{i}")));
    let mat = |k: &str| m.good(&format!("mat:{k}"));
    let shaped = |k: &str| -> Option<(usize, f64, String)> {
        let mi = *pr.mat_index.get(k)?;
        let (l, p) = principles::build_hours(&pr.mats[mi], 1.0);
        Some((pr.mats[mi].good, l + p, format!("{} shaped", pr.mats[mi].name)))
    };
    let plain = |g: Option<usize>, label: &str| g.map(|g| (g, 0.0, label.to_string()));
    match good {
        "grain" => plain(m.good("nat:grain"), "grain (wheat)"),
        "wool" => plain(mat("wool"), "wool"),
        "timber" => plain(m.good("min:wood (air-dry)"), "wood (air-dry), as cut"),
        "stone" => plain(ore("limestone"), "limestone as quarried"),
        "clay" => plain(ore("fireclay and kaolin"), "fireclay as dug"),
        "iron_ore" => plain(ore("ironstone of the coal measures"), "ironstone of the coal measures"),
        "coal" => plain(ore("bituminous coal field"), "bituminous coal, as mined"),
        "charcoal" => plain(m.good("nat:charcoal"), "lump charcoal"),
        "iron" => plain(mat("cast_iron"), "cast (pig) iron"),
        "steel" => plain(if year < 1850 { mat("steel_080") } else { mat("steel_025") }, if year < 1850 { "steel of 0.8 % carbon" } else { "steel of 0.25 % carbon" }),
        "bricks" => plain(mat("brick"), "brick"),
        "machinery" => shaped(if year < 1850 { "cast_iron" } else { "steel_025" }),
        "rails" => shaped(if year < 1850 { "wrought_iron" } else { "steel_045" }),
        _ => None,
    }
}

/// The pictures: coal against the rulers on a log scale (every labour-*.csv in the folder at 208 hours and the
/// hoist read as handling, so both rates once both have run), and machines' share of each class by decade.
fn pictures(dir: &std::path::Path, tag: &str, years: &[i32], hand: &[Dec], tk: &[Dec]) {
    let mut series: Vec<(String, Vec<(f64, f64)>)> = vec![("hand on, the row's own hours".into(), years.iter().zip(hand).map(|(y, d)| (*y as f64, d.coal_row)).collect())];
    let mut csvs: Vec<PathBuf> = std::fs::read_dir(dir).map(|rd| rd.flatten().map(|x| x.path()).collect()).unwrap_or_default();
    csvs.retain(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("labour-r") && n.ends_with(".csv") && !n.contains("-hoist") && !n.contains("-month") && !n.contains("-tending")));
    csvs.sort();
    for p in &csvs {
        let name = p.file_stem().unwrap().to_string_lossy().trim_start_matches("labour-").to_string();
        let text = std::fs::read_to_string(p).unwrap_or_default();
        let rows: Vec<Vec<f64>> = text.lines().skip(1).map(|l| l.split(',').map(|x| x.parse().unwrap_or(f64::NAN)).collect()).collect();
        series.push((format!("tasks on, {name}, the row's own hours"), rows.iter().map(|r| (r[0], r[5])).collect()));
        if name == "r0.06" {
            series.push((format!("tasks on, {name}, the whole chain"), rows.iter().map(|r| (r[0], r[6])).collect()));
        }
    }
    for rl in rulers::table().ruler.iter().filter(|x| x.kind == "coal" && x.is_compared()) {
        series.push((format!("{} (history)", rl.key), rl.points().iter().map(|&(y, v)| (y as f64, v)).collect()));
    }
    history::lines(&dir.join("labour-coal.png"), "Coal's hours a tonne: matter by era beside history's rulers", "year", "hours a tonne", &series, false, true,
        "Matter: the generic endowment, by decade; bituminous coal as mined; tending machines off. History: data/rulers.toml's coal lines. Log scale.");
    let names = ["haul", "tend", "clerk", "judge"];
    let sh: Vec<(String, Vec<(f64, f64)>)> = (0..4).map(|k| (names[k].to_string(), years.iter().zip(tk).map(|(y, d)| (*y as f64, share_all(d, k))).collect())).collect();
    history::lines(&dir.join(format!("labour-shares-{tag}.png")), "Machines' share of each class's hand hours", "year", "share held by machines", &sh, false, false,
        &format!("Matter, the generic endowment, every place, rows the tasks rule reads; {tag}."));
}

/// A number in four significant figures, or "-" where there is none.
fn f(x: f64) -> String {
    if !x.is_finite() {
        return "-".into();
    }
    let a = x.abs();
    if a == 0.0 {
        "0".into()
    } else if a >= 1e5 || a < 1e-3 {
        format!("{x:.3e}")
    } else if a >= 100.0 {
        format!("{x:.1}")
    } else if a >= 1.0 {
        format!("{x:.3}")
    } else {
        format!("{x:.4}")
    }
}
