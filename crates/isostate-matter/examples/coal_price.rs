//! Why coal is dear with the era's switches on (docs/designs/matter-coal-price.md): one run of matter's history with
//! the switches given, and by decade what bituminous coal costs at the pit and at the furnace, and of what.
//!
//!   cargo run --profile work -p isostate-matter --example coal_price -- [--on tasks,plant,...] [--set p.NAME=V ...]
//!       [--land FILE] [--out DIR] [--tag T] [--rows]
//!
//! `--on` takes the route's switches by name (hand, tasks, plant, carting, back, reach, drilling, farms, warmth, coalprep), `all`
//! for the eight of matter-mended (tasks, plant, carting, back, reach, drilling, farms, warmth), alone or with others
//! (`all,coalprep`), or `none`. It prints, for
//! every decade:
//! - at the pit: bituminous coal as mined (`rulers::coal_good`), the chosen row's own hours a tonne (labour and plant
//!   hours, the measure the rulers compare), its labour by class (haul, tend, clerk, judge, presence) as the hand split
//!   reads them, and its price a tonne (the whole chain, rents in) cut into what the row pays for: labour, plant hours,
//!   each input at its price, the site's rent;
//! - at the furnace: the coal the furnaces burn (the mineral, dry and ash-free, after crushing and washing), its price
//!   a tonne and a GJ and the parts of it, and the cheapest heat at 200 C and at 1,200 C from that coal, h a GJ of heat;
//! - coal's, oil's and gas's shares of energy as history counts it, and energy a head; and under `p.era.coalprep` the
//!   shares of the coal made that are washed and screened, and the way that washes it (docs/designs/matter-coal-prep.md).
//! With `--out DIR` it writes coal-<tag>.csv, one line a decade, for the ablation's table (tools/coal_ablation.py).
//! `--rows` prints the chosen rows in full at 1750, 1850, 1900, 1950 and 2000.

use std::fmt::Write as _;
use std::path::PathBuf;

use isostate_matter::era::{self, Before, Carry, EraCtx, EraSettings};
use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::menu::Menu;
use isostate_matter::principles::Settings;
use isostate_matter::sites_land::Land;
use isostate_matter::{hauling, kinds, rulers, tasks, worlds};

const ALL: [&str; 8] = ["tasks", "plant", "carting", "back", "reach", "drilling", "farms", "warmth"];
const SHOWN: [i32; 5] = [1750, 1850, 1900, 1950, 2000];

fn take(args: &mut Vec<String>, key: &str) -> Option<String> {
    let i = args.iter().position(|a| a == key)?;
    let v = args.remove(i + 1);
    args.remove(i);
    Some(v)
}

/// What a row pays for one kg of good `g`, at prices `p` and rents `rent`: (label, hours a kg). Inputs of `g` itself
/// are carried by the divisor, as the recursion does (`p = c / (q - a)`).
fn parts(m: &Menu, p: &[f64], rent: &[f64], r: usize, g: usize) -> Vec<(String, f64)> {
    let row = &m.rows[r];
    let net = row.out_of(g) - row.in_of(g);
    if !(net > 0.0) {
        return vec![];
    }
    let mut v = vec![("labour".to_string(), row.labour / net), ("plant hours".to_string(), row.plant / net)];
    for &(i, q) in &row.ins {
        if i != g {
            v.push((format!("in: {}", m.goods[i].name), q * p[i] / net));
        }
    }
    for &(s, q) in &row.sites {
        v.push((format!("rent: {}", m.sites[s].name), q * rent.get(s).copied().unwrap_or(0.0) / net));
    }
    v
}

fn show_parts(v: &[(String, f64)], per: f64) -> String {
    let tot: f64 = v.iter().map(|x| x.1).sum();
    let mut l: Vec<&(String, f64)> = v.iter().filter(|x| x.1.abs() > 1e-6 * tot.abs().max(1e-300)).collect();
    l.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs()).unwrap());
    l.iter().map(|x| format!("{} {:.4}", x.0, x.1 * per)).collect::<Vec<_>>().join("; ")
}

