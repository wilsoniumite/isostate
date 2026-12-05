//! The roads over standing water (docs/designs/globe.md, "Before 0.3.0"):
//! every stretch of a drawn course that lies over the sea or a lake, on each
//! land asked for, in the years asked for.
//!
//!     cargo run --profile work -p isostate-core --example water_runs -- [--seeds gate|7|1-8]
//!         [--years 1750,1800,1850,1900] [--start settled|landfall] [--island NAME=VALUE,...] [--list]
//!
//! Water here is the land's nodes': a spot is over water where the node
//! nearest it is under the sea or a lake, which is where the picture draws
//! the water's edge. By land and year: the links drawn, how many of them
//! cross standing water for 100 m or more, the stretches by length (to 100 m,
//! to 350 m, to 1 km, longer), the longest, the kilometres in all, and how
//! many of those kilometres the search's own squares take for water. With
//! `--list` every stretch of 100 m or more is named: its link's kind, the
//! year its course was found, its length, the deepest node under it and
//! where it is, in cells.
#![allow(non_snake_case)]
use isostate_core::courses;
use isostate_core::island::Island;
use isostate_core::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut seeds, mut years, mut landfall, mut list, mut words) = ("gate".to_string(), vec![1750i64, 1800, 1850, 1900], false, false, String::new());
    let mut k = 0;
    while k < args.len() {
        match args[k].as_str() {
            "--seeds" => {
                k += 1;
                seeds = args[k].clone();
            }
            "--years" => {
                k += 1;
                years = args[k].split(',').map(|y| y.parse().unwrap()).collect();
            }
            "--start" => {
                k += 1;
                landfall = args[k] == "landfall";
            }
            "--island" => {
                k += 1;
                words = args[k].clone();
            }
            "--list" => list = true,
            a => panic!("unknown argument {a}"),
        }
        k += 1;
    }
    let (seeds, own) = sweep::parse_areas(&seeds).unwrap();
    let last = *years.iter().max().unwrap();
    let outs: Vec<String> = std::thread::scope(|sc| {
        let hs: Vec<_> = seeds
            .iter()
            .map(|&seed| {
                let (years, own, words) = (&years, &own, &words);
                sc.spawn(move || {
                    let mut P = default_params();
                    P.seed = seed;
                    P.n_families = 6;
                    P.end_year = Some(last);
                    if landfall {
                        isostate_core::landfall::landfall(&mut P);
                    }
                    if let Some((_, isl)) = own.iter().find(|o| o.0 == seed) {
                        isl.set(&mut P).unwrap();
                    }
                    if !words.is_empty() {
                        Island::parse(words).unwrap().set(&mut P).unwrap();
                    }
                    let mut sim = sim::start(&P, default_content());
                    let mut out = format!("\n{}\n  year  drawn  crossing  <100m  <=350m  <=1km  longer  longest m  km over water  of it searched  refusals lifted (steep, water)\n", sweep::land_word(&P));
                    let mut say = |sim: &mut sim::Sim, year: i64| {
                        let runs = courses::water_runs(&mut sim.st);
                        let drawn = sim.st.wc.drawn.iter().filter(|&&d| d).count();
                        let mut links: Vec<u32> = runs.iter().filter(|r| r.metres >= 100.0).map(|r| r.link).collect();
                        links.dedup();
                        let n = |lo: f32, hi: f32| runs.iter().filter(|r| r.metres >= lo && r.metres < hi).count();
                        let longest = runs.iter().map(|r| r.metres).fold(0.0, f32::max);
                        let seen: f32 = runs.iter().map(|r| r.searched).sum::<f32>() / 1000.0;
                        let km: f32 = runs.iter().map(|r| r.metres).sum::<f32>() / 1000.0;
                        out += &format!("  {year}  {drawn:5}  {:8}  {:5}  {:6}  {:5}  {:6}  {longest:9.0}  {km:13.1}  {seen:14.1}  {:?}\n", links.len(), n(0.0, 100.0), n(100.0, 350.5), n(350.5, 1000.5), n(1000.5, f32::INFINITY), sim.st.wc.lifted);
                        if list {
                            for r in runs.iter().filter(|r| r.metres >= 100.0) {
                                out += &format!("        {} of {}: {:.0} m ({:.0} m of it water to the search), {:.1} m deep, at {:.2},{:.2}\n", courses::KINDS[r.kind as usize], r.year, r.metres, r.searched, r.deepest, r.at.0, r.at.1);
                            }
                        }
                    };
                    if years.contains(&(sim.year - 1)) || years.contains(&sim.year) {
                        let y = sim.year;
                        say(&mut sim, y);
                    }
                    while sim.year <= sim.end_year {
                        let year = sim.year;
                        sim::run_year(&mut sim).expect("money is conserved");
                        if years.contains(&year) && year != 1750 {
                            say(&mut sim, year);
                        }
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for o in outs {
        print!("{o}");
    }
}
