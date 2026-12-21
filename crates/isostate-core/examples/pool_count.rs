//! How many works' records would pool into one, under three readings of
//! "alike", counted on a save (year-fast, 21 December 2026; the section
//! "Works pooled by kind" of docs/designs/speed.md).
//!
//! A pool is the works of one town and one method that are alike:
//!
//! - strict: the same square, the same year of founding, the same plant to
//!   the last digit and the same count of shops (records that would answer
//!   every price alike, and differ only in their purse and their past);
//! - middle: the same year of founding, plant within a tenth (its logarithm
//!   in steps of 1.1), any square of the town;
//! - loose: the same decade of founding, plant within a factor of two.
//!
//!     cargo run --profile work -p isostate-core --example pool_count -- SAVE [SAVE ...]
#![allow(non_snake_case)]
use std::collections::BTreeMap;

use isostate_core::save::{self, Game};
use isostate_core::state_file::Packed;
use isostate_globe::m;

fn main() {
    for path in std::env::args().skip(1) {
        let (_, g, _): (_, Game, Packed) = save::open_file(std::path::Path::new(&path)).expect("the save");
        let st = &g.sim.st;
        let alive: Vec<usize> = (0..st.F_count.min(st.f_alive.len())).filter(|&f| st.f_alive[f]).collect();
        let n = alive.len();
        let idle = alive.iter().filter(|&&f| !(st.f_labor[f] > 0.0)).count();
        let shops: f64 = alive.iter().map(|&f| st.f_shops[f]).sum();
        let step = |k: f64, b: f64| if k > 0.0 { (m::ln(k) / m::ln(b)).floor() as i64 } else { i64::MIN };
        let mut strict: BTreeMap<(usize, usize, usize, i64, u64, u64), usize> = BTreeMap::new();
        let mut middle: BTreeMap<(usize, usize, i64, i64), usize> = BTreeMap::new();
        let mut loose: BTreeMap<(usize, usize, i64, i64), usize> = BTreeMap::new();
        // (and on one square: the same town, method, square and year, any plant)
        let mut square: BTreeMap<(usize, usize, usize, i64), usize> = BTreeMap::new();
        for &f in &alive {
            let (t, m, b, K) = (st.f_town[f], st.method(f), st.f_born[f], st.f_K[f]);
            *strict.entry((t, m, st.f_cell[f], b, K.to_bits(), st.f_shops[f].to_bits())).or_default() += 1;
            *middle.entry((t, m, b, step(K, 1.1))).or_default() += 1;
            *loose.entry((t, m, b.div_euclid(10), step(K, 2.0))).or_default() += 1;
            *square.entry((t, m, st.f_cell[f], b)).or_default() += 1;
        }
        let kinds: BTreeMap<(usize, usize), usize> = alive.iter().fold(BTreeMap::new(), |mut a, &f| {
            *a.entry((st.f_town[f], st.method(f))).or_default() += 1;
            a
        });
        let big = |m: &dyn Fn() -> Vec<usize>| {
            let mut v = m();
            v.sort_unstable_by(|a, b| b.cmp(a));
            v.into_iter().take(3).map(|c| c.to_string()).collect::<Vec<_>>().join(", ")
        };
        println!(
            "{path}: year {}, {n} works alive ({idle} with no hands, {:.0} shops), {} towns' trades; pools: strict {} ({:.2} a pool, largest {}), middle {} ({:.2}, largest {}), loose {} ({:.2}, largest {})",
            g.last_year(),
            shops,
            kinds.len(),
            strict.len(),
            n as f64 / strict.len().max(1) as f64,
            big(&|| strict.values().copied().collect()),
            middle.len(),
            n as f64 / middle.len().max(1) as f64,
            big(&|| middle.values().copied().collect()),
            loose.len(),
            n as f64 / loose.len().max(1) as f64,
            big(&|| loose.values().copied().collect()),
        );
        println!("  on one square, founded the same year, any plant: {} pools ({:.2} a pool, largest {})", square.len(), n as f64 / square.len().max(1) as f64, big(&|| square.values().copied().collect()));
        // the land's units, and the delivered prices' searches: how many goods share their
        // makers' squares with another (`land::delta_fields` searches once a good)
        let C = &g.sim.content;
        let read = isostate_core::tree::delivered_goods(C);
        let mut makers: Vec<Vec<usize>> = vec![Vec::new(); C.G];
        for (u, &s) in st.ex_sector.iter().enumerate() {
            for &(gd, _) in &C.sector_outputs[s] {
                makers[gd].push(st.ex_cell[u]);
            }
        }
        for f in 0..st.F_count {
            if st.f_alive[f] && st.f_K[f] > 0.0 {
                for &(gd, _) in &C.method_outputs[st.method(f)] {
                    makers[gd].push(st.f_cell[f]);
                }
            }
        }
        let mut sets: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
        let mut searched = 0;
        for (gd, mut s) in makers.into_iter().enumerate() {
            s.sort_unstable();
            s.dedup();
            s.retain(|&c| st.dcatch[c].is_finite());
            if !s.is_empty() && read[gd] {
                searched += 1;
                *sets.entry(s).or_default() += 1;
            }
        }
        println!("  {} land units; the delivered prices search {searched} goods over {} sets of squares", st.ex_cell.len(), sets.len());
    }
}
