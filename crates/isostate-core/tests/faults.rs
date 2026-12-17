//! The watcher of faults and the labour report (`faults.rs`,
//! docs/rules/faults.md): off, the sweep writes what it wrote; on, it only
//! reads; each detector finds a fault planted in a year's table and says
//! where; the floors are kept; the carriage it reads is the trade's own; and
//! the labour report's groups of hands add up to all hands.
//!
//! The two short sweeps are played under the game's rules with six families,
//! to 1755, on the sweep's default land; nothing here leans on that island's
//! history but the comparison of a run with itself.

#![allow(non_snake_case)]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use isostate_core::accounts::Flow;
use isostate_core::faults::{self, Found, Kind, Purse, Wanting, YearTable};
use isostate_core::{default_content, default_params, sim};
use serde_json::Value;

// ---------------------------------------------------------------- the sweep, off and on

/// Every file a sweep wrote, by name.
type Files = HashMap<String, String>;

fn read_dir(dir: &PathBuf) -> Files {
    std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).map(|p| (p.file_name().unwrap().to_string_lossy().to_string(), std::fs::read_to_string(&p).unwrap())).collect()
}

/// The same sweep without the flag and with it, written into the same
/// directory one after the other (so that the paths it names are the same).
fn pair() -> &'static (Files, Files) {
    static PAIR: OnceLock<(Files, Files)> = OnceLock::new();
    PAIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("isostate-faults-test-{}", std::process::id()));
        let out = dir.to_str().unwrap().to_string();
        let run = |faults: bool| -> Files {
            let _ = std::fs::remove_dir_all(&dir);
            let mut args: Vec<String> = ["--seeds", "1,2", "--rules", "game", "--families", "6", "--end-year", "1755", "--out", &out, "--quiet"].iter().map(|s| s.to_string()).collect();
            if faults {
                args.push("--faults".to_string());
            }
            isostate_core::sweep::command(&args, false).expect("the sweep runs");
            read_dir(&dir)
        };
        let off = run(false);
        let on = run(true);
        let _ = std::fs::remove_dir_all(&dir);
        (off, on)
    })
}

/// The speed group's facts: each run's own times, which differ from one run
/// of the same binary to the next.
const SPEED: [&str; 2] = ["seconds", "cpu_seconds"];

/// A file with the times masked, and nothing else:
/// - `facts.csv`: the cells of the columns `seconds` and `cpu_seconds`;
/// - `facts.json`: each run's `seconds` and its facts `seconds` and
///   `cpu_seconds`, and the command line (`command`, which with the flag
///   names it);
/// - `summary.txt` and `scorecard.txt`: the rows of `seconds` and
///   `cpu_seconds`, and the summary's first line, which says how long the
///   sweep took;
/// - `README.txt`: its first line (the day it was made), the command line,
///   and the line of runs, which says how long they took.
fn masked(name: &str, text: &str) -> String {
    match name {
        "facts.csv" => {
            let mut lines = text.lines();
            let head: Vec<&str> = lines.next().unwrap().split(',').collect();
            // the setting's label is not quoted here (no --set), so the columns split plainly
            let speed: Vec<usize> = head.iter().enumerate().filter(|(_, h)| SPEED.contains(h)).map(|(i, _)| i).collect();
            assert_eq!(speed.len(), 2, "facts.csv has both times");
            let mut out = head.join(",") + "\n";
            for l in lines {
                let mut cells: Vec<String> = l.split(',').map(String::from).collect();
                for &i in &speed {
                    cells[i] = "TIME".into();
                }
                out += &(cells.join(",") + "\n");
            }
            out
        }
        "facts.json" => {
            let mut v: Value = serde_json::from_str(text).unwrap();
            v["command"] = Value::Null;
            for run in v["runs"].as_array_mut().unwrap() {
                run["seconds"] = Value::Null;
                for s in SPEED {
                    run["facts"][s] = Value::Null;
                }
            }
            v.to_string()
        }
        "summary.txt" | "scorecard.txt" => text
            .lines()
            .enumerate()
            .map(|(i, l)| {
                let first = l.split_whitespace().next().unwrap_or("");
                if SPEED.contains(&first) || (name == "summary.txt" && i == 0) { "TIME".to_string() } else { l.to_string() }
            })
            .collect::<Vec<_>>()
            .join("\n"),
        "README.txt" => text
            .lines()
            .enumerate()
            .map(|(i, l)| if i == 0 || l.starts_with("command:") || l.starts_with("runs:") { "TIME".to_string() } else { l.to_string() })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => text.to_string(),
    }
}

