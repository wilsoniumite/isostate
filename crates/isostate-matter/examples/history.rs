//! Stage 3: the run from 1750 to 2050 by decade, on our world and on others, the linear programme as its
//! check, and the game's content against matter.
//!
//! cargo run --profile work -p isostate-matter --example history -- WHAT [--out DIR] [--land FILE] [--theta X]
//!
//! WHAT is one or more of:
//!   inventions  the top layer: how many inventions and ways, their years against abroad's, what failed
//!   run         Earth's run, decade by decade, with its pictures and its rulers
//!   lp          the linear programme at 1750, 1800, ..., 2050 against the run
//!   worlds      every world in data/worlds/others/, the run again, and what differs
//!   content     the game's goods and methods (data/content.toml) against the menu
//!   all         every one of them
//!
//! --abroad K lets a deposit's rent rise to K times the cost of working it and no further: past it, ore is
//! bought abroad (without it the region is closed).
//! --land FILE takes the region's land and deposits from one played area of stage 2s (a land-N.bin that
//! `crust_planets --lands` keeps); without it the region is the generic endowment over 40,000 km2.
//! --set p.NAME=V sets a setting of the templates, and --set p.era.NAME=1 turns on one of the era's switches
//! for Earth's run (docs/designs/matter-era.md at v0.6.0). The other worlds are built with every switch off, and with a
//! pass of the year's menu on (hand, tasks or plant) `worlds` stops and says so.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use isostate_matter::history::{self, Opts, Solve, FAMILIES, MATRIX};
use isostate_matter::menu::Menu;
use isostate_matter::picture::{palette, Image};
use isostate_matter::principles::{self, Principles};
use isostate_matter::sites_land::Land;
use isostate_matter::templates;
use isostate_matter::worlds::{self, Setup};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-3").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let land: Option<Land> = get("--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let theta: f64 = get("--theta").map(|v| v.parse().unwrap()).unwrap_or(history::THETA);
    let what: Vec<&str> = args.iter().map(|s| s.as_str()).filter(|a| ["inventions", "run", "lp", "worlds", "content", "all"].contains(a)).collect();
    let has = |k: &str| what.contains(&"all") || what.contains(&k);
    if what.is_empty() {
        println!("say what: inventions, run, lp, worlds, content or all");
        return;
    }
    let abroad: f64 = get("--abroad").map(|v| v.parse().unwrap()).unwrap_or(0.0);
    // --set p.NAME=V: the templates' settings, the era's switches among them (docs/designs/matter-era.md at v0.6.0)
    let mut settings = principles::Settings::default();
    for w in args.windows(2).filter(|w| w[0] == "--set" && w[1].starts_with("p.")) {
        let (k, v) = w[1][2..].split_once('=').expect("--set wants p.name=value");
        settings.set(k, v.parse().unwrap_or_else(|_| panic!("{v} is not a number"))).unwrap_or_else(|e| panic!("{e}"));
    }
    let opts = Opts { theta, abroad, era: settings.era.clone(), ..Opts::default() };
    let t0 = std::time::Instant::now();
    let earth_file = worlds::load(&worlds::dir().join("others").join("earth.toml"));
    let earth = worlds::setup_with(&earth_file, land.as_ref(), &settings);
    println!("region: {}; {:.0} km2 of land; menu {} goods, {} rows, built in {:.2} s; the logit's width {theta}",
        if land.is_some() { format!("played area of seed {}", land.as_ref().unwrap().seed) } else { "the generic endowment".into() }, earth.land_km2,
        earth.m.goods.len(), earth.m.rows.len(), t0.elapsed().as_secs_f64());
    if has("inventions") {
        inventions(&earth);
    }
    let mut base: Option<Summary> = None;
    if has("run") || has("worlds") {
        let t = std::time::Instant::now();
        let solves = history::run_with(&earth.m, &earth.top, &earth.d, &earth.pr, &opts);
        let secs = t.elapsed().as_secs_f64();
        let s = summarise(&earth, &solves, secs);
        if has("run") {
            report_run(&earth, &solves, &s, &out);
        }
        base = Some(s);
    }
    if has("lp") {
        lp(&earth, &opts);
    }
    if has("worlds") {
        worlds_all(base.as_ref().unwrap(), land.as_ref(), &opts, &out);
    }
    if has("content") {
        content(&earth);
    }
}

// ------------------------------------------------------------------------------------------ inventions

fn inventions(e: &Setup) {
    let top = &e.top;
    println!("\n== the top layer");
    println!("inventions written: {} of {} in the file; ways: {} of {}", top.inventions.iter().filter(|i| i.row.is_some()).count(), top.inventions.len(),
        top.ways.iter().filter(|w| w.row.is_some()).count(), top.ways.len());
    for f in &top.failed {
        println!("  not written: {f}");
    }
    let by_cent = |a: i32, b: i32| top.inventions.iter().filter(|i| i.year >= a && i.year < b).count();
    println!("by year: before 1750 {}, 1750-1799 {}, 1800-1849 {}, 1850-1899 {}, 1900-1949 {}, 1950-1999 {}, 2000 on {}", by_cent(-5000, 1750), by_cent(1750, 1800),
        by_cent(1800, 1850), by_cent(1850, 1900), by_cent(1900, 1950), by_cent(1950, 2000), by_cent(2000, 3000));
    println!("years taken from abroad (data/abroad.toml) where the game's tree has the idea:");
    for i in &top.inventions {
        if !i.abroad.is_empty() {
            println!("  {:<24} abroad's {} ({}) against history's {}", i.key, i.year, i.abroad, i.history_year);
        }
    }
    // services and the ways that serve them
    for (s, _) in &top.services {
        let ways: Vec<&str> = top.ways.iter().filter(|w| &w.service == s).map(|w| w.name.as_str()).collect();
        println!("  service {s}: {} ways", ways.len());
    }
    let n_el = e.d.el.n();
    println!("atoms: the worst row of the whole menu is out by {:.1e} mol", history::atoms(&e.m, n_el));
}

// ------------------------------------------------------------------------------------------ the run

