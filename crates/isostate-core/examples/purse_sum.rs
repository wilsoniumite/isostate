//! Many purses read at about the cost of two: a bench for pops
//! (docs/designs/pops.md, "A pop is a cell", 21 December 2026). No rule is
//! touched, and nothing here is called by the game.
//!
//! The month's line reads a town's households at every price it tries
//! (`line::Households::one`), and each reading asks every purse in turn
//! (`wants::one_good`). Most of what `one_good` reckons is the shop's: the
//! cheapest good of each need and the mix about it at the price tried, the
//! same for every purse. A purse adds what it holds, how far its money
//! reached its floors, and the worth of its next shilling. This plays a
//! history to a year and, in its largest town, reads K purses three ways at
//! every good households buy and fourteen prices of each:
//!
//! - **as now:** `wants::one_good` for every purse;
//! - **the row once:** the shop's part reckoned once at each price (`rows`),
//!   then each purse's own part (`of_purse`). It must give what `one_good`
//!   gives, to the last digits;
//! - **by what they have to spend:** the purses put into sixteen classes by
//!   their money a head, each class read as one purse. This is not exact, and
//!   how far off it is is printed.
//!
//!     cargo run --profile work -p isostate-core --example purse_sum -- --seed 7 --start half --to 1850
#![allow(non_snake_case)]
use std::time::Instant;

use isostate_core::params::Rules;
use isostate_core::wants::{self, Chose, Need};
use isostate_core::{prices, report, sim};
use isostate_globe::m;

/// `wants.rs`' `FLOOR_LEAST`, which is private there.
const FLOOR_LEAST: f64 = 1e-3;

/// What `wants::one_good` reckons of the shop for one need at one price of
/// the good: nothing of it is a purse's.
#[derive(Clone, Copy, Debug, Default)]
struct Row {
    /// the need
    s: usize,
    floor: f64,
    /// the good's part of a unit of the need's floor
    floor_share: f64,
    /// whether anything of the good is bought above the floor
    above: bool,
    unit: f64,
    share_g: f64,
    b: f64,
    c: f64,
}

/// The shop's part, need by need: `one_good`'s own sums, in its order.
#[allow(clippy::too_many_arguments)]
fn rows(needs: &[Need], weights: &[f64], servers: &[Vec<(usize, f64)>], of_g: &[usize], price: &[f64], g: usize, pg: f64, out: &mut Vec<Row>) {
    out.clear();
    let at = |k: usize| if k == g { pg } else { price[k] };
    for &s in of_g {
        let mut smin = f64::INFINITY;
        let mut cheap = (usize::MAX, 0.0);
        for &(k, prop) in &servers[s] {
            let v = at(k) / prop;
            if prop > 0.0 && v.is_finite() && v < smin {
                smin = v;
                cheap = (k, 1.0 / prop);
            }
        }
        if !smin.is_finite() {
            continue;
        }
        let mut row = Row { s, floor: needs[s].floor, ..Row::default() };
        if smin > 0.0 {
            let (mut zsum, mut zg, mut prop_g) = (0.0, 0.0, 0.0);
            for &(k, prop) in &servers[s] {
                let v = at(k) / prop;
                if prop > 0.0 && v.is_finite() {
                    let z = m::exp(-(v / smin - 1.0) / wants::FLOOR_WIDTH);
                    let z = if z >= FLOOR_LEAST { z } else { 0.0 };
                    zsum += z;
                    if k == g {
                        zg = z;
                        prop_g = prop;
                    }
                }
            }
            if prop_g > 0.0 && zsum > 0.0 {
                row.floor_share = zg / zsum / prop_g;
            }
        } else if cheap.0 == g {
            row.floor_share = cheap.1;
        }
        if weights[s] > 0.0 {
            let (unit, share_g) = if !(smin > 0.0) {
                (smin, if cheap.0 == g { cheap.1 } else { 0.0 })
            } else {
                let theta = needs[s].width;
                let (mut zsum, mut u, mut zg, mut prop_g) = (0.0, 0.0, 0.0, 0.0);
                for &(k, prop) in &servers[s] {
                    let v = at(k) / prop;
                    if prop > 0.0 && v.is_finite() {
                        let z = m::exp(-(v / smin - 1.0) / theta);
                        zsum += z;
                        u += z * at(k) / prop;
                        if k == g {
                            zg = z;
                            prop_g = prop;
                        }
                    }
                }
                (u / zsum, if prop_g > 0.0 { zg / zsum / prop_g } else { 0.0 })
            };
            if unit.is_finite() && unit > 0.0 && share_g != 0.0 {
                let b = weights[s];
                let room = needs[s].end - needs[s].floor;
                row.above = true;
                row.unit = unit;
                row.share_g = share_g;
                row.b = b;
                row.c = if room.is_finite() { b / (unit * room) } else { 0.0 };
            }
        }
        out.push(row);
    }
}

