//! What the menu's wider dedup key changed (docs/designs/matter-dedup.md): the history run on the generic
//! endowment with every switch off, before and after, and where its energy went at 1750, 1800 and 1850.
//!
//! cargo run --profile work -p isostate-matter --example dedup -- [--out DIR]
//!
//! The key has no switch, so "before" is the menu as it is now with the rows the old key dropped taken out
//! for the run: their labour is set to infinity in a copy, so that no price and no share takes them.
//! "After" is the menu as built. Each of those rows is also taken out alone, to say which moves come from
//! which row.
//!
//! At each year it prints energy a head by use (the heat of each use, traced from the burn rows down the
//! bands' cascade, and the engines' heat), by source (the heat delivered, as `history::energy_by_source`
//! counts it, and the fuel burnt at its heating value), work by the rows that take it and work by the rows
//! that make it, and the energy ruler of England and Wales beside both. With --out DIR it writes
//! energy.csv (energy a head by source, by decade, before and after) and dedup-energy.png.

use std::collections::BTreeMap;
use std::path::PathBuf;

use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::picture::{palette, Image};
use isostate_matter::thermo::Sp;
use isostate_matter::worlds::{self, Setup};
use isostate_matter::{energy, generate, kinds, rulers, Data, Form, Kind, Menu};

/// The rows the old key dropped (class, name): on Earth and on mithril, on main at c610dff5 (the count in
/// docs/designs/matter-dedup.md).
const DROPPED: [(&str, &str); 4] = [("work", "a horse's work"), ("work", "a water wheel"), ("work", "a windmill"), ("way", "on horseback")];

