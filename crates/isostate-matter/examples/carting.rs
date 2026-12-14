//! Carting, pipelines and the journey back (docs/designs/matter-carting.md): what each switch does to the raw
//! goods' hours, to carriage and to the run.
//!
//! cargo run --profile work -p isostate-matter --example carting -- [--out DIR] [--land FILE] [--runs off,carting,back,both]
//!
//! For each of four settings (every switch off; p.era.carting alone; p.era.back alone; both) it builds Earth's
//! menu, prints what carting wrote (the leads by group, the rows carted, the pipelines' numbers, carriage's rows
//! with the journey back), prices the six stand-in steps and runs the history from 1750 to 2050 by decade. It
//! prints, for each: the raw goods' hours a kilogram (stone, clay, iron ore and coal, as the bridge to the
//! game's content reads them, and crude oil and methane) at the 1750 and 1900 steps and by decade in the run;
//! the needs basket's carriage; oil's and gas's share of energy in 1870; the run's time; and the share of the
//! hours carting adds that rests on estimated leads. Pictures of the raw goods' hours by decade go to --out.
//! --land FILE takes the region from a played area (a land-N.bin that `crust_planets --lands` keeps); without
//! it the region is the generic endowment.

use std::collections::BTreeMap;
use std::path::PathBuf;

use isostate_matter::carting;
use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::menu::Menu;
use isostate_matter::principles::{self, Settings};
use isostate_matter::sites_land::Land;
use isostate_matter::worlds::{self, Setup};
use isostate_matter::Data;

/// The raw goods read: (name, how to find the good).
const RAW: [(&str, &str); 6] = [("stone", "limestone"), ("clay", "fireclay and kaolin"), ("iron ore", "ironstone of the coal measures"),
    ("coal", "bituminous coal field"), ("crude oil", "min:crude oil"), ("methane", "min:methane")];

fn raw_good(m: &Menu, d: &Data, k: &str) -> Option<usize> {
    if k.starts_with("min:") {
        return m.good(k);
    }
    principles::shallow_typical(d, k).and_then(|i| m.good(&format!("ore:{i}")))
}

struct Out {
    name: String,
    steps: Vec<(String, Vec<f64>)>,
    decades: Vec<(i32, Vec<f64>)>,
    carriage: Vec<(i32, f64)>,
    oilgas_1870: f64,
    secs: f64,
    estimated: Vec<(i32, f64, f64)>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-carting").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let land: Option<Land> = get("--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let region = match &land {
        Some(l) => format!("played area of seed {}", l.seed),
        None => "the generic endowment".to_string(),
    };
    let runs: Vec<String> = get("--runs").unwrap_or_else(|| "off,carting,back,both".into()).split(',').map(|s| s.to_string()).collect();
    let earth_file = worlds::load(&worlds::dir().join("others").join("earth.toml"));
    println!("region: {region}");
    print_table();
    let mut outs: Vec<Out> = Vec::new();
    for name in &runs {
        let mut s = Settings::default();
        match name.as_str() {
            "off" => {}
            "carting" => s.era.carting = true,
            "back" => s.era.back = true,
            "both" => {
                s.era.carting = true;
                s.era.back = true;
            }
            _ => panic!("--runs takes off, carting, back and both"),
        }
        let e = worlds::setup_with(&earth_file, land.as_ref(), &s);
        println!("\n== {name}: menu {} goods, {} rows", e.m.goods.len(), e.m.rows.len());
        if name != "off" {
            describe(&e);
        }
        outs.push(run(name, &e, &s));
    }
    report(&outs, &region, &out);
}

fn print_table() {
    let t = carting::table();
    println!("\nleads (data/carting.toml), one for each group, written at build time:");
    for l in &t.lead {
        println!("  {:<46} at {:<9} as {:<5} {:>5.1} km  {}", l.name, l.at, l.lead, l.km, l.status);
    }
    println!("empty km for each loaded km (p.era.back): road {:.3} (mineral {:.3}), rail {:.3} (mineral {:.3}), sea {:.3} (mineral {:.3}); a ship's fuel in ballast {:.2} of laden",
        carting::empty_k("road", false), carting::empty_k("road", true), carting::empty_k("rail", false), carting::empty_k("rail", true),
        carting::empty_k("sea", false), carting::empty_k("sea", true), t.ballast.fuel_share);
}

