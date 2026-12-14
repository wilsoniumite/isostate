//! Work has a place (docs/designs/matter-draught.md): the history run on the generic endowment with every switch
//! off, and where its draught and its power went.
//!
//! cargo run --profile work -p isostate-matter --example draught -- [--out DIR]
//!
//! At 1750, 1800, 1850, 1900, 1950 and 2000 it prints, MJ a head:
//! - draught (work given by what walks or rides along) by its maker and by the rows that take it;
//! - power at a shaft (`work`) by its maker and by the rows that take it;
//! - the work engines that move make aboard: steam aboard and the internal combustion engine's (prod:work:ic),
//!   by maker and by use;
//! - the farmland that feeds draught animals (the horse in harness's and the horse gin's own land: oats and
//!   meadow), as a share of the farmland the run uses.
//! Then the decade the tractor's work in the field overtakes the horse's draught, and the rulers beside it (never
//! targets). With --out DIR it writes draught.csv (by decade) and draught-makers.png (draught and power by maker,
//! 1750 to 2050, two stacked areas).

use std::collections::BTreeMap;
use std::path::PathBuf;

use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::picture::{palette, Image};
use isostate_matter::worlds;
use isostate_matter::{rulers, Menu};

const YEARS: [i32; 6] = [1750, 1800, 1850, 1900, 1950, 2000];