/// What one run comes to, for setting worlds beside each other.
struct Summary {
    name: String,
    years: Vec<i32>,
    secs: f64,
    rounds: Vec<usize>,
    excess: Vec<f64>,
    /// families' kg a head, by decade
    fam: Vec<Vec<f64>>,
    /// energy shares by source, by decade
    energy: Vec<BTreeMap<&'static str, f64>>,
    energy_gj: Vec<f64>,
    /// need -> hours a head by decade
    needs: Vec<Vec<(String, f64)>>,
    /// the material of each product of MATRIX, by decade
    mats: Vec<Vec<String>>,
    /// the way each service and electricity are had, by decade
    ways: Vec<Vec<(String, String)>>,
    /// structures: each pier material's wall, m; the longest bridge and the tallest building at 1900 and 2000
    walls: Vec<(String, f64)>,
    spans: (f64, f64, usize, usize),
    /// the invariants: atoms, the recursion's books, the balance, worst over all decades
    inv: (f64, f64, f64, f64),
    /// the logit's cost: the worst loss of a row at work, the extra hours
    logit: Vec<(f64, f64)>,
    /// steel, copper, aluminium kg a head; iron (cast, wrought) kg a head
    metals: Vec<(f64, f64, f64, f64)>,
    charcoal_iron: Vec<f64>,
    iron_hull: Vec<f64>,
    binding: Vec<Vec<(String, f64, f64)>>,
}

const SERVICES: [&str; 8] = ["travel", "journey", "message", "reckoning", "news", "pictures", "laundry", "electricity"];

fn summarise(e: &Setup, solves: &[Solve], secs: f64) -> Summary {
    let (m, pr, top) = (&e.m, &e.pr, &e.top);
    let mut s = Summary {
        name: e.file.name.clone(),
        years: solves.iter().map(|v| v.year).collect(),
        secs,
        rounds: vec![],
        excess: vec![],
        fam: vec![],
        energy: vec![],
        energy_gj: vec![],
        needs: vec![],
        mats: vec![],
        ways: vec![],
        walls: vec![],
        spans: (0.0, 0.0, 0, 0),
        inv: (history::atoms(m, e.d.el.n()), 0.0, 0.0, 0.0),
        logit: vec![],
        metals: vec![],
        charcoal_iron: vec![],
        iron_hull: vec![],
        binding: vec![],
    };
    for v in solves {
        let n = history::people(v.year);
        let used = history::materials_used(m, pr, &v.x);
        let fam = history::families_used(pr, &used);
        s.fam.push(fam.iter().map(|f| f.1 / n).collect());
        let en = history::energy_by_source(m, &v.p, &v.x);
        let tot: f64 = en.values().sum();
        s.energy_gj.push(tot / n / 1000.0);
        s.energy.push(en.iter().map(|(k, x)| (*k, x / tot.max(1e-300))).collect());
        s.needs.push(history::need_hours(m, top, &v.p, v.year));
        s.mats.push(MATRIX.iter().map(|(k, _)| m.good(k).and_then(|g| principles::material_of(m, pr, &v.p, g)).map(|i| pr.mats[i].key.clone()).unwrap_or_else(|| "-".into())).collect());
        s.ways.push(SERVICES.iter().map(|sv| {
            let key = if *sv == "electricity" { "electricity".to_string() } else { format!("prod:svc:{sv}") };
            (sv.to_string(), history::chosen(m, &v.p, &key))
        }).collect());
        // (read on the menu each year was solved on, which with plant, hand or tasks on is the year's menu, not e.m)
        let (under, gap) = v.books;
        let short = v.short;
        s.inv.1 = s.inv.1.max(under);
        s.inv.2 = s.inv.2.max(gap);
        s.inv.3 = s.inv.3.max(short);
        s.logit.push(history::logit_cost(m, v));
        s.rounds.push(v.rounds);
        s.excess.push(v.excess_ore);
        let g = |k: &str| used.get(k).copied().unwrap_or(0.0);
        let steel: f64 = used.iter().filter(|(k, _)| k.starts_with("steel_") || k.starts_with("wire_steel") || *k == "stainless" || *k == "tool_steel" || *k == "hss").map(|x| x.1).sum();
        let iron = g("cast_iron") + g("wrought_iron") + g("iron") + g("wire_iron") + g("wire_wrought_iron");
        let copper = g("copper") + g("wire_copper") + 0.65 * (g("brass") + g("wire_brass")) + 0.88 * (g("bronze") + g("wire_bronze"));
        let al = g("aluminium") + g("wire_aluminium") + 0.95 * (g("duralumin") + g("wire_duralumin"));
        s.metals.push((steel / n, copper / n, al / n, iron / n));
        s.charcoal_iron.push(charcoal_share(m, &v.x));
        s.iron_hull.push(hull_share(m, pr, &v.x));
        let mut b: Vec<(String, f64, f64)> = (0..m.sites.len()).filter(|&t| v.rent[t] > 0.0 && v.caps[t].is_some()).map(|t| (m.sites[t].name.clone(), v.rent[t], v.rent[t] * v.used[t])).collect();
        b.sort_by(|a, c| c.2.partial_cmp(&a.2).unwrap());
        s.binding.push(b);
    }
    // structures at 2000's know-how: each pier material's wall (the column's self-input at 100 m), the
    // longest bridge with a price, the tallest building with a price
    let i2000 = solves.iter().position(|v| v.year == 2000).unwrap_or(solves.len() - 1);
    let i1900 = solves.iter().position(|v| v.year == 1900).unwrap_or(0);
    for k in ["ashlar", "brickwork_lime", "brickwork_cement", "softwood", "cast_iron", "wrought_iron", "steel_025", "concrete", "reinforced_concrete", "mithril"] {
        let Some(mi) = pr.mat_index.get(k).copied() else { continue };
        let Some(col) = m.good("prod:column:100") else { continue };
        let a = pr.info.iter().filter(|(_, i)| i.product == col && i.mat == Some(mi)).map(|(r, _)| principles::self_share(&m.rows[*r])).next();
        if let Some(a) = a {
            s.walls.push((k.to_string(), 100.0 / a));
        }
    }
    let span = |v: &Solve| templates::BRIDGE_SPANS.iter().copied().filter(|&sp| ["beam", "arch", "truss", "suspension"].iter().any(|k| m.good(&format!("prod:bridge:{}:{k}", fmtn(sp))).is_some_and(|g| v.p.p[g].is_finite()))).fold(0.0, f64::max);
    let tallest = |v: &Solve| (1..=templates::STOREYS_MAX).filter(|n| m.good(&format!("prod:building:{n}")).is_some_and(|g| v.p.p[g].is_finite())).max().unwrap_or(0);
    s.spans = (span(&solves[i1900]), span(&solves[i2000]), tallest(&solves[i1900]), tallest(&solves[i2000]));
    s
}

fn fmtn(x: f64) -> String {
    if x == x.round() { format!("{x:.0}") } else { format!("{x}") }
}

