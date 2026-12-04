//! The far cost (docs/rules/far-cost.md) square by square, for the tables on
//! its page: one run under the game's rules with six families and
//! `people.far_cost` on, and at the turn of each year asked for a line for
//! every land square a town works. Since S4b the rule is read with the switch
//! on, so the island is the one played with the far cost, and the bids and the
//! wild's are those the land rule shared the year's land by.
//!
//!     cargo run --profile work -p isostate-core --example far_table -- SEED OUT.csv
//!         --years 1760,1800 [--start settled|landfall] [--set key=value]...
//!
//! A line: the year, the square, its town, its path units to the town, its
//! use, whether it is town ground, whether it yields timber (woods stand on
//! it), its hands (last December's), its cover, `c` as the rule reckons it,
//! `c` as though the square were wooded and as though it were open (the same
//! square with timber yielded and not: `far::at`), each land sector's bid and
//! share and the wild's, and `c`'s parts for the square wooded and open: the
//! re-mix, then the carting by good (`far::parts`).
//!
//! Then, on standard error, how long `far::reckon` took on that year's island:
//! the least of 20 tries on the clock, and the mean, in milliseconds (the
//! machine is shared, so the least is the nearest to its own cost).
#![allow(non_snake_case)]
use isostate_core::*;
use std::io::Write;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut P = default_params();
    P.seed = a[0].parse().unwrap();
    P.n_families = 6;
    let out = a[1].clone();
    let mut years: Vec<i64> = Vec::new();
    let mut sets: Vec<(String, String)> = Vec::new();
    let mut i = 2;
    while i < a.len() {
        match a[i].as_str() {
            "--start" => {
                landfall::set_start(&mut P, &a[i + 1]).unwrap();
                i += 1;
            }
            "--set" => {
                let (k, v) = a[i + 1].split_once('=').expect("--set key=value");
                sets.push((k.to_string(), v.to_string()));
                i += 1;
            }
            "--years" => {
                years = a[i + 1].split(',').map(|y| y.parse().unwrap()).collect();
                i += 1;
            }
            s => panic!("unknown {s}"),
        }
        i += 1;
    }
    for (k, v) in &sets {
        P = sweep::set_field(&P, k, &sweep::parse_value(v)).unwrap();
    }
    P.people.far_cost = true;
    let last = *years.iter().max().expect("--years");
    P.end_year = Some(last);
    let mut f = std::io::BufWriter::new(std::fs::File::create(&out).unwrap());
    let mut sim = sim::start(&P, default_content());
    let (C, NS, G) = (sim.content.clone(), sim.content.NS, sim.content.G);
    let timber = C.gi("timber");
    let mut head = String::from("year,cell,town,d,use,urban,wooded,hands,cover,c,c_wooded,c_open");
    for s in 0..NS {
        head += &format!(",bid_{}", C.sector_name[s]);
    }
    head += ",bid_wild";
    for s in 0..NS {
        head += &format!(",lam_{}", C.sector_name[s]);
    }
    head += ",lam_wild";
    for kind in ["w", "o"] {
        head += &format!(",remix{kind}");
        for g in 0..G {
            head += &format!(",cart{kind}_{}", C.good_name[g]);
        }
    }
    writeln!(f, "{head}").unwrap();
    while sim.year <= last {
        let y = sim.year;
        sim::run_year(&mut sim).unwrap();
        if !years.contains(&y) {
            continue;
        }
        let st = &sim.st;
        let Pr = &sim.params;
        let mut took = Vec::new();
        for _ in 0..20 {
            let t0 = Instant::now();
            let c = far::reckon(st, &C, Pr);
            took.push(t0.elapsed().as_secs_f64() * 1e3);
            assert_eq!(c, st.far.c);
        }
        let least = took.iter().cloned().fold(f64::INFINITY, f64::min);
        let mean = took.iter().sum::<f64>() / took.len() as f64;
        let n = (0..st.N).filter(|&c| st.world.land[c] && st.catch[c] >= 0).count();
        eprintln!("seed {} year {y}: far::reckon on {n} squares, least {least:.2} ms, mean {mean:.2} ms", P.seed);
        for c in 0..st.N {
            if !(st.world.land[c] && st.catch[c] >= 0 && st.dcatch[c].is_finite()) {
                continue;
            }
            let t = st.catch[c] as usize;
            let yields = far::yields(st, &C, c);
            let (mut yw, mut yo) = (yields.clone(), yields.clone());
            yw[timber] = true;
            yo[timber] = false;
            let mut line = format!(
                "{y},{c},{t},{:.4},{},{},{},{:.4},{:.4},{:.6},{:.6},{:.6}",
                st.dcatch[c],
                st.land_use[c],
                st.urban[c] as u8,
                yields[timber] as u8,
                st.cell_labor[c],
                st.cover[c],
                st.far.c[c],
                far::at(st, &C, Pr, c, &yw),
                far::at(st, &C, Pr, c, &yo)
            );
            for s in 0..NS {
                line += &format!(",{:.6e}", st.bids[(s, c)]);
            }
            line += &format!(",{:.6e}", Pr.land_fixed_cost * st.wbar[t].max(1e-6) * (1.0 + st.far.c[c]));
            for s in 0..=NS {
                line += &format!(",{:.4}", st.lam[(s, c)]);
            }
            for y in [&yw, &yo] {
                let (carts, remix) = far::parts(st, &C, Pr, c, y);
                line += &format!(",{remix:.6}");
                for v in carts {
                    line += &format!(",{v:.6}");
                }
            }
            writeln!(f, "{line}").unwrap();
        }
    }
}