const YEARS: [i32; 3] = [1750, 1800, 1850];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    let t0 = std::time::Instant::now();
    let e = worlds::setup(&worlds::load(&worlds::dir().join("others").join("earth.toml")), None);
    println!("the generic endowment, every switch off: menu {} goods, {} rows, built in {:.1} s", e.m.goods.len(), e.m.rows.len(), t0.elapsed().as_secs_f64());

    // stage 1 alone: how many of its rows the map files again (the burn rows' hours are set after add_row)
    let (mut m1, _) = generate::bottom_up(&e.d);
    let k1 = m1.rekey();
    println!("stage 1 alone: rekey files {} rows again (of {}), {} pairs share a key", k1.moved.len(), m1.rows.len(), k1.shared.len());
    let mut m3 = e.m.clone();
    let k3 = m3.rekey();
    println!("the built menu: a second rekey moves {} rows, {} pairs share a key, {} entries stale", k3.moved.len(), k3.shared.len(), k3.stale);

    let rows: Vec<(usize, &str)> = DROPPED.iter().map(|(c, n)| {
        let r = e.m.rows.iter().position(|r| r.class == *c && r.name == *n).unwrap_or_else(|| panic!("no row '{n}'"));
        (r, *n)
    }).collect();
    println!("\nthe rows the old key dropped, now in the menu:");
    for &(r, n) in &rows {
        let row = &e.m.rows[r];
        println!("  {:>6}  {:<16} class {:<5} labour {:.4} h, plant {:.4} h a unit, sites {:?}", r, n, row.class, row.labour, row.plant,
            row.sites.iter().map(|s| (e.m.sites[s.0].name.as_str(), s.1)).collect::<Vec<_>>());
    }

    let without = |out: &[usize]| -> Menu {
        let mut m = e.m.clone();
        for &r in out {
            m.rows[r].labour = f64::INFINITY;
        }
        m
    };
    let all: Vec<usize> = rows.iter().map(|x| x.0).collect();
    let before_m = without(&all);
    let o = Opts::default();
    let t = std::time::Instant::now();
    let before = history::run(&before_m, &e.top, &o);
    let tb = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now();
    let after = history::run(&e.m, &e.top, &o);
    let ta = t.elapsed().as_secs_f64();
    println!("\nthe runs: before {:.1} s, after {:.1} s of wall time", tb, ta);

    println!("\n== by decade: rounds, energy a head (GJ) and its sources' shares, food and travel hours a head");
    println!(" year | before: rounds  GJ    coal  wood  water  wind  muscle  food  travel | after: rounds  GJ    coal  wood  water  wind  muscle  food  travel");
    for (b, a) in before.iter().zip(&after) {
        let line = |m: &Menu, s: &Solve| -> String {
            let (tot, sh) = source_shares(m, s);
            let nh = history::need_hours(m, &e.top, &s.p, s.year);
            let h = |k: &str| nh.iter().find(|x| x.0 == k).map(|x| x.1).unwrap_or(0.0);
            format!("{:>4} {:>6.3} {:.3} {:.3} {:.4} {:.4} {:.4} {:>5.1} {:>6.1}", s.rounds, tot, sh("coal"), sh("wood and peat"), sh("water"), sh("wind"), sh("muscle"), h("food"), h("travel"))
        };
        println!(" {} | {} | {}", b.year, line(&before_m, b), line(&e.m, a));
    }

    for &y in &YEARS {
        let j = history::decades().iter().position(|&d| d == y).unwrap();
        println!("\n================ {y}: before (the dropped rows out) and after (in)");
        let rb = report(&e, &before_m, &before[j]);
        let ra = report(&e, &e.m, &after[j]);
        print_side(&rb, &ra);
        ruler_lines(y, &rb, &ra);
    }

    // which row moves what: each taken out alone
    println!("\n== each row taken out alone (the others in): energy a head GJ, and food and travel hours a head, at 1750, 1800, 1850");
    let mut cases: Vec<(String, Vec<Solve>)> = vec![("after (all in)".into(), after.clone()), ("before (all out)".into(), before.clone())];
    for &(r, n) in &rows {
        let m = without(&[r]);
        cases.push((format!("without {n}"), history::run(&m, &e.top, &o)));
    }
    for (name, sv) in &cases {
        let mut s = format!("  {name:<26}");
        for &y in &YEARS {
            let j = history::decades().iter().position(|&d| d == y).unwrap();
            let v = &sv[j];
            let (tot, sh) = source_shares(&e.m, v);
            let nh = history::need_hours(&e.m, &e.top, &v.p, y);
            let h = |k: &str| nh.iter().find(|x| x.0 == k).map(|x| x.1).unwrap_or(0.0);
            s += &format!(" | {y}: {tot:>6.3} GJ (coal {:.3}, water {:.4}, wind {:.4}, muscle {:.4}) food {:.1} travel {:.1}", sh("coal"), sh("water"), sh("wind"), sh("muscle"), h("food"), h("travel"));
        }
        println!("{s}");
        let used: Vec<String> = rows.iter().filter(|&&(r, _)| sv.iter().any(|v| v.x[r] > 0.0)).map(|&(r, n)| {
            let ds: Vec<i32> = sv.iter().filter(|v| v.x[r] > 0.0).map(|v| v.year).collect();
            format!("{n} in {} decades ({}..{})", ds.len(), ds[0], ds[ds.len() - 1])
        }).collect();
        println!("  {:<26}   taken: {}", "", if used.is_empty() { "none of the four".to_string() } else { used.join("; ") });
    }

    if let Some(dir) = out {
        std::fs::create_dir_all(&dir).ok();
        let srcs = ["coal", "wood and peat", "water", "wind", "muscle", "oil", "gas", "nuclear", "sun", "other"];
        let mut csv = String::from("run,year,energy_gj");
        for s in srcs {
            csv += &format!(",{}", s.replace(' ', "_"));
        }
        csv += "\n";
        let mut series: Vec<Vec<BTreeMap<&'static str, f64>>> = vec![];
        for (label, m, sv) in [("before", &before_m, &before), ("after", &e.m, &after)] {
            let mut v = vec![];
            for s in sv.iter() {
                let n = history::people(s.year);
                let en: BTreeMap<&'static str, f64> = history::energy_by_source(m, &s.p, &s.x).into_iter().map(|(k, x)| (k, x / n / 1000.0)).collect();
                let tot: f64 = en.values().sum();
                csv += &format!("{label},{},{tot:.6}", s.year);
                for src in srcs {
                    let x = if src == "other" { en.iter().filter(|(k, _)| !srcs[..9].contains(k)).map(|x| x.1).sum::<f64>() } else { en.get(src).copied().unwrap_or(0.0) };
                    csv += &format!(",{x:.6}");
                }
                csv += "\n";
                v.push(en);
            }
            series.push(v);
        }
        std::fs::write(dir.join("energy.csv"), csv).unwrap();
        picture(&dir.join("dedup-energy.png"), &series, &srcs);
        println!("\nwrote {} and {}", dir.join("energy.csv").display(), dir.join("dedup-energy.png").display());
    }
}

