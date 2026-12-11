//! The plant bills (docs/designs/matter-plant-bills.md) priced: each bill's value in hours at the prices of
//! 1750 and of 1900, and its yearly charge, (r + 1/life) times that value, r being `p.era.r`; each row with a
//! bill, that charge times its output beside the plant hours it states today; and the coverage of the rows
//! at work in the history run at 1750, 1850 and 1900. Nothing here turns a bill on: the run is every era
//! switch as `--set` gives it (all off by default), and the bills are only priced beside it.
//!
//! cargo run --profile work -p isostate-matter --example plant_bills -- [--set p.NAME=V ...] [--world FILE] [--out DIR]
//!
//! --world FILE takes a world of data/worlds/ in place of Earth; the region is the generic endowment. The
//! prices are the history run's own (`Solve.p`), at work in that decade; a good with no price makes a bill
//! with no price, printed so, never as nought. The core's other rate, 0.12, is printed beside r.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::picture::{palette, Image};
use isostate_matter::plant_bills::{self, Bill};
use isostate_matter::principles::{self, Principles};
use isostate_matter::worlds::{self, Setup};
use isostate_matter::Menu;

/// A bill's value in hours a unit of good a year of capacity, at prices `p`: its goods at their prices and
/// its building hours; None where a good has no price.
fn value(m: &Menu, pr: &Principles, b: &Bill, p: &[f64]) -> Option<f64> {
    let mut v = b.build_hours;
    for (k, q) in &b.goods {
        let (g, _) = plant_bills::good_of(m, pr, k)?;
        let x = p[g];
        if !x.is_finite() {
            return None;
        }
        v += q * x;
    }
    Some(v)
}

