//! A piece of a globe beside the island of the same number (docs/rules/land.md,
//! "Stage 5b: a piece of a globe"): what the land is, cell by cell, before any
//! run.
//!
//!     cargo run --profile work -p isostate-core --example globe_land -- SEEDS [NAME=VALUE,...]
//!
//! SEEDS is `3` or `1-8`; the settings are the island's, said after `globe=1`
//! (`rain=1.5,land=0.4`). Each planet is read from where it is kept
//! (`globeland::cache_dir`), or made and kept (a minute). Two lines a seed, the
//! globe's and the island's: land cells, the frontier's land cells, mountains,
//! hills, river and navigable cells, coast, lakes, river lines and those that end
//! on the land, cells with coal and with ore (and the mean of each over them),
//! fertile cells (over 0.5), woods (forest_pot over 0.5), the first towns found
//! of six and landfall's harbour, and the mean year's rain on the land. Then the
//! globe's Köppen groups on its land, the share of its land under today's ice,
//! and the water's faults the hand-over found.
#![allow(non_snake_case)]
use isostate_core::globeland;
use isostate_core::island::Island;
use isostate_core::landwater::RiverEnd;
use isostate_core::params::default_params;
use isostate_core::world::{HILLS, MOUNTAINS, World};

fn seeds(s: &str) -> Vec<u64> {
    match s.split_once('-') {
        Some((a, b)) => (a.parse().unwrap()..=b.parse().unwrap()).collect(),
        None => s.split(',').map(|v| v.parse().unwrap()).collect(),
    }
}

