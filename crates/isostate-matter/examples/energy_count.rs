//! Matter's energy counted as history counts it (docs/designs/matter-energy-count.md): the history run's decades, each with
//! matter's own energy a head (heat at first conversion, muscle's work), the fuel burnt row by row at its heating value, the
//! fuel taken as a material and lost in conversion, and energy as history counts it (the primary fuels drawn, food and fodder,
//! water and wind at their input, primary electricity), beside `energy_gj_ew`'s points.
//!
//!   cargo run --profile work -p isostate-matter --example energy_count -- [--set p.era.NAME=1 ...] [--land FILE] [--out DIR]
//!
//! Without `--land` the region is the generic endowment over 40,000 km2; `--land FILE` takes one played area of stage 2s (a
//! land-N.bin that `crust_planets --lands DIR` keeps). It prints, too, every kind of row that takes a fuel and how it is
//! counted, and the heating values the lamps and the engines write for themselves beside the one the count uses. `--out`
//! gets `energy-count.csv` and a picture of energy a head by decade.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use isostate_matter::history::{self, Opts};
use isostate_matter::principles::Settings;
use isostate_matter::rulers;
use isostate_matter::sites_land::Land;
use isostate_matter::worlds;

fn take(args: &mut Vec<String>, key: &str) -> Option<String> {
    let i = args.iter().position(|a| a == key)?;
    let v = args.remove(i + 1);
    args.remove(i);
    Some(v)
}

