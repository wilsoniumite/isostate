//! A survey of planets for the named ones and the first game (ready-planets,
//! 21 December 2026): one row a planet, its region at its default place on the
//! game's rules, read as the ready planets' checks read it
//! (`isostate-viewer`'s `carried::Measures`, whose reading this repeats), with
//! what its ground can ever make (`can_make::region`) and the people a start
//! gives in 1750.
//!
//!     cargo run --profile work -p isostate-core --example planet_survey -- SEEDS [--start half] [--knobs K]
//!
//! SEEDS is `3`, `1-8` or `1,4,9`. Each planet is read from where it is kept
//! (`globeland::cache_dir`), or made and kept (minutes). Fields, tab between:
//! the planet, where its region lies, land % of the map, the share of the land
//! in Köppen's five groups (A B C D E), mountains % of the land, the highest
//! ground m, lakes km² and the largest, the most water a river brings in m³/s,
//! landmasses of 100 km² or more and the largest's share of the land, cells
//! with coal and with iron ore, the goods the ground can make of all, the
//! roots it lacks that open most (each with how many it opens), the people in
//! 1750 and the towns, and which of the named checks it passes (A average,
//! M mountains, L lakes, R river, I islands).
#![allow(non_snake_case)]
use isostate_core::globeland;
use isostate_core::island::Island;
use isostate_core::params::Rules;
use isostate_core::save::{Game, Switches};

fn seeds(s: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for part in s.split(',') {
        match part.split_once('-') {
            Some((a, b)) => out.extend(a.parse::<u64>().unwrap()..=b.parse::<u64>().unwrap()),
            None => out.push(part.parse().unwrap()),
        }
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| a.iter().position(|s| s == name).and_then(|i| a.get(i + 1)).cloned();
    let list = seeds(a.first().map_or("1-8", String::as_str));
    let start = arg("--start").unwrap_or_else(|| "half".into());
    let knobs = arg("--knobs").unwrap_or_default();
    println!("planet\twhere\tland %\tA\tB\tC\tD\tE\tmountains %\thighest m\tlakes km2\tlargest lake\triver m3/s\tmasses\tlargest mass %\tcoal\tore\tcan make\tof\troots\tpeople 1750\ttowns\tpasses");
    for seed in list {
        let mut p = Rules::Game.params();
        let island = Island::parse(&knobs).expect("--knobs");
        island.set(&mut p).expect("--knobs");
        let area = match globeland::area(seed, &p.land.globe) {
            Ok(a) => a,
            Err(e) => {
                println!("{seed}\t{e}");
                continue;
            }
        };
        let w = globeland::build(&area, seed, p.W, p.H, p.n_towns, &p.land);
        let n = w.land.len();
        let land: Vec<usize> = (0..n).filter(|&c| w.land[c]).collect();
        let pct = |k: usize| 100.0 * k as f64 / land.len().max(1) as f64;
        let mut groups = [0usize; 5];
        for &c in &land {
            groups[match area.months.koppen_name(c).chars().next() {
                Some('A') => 0,
                Some('B') => 1,
                Some('C') => 2,
                Some('D') => 3,
                _ => 4,
            }] += 1;
        }
        let tilt = p.land.globe.settings().map_or(globeland::EARTH_TILT_DEG, |s| s.climate.tilt_deg);
        let mended = globeland::Mended::of(&area, tilt);
        let (wide, mut seen, mut masses) = (w.W, vec![false; n], Vec::new());
        for s in 0..n {
            if !w.land[s] || seen[s] {
                continue;
            }
            let (mut stack, mut k) = (vec![s], 0usize);
            seen[s] = true;
            while let Some(c) = stack.pop() {
                k += 1;
                let (x, y) = (c % wide, c / wide);
                for (ok, d) in [(x > 0, c.wrapping_sub(1)), (x + 1 < wide, c + 1), (y > 0, c.wrapping_sub(wide)), (c + wide < n, c + wide)] {
                    if ok && w.land[d] && !seen[d] {
                        seen[d] = true;
                        stack.push(d);
                    }
                }
            }
            masses.push(k);
        }
        let cells_of = |ground: &str| w.ores.iter().find(|o| o.ground == ground).map_or(0, |o| o.field.iter().filter(|&&v| v > 0.0).count());
        let landp = 100.0 * land.len() as f64 / n.max(1) as f64;
        let g = groups.map(pct);
        let mountains = pct(land.iter().filter(|&&c| w.terrain[c] == isostate_core::world::MOUNTAINS).count());
        let highest = area.ground_m.iter().copied().fold(f32::MIN, f32::max) as f64;
        let lakes: f64 = mended.lakes.iter().map(|l| l.area_km2).sum();
        let largest_lake = mended.lakes.iter().map(|l| l.area_km2).fold(0.0, f64::max);
        let river = area.inflow.iter().map(|i| i.1).fold(0.0f32, f32::max) as f64;
        let (coal, ore) = (cells_of("coal"), cells_of("iron"));
        let big = masses.iter().filter(|&&k| k >= 25).count();
        let largest_mass = pct(masses.iter().copied().max().unwrap_or(0));
        drop(w);
        // the checks of `carried::Trait::holds`
        let most = g.iter().copied().fold(0.0, f64::max);
        let mut passes = String::new();
        if (45.0..=80.0).contains(&landp) && most <= 65.0 && mountains <= 15.0 && coal >= 60 && ore >= 100 {
            passes.push('A');
        }
        if mountains >= 20.0 && highest >= 4000.0 {
            passes.push('M');
        }
        if lakes >= 400.0 {
            passes.push('L');
        }
        if river >= 140.0 {
            passes.push('R');
        }
        if big >= 4 && largest_mass <= 80.0 {
            passes.push('I');
        }
        // the start: what its ground can make, and its people
        let (can, of, roots, people, towns) = match Game::begin_with(Rules::Game, seed, 0, 2050, &start, Switches::default(), &island) {
            Ok(game) => {
                let (st, C) = (&game.sim.st, &game.sim.content);
                let r = isostate_core::can_make::region(st, C);
                let roots: Vec<String> = r.roots.iter().take(8).map(|x| format!("{} {}", C.good_name[x.good], x.opens.len())).collect();
                let act = |t: usize| st.town_active.get(t).copied().unwrap_or(false);
                let people: f64 = (0..st.pop.len()).filter(|&t| act(t)).map(|t| st.pop[t]).sum();
                let towns = (0..st.pop.len()).filter(|&t| act(t)).count();
                (r.count, C.G, roots.join(", "), people, towns)
            }
            Err(e) => (0, 0, format!("no start: {e}"), 0.0, 0),
        };
        println!(
            "{seed}\t{:.1}° {} {:.1}° {}\t{landp:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{mountains:.1}\t{highest:.0}\t{lakes:.0}\t{largest_lake:.0}\t{river:.0}\t{big}\t{largest_mass:.0}\t{coal}\t{ore}\t{can}\t{of}\t{roots}\t{people:.0}\t{towns}\t{passes}",
            area.lat_deg.abs(),
            if area.lat_deg < 0.0 { "S" } else { "N" },
            area.lon_deg.abs(),
            if area.lon_deg < 0.0 { "W" } else { "E" },
            g[0],
            g[1],
            g[2],
            g[3],
            g[4],
        );
    }
}