/// energy_by_source's total a head, GJ, and a reader of each source's share.
fn source_shares(m: &Menu, s: &Solve) -> (f64, impl Fn(&str) -> f64) {
    let en = history::energy_by_source(m, &s.p, &s.x);
    let tot: f64 = en.values().sum();
    let n = history::people(s.year);
    (tot / n / 1000.0, move |k: &str| en.get(k).copied().unwrap_or(0.0) / tot.max(1e-300))
}

/// What one year's energy was for, a head (MJ).
#[derive(Default)]
struct Year {
    /// heat by use, then by the source it came from
    heat_use: BTreeMap<String, BTreeMap<String, f64>>,
    /// energy_by_source, by source
    by_source: BTreeMap<String, f64>,
    /// fuel burnt at its heating value: in the burn rows, and taken as a material, by source
    fuel_burnt: BTreeMap<String, f64>,
    fuel_material: BTreeMap<String, f64>,
    /// fuel made by rows that take no fuel (coal dressed from its ore, wood cut), at its heating value, by
    /// source: the fuel the economy drew, the check on the two above
    fuel_primary: BTreeMap<String, f64>,
    /// warmth's rows and their shares of warmth
    warmth_rows: Vec<(String, f64)>,
    work_use: BTreeMap<String, f64>,
    work_make: BTreeMap<String, f64>,
    /// the engines' heat in, MJ a head
    engine_heat: f64,
    /// the heat the burn rows (and electric heat) delivered, against the sum of the uses
    heat_made: f64,
    heat_used: f64,
}

/// The heating value of a good, MJ/kg, as rules::furnace_rows reckons it.
fn lhv(d: &Data, m: &Menu, g: usize) -> f64 {
    let lhv_t = match &m.goods[g].kind {
        Kind::Compound(ci) => energy::lhv_thermo(d, Sp::C(*ci)),
        Kind::Mix(c) if c.len() == 1 && c[0].1 == Form::Metal => energy::lhv_thermo(d, Sp::E(c[0].0)),
        Kind::Mix(c) if c.len() == 1 => d.cp.canonical(c[0].0, c[0].1.role()).and_then(|ci| energy::lhv_thermo(d, Sp::C(ci))),
        _ => None,
    };
    energy::burn(d, &m.goods[g].atoms, lhv_t).lhv
}

fn is_burn(m: &Menu, r: usize) -> bool {
    m.rows[r].class == "furnace" && m.rows[r].name.starts_with("burn ")
}