/// The cheapest allowed row burning `fuel` for heat at band `band`, and its hours a GJ of heat at prices `p`.
fn heat_from(m: &Menu, v: &Solve, fuel: usize, band: u32) -> Option<(f64, String, Vec<(String, f64)>)> {
    let h = m.good(&format!("heat:{band}"))?;
    let mut best: Option<(f64, String, Vec<(String, f64)>)> = None;
    for (r, row) in m.rows.iter().enumerate() {
        if !v.allowed[r] || row.class != "furnace" || row.in_of(fuel) <= 0.0 || row.out_of(h) <= 0.0 {
            continue;
        }
        let c: f64 = row.hours() + row.ins.iter().map(|&(i, q)| q * v.p.p[i]).sum::<f64>();
        let gj = c / row.out_of(h) * 1000.0;
        if gj.is_finite() && best.as_ref().is_none_or(|b| gj < b.0) {
            best = Some((gj, row.name.clone(), parts(m, &v.p.p, &v.rent, r, h)));
        }
    }
    best
}

/// Under `p.era.coalprep`: of the bituminous coal made, the share washed for the coke oven and the share screened (the
/// services' kilograms over the coal's), the way the washed coal's price is set by, and its own hours a tonne (crew and
/// plant hours). Noughts and "-" with the switch off.
fn prep(m: &Menu, v: &Solve, fuel: usize) -> (f64, f64, String, f64) {
    let (wsh, scr) = (m.good("prod:coal:washed:bituminous coal"), m.good("prod:coal:screened:bituminous coal"));
    let made: f64 = m.rows.iter().zip(&v.x).filter(|(r, _)| r.out_of(fuel) > 0.0).map(|(r, x)| r.out_of(fuel) * x).sum();
    let of = |g: Option<usize>| -> f64 {
        let Some(g) = g else { return 0.0 };
        let q: f64 = m.rows.iter().zip(&v.x).filter(|(r, _)| r.out_of(g) > 0.0).map(|(r, x)| r.out_of(g) * x).sum();
        if made > 0.0 { q / made } else { f64::NAN }
    };
    let (mut way, mut h) = ("-".to_string(), f64::NAN);
    if let Some(r) = wsh.and_then(|g| v.p.best[g]) {
        way = m.rows[r].name.clone();
        h = m.rows[r].hours() / m.rows[r].out_of(m.rows[r].main) * 1000.0;
    }
    (of(wsh), of(scr), way, h)
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let land: Option<Land> = take(&mut args, "--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let out = take(&mut args, "--out").map(PathBuf::from);
    let on = take(&mut args, "--on").unwrap_or_else(|| "none".into());
    let tag = take(&mut args, "--tag").unwrap_or_else(|| on.replace(',', "+"));
    let rows = if let Some(i) = args.iter().position(|a| a == "--rows") {
        args.remove(i);
        true
    } else {
        false
    };
    let (_, mut s, rest) = Settings::from_args(&args);
    if !rest.is_empty() {
        panic!("not understood: {rest:?}");
    }
    // `all` may stand with other switches (`all,coalprep`)
    let names: Vec<&str> = if on == "none" { vec![] } else { on.split(',').flat_map(|x| if x == "all" { ALL.to_vec() } else { vec![x] }).collect() };
    for k in &names {
        s.set(&format!("era.{k}"), 1.0).unwrap_or_else(|e| panic!("{e}"));
    }
    let earth = worlds::load(&worlds::dir().join("others").join("earth.toml"));
    let e = worlds::setup_with(&earth, land.as_ref(), &s);
    let o = Opts { era: s.era.clone(), ..Opts::default() };
    let t = std::time::Instant::now();
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &o);
    let ore = rulers::coal_good(&e).expect("bituminous coal");
    let fuel = e.m.good("min:bituminous coal (dry and ash-free)").expect("the coal the furnaces burn");
    let hv_ore = history::heating_value(&e.d, &e.m, ore);
    let hv_fuel = history::heating_value(&e.d, &e.m, fuel);
    println!("coal_price {tag}: switches {}; r {}; {}; menu {} goods, {} rows; run {:.1} s", if names.is_empty() { "none".into() } else { names.join(",") }, s.era.r,
        if land.is_some() { "the played area given" } else { "the generic endowment" }, e.m.goods.len(), e.m.rows.len(), t.elapsed().as_secs_f64());
    println!("  the ore: {} ({:.2} MJ a kg); the fuel: {} ({:.2} MJ a kg)", e.m.goods[ore].name, hv_ore, e.m.goods[fuel].name, hv_fuel);

    let of = kinds::of_menu(&e.m, &e.d, &e.pr);
    let mut carry = Carry::default();
    let mut csv = String::from("year,row_h_t,row_labour_h_t,row_plant_h_t,haul_h_t,tend_h_t,clerk_h_t,judge_h_t,presence_h_t,ore_price_h_t,ore_h_gj,ore_in_h_t,ore_rent_h_t,fuel_price_h_t,fuel_h_gj,heat200_h_gj,heat1200_h_gj,coal_share_hist,energy_hist_gj,ore_row,fuel_row,oil_share_hist,gas_share_hist,washed_share,screened_share,washed_way,washed_h_t\n");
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
        let me = rulers::measures(&e, v);
        let (row_h, chain) = rulers::hours_a_tonne(&ym, &v.p, ore);
        let mut split = [f64::NAN; 5];
        let (mut lab, mut pl, mut ins, mut rent) = (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
        let mut ore_row = String::new();
        let mut ore_parts = vec![];
        if let Some(r) = v.p.best[ore] {
            let row = &ym.rows[r];
            let net = row.out_of(ore) - row.in_of(ore);
            ore_row = row.name.clone();
            lab = row.labour / net * 1000.0;
            pl = row.plant / net * 1000.0;
            ore_parts = parts(&ym, &v.p.p, &v.rent, r, ore);
            ins = ore_parts.iter().filter(|x| x.0.starts_with("in: ")).map(|x| x.1).sum::<f64>() * 1000.0;
            rent = ore_parts.iter().filter(|x| x.0.starts_with("rent: ")).map(|x| x.1).sum::<f64>() * 1000.0;
            if o.era.hand_on() {
                // the hand split of the row as the hand pass reads it (before the tasks pass hands hours to machines)
                let sp = tasks::split_with(&cx, &e.m, &of);
                for c in 0..5 {
                    split[c] = sp[r].split[c] / net * 1000.0;
                }
            }
        }
        let fp = v.p.p[fuel] * 1000.0;
        let (mut fuel_row, mut fuel_parts) = (String::new(), vec![]);
        if let Some(r) = v.p.best[fuel] {
            fuel_row = ym.rows[r].name.clone();
            fuel_parts = parts(&ym, &v.p.p, &v.rent, r, fuel);
        }
        let (washed, screened, wway, wh) = prep(&ym, v, fuel);
        let h200 = heat_from(&ym, v, fuel, 200);
        let h1200 = heat_from(&ym, v, fuel, 1200);
        let f = |x: f64| if x.is_finite() { format!("{x:.4}") } else { "-".into() };
        println!("  {y}: pit row {} h/t (labour {} plant {}) price {} h/t = {} h/GJ; furnace coal {} h/t = {} h/GJ; heat 200 C {} h/GJ, 1200 C {} h/GJ; coal share {:.3}, {:.2} GJ a head",
            f(row_h), f(lab), f(pl), f(chain), f(chain / hv_ore), f(fp), f(fp / hv_fuel), f(h200.as_ref().map(|x| x.0).unwrap_or(f64::NAN)), f(h1200.as_ref().map(|x| x.0).unwrap_or(f64::NAN)),
            me.get("coal_share_hist").unwrap_or(f64::NAN), me.get("energy_hist_gj").unwrap_or(f64::NAN));
        println!("      shares as history counts them: coal {:.3} oil {:.3} gas {:.3}; of the coal made: washed {:.3}, screened {:.3}; washed by {wway} ({} h/t)",
            me.get("coal_share_hist").unwrap_or(f64::NAN), me.get("oil_share_hist").unwrap_or(f64::NAN), me.get("gas_share_hist").unwrap_or(f64::NAN), washed, screened, f(wh));
        if split[0].is_finite() {
            println!("      the pit row's hand split, h/t: haul {:.3} tend {:.3} clerk {:.3} judge {:.3} presence {:.3}", split[0], split[1], split[2], split[3], split[4]);
        }
        println!("      the ore's price, h/t: {}", show_parts(&ore_parts, 1000.0));
        println!("      the furnace coal's price, h/t ({fuel_row}): {}", show_parts(&fuel_parts, 1000.0));
        for (b, hh) in [(200, &h200), (1200, &h1200)] {
            if let Some(x) = hh {
                println!("      heat at {b} C from that coal, h/GJ ({}): {}", x.1, show_parts(&x.2, 1000.0));
            }
        }
        if rows && SHOWN.contains(&y) && o.era.hand_on() {
            // the hand split and the haul's parts of each row of coal's chain, for a tonne of its main good
            let sp = tasks::split_with(&cx, &e.m, &of);
            let hb = hauling::breakdown(&e.m, &e.d, &e.pr);
            let ks = kinds::all();
            let crushed = v.p.best[fuel].and_then(|r| e.m.rows[r].ins.first().map(|i| i.0));
            let mut chain: Vec<usize> = [Some(ore), crushed, Some(fuel)].into_iter().flatten().filter_map(|g| v.p.best[g]).collect();
            if let Some(h) = e.m.good("heat:1200") {
                if let Some(r) = (0..e.m.rows.len()).filter(|&r| v.allowed[r] && e.m.rows[r].class == "furnace" && e.m.rows[r].in_of(fuel) > 0.0 && e.m.rows[r].out_of(h) > 0.0)
                    .min_by(|&a, &b| ym.rows[a].hours().partial_cmp(&ym.rows[b].hours()).unwrap()) {
                    chain.push(r);
                }
            }
            for r in chain {
                let row = &e.m.rows[r];
                let q = row.out_of(row.main) / 1000.0;
                let k = sp[r].kind.map(|k| ks[k].name.clone()).unwrap_or_default();
                let hh = &hb[r];
                println!("      hand, a tonne of {} ({k}): haul {:.3} tend {:.3} clerk {:.3} judge {:.3} presence {:.3}; the haul: fill {:.3} wheel {:.3} rehandle {:.3} break {:.3} put {:.3} over {:.3} ({:.3} t moved); year's labour {:.3}, plant {:.3}",
                    e.m.goods[row.main].name, sp[r].split[0] / q, sp[r].split[1] / q, sp[r].split[2] / q, sp[r].split[3] / q, sp[r].split[4] / q, hh.fill_h * 1000.0, hh.wheel_h * 1000.0,
                    hh.rehandle_h * 1000.0, hh.break_h * 1000.0, hh.put_h * 1000.0, hh.over_h * 1000.0, hh.moved_t() * 1000.0, ym.rows[r].labour / q, ym.rows[r].plant / q);
            }
        }
        if rows && SHOWN.contains(&y) {
            for (label, g) in [("ore", ore), ("fuel", fuel)] {
                if let Some(r) = v.p.best[g] {
                    let row = &ym.rows[r];
                    println!("      {label} row {}: labour {:.6} plant {:.6}; ins {}; outs {}; sites {}", row.name, row.labour, row.plant,
                        row.ins.iter().map(|i| format!("{} {:.5} at {:.5}", ym.goods[i.0].name, i.1, v.p.p[i.0])).collect::<Vec<_>>().join(", "),
                        row.outs.iter().map(|i| format!("{} {:.5}", ym.goods[i.0].name, i.1)).collect::<Vec<_>>().join(", "),
                        row.sites.iter().map(|i| format!("{} {:.5} at {:.5}", ym.sites[i.0].name, i.1, v.rent.get(i.0).copied().unwrap_or(0.0))).collect::<Vec<_>>().join(", "));
                    // one level down: the parts of each input that weighs more than a twentieth of the price
                    let tot: f64 = parts(&ym, &v.p.p, &v.rent, r, g).iter().map(|x| x.1).sum();
                    for &(i, q) in &row.ins {
                        if i == g || q * v.p.p[i] < 0.05 * tot * (row.out_of(g) - row.in_of(g)) {
                            continue;
                        }
                        if let Some(ri) = v.p.best[i] {
                            println!("        {} ({:.5} h a unit, row {}): {}", ym.goods[i].name, v.p.p[i], ym.rows[ri].name, show_parts(&parts(&ym, &v.p.p, &v.rent, ri, i), 1.0));
                        }
                    }
                }
            }
        }
        let _ = writeln!(csv, "{y},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},\"{}\",\"{}\",{},{},{},{},\"{}\",{}", row_h, lab, pl, split[0], split[1], split[2], split[3], split[4], chain, chain / hv_ore, ins, rent, fp,
            fp / hv_fuel, h200.map(|x| x.0).unwrap_or(f64::NAN), h1200.map(|x| x.0).unwrap_or(f64::NAN), me.get("coal_share_hist").unwrap_or(f64::NAN),
            me.get("energy_hist_gj").unwrap_or(f64::NAN), ore_row, fuel_row, me.get("oil_share_hist").unwrap_or(f64::NAN), me.get("gas_share_hist").unwrap_or(f64::NAN),
            washed, screened, wway, wh);
        carry.after_year(&cx, &ym, v);
    }
    let books = solves.iter().map(|v| v.books.0.max(v.books.1)).fold(0.0, f64::max);
    let unmet: usize = solves.iter().map(|v| v.unmet.len()).sum();
    println!("checks: atoms {:.1e}, books {books:.1e}, unmet goods {unmet}; the command took {:.1} s", history::atoms(&e.m, e.d.el.n()), t.elapsed().as_secs_f64());
    if let Some(dir) = out {
        std::fs::create_dir_all(&dir).ok();
        std::fs::write(dir.join(format!("coal-{tag}.csv")), csv).unwrap();
    }
}
