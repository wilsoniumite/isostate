//! Where on a planet a region is most an archipelago (ready-planets, 21
//! December 2026): every place on a lattice of middles where a region is half
//! land as the game reads it (`globeland::chosen_by`, so that a region put
//! there stays there), screened for its landmasses on a lattice of 4 km, and
//! the best few laid flat and measured as the ready planets' check measures
//! them (`carried::Measures`: landmasses of 25 cells, 100 km², or more, and
//! the largest's share of the land).
//!
//!     cargo run --profile work -p isostate-core --example islands_search -- SEEDS [--step KM] [--best N]
//!
//! One line a place: the planet, the knobs that put a region there, the
//! screen's landmasses and largest share, then the measured ones.
#![allow(non_snake_case)]
use isostate_core::globeland;
use isostate_core::island::Island;
use isostate_core::params::Rules;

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

/// Landmasses of a grid of `nx` by `ny` points (true: land), joined side by side: their sizes.
fn masses(on: &[bool], nx: usize, ny: usize) -> Vec<usize> {
    let mut seen = vec![false; on.len()];
    let mut out = Vec::new();
    for s in 0..on.len() {
        if !on[s] || seen[s] {
            continue;
        }
        let (mut stack, mut k) = (vec![s], 0usize);
        seen[s] = true;
        while let Some(c) = stack.pop() {
            k += 1;
            let (x, y) = (c % nx, c / nx);
            for (ok, d) in [(x > 0, c.wrapping_sub(1)), (x + 1 < nx, c + 1), (y > 0, c.wrapping_sub(nx)), (y + 1 < ny, c + nx)] {
                if ok && on[d] && !seen[d] {
                    seen[d] = true;
                    stack.push(d);
                }
            }
        }
        out.push(k);
    }
    out
}