/// The section the flag adds at the end of the summary.
const SECTION: &str = "\nFaults and labour (";

#[test]
fn off_or_on_every_file_written_before_is_the_same() {
    let (off, on) = pair();
    // the flag adds two files and writes no other
    let mut names_off: Vec<&String> = off.keys().collect();
    let mut names_on: Vec<&String> = on.keys().filter(|n| !["faults.csv", "labour.csv"].contains(&n.as_str())).collect();
    names_off.sort();
    names_on.sort();
    assert_eq!(names_off, names_on);
    assert!(on.contains_key("faults.csv") && on.contains_key("labour.csv"));
    assert!(!off["summary.txt"].contains(SECTION), "without the flag there is no section");
    for name in names_off {
        let mut b = on[name].clone();
        if name == "summary.txt" {
            let at = b.find(SECTION).expect("the section is in the summary");
            b.truncate(at);
        }
        assert_eq!(masked(name, &off[name]), masked(name, &b), "{name} differs with the flag (the times and the command masked)");
    }
}

#[test]
fn the_watcher_only_reads() {
    let (off, on) = pair();
    let facts = |t: &str| -> Vec<(u64, serde_json::Map<String, Value>)> {
        let v: Value = serde_json::from_str(t).unwrap();
        v["runs"].as_array().unwrap().iter().map(|r| (r["seed"].as_u64().unwrap(), r["facts"].as_object().unwrap().clone())).collect()
    };
    let (a, b) = (facts(&off["facts.json"]), facts(&on["facts.json"]));
    assert_eq!(a.len(), 2);
    for ((sa, fa), (sb, fb)) in a.iter().zip(&b) {
        assert_eq!(sa, sb);
        assert_eq!(fa.len(), fb.len());
        for (name, v) in fa {
            if !SPEED.contains(&name.as_str()) {
                assert_eq!(Some(v), fb.get(name), "seed {sa}: {name} moved with the watcher on");
            }
        }
    }
}

#[test]
fn the_labour_report_s_hands_add_up_to_all_hands() {
    let (_, on) = pair();
    let mut lines = on["labour.csv"].lines();
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    let col = |n: &str| head.iter().position(|h| *h == n).unwrap_or_else(|| panic!("labour.csv has {n}"));
    let groups: Vec<usize> = ["land", "pits", "works", "services", "carting", "ways", "state"].iter().map(|g| col(&format!("hands_{g}"))).collect();
    let all = col("hands_all");
    let mut first_decade = 0;
    for l in lines {
        // the setting's label is quoted, with a comma in it: split after it
        let rest = &l[l.rfind('"').unwrap() + 2..];
        let cells: Vec<f64> = rest.split(',').map(|c| c.parse().unwrap_or(f64::NAN)).collect();
        // the head counts the label as one column
        let at = |i: usize| cells[i - 1];
        if at(col("year")) != 1750.0 {
            continue;
        }
        first_decade += 1;
        let sum: f64 = groups.iter().map(|&i| at(i)).sum();
        // within the printed rounding (six figures): the books' rounding is finer
        assert!((sum - at(all)).abs() <= 1e-5 * at(all), "the groups sum to {sum}, all hands {}", at(all));
        assert!(at(all) > 1000.0, "some hands at work: {}", at(all));
    }
    assert_eq!(first_decade, 2, "a row for 1750 for each run");
}

#[test]
fn the_summary_gives_counts_worsts_and_the_labour_report() {
    let (_, on) = pair();
    let s = &on["summary.txt"];
    let section = &s[s.find(SECTION).unwrap()..];
    for k in Kind::ALL {
        assert!(section.contains(&format!("  {:<14}", k.word())), "the count of {}", k.word());
    }
    assert!(section.contains("the worst of each kind"));
    assert!(section.contains("the labour report, the median across runs"));
    assert!(section.contains("each machine's cost a unit over the wage"));
    // every row of faults.csv has its ten cells, a comma inside quotes being no cell's end
    for l in on["faults.csv"].lines() {
        let cells = l.split('"').enumerate().map(|(i, part)| if i % 2 == 0 { part.matches(',').count() } else { 0 }).sum::<usize>() + 1;
        assert_eq!(cells, 10, "a row of faults.csv: {l}");
    }
}

// ---------------------------------------------------------------- each detector, a fault planted

fn table(year: i64) -> YearTable {
    YearTable::empty(year, &["Ashby", "Bexley"], &["grain", "iron"])
}

