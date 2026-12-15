//! The one measuring command of matter's route: matter beside every read ruler of history
//! (data/rulers.toml, src/rulers.rs; docs/designs/matter-rulers.md), with the ratio of matter's figure
//! to history's, region by region.
//!
//! cargo run --profile work -p isostate-matter --example rulers -- [--set p.NAME=V ...] [--world FILE] [--land FILE] [--out DIR]
//!
//! Quantities (metals, energy a head, the energy mix) are matter's by decade, from the history run of
//! 1750 to 2050. Coal's hours a tonne are matter's by decade from the run's prices (rents in), both as
//! the chosen row's own hours and as the whole chain's, and at the six steps from `principles::prices`.
//! A ruler's year is set beside the nearest decade.
//!
//! `--set p.NAME=V` are read by `Settings::from_args` and reach the menu. `--world FILE` is a world file
//! as `worlds::load` reads it (`data/worlds/others/earth.toml` by default), taken out of the arguments
//! before `from_args`, which reads `--world` as a file of the world's constants; the other `--set`
//! (gravity and the rest) are those constants. `--land FILE` takes the region from one played area of
//! stage 2s (a land-N.bin that `crust_planets --lands DIR` keeps); without it the region is the generic
//! endowment over 40,000 km2.
//!
//! The rulers are rulers, never targets: no ratio printed here is a pass of anything.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use isostate_matter::history::{self, Opts};
use isostate_matter::principles::{self, Settings};
use isostate_matter::rulers::{self, Measures, Ruler};
use isostate_matter::sites_land::Land;
use isostate_matter::worlds::{self, Setup, WorldFile};
use isostate_matter::{inventions, Data, World};

/// A world set up with the settings: `worlds::setup`'s body with `Settings` passed to the menu and the
/// world's constants from the command line under the world file (`worlds::setup_with` takes the default
/// constants, so this copy stays for `--set` of the world's constants).
fn setup_with(wf: &WorldFile, base: &World, s: &Settings, land: Option<&Land>) -> Setup {
    let w = worlds::world(wf, base);
    let mut d = Data::load(w);
    let land_km2 = match land {
        Some(l) => history::region_from_land(&mut d, l),
        None => {
            history::region_generic(&mut d, worlds::LAND_KM2);
            worlds::LAND_KM2
        }
    };
    let ores_removed = worlds::remove_deposits(&mut d, wf);
    let (mut m, pr, top) = inventions::build(&d, s);
    worlds::scale_caps(&mut m, wf);
    Setup { file: wf.clone(), d, m, pr, top, land_km2, ores_removed }
}

/// Take `key VALUE` out of the arguments.
fn take(args: &mut Vec<String>, key: &str) -> Option<String> {
    let i = args.iter().position(|a| a == key)?;
    if i + 1 >= args.len() {
        panic!("{key} wants a value");
    }
    let v = args.remove(i + 1);
    args.remove(i);
    Some(v)
}

