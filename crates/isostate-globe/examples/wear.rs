//! The planet worn by water (stage 4a): numbers and pictures.
//!
//!     cargo run --profile work -p isostate-globe --example wear -- --seeds 1-8 --out DIR
//!
//! makes each planet, wears it (`isostate_globe::wear`) and prints its
//! numbers: the time of each part, the processor's time and the peak memory
//! of the whole run so far, what is wrong with the water (none, on a good
//! planet), the land's height and relief before and after, the share of land
//! draining to closed basins, the lakes' share, the largest basins and their
//! rivers, the rock at the surface, the land near coal, iron, copper and salt,
//! what the played area of stage 2 holds, and Köppen's groups before and
//! after. With `--out` it also draws (`--pictures` names which, all by default):
//!
//! - `planet-NN.png`: the whole planet in shaded relief, its rivers drawn at
//!   their width by discharge, lakes blue and salt lakes white;
//! - `continent-NN.png`: the largest continent at full detail, before the wear
//!   (the plates' heights sampled up) and after;
//! - `area-NN.png`: the played area: relief, rivers and lakes, and beside it
//!   its geology after the wear;
//! - `profile-NN.png`: the longest river's long profile up its main stem, with the rock under it;
//! - `basin-NN.png`: the largest closed basin with its salt lake;
//! - `ranges-NN.png`: a range the last era raised beside one raised 3 to 6
//!   eras before, and their rock (deep time A shows the old one worn down);
//! - `geology-worn-NN.png`: the geological map drawn again from the wear;
//!
//! and `planets.png`, every seed on one sheet. Other options:
//!
//! - `--knob uplift=2` and `--set wear.k=3000`: knobs and settings, as `globe` takes them;
//! - `--n N`: the plates' grid; `--fine N`: the finest grid (`wear.n_fine`);
//! - `--quiet`: the numbers on one line a seed;
//! - `--knob-ends`: every knob (or `--only KEY,KEY`) at its two ends on each
//!   seed, made and worn, with the wear's time against the default's of its
//!   seed and anything wrong (`knobs::faults` and `knobs::worn_faults`);
//! - `--knob-sheet`: `knobs-wear.png`, the wear's three knobs at low, default
//!   and high on the first seed, each frame the largest continent worn (the
//!   river load's as its rock, since it moves the alluvium, not the heights);
//!   with `--only KEY,KEY`, those knobs instead (`knobs-KEY-KEY.png`);
//! - `--knob-sheet-ice`: `knobs-ice.png`, the ice's three knobs likewise, each
//!   frame 160 km about the default's largest fjord;
//! - `--knob-sheet-wander`: `knobs-wander.png`, the rivers' wander at low,
//!   default and high, 100 km about the played area's highest ground;
//! - `--before`: wears each planet again with the ice off and draws the two
//!   side by side (`range`, `range-rock`, `fjord`, `ria`, `flank`, `river`,
//!   `icecap`); `--before-set wear.wander=0,...` wears it again with those
//!   settings instead, and `--before-label` and `--after-label` title the two
//!   sides. Either prints the share of the rivers' course that runs at 0, 45
//!   or 90 degrees on the grid, before and after, and the fjords' widths.

use std::path::PathBuf;
use std::time::Instant;

use rayon::prelude::*;

use isostate_globe::m;
use isostate_globe::area::{self, Area};
use isostate_globe::grid::{V3, angle, cross, dot, from_lat_lon, unit};
use isostate_globe::picture::{Image, geology_colour, height_colour, map_point};
use isostate_globe::rock::{NEAR_M, Rich, Rock};
use isostate_globe::wear::NONE;
use isostate_globe::{Planet, Settings, Worn, make, wear};

#[cfg(windows)]
mod sys {
    #[repr(C)]
    struct Pmc {
        cb: u32,
        faults: u32,
        peak_working_set: usize,
        working_set: usize,
        a: usize,
        b: usize,
        c: usize,
        d: usize,
        pagefile: usize,
        peak_pagefile: usize,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        lo: u32,
        hi: u32,
    }
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(h: isize, p: *mut Pmc, cb: u32) -> i32;
        fn GetProcessTimes(h: isize, c: *mut FileTime, e: *mut FileTime, k: *mut FileTime, u: *mut FileTime) -> i32;
    }
    /// The process's peak working set, MB.
    pub fn peak_mb() -> f64 {
        let mut p = Pmc { cb: std::mem::size_of::<Pmc>() as u32, faults: 0, peak_working_set: 0, working_set: 0, a: 0, b: 0, c: 0, d: 0, pagefile: 0, peak_pagefile: 0 };
        unsafe {
            K32GetProcessMemoryInfo(GetCurrentProcess(), &mut p, p.cb);
        }
        p.peak_working_set as f64 / 1048576.0
    }
    /// The processor's time the process has had, s (user and kernel).
    pub fn cpu_s() -> f64 {
        let (mut c, mut e, mut k, mut u) = (FileTime::default(), FileTime::default(), FileTime::default(), FileTime::default());
        unsafe {
            GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u);
        }
        let t = |f: FileTime| ((f.hi as u64) << 32 | f.lo as u64) as f64 * 1e-7;
        t(k) + t(u)
    }
}
#[cfg(not(windows))]
mod sys {
    pub fn peak_mb() -> f64 {
        f64::NAN
    }
    pub fn cpu_s() -> f64 {
        f64::NAN
    }
}

fn parse_seeds(s: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for part in s.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let (a, b): (u64, u64) = (a.parse().unwrap(), b.parse().unwrap());
            out.extend(a..=b);
        } else {
            out.push(part.parse().unwrap());
        }
    }
    out
}

/// Where each land cell's water ends: `SEA`, or the cell where it stops (a
/// closed lake's or a playa's).
const SEA: u32 = u32::MAX - 1;

fn ends(w: &Worn) -> Vec<u32> {
    let n = w.grid.cells();
    let mut end = vec![NONE; n];
    for &c in &w.water.order {
        let c = c as usize;
        let r = w.water.rcv[c];
        end[c] = if r == NONE {
            c as u32
        } else if !w.is_land(r as usize) {
            SEA
        } else {
            end[r as usize]
        };
    }
    end
}

/// The longest way upstream from each cell, km.
fn upstream_km(w: &Worn) -> Vec<f32> {
    let n = w.grid.cells();
    let mut up = vec![0.0f32; n];
    for &c in w.water.order.iter().rev() {
        let c = c as usize;
        let r = w.water.rcv[c];
        if r != NONE && w.is_land(r as usize) {
            let d = w.grid.distance_km(c, r as usize) as f32;
            if up[c] + d > up[r as usize] {
                up[r as usize] = up[c] + d;
            }
        }
    }
    up
}

/// A basin: where its water ends, its area and its longest river.
struct Basin {
    mouth: usize,
    area_km2: f64,
    length_km: f64,
    q: f64,
    closed: bool,
}

fn basins(w: &Worn, up: &[f32]) -> Vec<Basin> {
    let mut out = Vec::new();
    for c in 0..w.grid.cells() {
        if !w.is_land(c) {
            continue;
        }
        let r = w.water.rcv[c];
        let closed = r == NONE;
        if closed || !w.is_land(r as usize) {
            // a closed lake's cells all end there: count the lake once, at its lowest cell
            if closed && w.water.lake[c] != NONE {
                let l = w.water.lake[c];
                let lowest = (0..1).map(|_| c).next().unwrap();
                let _ = lowest;
                let _ = l;
            }
            let last = if closed { 0.0 } else { w.grid.distance_km(c, r as usize) };
            out.push(Basin { mouth: c, area_km2: w.water.area_km2[c] as f64, length_km: up[c] as f64 + last, q: w.water.q[c] as f64, closed });
        }
    }
    // a closed lake of many cells is one basin
    let mut by_lake: std::collections::BTreeMap<u32, Basin> = std::collections::BTreeMap::new();
    let mut rest = Vec::new();
    for b in out {
        let l = w.water.lake[b.mouth];
        if b.closed && l != NONE {
            let e = by_lake.entry(l).or_insert(Basin { mouth: b.mouth, area_km2: 0.0, length_km: 0.0, q: 0.0, closed: true });
            e.area_km2 += b.area_km2;
            e.q += b.q;
            if b.length_km > e.length_km {
                e.length_km = b.length_km;
                e.mouth = b.mouth;
            }
        } else {
            rest.push(b);
        }
    }
    rest.extend(by_lake.into_values());
    rest.sort_by(|a, b| b.area_km2.total_cmp(&a.area_km2));
    rest
}

fn pct(v: &mut [f64], q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q).round() as usize]
}

struct Numbers {
    line: String,
    area_coal_iron: bool,
}