fn fmt(x: Option<f64>) -> String {
    match x {
        Some(v) if v.is_finite() => format!("{v:.3e}"),
        _ => "no price".into(),
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-plant-bills").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let mut settings = principles::Settings::default();
    for w in args.windows(2).filter(|w| w[0] == "--set" && w[1].starts_with("p.")) {
        let (k, v) = w[1][2..].split_once('=').expect("--set wants p.name=value");
        settings.set(k, v.parse().unwrap_or_else(|_| panic!("{v} is not a number"))).unwrap_or_else(|e| panic!("{e}"));
    }
    let r = settings.era.r;
    let wf = worlds::load(&get("--world").map(PathBuf::from).unwrap_or_else(|| worlds::dir().join("others").join("earth.toml")));
    let e: Setup = worlds::setup_with(&wf, None, &settings);
    let (m, d, pr) = (&e.m, &e.d, &e.pr);
    println!("world {}, the generic endowment; menu {} goods, {} rows; r = {r} (p.era.r), and 0.12 beside it", wf.name, m.goods.len(), m.rows.len());
    let opts = Opts { era: settings.era.clone(), ..Opts::default() };
    let t = std::time::Instant::now();
    let solves = history::run_with(m, &e.top, d, pr, &opts);
    println!("the history run: {} decades in {:.1} s", solves.len(), t.elapsed().as_secs_f64());
    let at = |y: i32| -> &Solve { solves.iter().find(|s| s.year == y).unwrap_or_else(|| panic!("no decade {y}")) };

    // ------------------------------------------------------------------ the bills, their value and charge
    let bills = plant_bills::bills();
    let file = plant_bills::file();
    let keys: Vec<Option<&str>> = (0..m.rows.len()).map(|ri| plant_bills::key_for(m, d, pr, ri)).collect();
    let stand_in: Vec<&str> = bills.iter().flat_map(|b| b.goods.iter()).filter(|(k, _)| plant_bills::good_of(m, pr, k).map(|x| x.1).unwrap_or(false))
        .map(|(k, _)| k.as_str()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    if !stand_in.is_empty() {
        println!("machinery this menu has not written, priced as cast iron kilogram for kilogram: {}", stand_in.join(", "));
    }
    println!("\n== each bill, a unit of its good a year: value at the run's prices (hours) and its yearly charge (r + 1/life) x value");
    println!("{:<44} {:>4} {:>5} {:>10} {:>10} {:>10} {:>10} {:>10} {:>10}  {}", "bill", "est", "life", "hours", "value1750", "value1900", "chg1750", "chg1900", "chg1900@.12", "unit");
    let (s1750, s1900) = (at(1750), at(1900));
    let mut charge: BTreeMap<String, (Option<f64>, Option<f64>, Option<f64>)> = BTreeMap::new();
    for b in &bills {
        let v0 = value(m, pr, b, &s1750.p.p);
        let v1 = value(m, pr, b, &s1900.p.p);
        let k = |rate: f64, v: Option<f64>| v.map(|x| (rate + 1.0 / b.life_years) * x);
        let (c0, c1, c12) = (k(r, v0), k(r, v1), k(0.12, v1));
        charge.insert(b.key.clone(), (c0, c1, c12));
        let unit = plant_bills::data_of(&b.key).map(|x| x.unit.as_str()).filter(|u| !u.is_empty())
            .or_else(|| plant_bills::data_of(&b.key).and_then(|x| x.from.as_deref()).and_then(plant_bills::data_of).map(|x| x.unit.as_str())).unwrap_or("");
        println!("{:<44} {:>4} {:>5.1} {:>10.3e} {:>10} {:>10} {:>10} {:>10} {:>10}  {}", b.key, if b.estimated { "est" } else { "src" }, b.life_years, b.build_hours, fmt(v0), fmt(v1), fmt(c0), fmt(c1), fmt(c12), unit);
    }
    // the same bills' goods, so a reader sees what the value is made of
    println!("\n== each bill's goods a unit of its good a year (and building hours)");
    for b in &bills {
        let g: Vec<String> = b.goods.iter().map(|(k, q)| format!("{k} {q:.3e}")).collect();
        println!("{:<44} {}; hours {:.3e}; least {:.3e} a year", b.key, g.join(", "), b.build_hours, b.least);
    }

    // ------------------------------------------------------------------ each row: the charge against today's plant hours
    let mut csv = String::from("row,bill,estimated,out,plant_h,charge_1750_h,charge_1900_h,ratio_1900,x_1750,x_1850,x_1900\n");
    let mut by_bill: BTreeMap<&str, Vec<(f64, f64, f64)>> = BTreeMap::new(); // (plant a unit, charge 1900 a unit, x 1900)
    for (ri, row) in m.rows.iter().enumerate() {
        let Some(k) = keys[ri] else { continue };
        let q = row.out_of(row.main);
        let (c0, c1, _) = charge[k];
        let est = bills.iter().find(|b| b.key == k).map(|b| b.estimated).unwrap_or(true);
        let ch0 = c0.map(|c| c * q);
        let ch1 = c1.map(|c| c * q);
        let ratio = ch1.map(|c| c / row.plant);
        let _ = writeln!(csv, "\"{}\",\"{k}\",{est},{q:.6e},{:.6e},{},{},{},{:.6e},{:.6e},{:.6e}", row.name.replace('"', "'"), row.plant, fmt(ch0), fmt(ch1),
            ratio.map(|x| format!("{x:.4e}")).unwrap_or_else(|| "no price".into()), at(1750).x[ri], at(1850).x[ri], s1900.x[ri]);
        if q > 0.0 {
            by_bill.entry(k).or_default().push((row.plant / q, c1.unwrap_or(f64::NAN), s1900.x[ri]));
        }
    }
    std::fs::write(out.join("rows.csv"), &csv).unwrap();
    println!("\n== by bill, its rows: today's plant hours a unit (median of its rows), the yearly charge a unit at 1900, and the ratio (every row in {})",
        out.join("rows.csv").display());
    println!("{:<44} {:>6} {:>12} {:>12} {:>10} {:>8}", "bill", "rows", "plant/unit", "chg1900/unit", "ratio", "at work");
    let mut picture_rows = Vec::new();
    for b in &bills {
        let Some(v) = by_bill.get(b.key.as_str()) else { continue };
        let pl = median(v.iter().map(|x| x.0).collect());
        let c1 = v.first().map(|x| x.1).unwrap_or(f64::NAN);
        let n_work = v.iter().filter(|x| x.2 > 0.0).count();
        println!("{:<44} {:>6} {:>12.3e} {:>12} {:>10} {:>8}", b.key, v.len(), pl, fmt(Some(c1)), if c1.is_finite() { format!("{:.2}", c1 / pl) } else { "no price".into() }, n_work);
        let (c0, _, _) = charge[&b.key];
        picture_rows.push((b.key.clone(), b.estimated, pl, c0.unwrap_or(f64::NAN), c1));
    }

    // ------------------------------------------------------------------ coverage
    let kinds_with: std::collections::BTreeSet<&str> = file.bill.iter().map(|b| b.kind.as_str()).collect();
    let n_src = bills.iter().filter(|b| !b.estimated).count();
    println!("\n== coverage");
    println!("bills: {} ({} sourced, {} estimated); kinds with a bill: {} of {}", bills.len(), n_src, bills.len() - n_src, kinds_with.len(), isostate_matter::kinds::all().len());
    println!("rows with a bill: {} of {}", keys.iter().filter(|k| k.is_some()).count(), m.rows.len());
    for y in [1750, 1850, 1900] {
        let s = at(y);
        let (mut n, mut nb, mut ph, mut phb, mut ch, mut che, mut nopr) = (0, 0, 0.0, 0.0, 0.0, 0.0, 0);
        for (ri, row) in m.rows.iter().enumerate() {
            let x = s.x[ri];
            if x <= 0.0 {
                continue;
            }
            n += 1;
            ph += x * row.plant;
            if let Some(k) = keys[ri] {
                nb += 1;
                phb += x * row.plant;
                let c = if y < 1825 { charge[k].0 } else { charge[k].1 };
                match c {
                    Some(c) => {
                        let v = x * c * row.out_of(row.main);
                        ch += v;
                        if bills.iter().find(|b| b.key == k).map(|b| b.estimated).unwrap_or(true) {
                            che += v;
                        }
                    }
                    None => nopr += 1,
                }
            }
        }
        let hours: f64 = m.rows.iter().enumerate().map(|(ri, row)| s.x[ri] * row.hours()).sum();
        println!("{y}: rows at work {n}, with a bill {nb}; plant hours at work {ph:.4e} ({:.1} % of all hours), of which on rows with a bill {:.1} %; yearly charge of those rows {ch:.4e} h (at {} prices), {:.1} % of it on estimated bills{}",
            100.0 * ph / hours, 100.0 * phb / ph.max(1e-300), if y < 1825 { 1750 } else { 1900 }, 100.0 * che / ch.max(1e-300),
            if nopr > 0 { format!("; {nopr} rows at work whose bill has no price") } else { String::new() });
    }
    println!("kinds with no bill keep their plant hours: {}", isostate_matter::kinds::all().iter().map(|k| k.name.as_str()).filter(|k| !kinds_with.contains(k)).collect::<Vec<_>>().join(", "));

    // ------------------------------------------------------------------ the picture
    picture(&picture_rows, r, &out.join("charges.png"));
    println!("\npicture: {}", out.join("charges.png").display());
}

/// By bill, on a log scale of hours a unit of good: today's plant hours (the median of its rows), and the
/// yearly charge a unit at 1750's and 1900's prices.
fn picture(rows: &[(String, bool, f64, f64, f64)], r: f64, path: &std::path::Path) {
    let (w, rh, top, left, right) = (1500usize, 34usize, 110usize, 560usize, 40usize);
    let h = top + rows.len() * rh + 90;
    let mut img = Image::new(w, h, [255, 255, 255]);
    let ink = [40, 40, 40];
    img.text(20, 16, "PLANT BILLS: THE YEARLY CHARGE A UNIT AGAINST TODAY'S PLANT HOURS", 3, ink);
    img.text(20, 46, &format!("HOURS A UNIT OF THE ROW'S GOOD, LOG SCALE; CHARGE = (R + 1/LIFE) X VALUE, R = {r}; EARTH, GENERIC ENDOWMENT"), 2, ink);
    let vals: Vec<f64> = rows.iter().flat_map(|x| [x.2, x.3, x.4]).filter(|v| v.is_finite() && *v > 0.0).collect();
    let lo = vals.iter().cloned().fold(f64::INFINITY, f64::min).log10().floor();
    let hi = vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max).log10().ceil();
    let span = (hi - lo).max(1.0);
    let xof = |v: f64| left as f64 + (v.log10() - lo) / span * (w - left - right) as f64;
    for k in 0..=(span as i64) {
        let x = xof(10f64.powf(lo + k as f64)) as i64;
        img.line(x, top as i64 - 10, x, (top + rows.len() * rh) as i64, [215, 215, 215]);
        img.text(x as usize - 12, top + rows.len() * rh + 8, &format!("1E{}", lo as i64 + k), 2, ink);
    }
    let cols = [[120, 120, 120], palette(0), palette(1)];
    for (i, (k, est, pl, c0, c1)) in rows.iter().enumerate() {
        let y = top + i * rh + rh / 2;
        let label: String = format!("{}{}", k.to_uppercase(), if *est { " (EST)" } else { "" });
        img.text(10, y - 5, &label.chars().take(68).collect::<String>(), 2, ink);
        img.line(left as i64, y as i64, (w - right) as i64, y as i64, [235, 235, 235]);
        for (j, v) in [*pl, *c0, *c1].iter().enumerate() {
            if v.is_finite() && *v > 0.0 {
                let x = xof(*v) as i64;
                if j == 0 {
                    img.rect(x - 3, y as i64 - 9, x + 4, y as i64 + 10, cols[j]);
                } else {
                    img.rect(x - 6, y as i64 - 6 + (j as i64 - 1) * 4, x + 7, y as i64 + 3 + (j as i64 - 1) * 4, cols[j]);
                }
            }
        }
    }
    let ly = top + rows.len() * rh + 40;
    for (j, s) in ["TODAY'S PLANT HOURS (MEDIAN OF THE BILL'S ROWS)", "CHARGE AT 1750 PRICES", "CHARGE AT 1900 PRICES"].iter().enumerate() {
        let x = 20 + j * 480;
        img.rect(x as i64, ly as i64, x as i64 + 14, ly as i64 + 14, cols[j]);
        img.text(x + 22, ly + 2, s, 2, ink);
    }
    img.save(path).unwrap();
}