fn line(name: &str, w: &World) {
    let n = w.land.len();
    let count = |v: &dyn Fn(usize) -> bool| (0..n).filter(|&c| v(c)).count();
    let lf = w.landform.as_deref().unwrap();
    let mean = |f: &[f64]| {
        let (s, k) = (0..n).filter(|&c| f[c] > 0.0).fold((0.0, 0), |(s, k), c| (s + f[c], k + 1));
        if k > 0 { s / k as f64 } else { 0.0 }
    };
    let land = count(&|c| w.land[c]);
    let rain = (0..n).filter(|&c| w.land[c]).map(|c| lf.rain[c] as f64).sum::<f64>() / land.max(1) as f64;
    let harbour = isostate_core::landfall::site(w).map_or("none".to_string(), |c| format!("({}, {})", c % w.W, c / w.W));
    println!(
        "{name:<7} land {land:5} wild {:4} mountains {:4} hills {:4} river {:4} navigable {:4} coast {:4} lakes {:3} lines {:4} (on land {:3}) coal {:4} ({:.2}) ore {:4} ({:.2}) fertile {:4} woods {:4} towns {} {:?} harbour {harbour} rain {rain:.0} mm",
        count(&|c| w.land[c] && lf.is_wild(c)),
        count(&|c| w.land[c] && w.terrain[c] == MOUNTAINS),
        count(&|c| w.land[c] && w.terrain[c] == HILLS),
        count(&|c| w.river[c]),
        count(&|c| w.navigable[c]),
        count(&|c| w.coast[c]),
        lf.lakes.len(),
        lf.rivers.len(),
        lf.rivers.iter().filter(|r| r.end == RiverEnd::Land).count(),
        count(&|c| w.coal[c] > 0.0),
        mean(&w.coal),
        count(&|c| w.ore[c] > 0.0),
        mean(&w.ore),
        count(&|c| w.fertility[c] > 0.5),
        count(&|c| w.forest_pot[c] > 0.5),
        w.town_sites.len(),
        w.town_sites.iter().map(|&c| (c % w.W, c / w.W)).collect::<Vec<_>>(),
    );
    // the lie of the land: the mean height of a land cell, and the share of the land by height and by relief
    let zs: Vec<f64> = (0..n).filter(|&c| w.land[c]).map(|c| w.h[c] * lf.h_ref).collect();
    let share = |f: &dyn Fn(f64) -> bool| 100.0 * zs.iter().filter(|&&z| f(z)).count() as f64 / zs.len().max(1) as f64;
    let rough = 100.0 * (0..n).filter(|&c| w.land[c] && lf.relief[c] > 260.0).count() as f64 / land.max(1) as f64;
    println!(
        "        mean height {:.0} m; land under 150 m {:.1}%, 150-380 {:.1}%, 380-760 {:.1}%, over 760 {:.1}%; relief over 260 m {rough:.1}%",
        zs.iter().sum::<f64>() / zs.len().max(1) as f64,
        share(&|z| z < 150.0),
        share(&|z| (150.0..380.0).contains(&z)),
        share(&|z| (380.0..760.0).contains(&z)),
        share(&|z| z >= 760.0)
    );
    // the lie of the land by slope (a cell's mean steepest fall from a node), and the fields' means on the land
    let sl: Vec<f64> = (0..n).filter(|&c| w.land[c]).map(|c| lf.slope[c] as f64).collect();
    let sshare = |a: f64, b: f64| 100.0 * sl.iter().filter(|&&s| s >= a && s < b).count() as f64 / sl.len().max(1) as f64;
    let on_land = |f: &[f64]| (0..n).filter(|&c| w.land[c]).map(|c| f[c]).sum::<f64>() / land.max(1) as f64;
    println!(
        "        slope under 0.025 {:.1}%, 0.025-0.05 {:.1}%, 0.05-0.1 {:.1}%, 0.1-0.2 {:.1}%, over 0.2 {:.1}%; means on the land: fertility {:.3} pasture {:.3} woods {:.3}; fertile cells off the mountains {}",
        sshare(0.0, 0.025),
        sshare(0.025, 0.05),
        sshare(0.05, 0.1),
        sshare(0.1, 0.2),
        sshare(0.2, f64::INFINITY),
        on_land(&w.fertility),
        on_land(&w.pasture),
        on_land(&w.forest_pot),
        count(&|c| w.land[c] && w.terrain[c] != MOUNTAINS && w.fertility[c] > 0.5),
    );
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let list = seeds(a.first().map_or("3", String::as_str));
    let words = a.get(1).cloned().unwrap_or_default();
    for seed in list {
        let mut P = default_params();
        P.seed = seed;
        Island::parse(&format!("globe=1,{words}")).and_then(|i| i.set(&mut P)).unwrap();
        let t = std::time::Instant::now();
        let kept = globeland::cached(seed, &P.land.globe);
        let area = globeland::area(seed, &P.land.globe).unwrap();
        let took = t.elapsed().as_secs_f64();
        let g = globeland::build(&area, seed, P.W, P.H, P.n_towns, &P.land);
        println!("seed {seed}: the area at {:.1} N {:.1} E, {} in {took:.2} s", area.lat_deg, area.lon_deg, if kept { "read" } else { "made" });
        line("globe", &g);
        let I = isostate_core::params::island_params();
        let island = isostate_core::landcells::generate_land(seed, I.W, I.H, I.n_towns, &I.land);
        line("island", &island);
        let m = area.months.clone();
        let mut groups = [0usize; 5];
        let (mut ice, mut landc) = (0usize, 0usize);
        for c in 0..g.land.len() {
            if g.land[c] {
                landc += 1;
                let name = m.koppen_name(c);
                let k = match name.chars().next() {
                    Some('A') => 0,
                    Some('B') => 1,
                    Some('C') => 2,
                    Some('D') => 3,
                    _ => 4,
                };
                groups[k] += 1;
            }
        }
        let fine = area.fine;
        for k in 0..area.ice_m.len() {
            if !area.sea[k] && area.ice_m[k] > 1.0 {
                ice += 1;
            }
        }
        let pct = |v: usize| 100.0 * v as f64 / landc.max(1) as f64;
        println!(
            "        Köppen A {:.1} B {:.1} C {:.1} D {:.1} E {:.1} per cent of the land cells; ice {:.2} per cent of the land nodes; coldest {:.1} warmest {:.1} °C; faults {}",
            pct(groups[0]),
            pct(groups[1]),
            pct(groups[2]),
            pct(groups[3]),
            pct(groups[4]),
            100.0 * ice as f64 / (area.sea.iter().filter(|&&s| !s).count().max(1)) as f64,
            (0..g.land.len()).filter(|&c| g.land[c]).map(|c| m.coldest_c(c)).fold(f32::INFINITY, f32::min),
            (0..g.land.len()).filter(|&c| g.land[c]).map(|c| m.warmest_c(c)).fold(f32::NEG_INFINITY, f32::max),
            area.faults.len()
        );
        let _ = fine;
        // each cell's year (`globeland::season`), on the land: the four numbers' ranges and the corn's climate
        let tilt = P.land.globe.settings().unwrap().climate.tilt_deg;
        let ss: Vec<globeland::Season> = (0..g.land.len()).filter(|&c| g.land[c] && !g.landform.as_deref().unwrap().is_wild(c)).map(|c| m.season(c, tilt)).collect();
        let q = |f: &dyn Fn(&globeland::Season) -> f64| {
            let mut v: Vec<f64> = ss.iter().map(f).collect();
            v.sort_by(f64::total_cmp);
            let at = |p: f64| v[((v.len() - 1) as f64 * p) as usize];
            format!("{:.2}/{:.2}/{:.2}", at(0.1), at(0.5), at(0.9))
        };
        let corn = |s: &globeland::Season| globeland::corn_climate(s, 0.0);
        let isl = globeland::island_season();
        println!(
            "        the year (tenth/median/ninth tenth): coldest {} warmest {} GDD5 {} wetness {} rain {} used {} corn climate {}; warmest under 10 °C {:.1}%; the island's year: GDD5 {:.0} wetness {:.2} evaporation {:.0} used {:.0} mm",
            q(&|s| s.coldest_c as f64),
            q(&|s| s.warmest_c as f64),
            q(&|s| s.growing_dd as f64),
            q(&|s| s.wetness as f64),
            q(&|s| s.rain_mm as f64),
            q(&|s| s.used_mm as f64),
            q(&corn),
            100.0 * ss.iter().filter(|s| s.warmest_c < 10.0).count() as f64 / ss.len().max(1) as f64,
            isl.growing_dd,
            isl.wetness,
            isl.evaporation_mm,
            isl.used_mm
        );
    }
}