fn numbers(p: &Planet, w: &Worn, quiet: bool) -> Numbers {
    let g = &w.grid;
    let n = g.cells();
    let mut out = String::new();
    let say = |out: &mut String, s: String| {
        out.push_str(&s);
        out.push('\n');
    };
    // heights before and after
    let (mut hb, mut ha, mut ab, mut aa, mut sb, mut sa) = (Vec::new(), Vec::new(), 0.0, 0.0, 0.0, 0.0);
    for c in 0..n {
        let a = g.area_km2(c);
        if w.before_m[c] > 0.0 {
            hb.push(w.before_m[c] as f64);
            sb += a * w.before_m[c] as f64;
            ab += a;
        }
        if w.is_land(c) {
            let h = w.water.surface[c].max(w.height_m[c] as f64);
            ha.push(h);
            sa += a * h;
            aa += a;
        }
    }
    // local relief: the range of heights in each cell of the plates' grid
    let pg = &p.grid;
    let (lo, hi) = {
        let mut lo = vec![f32::INFINITY; pg.cells()];
        let mut hi = vec![f32::NEG_INFINITY; pg.cells()];
        for c in 0..n {
            if w.is_land(c) {
                let k = pg.cell_of(g.centre(c));
                lo[k] = lo[k].min(w.height_m[c]);
                hi[k] = hi[k].max(w.height_m[c]);
            }
        }
        (lo, hi)
    };
    let rel: Vec<f64> = (0..pg.cells()).filter(|&k| hi[k] > lo[k]).map(|k| (hi[k] - lo[k]) as f64).collect();
    let rel_mean = rel.iter().sum::<f64>() / rel.len().max(1) as f64;
    // closed basins, lakes
    let end = ends(w);
    let (mut closed, mut lake_a, mut salt_a, mut nlakes) = (0.0, 0.0, 0.0, 0);
    for c in 0..n {
        if !w.is_land(c) {
            continue;
        }
        let a = g.area_km2(c);
        if end[c] != SEA && end[c] != NONE {
            closed += a;
        }
        let l = w.water.lake[c];
        if l != NONE {
            lake_a += a;
            if w.water.lakes[l as usize].salt {
                salt_a += a;
            }
        }
    }
    for lk in &w.water.lakes {
        if lk.area_km2 > 0.0 {
            nlakes += 1;
        }
    }
    let playas = w.water.lakes.iter().filter(|l| l.playa).count();
    let salts = w.water.lakes.iter().filter(|l| l.salt && l.area_km2 > 0.0).count();
    let big_lakes = w.water.lakes.iter().filter(|l| l.area_km2 >= 10.0).count();
    let worn: Vec<f64> = (0..n).filter(|&c| w.is_land(c)).map(|c| w.worn_m[c] as f64).collect();
    let worn_mean = worn.iter().sum::<f64>() / worn.len().max(1) as f64;
    let mut worn_s = worn.clone();
    let faults = w.faults();
    // basins
    let up = upstream_km(w);
    let bs = basins(w, &up);
    // rock and riches at the surface
    let rich_list = [Rich::Coal, Rich::Iron, Rich::Copper, Rich::Salt];
    let per: Vec<(f64, [f64; Rock::COUNT], [bool; 4])> = (0..n)
        .into_par_iter()
        .filter(|&c| w.is_land(c) && !w.is_lake(c))
        .map(|c| {
            let a = g.area_km2(c);
            let mut rk = [0.0; Rock::COUNT];
            if (w.rock[c] as usize) < Rock::COUNT {
                rk[w.rock[c] as usize] = a;
            }
            let mut near = [false; 4];
            for (k, &r) in rich_list.iter().enumerate() {
                near[k] = w.within(p, c, r, NEAR_M as f32) > 0;
            }
            (a, rk, near)
        })
        .collect();
    let dry: f64 = per.iter().map(|v| v.0).sum();
    let mut rocks = [0.0; Rock::COUNT];
    let mut riches = [0.0; 4];
    for (a, rk, near) in &per {
        for k in 0..Rock::COUNT {
            rocks[k] += rk[k];
        }
        for k in 0..4 {
            if near[k] {
                riches[k] += a;
            }
        }
    }
    let rocks = rocks.map(|v| 100.0 * v / dry);
    let riches = riches.map(|v| 100.0 * v / dry);
    // the played area of stage 2
    let lapse = p.settings.climate.lapse_c_km;
    let hf = |q: V3| p.height_at(q);
    let found = area::best(&p.climate, &hf, lapse, 240.0, 168.0).map(|v| v.0);
    let (mut a_land, mut a_coal, mut a_iron) = (0.0f64, 0.0f64, 0.0f64);
    if let Some(ar) = &found {
        for (_, _, q) in ar.lattice(1.0) {
            let c = g.cell_of(q);
            if !w.is_land(c) || w.is_lake(c) {
                continue;
            }
            a_land += 1.0;
            if w.within(p, c, Rich::Coal, NEAR_M as f32) > 0 {
                a_coal += 1.0;
            }
            if w.within(p, c, Rich::Iron, NEAR_M as f32) > 0 {
                a_iron += 1.0;
            }
        }
    }
    let isl = islands(w);
    let kb = p.climate.land_groups();
    let ka = w.climate.land_groups();
    let sed_share = 100.0 * (0..Rock::COUNT).filter(|&k| matches!(Rock::ALL[k].class(), isostate_globe::rock::Class::Sedimentary)).map(|k| rocks[k]).sum::<f64>() / 100.0;
    say(&mut out, format!("faults of the water: {}", if faults.is_empty() { "none".to_string() } else { faults.join("; ") }));
    say(&mut out, format!(
        "land mean height {:.0} m before, {:.0} m after; median {:.0} -> {:.0}; p90 {:.0} -> {:.0}; highest {:.0} -> {:.0}; local relief in 2 km cells {:.0} m; land {:.0} km2 before, {:.0} after",
        sb / ab, sa / aa, pct(&mut hb.clone(), 0.5), pct(&mut ha.clone(), 0.5), pct(&mut hb.clone(), 0.9), pct(&mut ha.clone(), 0.9), pct(&mut hb, 1.0), pct(&mut ha, 1.0), rel_mean, ab, aa
    ));
    say(&mut out, format!("rock worn away: mean {:.0} m, median {:.0}, p90 {:.0}, most {:.0}", worn_mean, pct(&mut worn_s.clone(), 0.5), pct(&mut worn_s.clone(), 0.9), pct(&mut worn_s, 1.0)));
    say(&mut out, format!(
        "land draining to closed basins {:.1}%; lakes {:.2}% of the land ({} lakes, {} of 10 km2 or more, {} salt, {} playas; salt lakes {:.2}% of the land)",
        100.0 * closed / aa, 100.0 * lake_a / aa, nlakes, big_lakes, salts, playas, 100.0 * salt_a / aa
    ));
    for b in bs.iter().take(6) {
        let (lat, lon) = g.lat_lon(b.mouth);
        say(&mut out, format!(
            "  basin {:>7.0} km2, longest river {:>4.0} km (Hack's law for that area {:>4.0} km), {:>6.1} m3/s at its end, {} at {:.0},{:.0}",
            b.area_km2, b.length_km, 1.27 * m::powf(b.area_km2, 0.6), b.q, if b.closed { "closed" } else { "to the sea" }, lat.to_degrees(), lon.to_degrees()
        ));
    }
    let longest = bs.iter().map(|b| b.length_km).fold(0.0, f64::max);
    let named: Vec<String> = (0..Rock::COUNT).filter(|&k| rocks[k] >= 0.5).map(|k| format!("{} {:.1}", Rock::ALL[k].name(), rocks[k])).collect();
    say(&mut out, format!("rock at the surface, % of dry land: sedimentary {:.1}; {}", sed_share, named.join(", ")));
    say(&mut out, format!("land within 300 m of coal {:.1}%, iron {:.1}%, copper {:.1}%, salt {:.1}%", riches[0], riches[1], riches[2], riches[3]));
    let area_ok = a_coal > 0.0 && a_iron > 0.0;
    if let Some(ar) = &found {
        say(&mut out, format!(
            "played area at {:.0},{:.0}: its land within 300 m of coal {:.1}%, iron {:.1}% ({})",
            ar.lat.to_degrees(), ar.lon.to_degrees(), 100.0 * a_coal / a_land.max(1.0), 100.0 * a_iron / a_land.max(1.0), if area_ok { "both" } else { "not both" }
        ));
    } else {
        say(&mut out, "no played area".to_string());
    }
    say(&mut out, format!(
        "Koppen groups A B C D E, % of land: before {:.0} {:.0} {:.0} {:.0} {:.0}; after {:.0} {:.0} {:.0} {:.0} {:.0}; ice {:.1} -> {:.1}",
        100.0 * kb[0], 100.0 * kb[1], 100.0 * kb[2], 100.0 * kb[3], 100.0 * kb[4], 100.0 * ka[0], 100.0 * ka[1], 100.0 * ka[2], 100.0 * ka[3], 100.0 * ka[4], 100.0 * p.climate.ice_share(), 100.0 * w.climate.ice_share()
    ));
    say(&mut out, format!(
        "islands of 50 to 5,000 km2: {}; their highest point, mean {:.0} m before and {:.0} after; their land within 100 m of its island's top {:.1}% before, {:.1}% after; above 1,500 m {:.1}% before, {:.1}% after",
        isl.0, isl.1, isl.2, isl.3, isl.4, isl.5, isl.6
    ));
    let line = format!(
        "faults {} | mean {:.0}->{:.0} m | relief {:.0} | worn {:.0} | closed {:.1}% | lakes {:.2}% ({} salt) | longest {:.0} km | sed {:.0}% | coal {:.1} iron {:.1} copper {:.1} salt {:.1} | area coal {:.1} iron {:.1} | A-E {:.0} {:.0} {:.0} {:.0} {:.0} -> {:.0} {:.0} {:.0} {:.0} {:.0}",
        faults.len(), sb / ab, sa / aa, rel_mean, worn_mean, 100.0 * closed / aa, 100.0 * lake_a / aa, salts, longest, sed_share, riches[0], riches[1], riches[2], riches[3],
        100.0 * a_coal / a_land.max(1.0), 100.0 * a_iron / a_land.max(1.0), 100.0 * kb[0], 100.0 * kb[1], 100.0 * kb[2], 100.0 * kb[3], 100.0 * kb[4], 100.0 * ka[0], 100.0 * ka[1], 100.0 * ka[2], 100.0 * ka[3], 100.0 * ka[4]
    );
    Numbers { line: if quiet { line } else { out }, area_coal_iron: area_ok }
}

/// The coast's length, km, traced along the sides of the cells of the worn
/// grid (500 m), and along those of the plates' grid (2 km) with each cell
/// land or sea as the worn grid has it at its middle.
fn coast_km(w: &Worn, pg: &isostate_globe::Grid) -> (f64, f64) {
    let g = &w.grid;
    let count = |grid: &isostate_globe::Grid, land: &(dyn Fn(usize) -> bool + Sync)| -> f64 {
        let n = grid.cells();
        let edges: usize = (0..n).into_par_iter().map(|c| if land(c) { grid.neighbours(c).sides().iter().filter(|&&d| !land(d as usize)).count() } else { 0 }).sum();
        edges as f64 * grid.cell_km()
    };
    let fine = count(g, &|c| w.is_land(c));
    let coarse_land: Vec<bool> = (0..pg.cells()).into_par_iter().map(|k| w.is_land(g.cell_of(pg.centre(k)))).collect();
    let coarse = count(pg, &|c| coarse_land[c]);
    (fine, coarse)
}

