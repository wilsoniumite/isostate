//! Which month each works standing is reviewed in, town by town, at a few
//! years of a history (docs/designs/wheel.md, 21 December 2026).
//!
//! A works is reviewed in a month of its own (by_month.rs), and one founded
//! takes the month it was founded in, which is its town's month of entry. So
//! a town's reviews may run together again as its first works are replaced.
//! This counts it: a row a town and year, with the town's own month, its
//! people, and its works and their plant by the month they are reviewed in.
//!
//!     cargo run --profile work -p isostate-core --example review_months -- \
//!         --seed 7 --start half --at 1751,1800,1850,1900 --out FILE
#![allow(non_snake_case)]
use std::io::Write;

use isostate_core::params::Rules;
use isostate_core::save::{Game, Switches};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let at: Vec<i64> = arg("--at").map_or_else(|| vec![1751, 1800, 1850, 1900], |s| s.split(',').map(|y| y.parse().expect("a year")).collect());
    let to = *at.iter().max().expect("a year");
    let out = arg("--out").expect("--out FILE");
    let mut g = Game::begin_with(Rules::Game, seed, 0, to, &start, Switches::default(), &Default::default()).expect("a start");
    let mut f = std::io::BufWriter::new(std::fs::File::create(&out).expect("the table"));
    write!(f, "year\ttown\ttown_month\tpeople\tworks\tplant").unwrap();
    for m in 0..12 {
        write!(f, "\tworks{m:02}").unwrap();
    }
    for m in 0..12 {
        write!(f, "\tplant{m:02}").unwrap();
    }
    writeln!(f).unwrap();
    while g.last_year() < to {
        if let Err(e) = g.year() {
            eprintln!("{}: {e}", g.last_year() + 1);
            return;
        }
        g.turn();
        let year = g.last_year();
        if !at.contains(&year) {
            continue;
        }
        let st = &g.sim.st;
        // over the towns: the works reviewed in their town's own month, and all of them
        let (mut own, mut all) = (0usize, 0usize);
        for t in 0..st.T_max {
            if !st.town_active[t] {
                continue;
            }
            let (mut n, mut k) = ([0usize; 12], [0.0f64; 12]);
            for w in 0..st.F_count.min(st.f_alive.len()) {
                if st.f_alive[w] && st.f_town[w] == t {
                    let m = st.bm.f_month.get(w).copied().unwrap_or(0) as usize % 12;
                    n[m] += 1;
                    k[m] += st.f_K[w];
                }
            }
            let its = isostate_core::by_month::town_month(t);
            own += n[its as usize];
            all += n.iter().sum::<usize>();
            write!(f, "{year}\t{t}\t{its}\t{:.0}\t{}\t{:.1}", st.pop[t], n.iter().sum::<usize>(), k.iter().sum::<f64>()).unwrap();
            for v in n {
                write!(f, "\t{v}").unwrap();
            }
            for v in k {
                write!(f, "\t{v:.1}").unwrap();
            }
            writeln!(f).unwrap();
        }
        f.flush().unwrap();
        println!("{year}: {own} of {all} works are reviewed in their town's own month ({:.0}%)", 100.0 * own as f64 / all.max(1) as f64);
    }
}
