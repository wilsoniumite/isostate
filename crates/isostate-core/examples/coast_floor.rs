//! The sea's floor by the coast (docs/designs/globe.md, "The globe's water in
//! the game", the walls in the bays): how deep the sea is one, two and three
//! nodes off the shore, on islands and on pieces of a globe.
//!
//!     cargo run --profile work -p isostate-core --example coast_floor -- [islands|globe] SEEDS
//!
//! SEEDS is `3` or `1-8`. A node of sea is one under the tide and under no
//! lake (the drawing's sea); its distance from the shore is the number of
//! steps, side to side or corner to corner, to the nearest node that is not
//! sea. For each distance of one to four nodes: how many nodes, and the depth
//! in metres at the tenth, the half and the ninetieth of them; then the share
//! of the first ring deeper than 5 m and than 10 m.
#![allow(non_snake_case)]
use isostate_core::globeland;
use isostate_core::island::Island;
use isostate_core::landcells::land_alone;
use isostate_core::params::default_params;

fn seeds(s: &str) -> Vec<u64> {
    match s.split_once('-') {
        Some((a, b)) => (a.parse().unwrap()..=b.parse().unwrap()).collect(),
        None => s.split(',').map(|v| v.parse().unwrap()).collect(),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let globe = a.first().map_or(false, |s| s == "globe");
    let seeds = seeds(a.get(1).map_or("1-8", String::as_str));
    println!("{} | nodes, depth m at 10%/50%/90%, by nodes off the shore: 1 | 2 | 3 | 4 | 6 | 8 | ring 1 deeper than 5 m, 10 m | node m", if globe { "planet" } else { "island" });
    for seed in seeds {
        let mut P = default_params();
        P.seed = seed;
        let w = if globe {
            Island::parse("globe=1").and_then(|i| i.set(&mut P)).unwrap();
            let area = globeland::area(seed, &P.land.globe).unwrap();
            globeland::build(&area, seed, P.W, P.H, P.n_towns, &P.land)
        } else {
            land_alone(seed, P.W, P.H, &P.land)
        };
        let lf = w.landform.as_deref().unwrap();
        let (fw, fh) = (lf.fw, lf.fh);
        let n = fw * fh;
        let sea = |k: usize| lf.height[k] < 0.0 && lf.lake_id[k] == 0;
        // steps to the shore, by a flood from the nodes that are not sea
        let mut d = vec![u32::MAX; n];
        let mut front: Vec<usize> = (0..n).filter(|&k| !sea(k)).collect();
        for &k in &front {
            d[k] = 0;
        }
        let mut step = 0u32;
        while !front.is_empty() && step < 8 {
            step += 1;
            let mut next = Vec::new();
            for &k in &front {
                let (i, j) = ((k % fw) as isize, (k / fw) as isize);
                for dj in -1..=1isize {
                    for di in -1..=1isize {
                        let (x, y) = (i + di, j + dj);
                        if x < 0 || y < 0 || x >= fw as isize || y >= fh as isize {
                            continue;
                        }
                        let q = y as usize * fw + x as usize;
                        if d[q] == u32::MAX {
                            d[q] = step;
                            next.push(q);
                        }
                    }
                }
            }
            front = next;
        }
        let mut out = format!("{seed:>6}");
        let mut ring1 = Vec::new();
        for r in [1u32, 2, 3, 4, 6, 8] {
            let mut v: Vec<f64> = (0..n).filter(|&k| d[k] == r).map(|k| -lf.height[k] as f64).collect();
            v.sort_by(f64::total_cmp);
            if r == 1 {
                ring1 = v.clone();
            }
            if v.is_empty() {
                out += " | -";
                continue;
            }
            let at = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
            out += &format!(" | {:>5} {:>5.1}/{:>5.1}/{:>5.1}", v.len(), at(0.1), at(0.5), at(0.9));
        }
        let share = |m: f64| ring1.iter().filter(|&&v| v > m).count() as f64 / ring1.len().max(1) as f64 * 100.0;
        out += &format!(" | {:>3.0}% {:>3.0}% | {:.0}", share(5.0), share(10.0), 2000.0 / lf.fine as f64);
        println!("{out}");
    }
}