/// One decade, MJ a head unless said.
#[derive(Default)]
struct Year {
    year: i32,
    /// for each of the four goods (draught, work, steam aboard, prod:work:ic): makers and users
    made: BTreeMap<&'static str, BTreeMap<String, f64>>,
    taken: BTreeMap<&'static str, BTreeMap<String, f64>>,
    /// ha: fed to draught animals (the horse in harness, the gin), and all farmland used
    fodder_ha: f64,
    gin_ha: f64,
    farm_ha: f64,
    /// MJ a head: the horse's draught, and the tractor's own work in the field
    horse: f64,
    tractor: f64,
    /// the horse's draught taken in the field
    horse_field: f64,
    muscle_share: f64,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    let t0 = std::time::Instant::now();
    let e = worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None);
    println!("the generic endowment, every switch off: menu {} goods, {} rows, built in {:.1} s", e.m.goods.len(), e.m.rows.len(), t0.elapsed().as_secs_f64());
    let m = &e.m;
    let goods: [(&'static str, &str); 4] = [("draught", "draught"), ("power at a shaft", "work"), ("steam aboard", "steam_aboard"), ("internal combustion", "prod:work:ic")];
    println!("\nthe makers in the menu:");
    for (label, k) in goods {
        let g = m.good(k).unwrap_or_else(|| panic!("no good {k}"));
        let makers: Vec<String> = m.rows.iter().filter(|r| r.out_of(g) > 0.0).map(|r| format!("{} [{}]", r.name, r.class)).collect();
        println!("  {label} ({k}): {} makers: {}", makers.len(), makers.join("; "));
    }
    let t = std::time::Instant::now();
    let run = history::run(m, &e.top, &Opts::default());
    println!("\nthe run: {} decades in {:.1} s of wall time, {} rounds", run.len(), t.elapsed().as_secs_f64(), run.iter().map(|s| s.rounds).sum::<usize>());
    let years: Vec<Year> = run.iter().map(|s| year(m, s, &goods)).collect();

    println!("\n== by decade, MJ a head: draught by maker | the tractor's own work in the field | power at a shaft | land fed to draught animals");
    println!(" year |  man's  horse's  traction | tractor | power  of it: wheel  windmill  engines  motor  horse gin  man | fodder ha a head  share of farmland");
    for y in &years {
        let d = &y.made["draught"];
        let w = &y.made["power at a shaft"];
        let g = |m: &BTreeMap<String, f64>, k: &str| m.get(k).copied().unwrap_or(0.0);
        let sum_if = |m: &BTreeMap<String, f64>, f: &dyn Fn(&str) -> bool| m.iter().filter(|(k, _)| f(k)).map(|x| x.1).sum::<f64>();
        println!(" {} | {:>6.1} {:>7.1} {:>8.1} | {:>7.1} | {:>5.1}  {:>12.1} {:>9.1} {:>8.1} {:>6.1} {:>9.1} {:>4.1} | {:>8.4} {:>8.3}", y.year, g(d, "a man's draught"), g(d, "a horse's draught"),
            g(d, "a traction engine's draught"), y.tractor, w.values().sum::<f64>(), sum_if(w, &|k| k.contains("water")), sum_if(w, &|k| k.contains("wind")),
            sum_if(w, &|k| k.contains("engine") || k.contains("turbine") && !k.contains("water") && !k.contains("wind")), g(w, "a motor"), g(w, "a horse's work"),
            g(w, "a man's work"), (y.fodder_ha + y.gin_ha) / history::people(y.year), (y.fodder_ha + y.gin_ha) / y.farm_ha.max(1e-300));
    }

    for &yr in &YEARS {
        let y = &years[history::decades().iter().position(|&d| d == yr).unwrap()];
        println!("\n================ {yr}: {:.0} people", history::people(yr));
        for (label, _) in goods {
            let tot: f64 = y.made[label].values().sum();
            println!("  {label}: {tot:.2} MJ a head");
            print_map("    made by", &y.made[label], tot);
            print_map("    taken by", &y.taken[label], y.taken[label].values().sum());
        }
        println!("  farmland: {:.0} ha used in all, {:.4} ha a head; fed to draught animals {:.0} ha (the horse in harness {:.0}, the gin {:.0}), a share {:.3}",
            y.farm_ha, y.farm_ha / history::people(yr), y.fodder_ha + y.gin_ha, y.fodder_ha, y.gin_ha, (y.fodder_ha + y.gin_ha) / y.farm_ha.max(1e-300));
        println!("  muscle's share of energy (history::energy_by_source): {:.4}", y.muscle_share);
    }

    // the tractor overtakes the horse
    let over = years.iter().find(|y| y.tractor > y.horse && y.horse + y.tractor > 0.0).map(|y| y.year);
    let over_field = years.iter().find(|y| y.tractor > y.horse_field && y.horse_field + y.tractor > 0.0).map(|y| y.year);
    println!("\n== the tractor and the horse");
    println!("  the first decade the tractor's own work in the field exceeds the horse's draught (every use): {}", over.map(|y| y.to_string()).unwrap_or("never".into()));
    println!("  ... exceeds the horse's draught taken in the field: {}", over_field.map(|y| y.to_string()).unwrap_or("never".into()));
    for y in years.iter().filter(|y| y.year >= 1850 && y.year <= 1970) {
        println!("    {}: horse {:.1} (in the field {:.1}), tractor {:.1}, traction engine {:.1} MJ a head", y.year, y.horse, y.horse_field, y.tractor,
            y.made["draught"].get("a traction engine's draught").copied().unwrap_or(0.0));
    }

    // the rulers, never targets
    println!("\n== rulers (never targets)");
    let rt = rulers::table();
    if let Some(r) = rt.ruler("muscle_share_ew_1870") {
        let j = history::decades().iter().position(|&d| d == 1870).unwrap();
        for (yr, v) in r.points() {
            println!("  {} ({}): {} {v:.4}; matter {:.4} at {}", r.name, r.region, yr, years[j].muscle_share, years[j].year);
        }
        println!("    its difference: {}", r.difference);
    }
    let dt = isostate_matter::draught::table();
    for r in &dt.ruler {
        println!("  {} ({}): {}", r.name, r.source, r.says);
    }
    for &yr in &[1800, 1850, 1900, 1910, 1920] {
        let j = history::decades().iter().position(|&d| d == yr).unwrap();
        let y = &years[j];
        println!("    matter {yr}: land fed to draught animals {:.3} of the farmland used; {:.3} ha a horse-year of draught ({:.0} MJ of draught a horse-year)", (y.fodder_ha + y.gin_ha) / y.farm_ha.max(1e-300),
            y.fodder_ha / (y.horse * history::people(yr) / horse_year_mj()).max(1e-300), horse_year_mj());
    }

    if let Some(dir) = out {
        std::fs::create_dir_all(&dir).ok();
        let mut csv = String::from("year,man_draught,horse_draught,traction_draught,tractor_ic_field,power,power_water,power_wind,power_engines,power_motor,power_gin,power_man,steam_aboard,ic,fodder_ha,gin_ha,farm_ha,muscle_share\n");
        for y in &years {
            let d = &y.made["draught"];
            let w = &y.made["power at a shaft"];
            let g = |m: &BTreeMap<String, f64>, k: &str| m.get(k).copied().unwrap_or(0.0);
            let sum_if = |m: &BTreeMap<String, f64>, f: &dyn Fn(&str) -> bool| m.iter().filter(|(k, _)| f(k)).map(|x| x.1).sum::<f64>();
            csv += &format!("{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.1},{:.1},{:.1},{:.5}\n", y.year, g(d, "a man's draught"), g(d, "a horse's draught"),
                g(d, "a traction engine's draught"), y.tractor, w.values().sum::<f64>(), sum_if(w, &|k| k.contains("water")), sum_if(w, &|k| k.contains("wind")),
                sum_if(w, &|k| k.contains("engine") || k.contains("turbine") && !k.contains("water") && !k.contains("wind")), g(w, "a motor"), g(w, "a horse's work"),
                g(w, "a man's work"), y.made["steam aboard"].values().sum::<f64>(), y.made["internal combustion"].values().sum::<f64>(), y.fodder_ha, y.gin_ha, y.farm_ha, y.muscle_share);
        }
        std::fs::write(dir.join("draught.csv"), csv).ok();
        picture(&dir.join("draught-makers.png"), &years);
        println!("\nwrote draught.csv and draught-makers.png in {}", dir.display());
    }
}

/// A horse's draught a year, MJ: Rankine's 2.1 MJ an hour over the 1,020 hours Bulletin 560's horses worked.
fn horse_year_mj() -> f64 {
    let t = isostate_matter::draught::table();
    t.horse_draught.mj_an_hour() * t.keep.hours_worked_a_year
}

fn print_map(head: &str, m: &BTreeMap<String, f64>, tot: f64) {
    let mut v: Vec<(&String, &f64)> = m.iter().filter(|x| *x.1 > 1e-9).collect();
    v.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());
    if v.is_empty() {
        println!("{head}: nothing");
        return;
    }
    let s: Vec<String> = v.iter().take(12).map(|(k, q)| format!("{k} {:.2} ({:.0}%)", q, 100.0 * **q / tot.max(1e-300))).collect();
    let more = if v.len() > 12 { format!("; and {} more, {:.2}", v.len() - 12, v[12..].iter().map(|x| x.1).sum::<f64>()) } else { String::new() };
    println!("{head}: {}{more}", s.join("; "));
}

