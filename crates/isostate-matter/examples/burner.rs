//! The probe matter-1860-burner: by decade 1850-1950, coal's, oil's and gas's shares of energy as history counts it, energy as
//! history counts it a head, the delivered price a GJ of bituminous coal as mined, crude oil and methane (their goods' prices, the
//! carting lead in them when carting is on), and what takes the crude oil and the methane, and which fuels the furnaces burn.
//!
//!   cargo run --profile work -p isostate-matter --example burner -- [--set p.era.NAME=1 ...] [--land FILE] [--out DIR] [--tag T]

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

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let land: Option<Land> = take(&mut args, "--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let out = PathBuf::from(take(&mut args, "--out").unwrap_or_else(|| ".".into()));
    let tag = take(&mut args, "--tag").unwrap_or_else(|| "run".into());
    let (_, s, rest) = Settings::from_args(&args);
    if !rest.is_empty() {
        panic!("not understood: {rest:?}");
    }
    std::fs::create_dir_all(&out).ok();
    let earth = worlds::load(&worlds::dir().join("others").join("earth.toml"));
    let e = worlds::setup_with(&earth, land.as_ref(), &s);
    let opts = Opts { era: s.era.clone(), ..Opts::default() };
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &opts);
    let coal = rulers::coal_good(&e);
    let crude = e.m.good("min:crude oil");
    let methane = e.m.good("min:methane");
    let mut csv = String::from("year,coal_hist,oil_hist,gas_hist,energy_hist_gj,coal_h_gj,crude_h_gj,methane_h_gj\n");
    println!("{tag}: year coal oil gas (shares of energy as history counts it); energy GJ a head; coal, crude, methane h a GJ delivered");
    for v in solves.iter().filter(|v| (1840..=1950).contains(&v.year)) {
        let me = rulers::measures(&e, v);
        let g = |k: &str| me.get(k).unwrap_or(f64::NAN);
        let gj = |g: Option<usize>| g.map(|g| v.p.p[g] / history::heating_value(&e.d, &e.m, g) * 1000.0).unwrap_or(f64::NAN);
        let (c, o, m) = (gj(coal), gj(crude), gj(methane));
        println!("  {} coal {:.4} oil {:.4} gas {:.4}; {:.2} GJ; coal {:.4} crude {:.4} methane {:.4} h/GJ; burnt {:.2} GJ: oil {:.3} gas {:.3}; drawn {:.2} GJ", v.year, g("coal_share_hist"), g("oil_share_hist"), g("gas_share_hist"), g("energy_hist_gj"), c, o, m,
            g("fuel_burnt_gj"), g("oil_share_of_burnt"), g("gas_share_of_burnt"), g("fuel_drawn_gj"));
        let _ = writeln!(csv, "{},{},{},{},{},{},{},{}", v.year, g("coal_share_hist"), g("oil_share_hist"), g("gas_share_hist"), g("energy_hist_gj"), c, o, m);
        if v.year % 10 == 0 && [1850, 1860, 1870, 1900, 1950].contains(&v.year) {
            let extra: Vec<(&str, Option<usize>)> = ["cpd:CH4", "cpd:C8H18", "cpd:C12H26", "cpd:C16H34", "cpd:C30H62"].iter().map(|k| (*k, e.m.good(k))).collect();
            for (key, gg) in [("crude oil", crude), ("methane", methane)].into_iter().chain(extra) {
                let Some(gg) = gg else { continue };
                let mut takes: Vec<(String, f64)> = e.m.rows.iter().enumerate().filter(|(r, _)| v.x[*r] > 0.0).map(|(r, row)| (row.name.clone(), v.x[r] * row.in_of(gg))).filter(|t| t.1 > 0.0).collect();
                let tot: f64 = takes.iter().map(|t| t.1).sum();
                takes.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                println!("      {key} taken by: {}", takes.iter().take(5).map(|t| format!("{} {:.3}", t.0, t.1 / tot.max(1e-300))).collect::<Vec<_>>().join("; "));
            }
            // the furnaces' fuel, MJ of fuel burnt by the good burnt, shares
            let mut by: BTreeMap<String, f64> = BTreeMap::new();
            for (r, row) in e.m.rows.iter().enumerate() {
                if v.x[r] <= 0.0 || row.class != "furnace" {
                    continue;
                }
                let f = row.ins.first().map(|i| i.0).unwrap();
                if e.m.goods[f].atoms.len() != e.d.el.n() || !row.name.starts_with("burn ") {
                    continue;
                }
                *by.entry(e.m.goods[f].name.clone()).or_default() += v.x[r] * row.in_of(f) * history::heating_value(&e.d, &e.m, f);
            }
            let tot: f64 = by.values().sum();
            let mut l: Vec<(String, f64)> = by.into_iter().collect();
            l.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            println!("      furnaces burn: {}", l.iter().take(6).map(|t| format!("{} {:.3}", t.0, t.1 / tot.max(1e-300))).collect::<Vec<_>>().join("; "));
        }
    }
    let books = solves.iter().map(|v| v.books.0.max(v.books.1)).fold(0.0, f64::max);
    let unmet: usize = solves.iter().map(|v| v.unmet.len()).sum();
    println!("checks: atoms {:.1e}, books {books:.1e}, unmet goods {unmet}", history::atoms(&e.m, e.d.el.n()));
    std::fs::write(out.join(format!("burner-{tag}.csv")), csv).unwrap();
}
