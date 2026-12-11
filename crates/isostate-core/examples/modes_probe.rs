//! What each way of carrying costs, read from history (docs/rules/modes.md):
//! the gate's eight areas from one start, to 2050, with `carting.sourced` off
//! and on, side by side. For each area and each, at the marks:
//!
//! - links of canal along a coast: a link with a cell beside the sea, of a
//!   canal whose two towns both have harbours (on the sea or a lake); and
//!   of them, the links that run along the shore, both cells beside the sea
//!   and neither a town's own (a canal's last link into a harbour town lies
//!   beside the sea without running along it);
//! - the canals' and the railways' km;
//! - freight by way (million ton-km: cart, boat, rail, sea), and the sea's share.
//!
//!     cargo run --profile work -p isostate-core --example modes_probe -- [--start settled|landfall] [--end-year 2050] [--only SEED] [--on-only]
//!
//! With `--on-only` it runs the areas with the switch on alone (both columns
//! are then the same), to set beside another build's.
//! With `--only SEED` it runs that area alone and lists, at the last mark, the
//! cells (x, y) of each link along the shore, to point a camera at.
#![allow(non_snake_case)]
use isostate_core::*;

const MARKS: [i64; 6] = [1800, 1850, 1900, 1950, 2000, 2050];

#[derive(Clone, Debug, Default)]
struct Mark {
    year: i64,
    coastal: usize,
    shore: usize,
    shore_cells: Vec<(usize, usize)>,
    links: usize,
    canal_km: f64,
    rail_km: f64,
    freight: [f64; 4],
}

fn harbour(st: &State, t: usize) -> bool {
    let n = st.town_node[t];
    st.world.coast[n] || st.world.landform.as_ref().is_some_and(|lf| lf.shore[n])
}

fn mark(st: &State, year: i64) -> Mark {
    let w = &st.world;
    let lines = &st.cn.book.lines;
    let mut m = Mark { year, ..Mark::default() };
    for l in &st.cn.links {
        m.links += 1;
        let by_sea = w.coast[l.a] || w.coast[l.b];
        // the canal it belongs to: a line promoted that year between two towns with harbours
        let both = lines.iter().any(|ln| ln.start == l.begun && harbour(st, ln.a) && harbour(st, ln.b));
        m.coastal += (by_sea && both) as usize;
        let town = |c: usize| (0..st.T_max).any(|t| st.town_active[t] && st.town_node[t] == c);
        if both && w.coast[l.a] && w.coast[l.b] && !town(l.a) && !town(l.b) {
            m.shore += 1;
            m.shore_cells.push((l.a % w.W, l.a / w.W));
        }
    }
    m.canal_km = st.canal.iter().filter(|&&c| c > 0).count() as f64 * 2.0;
    m.rail_km = (0..st.N).filter(|&c| w.land[c] && st.rail[c] > 0).count() as f64 * 2.0;
    if let Some(t) = st.tf.years.iter().find(|t| t.year == year) {
        for k in 0..4 {
            m.freight[k] = t.weight_squares[k] * 2.0 / 1e6;
        }
    }
    m
}

fn area(seed: u64, words: &str, start: &str, end: i64, on: bool) -> Vec<Mark> {
    let mut P = default_params();
    landfall::set_start(&mut P, start).unwrap();
    P.seed = seed;
    P.n_families = 6;
    P.end_year = Some(end);
    if !words.is_empty() {
        island::Island::parse(words).unwrap().set(&mut P).unwrap();
    }
    P.carting.sourced = on;
    let mut sim = sim::start(&P, default_content());
    let mut out = Vec::new();
    while sim.year <= sim.end_year {
        sim::run_year(&mut sim).unwrap_or_else(|e| panic!("planet {seed}: {e}"));
        let y = sim.year - 1;
        if MARKS.contains(&y) {
            out.push(mark(&sim.st, y));
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut start = "settled".to_string();
    let mut end = 2050;
    let mut only: Option<u64> = None;
    // --on-only: run the areas with the switch on alone, and print them in both columns
    let mut on_only = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--start" => start = args[i + 1].clone(),
            "--end-year" => end = args[i + 1].parse().unwrap(),
            "--only" => only = Some(args[i + 1].parse::<u64>().unwrap()),
            "--on-only" => {
                on_only = true;
                i += 1;
                continue;
            }
            a => panic!("unknown argument {a}"),
        }
        i += 2;
    }
    let areas: Vec<(u64, &str, &str)> = globeland::GATE_AREAS.iter().copied().filter(|a| only.is_none_or(|o| o == a.0)).collect();
    let mut runs: Vec<((u64, bool), Vec<Mark>)> = std::thread::scope(|s| {
        let hs: Vec<_> = areas
            .iter()
            .flat_map(|&(seed, words, _)| [false, true].map(|on| ((seed, on), words)))
            .filter(|&((_, on), _)| on || !on_only)
            .map(|((seed, on), words)| {
                let start = start.clone();
                ((seed, on), s.spawn(move || area(seed, words, &start, end, on)))
            })
            .collect();
        hs.into_iter().map(|(k, h)| (k, h.join().unwrap())).collect()
    });
    if on_only {
        let off: Vec<_> = runs.iter().map(|((seed, _), m)| ((*seed, false), m.clone())).collect();
        runs.extend(off);
    }
    println!("start {start}, to {end}; off | on (carting.sourced)");
    println!("planet year | coastal shore links canal_km rail_km  cart boat rail sea  sea_share | coastal shore links canal_km rail_km  cart boat rail sea  sea_share");
    let row = |m: &Mark| {
        let all: f64 = m.freight.iter().sum();
        format!(
            "{:3} {:3} {:5} {:7.0} {:7.0}  {:6.0} {:5.0} {:6.0} {:6.0}  {:5.3}",
            m.coastal,
            m.shore,
            m.links,
            m.canal_km,
            m.rail_km,
            m.freight[0],
            m.freight[1],
            m.freight[2],
            m.freight[3],
            if all > 0.0 { m.freight[3] / all } else { f64::NAN }
        )
    };
    let mut tot: Vec<[Mark; 2]> = MARKS.iter().map(|&y| [Mark { year: y, ..Mark::default() }, Mark { year: y, ..Mark::default() }]).collect();
    for &(seed, _, _) in areas.iter() {
        let off = &runs.iter().find(|r| r.0 == (seed, false)).unwrap().1;
        let on = &runs.iter().find(|r| r.0 == (seed, true)).unwrap().1;
        for (a, b) in off.iter().zip(on) {
            println!("{seed:6} {} | {} | {}", a.year, row(a), row(b));
            let k = MARKS.iter().position(|&y| y == a.year).unwrap();
            for (t, m) in tot[k].iter_mut().zip([a, b]) {
                t.coastal += m.coastal;
                t.shore += m.shore;
                t.links += m.links;
                t.canal_km += m.canal_km;
                t.rail_km += m.rail_km;
                for j in 0..4 {
                    t.freight[j] += m.freight[j];
                }
            }
        }
    }
    if only.is_some() {
        for r in &runs {
            println!("planet {} sourced {}: links along the shore at {}: {:?}", r.0.0, r.0.1, r.1.last().unwrap().year, r.1.last().unwrap().shore_cells);
        }
    }
    println!("all, summed:");
    for t in &tot {
        println!("   all {} | {} | {}", t[0].year, row(&t[0]), row(&t[1]));
    }
}
