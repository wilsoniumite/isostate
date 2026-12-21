//! A trial's probe (turn-sweep, 21 December 2026): the town-goods whose price
//! flips most over a year from a save, month by month: the price, what set it,
//! the stock, what the line asked the makers, the households' asking it read,
//! the fixed asks, and what the month sold.
//!
//!     ISOSTATE_LINE_SWEEP=1 cargo run --profile work -p isostate-core --example sweep_probe -- SAVE [--months 12] [--top 4]
#![allow(non_snake_case)]
use isostate_core::save::{self, Game};
use isostate_core::state_file::Packed;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let path = std::path::PathBuf::from(args.first().expect("a save"));
    let months: usize = arg("--months").map_or(12, |s| s.parse().unwrap());
    let top: usize = arg("--top").map_or(4, |s| s.parse().unwrap());
    let (_, mut g, _): (_, Game, Packed) = save::open_file(&path).expect("the save");
    let G = g.sim.content.G;
    let names = g.sim.content.good_name.clone();
    // (t, g) -> rows
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut moves: Vec<f64> = Vec::new();
    let mut was: Vec<f64> = Vec::new();
    for _ in 0..months {
        g.month().expect("a month");
        let st = &g.sim.st;
        let line = &st.line;
        let n = line.price.len();
        if rows.is_empty() {
            rows = vec![Vec::new(); n];
            moves = vec![0.0; n];
        }
        let kind = ["none", "works", "brought", "hand", "buyers", "build", "shelf"];
        for k in 0..n {
            let (t, gg) = (k / G, k % G);
            let p = line.price[k];
            if !p.is_finite() {
                continue;
            }
            if was.len() == n && was[k].is_finite() && was[k] > 0.0 && p > 0.0 {
                moves[k] += (p / was[k]).ln().abs();
            }
            let (hh, fixed, stock) = line.took.get(k).copied().unwrap_or((0.0, 0.0, 0.0));
            let sold = if st.month_sold.rows > t && st.month_sold.cols > gg { st.month_sold[(t, gg)] } else { f64::NAN };
            let inv = st.inv[(t, gg)];
            rows[k].push(format!(
                "  {}-{:02} price {:>9.4} {:<6} hand {:>9.4} next {:>9.4} | stock read {:>9.1} hh {:>9.1} fixed {:>9.1} need {:>9.1} | sold {:>9.1} inv after {:>9.1} home {:.3}",
                g.sim.year,
                g.month,
                p,
                kind[line.set_by[k] as usize % 7],
                line.hand_cost[k],
                f64::NAN,
                stock,
                hh,
                fixed,
                line.need[k],
                sold,
                inv,
                line.home_price.get(t).copied().unwrap_or(f64::NAN)
            ));
        }
        was = line.price.clone();
    }
    let mut ix: Vec<usize> = (0..moves.len()).collect();
    ix.sort_by(|&a, &b| moves[b].total_cmp(&moves[a]));
    let mut s = moves.clone();
    s.sort_by(|a, b| a.total_cmp(b));
    println!("sum of |log moves| over {months} months: median {:.3}, 90th {:.3}", s[s.len() / 2], s[s.len() * 9 / 10]);
    for &k in ix.iter().take(top) {
        println!("{} in town {}: moved {:.2} in all", names[k % G], k / G, moves[k]);
        for r in &rows[k] {
            println!("{r}");
        }
    }
}