/// The one found of a kind, and where.
fn one(found: &[Found], kind: Kind) -> &Found {
    let of: Vec<&Found> = found.iter().filter(|f| f.kind == kind).collect();
    assert_eq!(of.len(), 1, "one {} found: {found:?}", kind.word());
    of[0]
}

#[test]
fn a_price_cut_tenfold_is_found() {
    let (mut a, mut b) = (table(1800), table(1801));
    for t in [&mut a, &mut b] {
        t.made = vec![50.0; 4];
        t.price = vec![1.0; 4];
    }
    // Bexley's iron, from 2 to 0.15
    a.price[1 * 2 + 1] = 2.0;
    b.price[1 * 2 + 1] = 0.15;
    let found = faults::falls(&a, &b, &[1750, 1750]);
    let f = one(&found, Kind::FallPrice);
    assert_eq!((f.year, f.town.as_str(), f.what.as_str()), (Some(1801), "Bexley", "iron"));
    assert!((f.value - 0.075).abs() < 1e-12 && f.bound == faults::FALL);
    assert!(found.iter().all(|f| f.kind != Kind::FallOutput));
    // a town that neither made nor bought it in one of the two years is not read for its price
    b.made[1 * 2 + 1] = 0.0;
    assert!(faults::falls(&a, &b, &[1750, 1750]).iter().all(|f| f.kind != Kind::FallPrice));
}

#[test]
fn a_make_cut_tenfold_is_found() {
    let (mut a, mut b) = (table(1800), table(1801));
    a.made = vec![100.0, 100.0, 100.0, 100.0];
    b.made = vec![100.0, 100.0, 5.0, 100.0];
    for t in [&mut a, &mut b] {
        t.price = vec![1.0; 4];
    }
    let found = faults::falls(&a, &b, &[1750, 1750]);
    let f = one(&found, Kind::FallOutput);
    assert_eq!((f.year, f.town.as_str(), f.what.as_str()), (Some(1801), "Bexley", "grain"));
    assert!((f.value - 0.05).abs() < 1e-12);
}

#[test]
fn a_fall_under_the_floors_or_in_a_first_year_is_no_fault() {
    let (mut a, mut b) = (table(1800), table(1801));
    for t in [&mut a, &mut b] {
        t.price = vec![1.0; 4];
    }
    // under a unit a month
    a.made = vec![100.0, 100.0, 11.0, 100.0];
    b.made = vec![100.0, 100.0, 0.5, 100.0];
    assert!(faults::falls(&a, &b, &[1750, 1750]).is_empty(), "11 units is under the floor of 12");
    // under a hundredth of the island's make
    a.made = vec![5000.0, 100.0, 40.0, 100.0];
    b.made = vec![5000.0, 100.0, 1.0, 100.0];
    assert!(faults::falls(&a, &b, &[1750, 1750]).is_empty(), "40 of 5,040 is under a hundredth");
    // the same fall above both floors is a fault ...
    a.made = vec![100.0, 100.0, 40.0, 100.0];
    b.made = vec![100.0, 100.0, 1.0, 100.0];
    assert_eq!(faults::falls(&a, &b, &[1750, 1750]).len(), 1);
    // ... but not in a town's first year ...
    a.founded[1] = 1800;
    b.founded[1] = 1800;
    assert!(faults::falls(&a, &b, &[1750, 1750]).is_empty(), "Bexley was founded in 1800");
    a.founded[1] = 1700;
    b.founded[1] = 1700;
    // ... nor in the good's first year of make on the island
    assert!(faults::falls(&a, &b, &[1800, 1750]).is_empty(), "grain was first made in 1800");
    // nor a town that has gone
    b.alive[1] = false;
    assert!(faults::falls(&a, &b, &[1750, 1750]).is_empty());
}

#[test]
fn a_purse_below_nought_is_found() {
    let purses = vec![
        Purse { what: "households", town: "Ashby".into(), value: 120.0 },
        Purse { what: "merchants", town: "Bexley".into(), value: -40.0 },
        // rounding, under a billionth of the money
        Purse { what: "households", town: "Bexley".into(), value: -1e-7 },
        Purse { what: "the treasury", town: String::new(), value: 0.0 },
    ];
    let below = faults::purses_below(&purses, 1e6);
    assert_eq!(below.len(), 1);
    assert_eq!((below[0].what, below[0].town.as_str(), below[0].value), ("merchants", "Bexley", -40.0));
}

fn flow(from: u16, to: u16, good: u16, qty: f32, price: f32, tau: f32) -> Flow {
    Flow { from, to, good, qty, value: qty * price, carting: qty * tau }
}