/// Of the carbon made for the furnaces (charcoal burnt from wood, coke from coal), the share that is
/// charcoal: the ruler's charcoal iron, as the menu smelts iron with carbon from either.
fn charcoal_share(m: &Menu, x: &[f64]) -> f64 {
    let Some(c) = m.good("el:C") else { return f64::NAN };
    let (mut charcoal, mut all) = (0.0, 0.0);
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 || (row.class != "charcoal" && row.class != "coke") {
            continue;
        }
        let q = row.out_of(c) * x[r];
        all += q;
        if row.class == "charcoal" {
            charcoal += q;
        }
    }
    if all > 0.0 { charcoal / all } else { f64::NAN }
}

/// Of the ships' hulls built (rows of the ship template), the share by mass of iron and steel.
fn hull_share(m: &Menu, pr: &Principles, x: &[f64]) -> f64 {
    let (mut metal, mut all) = (0.0, 0.0);
    for (r, info) in &pr.info {
        if info.template != "ship" || x[*r] <= 0.0 {
            continue;
        }
        let Some(mi) = info.mat else { continue };
        let k = &pr.mats[mi].key;
        let q: f64 = m.rows[*r].ins.iter().filter(|i| i.0 == pr.mats[mi].good).map(|i| i.1).sum::<f64>() * x[*r];
        all += q;
        if k.contains("iron") || k.starts_with("steel") {
            metal += q;
        }
    }
    if all > 0.0 { metal / all } else { f64::NAN }
}