fn gj(x: f64, n: f64) -> String {
    format!("{:.2}", x / n / 1000.0)
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let land: Option<Land> = take(&mut args, "--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let out = PathBuf::from(take(&mut args, "--out").unwrap_or_else(|| std::env::temp_dir().join("matter-energy-count").to_string_lossy().into_owned()));
    let (_, s, rest) = Settings::from_args(&args);
    if !rest.is_empty() {
        panic!("not understood: {rest:?}");
    }
    std::fs::create_dir_all(&out).ok();
    let e = worlds::setup_with(&worlds::load(&worlds::dir().join("others").join("earth.toml")), land.as_ref(), &s);
    let m = &e.m;
    let region = match &land {
        Some(l) => format!("played area of seed {}", l.seed),
        None => "the generic endowment (40,000 km2)".into(),
    };
    let on: Vec<&str> = [("hand", s.era.hand), ("tasks", s.era.tasks), ("plant", s.era.plant), ("carting", s.era.carting), ("back", s.era.back), ("reach", s.era.reach),
        ("drilling", s.era.drilling)].iter().filter(|x| x.1).map(|x| x.0).collect();
    println!("energy as history counts it; region {region}; switches on: {}", if on.is_empty() { "none".to_string() } else { on.join(", ") });

    // ------------------------------------------------------------------ how each row that takes a fuel is counted
    let fuel = history::fuel_goods(m);
    let primary = history::primary_fuels(&e.d, m);
    let keys = history::good_keys(m);
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for (r, row) in m.rows.iter().enumerate() {
        if !row.ins.iter().any(|i| fuel[i.0] || primary[i.0]) {
            continue;
        }
        let makes = row.outs.iter().any(|o| fuel[o.0] || primary[o.0]);
        let how = match history::burner(m, r, &keys[row.main]) {
            Some(k) => format!("burnt: {k}"),
            None if makes || row.class == "fuel" => "converted into another fuel".to_string(),
            None => match history::material_use(row.class, &keys[row.main]) {
                Some(u) => format!("material: {u}"),
                None => format!("NAMED BY NO LIST (class {})", row.class),
            },
        };
        *kinds.entry(format!("{how} (class {})", row.class)).or_insert(0) += 1;
    }
    println!("\n== every row that takes a fuel, by how it is counted (rows on the menu as built)");
    for (k, n) in &kinds {
        println!("  {n:>5}  {k}");
    }
    println!("\n== heating values, MJ a kg: the one the count uses (energy::burn's, as the furnaces reckon it) beside what a row writes for itself");
    for (name, key, own) in [("tallow candle", "nat:tallow", 38.0), ("beeswax candle", "nat:beeswax", 39.0), ("paraffin wax candle", "cpd:C30H62", 43.0),
        ("whale oil lamps", "nat:whale_oil", 39.0), ("paraffin lamp", "cpd:C12H26", 43.0), ("gas flame and mantle", "cpd:CH4", 50.0), ("petrol engine", "cpd:C8H18", 44.0),
        ("diesel engine", "cpd:C16H34", 44.0)]
    {
        if let Some(g) = m.good(key) {
            let h = history::heating_value(&e.d, m, g);
            println!("  {name:<22} {key:<14} the count {h:>6.2}, the row's own {own:>5.1}: {:+.1} per cent", (own / h - 1.0) * 100.0);
        }
    }

    // ------------------------------------------------------------------ the run
    let opts = Opts { era: s.era.clone(), ..Opts::default() };
    let solves = history::run_with(m, &e.top, &e.d, &e.pr, &opts);
    let ruler = rulers::table().ruler("energy_gj_ew").cloned();
    let mut csv = String::from("year,matter_gj,hist_gj,drawn_gj,burnt_gj,material_gj,lost_in_conversion_gj,left_gj,hay_kg,coal,wood_and_peat,oil,gas,food,fodder,water,wind,primary_electricity\n");
    println!("\n== energy a head by decade, GJ: matter's own (heat at first conversion, muscle's work), the fuel burnt, taken as a material and lost in conversion,");
    println!("   and as history counts it (the primary fuels drawn, food, fodder, water, wind, primary electricity), beside energy_gj_ew's points");
    println!("  {:>4} {:>7} {:>8} {:>6} {:>6} {:>6} {:>6} {:>6} {:>5}  {}", "year", "matter", "history", "drawn", "burnt", "matl", "lost", "left", "hay", "as history counts it, by carrier, GJ a head");
    let (mut s_own, mut s_hist): (Vec<(f64, f64)>, Vec<(f64, f64)>) = (Vec::new(), Vec::new());
    let mut kind_rows: Vec<String> = Vec::new();
    for v in &solves {
        let n = history::people(v.year);
        let me = rulers::measures(&e, v);
        let h = history::energy_as_history(m, &e.d, &v.p, &v.x);
        let f = &h.fuel;
        let parts: Vec<String> = h.parts.iter().filter(|x| *x.1 / n / 1000.0 >= 0.005).map(|(k, x)| format!("{k} {}", gj(*x, n))).collect();
        println!("  {:>4} {:>7.2} {:>8} {:>6} {:>6} {:>6} {:>6} {:>6} {:>5.0}  {}", v.year, me.energy_gj, gj(h.total(), n), gj(f.drawn_total(), n), gj(f.burnt_total(), n),
            gj(f.material_total(), n), gj(f.lost_in_conversion(), n), gj(f.left, n), h.hay_kg / n, parts.join(", "));
        let p = |k: &str| h.parts.get(k).copied().unwrap_or(0.0) / n / 1000.0;
        let _ = writeln!(csv, "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}", v.year, me.energy_gj, h.total() / n / 1000.0, f.drawn_total() / n / 1000.0,
            f.burnt_total() / n / 1000.0, f.material_total() / n / 1000.0, f.lost_in_conversion() / n / 1000.0, f.left / n / 1000.0, h.hay_kg / n, p("coal"),
            p("wood and peat"), p("oil"), p("gas"), p("food"), p("fodder"), p("water"), p("wind"), p("primary electricity"));
        s_own.push((v.year as f64, me.energy_gj));
        s_hist.push((v.year as f64, h.total() / n / 1000.0));
        if f.unnamed > 0.0 {
            println!("       ! {} GJ a head taken by rows no list names", gj(f.unnamed, n));
        }
        if [1750, 1800, 1850, 1900, 1950, 2000].contains(&v.year) {
            let by_kind: Vec<String> = f.burnt_by_kind.iter().map(|(k, x)| format!("{k} {}", gj(*x, n))).collect();
            let by_src: Vec<String> = f.burnt.iter().map(|(k, x)| format!("{k} {}", gj(*x, n))).collect();
            let mut mat: Vec<(&String, &f64)> = f.material.iter().collect();
            mat.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());
            let mat: Vec<String> = mat.iter().take(4).map(|(k, x)| format!("{k} {}", gj(**x, n))).collect();
            kind_rows.push(format!("  {}: burnt by kind of row: {}; by source: {}\n        taken as a material, the most: {}", v.year, by_kind.join(", "), by_src.join(", "), mat.join("; ")));
        }
    }
    println!("\n== fuel burnt by kind of row and by source, and fuel taken as a material, GJ a head");
    for k in &kind_rows {
        println!("{k}");
    }
    if let Some(r) = &ruler {
        let pts: Vec<String> = r.points().iter().map(|(y, x)| {
            let j = rulers::nearest(&solves.iter().map(|v| v.year).collect::<Vec<_>>(), *y);
            format!("{y} {x:.1} (as history counts it {})", j.map(|j| format!("{:.2}", s_hist[j].1)).unwrap_or("-".into()))
        }).collect();
        println!("\n== energy_gj_ew's points (England and Wales), GJ a head: {}", pts.join("; "));
    }
    std::fs::write(out.join("energy-count.csv"), csv).ok();
    let mut series = vec![("matter's own (heat at first conversion)".to_string(), s_own), ("matter as history counts it".to_string(), s_hist)];
    if let Some(r) = &ruler {
        series.push(("history: energy_gj_ew (England and Wales)".to_string(), r.points().iter().map(|(y, x)| (*y as f64, *x)).collect()));
    }
    history::lines(&out.join("energy-count.png"), &format!("Energy a head, GJ a year: {region}, switches on: {}", if on.is_empty() { "none".to_string() } else { on.join(", ") }),
        "year", "GJ a head a year", &series, false, true, "a ruler, never a target");
    println!("\nfiles in {}", out.display());
}