#[test]
fn prices_apart_by_more_than_carriage_with_stock_in_the_cheaper_are_found() {
    let handling = 0.03;
    let mut t = table(1820);
    // Ashby's grain at 1, Bexley's at 2; a unit of weight costs 0.5 to carry from Ashby
    // to Bexley, so a unit of grain (weight 1) costs 0.5 + 0.03 = 0.53
    t.price = vec![1.0, 3.0, 2.0, 3.0];
    t.weight = vec![1.0, 2.0];
    t.flows = vec![flow(0, 1, 0, 10.0, 1.0, 0.5 + handling as f32 * 1.0)];
    t.stocked = vec![true; 4];
    let found = faults::apart(&t, handling);
    let f = one(&found, Kind::Apart);
    assert_eq!((f.year, f.town.as_str(), f.what.as_str()), (Some(1820), "Ashby to Bexley", "grain"));
    assert!((f.value - 1.0 / 0.53).abs() < 1e-5, "the gap over the carriage: {}", f.value);
    // the carriage read is the flows': 0.5 a unit of weight over the path
    let paths = faults::path_costs(&t, handling);
    assert!((paths[&(0, 1)] - 0.5).abs() < 1e-6);
    // no stock in the cheaper town for some month: not a fault
    t.stocked[0] = false;
    assert!(faults::apart(&t, handling).is_empty());
    // a gap inside the carriage and a tenth: not a fault
    t.stocked[0] = true;
    t.price[2] = 1.0 + 0.53 * 1.09;
    assert!(faults::apart(&t, handling).is_empty());
    // a good not carried between towns: not read
    t.price[2] = 2.0;
    t.traded[0] = false;
    assert!(faults::apart(&t, handling).is_empty());
}

#[test]
fn prices_apart_year_after_year_are_one_spell() {
    let f = |year: i64, value: f64| Found { years: 1, kind: Kind::Apart, year: Some(year), town: "Ashby to Bexley".into(), what: "grain".into(), value, bound: faults::APART };
    let mut sp = faults::Spells::default();
    let mut out = Vec::new();
    // apart in 1820, 1821 and 1822, not in 1823, again in 1824
    out.extend(sp.year(1820, vec![f(1820, 2.0)]));
    out.extend(sp.year(1821, vec![f(1821, 5.0)]));
    out.extend(sp.year(1822, vec![f(1822, 3.0)]));
    assert!(out.is_empty());
    out.extend(sp.year(1823, vec![]));
    out.extend(sp.year(1824, vec![f(1824, 1.5)]));
    out.extend(sp.close());
    assert_eq!(out.len(), 2);
    assert_eq!((out[0].year, out[0].years, out[0].value), (Some(1820), 3, 5.0));
    assert_eq!((out[1].year, out[1].years, out[1].value), (Some(1824), 1, 1.5));
}

#[test]
fn a_good_asked_for_and_bought_by_nobody_for_five_years_is_found() {
    let mut w = Wanting::default();
    let mut found = Vec::new();
    for year in 1830..1836 {
        let mut t = table(year);
        // Ashby asks 20 iron a year from 1830 to 1834 and gets none; then it is sold some
        t.asked[1] = 20.0;
        t.bought[1] = if year < 1835 { 0.0 } else { 3.0 };
        // Bexley asks for grain for four years only
        t.asked[2] = 30.0;
        if year >= 1834 {
            t.asked[2] = 0.0;
        }
        found.extend(w.year(&t));
    }
    found.extend(w.close());
    let f = one(&found, Kind::Wanted);
    assert_eq!((f.year, f.town.as_str(), f.what.as_str(), f.value), (Some(1830), "Ashby", "iron", 5.0));
    // not while the good cannot be had: no method known, and no land to yield it
    let mut w = Wanting::default();
    let mut found = Vec::new();
    for year in 1830..1840 {
        let mut t = table(year);
        t.asked[1] = 20.0;
        t.could[1] = false;
        found.extend(w.year(&t));
    }
    found.extend(w.close());
    assert!(found.is_empty());
    // a spell running when the run ends is counted with the years it has
    let mut w = Wanting::default();
    for year in 1830..1837 {
        let mut t = table(year);
        t.asked[3] = 12.0;
        w.year(&t);
    }
    let f = w.close();
    assert_eq!(f.len(), 1);
    assert_eq!((f[0].town.as_str(), f[0].what.as_str(), f[0].value, f[0].years), ("Bexley", "iron", 7.0, 7));
}

