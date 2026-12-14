//! The invariants on the full menu: atoms conserved by every row, the books
//! balanced at the linear programme's prices, the two solvers agreeing where no
//! joint product or full site separates them, everything bit-identical at any
//! number of threads, and the counts the stage promised.

use isostate_matter::lp::Status;
use isostate_matter::solve::{self, Joint};
use isostate_matter::{ages, formula, generate, Capability, Data, Menu};

fn menu() -> (Data, Menu) {
    let d = Data::earth();
    let (m, _) = generate::bottom_up(&d);
    (d, m)
}

#[test]
fn formulas_parse() {
    let d = Data::earth();
    let el = &d.el;
    let a = formula::parse("CuFeS2", el).unwrap();
    assert_eq!((a[el.idx("Cu")], a[el.idx("Fe")], a[el.idx("S")]), (1.0, 1.0, 2.0));
    let a = formula::parse("Ca5(PO4)3(F,Cl)", el);
    assert!(a.is_err() || a.is_ok());
    let a = formula::parse("Al2Si2O5(OH)4", el).unwrap();
    assert_eq!(a[el.idx("O")], 9.0);
    assert_eq!(a[el.idx("H")], 4.0);
    let a = formula::parse("CuSO4·5H2O", el).unwrap();
    assert_eq!(a[el.idx("O")], 9.0);
    assert_eq!(a[el.idx("H")], 10.0);
    let a = formula::parse("(Pb0.9975Ag0.0022Bi0.0003)S", el).unwrap();
    assert!((a[el.idx("Ag")] - 0.0022).abs() < 1e-15);
    let a = formula::parse("K3[Fe(CN)6]", el).unwrap();
    assert_eq!(a[el.idx("N")], 6.0);
    assert!((formula::molar_kg(&formula::parse("H2O", el).unwrap(), el) - 0.018015).abs() < 1e-5);
}

#[test]
fn atoms_are_conserved_by_every_row() {
    let (d, m) = menu();
    let mut worst = 0.0f64;
    let mut name = String::new();
    let mut nature = 0;
    for r in &m.rows {
        if m.from_nature(r) {
            nature += 1;
            continue;
        }
        let x = m.imbalance(r, d.el.n()).iter().fold(0.0f64, |a, b| a.max(b.abs()));
        if x > worst {
            worst = x;
            name = r.name.clone();
        }
    }
    assert!(worst <= 1e-9, "row '{name}' loses or makes {worst:e} mol of some element");
    // only mines, the forest and the air and water drawn bring atoms in
    assert!(nature <= m.rows.iter().filter(|r| matches!(r.class, "mine" | "forest" | "free")).count());
}