fn report(e: &Setup, m: &Menu, s: &Solve) -> Year {
    let n = history::people(s.year);
    let x = &s.x;
    let mut y = Year::default();
    for (k, v) in history::energy_by_source(m, &s.p, x) {
        y.by_source.insert(k.to_string(), v / n);
    }
    // each burn row's source, as energy_by_source names it (asked with that row alone)
    let source_of = |r: usize| -> String {
        let mut xr = vec![0.0; m.rows.len()];
        xr[r] = 1.0;
        history::energy_by_source(m, &s.p, &xr).keys().next().map(|k| k.to_string()).unwrap_or_else(|| "none".into())
    };
    // the fuels: what any burn row burns, each with the source of a burn row that burns it
    let mut fuel: BTreeMap<usize, String> = BTreeMap::new();
    for r in 0..m.rows.len() {
        if is_burn(m, r) {
            if let Some(i) = m.rows[r].ins.iter().find(|i| !m.goods[i.0].is_free()) {
                if !fuel.contains_key(&i.0) {
                    fuel.insert(i.0, source_of(r));
                }
            }
        }
    }
    let kind = kinds::of_menu(m, &e.d, &e.pr);
    let kname = |r: usize| kind[r].map(|k| kinds::all()[k].name.clone()).unwrap_or_else(|| "no kind".into());

    // the bands, hottest first
    let mut bands: Vec<(u32, usize)> = m.goods.iter().enumerate().filter_map(|(g, gd)| if let Kind::Heat(b) = gd.kind { Some((b, g)) } else { None }).collect();
    bands.sort_by(|a, b| b.0.cmp(&a.0));
    let band_of: BTreeMap<usize, u32> = bands.iter().map(|&(b, g)| (g, b)).collect();
    // each band's supply by source; the cascade passes the band above's mix down
    let mut mix: BTreeMap<u32, BTreeMap<String, f64>> = BTreeMap::new();
    let cascade = |r: usize| m.rows[r].class == "furnace" && m.rows[r].name.starts_with("heat at ");
    for &(b, g) in &bands {
        let mut sup: BTreeMap<String, f64> = BTreeMap::new();
        for (r, row) in m.rows.iter().enumerate() {
            if x[r] <= 0.0 {
                continue;
            }
            let q = row.out_of(g) * x[r];
            if q <= 0.0 {
                continue;
            }
            if cascade(r) {
                let above = band_of[&row.ins[0].0];
                let ma = mix.get(&above).cloned().unwrap_or_default();
                for (k, v) in ma {
                    *sup.entry(k).or_insert(0.0) += q * v;
                }
            } else if is_burn(m, r) {
                *sup.entry(source_of(r)).or_insert(0.0) += q;
                y.heat_made += q / n;
            } else {
                let k = if row.name.starts_with("electric heat") { "electric heat".to_string() } else { format!("heat out of {}", row.class) };
                *sup.entry(k).or_insert(0.0) += q;
                y.heat_made += q / n;
            }
        }
        let tot: f64 = sup.values().sum();
        mix.insert(b, sup.into_iter().map(|(k, v)| (k, v / tot.max(1e-300))).collect());
    }
    // the uses: every row that takes heat but the cascade
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 || cascade(r) {
            continue;
        }
        for &(g, q) in &row.ins {
            let Some(&b) = band_of.get(&g) else { continue };
            let u = q * x[r] / n;
            let label = if row.class == "warmth" {
                "warmth".to_string()
            } else if row.class == "food" {
                format!("food: {}", row.name)
            } else if row.class == "way" && row.name.starts_with("washed") {
                "laundry".to_string()
            } else if row.class == "way" {
                format!("services: {}", row.name)
            } else if row.class == "engine" {
                y.engine_heat += u;
                format!("engines: {}", row.name)
            } else {
                let k = kname(r);
                if ["ironworks", "steelmaking", "ceramics and glass", "lime and cement", "salt works", "charcoal and coke", "roasting and smelting"].contains(&k.as_str()) {
                    k
                } else {
                    format!("the rest: {k}")
                }
            };
            y.heat_used += u;
            let e = y.heat_use.entry(label).or_default();
            for (k, v) in &mix[&b] {
                *e.entry(k.clone()).or_insert(0.0) += u * v;
            }
        }
    }
    // warmth's rows
    if let Some(wg) = m.good("prod:warmth") {
        let tot: f64 = m.rows.iter().enumerate().map(|(r, row)| row.out_of(wg) * x[r]).sum();
        for (r, row) in m.rows.iter().enumerate() {
            let q = row.out_of(wg) * x[r];
            if q > 0.0 {
                y.warmth_rows.push((row.name.clone(), q / tot));
            }
        }
        y.warmth_rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    }
    // fuel at its heating value: in the burn rows, taken as a material (by a row that makes no fuel), and
    // as drawn (made by a row that takes no fuel)
    for (r, row) in m.rows.iter().enumerate() {
        if x[r] <= 0.0 {
            continue;
        }
        let makes_fuel = row.outs.iter().any(|o| fuel.contains_key(&o.0));
        for &(g, q) in &row.ins {
            if let Some(src) = fuel.get(&g) {
                let mj = q * x[r] * lhv(&e.d, m, g) / n;
                if is_burn(m, r) {
                    *y.fuel_burnt.entry(src.clone()).or_insert(0.0) += mj;
                } else if !makes_fuel {
                    *y.fuel_material.entry(format!("{src}: {}", m.goods[g].name)).or_insert(0.0) += mj;
                }
            }
        }
        if !row.ins.iter().any(|i| fuel.contains_key(&i.0)) {
            for &(g, q) in &row.outs {
                if let Some(src) = fuel.get(&g) {
                    *y.fuel_primary.entry(format!("{src}: {}", m.goods[g].name)).or_insert(0.0) += q * x[r] * lhv(&e.d, m, g) / n;
                }
            }
        }
    }
    // work: who takes it, who makes it
    if let Some(w) = m.goods.iter().position(|g| matches!(g.kind, Kind::Work)) {
        for (r, row) in m.rows.iter().enumerate() {
            if x[r] <= 0.0 {
                continue;
            }
            let q_in = row.in_of(w) * x[r] / n;
            if q_in > 0.0 {
                let k = kname(r);
                let label = if row.class == "crop" {
                    format!("crops: by {}", row.name.split(" by ").nth(1).unwrap_or("?"))
                } else if row.name == "mill and bake" {
                    "mill and bake".to_string()
                } else if row.name.starts_with("blast furnace") {
                    "the blast furnace's blowing".to_string()
                } else if k == "cloth" {
                    "cloth".to_string()
                } else if ["open pits and quarries", "placers and bogs", "underground mines", "wells and brines"].contains(&k.as_str()) {
                    format!("mines: {k}")
                } else if ["crushing", "picking", "gravity and washing", "magnets and flotation"].contains(&k.as_str()) {
                    format!("crushing and concentrating: {k}")
                } else {
                    format!("the rest: {} ({k})", row.name)
                };
                *y.work_use.entry(label).or_insert(0.0) += q_in;
            }
            let q_out = row.out_of(w) * x[r] / n;
            if q_out > 0.0 {
                *y.work_make.entry(row.name.clone()).or_insert(0.0) += q_out;
            }
        }
    }
    y
}