fn report_run(e: &Setup, solves: &[Solve], s: &Summary, out: &Path) {
    let m = &e.m;
    println!("\n== the run, 1750 to 2050 by decade ({} decades in {:.1} s of wall time, {:.2} s a decade)", solves.len(), s.secs, s.secs / solves.len() as f64);
    println!("invariants over every decade: atoms {:.1e} mol; the recursion's books: no row undercuts a price by more than {:.1e}, chosen rows meet their price to {:.1e}; the balance falls short by at most {:.1e}",
        s.inv.0, s.inv.1, s.inv.2, s.inv.3);
    println!("{:>5} {:>9} {:>6} {:>8} {:>7} {:>8} {:>9}  {}", "year", "people", "rounds", "excess", "secs", "GJ/head", "logit +h", "needs, hours a head a year");
    let mut csv = String::new();
    let _ = writeln!(csv, "year,people,rounds,excess_ore,secs,{},{},{},steel_kg,copper_kg,aluminium_kg,iron_kg,charcoal_iron_share,iron_hull_share,energy_gj,{}",
        FAMILIES.iter().map(|f| format!("kg_{}", f.0.replace([' ', ','], "_"))).collect::<Vec<_>>().join(","),
        s.needs[0].iter().map(|n| format!("h_{}", n.0)).collect::<Vec<_>>().join(","),
        ["coal", "wood and peat", "oil", "gas", "water", "wind", "nuclear", "sun", "muscle"].iter().map(|k| format!("e_{}", k.replace(' ', "_"))).collect::<Vec<_>>().join(","),
        SERVICES.iter().map(|k| format!("way_{k}")).collect::<Vec<_>>().join(","));
    for (j, v) in solves.iter().enumerate() {
        let needs: Vec<String> = s.needs[j].iter().map(|(n, h)| format!("{n} {h:.1}")).collect();
        println!("{:>5} {:>9.0} {:>6} {:>8.4} {:>7.2} {:>8.1} {:>9.4}  {}", v.year, history::people(v.year), v.rounds, v.excess_ore, v.secs, s.energy_gj[j], s.logit[j].1, needs.join(", "));
        let _ = writeln!(csv, "{},{:.0},{},{:.5},{:.3},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.4},{:.4},{:.3},{}", v.year, history::people(v.year), v.rounds, v.excess_ore, v.secs,
            s.fam[j].iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(","),
            s.needs[j].iter().map(|x| format!("{:.3}", x.1)).collect::<Vec<_>>().join(","),
            ["coal", "wood and peat", "oil", "gas", "water", "wind", "nuclear", "sun", "muscle"].iter().map(|k| format!("{:.4}", s.energy[j].get(k).copied().unwrap_or(0.0))).collect::<Vec<_>>().join(","),
            s.metals[j].0, s.metals[j].1, s.metals[j].2, s.metals[j].3, s.charcoal_iron[j], s.iron_hull[j], s.energy_gj[j],
            s.ways[j].iter().map(|w| format!("\"{}\"", w.1)).collect::<Vec<_>>().join(","));
    }
    std::fs::write(out.join("run.csv"), csv).ok();
    println!("\nthe chosen row of some goods, every fifty years:");
    for (j, v) in solves.iter().enumerate() {
        if v.year % 50 != 0 {
            continue;
        }
        let mut parts = Vec::new();
        for k in ["cast_iron", "wrought_iron", "steel_025", "copper", "aluminium", "brickwork_lime", "concrete"] {
            if let Some(mt) = e.pr.mat(k) {
                if let Some(r) = v.p.best[mt.good] {
                    parts.push(format!("{k}: {}", m.rows[r].name));
                }
            }
        }
        for k in ["el:C", "heat:1600", "heat:200", "work", "electricity"] {
            if let Some(g) = m.good(k) {
                if let Some(r) = v.p.best[g] {
                    parts.push(format!("{k}: {}", m.rows[r].name));
                }
            }
        }
        println!("  {}: {}", v.year, parts.join("; "));
        let _ = j;
    }
    println!("\nmaterials built in, kg a head a year, by family:");
    print!("{:>5}", "year");
    for f in FAMILIES {
        print!(" {:>9}", &f.0[..f.0.len().min(9)]);
    }
    println!();
    for (j, y) in s.years.iter().enumerate() {
        if y % 20 != 10 && *y != 2050 && *y != 1750 {
            continue;
        }
        print!("{y:>5}");
        for x in &s.fam[j] {
            print!(" {x:>9.2}");
        }
        println!();
    }
    println!("\nenergy at its first conversion, shares (and GJ a head):");
    for (j, y) in s.years.iter().enumerate() {
        if y % 20 != 10 && *y != 2050 && *y != 1750 {
            continue;
        }
        let parts: Vec<String> = s.energy[j].iter().filter(|x| *x.1 > 0.005).map(|(k, v)| format!("{k} {:.2}", v)).collect();
        println!("{y:>5} {:>6.1} GJ  {}", s.energy_gj[j], parts.join(", "));
    }
    println!("\nthe way each service is had, and electricity (the chosen row):");
    let mut last: Vec<String> = vec![String::new(); SERVICES.len()];
    for (j, y) in s.years.iter().enumerate() {
        for (k, (sv, w)) in s.ways[j].iter().enumerate() {
            if *w != last[k] {
                println!("  {y}: {sv}: {w}");
                last[k] = w.clone();
            }
        }
    }
    println!("\nwhat is made of what (the material of each product's chosen row, where it changes):");
    let mut lastm: Vec<String> = vec![String::new(); MATRIX.len()];
    for (j, y) in s.years.iter().enumerate() {
        let mut changes = Vec::new();
        for (k, (_, name)) in MATRIX.iter().enumerate() {
            if s.mats[j][k] != lastm[k] {
                changes.push(format!("{name}: {}", s.mats[j][k]));
                lastm[k] = s.mats[j][k].clone();
            }
        }
        if !changes.is_empty() {
            println!("  {y}: {}", changes.join("; "));
        }
    }
    println!("\nwhat binds: the sites with a rent, the five largest by rent x use, h a unit (and the whole rent a head, h):");
    for (j, y) in s.years.iter().enumerate() {
        if y % 20 != 10 && *y != 2050 && *y != 1750 {
            continue;
        }
        let tot: f64 = s.binding[j].iter().map(|b| b.2).sum::<f64>() / history::people(*y);
        let top5: Vec<String> = s.binding[j].iter().take(5).map(|b| format!("{} {:.2e}", b.0, b.1)).collect();
        println!("  {y} ({} sites, {:.2} h a head): {}", s.binding[j].len(), tot, top5.join("; "));
    }
    println!("\nrulers (history's, each read from its source, data/rulers.toml) beside the run, at the nearest decade:");
    let mine: Vec<isostate_matter::rulers::Measures> = solves.iter().map(|v| isostate_matter::rulers::measures(e, v)).collect();
    match rulers_check(s, &mine) {
        Ok(()) => println!("  (the measures of src/rulers.rs equal this report's at every decade)"),
        Err(d) => println!("  the measures of src/rulers.rs DIFFER from this report's: {d}"),
    }
    for r in history::rulers() {
        if r.measure.is_empty() {
            continue;
        }
        print!("  {} [{}] ({}; {}), {}:", r.name, r.key, r.region, r.source_ids().join(", "), r.compared_unit);
        for (y, val) in r.points() {
            let Some(j) = isostate_matter::rulers::nearest(&s.years, y) else { continue };
            let model = match r.measure.as_str() {
                "iron_steel_kg" => s.metals[j].0 + s.metals[j].3,
                "steel_kg" => s.metals[j].0,
                "copper_kg" => s.metals[j].1,
                "aluminium_kg" => s.metals[j].2,
                "coal_share" => s.energy[j].get("coal").copied().unwrap_or(0.0),
                "charcoal_iron_share" => s.charcoal_iron[j],
                "iron_hull_share" => s.iron_hull[j],
                "energy_gj" => s.energy_gj[j],
                k => mine[j].get(k).unwrap_or(f64::NAN),
            };
            print!(" {y} {val:.4} (run {} {model:.4});", s.years[j]);
        }
        println!();
    }
    println!("\nstructures at 2000's know-how: walls (m, a prismatic pier's height at which its foot is crushed): {}",
        s.walls.iter().map(|w| format!("{} {:.0}", w.0, w.1)).collect::<Vec<_>>().join(", "));
    println!("  the longest bridge with a price: {} m in 1900, {} m in 2000; the tallest building: {} storeys in 1900, {} in 2000", s.spans.0, s.spans.1, s.spans.2, s.spans.3);
    // pictures
    let years = s.years.clone();
    let fam_series: Vec<(String, [u8; 3], Vec<f64>)> = FAMILIES.iter().enumerate().map(|(k, f)| (f.0.to_string(), f.1, s.fam.iter().map(|v| v[k]).collect())).collect();
    history::stacked(&out.join("run-materials.png"), "Materials built in, shares by mass, 1750 to 2050 (the run)", &years, &fam_series,
        "Each decade's materials taken by templates, inventions and ways, by family. Region and demand are stand-ins.");
    let sources = ["coal", "wood and peat", "oil", "gas", "hydrogen", "water", "wind", "sun", "nuclear", "muscle", "other fuel"];
    let ecol = [[50, 45, 40], [140, 100, 50], [120, 60, 30], [70, 140, 200], [200, 200, 255], [40, 90, 200], [140, 210, 230], [250, 200, 40], [200, 60, 160], [220, 150, 130], [180, 180, 180]];
    let en_series: Vec<(String, [u8; 3], Vec<f64>)> = sources.iter().zip(ecol).map(|(k, c)| (k.to_string(), c, s.energy.iter().map(|v| v.get(k).copied().unwrap_or(0.0)).collect())).collect();
    history::stacked(&out.join("run-energy.png"), "Energy at its first conversion, shares, 1750 to 2050 (the run)", &years, &en_series,
        "Heat from burning by fuel; work from men, horses, water and wind; electricity from stations that burn nothing.");
    let needs_series: Vec<(String, Vec<(f64, f64)>)> = s.needs[0].iter().enumerate().map(|(k, (n, _))| (n.clone(), years.iter().enumerate().map(|(j, y)| (*y as f64, s.needs[j][k].1)).collect())).collect();
    history::lines(&out.join("run-needs.png"), "Each need's full-chain hours a head a year (the run)", "year", "hours a head a year", &needs_series, false, true,
        "Hours of the whole chain at each decade's prices and rents; travel and journeys count the traveller's own hours.");
    let mut metal_series = vec![
        ("steel, run".to_string(), years.iter().enumerate().map(|(j, y)| (*y as f64, s.metals[j].0)).collect::<Vec<_>>()),
        ("iron, run".to_string(), years.iter().enumerate().map(|(j, y)| (*y as f64, s.metals[j].3)).collect()),
        ("copper, run".to_string(), years.iter().enumerate().map(|(j, y)| (*y as f64, s.metals[j].1)).collect()),
        ("aluminium, run".to_string(), years.iter().enumerate().map(|(j, y)| (*y as f64, s.metals[j].2)).collect()),
    ];
    for r in history::rulers() {
        if ["iron_steel_kg", "steel_kg", "copper_kg", "aluminium_kg"].contains(&r.measure.as_str()) {
            metal_series.push((format!("{} (history)", r.key), r.points().iter().map(|&(y, v)| (y as f64, v)).collect()));
        }
    }
    history::lines(&out.join("run-metals.png"), "Metals a head a year: the run against history's ruler", "year", "kg a head a year", &metal_series, false, true,
        "The run counts metal built into what the basket asks for; history's counts all making, capital goods among them.");
    matrix_picture(&out.join("run-made-of.png"), s);
    ways_picture(&out.join("run-ways.png"), s);
    println!("pictures: run-materials.png, run-energy.png, run-needs.png, run-metals.png, run-made-of.png, run-ways.png in {}", out.display());
    let _ = m;
}