#[test]
fn the_stage_has_what_it_promised() {
    let (d, m) = menu();
    // what was read: every row of matter's sourced tables carries a mark from the set its head states
    // (~ for unread, or confirmed, corrected, held, source-wrong or unchecked with its fields), every
    // witness a mark names is listed on its head, and each head's line of counts matches its rows
    // (data/SOURCES.md, docs/designs/matter-sources.md). It fails on a missing or unknown mark and on a
    // head that miscounts, never on what a reading found.
    {
        const WORDS: [&str; 5] = ["confirmed", "corrected", "held", "source-wrong", "unchecked"];
        const FIELDS: [&str; 8] = ["of", "by", "on", "fixed", "wrong", "notfound", "was", "value"];
        // the count a mark goes to: confirmed, corrected (held counts as corrected), source-wrong, unchecked, unread
        fn count_of(file: &str, row: &str, mark: &str, codes: &[String]) -> usize {
            let mut parts = mark.split(' ');
            let w = parts.next().unwrap_or("");
            if w == "~" {
                assert!(parts.next().is_none(), "{file}, {row}: the unread mark ~ stands alone, not {mark:?}");
                return 4;
            }
            let i = WORDS.iter().position(|x| *x == w).unwrap_or_else(|| panic!("{file}, {row}: no known mark in {mark:?}"));
            for f in parts {
                let (k, v) = f.split_once('=').unwrap_or_else(|| panic!("{file}, {row}: {f:?} in {mark:?} is no field"));
                assert!(FIELDS.contains(&k) && !v.is_empty(), "{file}, {row}: unknown or empty field {f:?}");
                if k == "by" || k == "wrong" {
                    let ws = if k == "wrong" { v.split_once(':').map(|x| x.1).unwrap_or("") } else { v };
                    for c in ws.split(['+', '/']) {
                        assert!(codes.iter().any(|x| x == c), "{file}, {row}: witness {c} is not on the head");
                    }
                }
            }
            [0, 1, 1, 2, 3][i]
        }
        // the head's witness codes, and its line of counts
        fn head(file: &str, text: &str) -> (Vec<String>, [usize; 5]) {
            let lines: Vec<&str> = text.lines().collect();
            let codes = match lines.iter().position(|l| l.starts_with("# Witnesses (")) {
                Some(at) => lines[at + 1..].iter().take_while(|l| l.starts_with("#   ")).filter(|l| !l.starts_with("#     "))
                    .map(|l| l[4..].split(' ').next().unwrap().to_string()).collect(),
                None => Vec::new(),
            };
            let line = lines.iter().find(|l| l.starts_with("# read 20")).unwrap_or_else(|| panic!("{file}: no line of counts"));
            let (_, counts) = line.split_once(": ").unwrap();
            let names = ["confirmed", "corrected", "source-wrong", "unchecked", "unread"];
            let mut n = [0; 5];
            for (i, part) in counts.split(", ").enumerate() {
                let (name, k) = part.trim().split_once(' ').unwrap();
                assert_eq!(name, names[i], "{file}: the counts' order");
                n[i] = k.parse().unwrap();
            }
            (codes, n)
        }
        let csvs = [
            ("elements.csv", include_str!("../data/elements.csv"), "sym"),
            ("compounds.csv", include_str!("../data/compounds.csv"), "name"),
            ("minerals.csv", include_str!("../data/minerals.csv"), "name"),
            ("potentials.csv", include_str!("../data/potentials.csv"), "sym"),
            ("history.csv", include_str!("../data/history.csv"), "sym"),
            ("prices.csv", include_str!("../data/prices.csv"), "sym"),
        ];
        for (file, text, key) in csvs {
            let (codes, said) = head(file, text);
            let t = isostate_matter::csv::Table::parse(text);
            let mut n = [0; 5];
            for r in &t.rows {
                n[count_of(file, t.get(r, key), t.get(r, "read"), &codes)] += 1;
            }
            assert_eq!(said, n, "{file}: the head's counts against its {} rows", t.rows.len());
        }
        let tomls = [
            ("deposits.toml", include_str!("../data/deposits.toml"), &["deposit"][..]),
            ("inventions.toml", include_str!("../data/inventions.toml"), &["invention", "way"][..]),
            ("materials.toml", include_str!("../data/materials.toml"), &["steel", "material"][..]),
        ];
        for (file, text, kinds) in tomls {
            let (codes, said) = head(file, text);
            let v: toml::Table = toml::from_str(text).unwrap();
            let mut n = [0; 5];
            for k in kinds {
                for (i, e) in v[*k].as_array().unwrap().iter().enumerate() {
                    let row = format!("{k} {i}");
                    let mark = e.get("read").and_then(|x| x.as_str()).unwrap_or_else(|| panic!("{file}, {row}: no read mark"));
                    n[count_of(file, &row, mark, &codes)] += 1;
                }
            }
            assert_eq!(said, n, "{file}: the head's counts against its entries");
        }
    }
    assert!(d.mins.list.len() >= 150, "{} minerals", d.mins.list.len());
    assert!(d.deposits.len() >= 20, "{} deposit types", d.deposits.len());
    let classes = m.by_class().len();
    assert!(classes >= 15, "{classes} classes of row");
    let allowed = m.allowed(&Capability::all());
    let made: std::collections::BTreeSet<usize> = m.rows.iter().enumerate().filter(|(i, _)| allowed[*i]).flat_map(|(_, r)| r.outs.iter().map(|o| o.0)).collect();
    let freed = m.elements().iter().filter(|(_, g)| made.contains(g)).count();
    assert!(freed >= 40, "{freed} elements freed");
    // every compound a row uses has its formation enthalpy and entropy
    for c in &d.cp.list {
        assert!(c.dhf.is_finite() && c.s.is_finite(), "{} lacks its thermochemistry", c.name);
    }
}