fn get(m: &BTreeMap<String, f64>, k: &str) -> f64 {
    m.get(k).copied().unwrap_or(0.0)
}

/// Two maps side by side, MJ a head, sorted by the larger of the two; small lines folded into one.
fn table(title: &str, a: &BTreeMap<String, f64>, b: &BTreeMap<String, f64>, floor: f64) {
    let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.sort_by(|x, y| (get(b, y).max(get(a, y))).partial_cmp(&get(b, x).max(get(a, x))).unwrap());
    println!("  {title}  (MJ a head; before | after)");
    let (mut sa, mut sb, mut fa, mut fb, mut nf) = (0.0, 0.0, 0.0, 0.0, 0);
    for k in keys {
        let (x, y) = (get(a, k), get(b, k));
        sa += x;
        sb += y;
        if x.max(y) < floor {
            fa += x;
            fb += y;
            nf += 1;
            continue;
        }
        println!("    {:<70} {:>10.2} | {:>10.2}", k, x, y);
    }
    if nf > 0 {
        println!("    {:<70} {:>10.2} | {:>10.2}", format!("({nf} lines under {floor} MJ)"), fa, fb);
    }
    println!("    {:<70} {:>10.2} | {:>10.2}", "sum", sa, sb);
}

fn print_side(a: &Year, b: &Year) {
    let flat = |y: &Year| -> BTreeMap<String, f64> { y.heat_use.iter().map(|(k, v)| (k.clone(), v.values().sum())).collect() };
    table("energy by use: the heat each use takes, traced to the burn rows", &flat(a), &flat(b), 1.0);
    let by_src = |y: &Year| -> BTreeMap<String, f64> {
        let mut o = BTreeMap::new();
        for (u, v) in &y.heat_use {
            let grp = if u == "warmth" { "warmth" } else if u.starts_with("food") { "food" } else if u == "laundry" { "laundry" } else if u.starts_with("services") { "other services" } else if u.starts_with("engines") { "engines" } else { "industry and the rest" };
            for (s, q) in v {
                *o.entry(format!("{grp} <- {s}")).or_insert(0.0) += q;
            }
        }
        o
    };
    table("the same, grouped, by the source of its heat", &by_src(a), &by_src(b), 0.5);
    println!("  check: heat made (burn and electric heat) {:.2} | {:.2} MJ a head; heat used {:.2} | {:.2}; energy_by_source's fuel heat {:.2} | {:.2}",
        a.heat_made, b.heat_made, a.heat_used, b.heat_used, fuel_heat(a), fuel_heat(b));
    println!("  warmth's rows (share of warmth): before {} | after {}", rows_line(&a.warmth_rows), rows_line(&b.warmth_rows));
    println!("  the engines' heat: {:.2} | {:.2} MJ a head", a.engine_heat, b.engine_heat);
    table("energy by source, as energy_by_source counts it (heat delivered, work made)", &a.by_source, &b.by_source, 0.0);
    table("fuel burnt in the burn rows at its heating value, by source", &a.fuel_burnt, &b.fuel_burnt, 0.0);
    table("fuel taken as a material at its heating value (by rows that make no fuel)", &a.fuel_material, &b.fuel_material, 0.5);
    table("fuel drawn, made by rows that take no fuel, at its heating value (the check)", &a.fuel_primary, &b.fuel_primary, 0.5);
    table("work by the rows that take it", &a.work_use, &b.work_use, 0.5);
    table("work by the rows that make it", &a.work_make, &b.work_make, 0.0);
}