/// Groups of cells, joined by their sides, that `keep` marks: each group's cells.
fn groups(g: &isostate_globe::Grid, keep: &[bool]) -> Vec<Vec<usize>> {
    let mut seen = vec![false; keep.len()];
    let mut out = Vec::new();
    for s in 0..keep.len() {
        if !keep[s] || seen[s] {
            continue;
        }
        seen[s] = true;
        let mut part = vec![s];
        let mut k = 0;
        while k < part.len() {
            let c = part[k];
            for &d in g.neighbours(c).sides() {
                let du = d as usize;
                if keep[du] && !seen[du] {
                    seen[du] = true;
                    part.push(du);
                }
            }
            k += 1;
        }
        out.push(part);
    }
    out
}

/// Fjords: sea today where the ice carved more than 10 m (it carved there
/// when it was land under the ice), in groups of three cells or more.
fn fjords(w: &Worn) -> Vec<Vec<usize>> {
    if w.carved_m.is_empty() {
        return Vec::new();
    }
    let keep: Vec<bool> = (0..w.grid.cells()).map(|c| !w.is_land(c) && w.carved_m[c] > 10.0).collect();
    groups(&w.grid, &keep).into_iter().filter(|g| g.len() >= 3).collect()
}

/// Each fjord's width, km, and its area, km²: twice its area over its shore
/// against the land (traced along the cells' sides, and taken by π/4 for the
/// tracing's steps), as a channel's width is its area over half its banks.
fn fjord_widths(w: &Worn) -> Vec<(f64, f64)> {
    let g = &w.grid;
    fjords(w)
        .iter()
        .map(|f| {
            let a: f64 = f.iter().map(|&c| g.area_km2(c)).sum();
            let sides: usize = f.iter().map(|&c| g.neighbours(c).sides().iter().filter(|&&d| w.is_land(d as usize)).count()).sum();
            let shore = sides as f64 * g.cell_km() * std::f64::consts::FRAC_PI_4;
            (if shore > 0.0 { 2.0 * a / shore } else { f64::NAN }, a)
        })
        .collect()
}

/// The fjords' widths, km: the median of the fjords, the median by area (half
/// the fjords' water lies in fjords narrower), and the tenth and ninetieth
/// percentiles of the fjords.
fn fjord_width_line(w: &Worn) -> String {
    let mut v: Vec<(f64, f64)> = fjord_widths(w).into_iter().filter(|x| x.0.is_finite()).collect();
    if v.is_empty() {
        return "no fjords".into();
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize].0;
    let total: f64 = v.iter().map(|x| x.1).sum();
    let mut acc = 0.0;
    let mut by_area = v[v.len() - 1].0;
    for x in &v {
        acc += x.1;
        if acc >= 0.5 * total {
            by_area = x.0;
            break;
        }
    }
    let g = &w.grid;
    let (mut shallow, mut all) = (0.0, 0.0);
    for f in fjords(w) {
        for c in f {
            all += g.area_km2(c);
            if w.height_m[c] > -40.0 {
                shallow += g.area_km2(c);
            }
        }
    }
    format!(
        "fjords' width: median {:.1} km, by area {:.1}, p10 {:.1}, p90 {:.1} ({} fjords); {:.0}% of their water shallower than 40 m",
        at(0.5),
        by_area,
        at(0.1),
        at(0.9),
        v.len(),
        100.0 * shallow / all.max(1e-9)
    )
}