fn mat_colour(k: &str) -> [u8; 3] {
    let f = history::family_of(k, if k.contains("wood") { "wood" } else if k.contains("brick") || k == "ashlar" { "masonry" } else if k.contains("concrete") || k.contains("lime") || k == "portland" { "concrete" } else if ["wool", "flax", "hemp", "cotton", "silk"].contains(&k) { "fibre" } else if ["pvc", "polyethylene", "nylon", "bakelite"].contains(&k) || k.contains("rubber") { "plastic" } else if k.contains("glass") || k == "porcelain" || k == "fired_clay" { "glass" } else { "metal" });
    FAMILIES.iter().find(|x| x.0 == f).map(|x| x.1).unwrap_or([220, 220, 220])
}

fn matrix_picture(path: &Path, s: &Summary) {
    let cw = 30usize;
    let rh = 20usize;
    let x0 = 190usize;
    let mut img = Image::new(x0 + cw * s.years.len() + 20, 70 + rh * MATRIX.len() + 20, [255, 255, 255]);
    let mut labels: Vec<(usize, usize, String)> = Vec::new();
    img.text(10, 10, "What each product is made of, decade by decade (the run's choice)", 2, [0, 0, 0]);
    for (j, y) in s.years.iter().enumerate() {
        if y % 50 == 0 {
            img.text(x0 + j * cw, 44, &y.to_string(), 1, [0, 0, 0]);
        }
    }
    for (i, (_, name)) in MATRIX.iter().enumerate() {
        let y = 60 + i * rh;
        img.text(10, y + 6, name, 1, [0, 0, 0]);
        let mut last = String::new();
        for j in 0..s.years.len() {
            let k = &s.mats[j][i];
            let col = if k == "-" { [245, 245, 245] } else { mat_colour(k) };
            let x = x0 + j * cw;
            img.rect(x as i64, y as i64, (x + cw - 1) as i64, (y + rh - 2) as i64, col);
            if *k != last && k != "-" {
                labels.push((x + 2, y + 6, k.chars().take(16).collect::<String>()));
            }
            last = k.clone();
        }
    }
    for (x, y, t) in labels {
        img.text(x, y, &t, 1, [0, 0, 0]);
    }
    img.save(path).ok();
}

fn ways_picture(path: &Path, s: &Summary) {
    let cw = 30usize;
    let rh = 34usize;
    let x0 = 110usize;
    let mut img = Image::new(x0 + cw * s.years.len() + 20, 70 + rh * SERVICES.len() + 20, [255, 255, 255]);
    let mut labels: Vec<(usize, usize, String)> = Vec::new();
    img.text(10, 10, "The way each service is had, decade by decade (the run's choice)", 2, [0, 0, 0]);
    for (j, y) in s.years.iter().enumerate() {
        if y % 50 == 0 {
            img.text(x0 + j * cw, 44, &y.to_string(), 1, [0, 0, 0]);
        }
    }
    for (i, sv) in SERVICES.iter().enumerate() {
        let y = 60 + i * rh;
        img.text(10, y + 12, sv, 1, [0, 0, 0]);
        let names: Vec<String> = s.ways.iter().map(|w| w[i].1.clone()).collect();
        let mut uniq: Vec<String> = Vec::new();
        for n in &names {
            if !uniq.contains(n) {
                uniq.push(n.clone());
            }
        }
        let mut last = String::new();
        let mut alt = 0;
        for (j, n) in names.iter().enumerate() {
            let k = uniq.iter().position(|u| u == n).unwrap();
            let col = if n == "-" { [245, 245, 245] } else { palette(k + 1) };
            let x = x0 + j * cw;
            img.rect(x as i64, y as i64, (x + cw - 1) as i64, (y + rh - 2) as i64, [col[0] / 2 + 127, col[1] / 2 + 127, col[2] / 2 + 127]);
            if *n != last && n != "-" {
                labels.push((x + 2, y + 4 + 12 * alt, n.chars().take(34).collect::<String>()));
                alt = 1 - alt;
            }
            last = n.clone();
        }
    }
    for (x, y, t) in labels {
        img.text(x, y, &t, 1, [0, 0, 0]);
    }
    img.save(path).ok();
}

// ------------------------------------------------------------------------------------------ the programme

fn lp(e: &Setup, opts: &Opts) {
    println!("\n== the linear programme as the check on the run (least hours, the same capacities; stage 2s's sparse simplex)");
    println!("{:>5} {:>8} {:>8} {:>7} {:>9} {:>12} {:>12} {:>9} {:>11} {:>11} {:>8}", "year", "rows", "status", "pivots", "secs", "LP hours", "run hours", "LP/run", "books max", "books act", "short");
    for y in [1750, 1800, 1850, 1900, 1950, 2000, 2050] {
        let v = history::solve_year(&e.m, &e.top, y, opts);
        let run_h: f64 = e.m.rows.iter().enumerate().map(|(r, row)| v.x[r] * row.hours()).sum();
        let (sol, rep, n, books) = history::check_lp(&e.m, &e.top, y);
        println!("{:>5} {:>8} {:>8} {:>7} {:>9.1} {:>12.4e} {:>12.4e} {:>9.4} {:>11.1e} {:>11.1e} {:>8.1e}", y, n, format!("{:?}", sol.status), sol.pivots, sol.secs, sol.objective, run_h,
            sol.objective / run_h, books.0, books.1, rep.short);
    }
}

// ------------------------------------------------------------------------------------------ worlds

fn worlds_all(base: &Summary, land: Option<&Land>, opts: &Opts, out: &Path) {
    println!("\n== other worlds: the run again on each");
    let mut all: Vec<Summary> = Vec::new();
    for path in worlds::list() {
        let wf = worlds::load(&path);
        if wf.name == "Earth" {
            continue;
        }
        let t = std::time::Instant::now();
        let e = worlds::setup(&wf, land);
        let solves = history::run(&e.m, &e.top, opts);
        let secs = t.elapsed().as_secs_f64();
        let s = summarise(&e, &solves, secs);
        println!("\n-- {} ({}): {} ores taken away; menu {} rows; 31 decades in {:.1} s; invariants: atoms {:.1e}, books {:.1e} / {:.1e}, short {:.1e}; worst ore excess {:.4}",
            wf.name, wf.note, e.ores_removed, e.m.rows.len(), secs, s.inv.0, s.inv.1, s.inv.2, s.inv.3, s.excess.iter().fold(0.0f64, |a, b| a.max(*b)));
        compare(base, &s, &e);
        all.push(s);
    }
    // a picture: the needs' hours of each world against Earth's, and the materials' first decades
    worlds_picture(&out.join("worlds-needs.png"), base, &all);
    worlds_materials_picture(&out.join("worlds-materials.png"), base, &all);
    println!("pictures: worlds-needs.png, worlds-materials.png in {}", out.display());
}