fn fuel_heat(y: &Year) -> f64 {
    y.by_source.iter().filter(|(k, _)| !["muscle", "water", "wind", "sun", "nuclear", "other"].contains(&k.as_str())).map(|x| x.1).sum()
}

fn rows_line(v: &[(String, f64)]) -> String {
    v.iter().take(4).map(|(n, s)| format!("{n} {:.3}", s)).collect::<Vec<_>>().join("; ")
}

/// The ruler of England and Wales beside both: energy a head, and its coal.
fn ruler_lines(y: i32, a: &Year, b: &Year) {
    let t = rulers::table();
    let (Some(en), Some(cs)) = (t.ruler("energy_gj_ew"), t.ruler("coal_share_ew")) else { return };
    let at = |r: &rulers::Ruler| r.points().iter().find(|p| p.0 == y).map(|p| p.1);
    let tot = |v: &Year| v.by_source.values().sum::<f64>() / 1000.0;
    let fuel_hv = |v: &Year| (v.fuel_burnt.values().sum::<f64>() + v.fuel_material.values().sum::<f64>()) / 1000.0;
    let coal_hv = |v: &Year| (get(&v.fuel_burnt, "coal") + v.fuel_material.iter().filter(|x| x.0.starts_with("coal:")).map(|x| x.1).sum::<f64>()) / 1000.0;
    match (at(en), at(cs)) {
        (Some(g), Some(s)) => {
            println!("  the ruler ({}, {}): {g} GJ a head, coal's share {s}, so coal {:.1} GJ a head", en.key, en.region, g * s);
            println!("    matter, energy_by_source: {:.2} | {:.2} GJ a head ({:.2} | {:.2} of the ruler)", tot(a), tot(b), tot(a) / g, tot(b) / g);
            println!("    matter, fuel at its heating value (burnt and as material): {:.2} | {:.2} GJ; coal at its heating value {:.2} | {:.2} GJ ({:.2} | {:.2} of the ruler's coal)",
                fuel_hv(a), fuel_hv(b), coal_hv(a), coal_hv(b), coal_hv(a) / (g * s), coal_hv(b) / (g * s));
            println!("    the ruler's difference: {}", en.difference);
        }
        _ => println!("  the ruler has no point at {y}"),
    }
}

