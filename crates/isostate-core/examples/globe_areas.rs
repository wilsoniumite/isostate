//! What each planet's played area covers (docs/designs/globe.md at the tag v0.6.0, "Stage 5c2"):
//! one line a planet, for choosing the areas the gate's sweeps play.
//!
//!     cargo run --profile work -p isostate-core --example globe_areas -- SEEDS [--coal]
//!
//! SEEDS is `3`, `1-8` or `1,4,9`. Each planet is read from where it is kept
//! (`globeland::cache_dir`), or made and kept (a minute). The line, tab between
//! its fields: the planet, where its area lies, its land cells and their share
//! of the map, the coast's cells, the share of the land in each of Köppen's
//! groups (A tropical, B dry, C temperate, D cold, E polar), the land above
//! the tree line (warmest month under 10 °C), today's ice (the share of the
//! land's nodes under it, and of all the area's nodes), the rivers that come
//! in across the frontier (how many, and the most water one carries, m³/s),
//! mountains and hills (per cent of the land), the corn land (fertility summed
//! over the land below the mountains and inside the frontier, cells; over the
//! island's, `globeland::ISLAND_CORN_LAND`), the mean fertility of that land,
//! the cells with coal and with ore,
//! the year's rain on the land (the driest tenth, the median, the wettest
//! tenth, mm), and the key grounds the region lacks (`globeland::KEY_GROUNDS`).
//!
//! `--knobs NAME=VALUE,...` makes each planet with those of the globe's knobs.
//! `--coal` prints, beside each planet's line, how its coal is graded: the
//! planet's grade of each coal cell (a cell's mean over its dry nodes, 0 to 1)
//! by tenths of the cells, the share of them the scale holds at the field's
//! most.
//!
//! `--grounds` prints, beside each planet's line, the grounds of matter's crust
//! the region holds (`globeland::grounds_held`) out of all of them, those it
//! lacks, and the goods it can ever make (`mines::makeable`) out of those a
//! region holding every ground could: how much a region's size buys of the
//! goods (the big-region piece, 20 December 2026).
//!
//! `--months` prints, beside each planet's line, the land's mean temperature and rain month by
//! month and its mean latitude: the region's year the view's seasons read (the hemisphere piece,
//! 20 December 2026).
//!
//! `--depths` prints, beside each planet's line, for each ground the region holds, its squares and
//! how they can come to be known (docs/rules/market-news.md): where a node shows it, and else by the
//! least depth to the top of a node holding it, in the bands of the survey's tools (`market_news`'s
//! `rods_m` and `bores`: by rods, by deep boring, by the cable tool, and deeper).
#![allow(non_snake_case)]
use isostate_core::globeland;
use isostate_core::params::default_params;
use isostate_core::world::{HILLS, MOUNTAINS, World};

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

fn tenths(mut v: Vec<f64>) -> String {
    if v.is_empty() {
        return "none".to_string();
    }
    v.sort_by(f64::total_cmp);
    let at = |p: f64| v[((v.len() - 1) as f64 * p) as usize];
    format!("{:.2} {:.2} {:.2} {:.2} {:.2}", at(0.1), at(0.25), at(0.5), at(0.75), at(0.9))
}

fn coal_line(name: &str, w: &World) {
    let v: Vec<f64> = w.ore_field("coal").unwrap_or(&[]).iter().copied().filter(|&v| v > 0.0).collect();
    let full = v.iter().filter(|&&x| x >= 1.0).count();
    println!("    {name}: coal cells {}, their field by tenths (10, 25, 50, 75, 90): {}; at the field's most {:.0}%; summed {:.0}", v.len(), tenths(v.clone()), 100.0 * full as f64 / v.len().max(1) as f64, v.iter().sum::<f64>());
}