/// The first decade a family takes more than a twentieth of the materials built in.
fn first_decades(s: &Summary) -> Vec<(String, Option<i32>)> {
    FAMILIES.iter().enumerate().map(|(k, f)| {
        let y = s.years.iter().enumerate().find(|(j, _)| {
            let tot: f64 = s.fam[*j].iter().sum();
            tot > 0.0 && s.fam[*j][k] / tot > 0.05
        }).map(|(_, y)| *y);
        (f.0.to_string(), y)
    }).collect()
}

/// The first decade a product's chosen material is of each family, for the products that carry load.
fn first_wins(s: &Summary) -> BTreeMap<String, i32> {
    let mut out = BTreeMap::new();
    for j in 0..s.years.len() {
        for (i, (_, name)) in MATRIX.iter().enumerate() {
            let k = &s.mats[j][i];
            if k == "-" {
                continue;
            }
            out.entry(format!("{name}: {k}")).or_insert(s.years[j]);
        }
    }
    out
}

fn compare(base: &Summary, s: &Summary, e: &Setup) {
    let fb = first_decades(base);
    let fs = first_decades(s);
    let mut order = Vec::new();
    for (a, b) in fb.iter().zip(&fs) {
        if a.1 != b.1 {
            order.push(format!("{} {} (Earth {})", a.0, b.1.map(|y| y.to_string()).unwrap_or("never".into()), a.1.map(|y| y.to_string()).unwrap_or("never".into())));
        }
    }
    println!("  each family's first decade over 5 per cent of materials, where it differs: {}", if order.is_empty() { "none".into() } else { order.join("; ") });
    let mut ages: Vec<(i32, String)> = fs.iter().filter_map(|(f, y)| y.map(|y| (y, f.clone()))).collect();
    ages.sort();
    println!("  the order of the ages: {}", ages.iter().map(|(y, f)| format!("{f} {y}")).collect::<Vec<_>>().join(" < "));
    let wb = first_wins(base);
    let ws = first_wins(s);
    let mut diffs = Vec::new();
    for (k, y) in &ws {
        match wb.get(k) {
            Some(yb) if yb != y => diffs.push(format!("{k} {y} (Earth {yb})")),
            None => diffs.push(format!("{k} {y} (Earth never)")),
            _ => {}
        }
    }
    for (k, yb) in &wb {
        if !ws.contains_key(k) {
            diffs.push(format!("{k} never (Earth {yb})"));
        }
    }
    println!("  the decade each product's material first wins, where it differs ({}):", diffs.len());
    for d in diffs.iter().take(40) {
        println!("    {d}");
    }
    for y in [1800, 1850, 1900, 1950, 2000, 2050] {
        let jb = base.years.iter().position(|x| *x == y).unwrap();
        let js = s.years.iter().position(|x| *x == y).unwrap();
        let parts: Vec<String> = base.needs[jb].iter().zip(&s.needs[js]).filter(|(a, b)| (b.1 / a.1 - 1.0).abs() > 0.02 || (a.1.is_finite() != b.1.is_finite())).map(|(a, b)| format!("{} {:.1} ({:+.0}%)", a.0, b.1, (b.1 / a.1 - 1.0) * 100.0)).collect();
        let tb: f64 = base.needs[jb].iter().map(|x| x.1).sum();
        let ts: f64 = s.needs[js].iter().map(|x| x.1).sum();
        println!("  {y}: all needs {:.0} h a head against Earth's {:.0} ({:+.1}%); {}", ts, tb, (ts / tb - 1.0) * 100.0, if parts.is_empty() { "no need moves by 2 per cent".into() } else { parts.join(", ") });
    }
    let mut wd = Vec::new();
    for (k, w) in &s.walls {
        let b = base.walls.iter().find(|x| &x.0 == k).map(|x| x.1).unwrap_or(f64::NAN);
        wd.push(format!("{k} {w:.0} (Earth {b:.0})"));
    }
    println!("  walls, m: {}", wd.join(", "));
    println!("  the longest bridge: {} m in 1900, {} m in 2000 (Earth {}, {}); the tallest building: {} and {} storeys (Earth {}, {})", s.spans.0, s.spans.1, base.spans.0, base.spans.1,
        s.spans.2, s.spans.3, base.spans.2, base.spans.3);
    let g = e.d.world.g;
    let grip = 0.25 * 100.0 / 1100.0 - 0.002;
    let by_power = |kw: f64| kw * 1000.0 / (1100.0 * 1000.0 * g * 15.0) - 0.002;
    println!("  a railway's steepest grade: by grip 1 in {:.0} (whatever g); by power, 1,100 t at 15 m/s: 1 in {:.0} for a 1,500 kW engine, 1 in {:.0} for 4,000 kW",
        1.0 / grip, 1.0 / by_power(1500.0), 1.0 / by_power(4000.0));
    let mut wy = Vec::new();
    for (k, sv) in SERVICES.iter().enumerate() {
        for j in 0..s.years.len() {
            if s.ways[j][k].1 != base.ways[j][k].1 {
                wy.push(format!("{sv} in {}: {} (Earth: {})", s.years[j], s.ways[j][k].1, base.ways[j][k].1));
                break;
            }
        }
    }
    println!("  the first decade each service's way differs: {}", if wy.is_empty() { "none".into() } else { wy.join("; ") });
    let mut ed = Vec::new();
    for y in [1850, 1950, 2050] {
        let j = s.years.iter().position(|x| *x == y).unwrap();
        let parts: Vec<String> = s.energy[j].iter().filter(|x| *x.1 > 0.02).map(|(k, v)| format!("{k} {:.2}", v)).collect();
        let pb: Vec<String> = base.energy[j].iter().filter(|x| *x.1 > 0.02).map(|(k, v)| format!("{k} {:.2}", v)).collect();
        ed.push(format!("{y}: {} (Earth {})", parts.join(" "), pb.join(" ")));
    }
    println!("  energy: {}", ed.join("; "));
}