/// The share of the rivers' length whose course runs at exactly 0, 45 or 90
/// degrees on the cube's grid: for each river cell, the step from it to the
/// cell eight ways down its water's path (within one face), in the face's
/// rows and columns; on the grid where the rows or the columns do not change,
/// or change alike. The share, and the cells counted.
fn on_grid(w: &Worn) -> (f64, usize) {
    let g = &w.grid;
    let (on, all) = (0..g.cells())
        .into_par_iter()
        .filter(|&c| w.is_river(c))
        .map(|c| {
            let (f, i, j) = g.fij(c);
            let mut d = c;
            for _ in 0..8 {
                let r = w.water.rcv[d];
                if r == NONE || !w.is_land(r as usize) || w.is_lake(r as usize) {
                    return (0usize, 0usize);
                }
                d = r as usize;
            }
            let (f2, i2, j2) = g.fij(d);
            if f2 != f {
                return (0, 0);
            }
            let (di, dj) = (i2 as i64 - i as i64, j2 as i64 - j as i64);
            ((di == 0 || dj == 0 || di.abs() == dj.abs()) as usize, 1)
        })
        .reduce(|| (0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    (on as f64 / all.max(1) as f64, all)
}

/// Drowned valleys: sea today that was land on the planet worn with no ice
/// (`before`) and that no ice ever covered, in groups of three cells or more.
fn drowned(w: &Worn, before: &Worn) -> Vec<Vec<usize>> {
    let keep: Vec<bool> = (0..w.grid.cells()).map(|c| !w.is_land(c) && before.is_land(c) && !w.ever_ice.get(c).copied().unwrap_or(false)).collect();
    groups(&w.grid, &keep).into_iter().filter(|g| g.len() >= 3).collect()
}

/// Stage 4b's numbers: the ice today and at the glacial maximum, what it
/// carved, its lakes, fjords, drowned valleys, what it left, and the coast.
fn ice_numbers(p: &Planet, w: &Worn, before: Option<&Worn>) -> String {
    let g = &w.grid;
    let n = g.cells();
    let mut out = String::new();
    let land_km2 = |w: &Worn| (0..n).filter(|&c| w.is_land(c)).map(|c| g.area_km2(c)).sum::<f64>();
    let la = land_km2(w);
    let (cf, cc) = coast_km(w, &p.grid);
    if w.ice_m.is_empty() {
        out += &format!("ice: off; coast {:.0} km traced at 500 m, {:.0} at 2 km, ratio {:.3}\n", cf, cc, cf / cc);
        return out;
    }
    let share = |f: &dyn Fn(usize) -> bool| -> f64 { 100.0 * (0..n).filter(|&c| w.is_land(c) && f(c)).map(|c| g.area_km2(c)).sum::<f64>() / la };
    let ice_today = share(&|c| w.is_ice(c));
    let gland: f64 = (0..n).filter(|&c| !w.glacial_sea[c]).map(|c| g.area_km2(c)).sum();
    let gice: f64 = (0..n).filter(|&c| !w.glacial_sea[c] && w.glacial_ice_m[c] > 0.0).map(|c| g.area_km2(c)).sum();
    let ever = share(&|c| w.ever_ice[c]);
    let mut carved: Vec<f64> = (0..n).filter(|&c| w.carved_m[c] > 1.0).map(|c| w.carved_m[c] as f64).collect();
    carved.sort_by(f64::total_cmp);
    let cq = |q: f64| if carved.is_empty() { 0.0 } else { carved[((carved.len() - 1) as f64 * q) as usize] };
    // lakes, and those in hollows the ice scoured
    let nl = w.water.lakes.len();
    let (mut cells, mut scoured) = (vec![0usize; nl], vec![0usize; nl]);
    let (mut lake_a, mut scour_a, mut on_ice) = (0.0, 0.0, 0);
    for c in 0..n {
        let l = w.water.lake[c];
        if l == NONE {
            continue;
        }
        cells[l as usize] += 1;
        lake_a += g.area_km2(c);
        if w.carved_m[c] > 5.0 {
            scoured[l as usize] += 1;
            scour_a += g.area_km2(c);
        }
        if w.is_ice(c) {
            on_ice += 1;
        }
    }
    let scoured_lakes = (0..nl).filter(|&l| cells[l] > 0 && 2 * scoured[l] >= cells[l]).count();
    let fj = fjords(w);
    let fj_km2: f64 = fj.iter().flatten().map(|&c| g.area_km2(c)).sum();
    let cover = |r: Rock| share(&|c| !w.is_lake(c) && w.rock[c] == r as u8);
    out += &format!("{}
", fjord_width_line(w));
    out += &format!(
        "ice: today {:.1}% of the land (mean {:.0} m thick where it lies), at the last glacial maximum {:.1}% of that phase's land ({} glacial phases, reached the sea: {}); ever under ice {:.1}%; carved where over 1 m: median {:.0} m, p90 {:.0}, most {:.0}\n",
        ice_today,
        (0..n).filter(|&c| w.is_ice(c)).map(|c| w.ice_m[c] as f64).sum::<f64>() / (0..n).filter(|&c| w.is_ice(c)).count().max(1) as f64,
        100.0 * gice / gland.max(1.0),
        w.glacial_phases,
        w.ice_reached_sea,
        ever,
        cq(0.5),
        cq(0.9),
        cq(1.0)
    );
    out += &format!(
        "lakes {:.2}% of the land, {:.2}% in hollows the ice scoured ({} lakes mostly there); lake cells on today's ice {}; fjords {} ({:.0} km2)\n",
        100.0 * lake_a / la,
        100.0 * scour_a / la,
        scoured_lakes,
        on_ice,
        fj.len(),
        fj_km2
    );
    out += &format!(
        "what the ice left at the surface, % of dry land: till {:.2}, moraine {:.2}, outwash {:.2}, loess {:.2}\n",
        cover(Rock::Till),
        cover(Rock::Moraine),
        cover(Rock::Outwash),
        cover(Rock::Loess)
    );
    if let Some(b) = before {
        let (bf, bc) = coast_km(b, &p.grid);
        let lb = land_km2(b);
        let dr = drowned(w, b);
        let dr_km2: f64 = dr.iter().flatten().map(|&c| g.area_km2(c)).sum();
        let blake: f64 = (0..n).filter(|&c| b.is_lake(c)).map(|c| g.area_km2(c)).sum();
        out += &format!(
            "against the wear with no ice: land {:.0} km2 -> {:.0}; lakes {:.2}% -> {:.2}%; drowned valleys {} ({:.0} km2); coast traced at 500 m {:.0} -> {:.0} km, at 2 km {:.0} -> {:.0}, ratio {:.3} -> {:.3}\n",
            lb,
            la,
            100.0 * blake / lb,
            100.0 * lake_a / la,
            dr.len(),
            dr_km2,
            bf,
            cf,
            bc,
            cc,
            bf / bc,
            cf / cc
        );
    } else {
        out += &format!("coast traced at 500 m {:.0} km, at 2 km {:.0}, ratio {:.3}\n", cf, cc, cf / cc);
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |name: &str| a.iter().position(|x| x == name).and_then(|i| a.get(i + 1)).cloned();
    let has = |name: &str| a.iter().any(|x| x == name);
    let out = opt("--out").map(PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).unwrap();
    }
    let seeds = parse_seeds(&opt("--seeds").unwrap_or_else(|| "1".into()));
    let mut s = Settings::default();
    if let Some(n) = opt("--n") {
        s.n = n.parse().unwrap();
    }
    if let Some(n) = opt("--fine") {
        s.wear.n_fine = n.parse().unwrap();
    }
    if let Some(list) = opt("--knob") {
        for kv in list.split(',') {
            let (k, v) = kv.split_once('=').expect("--knob key=value,...");
            isostate_globe::knobs::knob(k).unwrap_or_else(|| panic!("no knob {k}")).set(&mut s, v.parse().unwrap());
        }
    }
    if let Some(list) = opt("--set") {
        for kv in list.split(',') {
            let (k, v) = kv.split_once('=').expect("--set name=value,...");
            s.set(k, v).unwrap();
        }
    }
    let quiet = has("--quiet");
    if has("--knob-ends") {
        knob_ends(&s, &seeds, opt("--only"));
        return;
    }
    if has("--knob-sheet") {
        knob_sheet(&s, seeds[0], out.as_ref().expect("--out"), opt("--only"));
        return;
    }
    if has("--knob-sheet-wander") {
        knob_sheet_wander(&s, seeds[0], out.as_ref().expect("--out"));
        return;
    }
    if has("--knob-sheet-ice") {
        knob_sheet_ice(&s, seeds[0], out.as_ref().expect("--out"));
        return;
    }
    let pictures: Option<String> = opt("--pictures");
    let want = |name: &str| out.is_some() && pictures.as_deref().is_none_or(|p| p.split(',').any(|x| x == name));
    let mut sheet: Vec<(u64, Image)> = Vec::new();
    let mut both = 0;
    for &seed in &seeds {
        let t = Instant::now();
        let (c0, m0) = (sys::cpu_s(), sys::peak_mb());
        let p = make(seed, &s);
        let tm = t.elapsed().as_secs_f64();
        let m_plates = sys::peak_mb();
        let tw = Instant::now();
        let c1 = sys::cpu_s();
        let w = wear(&p);
        let twear = tw.elapsed().as_secs_f64();
        let cwear = sys::cpu_s() - c1;
        let times: Vec<String> = w.times.iter().map(|(k, v)| format!("{k} {v:.1}")).collect();
        println!(
            "seed {seed} n {} levels {:?}: plates {tm:.1} s, wear {twear:.1} s ({}); processor {:.0} s for the wear, {:.0} s for both; peak memory {:.0} MB (after the plates {:.0}, before this seed {:.0})",
            s.n,
            w.levels,
            times.join(", "),
            cwear,
            sys::cpu_s() - c0,
            sys::peak_mb(),
            m_plates,
            m0
        );
        // the books of the wear (`Worn::books`), km³
        for b in &w.books {
            println!(
                "  books, {}: worn {:.1} km³, kept on land {:.1}, brought to the sea {:.1}, on the front {:.1}, to the deep {:.1}, dust {:.1}",
                b.what, b.worn_km3, b.land_km3, b.to_sea_km3, b.front_km3, b.deep_km3, b.dust_km3
            );
        }
        let nums = numbers(&p, &w, quiet);
        if nums.area_coal_iron {
            both += 1;
        }
        print!("{}", nums.line);
        if quiet {
            println!();
        }
        // stage 4b: the same planet worn with no ice, to set beside it; or
        // (stage 4c) worn with other settings, `--before-set`
        let before = if let Some(list) = opt("--before-set") {
            let mut p0 = p.clone();
            for kv in list.split(',') {
                let (k, v) = kv.split_once('=').expect("--before-set name=value,...");
                p0.settings.set(k, v).unwrap();
            }
            let (t0, c0) = (Instant::now(), sys::cpu_s());
            let b = wear(&p0);
            println!("  (worn again with {list} in {:.1} s, {:.0} s processor)", t0.elapsed().as_secs_f64(), sys::cpu_s() - c0);
            print!("  before: {}", numbers(&p0, &b, true).line);
            println!();
            Some(b)
        } else if has("--before") && s.ice.on {
            let mut p0 = p.clone();
            p0.settings.ice.on = false;
            let t0 = Instant::now();
            let b = wear(&p0);
            println!("  (worn again with no ice in {:.1} s)", t0.elapsed().as_secs_f64());
            Some(b)
        } else {
            None
        };
        let (og, ogn) = on_grid(&w);
        match &before {
            Some(b) => {
                let (bg, bgn) = on_grid(b);
                println!("rivers' course on the grid (0, 45 or 90 degrees over 8 cells): {:.1}% of {} cells, before {:.1}% of {}", 100.0 * og, ogn, 100.0 * bg, bgn);
            }
            None => println!("rivers' course on the grid (0, 45 or 90 degrees over 8 cells): {:.1}% of {} cells", 100.0 * og, ogn),
        }
        if let Some(b) = &before {
            if !b.ice_m.is_empty() {
                println!("  before: {}", fjord_width_line(b));
            }
        }
        print!("{}", ice_numbers(&p, &w, before.as_ref()));
        if let Some(o) = &out {
            let tag = format!("{seed:02}");
            let rk = w.grid.radius_km;
            if want("planet") || want("sheet") {
                let img = planet_map(&p, &w, 2200, 1100, Show::Worn);
                if want("planet") {
                    img.save(&o.join(format!("planet-{tag}.png"))).unwrap();
                }
                sheet.push((seed, img.shrink(2)));
            }
            if want("glacial") && !w.glacial_sea.is_empty() {
                planet_map(&p, &w, 2200, 1100, Show::Glacial).save(&o.join(format!("glacial-{tag}.png"))).unwrap();
            }
            if want("geology") {
                planet_map(&p, &w, 2200, 1100, Show::Geology).save(&o.join(format!("geology-worn-{tag}.png"))).unwrap();
            }
            if want("continent") {
                let (mid, reach) = largest_continent(&p);
                let span = (2.0 * reach).clamp(100.0, 900.0);
                let a = area_about(mid, span, span, rk);
                let km = span / 1000.0;
                let before = area_map(&p, &w, &a, km, Show::Before, 2.0);
                let after = area_map(&p, &w, &a, km, Show::Worn, 2.0);
                side_by_side(&before, &format!("seed {seed}: the largest continent, before the wear ({span:.0} km across)"), &after, "after, with its rivers and lakes").save(&o.join(format!("continent-{tag}.png"))).unwrap();
            }
            if want("area") {
                let lapse = p.settings.climate.lapse_c_km;
                let hf = |q: V3| p.height_at(q);
                if let Some((a, _)) = area::best(&p.climate, &hf, lapse, 240.0, 168.0) {
                    let relief = area_map(&p, &w, &a, 0.25, Show::Worn, 1.0);
                    let geo = area_map(&p, &w, &a, 0.25, Show::Geology, 1.0);
                    side_by_side(&relief, &format!("seed {seed}: the played area, 240 by 168 km at {:.0},{:.0}", a.lat.to_degrees(), a.lon.to_degrees()), &geo, "its rock after the wear").save(&o.join(format!("area-{tag}.png"))).unwrap();
                }
            }
            if want("profile") {
                let up = upstream_km(&w);
                let path = longest_river(&w, &up);
                profile(&p, &w, &path).save(&o.join(format!("profile-{tag}.png"))).unwrap();
            }
            if want("ranges") {
                if let Some((mid, span, ago)) = young_beside_old(&p) {
                    let a = area_about(mid, span, span, rk);
                    let km = span / 700.0;
                    let relief = area_map(&p, &w, &a, km, Show::Worn, 1.0);
                    let geo = area_map(&p, &w, &a, km, Show::Geology, 1.0);
                    side_by_side(&relief, &format!("seed {seed}: the last era's range beside one {ago} eras older, {span:.0} km across"), &geo, "its rock").save(&o.join(format!("ranges-{tag}.png"))).unwrap();
                }
            }
            if want("basin") {
                if let Some((mid, reach, a_km2)) = closed_basin(&w) {
                    let span = (2.4 * reach).clamp(30.0, 500.0);
                    let a = area_about(mid, span, span, rk);
                    let km = span / 800.0;
                    let mut relief = area_map(&p, &w, &a, km, Show::Worn, 0.5);
                    let mut geo = area_map(&p, &w, &a, km, Show::Geology, 0.5);
                    outline(&w, &a, km, &mut relief, mid);
                    outline(&w, &a, km, &mut geo, mid);
                    side_by_side(&relief, &format!("seed {seed}: the largest closed basin, {a_km2:.0} km2 ({span:.0} km across)"), &geo, "its rock").save(&o.join(format!("basin-{tag}.png"))).unwrap();
                }
            }
            // stage 4b: before (worn with no ice) and after, where the ice and the sea worked most
            if let Some(b) = &before {
                let g = &w.grid;
                let mid_of = |cells: &[usize]| -> V3 {
                    let mut m = [0.0; 3];
                    for &c in cells {
                        let q = g.centre(c);
                        m = [m[0] + q[0], m[1] + q[1], m[2] + q[2]];
                    }
                    unit(m)
                };
                let (lname, rname) = match opt("--before-label") {
                    Some(l) => (l, opt("--after-label").unwrap_or_else(|| "after".into())),
                    None => ("worn with no ice".to_string(), "with the ice ages and the sea's fall".to_string()),
                };
                let pair = |name: &str, mid: V3, span: f64, title: &str, geo: bool| {
                    let a = area_about(mid, span, span, rk);
                    let km = span / 700.0;
                    let show = if geo { Show::Geology } else { Show::Worn };
                    let left = area_map(&p, b, &a, km, show, 1.0);
                    let right = area_map(&p, &w, &a, km, show, 1.0);
                    let (lat, lon) = (a.lat.to_degrees(), a.lon.to_degrees());
                    side_by_side(&left, &format!("seed {seed}, {title}, {span:.0} km at {lat:.0},{lon:.0}: {lname}"), &right, &rname).save(&o.join(format!("{name}-{tag}.png"))).unwrap();
                };
                // stage 4c: a range's flank in the played area (its highest
                // ground free of today's ice), a long river over a plain (two
                // thirds of the way down the longest river's main stem), and
                // the edge of today's largest ice cap nearest its middle
                if want("flank") {
                    let lapse = p.settings.climate.lapse_c_km;
                    let hf = |q: V3| p.height_at(q);
                    if let Some((a, _)) = area::best(&p.climate, &hf, lapse, 240.0, 168.0) {
                        let top = a.lattice(1.0).into_iter().map(|(_, _, q)| g.cell_of(q)).filter(|&c| w.is_land(c) && !w.is_ice(c)).max_by(|&x, &y| w.height_m[x].total_cmp(&w.height_m[y]).then(x.cmp(&y)));
                        if let Some(c) = top {
                            pair("flank", g.centre(c), 80.0, "the area's highest range", false);
                        }
                    }
                }
                if want("river") {
                    let path = biggest_river(&w);
                    if path.len() > 3 {
                        let mut along = vec![0.0f64];
                        for k in 1..path.len() {
                            along.push(along[k - 1] + g.distance_km(path[k - 1], path[k]));
                        }
                        let total = *along.last().unwrap();
                        let k = along.iter().position(|&d| d >= 0.67 * total).unwrap_or(path.len() / 2);
                        pair("river", g.centre(path[k]), 100.0, &format!("the largest river, {total:.0} km"), false);
                    }
                }
                if want("icecap") && !w.ice_m.is_empty() {
                    let keep: Vec<bool> = (0..g.cells()).map(|c| w.is_ice(c)).collect();
                    if let Some(cap) = groups(g, &keep).into_iter().max_by_key(|v| v.len()) {
                        let mid = mid_of(&cap);
                        let edge = cap.iter().copied().filter(|&c| g.neighbours(c).all().iter().any(|&d| w.is_land(d as usize) && !w.is_ice(d as usize))).min_by(|&x, &y| angle(mid, g.centre(x)).total_cmp(&angle(mid, g.centre(y))).then(x.cmp(&y)));
                        if let Some(c) = edge {
                            pair("icecap", g.centre(c), 60.0, "today's ice cap's edge", false);
                        }
                    }
                }
                // the glaciated range: round the land the ice carved most, with
                // no ice of today within 20 km (where today's caps hide it)
                if want("range") && !w.carved_m.is_empty() {
                    let bare = |c: usize| {
                        let p = g.centre(c);
                        let (e, n) = (unit(cross([0.0, 0.0, 1.0], p)), cross(p, unit(cross([0.0, 0.0, 1.0], p))));
                        (0..16).all(|k| {
                            let a = k as f64 * std::f64::consts::PI / 8.0;
                            let r = if k % 2 == 0 { 20.0 } else { 10.0 } / rk;
                            let q = unit([p[0] + r * (m::cos(a) * e[0] + m::sin(a) * n[0]), p[1] + r * (m::cos(a) * e[1] + m::sin(a) * n[1]), p[2] + r * (m::cos(a) * e[2] + m::sin(a) * n[2])]);
                            !w.is_ice(g.cell_of(q))
                        })
                    };
                    let mut cand: Vec<usize> = (0..g.cells()).filter(|&c| w.is_land(c) && !w.is_ice(c) && w.carved_m[c] > 100.0).collect();
                    cand.sort_by(|&x, &y| w.carved_m[y].total_cmp(&w.carved_m[x]).then(x.cmp(&y)));
                    if let Some(&c) = cand.iter().take(5000).find(|&&c| bare(c)).or(cand.first()) {
                        pair("range", g.centre(c), 90.0, "the range the ice carved most", false);
                        pair("range-rock", g.centre(c), 90.0, "its rock", true);
                    }
                }
                if want("fjord") {
                    let fj = fjords(&w);
                    if let Some(big) = fj.iter().max_by_key(|v| v.len()) {
                        pair("fjord", mid_of(big), 70.0, "the largest fjord", false);
                    }
                }
                if want("ria") {
                    let dr = drowned(&w, b);
                    if let Some(big) = dr.iter().max_by_key(|v| v.len()) {
                        pair("ria", mid_of(big), 60.0, "the largest drowned valley", false);
                    }
                }
            }
        }
    }
    println!("played areas holding coal and iron within 300 m: {both} of {}", seeds.len());
    if let Some(o) = &out {
        if sheet.len() > 1 {
            let (w0, h0) = (sheet[0].1.w, sheet[0].1.h);
            let cols = 2;
            let rows = sheet.len().div_ceil(cols);
            let mut img = Image::new(w0 * cols, (h0 + 24) * rows, [255, 255, 255]);
            for (k, (seed, im)) in sheet.iter().enumerate() {
                let (x, y) = ((k % cols) * w0, (k / cols) * (h0 + 24));
                img.text(x + 6, y + 4, &format!("seed {seed}"), 2, [0, 0, 0]);
                img.blit(im, x, y + 24);
            }
            img.save(&o.join("planets.png")).unwrap();
        }
    }
}

/// The light on a slope from the north-west, about 1 on the flat.
fn light(dzdx: f64, dzdy: f64) -> f64 {
    let n = unit([-dzdx, -dzdy, 1.0]);
    let l = unit([-1.0, 1.0, 1.4]);
    (0.35 + 0.9 * dot(n, l) / dot([0.0, 0.0, 1.0], l)).clamp(0.25, 1.6)
}

const LAKE: [u8; 3] = [70, 120, 190];
const SALT: [u8; 3] = [238, 238, 226];

/// A river's colour: deeper blue as it grows.
fn river_colour(q: f64) -> [u8; 3] {
    let t = ((m::log10(q) - 0.3) / 2.7).clamp(0.0, 1.0);
    [(90.0 - 60.0 * t) as u8, (150.0 - 70.0 * t) as u8, (230.0 - 30.0 * t) as u8]
}

/// A view of the worn planet: what each pixel shows.
#[derive(Clone, Copy, PartialEq)]
enum Show {
    /// The plates' heights sampled up, before the wear.
    Before,
    /// The worn land, its lakes and rivers.
    Worn,
    /// The rock at the worn surface, lightly shaded, with lakes and rivers.
    Geology,
    /// The last glacial maximum: its ice and its land at the lower sea, with
    /// today's coast drawn over it.
    Glacial,
}

const ICE: [f64; 3] = [236.0, 242.0, 250.0];

/// The colour of the rock at a cell's worn surface.
fn rock_colour(p: &Planet, w: &Worn, c: usize) -> [u8; 3] {
    let e = p.eras();
    if w.laid_m[c] > 1.0 {
        let l = isostate_globe::Layer { thick_m: 1, rock: Rock::Alluvium, era: e as u8, fold: isostate_globe::Fold::Flat, marks: 0, rich: [Rich::None; 2], amount: [0; 2] };
        return geology_colour(&l, e, p.settings.era_myr);
    }
    w.bedrock(p, c).map_or([0, 0, 0], |l| geology_colour(&l, e, p.settings.era_myr))
}

/// Draws a map whose pixel (x, y) shows the point `at(x, y)`, `km_px` km a
/// pixel across (for the shading), with rivers of at least `river_q` m³/s
/// drawn from each cell to the next at `stretch` times their width, through
/// `to_px` (None off the map).
#[allow(clippy::too_many_arguments)]
fn draw(p: &Planet, w: &Worn, wpx: usize, hpx: usize, km_px: &(dyn Fn(usize) -> f64 + Sync), at: &(dyn Fn(usize, usize) -> V3 + Sync), to_px: &(dyn Fn(V3) -> Option<(f64, f64)> + Sync), show: Show, river_q: f32, stretch: f64) -> Image {
    let g = &w.grid;
    let cells: Vec<usize> = (0..wpx * hpx).into_par_iter().map(|k| g.cell_of(at(k % wpx, k / wpx))).collect();
    let height = |c: usize| -> f64 {
        if show == Show::Before {
            w.before_m[c] as f64
        } else if show == Show::Glacial {
            w.height_m[c] as f64 + p.settings.climate.glacial_sea_m + w.glacial_ice_m.get(c).copied().unwrap_or(0.0) as f64
        } else if w.is_ice(c) {
            w.height_m[c] as f64 + w.ice(c) as f64
        } else if w.is_lake(c) {
            w.water.surface[c]
        } else {
            w.height_m[c] as f64
        }
    };
    // the shading reads the heights smoothly between cells' middles, so that a
    // map finer than the cells shows slopes, not steps
    let field: Vec<f32> = (0..g.cells()).into_par_iter().map(|c| height(c).max(0.0) as f32).collect();
    let smooth: Vec<f64> = (0..wpx * hpx).into_par_iter().map(|k| g.sample(&field, at(k % wpx, k / wpx)) as f64).collect();
    let rgb: Vec<[u8; 3]> = (0..wpx * hpx)
        .into_par_iter()
        .map(|k| {
            let (x, y) = (k % wpx, k / wpx);
            let c = cells[k];
            let h = height(c);
            let land = match show {
                Show::Before => w.before_m[c] > 0.0,
                Show::Glacial => !w.glacial_sea.get(c).copied().unwrap_or(!w.is_land(c)),
                _ => w.is_land(c),
            };
            if !land {
                let hs = if show == Show::Before { h } else { (w.before_m[c] as f64).min(h) };
                return height_colour(hs.min(-1.0)).map(|v| v.clamp(0.0, 255.0) as u8);
            }
            if show != Show::Before && show != Show::Glacial && w.is_lake(c) {
                return if w.water.lakes[w.water.lake[c] as usize].salt { SALT } else { LAKE };
            }
            let iced = if show == Show::Glacial { w.glacial_ice_m.get(c).is_some_and(|&v| v > 0.0) } else { show != Show::Before && w.is_ice(c) };
            let xe = (x + 1).min(wpx - 1);
            let yn = y.saturating_sub(1);
            let he = smooth[y * wpx + xe];
            let hn = smooth[yn * wpx + x];
            let m = km_px(y) * 1000.0;
            let s = light((he - smooth[k]) / m * 3.0, (hn - smooth[k]) / m * 3.0);
            let col: [f64; 3] = if iced {
                ICE.map(|v| v * (0.55 + 0.45 * s).min(1.05))
            } else if show == Show::Geology {
                rock_colour(p, w, c).map(|v| v as f64 * (0.7 + 0.3 * s))
            } else {
                height_colour(h.max(1.0)).map(|v| v * s)
            };
            col.map(|v| v.clamp(0.0, 255.0) as u8)
        })
        .collect();
    let mut img = Image::new(wpx, hpx, [0, 0, 0]);
    for k in 0..wpx * hpx {
        img.set(k % wpx, k / wpx, rgb[k]);
    }
    if show == Show::Before {
        return img;
    }
    if show == Show::Glacial {
        // today's coast over the glacial maximum's land
        for k in 0..wpx * hpx {
            let (x, y) = (k % wpx, k / wpx);
            let here = w.is_land(cells[k]);
            if (x + 1 < wpx && w.is_land(cells[k + 1]) != here) || (y + 1 < hpx && w.is_land(cells[k + wpx]) != here) {
                img.set(x, y, [150, 20, 20]);
            }
        }
        return img;
    }
    // rivers: a line from each river cell to the next, smallest first
    let mut rivers: Vec<usize> = (0..g.cells()).filter(|&c| w.is_river(c) && w.water.q[c] >= river_q).collect();
    rivers.sort_by(|&a, &b| w.water.q[a].total_cmp(&w.water.q[b]));
    for c in rivers {
        let r = w.water.rcv[c];
        if r == NONE {
            continue;
        }
        let (Some(a), Some(b)) = (to_px(g.centre(c)), to_px(g.centre(r as usize))) else { continue };
        if (a.0 - b.0).abs() > wpx as f64 / 4.0 {
            continue;
        }
        let px = (w.width_m(c) as f64 * stretch / (km_px(a.1.clamp(0.0, hpx as f64 - 1.0) as usize) * 1000.0)).round().clamp(1.0, 7.0) as usize;
        img.line(a.0, a.1, b.0, b.1, px, river_colour(w.water.q[c] as f64));
    }
    img
}

/// The whole planet in an equirectangular map.
fn planet_map(p: &Planet, w: &Worn, wpx: usize, hpx: usize, show: Show) -> Image {
    let rk = w.grid.radius_km;
    let km_y = std::f64::consts::PI * rk / hpx as f64;
    let at = |x: usize, y: usize| map_point(x, y, wpx, hpx);
    let to_px = |q: V3| -> Option<(f64, f64)> {
        let lat = m::asin(q[2].clamp(-1.0, 1.0));
        let lon = m::atan2(q[1], q[0]);
        Some(((lon + std::f64::consts::PI) / std::f64::consts::TAU * wpx as f64 - 0.5, (std::f64::consts::FRAC_PI_2 - lat) / std::f64::consts::PI * hpx as f64 - 0.5))
    };
    let km_px = |_y: usize| km_y;
    draw(p, w, wpx, hpx, &km_px, &at, &to_px, show, 5.0, 50.0)
}

/// An area laid flat about its middle (`Area::point`), `km_px` km a pixel.
fn area_map(p: &Planet, w: &Worn, a: &Area, km_px: f64, show: Show, river_q: f32) -> Image {
    let (wpx, hpx) = ((a.ew_km / km_px).round() as usize, (a.ns_km / km_px).round() as usize);
    let at = |x: usize, y: usize| a.point(-a.ew_km / 2.0 + (x as f64 + 0.5) * km_px, a.ns_km / 2.0 - (y as f64 + 0.5) * km_px);
    let mid = from_lat_lon(a.lat, a.lon);
    let e = unit(cross([0.0, 0.0, 1.0], mid));
    let nv = cross(mid, e);
    let to_px = |q: V3| -> Option<(f64, f64)> {
        let d = angle(mid, q) * a.radius_km;
        let (u, v) = (dot(q, e), dot(q, nv));
        let l = (u * u + v * v).sqrt().max(1e-12);
        let (x, y) = (d * u / l, d * v / l);
        Some(((x + a.ew_km / 2.0) / km_px - 0.5, (a.ns_km / 2.0 - y) / km_px - 0.5))
    };
    let kp = |_y: usize| km_px;
    draw(p, w, wpx, hpx, &kp, &at, &to_px, show, river_q, 20.0)
}

/// A range the last era's collisions raised (3 km of crust added or more)
/// nearest to one raised 3 to 6 eras before and not since, at least 60 km
/// apart: the middle between them, a span that holds both, km, and how many
/// eras older the old one is.
fn young_beside_old(p: &Planet) -> Option<(V3, f64, usize)> {
    let g = &p.grid;
    let e = p.eras();
    let last = |c: usize| (0..e).rev().find(|&k| { let r = p.past_of(c)[k]; r.what == isostate_globe::What::Collision && r.gain_qkm as f64 / 4.0 >= 3.0 });
    let (mut young, mut old) = (Vec::new(), Vec::new());
    for c in 0..g.cells() {
        if !p.is_land(c) {
            continue;
        }
        match last(c) {
            Some(k) if k + 1 == e => young.push(c),
            Some(k) if (3..=6).contains(&(e - 1 - k)) => old.push((c, e - 1 - k)),
            _ => {}
        }
    }
    let sy = (young.len() / 1500).max(1);
    let so = (old.len() / 1500).max(1);
    let mut best: Option<(f64, usize, usize, usize)> = None;
    for &y in young.iter().step_by(sy) {
        for &(o, ago) in old.iter().step_by(so) {
            let d = angle(g.centre(y), g.centre(o)) * g.radius_km;
            if d >= 60.0 && best.is_none_or(|b| d < b.0) {
                best = Some((d, y, o, ago));
            }
        }
    }
    best.map(|(d, y, o, ago)| {
        let (a, b) = (g.centre(y), g.centre(o));
        (unit([a[0] + b[0], a[1] + b[1], a[2] + b[2]]), (2.4 * d).clamp(160.0, 420.0), ago)
    })
}

/// The largest landmass of the plates' grid: its middle and how far its land reaches from it, km.
fn largest_continent(p: &Planet) -> (V3, f64) {
    let g = &p.grid;
    let n = g.cells();
    let mut seen = vec![false; n];
    let mut best: Vec<usize> = Vec::new();
    for s in 0..n {
        if seen[s] || !p.is_land(s) {
            continue;
        }
        seen[s] = true;
        let mut part = vec![s];
        let mut k = 0;
        while k < part.len() {
            let c = part[k];
            for &d in g.neighbours(c).sides() {
                let du = d as usize;
                if !seen[du] && p.is_land(du) {
                    seen[du] = true;
                    part.push(du);
                }
            }
            k += 1;
        }
        if part.len() > best.len() {
            best = part;
        }
    }
    let mut m = [0.0; 3];
    for &c in &best {
        let q = g.centre(c);
        m = [m[0] + q[0], m[1] + q[1], m[2] + q[2]];
    }
    let mid = unit(m);
    let reach = best.iter().map(|&c| angle(mid, g.centre(c)) * g.radius_km).fold(0.0, f64::max);
    (mid, reach)
}

fn area_about(mid: V3, ns_km: f64, ew_km: f64, rk: f64) -> Area {
    Area { lat: m::asin(mid[2].clamp(-1.0, 1.0)), lon: m::atan2(mid[1], mid[0]), ns_km, ew_km, radius_km: rk }
}

/// Two images side by side with a title over each.
fn side_by_side(a: &Image, ta: &str, b: &Image, tb: &str) -> Image {
    let mut img = Image::new(a.w + b.w + 10, a.h.max(b.h) + 30, [255, 255, 255]);
    img.text(6, 6, ta, 2, [0, 0, 0]);
    img.text(a.w + 16, 6, tb, 2, [0, 0, 0]);
    img.blit(a, 0, 30);
    img.blit(b, a.w + 10, 30);
    img
}

/// The longest river from its source to its end, up its main stem (the donor
/// with the most water at every fork): the cells in order.
fn longest_river(w: &Worn, up: &[f32]) -> Vec<usize> {
    let g = &w.grid;
    let n = g.cells();
    // the end with the longest way up
    let mut end = NONE as usize;
    let mut best = -1.0f32;
    for c in 0..n {
        if !w.is_land(c) || w.is_lake(c) {
            continue;
        }
        let r = w.water.rcv[c];
        if (r == NONE || !w.is_land(r as usize)) && up[c] > best {
            best = up[c];
            end = c;
        }
    }
    if end == NONE as usize {
        return Vec::new();
    }
    // walk up the main stem: always to the donor that brings the most water
    // (the longest way up followed any side stream that reached a little
    // farther, and so left the main river for a trickle)
    let mut path = vec![end];
    let mut c = end;
    loop {
        let mut next = NONE as usize;
        let mut far = -1.0f32;
        for &d in g.neighbours(c).all() {
            let du = d as usize;
            if w.water.rcv[du] == c as u32 && w.is_land(du) {
                let v = w.water.q[du];
                if v > far {
                    far = v;
                    next = du;
                }
            }
        }
        if next == NONE as usize {
            break;
        }
        path.push(next);
        c = next;
    }
    path.reverse();
    path
}

/// The river that brings the most water to the sea, up its main stem (the
/// donor with the most water at every fork): the cells from its source.
fn biggest_river(w: &Worn) -> Vec<usize> {
    let g = &w.grid;
    let end = (0..g.cells()).filter(|&c| w.is_land(c) && !w.is_lake(c) && w.water.rcv[c] != NONE && !w.is_land(w.water.rcv[c] as usize)).max_by(|&x, &y| w.water.q[x].total_cmp(&w.water.q[y]).then(x.cmp(&y)));
    let Some(end) = end else { return Vec::new() };
    let mut path = vec![end];
    let mut c = end;
    loop {
        let next = g.neighbours(c).all().iter().map(|&d| d as usize).filter(|&d| w.water.rcv[d] == c as u32 && w.is_land(d)).max_by(|&x, &y| w.water.q[x].total_cmp(&w.water.q[y]).then(x.cmp(&y)));
        let Some(next) = next else { break };
        path.push(next);
        c = next;
    }
    path.reverse();
    path
}

/// The long profile of a river: its height from source to end, with the rock
/// under it to 600 m down in its colours, and the water's discharge below.
fn profile(p: &Planet, w: &Worn, path: &[usize]) -> Image {
    let g = &w.grid;
    let (wpx, hpx) = (1400usize, 620usize);
    let mut img = Image::new(wpx, hpx, [255, 255, 255]);
    if path.len() < 2 {
        return img;
    }
    let mut along = vec![0.0f64];
    for k in 1..path.len() {
        along.push(along[k - 1] + g.distance_km(path[k - 1], path[k]));
    }
    let total = *along.last().unwrap();
    let top = path.iter().map(|&c| w.water.surface[c]).fold(0.0f64, f64::max).max(100.0);
    let below = 600.0;
    let (x0, y0, pw, ph) = (60.0, 50.0, wpx as f64 - 90.0, 440.0);
    let yof = |h: f64| y0 + (top - h) / (top + below) * ph;
    for (k, &c) in path.iter().enumerate() {
        let x = x0 + along[k] / total * pw;
        let x1 = if k + 1 < path.len() { x0 + along[k + 1] / total * pw } else { x + 1.0 };
        let (st, d) = w.stack(p, c);
        let surf = w.water.surface[c];
        // the rock column under this reach
        let mut yy = yof(surf).round() as isize;
        let bottom = yof(-below).round() as isize;
        while yy < bottom {
            let h = top - (yy as f64 - y0) / ph * (top + below);
            let depth = (surf - h) as f32;
            let col = if depth < w.laid_m[c] {
                rock_colour_layer(p, Rock::Alluvium)
            } else {
                st.at(d + depth - w.laid_m[c]).map_or([200, 200, 200], |k| geology_colour(&st.layer[k], p.eras(), p.settings.era_myr))
            };
            img.rect(x.floor() as isize, yy, (x1.ceil() - x.floor()).max(1.0) as usize, 1, col);
            yy += 1;
        }
        if w.is_lake(c) {
            img.rect(x.floor() as isize, yof(surf).round() as isize - 2, (x1 - x).ceil().max(1.0) as usize, 3, LAKE);
        }
    }
    // the water's surface
    for k in 1..path.len() {
        let (xa, xb) = (x0 + along[k - 1] / total * pw, x0 + along[k] / total * pw);
        img.line(xa, yof(w.water.surface[path[k - 1]]), xb, yof(w.water.surface[path[k]]), 2, [20, 40, 160]);
    }
    // the sea's level and a scale
    img.line(x0, yof(0.0), x0 + pw, yof(0.0), 1, [60, 120, 200]);
    let mut h = 0.0;
    while h <= top {
        img.text(4, yof(h) as usize - 4, &format!("{:.0}", h), 1, [0, 0, 0]);
        img.line(x0 - 6.0, yof(h), x0, yof(h), 1, [0, 0, 0]);
        h += if top > 2500.0 { 1000.0 } else { 500.0 };
    }
    // discharge along it
    let qmax = path.iter().map(|&c| w.water.q[c] as f64).fold(1.0, f64::max);
    let (qy0, qh) = (y0 + ph + 30.0, 80.0);
    for k in 1..path.len() {
        let (xa, xb) = (x0 + along[k - 1] / total * pw, x0 + along[k] / total * pw);
        img.line(xa, qy0 + qh - w.water.q[path[k - 1]] as f64 / qmax * qh, xb, qy0 + qh - w.water.q[path[k]] as f64 / qmax * qh, 1, [20, 40, 160]);
    }
    img.text(x0 as usize, 8, &format!("the longest river: {:.0} km from source to end, {:.0} m3/s at its end (most {:.0}); rock down to {:.0} m below the sea, height stretched {:.0} times", total, w.water.q[*path.last().unwrap()], qmax, below, total * 1000.0 / pw / ((top + below) / ph)), 2, [0, 0, 0]);
    img.text(x0 as usize, (qy0 - 14.0) as usize, "discharge, m3/s", 1, [0, 0, 0]);
    img
}

fn rock_colour_layer(p: &Planet, r: Rock) -> [u8; 3] {
    let l = isostate_globe::Layer { thick_m: 1, rock: r, era: p.eras() as u8, fold: isostate_globe::Fold::Flat, marks: 0, rich: [Rich::None; 2], amount: [0; 2] };
    geology_colour(&l, p.eras(), p.settings.era_myr)
}

/// The largest closed basin (draining to a salt lake or a playa): its middle
/// and how far it reaches, km.
fn closed_basin(w: &Worn) -> Option<(V3, f64, f64)> {
    let g = &w.grid;
    let end = ends(w);
    let mut area: std::collections::BTreeMap<u32, f64> = std::collections::BTreeMap::new();
    for c in 0..g.cells() {
        if w.is_land(c) && end[c] != SEA && end[c] != NONE {
            // a closed lake of many cells is one basin
            let key = if w.water.lake[end[c] as usize] != NONE { u32::MAX - 2 - w.water.lake[end[c] as usize] } else { end[c] };
            *area.entry(key).or_default() += g.area_km2(c);
        }
    }
    let (&key, &a) = area.iter().max_by(|x, y| x.1.total_cmp(y.1))?;
    let inb = |c: usize| {
        let e = end[c];
        if e == SEA || e == NONE {
            return false;
        }
        let k = if w.water.lake[e as usize] != NONE { u32::MAX - 2 - w.water.lake[e as usize] } else { e };
        k == key
    };
    let mut m = [0.0; 3];
    for c in 0..g.cells() {
        if w.is_land(c) && inb(c) {
            let q = g.centre(c);
            m = [m[0] + q[0], m[1] + q[1], m[2] + q[2]];
        }
    }
    let mid = unit(m);
    let reach = (0..g.cells()).filter(|&c| w.is_land(c) && inb(c)).map(|c| angle(mid, g.centre(c)) * g.radius_km).fold(0.0, f64::max);
    Some((mid, reach, a))
}

/// Draws the edge of the closed basin that holds the point `mid` (the cells
/// whose water ends where `mid`'s nearest closed lake or playa is).
fn outline(w: &Worn, a: &Area, km_px: f64, img: &mut Image, _mid: V3) {
    let end = ends(w);
    // the basin: the largest by area among the closed ends in view
    let (wpx, hpx) = (img.w, img.h);
    let cells: Vec<usize> = (0..wpx * hpx).into_par_iter().map(|k| w.grid.cell_of(a.point(-a.ew_km / 2.0 + ((k % wpx) as f64 + 0.5) * km_px, a.ns_km / 2.0 - ((k / wpx) as f64 + 0.5) * km_px))).collect();
    let key = |c: usize| -> u32 {
        let e = end[c];
        if e == SEA || e == NONE || !w.is_land(c) {
            return NONE;
        }
        if w.water.lake[e as usize] != NONE { u32::MAX - 2 - w.water.lake[e as usize] } else { e }
    };
    let mut count: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
    for &c in &cells {
        let k = key(c);
        if k != NONE {
            *count.entry(k).or_default() += 1;
        }
    }
    let Some((&want, _)) = count.iter().max_by_key(|x| *x.1) else { return };
    let inside: Vec<bool> = cells.iter().map(|&c| key(c) == want).collect();
    for y in 1..hpx - 1 {
        for x in 1..wpx - 1 {
            let k = y * wpx + x;
            if inside[k] && (!inside[k - 1] || !inside[k + 1] || !inside[k - wpx] || !inside[k + wpx]) {
                img.rect(x as isize - 1, y as isize - 1, 3, 3, [150, 30, 30]);
            }
        }
    }
}

/// Every knob at its two ends on each seed, made and worn.
fn knob_ends(base: &Settings, seeds: &[u64], only: Option<String>) {
    use isostate_globe::knobs::{KNOBS, faults, worn_faults};
    for &seed in seeds {
        let t = Instant::now();
        let c = sys::cpu_s();
        let p = make(seed, base);
        let (tw, cw) = (Instant::now(), sys::cpu_s());
        let w = wear(&p);
        let (dw, dcw) = (tw.elapsed().as_secs_f64(), sys::cpu_s() - cw);
        println!("seed {seed} default: made and worn {:.1} s ({:.0} s processor), the wear {dw:.1} s ({dcw:.0} s processor), faults {}", t.elapsed().as_secs_f64(), sys::cpu_s() - c, w.faults().len());
        for k in KNOBS.iter() {
            if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == k.key)) {
                continue;
            }
            for v in [k.low, k.high] {
                let mut s = base.clone();
                k.set(&mut s, v);
                let (t, c) = (Instant::now(), sys::cpu_s());
                let got = std::panic::catch_unwind(|| {
                    let p = make(seed, &s);
                    let (tw, cw) = (Instant::now(), sys::cpu_s());
                    let w = wear(&p);
                    let (a, b) = (tw.elapsed().as_secs_f64(), sys::cpu_s() - cw);
                    let mut bad = faults(&p);
                    bad.extend(worn_faults(&w));
                    let land = (0..w.grid.cells()).filter(|&c| w.is_land(c)).map(|c| w.grid.area_km2(c)).sum::<f64>();
                    let mean = (0..w.grid.cells()).filter(|&c| w.is_land(c)).map(|c| w.grid.area_km2(c) * w.height_m[c] as f64).sum::<f64>() / land.max(1.0);
                    let high = (0..w.grid.cells()).map(|c| w.height_m[c]).fold(0.0f32, f32::max);
                    let lakes = (0..w.grid.cells()).filter(|&c| w.is_lake(c)).map(|c| w.grid.area_km2(c)).sum::<f64>() / land.max(1.0);
                    let worn = (0..w.grid.cells()).filter(|&c| w.is_land(c)).map(|c| w.grid.area_km2(c) * w.worn_m[c] as f64).sum::<f64>() / land.max(1.0);
                    (a, b, bad, mean, high, lakes, worn, w.grid.n)
                });
                match got {
                    Ok((a, b, bad, mean, high, lakes, worn, n)) => println!(
                        "seed {seed} {:>16} {:>7}: wear {a:5.1} s ({:.2} of the default), processor {b:4.0} s ({:.2}), made and worn {:.1} s; n {n}; land mean {mean:.0} m, highest {high:.0}, worn {worn:.0} m, lakes {:.2}%; {}",
                        k.key,
                        v,
                        a / dw,
                        b / dcw.max(0.1),
                        t.elapsed().as_secs_f64(),
                        100.0 * lakes,
                        if bad.is_empty() { "nothing wrong".to_string() } else { bad.join("; ") }
                    ),
                    Err(_) => println!("seed {seed} {:>16} {:>7}: PANICKED after {:.1} s ({:.0} s processor)", k.key, v, t.elapsed().as_secs_f64(), sys::cpu_s() - c),
                }
            }
        }
    }
}

/// The wear's knobs at low, default and high: the largest continent worn.
fn knob_sheet(base: &Settings, seed: u64, out: &std::path::Path, only: Option<String>) {
    let named: Vec<String> = only.as_deref().map_or(Vec::new(), |l| l.split(',').map(String::from).collect());
    let keys: Vec<&str> = if named.is_empty() { vec!["wear", "uplift", "load"] } else { named.iter().map(|k| k.as_str()).collect() };
    let fw = 520usize;
    let mut img = Image::new(fw * 3 + 20, (fw + 30) * keys.len() + 10, [255, 255, 255]);
    let p0 = make(seed, base);
    let (mid, reach) = largest_continent(&p0);
    let span = (2.0 * reach).clamp(100.0, 700.0);
    for (row, key) in keys.iter().enumerate() {
        let k = isostate_globe::knobs::knob(key).unwrap();
        for (col, v) in [k.low, k.default, k.high].into_iter().enumerate() {
            let mut s = base.clone();
            k.set(&mut s, v);
            let p = make(seed, &s);
            let w = wear(&p);
            let a = area_about(mid, span, span, w.grid.radius_km);
            // the river load moves the alluvium, not the heights: its row is the rock
            let show = if *key == "load" { Show::Geology } else { Show::Worn };
            let frame = area_map(&p, &w, &a, span / fw as f64, show, 2.0);
            let (x, y) = (col * (fw + 10), row * (fw + 30));
            img.text(x + 4, y + 8, &format!("{} {}{}", k.name, v, if *key == "load" { ", the rock" } else { "" }), 2, [0, 0, 0]);
            img.blit(&frame, x, y + 30);
        }
    }
    let name = if named.is_empty() { "knobs-wear.png".to_string() } else { format!("knobs-{}.png", keys.join("-")) };
    img.save(&out.join(name)).unwrap();
}

/// The ice's three knobs at low, default and high, each frame 160 km about
/// the default's largest fjord (or the range it carved most).
fn knob_sheet_ice(base: &Settings, seed: u64, out: &std::path::Path) {
    let keys = ["ice_ages", "sea_fall", "ice_cycles"];
    let fw = 520usize;
    let span = 160.0;
    let mut img = Image::new(fw * 3 + 20, (fw + 30) * keys.len() + 10, [255, 255, 255]);
    let w0 = wear(&make(seed, base));
    let g = &w0.grid;
    let fj = fjords(&w0);
    let mid = match fj.iter().max_by_key(|v| v.len()) {
        Some(big) => {
            let mut m = [0.0; 3];
            for &c in big {
                let q = g.centre(c);
                m = [m[0] + q[0], m[1] + q[1], m[2] + q[2]];
            }
            unit(m)
        }
        None => g.centre((0..g.cells()).filter(|&c| w0.is_land(c)).max_by(|&x, &y| w0.carved_m[x].total_cmp(&w0.carved_m[y])).unwrap_or(0)),
    };
    for (row, key) in keys.iter().enumerate() {
        let k = isostate_globe::knobs::knob(key).unwrap();
        for (col, v) in [k.low, k.default, k.high].into_iter().enumerate() {
            let mut s = base.clone();
            k.set(&mut s, v);
            let p = make(seed, &s);
            let w = wear(&p);
            let a = area_about(mid, span, span, w.grid.radius_km);
            let frame = area_map(&p, &w, &a, span / fw as f64, Show::Worn, 1.0);
            let (x, y) = (col * (fw + 10), row * (fw + 30));
            img.text(x + 4, y + 8, &format!("{} {}", k.name, v), 2, [0, 0, 0]);
            img.blit(&frame, x, y + 30);
        }
    }
    img.save(&out.join("knobs-ice.png")).unwrap();
}

/// The wander knob (stage 4c) at low, default and high, each frame 100 km
/// about the played area's highest ground free of today's ice on the default
/// planet, with its rivers.
fn knob_sheet_wander(base: &Settings, seed: u64, out: &std::path::Path) {
    let k = isostate_globe::knobs::knob("wander").unwrap();
    let fw = 620usize;
    let span = 100.0;
    let mut img = Image::new(fw * 3 + 20, fw + 40, [255, 255, 255]);
    let p0 = make(seed, base);
    let w0 = wear(&p0);
    let g = &w0.grid;
    let hf = |q: V3| p0.height_at(q);
    let a0 = area::best(&p0.climate, &hf, p0.settings.climate.lapse_c_km, 240.0, 168.0).map(|v| v.0).expect("a played area");
    let top = a0.lattice(1.0).into_iter().map(|(_, _, q)| g.cell_of(q)).filter(|&c| w0.is_land(c) && !w0.is_ice(c)).max_by(|&x, &y| w0.height_m[x].total_cmp(&w0.height_m[y]).then(x.cmp(&y))).unwrap();
    let mid = g.centre(top);
    for (col, v) in [k.low, k.default, k.high].into_iter().enumerate() {
        let mut s = base.clone();
        k.set(&mut s, v);
        // the knob moves only the wear's settings: the planet is the same
        let w = if v == k.default {
            w0.clone()
        } else {
            let mut p = p0.clone();
            p.settings = s;
            wear(&p)
        };
        let a = area_about(mid, span, span, w.grid.radius_km);
        let frame = area_map(&p0, &w, &a, span / fw as f64, Show::Worn, 1.0);
        let x = col * (fw + 10);
        img.text(x + 4, 8, &format!("{} {}", k.name, v), 2, [0, 0, 0]);
        img.blit(&frame, x, 36);
    }
    img.save(&out.join("knobs-wander.png")).unwrap();
}

/// The islands of 50 to 5,000 km² on the worn land: how many, the mean of
/// their highest points before and after, the share of their land within
/// 100 m of its island's top (a flat top) before and after, and above 1,500 m.
fn islands(w: &Worn) -> (usize, f64, f64, f64, f64, f64, f64) {
    let g = &w.grid;
    let n = g.cells();
    let mut seen = vec![false; n];
    let (mut count, mut top_b, mut top_a) = (0usize, 0.0, 0.0);
    let (mut all, mut flat_b, mut flat_a, mut hi_b, mut hi_a) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for s in 0..n {
        if seen[s] || !w.is_land(s) {
            continue;
        }
        seen[s] = true;
        let mut part = vec![s];
        let mut k = 0;
        let mut area = 0.0;
        while k < part.len() {
            let c = part[k];
            area += g.area_km2(c);
            if area > 5000.0 {
                // a continent: not counted, but its cells marked
            }
            for &d in g.neighbours(c).sides() {
                let du = d as usize;
                if !seen[du] && w.is_land(du) {
                    seen[du] = true;
                    part.push(du);
                }
            }
            k += 1;
        }
        if !(50.0..=5000.0).contains(&area) {
            continue;
        }
        count += 1;
        let mb = part.iter().map(|&c| w.before_m[c]).fold(0.0f32, f32::max) as f64;
        let ma = part.iter().map(|&c| w.height_m[c]).fold(0.0f32, f32::max) as f64;
        top_b += mb;
        top_a += ma;
        for &c in &part {
            let a = g.area_km2(c);
            all += a;
            if (w.before_m[c] as f64) > mb - 100.0 {
                flat_b += a;
            }
            if (w.height_m[c] as f64) > ma - 100.0 {
                flat_a += a;
            }
            if w.before_m[c] > 1500.0 {
                hi_b += a;
            }
            if w.height_m[c] > 1500.0 {
                hi_a += a;
            }
        }
    }
    let k = count.max(1) as f64;
    let all = all.max(1e-9);
    (count, top_b / k, top_a / k, 100.0 * flat_b / all, 100.0 * flat_a / all, 100.0 * hi_b / all, 100.0 * hi_a / all)
}