/// The measured landmasses of a region laid flat: those of 25 cells or more, and the largest's share of the land, per cent.
fn measured(seed: u64, knobs: &str) -> Result<(usize, f64, f64), String> {
    let mut p = Rules::Game.params();
    Island::parse(knobs)?.set(&mut p)?;
    let area = globeland::area(seed, &p.land.globe)?;
    let w = globeland::build(&area, seed, p.W, p.H, p.n_towns, &p.land);
    let land = w.land.iter().filter(|&&l| l).count();
    let m = masses(&w.land, w.W, w.land.len() / w.W);
    let big = m.iter().filter(|&&k| k >= 25).count();
    let largest = 100.0 * m.iter().copied().max().unwrap_or(0) as f64 / land.max(1) as f64;
    Ok((big, largest, 100.0 * land as f64 / w.land.len() as f64))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |name: &str| a.iter().position(|s| s == name).and_then(|i| a.get(i + 1)).cloned();
    let step: f64 = arg("--step").map_or(24.0, |s| s.parse().unwrap());
    let best: usize = arg("--best").map_or(6, |s| s.parse().unwrap());
    // `--knobs NAME=VALUE,...`: the globe's knobs every planet is made with (island.rs), before the place's
    let base = arg("--knobs").map(|k| format!("{k},")).unwrap_or_default();
    globeland::hold_planets(true);
    for seed in seeds(a.first().map_or("3", String::as_str)) {
        // the planet made (or its region read) once, and held
        let mut p = Rules::Game.params();
        Island::parse(base.trim_end_matches(',')).and_then(|i| i.set(&mut p)).expect("--knobs");
        if let Err(e) = globeland::area(seed, &p.land.globe) {
            println!("{seed}\t{e}");
            continue;
        }
        let whole = match globeland::whole_in_hand(seed, &p.land.globe) {
            Some(w) => w,
            None => {
                // its region was kept and the planet not made: make it now to hold it
                let s = p.land.globe.settings().unwrap();
                let pl = isostate_globe::make(seed, &s);
                let worn = isostate_globe::wear(&pl);
                let whole = std::sync::Arc::new((pl, worn));
                // held, so that each place measured is laid flat from it and not made again
                globeland::give_to_hand(seed, &p.land.globe, whole.clone());
                whole
            }
        };
        let w = &whole.1;
        let r = w.climate.grid.radius_km;
        let land = |q: isostate_globe::grid::V3| {
            let c = w.grid.cell_of(q);
            w.height_m[c] + w.ice(c) > 0.0
        };
        let (ns, ew) = (240.0, 336.0);
        let lim = globeland::lat_limit(r);
        let mut found: Vec<(f64, usize, f64, f64, f64)> = Vec::new();
        let dlat = (step / r).to_degrees();
        let mut lat: f64 = -lim;
        while lat <= lim {
            let dlon = (step / (r * isostate_globe::m::cos(lat.to_radians()).max(0.05))).to_degrees();
            let mut lon: f64 = -180.0;
            while lon < 180.0 {
                let fr = isostate_globe::area::Area { lat: lat.to_radians(), lon: lon.to_radians(), ns_km: ns, ew_km: ew, radius_km: r };
                let pts = fr.lattice(8.0);
                let share = pts.iter().filter(|&&(_, _, q)| land(q)).count() as f64 / pts.len().max(1) as f64;
                if (globeland::REGION_LAND + 0.01..=1.0 - globeland::REGION_SEA - 0.01).contains(&share) {
                    let fine = fr.lattice(4.0);
                    let (nx, ny) = ((ew / 4.0).round() as usize, (ns / 4.0).round() as usize);
                    let on: Vec<bool> = fine.iter().map(|&(_, _, q)| land(q)).collect();
                    let n_land = on.iter().filter(|&&b| b).count();
                    let m = masses(&on, nx, ny);
                    // 100 km² is 6.25 points of 16 km²
                    let big = m.iter().filter(|&&k| k >= 7).count();
                    let largest = 100.0 * m.iter().copied().max().unwrap_or(0) as f64 / n_land.max(1) as f64;
                    // the coast: land points with sea beside them, which islands have most of
                    let coast = (0..on.len()).filter(|&c| on[c] && {
                        let (x, y) = (c % nx, c / nx);
                        (x > 0 && !on[c - 1]) || (x + 1 < nx && !on[c + 1]) || (y > 0 && !on[c - nx]) || (y + 1 < ny && !on[c + nx])
                    }).count();
                    // the score: more landmasses, the largest smaller, the coast longer
                    found.push((big as f64 * 100.0 - largest + coast as f64 / 10.0, big, largest, lat, lon));
                }
                lon += dlon;
            }
            lat += dlat;
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        eprintln!("planet {seed}: {} places half land (radius {r:.0} km, {} cells); the best screened {:?}", found.len(), w.grid.n, found.iter().take(5).map(|f| (f.1, f.2.round(), f.3, f.4)).collect::<Vec<_>>());
        // the best, no two within 100 km of each other
        let mut taken: Vec<(f64, f64)> = Vec::new();
        for &(_, big, largest, lat, lon) in &found {
            if taken.len() >= best {
                break;
            }
            let near = taken.iter().any(|&(la, lo)| {
                let dy = (la - lat).to_radians() * r;
                let dx = (lo - lon).to_radians() * r * isostate_globe::m::cos(lat.to_radians());
                (dx * dx + dy * dy).sqrt() < 80.0
            });
            if near {
                continue;
            }
            taken.push((lat, lon));
            let knobs = format!("{base}lat={lat:.2},lon={lon:.2}");
            match measured(seed, &knobs) {
                Ok((mb, ml, lp)) => println!("{seed}\t{knobs}\tscreen {big} {largest:.0}%\tmeasured {mb} masses, largest {ml:.0}%, land {lp:.0}%"),
                Err(e) => println!("{seed}\t{knobs}\t{e}"),
            }
        }
    }
}