fn worlds_picture(path: &Path, base: &Summary, all: &[Summary]) {
    // each world's total needs' hours a head against Earth's, by decade
    let mut series: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    let tot = |s: &Summary, j: usize| s.needs[j].iter().map(|x| x.1).sum::<f64>();
    for s in all {
        series.push((s.name.clone(), s.years.iter().enumerate().map(|(j, y)| (*y as f64, tot(s, j) / tot(base, j))).collect()));
    }
    history::lines(path, "Other worlds: all needs' hours a head against Earth's, by decade", "year", "hours against Earth's", &series, false, false,
        "1 is Earth. Each world is the same tables, rules, templates and inventions with one thing changed.");
}

fn worlds_materials_picture(path: &Path, base: &Summary, all: &[Summary]) {
    // a band for each world: the families' shares at 1800, 1900, 2000 and 2050
    let ys = [1800, 1900, 2000, 2050];
    let worlds: Vec<&Summary> = std::iter::once(base).chain(all.iter()).collect();
    let rh = 40usize;
    let cw = 180usize;
    let x0 = 170usize;
    let mut img = Image::new(x0 + cw * ys.len() + 260, 80 + rh * worlds.len(), [255, 255, 255]);
    img.text(10, 10, "Other worlds beside ours: materials built in, shares by mass", 2, [0, 0, 0]);
    for (k, y) in ys.iter().enumerate() {
        img.text(x0 + k * cw + 70, 44, &y.to_string(), 1, [0, 0, 0]);
    }
    for (i, s) in worlds.iter().enumerate() {
        let yy = 60 + i * rh;
        img.text(10, yy + 14, &s.name, 1, [0, 0, 0]);
        for (k, y) in ys.iter().enumerate() {
            let j = s.years.iter().position(|x| x == y).unwrap();
            let tot: f64 = s.fam[j].iter().sum();
            let mut acc = 0.0;
            for (f, fam) in FAMILIES.iter().enumerate() {
                let v = if tot > 0.0 { s.fam[j][f] / tot } else { 0.0 };
                let xa = x0 + k * cw + (acc * (cw - 10) as f64) as usize;
                let xb = x0 + k * cw + ((acc + v) * (cw - 10) as f64) as usize;
                if xb > xa {
                    img.rect(xa as i64, yy as i64, xb as i64 - 1, (yy + rh - 6) as i64, fam.1);
                }
                acc += v;
            }
        }
    }
    let lx = x0 + cw * ys.len() + 20;
    for (f, fam) in FAMILIES.iter().enumerate() {
        img.rect(lx as i64, (60 + 18 * f) as i64, lx as i64 + 18, (60 + 18 * f + 10) as i64, fam.1);
        img.text(lx + 24, 60 + 18 * f + 1, fam.0, 1, [0, 0, 0]);
    }
    img.save(path).ok();
}

// ------------------------------------------------------------------------------------------ content

/// The game's goods and methods against the menu: (name in the game, what in the menu stands for it, how).
/// "generated": nature and principles make it (a row written by the rules or a template); "top": only an
/// invention or a way of the top layer does; "not": the menu has no word for it.
const CONTENT: [(&str, &str, &str, &str); 30] = [
    ("grain", "nat:grain", "generated", "wheat by yield on farmland, with its nutrients"),
    ("wool", "mat:wool", "generated", "sheep on pasture, a joint row split by value"),
    ("timber", "mat:softwood", "generated", "wood cut on forest land"),
    ("stone", "mat:ashlar", "generated", "limestone quarried and dressed"),
    ("clay", "ore:fireclay and kaolin", "generated", "a deposit, mined"),
    ("iron_ore", "ore:banded iron formation", "generated", "six iron deposit types at three grades and depths"),
    ("coal", "ore:bituminous coal field", "generated", "four coals, peat and lignite, mined by depth"),
    ("charcoal", "el:C", "generated", "wood burnt to charcoal"),
    ("iron", "mat:cast_iron", "generated", "smelted by carbon where the Ellingham lines cross; cast and wrought"),
    ("steel", "mat:steel_025", "generated", "steel by carbon, by cementation, crucible, converter, open hearth, oxygen, arc"),
    ("tools", "prod:implement", "generated", "an edge and an implement by hardness"),
    ("cloth", "prod:cloth", "generated", "fibres spun and woven by hand, mule, power loom or electric frame"),
    ("bricks", "mat:brick", "generated", "fired clay"),
    ("machinery", "inv:watt_engine", "top", "engines are templates (work:steam); a machine as a thing is an invention"),
    ("rails", "prod:track:18", "generated", "track by axle load and rail material"),
    ("services", "-", "not", "no row: hours of service are labour with nothing made"),
    ("building", "prod:building:3", "generated", "buildings of 1 to 150 storeys by material against land's rent"),
    ("lumber", "mat:softwood", "generated", "sawn timber is the timber material (sawing is in its hours)"),
    ("lime", "mat:quicklime", "generated", "limestone burnt; hydraulic lime and Portland cement"),
    ("beer", "-", "not", "no fermentation in the menu: a grain row could be written by hand (top layer)"),
    ("pottery", "mat:fired_clay", "generated", "fired clay and porcelain; the table's ware"),
    ("gas", "cpd:CH4", "generated", "coal gas and natural gas; the gas flame and mantle for light"),
    ("chemicals", "cpd:Na2CO3", "generated", "soda by Leblanc and Solvay, acids, chlor-alkali"),
    ("glass", "mat:glass", "generated", "soda and potash glass"),
    ("paper", "mat:paper", "generated", "rag and wood-pulp paper"),
    ("electricity", "electricity", "generated", "engines and generators; stations of the top layer"),
    ("electricals", "inv:induction_motor", "top", "motors, lamps, radios and sets are inventions"),
    ("oil", "cpd:C16H34", "generated", "crude oil refined; oil from coal is not written"),
    ("fertiliser", "nat:N", "generated", "nitrogen from clover, nitre, Chile nitrate, ammonia"),
    ("care", "inv:penicillin", "top", "medicines and scanners as things; care as a need met is not expressible"),
];