fn describe(e: &Setup) {
    let (m, d) = (&e.m, &e.d);
    let carted = carting::carted(m, d);
    let mut by: BTreeMap<(String, &str), (usize, f64)> = BTreeMap::new();
    for (r, l, q, _) in &carted {
        let x = by.entry((l.name.clone(), m.rows[*r].class)).or_insert((0, 0.0));
        x.0 += 1;
        x.1 = x.1.max(*q);
    }
    for ((g, class), (n, q)) in &by {
        println!("  carted: {g}: {n} {class} rows, up to {q:.4} t-km a unit of the row");
    }
    for k in ["prod:carriage:pipe", "prod:carriage:gas_pipe", "prod:lead:bulk", "prod:lead:ore", "prod:lead:oil"] {
        let Some(g) = m.good(k) else { continue };
        for (r, row) in m.rows.iter().enumerate().filter(|(_, row)| row.main == g) {
            let ins: Vec<String> = row.ins.iter().map(|(i, q)| format!("{} {q:.3e}", m.goods[*i].name)).collect();
            println!("  {k} row {r} ({}): {}; {:.3e} h a unit", row.name, ins.join(", "), row.hours());
        }
    }
    let rho = carting::gas_density(d);
    let p = &carting::table().pipe;
    for (what, rho, mu, v) in [("oil", p.oil.density_kg_m3, p.oil.viscosity_pa_s, p.oil.velocity_m_s), ("gas", rho, p.gas.viscosity_pa_s, p.gas.velocity_m_s)] {
        let (mj, t) = carting::pipe_line(rho, mu, v);
        println!("  pipe for {what}: {rho:.1} kg/m3 at {v} m/s, Re {:.0}, f {:.4}: {mj:.3} MJ of work a t-km, {:.2e} t a year", rho * v * p.diameter_m / mu,
            carting::friction(rho * v * p.diameter_m / mu), t);
    }
}

fn run(name: &str, e: &Setup, s: &Settings) -> Out {
    let (m, d) = (&e.m, &e.d);
    let goods: Vec<Option<usize>> = RAW.iter().map(|(_, k)| raw_good(m, d, k)).collect();
    let at = |p: &[f64]| goods.iter().map(|g| g.map(|g| p[g]).unwrap_or(f64::NAN)).collect::<Vec<f64>>();
    let steps: Vec<(String, Vec<f64>)> = principles::steps().into_iter().filter(|c| c.name == "1750" || c.name == "1900").map(|c| {
        let p = principles::prices(m, s, &c);
        (c.name.clone(), at(&p.p))
    }).collect();
    let opts = Opts { era: s.era.clone(), ..Opts::default() };
    let t = std::time::Instant::now();
    let solves = history::run_with(m, &e.top, d, &e.pr, &opts);
    let secs = t.elapsed().as_secs_f64();
    let decades = solves.iter().map(|v| (v.year, at(&v.p.p))).collect();
    let carriage = solves.iter().map(|v| (v.year, history::need_hours(m, &e.top, &v.p, v.year).iter().find(|x| x.0 == "carriage").map(|x| x.1).unwrap_or(f64::NAN))).collect();
    let oilgas_1870 = solves.iter().find(|v| v.year == 1870).map(|v| {
        let en = history::energy_by_source(m, &v.p, &v.x);
        let tot: f64 = en.values().sum();
        (en.get("oil").copied().unwrap_or(0.0) + en.get("gas").copied().unwrap_or(0.0)) / tot.max(1e-300)
    }).unwrap_or(f64::NAN);
    let estimated = solves.iter().map(|v| estimated_share(m, d, v)).collect();
    if s.era.back {
        // the back-loads by sea are estimated, by road and rail read: the share of carriage's own hours at sea
        let goods: Vec<(&str, Option<usize>)> = ["road", "rail", "sea"].iter().map(|k| (*k, m.good(&format!("prod:carriage:{k}")))).collect();
        let shares: Vec<String> = solves.iter().filter(|v| v.year % 50 == 0).map(|v| {
            let mut by = [0.0f64; 3];
            for (r, row) in m.rows.iter().enumerate() {
                if let Some(i) = goods.iter().position(|g| g.1 == Some(row.main)) {
                    by[i] += v.x[r] * row.hours();
                }
            }
            format!("{} {:.3}", v.year, by[2] / (by[0] + by[1] + by[2]).max(1e-300))
        }).collect();
        println!("  {name}: the share of carriage's own hours at sea, whose back-load is estimated: {}", shares.join(", "));
    }
    for v in solves.iter().filter(|v| [1750, 1790, 1800, 1850, 1870, 1900, 1950, 2000].contains(&v.year)) {
        let ch: Vec<String> = ["prod:lead:bulk", "prod:lead:ore", "prod:lead:oil", "prod:carriage:road", "prod:carriage:rail", "prod:carriage:sea"].iter()
            .filter(|k| m.good(k).is_some()).map(|k| format!("{} = {}", &k[5..], history::chosen(m, &v.p, k))).collect();
        println!("  {} chosen: {}", v.year, ch.join("; "));
    }
    println!("  {name}: the run in {secs:.1} s of wall time");
    Out { name: name.into(), steps, decades, carriage, oilgas_1870, secs, estimated }
}