#[test]
fn a_card_whose_output_outweighs_its_materials_is_found() {
    let C = isostate_core::tree::content(&default_params(), default_content()).unwrap();
    let cap = isostate_core::longrun::learn_cap(&default_params());
    let m = C.method_name.iter().position(|n| n == "charcoal_burning").unwrap();
    let named = |found: &[Found]| found.iter().filter(|f| f.what.starts_with("charcoal_burning,")).count();
    assert_eq!(named(&faults::card_mass(&C, cap)), 0, "two of timber make one of charcoal");
    // one card changed: a tenth of the timber
    let mut D = C.clone();
    for g in 0..D.G {
        D.m_in[(m, g)] *= 0.05;
    }
    let found = faults::card_mass(&D, cap);
    assert_eq!(named(&found), 3, "at the card, new and fully learnt: {found:?}");
    let f = found.iter().find(|f| f.what == "charcoal_burning, at the card").unwrap();
    assert!(f.value > faults::MASS_BOUND && f.year.is_none());
    D.m_fixed_inputs[m] = true;
    let fixed = faults::card_mass(&D, cap);
    assert_eq!(named(&fixed), 3);
    for reading in fixed.iter().filter(|r| r.what.starts_with("charcoal_burning,")) {
        assert_eq!(reading.value, f.value);
    }
    // the methods named as taking mass from air or water are not read
    for name in faults::AIR_OR_WATER {
        assert!(found.iter().all(|f| !f.what.starts_with(&format!("{name},"))));
    }
}

#[test]
fn mass_made_from_nothing_in_a_year_is_found() {
    let mut t = table(1840);
    t.method = vec!["smelting".into(), "milling".into(), "services".into()];
    // tonnes made, tonnes of material used
    t.method_mass = vec![Some((10.0, 30.0)), Some((10.0, 9.0)), None];
    let (found, worst) = faults::mass_run(&t);
    let f = one(&found, Kind::MassRun);
    assert_eq!((f.year, f.what.as_str()), (Some(1840), "milling"));
    assert_eq!(worst.unwrap().what, "milling");
    // within two per cent is the three figures' rounding
    t.method_mass[1] = Some((10.0, 9.85));
    assert!(faults::mass_run(&t).0.is_empty());
}

#[test]
fn the_carriage_taken_from_the_books_is_the_trade_s_own() {
    // under the game's rules: the first year, its months watched
    let P = default_params();
    let mut s = sim::start(&P, default_content());
    let year = s.year;
    let mut range: HashMap<(usize, usize), (f64, f64)> = HashMap::new();
    for month in 0..12 {
        sim::run_month(&mut s, month).unwrap();
        let st = &s.st;
        for i in (0..st.T_max).filter(|&i| st.town_active[i]) {
            for j in (0..st.T_max).filter(|&j| j != i && st.town_active[j]) {
                let c = st.town_cost[(i, j)];
                if c.is_finite() {
                    let v = isostate_core::carriage::freight_at(st, &s.params, i) * c;
                    let e = range.entry((i, j)).or_insert((f64::INFINITY, f64::NEG_INFINITY));
                    *e = (e.0.min(v), e.1.max(v));
                }
            }
        }
    }
    sim::end_year(&mut s);
    let t = faults::year_table(&s, year).expect("the books are on under the game's rules");
    let paths = faults::path_costs(&t, s.params.handling);
    assert!(!paths.is_empty(), "the trade carried something in the first year");
    for ((i, j), v) in paths {
        let (lo, hi) = range[&(i, j)];
        // a mean of the months' own, weighted by what each carried; the books keep single precision
        assert!(v >= lo * (1.0 - 1e-4) && v <= hi * (1.0 + 1e-4), "{i} to {j}: {v} outside the months' {lo} .. {hi}");
    }
}

#[test]
fn the_kinds_read_back_from_their_words() {
    for k in Kind::ALL {
        assert_eq!(Kind::from_word(k.word()), Some(k));
    }
    let csv = "setting,seed,start,kind,year,town,what,value,bound,years\n\"game rules, 6 families\",1,settled,purse,1750,Ashby,merchants,-3,-0.1,1\n\"game rules, 6 families\",2,settled,purse,1751,Ashby,merchants,-3,-0.1,1\n\"game rules, 6 families\",2,settled,apart,1751,\"A to B\",grain,2,1.1,4\n";
    let counts = faults::read_counts(csv);
    assert_eq!(counts[&("game rules, 6 families".to_string(), "purse".to_string())], (2, 2, 2));
    assert_eq!(counts[&("game rules, 6 families".to_string(), "apart".to_string())], (1, 4, 1));
}