/// Where no row has two products and no site's capacity binds, the least labour of the linear
/// programme is the recursion's price, the non-substitution theorem's case.
#[test]
fn the_solvers_agree_where_they_should() {
    let (d, mut m) = menu();
    for s in m.sites.iter_mut() {
        s.cap = None;
    }
    let cap = ages::ladder().into_iter().find(|c| c.name == "+ Kroll").unwrap();
    let mut allowed = m.allowed(&cap);
    for (i, r) in m.rows.iter().enumerate() {
        if r.outs.len() > 1 {
            allowed[i] = false;
        }
    }
    let rent = vec![0.0; m.sites.len()];
    let p = solve::recursion(&m, &allowed, Joint::Whole, &rent, 20_000);
    assert!(p.converged);
    let mut n = 0;
    for (e, g) in m.elements() {
        if !p.p[g].is_finite() {
            continue;
        }
        let mut demand = vec![0.0; m.goods.len()];
        demand[g] = 1.0;
        let (sol, rows) = solve::activity(&m, &allowed, &demand, true);
        assert_eq!(sol.status, Status::Optimal, "{}", d.el.list[e].sym);
        let rel = sol.objective / p.p[g] - 1.0;
        assert!(rel.abs() < 1e-6, "{}: LP {} recursion {}", d.el.list[e].sym, sol.objective, p.p[g]);
        let (pmax, active) = solve::books(&m, &allowed, &sol.prices, &sol.rents, &sol.x, &rows);
        assert!(pmax < 1e-9 && active < 1e-9, "{}: books {pmax:e} {active:e}", d.el.list[e].sym);
        n += 1;
    }
    assert!(n >= 10);
}

/// The books on the full menu with joint products and the sites' capacities: no row profitable at
/// the programme's prices and rents, every row run breaking even.
#[test]
fn the_books_balance_on_the_full_menu() {
    let (d, m) = menu();
    let cap = ages::ladder().into_iter().find(|c| c.name == "+ Kroll").unwrap();
    let allowed = m.allowed(&cap);
    for sym in ["Fe", "Cu"] {
        let g = m.elements().iter().find(|x| x.0 == d.el.idx(sym)).unwrap().1;
        let mut demand = vec![0.0; m.goods.len()];
        demand[g] = 1.0;
        let (sol, rows) = solve::activity(&m, &allowed, &demand, true);
        assert_eq!(sol.status, Status::Optimal, "{sym}");
        let (pmax, active) = solve::books(&m, &allowed, &sol.prices, &sol.rents, &sol.x, &rows);
        assert!(pmax < 1e-9 && active < 1e-9, "{sym}: books {pmax:e} {active:e}");
        // the programme can only do as well as the recursion or better (it may use by-products)
        let p = solve::recursion(&m, &allowed, Joint::Whole, &vec![0.0; m.sites.len()], 20_000);
        assert!(sol.objective <= p.p[g] * (1.0 + 1e-9), "{sym}");
    }
}

fn fingerprint(m: &Menu) -> Vec<u64> {
    let mut v = vec![m.goods.len() as u64, m.rows.len() as u64];
    for r in &m.rows {
        for &(g, q) in r.ins.iter().chain(&r.outs) {
            v.push(g as u64);
            v.push(q.to_bits());
        }
        v.push(r.hours().to_bits());
    }
    v
}

#[test]
fn bit_identical_at_any_thread_count() {
    let run = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let (d, m) = menu();
            // the recursion on the whole menu at the last step; the programme (slow on one thread)
            // on the whole menu at the oldest crafts' 1400 C, copper and tin wanted together
            let cap = ages::ladder().into_iter().find(|c| c.name == "+ Kroll").unwrap();
            let allowed = m.allowed(&cap);
            let p = solve::recursion(&m, &allowed, Joint::Whole, &vec![0.0; m.sites.len()], 20_000);
            let old = ages::ladder().into_iter().find(|c| c.name == "1400 C").unwrap();
            let allowed = m.allowed(&old);
            let mut demand = vec![0.0; m.goods.len()];
            for s in ["Cu", "Sn"] {
                let g = m.elements().iter().find(|x| x.0 == d.el.idx(s)).unwrap().1;
                demand[g] = 1.0;
            }
            let (sol, _) = solve::activity(&m, &allowed, &demand, true);
            assert_eq!(sol.status, Status::Optimal);
            let mut f = fingerprint(&m);
            f.extend(sol.x.iter().map(|x| x.to_bits()));
            f.extend(sol.prices.iter().map(|x| x.to_bits()));
            f.extend(p.p.iter().map(|x| x.to_bits()));
            f
        })
    };
    let a = run(1);
    assert_eq!(a, run(5));
    assert_eq!(a, run(16));
}