/// Energy a head by source, 1750 to 2050, before and after, side by side, on one scale.
fn picture(path: &std::path::Path, series: &[Vec<BTreeMap<&'static str, f64>>], srcs: &[&str]) {
    let (w, h) = (1400usize, 640usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(10, 10, "Energy a head by source, the generic endowment, every switch off", 2, [0, 0, 0]);
    img.text(10, 34, "GJ a head a year, as history::energy_by_source counts it: heat delivered by fuel, work from muscle, water and wind", 1, [90, 90, 90]);
    let years = history::decades();
    let other = |m: &BTreeMap<&'static str, f64>| m.iter().filter(|(k, _)| !srcs[..9].contains(k)).map(|x| x.1).sum::<f64>();
    let val = |m: &BTreeMap<&'static str, f64>, s: &str| if s == "other" { other(m) } else { m.get(s).copied().unwrap_or(0.0) };
    let top = series.iter().flat_map(|v| v.iter().map(|m| m.values().sum::<f64>())).fold(0.0f64, f64::max);
    let ymax = ((top / 5.0).ceil() * 5.0).max(5.0);
    let (l, t, pw, ph) = (60i64, 70i64, 520i64, 500i64);
    for (pi, (label, v)) in [("before: the rows the old key dropped taken out", &series[0]), ("after: the horse, the wheel, the windmill and the ride in", &series[1])].iter().enumerate() {
        let x0 = l + pi as i64 * (pw + 90);
        img.text(x0 as usize, (t - 18) as usize, label, 1, [0, 0, 0]);
        let colw = pw as f64 / years.len() as f64;
        for (j, m) in v.iter().enumerate() {
            let mut acc = 0.0;
            let a = x0 + (j as f64 * colw) as i64 + 1;
            let b = x0 + ((j + 1) as f64 * colw) as i64 - 2;
            for (si, s) in srcs.iter().enumerate() {
                let q = val(m, s).max(0.0);
                if q <= 0.0 {
                    continue;
                }
                let y1 = t + ph - (acc / ymax * ph as f64) as i64;
                let y0 = t + ph - ((acc + q) / ymax * ph as f64) as i64;
                img.rect(a, y0, b, y1, palette(si));
                acc += q;
            }
            if years[j] % 50 == 0 {
                img.text(a as usize, (t + ph + 8) as usize, &years[j].to_string(), 1, [0, 0, 0]);
            }
        }
        img.frame(x0, t, x0 + pw, t + ph, [0, 0, 0]);
        for k in 0..=5 {
            let yy = t + ph - (k as f64 / 5.0 * ph as f64) as i64;
            img.line(x0 - 5, yy, x0, yy, [0, 0, 0]);
            img.text((x0 - 40).max(0) as usize, (yy - 4) as usize, &format!("{:.0}", ymax * k as f64 / 5.0), 1, [0, 0, 0]);
        }
    }
    let lx = l + 2 * (pw + 90) - 70;
    for (si, s) in srcs.iter().enumerate() {
        let ly = t + 6 + 20 * si as i64;
        img.rect(lx, ly, lx + 20, ly + 10, palette(si));
        img.text((lx + 27) as usize, (ly + 1) as usize, s, 1, [0, 0, 0]);
    }
    img.save(path).ok();
}
