//! The far cost read (docs/rules/far-cost.md, "What the runs showed"): one
//! island under the game's rules with six families, and at the turn of every
//! year a line of what the rule is for: where the land's hands are, and the
//! colony's birth lift.
//!
//!     cargo run --profile work -p isostate-core --example far_read -- SEED OUT.csv
//!         [--start settled|landfall] [--end-year Y] [--set key=value]...
//!
//! A line: the year; the people; the land hands (each square's hands of the
//! last month, `State::cell_labor`) and the share of them beyond 20 path units
//! of their market (`far_hands_share`), with the hands in five bands of path
//! units (under 5, 5 to 10, 10 to 20, 20 to 40, 40 and over) and the squares
//! with a hand or more in each; the frontier's free share and its lift on
//! births (`1 + frontier.births` times the share weighed by how far the town
//! lives off its land), each weighed by the towns' people; and the median `c` of the
//! land squares (not town ground) at 5 and 10 path units (bands 4 to 6 and 8
//! to 12), nothing while the rule is off; the share of the made road a
//! journey goes by motor (`far::motor_share`), weighed by the towns' people,
//! nothing by hand; and at 4 to 6 path units the median of the journey's
//! path over the same path at a walk (`far::journey_paths`, 1 by hand) and of
//! the path at a walk over the carting's path.
#![allow(non_snake_case)]
use isostate_core::*;
use std::io::Write;

const BANDS: [(f64, f64); 5] = [(0.0, 5.0), (5.0, 10.0), (10.0, 20.0), (20.0, 40.0), (40.0, f64::INFINITY)];

fn median(mut xs: Vec<f64>) -> f64 {
    if xs.is_empty() {
        return f64::NAN;
    }
    xs.sort_by(f64::total_cmp);
    let n = xs.len();
    if n % 2 == 1 { xs[n / 2] } else { 0.5 * (xs[n / 2 - 1] + xs[n / 2]) }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut P = default_params();
    P.seed = a[0].parse().unwrap();
    P.n_families = 6;
    let out = a[1].clone();
    let mut end = 1900;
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
            "--end-year" => {
                end = a[i + 1].parse().unwrap();
                i += 1;
            }
            s => panic!("unknown {s}"),
        }
        i += 1;
    }
    for (k, v) in &sets {
        P = sweep::set_field(&P, k, &sweep::parse_value(v)).unwrap();
    }
    P.end_year = Some(end);
    let mut f = std::io::BufWriter::new(std::fs::File::create(&out).unwrap());
    let mut head = String::from("year,pop,land_hands,far_hands_share");
    for (lo, hi) in BANDS {
        head += &format!(",hands_{lo}_{hi},squares_{lo}_{hi}");
    }
    head += ",free,lifted,lift,c5,c10,motor,go5,walk5";
    writeln!(f, "{head}").unwrap();
    let mut sim = sim::start(&P, default_content());
    while sim.year <= end {
        let y = sim.year;
        sim::run_year(&mut sim).unwrap();
        let (st, Pr) = (&sim.st, &sim.params);
        let mut hands = [0.0; 5];
        let mut squares = [0usize; 5];
        let (mut all, mut far) = (0.0, 0.0);
        let (mut c5, mut c10) = (Vec::new(), Vec::new());
        let (mut go5, mut walk5) = (Vec::new(), Vec::new());
        for c in 0..st.N {
            if !(st.world.land[c] && st.catch[c] >= 0 && st.dcatch[c].is_finite()) {
                continue;
            }
            let (d, h) = (st.dcatch[c], st.cell_labor.get(c).copied().unwrap_or(0.0));
            all += h;
            if d > 20.0 {
                far += h;
            }
            for (k, &(lo, hi)) in BANDS.iter().enumerate() {
                if d >= lo && d < hi {
                    hands[k] += h;
                    squares[k] += (h >= 1.0) as usize;
                }
            }
            if !st.urban[c] && st.far.c.len() == st.N {
                if (4.0..=6.0).contains(&d) {
                    c5.push(st.far.c[c]);
                    if st.far.go.len() == st.N && st.far.walk[c] > 0.0 {
                        go5.push(st.far.go[c] / st.far.walk[c]);
                        walk5.push(st.far.walk[c] / d);
                    }
                } else if (8.0..=12.0).contains(&d) {
                    c10.push(st.far.c[c]);
                }
            }
        }
        // the frontier's shares, as the year's births were reckoned, weighed by people
        let (mut fr, mut li, mut lift, mut people) = (0.0, 0.0, 0.0, 0.0);
        let mut motor = 0.0;
        for t in 0..st.T_max {
            if !st.town_active[t] {
                continue;
            }
            let p = st.pop[t];
            people += p;
            let free = st.frontier.free.get(t).copied().unwrap_or(0.0);
            let lifted = st.frontier.lifted.get(t).copied().unwrap_or(0.0);
            fr += p * free;
            li += p * lifted;
            lift += p * (1.0 + Pr.frontier.births * lifted);
            motor += p * far::motor_share(st, t);
        }
        let people = people.max(1.0);
        let mut line = format!("{y},{:.0},{:.1},{:.5}", st.pop.iter().sum::<f64>(), all, if all > 0.0 { far / all } else { f64::NAN });
        for k in 0..5 {
            line += &format!(",{:.1},{}", hands[k], squares[k]);
        }
        line += &format!(",{:.5},{:.5},{:.5},{:.5},{:.5},{:.4},{:.4},{:.4}", fr / people, li / people, lift / people, median(c5), median(c10), motor / people, median(go5), median(walk5));
        writeln!(f, "{line}").unwrap();
    }
}