/// A purse's own part: what a head of it buys of the good, from the shop's rows.
fn of_purse(rows: &[Row], ch: Chose, held: &[f64]) -> f64 {
    if !(ch.below > 0.0) {
        return 0.0;
    }
    let mut q = 0.0;
    for r in rows {
        q += (r.floor - held[r.s]).max(0.0) * ch.below * r.floor_share;
        if ch.below < 1.0 || !ch.lam.is_finite() || !r.above {
            continue;
        }
        let o = r.unit * (held[r.s] - r.floor).max(0.0);
        let e = (r.b / (ch.lam + r.c) - o).max(0.0);
        q += e / r.unit * r.share_g;
    }
    q
}

struct Purse {
    heads: f64,
    x: f64,
    held: Vec<f64>,
    ch: Chose,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let seed: u64 = arg("--seed").map_or(7, |s| s.parse().expect("a seed"));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let to: i64 = arg("--to").map_or(1850, |s| s.parse().expect("a year"));
    let P = report::params(seed, &start, Some(to)).expect("the rules");
    let mut s = sim::try_start(&P, Rules::Game.content()).expect("a start");
    while s.year <= to {
        if let Err(e) = sim::run_year(&mut s) {
            eprintln!("{}: {e}", s.year);
            return;
        }
    }
    let (st, C) = (&s.st, &s.content);
    let t = (0..st.T_max).filter(|&t| st.town_active[t]).max_by(|&a, &b| st.pop[a].total_cmp(&st.pop[b])).expect("a town");
    let offered = prices::offered(st);
    let servers = C.household_servers(&st.tech_year).into_owned();
    let needs = wants::needs(C, &s.params);
    let row = offered.row(t).to_vec();
    let shop = wants::Shop::at(&row, &servers, &needs);
    let (S, G) = (needs.len(), row.len());
    let serving = wants::serving(&servers, G);
    let weights = C.weights.clone();
    let bought: Vec<usize> = (0..G).filter(|&g| !serving[g].is_empty() && row[g].is_finite() && row[g] > 0.0).collect();
    // a head's month of money about the town's own: 0.4 hands a head at its wage
    let base = 0.4 * st.wage[t];
    let (mut low, mut more) = (vec![0.0; S], vec![0.0; S]);
    // the prices tried of each good: fourteen, from half its price to twice it
    let tried: Vec<f64> = (0..14).map(|i| m::exp((i as f64 / 13.0 - 0.5) * 2.0 * std::f64::consts::LN_2)).collect();
    println!("{to}, the largest town ({:.0} people): {} goods households buy of {G}, {S} needs, {} prices tried of each", st.pop[t], bought.len(), tried.len());
    for &K in &[2usize, 16, 50, 300] {
        // K purses of equal heads: money a head from 0.3 to 6 times the town's, evenly in the logarithm,
        // and food at home from nothing to six tenths of the floor, turn about
        let purses: Vec<Purse> = (0..K)
            .map(|i| {
                let u = (i as f64 + 0.5) / K as f64;
                let x = base * m::exp(m::ln(0.3) + u * (m::ln(6.0) - m::ln(0.3)));
                let mut held = vec![0.0; S];
                held[0] = needs[0].floor * 0.6 * ((i * 7) % 10) as f64 / 9.0;
                let ch = wants::choose_lam(x, &needs, &weights, &shop, &held, &mut low, &mut more);
                Purse { heads: st.pop[t] / K as f64, x, held, ch }
            })
            .collect();
        // sixteen classes by money a head, each read as one purse at its heads' mean
        let B = 16.min(K);
        let mut classes: Vec<Purse> = Vec::new();
        for b in 0..B {
            let of: Vec<&Purse> = purses.iter().enumerate().filter(|(i, _)| i * B / K == b).map(|(_, p)| p).collect();
            let heads: f64 = of.iter().map(|p| p.heads).sum();
            let x = of.iter().map(|p| p.heads * p.x).sum::<f64>() / heads;
            let mut held = vec![0.0; S];
            for p in &of {
                for k in 0..S {
                    held[k] += p.heads * p.held[k] / heads;
                }
            }
            let ch = wants::choose_lam(x, &needs, &weights, &shop, &held, &mut low, &mut more);
            classes.push(Purse { heads, x, held, ch });
        }
        let reps = (40_000 / (K * bought.len() * tried.len()).max(1)).max(3);
        let n = (reps * bought.len() * tried.len()) as f64;
        let mut rw = Vec::new();
        // as now
        let t0 = Instant::now();
        let mut exact = Vec::with_capacity(bought.len() * tried.len());
        for r in 0..reps {
            for &g in &bought {
                for &f in &tried {
                    let q: f64 = purses.iter().map(|p| p.heads * wants::one_good(p.ch, p.x, &needs, &weights, &p.held, &servers, &serving[g], &row, g, row[g] * f)).sum();
                    if r == 0 {
                        exact.push(q);
                    }
                    std::hint::black_box(q);
                }
            }
        }
        let now_us = t0.elapsed().as_secs_f64() * 1e6 / n;
        // the row once
        let t0 = Instant::now();
        let mut once = Vec::with_capacity(exact.len());
        for r in 0..reps {
            for &g in &bought {
                for &f in &tried {
                    rows(&needs, &weights, &servers, &serving[g], &row, g, row[g] * f, &mut rw);
                    let q: f64 = purses.iter().map(|p| p.heads * of_purse(&rw, p.ch, &p.held)).sum();
                    if r == 0 {
                        once.push(q);
                    }
                    std::hint::black_box(q);
                }
            }
        }
        let once_us = t0.elapsed().as_secs_f64() * 1e6 / n;
        // by what they have to spend
        let t0 = Instant::now();
        let mut classed = Vec::with_capacity(exact.len());
        for r in 0..reps {
            for &g in &bought {
                for &f in &tried {
                    rows(&needs, &weights, &servers, &serving[g], &row, g, row[g] * f, &mut rw);
                    let q: f64 = classes.iter().map(|p| p.heads * of_purse(&rw, p.ch, &p.held)).sum();
                    if r == 0 {
                        classed.push(q);
                    }
                    std::hint::black_box(q);
                }
            }
        }
        let classed_us = t0.elapsed().as_secs_f64() * 1e6 / n;
        // how far the row once is from as now (it should be the same), and the classes
        let gap = |v: &[f64]| {
            let mut worst = 0.0f64;
            let (mut off, mut all) = (0.0, 0.0);
            for (a, b) in exact.iter().zip(v) {
                if *a > 0.0 || *b > 0.0 {
                    worst = worst.max((a - b).abs() / a.abs().max(b.abs()));
                }
                off += (a - b).abs();
                all += a.abs();
            }
            (worst, off / all.max(1e-300))
        };
        let (same, _) = gap(&once);
        let (worst, mean) = gap(&classed);
        println!(
            "K = {K:3}: a reading as now {now_us:7.2} us; the row once {once_us:6.2} us (differs by at most {same:.1e}); in {B} classes {classed_us:5.2} us (off by {:.2}% of all that is bought, {:.1}% at the worst reading)",
            mean * 100.0,
            worst * 100.0
        );
    }
}