/// Of the hours the year's leads take (each carted row's activity x its tonne-km x the lead's price), the
/// share on leads marked estimated, and the total, hours a head. The pipelines count as estimated, since
/// most of their numbers are.
fn estimated_share(m: &Menu, d: &Data, v: &Solve) -> (i32, f64, f64) {
    let (mut est, mut all) = (0.0, 0.0);
    for (r, l, q, g) in carting::carted(m, d) {
        let h = v.x[r] * q * v.p.p[g];
        if !h.is_finite() || h <= 0.0 {
            continue;
        }
        all += h;
        if l.status != "read" || l.lead == "gas" || l.lead == "oil" {
            est += h;
        }
    }
    (v.year, if all > 0.0 { est / all } else { f64::NAN }, all / history::people(v.year))
}

fn report(outs: &[Out], region: &str, dir: &std::path::Path) {
    let names: Vec<&str> = RAW.iter().map(|x| x.0).collect();
    println!("\n== the raw goods' hours a kilogram ({region}; a kilogram of matter stands for the game's tonne); the steps are principles::prices at the stand-in steps");
    for (i, n) in names.iter().enumerate() {
        let row: Vec<String> = outs.iter().map(|o| {
            let s: Vec<String> = o.steps.iter().map(|(y, v)| format!("{y} {:.4e}", v[i])).collect();
            format!("{}: {}", o.name, s.join(", "))
        }).collect();
        println!("  {n:<10} {}", row.join(" | "));
    }
    println!("\nby decade in the run (hours a kg):");
    print!("  year ");
    for n in &names {
        for o in outs {
            print!(" {:>12}", format!("{}:{}", &n[..n.len().min(5)], &o.name[..o.name.len().min(4)]));
        }
    }
    println!();
    for (k, (y, _)) in outs[0].decades.iter().enumerate() {
        print!("  {y} ");
        for i in 0..names.len() {
            for o in outs {
                print!(" {:>12.4e}", o.decades[k].1[i]);
            }
        }
        println!();
    }
    println!("\nthe needs basket's carriage, hours a head a year:");
    for (k, (y, _)) in outs[0].carriage.iter().enumerate() {
        if y % 50 == 0 {
            let s: Vec<String> = outs.iter().map(|o| format!("{} {:.3}", o.name, o.carriage[k].1)).collect();
            println!("  {y}: {}", s.join(", "));
        }
    }
    println!("\noil's and gas's share of energy in 1870 ({region}):");
    for o in outs {
        println!("  {}: {:.4}", o.name, o.oilgas_1870);
    }
    println!("\nthe history run's time (wall, this machine shared):");
    for o in outs {
        println!("  {}: {:.1} s", o.name, o.secs);
    }
    println!("\nthe share of the leads' hours resting on estimated leads (and the leads' hours a head a year):");
    for o in outs.iter().filter(|o| o.estimated.iter().any(|e| e.1.is_finite())) {
        let s: Vec<String> = o.estimated.iter().filter(|e| e.0 % 50 == 0).map(|e| format!("{} {:.3} ({:.4} h)", e.0, e.1, e.2)).collect();
        println!("  {}: {}", o.name, s.join(", "));
    }
    // pictures: each raw good's hours by decade under each setting, and each setting's ratio to off
    for (i, n) in names.iter().enumerate() {
        let series: Vec<(String, Vec<(f64, f64)>)> = outs.iter().map(|o| (o.name.clone(), o.decades.iter().map(|(y, v)| (*y as f64, v[i])).collect())).collect();
        let path = dir.join(format!("carting-{}.png", n.replace(' ', "-")));
        history::lines(&path, &format!("{n}: hours a kg, by decade ({region})"), "year", "hours a kg", &series, false, true,
            "off: at the face; carting: at the works or the water; back: carriage paying its way home; both");
    }
    if let Some(off) = outs.iter().find(|o| o.name == "off") {
        let mut series = Vec::new();
        for o in outs.iter().filter(|o| o.name != "off") {
            for (i, n) in names.iter().enumerate().take(4) {
                series.push((format!("{n}, {}", o.name), o.decades.iter().zip(&off.decades).map(|((y, v), (_, b))| (*y as f64, v[i] / b[i])).collect()));
            }
        }
        let path = dir.join("carting-ratio.png");
        history::lines(&path, &format!("the raw goods' hours over the same with every switch off ({region})"), "year", "ratio", &series, false, false,
            "1 is the face's price; above it, what carting and the journey back add (iron ore and coal lie on one line)");
        let later: Vec<(String, Vec<(f64, f64)>)> = series.iter().map(|(n, s)| (n.clone(), s.iter().copied().filter(|p| p.0 >= 1800.0).collect())).collect();
        let path = dir.join("carting-ratio-1800.png");
        history::lines(&path, &format!("the same from 1800, once the wagons run ({region})"), "year", "ratio", &later, false, false,
            "1 is the face's price (iron ore and coal lie on one line)");
    }
    println!("\npictures: carting-*.png in {}", dir.display());
}