fn main() {
    let t_all = Instant::now();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let world_file = take(&mut args, "--world").map(PathBuf::from).unwrap_or_else(|| worlds::dir().join("others").join("earth.toml"));
    let land: Option<Land> = take(&mut args, "--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let out = PathBuf::from(take(&mut args, "--out").unwrap_or_else(|| std::env::temp_dir().join("matter-rulers").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let sets: Vec<String> = args.windows(2).filter(|w| w[0] == "--set").map(|w| w[1].clone()).collect();
    let (base, settings, rest) = Settings::from_args(&args);
    if !rest.is_empty() {
        panic!("not understood: {rest:?}");
    }
    let wf = worlds::load(&world_file);
    let t = Instant::now();
    let e = setup_with(&wf, &base, &settings, land.as_ref());
    let region = match &land {
        Some(l) => format!("played area of seed {} ({:.0} km2)", l.seed, e.land_km2),
        None => format!("the generic endowment ({:.0} km2)", e.land_km2),
    };
    println!("matter beside history's rulers (data/rulers.toml; docs/designs/matter-rulers.md)");
    println!("world {} ({}); region: {region}; menu {} goods, {} rows, built in {:.2} s", wf.name, world_file.display(), e.m.goods.len(), e.m.rows.len(),
        t.elapsed().as_secs_f64());
    println!("settings: {}", if sets.is_empty() { "as default".to_string() } else { sets.join(" ") });
    println!("every ratio rests on matter's rows, which nobody has yet read against a source (until matter-sources-apply lands);");
    println!("the rulers are rulers, never targets: a ratio is how far apart the two are, not a pass.");

    let t = Instant::now();
    // the era's switches reach every decade (the year's menu, the carry), as examples/history.rs runs them
    let opts = Opts { era: settings.era.clone(), ..Opts::default() };
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &opts);
    let run_secs = t.elapsed().as_secs_f64();
    let years: Vec<i32> = solves.iter().map(|v| v.year).collect();
    let me: Vec<Measures> = solves.iter().map(|v| rulers::measures(&e, v)).collect();
    println!("the run: {} decades, 1750 to 2050, in {run_secs:.1} s of wall time", solves.len());

    let table = rulers::table();
    let mut csv = String::from("key,kind,region,year,history,unit,matter_region,matter_decade,matter,ratio_matter_over_history,sources\n");
    let mut ratios: Vec<(String, String, i32, f64)> = Vec::new();
    for kind in ["coal", "metals", "ships", "energy", "energy mix"] {
        let lines: Vec<&Ruler> = table.ruler.iter().filter(|r| r.kind == kind && r.is_compared()).collect();
        if lines.is_empty() {
            continue;
        }
        println!("\n== {kind}: history's ruler, matter at the nearest decade ({region}), and matter over history");
        for r in lines {
            println!("  {} [{}], {}; {} (sources: {})", r.name, r.key, r.compared_unit, r.region, r.source_ids().join(", "));
            if !r.difference.is_empty() {
                println!("    the difference: {}", r.difference);
            }
            if !r.working_day.is_empty() {
                println!("    days into hours by the line {}", r.working_day);
            }
            for p in &r.point {
                let h = r.compared(p);
                let Some(j) = rulers::nearest(&years, p.year) else {
                    println!("    {:>5}  history {:>10}  (no decade of the run within ten years)", p.year, fmt(h));
                    continue;
                };
                let v = me[j].get(&r.measure).unwrap_or(f64::NAN);
                let ratio = v / h;
                println!("    {:>5}  history {:>10}  matter {} {:>10}  ratio {:>8}", p.year, fmt(h), years[j], fmt(v), fmt(ratio));
                let _ = writeln!(csv, "{},{},\"{}\",{},{},\"{}\",\"{}\",{},{},{},\"{}\"", r.key, r.kind, r.region, p.year, h, r.compared_unit, region, years[j], v, ratio,
                    std::iter::once(&p.source).chain(p.also.iter()).cloned().collect::<Vec<_>>().join(" "));
                ratios.push((r.key.clone(), r.region.clone(), p.year, ratio));
            }
        }
    }

    // matter's whole mix where history's is read (each share names its region: matter's is the run's)
    println!("\n== matter's energy at its first conversion by source, {region} (shares; history's lines above name theirs)");
    for y in [1750, 1800, 1850, 1870, 1900, 1950, 2000] {
        if let Some(j) = years.iter().position(|&d| d == y) {
            let parts: Vec<String> = me[j].energy.iter().filter(|x| *x.1 >= 0.0005).map(|(k, v)| format!("{k} {v:.3}")).collect();
            println!("  {y} ({:.1} GJ a head): {}", me[j].energy_gj, parts.join(", "));
        }
    }
    println!("\n== matter's energy as history counts it by carrier, {region} (shares; docs/designs/matter-energy-count.md)");
    for y in [1750, 1800, 1850, 1870, 1900, 1950, 2000] {
        if let Some(j) = years.iter().position(|&d| d == y) {
            let parts: Vec<String> = me[j].hist.iter().filter(|x| *x.1 >= 0.0005).map(|(k, v)| format!("{k} {v:.3}")).collect();
            println!("  {y} ({:.1} GJ a head; fuel drawn {:.1}, burnt {:.1}; hay {:.0} kg a head): {}", me[j].energy_hist_gj, me[j].fuel_drawn_gj, me[j].fuel_burnt_gj, me[j].hay_kg,
                parts.join(", "));
        }
    }

    // coal by decade, both ways, and at the six steps
    println!("\n== coal's hours a tonne in matter: bituminous coal as mined (the ore the bridge's counterpart reads through shallow_typical), {region}");
    let coal = rulers::coal_good(&e);
    println!("  by decade, at the run's prices, rents in (the chosen row's own hours, the whole chain's, and the chosen row):");
    let mut coal_csv = String::from("year,row_h_t,chain_h_t,row\n");
    for (j, v) in solves.iter().enumerate() {
        let name = coal.and_then(|c| v.p.best[c]).map(|r| e.m.rows[r].name.clone()).unwrap_or_else(|| "-".into());
        if v.year % 50 == 0 || j == 0 || v.year == 1870 || v.year == 1950 || v.year == 2050 {
            println!("    {:>5}  row {:>8}  chain {:>8}  {}", v.year, fmt(me[j].coal_hours_row), fmt(me[j].coal_hours_chain), name);
        }
        let _ = writeln!(coal_csv, "{},{},{},\"{}\"", v.year, me[j].coal_hours_row, me[j].coal_hours_chain, name);
    }
    println!("  (every decade in coal.csv)");
    println!("  at the six steps, principles::prices (rents on farmland and town land only):");
    for cap in principles::steps() {
        let p = principles::prices(&e.m, &settings, &cap);
        let (row, chain) = coal.map(|c| rulers::hours_a_tonne(&e.m, &p, c)).unwrap_or((f64::NAN, f64::NAN));
        let _ = writeln!(coal_csv, "step {},{},{},", cap.name, row, chain);
        println!("    step {:>5}  row {:>8}  chain {:>8}", cap.name, fmt(row), fmt(chain));
    }
    println!("  the bridge's goods: coal (bituminous, as mined) is the one whose hours found an open source; the rest are unchecked (bridge_goods_other)");

    // working time
    println!("\n== working time (lines of their own; each conversion above names the one it used)");
    for r in table.ruler.iter().filter(|r| r.kind == "working time") {
        let pts: Vec<String> = r.point.iter().map(|p| format!("{} {}", p.year, fmt(p.value * r.factor))).collect();
        println!("  {} [{}], {}, {}: {}", r.name, r.key, r.unit, r.region, pts.join("; "));
    }
    let months: Vec<String> = [1750, 1800, 1850, 1900, 1950, 2000].iter().map(|&y| format!("{y} {:.0}", rulers::working_month_britain(y))).collect();
    println!("  Britain's working month (rulers::working_month_britain), hours: {}; matter's month is 208 hours", months.join(", "));

    // the lines not compared
    println!("\n== lines not set beside matter");
    for r in table.ruler.iter().filter(|r| !r.is_compared() && r.kind != "working time") {
        let pts: Vec<String> = r.point.iter().map(|p| format!("{} {}", p.year, fmt(r.compared(p)))).collect();
        let why = if r.why.is_empty() { format!("{}; it names no measure of matter's", r.status) } else if r.why.starts_with(&r.status) { r.why.clone() } else { format!("{}: {}", r.status, r.why) };
        println!("  {} [{}] ({}): {}{}", r.name, r.key, r.region, if pts.is_empty() { String::new() } else { format!("{} {}; ", pts.join(", "), r.compared_unit) }, why);
    }
    let n = |s: &str| table.ruler.iter().filter(|r| r.status == s).count();
    println!("\nthe table: {} lines read ({} set beside matter, {} of working time, {} of prices), {} estimated, {} unchecked; {} sources",
        n("read"), table.ruler.iter().filter(|r| r.is_compared()).count(), table.ruler.iter().filter(|r| r.is_read() && r.kind == "working time").count(),
        table.ruler.iter().filter(|r| r.is_read() && r.kind == "prices").count(), n("estimated"), n("unchecked"), table.source.len());

    // pictures and files
    std::fs::write(out.join("rulers.csv"), csv).ok();
    std::fs::write(out.join("coal.csv"), coal_csv).ok();
    let series_of = |name: &str| -> Vec<(f64, f64)> { years.iter().enumerate().map(|(j, &y)| (y as f64, me[j].get(name).unwrap_or(f64::NAN))).collect() };
    let rulers_of = |kinds: &[&str], measures: &[&str]| -> Vec<(String, Vec<(f64, f64)>)> {
        table.ruler.iter().filter(|r| r.is_compared() && kinds.contains(&r.kind.as_str()) && (measures.is_empty() || measures.contains(&r.measure.as_str())))
            .map(|r| (format!("{} (history)", r.key), r.points().iter().map(|&(y, v)| (y as f64, v)).collect())).collect()
    };
    let note = format!("Matter: {region}, by decade. History: each read line of data/rulers.toml, its region in its name. Log scale.");
    let mut coal_series = vec![("matter, the row's own hours".to_string(), series_of("coal_hours_row")), ("matter, the whole chain".to_string(), series_of("coal_hours_chain"))];
    coal_series.extend(rulers_of(&["coal"], &[]));
    history::lines(&out.join("rulers-coal.png"), "Coal's hours a tonne: matter beside history's rulers", "year", "hours a tonne", &coal_series, false, true, &note);
    let mut metal_series = vec![
        ("matter, steel".to_string(), series_of("steel_kg")),
        ("matter, iron and steel".to_string(), series_of("iron_steel_kg")),
        ("matter, copper".to_string(), series_of("copper_kg")),
        ("matter, aluminium".to_string(), series_of("aluminium_kg")),
    ];
    metal_series.extend(rulers_of(&["metals"], &["steel_kg", "iron_steel_kg", "copper_kg", "aluminium_kg"]));
    history::lines(&out.join("rulers-metals.png"), "Metals a head: matter beside history's rulers", "year", "kg a head a year", &metal_series, false, true, &note);
    let mut energy_series = vec![("matter's own, GJ a head".to_string(), series_of("energy_gj")), ("matter as history counts it".to_string(), series_of("energy_hist_gj"))];
    energy_series.extend(rulers_of(&["energy"], &[]));
    history::lines(&out.join("rulers-energy.png"), "Energy a head: matter beside history's ruler", "year", "GJ a head a year", &energy_series, false, true, &note);
    let mut mix_series = vec![
        ("matter, coal's share".to_string(), series_of("coal_share_hist")),
        ("matter, oil's share".to_string(), series_of("oil_share_hist")),
        ("matter, food and fodder's share".to_string(), series_of("muscle_share_hist")),
        ("matter, coal of fuels drawn".to_string(), series_of("coal_share_of_drawn")),
        ("matter, wood of fuels drawn".to_string(), series_of("wood_share_of_drawn")),
        ("matter, oil of fuels drawn".to_string(), series_of("oil_share_of_drawn")),
    ];
    mix_series.extend(rulers_of(&["energy mix"], &[]));
    // a share under a ten-thousandth is not drawn (matter's wood of fuels is 1e-12 or nothing, and would
    // stretch the scale over twelve decades)
    for s in mix_series.iter_mut() {
        s.1.retain(|p| p.1 >= 1e-4);
    }
    history::lines(&out.join("rulers-mix.png"), "The energy mix: matter beside history's rulers", "year", "share", &mix_series, false, true,
        &format!("{note} Shares under 0.0001 are not drawn."));
    println!("\nfiles: rulers.csv, coal.csv, rulers-coal.png, rulers-metals.png, rulers-energy.png, rulers-mix.png in {}", out.display());
    let worst = ratios.iter().filter(|r| r.3.is_finite() && r.3 > 0.0).map(|r| (r.3.ln().abs(), r)).fold(None::<(f64, &(String, String, i32, f64))>, |a, b| match a {
        Some(x) if x.0 >= b.0 => Some(x),
        _ => Some(b),
    });
    if let Some((_, w)) = worst {
        println!("the farthest apart: {} in {} ({}), matter {} times history's", w.0, w.2, w.1, fmt(w.3));
    }
    println!("the command took {:.1} s of wall time, the run {run_secs:.1} s of it", t_all.elapsed().as_secs_f64());
}

/// A number in four significant figures, or "-" where there is none.
fn fmt(x: f64) -> String {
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