/// For each ground `w` holds: its squares, those where a node shows it, and the rest by the least
/// depth to the top of a node holding it, against the survey's tools' reach.
fn depth_lines(w: &World, P: &isostate_core::params::Params) {
    let lf = w.landform.as_deref().unwrap();
    let ds = &lf.deposits;
    let mn = &P.market_news;
    let mut reach: Vec<(String, f64)> = vec![("rods".into(), mn.rods_m)];
    let mut tools: Vec<(&String, &f64)> = mn.bores.iter().collect();
    tools.sort_by(|a, b| a.1.total_cmp(b.1));
    reach.extend(tools.into_iter().map(|(n, &m)| (n.clone(), m)));
    let head: Vec<String> = reach.iter().map(|(n, m)| format!("{n} {m:.0} m")).collect();
    println!("    ground: squares, shown, then the rest by the least top within: {}, deeper", head.join(", "));
    for o in &w.ores {
        let Some(d) = ds.kind(&o.ground) else { continue };
        let (mut squares, mut shown, mut band) = (0usize, 0usize, vec![0usize; reach.len() + 1]);
        let mut tops = Vec::new();
        for c in 0..o.field.len() {
            if o.field[c] <= 0.0 {
                continue;
            }
            squares += 1;
            if ds.nodes(c, w.W).any(|k| d.shows(k)) {
                shown += 1;
                continue;
            }
            let top = ds.nodes(c, w.W).filter(|&k| d.holds(k)).map(|k| d.top_m(k) as f64).fold(f64::INFINITY, f64::min);
            tops.push(top);
            band[reach.iter().position(|r| top <= r.1).unwrap_or(reach.len())] += 1;
        }
        let tops = if tops.is_empty() { "none".to_string() } else { tenths(tops.into_iter().filter(|t| t.is_finite()).collect()) };
        println!("    {}: {squares}, shown {shown}, {}; hidden tops by tenths (10 25 50 75 90) {tops}", o.ground, band.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(" / "));
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let list = seeds(a.first().map_or("1-8", String::as_str));
    let coal = a.iter().any(|s| s == "--coal");
    let grounds = a.iter().any(|s| s == "--grounds");
    let months = a.iter().any(|s| s == "--months");
    let depths = a.iter().any(|s| s == "--depths");
    // the content a game is played on (`tree::content`: the Matter world's goods laid on the game's)
    let content = isostate_core::tree::content(&default_params(), isostate_core::params::Rules::Game.content()).expect("the game's content");
    println!("planet\twhere\tland\tland %\tcoast\tA\tB\tC\tD\tE\tno trees %\tice % of land\tice % of area\trivers in\tmost m3/s\tmountains %\thills %\tcorn land\tover island's\tmean fertility\tcoal\tore\train 10/50/90\thighest m\tland over 3,277 m %\tlakes km2\tlargest lake km2\tkey grounds lacking");
    // `--knobs NAME=VALUE,...`: the globe's knobs for every planet asked for (island.rs)
    let knobs = a.iter().position(|s| s == "--knobs").and_then(|i| a.get(i + 1)).cloned();
    for seed in list {
        let mut P = default_params();
        if let Some(k) = &knobs {
            isostate_core::island::Island::parse(k).and_then(|i| i.set(&mut P)).expect("--knobs");
        }
        let area = match globeland::area(seed, &P.land.globe) {
            Ok(a) => a,
            Err(e) => {
                println!("{seed}\t{e}");
                continue;
            }
        };
        let w = globeland::build(&area, seed, P.W, P.H, P.n_towns, &P.land);
        let lf = w.landform.as_deref().unwrap();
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
        let cold = land.iter().filter(|&&c| area.months.warmest_c(c) < 10.0).count();
        let dry_nodes = area.sea.iter().filter(|&&s| !s).count();
        let ice_land = (0..area.sea.len()).filter(|&k| !area.sea[k] && area.ice_m[k] > 1.0).count();
        let ice_all = area.ice_m.iter().filter(|&&v| v > 1.0).count();
        let most = area.inflow.iter().map(|i| i.1).fold(0.0f32, f32::max);
        let corn = globeland::corn_land(&w);
        let mended = globeland::Mended::of(&area, P.land.globe.settings().map_or(globeland::EARTH_TILT_DEG, |s| s.climate.tilt_deg));
        let inside = land.iter().filter(|&&c| !lf.is_wild(c) && w.terrain[c] != MOUNTAINS).count();
        let mut rain: Vec<f64> = land.iter().map(|&c| lf.rain[c] as f64).collect();
        rain.sort_by(f64::total_cmp);
        let at = |p: f64| rain.get(((rain.len().max(1) - 1) as f64 * p) as usize).copied().unwrap_or(0.0);
        println!(
            "{seed}\t{:.0}° {} {:.0}° {}\t{}\t{:.0}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.1}\t{:.2}\t{:.2}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.2}\t{:.3}\t{}\t{}\t{:.0}/{:.0}/{:.0}\t{:.0}\t{:.1}\t{:.0}\t{:.0}\t{}",
            area.lat_deg.abs(),
            if area.lat_deg < 0.0 { "S" } else { "N" },
            area.lon_deg.abs(),
            if area.lon_deg < 0.0 { "W" } else { "E" },
            land.len(),
            100.0 * land.len() as f64 / n as f64,
            (0..n).filter(|&c| w.coast[c]).count(),
            pct(groups[0]),
            pct(groups[1]),
            pct(groups[2]),
            pct(groups[3]),
            pct(groups[4]),
            pct(cold),
            100.0 * ice_land as f64 / dry_nodes.max(1) as f64,
            100.0 * ice_all as f64 / area.ice_m.len().max(1) as f64,
            area.inflow.len(),
            most,
            pct(land.iter().filter(|&&c| w.terrain[c] == MOUNTAINS).count()),
            pct(land.iter().filter(|&&c| w.terrain[c] == HILLS).count()),
            corn,
            corn / globeland::ISLAND_CORN_LAND,
            corn / inside.max(1) as f64,
            w.ore_field("coal").unwrap_or(&[]).iter().filter(|&&v| v > 0.0).count(),
            w.ore_field("iron").unwrap_or(&[]).iter().filter(|&&v| v > 0.0).count(),
            at(0.1),
            at(0.5),
            at(0.9),
            // the highest ground, and the share of the dry nodes above what a built way's kept levels
            // reach (courses.rs keeps them in decimetres in sixteen bits: 3,276.7 m)
            area.ground_m.iter().copied().fold(f32::MIN, f32::max),
            100.0 * (0..area.sea.len()).filter(|&k| !area.sea[k] && area.ground_m[k] > 3276.7).count() as f64 / dry_nodes.max(1) as f64,
            // the lakes as the game has them (the planet's own, and the pockets of its sea that the
            // mend fills to their sills): together, and the largest
            mended.lakes.iter().map(|l| l.area_km2).sum::<f64>(),
            mended.lakes.iter().map(|l| l.area_km2).fold(0.0, f64::max),
            // the grounds a start cannot well do without that the region lacks (`globeland::KEY_GROUNDS`)
            Some(globeland::key_grounds_lacking(&w).join(", ")).filter(|s| !s.is_empty()).unwrap_or_else(|| "none".into()),
        );
        if months {
            // the land's months, as the view reads the region's year (the viewer's `region_year`): the
            // mean of each month over the dry cells, January first
            let mean = |of: &Vec<[f32; 12]>| -> [f64; 12] { std::array::from_fn(|m| land.iter().map(|&c| of[c][m] as f64).sum::<f64>() / land.len().max(1) as f64) };
            let (t, r) = (mean(&area.months.temp_c), mean(&area.months.rain_mm));
            let line = |v: &[f64; 12]| v.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(" ");
            println!("    land's mean °C, January first: {}", line(&t));
            println!("    land's mean rain mm: {}", line(&r));
            let lat = land.iter().map(|&c| area.months.lat_deg[c] as f64).sum::<f64>() / land.len().max(1) as f64;
            println!("    land's mean latitude {lat:.1}°; the area's middle {:.1}°", area.lat_deg);
        }
        if grounds {
            let all = isostate_matter::crust::grounds();
            let held = globeland::grounds_held(&w);
            let lacking: Vec<&String> = all.iter().filter(|g| !held.contains(g)).collect();
            let can = isostate_core::mines::makeable(Some(&w), &content).iter().filter(|&&b| b).count();
            let could = isostate_core::mines::makeable(None, &content).iter().filter(|&&b| b).count();
            println!("    grounds {} of {} ({:.0}%), goods makeable {} of {} ({:.0}%); lacking: {}", held.len(), all.len(), 100.0 * held.len() as f64 / all.len() as f64, can, could, 100.0 * can as f64 / could.max(1) as f64, lacking.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "));
            // the lakes, which the crossings number in 8 bits (`crossings::Fine::lake`, 255 at most)
            println!("    lakes {} (the crossings tell 255 apart)", mended.lakes.len());
        }
        if depths {
            depth_lines(&w, &P);
        }
        if coal {
            coal_line("the field", &w);
            // the planet's own grade of each coal cell, before the scale
            let (g, none) = (area.fine, isostate_globe::wear::NONE);
            let m = &mended;
            let mut grade = Vec::new();
            for c in 0..n {
                if w.ore_at("coal", c) <= 0.0 {
                    continue;
                }
                let (mut s, mut k) = (0.0f64, 0usize);
                for j in 0..g {
                    for i in 0..g {
                        let nd = ((c / w.W) * g + j) * area.fw() + (c % w.W) * g + i;
                        if !m.sea[nd] && m.lake[nd] == none {
                            s += globeland::node_x(&area, "coal", nd) as f64 * 255.0;
                            k += 1;
                        }
                    }
                }
                grade.push(s / k.max(1) as f64 / 255.0);
            }
            println!("    the planet's grade of those cells by tenths: {}", tenths(grade));
            // what other scales would make of the planet's grades: cells over the cut, the field's middle and
            // ninth tenth, the share at its most, and its sum
            let mut all = Vec::new();
            for c in 0..n {
                if !w.land[c] || lf.is_wild(c) {
                    continue;
                }
                let (mut s, mut k) = (0.0f64, 0usize);
                for j in 0..g {
                    for i in 0..g {
                        let nd = ((c / w.W) * g + j) * area.fw() + (c % w.W) * g + i;
                        if !m.sea[nd] && m.lake[nd] == none {
                            s += globeland::node_x(&area, "coal", nd) as f64 * 255.0;
                            k += 1;
                        }
                    }
                }
                all.push(s / k.max(1) as f64 / 255.0);
            }
            for scale in [2.0, 2.5, 3.0, 4.0] {
                let mut f: Vec<f64> = all.iter().map(|&v| v * scale).filter(|&v| v > 0.18).map(|v| v.min(1.0)).collect();
                f.sort_by(f64::total_cmp);
                let at = |p: f64| f.get(((f.len().max(1) - 1) as f64 * p) as usize).copied().unwrap_or(0.0);
                println!("    at a scale of {scale}: {} cells, middle {:.2}, ninth tenth {:.2}, at its most {:.0}%, summed {:.0}", f.len(), at(0.5), at(0.9), 100.0 * f.iter().filter(|&&v| v >= 1.0).count() as f64 / f.len().max(1) as f64, f.iter().sum::<f64>());
            }
        }
    }
}
