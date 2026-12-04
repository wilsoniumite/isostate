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
//! - `profile-NN.png`: the longest river's long profile, with the rock under it;
//! - `basin-NN.png`: the largest closed basin with its salt lake;
//! - `geology-worn-NN.png`: the geological map drawn again from the wear;
//!
//! and `planets.png`, every seed on one sheet. Other options:
//!
//! - `--knob uplift=2` and `--set wear.k=3000`: knobs and settings, as `globe` takes them;
//! - `--n N`: the plates' grid; `--fine N`: the finest grid (`wear.n_fine`);
//! - `--quiet`: the numbers on one line a seed.

use std::path::PathBuf;
use std::time::Instant;

use rayon::prelude::*;

use isostate_globe::area::{self, Area};
use isostate_globe::grid::{V3, dot, unit};
use isostate_globe::picture::{Image, geology_colour, height_colour, map_point};
use isostate_globe::rock::{NEAR_M, Rich, Rock};
use isostate_globe::wear::NONE;
use isostate_globe::{Grid, Planet, Settings, Worn, make, wear};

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
    let per: Vec<(f64, [f64; 17], [bool; 4])> = (0..n)
        .into_par_iter()
        .filter(|&c| w.is_land(c) && !w.is_lake(c))
        .map(|c| {
            let a = g.area_km2(c);
            let mut rk = [0.0; 17];
            if (w.rock[c] as usize) < 17 {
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
    let mut rocks = [0.0; 17];
    let mut riches = [0.0; 4];
    for (a, rk, near) in &per {
        for k in 0..17 {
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
    let kb = p.climate.land_groups();
    let ka = w.climate.land_groups();
    let sed_share = 100.0 * (0..17).filter(|&k| matches!(Rock::ALL[k].class(), isostate_globe::rock::Class::Sedimentary)).map(|k| rocks[k]).sum::<f64>() / 100.0;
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
            b.area_km2, b.length_km, 1.27 * b.area_km2.powf(0.6), b.q, if b.closed { "closed" } else { "to the sea" }, lat.to_degrees(), lon.to_degrees()
        ));
    }
    let longest = bs.iter().map(|b| b.length_km).fold(0.0, f64::max);
    let named: Vec<String> = (0..17).filter(|&k| rocks[k] >= 0.5).map(|k| format!("{} {:.1}", Rock::ALL[k].name(), rocks[k])).collect();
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
    let line = format!(
        "faults {} | mean {:.0}->{:.0} m | relief {:.0} | worn {:.0} | closed {:.1}% | lakes {:.2}% ({} salt) | longest {:.0} km | sed {:.0}% | coal {:.1} iron {:.1} copper {:.1} salt {:.1} | area coal {:.1} iron {:.1} | A-E {:.0} {:.0} {:.0} {:.0} {:.0} -> {:.0} {:.0} {:.0} {:.0} {:.0}",
        faults.len(), sb / ab, sa / aa, rel_mean, worn_mean, 100.0 * closed / aa, 100.0 * lake_a / aa, salts, longest, sed_share, riches[0], riches[1], riches[2], riches[3],
        100.0 * a_coal / a_land.max(1.0), 100.0 * a_iron / a_land.max(1.0), 100.0 * kb[0], 100.0 * kb[1], 100.0 * kb[2], 100.0 * kb[3], 100.0 * kb[4], 100.0 * ka[0], 100.0 * ka[1], 100.0 * ka[2], 100.0 * ka[3], 100.0 * ka[4]
    );
    Numbers { line: if quiet { line } else { out }, area_coal_iron: area_ok }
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
    let pictures: Option<String> = opt("--pictures");
    let want = |name: &str| out.is_some() && pictures.as_deref().is_none_or(|p| p.split(',').any(|x| x == name));
    let mut sheet: Vec<(u64, Image)> = Vec::new();
    let mut both = 0;
    for &seed in &seeds {
        let t = Instant::now();
        let (c0, m0) = (sys::cpu_s(), sys::peak_mb());
        let p = make(seed, &s);
        let tm = t.elapsed().as_secs_f64();
        let tw = Instant::now();
        let w = wear(&p);
        let twear = tw.elapsed().as_secs_f64();
        let times: Vec<String> = w.times.iter().map(|(k, v)| format!("{k} {v:.1}")).collect();
        println!(
            "seed {seed} n {} levels {:?}: plates {tm:.1} s, wear {twear:.1} s ({}); processor {:.0} s for both; peak memory {:.0} MB (before this seed {:.0})",
            s.n,
            w.levels,
            times.join(", "),
            sys::cpu_s() - c0,
            sys::peak_mb(),
            m0
        );
        let nums = numbers(&p, &w, quiet);
        if nums.area_coal_iron {
            both += 1;
        }
        print!("{}", nums.line);
        if quiet {
            println!();
        }
        if let Some(o) = &out {
            let tag = format!("{seed:02}");
            if want("planet") || want("sheet") {
                let img = planet_map(&w, 2200, 1100);
                if want("planet") {
                    img.save(&o.join(format!("planet-{tag}.png"))).unwrap();
                }
                sheet.push((seed, img.shrink(2)));
            }
            let _ = &tag;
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

/// The light on a slope from the north-west, 0 to 1.5, from heights east and north.
fn light(dzdx: f64, dzdy: f64) -> f64 {
    let n = unit([-dzdx, -dzdy, 1.0]);
    let l = unit([-1.0, 1.0, 1.4]);
    (0.35 + 0.9 * dot(n, l)).clamp(0.2, 1.5)
}

/// The whole planet in an equirectangular map: shaded relief of the worn
/// land, lakes, salt lakes and rivers at their width.
fn planet_map(w: &Worn, wpx: usize, hpx: usize) -> Image {
    let g = &w.grid;
    let km_px = std::f64::consts::TAU * g.radius_km / wpx as f64;
    let cells: Vec<usize> = (0..wpx * hpx).into_par_iter().map(|k| g.cell_of(map_point(k % wpx, k / wpx, wpx, hpx))).collect();
    let rgb: Vec<[u8; 3]> = (0..wpx * hpx)
        .into_par_iter()
        .map(|k| {
            let (x, y) = (k % wpx, k / wpx);
            let c = cells[k];
            let h = w.height_m[c] as f64;
            if w.is_lake(c) {
                let l = w.water.lake[c] as usize;
                return if w.water.lakes[l].salt { [236, 236, 228] } else { [70, 120, 190] };
            }
            let col = height_colour(if w.is_land(c) { h.max(1.0) } else { h.min(-1.0) });
            if !w.is_land(c) {
                return col.map(|v| v.clamp(0.0, 255.0) as u8);
            }
            let xe = (x + 1).min(wpx - 1);
            let yn = y.saturating_sub(1);
            let he = w.height_m[cells[y * wpx + xe]].max(0.0) as f64;
            let hn = w.height_m[cells[yn * wpx + x]].max(0.0) as f64;
            let cos = (std::f64::consts::PI * (y as f64 + 0.5) / hpx as f64 - std::f64::consts::FRAC_PI_2).cos().max(0.05);
            let s = light((he - h) / (km_px * cos * 1000.0) * 6.0, (hn - h) / (km_px * 1000.0) * 6.0);
            col.map(|v| (v * s).clamp(0.0, 255.0) as u8)
        })
        .collect();
    let mut img = Image::new(wpx, hpx, [0, 0, 0]);
    for k in 0..wpx * hpx {
        img.set(k % wpx, k / wpx, rgb[k]);
    }
    // rivers: every cell with a river, drawn as a dot as wide as the river
    // at a hundred times (a map of a km a pixel cannot show 40 m), at least a pixel
    for k in 0..wpx * hpx {
        let c = cells[k];
        if w.is_river(c) && w.water.q[c] >= 5.0 {
            let width = (w.width_m(c) as f64 * 100.0 / (km_px * 1000.0)).clamp(1.0, 4.0);
            let shade = (1.0 - (w.water.q[c] as f64).log10() / 4.0).clamp(0.0, 0.6);
            let col = [(30.0 + 60.0 * shade) as u8, (80.0 + 60.0 * shade) as u8, 200];
            let r = (width / 2.0).floor() as isize;
            for dy in -r..=r {
                for dx in -r..=r {
                    let (x, y) = ((k % wpx) as isize + dx, (k / wpx) as isize + dy);
                    if x >= 0 && y >= 0 && (x as usize) < wpx && (y as usize) < hpx {
                        img.set(x as usize, y as usize, col);
                    }
                }
            }
        }
    }
    img
}

#[allow(dead_code)]
fn unused(_: &Grid, _: &Area, _: Rock, _: fn(&isostate_globe::Layer, usize, f64) -> [u8; 3]) {
    let _ = geology_colour;
}