/// The use a row stands for: crops by method, carriage by mode, earth by method, else its class and name.
fn use_of(class: &str, name: &str) -> String {
    match class {
        "crop" => format!("crops by {}", name.split(" by ").nth(1).unwrap_or("?")),
        "carriage" => format!("carriage: {}", name.split(',').next().unwrap_or(name).split(" on ").next().unwrap_or(name)),
        "earthworks" | "embankment" | "cutting" | "tunnel" => format!("{class}: {}", name.split(',').next().unwrap_or(name)),
        "engine" => format!("engines: {}", name.split(" of ").next().unwrap_or(name)),
        _ => format!("{class}: {name}"),
    }
}

fn year(m: &Menu, s: &Solve, goods: &[(&'static str, &str); 4]) -> Year {
    let n = history::people(s.year);
    let x = &s.x;
    let mut y = Year { year: s.year, ..Year::default() };
    for &(label, k) in goods {
        let g = m.good(k).unwrap();
        let (mut made, mut taken) = (BTreeMap::new(), BTreeMap::new());
        for (r, row) in m.rows.iter().enumerate() {
            if x[r] <= 0.0 {
                continue;
            }
            let o = row.out_of(g) * x[r] / n;
            if o > 0.0 {
                let key = if row.class == "engine" && k == "prod:work:ic" { use_of(row.class, &row.name) } else { row.name.clone() };
                *made.entry(key).or_insert(0.0) += o;
            }
            let i = row.in_of(g) * x[r] / n;
            if i > 0.0 {
                *taken.entry(use_of(row.class, &row.name)).or_insert(0.0) += i;
            }
        }
        y.made.insert(label, made);
        y.taken.insert(label, taken);
    }
    // the tractor's own work in the field, and the horse's draught (all of it, and its share taken in the field)
    let ic = m.good("prod:work:ic").unwrap();
    let dr = m.good("draught").unwrap();
    y.tractor = m.rows.iter().enumerate().filter(|(_, r)| r.class == "crop").map(|(i, r)| r.in_of(ic) * x[i] / n).sum();
    y.horse = y.made["draught"].get("a horse's draught").copied().unwrap_or(0.0);
    let all_dr: f64 = y.made["draught"].values().sum();
    let field_dr: f64 = m.rows.iter().enumerate().filter(|(_, r)| r.class == "crop").map(|(i, r)| r.in_of(dr) * x[i] / n).sum();
    y.horse_field = if all_dr > 0.0 { field_dr * y.horse / all_dr } else { 0.0 };
    // land: the horses' own farmland (oats and meadow)
    let farm = m.site_index.get("farmland").copied();
    let site_ha = |row: &isostate_matter::Row| row.sites.iter().filter(|s| Some(s.0) == farm).map(|s| s.1).sum::<f64>();
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 {
            continue;
        }
        if row.name == "a horse's draught" {
            y.fodder_ha += site_ha(row) * x[r];
        }
        if row.name == "a horse's work" {
            y.gin_ha += site_ha(row) * x[r];
        }
    }
    y.farm_ha = farm.map(|f| s.used[f]).unwrap_or(0.0);
    let en = history::energy_by_source(m, &s.p, x);
    y.muscle_share = en.get("muscle").copied().unwrap_or(0.0) / en.values().sum::<f64>().max(1e-300);
    y
}

/// Draught and power at a shaft by maker, 1750 to 2050: two stacked areas, one scale each.
fn picture(path: &std::path::Path, years: &[Year]) {
    let (w, h) = (1400usize, 660usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, "Draught and power at a shaft by maker, MJ a head a year, the generic endowment, every switch off", 2, [0, 0, 0]);
    img.text(10, 34, "Draught: work given by what walks or rides along (the plough, the cart, earth carried). The tractor's own engine is shown beside it. Power: work at a shaft, for what stands.", 1, [90, 90, 90]);
    let g = |m: &BTreeMap<String, f64>, f: &dyn Fn(&str) -> bool| m.iter().filter(|(k, _)| f(k)).map(|x| x.1).sum::<f64>();
    let d_series: Vec<(&str, Box<dyn Fn(&Year) -> f64>)> = vec![
        ("a man", Box::new(|y: &Year| y.made["draught"].get("a man's draught").copied().unwrap_or(0.0))),
        ("a horse", Box::new(|y: &Year| y.horse)),
        ("a traction engine", Box::new(|y: &Year| y.made["draught"].get("a traction engine's draught").copied().unwrap_or(0.0))),
        ("the tractor's own engine", Box::new(|y: &Year| y.tractor)),
    ];
    let p_series: Vec<(&str, Box<dyn Fn(&Year) -> f64>)> = vec![
        ("a man", Box::new(move |y: &Year| g(&y.made["power at a shaft"], &|k| k == "a man's work"))),
        ("a horse gin", Box::new(move |y: &Year| g(&y.made["power at a shaft"], &|k| k == "a horse's work"))),
        ("water", Box::new(move |y: &Year| g(&y.made["power at a shaft"], &|k| k.contains("water")))),
        ("wind", Box::new(move |y: &Year| g(&y.made["power at a shaft"], &|k| k.contains("wind")))),
        ("steam engines", Box::new(move |y: &Year| g(&y.made["power at a shaft"], &|k| (k.contains("engine") || k.contains("turbine")) && !k.contains("water") && !k.contains("wind")))),
        ("a motor", Box::new(move |y: &Year| g(&y.made["power at a shaft"], &|k| k == "a motor"))),
    ];
    let (t, pw, ph) = (80i64, 560i64, 480i64);
    for (pi, (title, series)) in [("draught, by maker", &d_series), ("power at a shaft, by maker", &p_series)].iter().enumerate() {
        let x0 = 70 + pi as i64 * (pw + 110);
        let top = years.iter().map(|y| series.iter().map(|s| s.1(y).max(0.0)).sum::<f64>()).fold(0.0f64, f64::max);
        let step = nice(top / 5.0);
        let ymax = (step * 5.0).max(1.0);
        img.text(x0 as usize, (t - 20) as usize, title, 2, [0, 0, 0]);
        let colw = pw as f64 / years.len() as f64;
        for (j, y) in years.iter().enumerate() {
            let mut acc = 0.0;
            let a = x0 + (j as f64 * colw) as i64 + 1;
            let b = x0 + ((j + 1) as f64 * colw) as i64 - 1;
            for (si, s) in series.iter().enumerate() {
                let q = s.1(y).max(0.0);
                if q <= 0.0 {
                    continue;
                }
                let y1 = t + ph - (acc / ymax * ph as f64) as i64;
                let y0 = t + ph - ((acc + q) / ymax * ph as f64) as i64;
                img.rect(a, y0, b, y1, palette(si));
                acc += q;
            }
            if y.year % 50 == 0 {
                img.text(a as usize, (t + ph + 8) as usize, &y.year.to_string(), 1, [0, 0, 0]);
            }
        }
        img.frame(x0, t, x0 + pw, t + ph, [0, 0, 0]);
        for k in 0..=5 {
            let yy = t + ph - (k as f64 / 5.0 * ph as f64) as i64;
            img.line(x0 - 5, yy, x0, yy, [0, 0, 0]);
            img.text((x0 - 50).max(0) as usize, (yy - 4) as usize, &format!("{:.0}", ymax * k as f64 / 5.0), 1, [0, 0, 0]);
        }
        for (si, s) in series.iter().enumerate() {
            let ly = t + 8 + 18 * si as i64;
            img.rect(x0 + 10, ly, x0 + 28, ly + 10, palette(si));
            img.text((x0 + 34) as usize, (ly + 1) as usize, s.0, 1, [0, 0, 0]);
        }
    }
    img.text(70, (t + ph + 28) as usize, "MJ a head a year; each column a decade, 1750 to 2050", 1, [90, 90, 90]);
    img.save(path).ok();
}

/// A round step for an axis: 1, 2 or 5 times a power of ten, at least the value.
fn nice(v: f64) -> f64 {
    if v <= 0.0 {
        return 1.0;
    }
    let p = 10f64.powf(v.log10().floor());
    for k in [1.0, 2.0, 5.0, 10.0] {
        if k * p >= v {
            return k * p;
        }
    }
    10.0 * p
}