/// The game's methods against the menu: (method, how).
const METHODS: [(&str, &str, &str); 49] = [
    ("charcoal_burning", "generated", "burn charcoal"),
    ("bloomery", "generated", "carbon reduction to a bloom below iron's melting point"),
    ("charcoal_furnace", "generated", "the blast furnace on charcoal"),
    ("coke_furnace", "generated", "the blast furnace on coke (coking)"),
    ("services", "not", "no row"),
    ("smithy", "generated", "an implement shaped by a family's hours"),
    ("hand_loom", "generated", "cloth woven by hand"),
    ("textile_mill", "generated", "the mule and the power loom; the power loom is also an invention"),
    ("brickworks", "generated", "brick fired in a clamp"),
    ("millwright", "top", "a mill as a thing: the Watt engine, the water frame"),
    ("engine_works", "top", "the Watt engine and its successors are inventions"),
    ("crucible_steel", "generated", "steel melted in crucibles"),
    ("bessemer", "generated", "the converter (and the Bessemer converter as an invention)"),
    ("forge_rails", "generated", "track of wrought iron"),
    ("rolling_mill", "generated", "rolling is in a material's hours"),
    ("steel_rolling", "generated", "track of steel"),
    ("masons", "generated", "ashlar and brickwork in lime"),
    ("carpenters", "generated", "timber members and floors"),
    ("bricklayers", "generated", "brickwork"),
    ("contract_builders", "generated", "buildings of many storeys"),
    ("saw_pit", "generated", "timber's hours"),
    ("steam_sawmill", "generated", "work from engines (the hours a tonne do not fall with it: a gap)"),
    ("lime_kiln", "generated", "limestone calcined"),
    ("cement_works", "generated", "Portland cement"),
    ("brewhouse", "not", "no fermentation"),
    ("steam_brewery", "not", "no fermentation"),
    ("potbank", "generated", "fired clay"),
    ("pottery_works", "generated", "porcelain"),
    ("gasworks", "generated", "coal carbonised to gas and coke"),
    ("edge_tool_works", "generated", "edges of tool steel"),
    ("tool_factory", "generated", "machining by tool material"),
    ("hot_blast", "generated", "the hot blast as a furnace's blast"),
    ("machine_shop", "top", "the screw-cutting lathe, the steam hammer"),
    ("engineering_works", "top", "the numerically controlled machine tool"),
    ("continuous_kiln", "generated", "brick (no kiln of its own: a gap)"),
    ("emporium", "not", "a shop sells; nothing is made"),
    ("soap_boilers", "generated", "tallow; soap is not a good of its own"),
    ("alkali_works", "generated", "Leblanc soda"),
    ("ammonia_soda", "generated", "Solvay soda"),
    ("glasshouse", "generated", "potash glass"),
    ("sheet_glass", "generated", "soda glass"),
    ("tank_furnace", "generated", "soda glass at the furnace's reach"),
    ("paper_mill", "generated", "rag paper"),
    ("machine_paper", "generated", "wood-pulp paper"),
    ("electrical_works", "top", "dynamos, motors, transformers, lamps"),
    ("coal_power_station", "top", "the central station, the turbine station"),
    ("oil_from_coal", "not", "coal to liquid fuel is not written (no Fischer-Tropsch row)"),
    ("nitrogen_works", "generated", "Haber's ammonia (and the plant as an invention)"),
    ("steel_frame", "generated", "the steel-framed building"),
];

fn content(e: &Setup) {
    println!("\n== the game's content against the menu (data/content.toml)");
    let cap = history::capability(2000, &e.top);
    let allowed = e.m.allowed(&cap);
    let p = isostate_matter::solve::recursion(&e.m, &allowed, isostate_matter::solve::Joint::Whole, &vec![0.0; e.m.sites.len()], 50_000);
    let good = |k: &str| -> Option<usize> {
        if let Some(i) = k.strip_prefix("inv:") {
            return e.top.invention(i).map(|x| x.good);
        }
        if let Some(n) = k.strip_prefix("ore:") {
            let i = principles::shallow_typical(&e.d, n)?;
            return e.m.good(&format!("ore:{i}"));
        }
        if let Some(mk) = k.strip_prefix("mat:") {
            if let Some(mt) = e.pr.mat(mk) {
                return Some(mt.good);
            }
        }
        if let Some(sym) = k.strip_prefix("el:") {
            return e.d.el.by_sym.get(sym).and_then(|&z| e.m.goods.iter().position(|g| g.element() == Some(z)));
        }
        if let Some(n) = k.strip_prefix("cpd:") {
            return e.m.goods.iter().position(|g| g.name == n);
        }
        e.m.good(k)
    };
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    println!("goods ({}):", CONTENT.len());
    for (name, key, how, note) in CONTENT {
        let g = good(key);
        let price = g.map(|g| p.p[g]).unwrap_or(f64::NAN);
        *counts.entry(how).or_insert(0) += 1;
        println!("  {:<12} {:<10} {:<28} {:>10}  {}", name, how, key, if g.is_some() { format!("{price:.3e}") } else { "-".into() }, note);
    }
    let mut mc: BTreeMap<&str, usize> = BTreeMap::new();
    println!("methods ({}):", METHODS.len());
    for (name, how, note) in METHODS {
        *mc.entry(how).or_insert(0) += 1;
        println!("  {:<20} {:<10} {}", name, how, note);
    }
    println!("goods: {:?}; methods: {:?} (hours a unit at 2000's know-how in the fourth column; - where the key names nothing)", counts, mc);
}

// ------------------------------------------------------------------------------------------ the rulers' measures

/// The measures of `isostate_matter::rulers` against this report's own, decade by decade: they copy the
/// arithmetic of `summarise`, and must be equal to the bit (NaN beside NaN counts as equal).
fn rulers_check(s: &Summary, mine: &[isostate_matter::rulers::Measures]) -> Result<(), String> {
    let same = |a: f64, b: f64| a == b || (a.is_nan() && b.is_nan());
    for (j, me) in mine.iter().enumerate() {
        let ours = [
            ("steel", s.metals[j].0, me.steel_kg),
            ("copper", s.metals[j].1, me.copper_kg),
            ("aluminium", s.metals[j].2, me.aluminium_kg),
            ("iron", s.metals[j].3, me.iron_kg),
            ("charcoal share", s.charcoal_iron[j], me.charcoal_iron_share),
            ("hull share", s.iron_hull[j], me.iron_hull_share),
            ("GJ a head", s.energy_gj[j], me.energy_gj),
        ];
        for (what, a, b) in ours {
            if !same(a, b) {
                return Err(format!("{} {what}: report {a}, rulers {b}", s.years[j]));
            }
        }
        if s.energy[j] != me.energy {
            return Err(format!("{} energy shares: report {:?}, rulers {:?}", s.years[j], s.energy[j], me.energy));
        }
    }
    Ok(())
}

/// The same check from a set-up world and its solves (tests/rulers.rs runs it on one decade; the
/// example itself does not call it).
#[allow(dead_code)]
pub fn rulers_agree(e: &Setup, solves: &[Solve]) -> Result<(), String> {
    let s = summarise(e, solves, 0.0);
    let mine: Vec<isostate_matter::rulers::Measures> = solves.iter().map(|v| isostate_matter::rulers::measures(e, v)).collect();
    rulers_check(&s, &mine)
}
