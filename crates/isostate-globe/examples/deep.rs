//! Deep time, a study (not a stage): the rivers wear every era of the plates
//! (`Settings::deep`, `deep.on`). Makes each planet without deep time and with
//! it and prints, for each seed:
//!
//! - the time and processor time of each, and deep time's own parts (the
//!   era's climate, the wear, the heights worked out again);
//! - each era's wear: km³ worn off the land, laid on the shelf and lost to
//!   the deep, the land's mean and median height before and after, the share
//!   of the land in closed hollows before the wear (what the plates' carrying
//!   left) and after, and the land under ice in the era's climate;
//! - the land's spread of heights today (hypsometry), without and with;
//! - the land by how long ago a collision last thickened it: its mean
//!   height and local relief, without and with;
//! - which eras had ice on their land, at the era's own warmth and at today's
//!   (the drift alone), and the tillite in the columns;
//! - coal: the share of the land near coal whose coal was laid within 100 km of
//!   a belt of its era.
//!
//!     cargo run --profile work -p isostate-globe --example deep -- --seeds 1-8 --out DIR
//!
//! Options: `--set name=value,...` for the planet with deep time (`deep.on`
//! is set for it), `--base name=value,...` for both; `--only-deep` makes the
//! one with deep time alone; `--worn` wears both at 500 m (stage 4c) and
//! prints their hypsometry, the land by its last collision and the gorges
//! (river cells whose banks rise, within 6 km on both sides, above the
//! head of the river's main stem, by 200 m above the river); `--eras 1,4,7,9`
//! names the eras drawn before and after their wear (`eras-NN.png`, the
//! first seed). With `--out`: `eras-NN.png`, `hypsometry.png` (the seeds
//! pooled, beside Earth's), `deep-seeds.png` (every seed today, with deep
//! time) and `nodeep-seeds.png`.

use std::path::PathBuf;
use std::time::Instant;

use rayon::prelude::*;

use isostate_globe::grid::{add, cross, dot, scale, unit};
use isostate_globe::picture::{Image, relief_map};
use isostate_globe::rock::{Rich, Rock};
use isostate_globe::{Grid, Planet, Settings, What, Worn, make, wear};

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
    pub fn peak_mb() -> f64 {
        let mut p = Pmc { cb: std::mem::size_of::<Pmc>() as u32, faults: 0, peak_working_set: 0, working_set: 0, a: 0, b: 0, c: 0, d: 0, pagefile: 0, peak_pagefile: 0 };
        unsafe {
            K32GetProcessMemoryInfo(GetCurrentProcess(), &mut p, p.cb);
        }
        p.peak_working_set as f64 / 1048576.0
    }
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

/// The bins of the land's heights, m, and Earth's land in them, per cent
/// (roughly, from memory of the hypsographic curve: Kossinna's, and Harrison
/// and others, 1983; Antarctica's ice surface counted as its height).
const BINS: [f64; 8] = [0.0, 200.0, 500.0, 1000.0, 2000.0, 3000.0, 4000.0, f64::INFINITY];
const BIN_NAMES: [&str; 7] = ["0-200", "200-500", "500-1k", "1-2k", "2-3k", "3-4k", "4k+"];
const EARTH: [f64; 7] = [28.0, 20.0, 20.0, 18.0, 8.0, 4.0, 2.0];

/// The land's share in each bin, per cent; its mean, median and highest, m.
fn hypso(grid: &Grid, h: &[f32], skip: &dyn Fn(usize) -> bool) -> ([f64; 7], f64, f64, f64) {
    let mut bins = [0.0; 7];
    let mut v: Vec<(f32, f64)> = Vec::new();
    for c in 0..h.len() {
        if h[c] <= 0.0 || skip(c) {
            continue;
        }
        let a = grid.area_km2(c);
        let k = BINS.iter().position(|&b| (h[c] as f64) < b).unwrap_or(8).saturating_sub(1).min(6);
        bins[k] += a;
        v.push((h[c], a));
    }
    let total: f64 = v.iter().map(|x| x.1).sum();
    for b in bins.iter_mut() {
        *b *= 100.0 / total.max(1e-9);
    }
    let mean = v.iter().map(|x| x.0 as f64 * x.1).sum::<f64>() / total.max(1e-9);
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut got = 0.0;
    let median = v.iter().find(|x| {
        got += x.1;
        got >= total / 2.0
    }).map_or(0.0, |x| x.0 as f64);
    let top = v.last().map_or(0.0, |x| x.0 as f64);
    (bins, mean, median, top)
}

fn hypso_line(name: &str, r: &([f64; 7], f64, f64, f64)) -> String {
    let b: Vec<String> = r.0.iter().map(|v| format!("{v:.0}")).collect();
    format!("{name}: {} | mean {:.0} median {:.0} top {:.0}", b.join(" "), r.1, r.2, r.3)
}

/// Eras since a collision last added 1.5 km or more to the crust under a cell:
/// 0 the last era, 1 the one before, ...; `None` never.
fn last_collision(p: &Planet, c: usize) -> Option<usize> {
    let e = p.eras();
    let past = p.past_of(c);
    (0..e).rev().find(|&k| past[k].what == What::Collision && past[k].gain_qkm as f64 / 4.0 >= 1.5).map(|k| e - 1 - k)
}

const AGE_NAMES: [&str; 5] = ["last era", "1-2 eras ago", "3-5 ago", "6-9 ago", "never"];

fn age_class(a: Option<usize>) -> usize {
    match a {
        Some(0) => 0,
        Some(1..=2) => 1,
        Some(3..=5) => 2,
        Some(_) => 3,
        None => 4,
    }
}

/// The land by how long ago a collision last thickened it: share of the land,
/// mean height, the 90th percentile of height, and the mean local relief
/// (the most a cell's neighbours stand above or below it), m.
fn by_age(p: &Planet, grid: &Grid, h: &[f32]) -> [(f64, f64, f64, f64); 5] {
    let mut v: Vec<Vec<(f32, f32, f64)>> = vec![Vec::new(); 5];
    let to_p: Vec<u32> = (0..grid.cells()).into_par_iter().map(|c| p.grid.cell_of(grid.centre(c)) as u32).collect();
    for c in 0..grid.cells() {
        if h[c] <= 0.0 {
            continue;
        }
        let k = age_class(last_collision(p, to_p[c] as usize));
        let rel = grid.neighbours(c).all().iter().map(|&d| (h[d as usize].max(0.0) - h[c]).abs()).fold(0.0f32, f32::max);
        v[k].push((h[c], rel, grid.area_km2(c)));
    }
    let total: f64 = v.iter().flatten().map(|x| x.2).sum();
    let mut out = [(0.0, 0.0, 0.0, 0.0); 5];
    for k in 0..5 {
        let a: f64 = v[k].iter().map(|x| x.2).sum();
        if a <= 0.0 {
            continue;
        }
        let mean = v[k].iter().map(|x| x.0 as f64 * x.2).sum::<f64>() / a;
        let rel = v[k].iter().map(|x| x.1 as f64 * x.2).sum::<f64>() / a;
        let mut hs: Vec<f32> = v[k].iter().map(|x| x.0).collect();
        hs.sort_by(|a, b| a.total_cmp(b));
        let p90 = hs[((hs.len() as f64 * 0.9) as usize).min(hs.len() - 1)] as f64;
        out[k] = (100.0 * a / total, mean, p90, rel);
    }
    out
}

/// The belts by the age of their last collision, on the plates' grid: the
/// mean crust its last collision added and the crust's thickness now, km.
fn belt_crust(p: &Planet) -> String {
    let mut v = [(0.0f64, 0.0f64, 0.0f64); 5];
    for c in 0..p.grid.cells() {
        if p.height_m[c] <= 0.0 {
            continue;
        }
        let a = last_collision(p, c);
        let k = age_class(a);
        let gain = a.map_or(0.0, |a| p.past_of(c)[p.eras() - 1 - a].gain_qkm as f64 / 4.0);
        let w = p.grid.area_km2(c);
        v[k].0 += w;
        v[k].1 += w * gain;
        v[k].2 += w * p.thickness_km[c] as f64;
    }
    let parts: Vec<String> = (0..5).map(|k| format!("{} added {:.1}, thick {:.1}", AGE_NAMES[k], v[k].1 / v[k].0.max(1e-9), v[k].2 / v[k].0.max(1e-9))).collect();
    format!("belts' crust, km: {}", parts.join("; "))
}

/// Each era's land, per cent of the planet, and the shallow sea (to 200 m),
/// and the sea's level on the plates' heights, m.
fn land_by_era(p: &Planet) -> String {
    let e = p.eras();
    let total = p.grid.total_area_km2();
    let parts: Vec<String> = (0..e)
        .map(|k| {
            let (mut land, mut shallow) = (0.0, 0.0);
            for c in 0..p.grid.cells() {
                let h = p.past_of(c)[k].height_hm as f64 * 100.0;
                if h > 0.0 {
                    land += p.grid.area_km2(c);
                } else if h > -200.0 {
                    shallow += p.grid.area_km2(c);
                }
            }
            format!("{}:{:.0}/{:.0}/{:.0}", k + 1, 100.0 * land / total, 100.0 * shallow / total, p.log.get(k).map_or(0.0, |l| l.sea_m))
        })
        .collect();
    format!("by era, land % / sea to 200 m % / sea's level m: {}", parts.join(" "))
}

fn age_lines(name: &str, t: &[(f64, f64, f64, f64); 5]) -> String {
    let parts: Vec<String> = (0..5).map(|k| format!("{} {:.0}%: mean {:.0} p90 {:.0} relief {:.0}", AGE_NAMES[k], t[k].0, t[k].1, t[k].2, t[k].3)).collect();
    format!("{name}: {}", parts.join("; "))
}

/// Gorges: river cells (at least 10 m³/s, not under a lake or ice) whose
/// banks rise within 6 km on both sides above the head of the river's main
/// stem and 200 m above the river. The cells, and the reaches (runs of such
/// cells, each counted where it ends downstream).
fn gorges(w: &Worn) -> (usize, usize) {
    let g = &w.grid;
    let n = g.cells();
    let r = &w.water;
    let z = &w.height_m;
    // the head of each cell's main stem: up the inflow with the most water
    let mut head: Vec<f32> = z.clone();
    let mut best = vec![0.0f32; n];
    for &c in r.order.iter().rev() {
        let c = c as usize;
        let rc = r.rcv[c];
        if rc == u32::MAX {
            continue;
        }
        let rc = rc as usize;
        if r.q[c] > best[rc] {
            best[rc] = r.q[c];
            head[rc] = head[c];
        }
    }
    let step = g.cell_km();
    let reach = (6.0 / step).ceil().max(1.0) as usize;
    let rk = g.radius_km;
    let gorge: Vec<bool> = (0..n)
        .into_par_iter()
        .map(|c| {
            if w.sea[c] || r.q[c] < 10.0 || r.lake[c] != u32::MAX || w.ice_m.get(c).is_some_and(|&v| v > 0.0) {
                return false;
            }
            let rc = r.rcv[c];
            if rc == u32::MAX || w.sea[rc as usize] {
                return false;
            }
            let p = g.centre(c);
            let q = g.centre(rc as usize);
            let d = add(q, scale(p, -1.0));
            let d = unit(add(d, scale(p, -dot(d, p))));
            let perp = cross(p, d);
            let side = |sgn: f64| -> f32 {
                let mut m = f32::NEG_INFINITY;
                for k in 1..=reach {
                    let x = unit(add(p, scale(perp, sgn * k as f64 * step / rk)));
                    m = m.max(g.sample(z, x));
                }
                m
            };
            let ridge = side(1.0).min(side(-1.0));
            ridge > head[c] && ridge > z[c] + 200.0
        })
        .collect();
    let cells = gorge.iter().filter(|&&v| v).count();
    let reaches = (0..n).filter(|&c| gorge[c] && (r.rcv[c] == u32::MAX || !gorge[r.rcv[c] as usize])).count();
    (cells, reaches)
}

/// The share of today's land with tillite in its column, and with it within
/// 300 m of the surface (after the rough stripping, none with deep time).
fn tillite(p: &Planet) -> (f64, f64) {
    let (mut land, mut any, mut near) = (0.0, 0.0, 0.0);
    for c in 0..p.grid.cells() {
        if p.height_m[c] <= 0.0 {
            continue;
        }
        let a = p.grid.area_km2(c);
        land += a;
        if p.rock.of(c).iter().any(|l| l.rock == Rock::Tillite) {
            any += a;
        }
        if p.rock.below_surface(c).take_while(|v| v.0 < 300.0).any(|v| v.2.rock == Rock::Tillite) {
            near += a;
        }
    }
    (100.0 * any / land, 100.0 * near / land)
}

/// Of the land near coal (within 300 m), the share whose coal was laid in an
/// era when a collision belt of that era lay within about 100 km (the crust
/// collisions added, blurred over 100 km, at least 0.75 km); and the land
/// near coal, per cent.
fn coal_beside_belts(p: &Planet) -> (f64, f64) {
    let e = p.eras();
    let n = p.grid.cells();
    let belt: Vec<Vec<f32>> = (0..e)
        .map(|k| {
            let f: Vec<f32> = (0..n).map(|c| { let r = p.past_of(c)[k]; if r.what == What::Collision { r.gain_qkm as f32 / 4.0 } else { 0.0 } }).collect();
            isostate_globe::plates::blur(&p.grid, &f, 100.0)
        })
        .collect();
    let (mut land, mut coal, mut beside) = (0.0, 0.0, 0.0);
    for c in 0..n {
        if p.height_m[c] <= 0.0 {
            continue;
        }
        let a = p.grid.area_km2(c);
        land += a;
        if !p.rock.near(c, Rich::Coal) {
            continue;
        }
        coal += a;
        let era = p.rock.below_surface(c).take_while(|v| v.0 < 300.0).find(|v| v.2.holds(Rich::Coal) > 0).map(|v| v.2.era as usize);
        if let Some(k) = era.filter(|&k| k >= 1 && k <= e) {
            if belt[k - 1][c] >= 0.75 {
                beside += a;
            }
        }
    }
    (100.0 * beside / coal.max(1e-9), 100.0 * coal / land.max(1e-9))
}

/// The share of each era's land under ice: in the era's climate as made, and
/// in the same era's geography at today's warmth (the drift alone).
fn ice_by_era(p: &Planet) -> Vec<(f64, f64)> {
    let s = &p.settings;
    let e = p.eras();
    let eg = Grid::new(s.climate.era_n.min(s.n), s.radius_km);
    (0..e)
        .map(|k| {
            let ec = &p.era_climates[k];
            let (mut land, mut ice) = (0.0, 0.0);
            for c in 0..ec.grid.cells() {
                if ec.land[c] {
                    land += ec.grid.area_km2(c);
                    if ec.ice[c] {
                        ice += ec.grid.area_km2(c);
                    }
                }
            }
            let fr = &p.frames[k + 1];
            let h: Vec<f32> = fr.height_m.iter().map(|&v| v as f32).collect();
            let cl = isostate_globe::climate::run(&eg, &p.frame_grid.resample(&h, &eg), &s.climate, s.climate.warmth_c);
            (100.0 * ice / land.max(1e-9), 100.0 * cl.ice_share())
        })
        .collect()
}

/// What the 500 m wear left, in one line: the water's faults, the lakes and
/// the land draining to closed basins, the rock at the surface, the land near
/// coal and iron (within 300 m), and the played area's land near each; and
/// whether the area holds both.
fn worn_line(p: &Planet, w: &Worn) -> (String, bool) {
    use isostate_globe::area;
    use isostate_globe::grid::V3;
    use isostate_globe::rock::{Class, NEAR_M};
    let g = &w.grid;
    let n = g.cells();
    let faults = w.faults();
    // where each cell's water ends: the sea, or a closed basin
    let mut end = vec![u32::MAX; n];
    for &c in &w.water.order {
        let c = c as usize;
        let r = w.water.rcv[c];
        end[c] = if r == u32::MAX { c as u32 } else if !w.is_land(r as usize) { u32::MAX - 1 } else { end[r as usize] };
    }
    let per: Vec<(f64, bool, bool, u8, bool, bool)> = (0..n)
        .into_par_iter()
        .filter(|&c| w.is_land(c))
        .map(|c| {
            let lake = w.is_lake(c);
            let closed = end[c] != u32::MAX - 1 && end[c] != u32::MAX;
            let (coal, iron) = if lake { (false, false) } else { (w.within(p, c, Rich::Coal, NEAR_M as f32) > 0, w.within(p, c, Rich::Iron, NEAR_M as f32) > 0) };
            (g.area_km2(c), lake, closed, w.rock[c], coal, iron)
        })
        .collect();
    let (mut land, mut dry, mut lakes, mut closed, mut sed, mut gneiss, mut coal, mut iron) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut granite = 0.0;
    for &(a, lake, cl, rk, co, ir) in &per {
        land += a;
        if lake {
            lakes += a;
        }
        if cl {
            closed += a;
        }
        if lake {
            continue;
        }
        dry += a;
        if (rk as usize) < Rock::COUNT {
            let r = Rock::ALL[rk as usize];
            if matches!(r.class(), Class::Sedimentary) {
                sed += a;
            }
            if r == Rock::Gneiss {
                gneiss += a;
            }
            if r == Rock::Granite {
                granite += a;
            }
        }
        if co {
            coal += a;
        }
        if ir {
            iron += a;
        }
    }
    let lapse = p.settings.climate.lapse_c_km;
    let hf = |q: V3| p.height_at(q);
    let (mut al, mut ac, mut ai, mut mid) = (0.0, 0.0, 0.0, String::from("none"));
    if let Some((ar, _)) = area::best(&p.climate, &hf, lapse, 240.0, 168.0) {
        mid = format!("{:.0},{:.0}", ar.lat.to_degrees(), ar.lon.to_degrees());
        for (_, _, q) in ar.lattice(1.0) {
            let c = g.cell_of(q);
            if !w.is_land(c) || w.is_lake(c) {
                continue;
            }
            al += 1.0;
            if w.within(p, c, Rich::Coal, NEAR_M as f32) > 0 {
                ac += 1.0;
            }
            if w.within(p, c, Rich::Iron, NEAR_M as f32) > 0 {
                ai += 1.0;
            }
        }
    }
    let both = ac > 0.0 && ai > 0.0;
    let pc = |v: f64, t: f64| 100.0 * v / t.max(1e-9);
    (
        format!(
            "water faults {}; lakes {:.2}% of the land, closed basins {:.1}%; sedimentary {:.1}%, gneiss {:.1}%, granite {:.1}% at the surface; near coal {:.1}%, iron {:.1}%; area at {mid}: land near coal {:.1}%, iron {:.1}%{}",
            faults.len(),
            pc(lakes, land),
            pc(closed, land),
            pc(sed, dry),
            pc(gneiss, dry),
            pc(granite, dry),
            pc(coal, dry),
            pc(iron, dry),
            pc(ac, al),
            pc(ai, al),
            if both { ", both" } else { ", NOT both" }
        ),
        both,
    )
}

fn frame_heights(p: &Planet, f: &isostate_globe::plates::Frame) -> Vec<f32> {
    let _ = p;
    f.height_m.iter().map(|&v| v as f32).collect()
}

fn label(img: &mut Image, x: usize, y: usize, s: &str) {
    img.rect(x as isize, y as isize, s.len() * 12 + 8, 24, [255, 255, 255]);
    img.text(x + 4, y + 2, s, 4, [0, 0, 0]);
}

/// Eras before and after their wear, side by side, one era a row.
fn era_sheet(p: &Planet, eras: &[usize]) -> Image {
    let (w, h) = (800, 400);
    let mut img = Image::new(2 * w + 10, eras.len() * (h + 10), [255, 255, 255]);
    for (row, &k) in eras.iter().enumerate() {
        if k >= p.deep_before.len() {
            continue;
        }
        let before = relief_map(&p.frame_grid, &frame_heights(p, &p.deep_before[k]), w, h, 20.0);
        let after = relief_map(&p.frame_grid, &frame_heights(p, &p.frames[k + 1]), w, h, 20.0);
        let y = row * (h + 10);
        img.blit(&before, 0, y);
        img.blit(&after, w + 10, y);
        let ago = (p.eras() - 1 - k) as f64 * p.settings.era_myr;
        label(&mut img, 4, y + 4, &format!("era {} ({:.0}-{:.0} myr ago): before its wear", k + 1, ago + p.settings.era_myr, ago));
        let myr: f64 = p.deep_log.iter().filter(|s| s.era == k).map(|s| s.myr).sum();
        label(&mut img, w + 14, y + 4, &format!("era {}: after {:.0} myr of wear", k + 1, myr));
    }
    img
}

/// Grouped bars of the land's share in each height bin.
fn hypso_chart(rows: &[(&str, [f64; 7], [u8; 3])]) -> Image {
    let (w, h) = (1200, 640);
    let mut img = Image::new(w, h, [255, 255, 255]);
    let (x0, y0, ph) = (90usize, 70usize, 470.0);
    let top = 40.0;
    for t in [0.0, 10.0, 20.0, 30.0, 40.0] {
        let y = y0 + (ph * (1.0 - t / top)) as usize;
        img.rect(x0 as isize, y as isize, w - x0 - 20, 1, [210, 210, 210]);
        img.text(20, y - 8, &format!("{t:.0}%"), 3, [80, 80, 80]);
    }
    let group = (w - x0 - 40) / 7;
    let bar = (group - 20) / rows.len();
    for b in 0..7 {
        for (i, (_, v, col)) in rows.iter().enumerate() {
            let bh = (ph * (v[b] / top).min(1.0)) as usize;
            let x = x0 + b * group + 10 + i * bar;
            img.rect(x as isize, (y0 + ph as usize - bh) as isize, bar - 2, bh, *col);
        }
        img.text(x0 + b * group + 20, y0 + ph as usize + 12, BIN_NAMES[b], 4, [0, 0, 0]);
    }
    img.text(x0, y0 + ph as usize + 50, "LAND HEIGHT, M", 4, [0, 0, 0]);
    for (i, (name, _, col)) in rows.iter().enumerate() {
        let x = x0 + 300 * i;
        img.rect(x as isize, 20, 30, 24, *col);
        img.text(x + 40, 22, name, 4, [0, 0, 0]);
    }
    img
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
    let mut base = Settings::default();
    base.deep.on = false;
    if let Some(list) = opt("--base") {
        for kv in list.split(',') {
            let (k, v) = kv.split_once('=').expect("--base name=value,...");
            base.set(k, v).unwrap();
        }
    }
    let mut deep = base.clone();
    deep.deep.on = true;
    if let Some(list) = opt("--set") {
        for kv in list.split(',') {
            let (k, v) = kv.split_once('=').expect("--set name=value,...");
            deep.set(k, v).unwrap();
        }
    }
    let eras: Vec<usize> = opt("--eras").map_or(vec![1, 4, 7, 9], |s| s.split(',').map(|v| v.parse::<usize>().unwrap() - 1).collect());
    let only_deep = has("--only-deep");
    let worn = has("--worn");
    let mut pooled: Vec<([f64; 7], [f64; 7])> = Vec::new();
    let mut pooled_worn: Vec<([f64; 7], [f64; 7])> = Vec::new();
    let mut sheet_on: Vec<(u64, Image)> = Vec::new();
    let mut sheet_off: Vec<(u64, Image)> = Vec::new();
    let (mut both_on, mut both_off) = (0usize, 0usize);
    for (i, &seed) in seeds.iter().enumerate() {
        let off = if only_deep {
            None
        } else {
            let (t, c) = (Instant::now(), sys::cpu_s());
            let p = make(seed, &base);
            println!("seed {seed} without deep time: {:.1} s, processor {:.0} s, peak memory {:.0} MB", t.elapsed().as_secs_f64(), sys::cpu_s() - c, sys::peak_mb());
            Some(p)
        };
        let (t, c) = (Instant::now(), sys::cpu_s());
        let p = make(seed, &deep);
        let secs = t.elapsed().as_secs_f64();
        let cpu = sys::cpu_s() - c;
        let (cl, we, he): (f64, f64, f64) = p.deep_log.iter().fold((0.0, 0.0, 0.0), |a, s| (a.0 + s.climate_s, a.1 + s.wear_s, a.2 + s.heights_s));
        println!(
            "seed {seed} with deep time (stretches {}, steps {} an era): {secs:.1} s, processor {cpu:.0} s, peak memory {:.0} MB; deep time's parts on the clock: climate {cl:.1} s, wear {we:.1} s, heights again {he:.1} s",
            deep.deep.stretches,
            deep.deep.steps,
            sys::peak_mb()
        );
        let parts = p.deep_log.iter().fold([0.0; 5], |mut a, s| {
            for k in 0..5 {
                a[k] += s.parts_s[k];
            }
            a
        });
        println!("  the wear's parts on the clock: routing {:.1} s, stream power {:.1}, shelf {:.1}, rebound {:.1}, floods for the pits and hollows {:.1}", parts[0], parts[1], parts[2], parts[3], parts[4]);
        println!("  era: myr, steps | worn km3 = on land + shelf + deep + dust (books off by %, and with the dust left out) [passed on by full lakes, blown as loess] | land mean m before > after, median before > after | hollows % carried > pits filled > worn | ice %");
        for s in &p.deep_log {
            let books = s.land_km3 + s.shelf_km3 + s.deep_km3 + s.dust_km3;
            println!(
                "  {:>2}: {:>4.0} {:>3} | {:>7.0} = {:>7.0} + {:>7.0} + {:>7.0} + {:>6.0} ({:+.2}, {:+.2}) [{:.0}, {:.0}] | {:>5.0} > {:>5.0}, {:>5.0} > {:>5.0} | {:>5.2} > {:>5.2} > {:>5.2} | {:>4.1}",
                s.era + 1,
                s.myr,
                s.steps,
                s.worn_km3,
                s.land_km3,
                s.shelf_km3,
                s.deep_km3,
                s.dust_km3,
                100.0 * (books - s.worn_km3) / s.worn_km3.max(1e-9),
                100.0 * (books - s.dust_km3 - s.worn_km3) / s.worn_km3.max(1e-9),
                s.spill_km3,
                s.loess_km3,
                s.mean_before,
                s.mean_after,
                s.median_before,
                s.median_after,
                100.0 * s.hollow_carried,
                100.0 * s.hollow_before,
                100.0 * s.hollow_after,
                100.0 * s.ice
            );
        }
        let none = |_: usize| false;
        let h_on = hypso(&p.grid, &p.height_m, &none);
        println!("  hypsometry, land % by height ({}), Earth: {:?}", BIN_NAMES.join(" "), EARTH);
        println!("  {}", hypso_line("with deep time", &h_on));
        println!("  {}", age_lines("by last collision, with", &by_age(&p, &p.grid, &p.height_m)));
        println!("  {}", belt_crust(&p));
        println!("  {}", land_by_era(&p));
        let (ta, tn) = tillite(&p);
        let (cb, cn) = coal_beside_belts(&p);
        println!("  with: tillite in the column {ta:.1}% of the land, within 300 m {tn:.2}%; near coal {cn:.1}% of the land, of it laid beside a belt {cb:.0}%");
        let ice = ice_by_era(&p);
        let line: Vec<String> = ice.iter().enumerate().map(|(k, v)| format!("{}:{:.1}/{:.1}", k + 1, v.0, v.1)).collect();
        println!("  ice on the land by era, with (era's warmth / today's warmth): {}", line.join(" "));
        if let Some(o) = &off {
            let h_off = hypso(&o.grid, &o.height_m, &none);
            println!("  {}", hypso_line("without", &h_off));
            println!("  {}", age_lines("by last collision, without", &by_age(o, &o.grid, &o.height_m)));
            let (ta, tn) = tillite(o);
            let (cb, cn) = coal_beside_belts(o);
            println!("  without: tillite in the column {ta:.1}% of the land, within 300 m {tn:.2}%; near coal {cn:.1}% of the land, of it laid beside a belt {cb:.0}%");
            let ice = ice_by_era(o);
            let line: Vec<String> = ice.iter().enumerate().map(|(k, v)| format!("{}:{:.1}/{:.1}", k + 1, v.0, v.1)).collect();
            println!("  ice on the land by era, without (era's warmth / today's warmth): {}", line.join(" "));
            pooled.push((h_off.0, h_on.0));
        }
        if worn {
            let (t, c) = (Instant::now(), sys::cpu_s());
            let wd = wear(&p);
            println!("  worn at 500 m with deep time: {:.1} s, processor {:.0} s", t.elapsed().as_secs_f64(), sys::cpu_s() - c);
            let skip = |_: usize| false;
            let hw_on = hypso(&wd.grid, &wd.height_m, &skip);
            println!("  {}", hypso_line("worn, with deep time", &hw_on));
            println!("  {}", age_lines("worn by last collision, with", &by_age(&p, &wd.grid, &wd.height_m)));
            let (gc, gr) = gorges(&wd);
            println!("  gorges with deep time: {gc} cells, {gr} reaches");
            let (line, both) = worn_line(&p, &wd);
            println!("  worn, with deep time: {line}");
            both_on += both as usize;
            if let Some(o) = &off {
                let wo = wear(o);
                let hw_off = hypso(&wo.grid, &wo.height_m, &skip);
                println!("  {}", hypso_line("worn, without", &hw_off));
                println!("  {}", age_lines("worn by last collision, without", &by_age(o, &wo.grid, &wo.height_m)));
                let (gc, gr) = gorges(&wo);
                println!("  gorges without: {gc} cells, {gr} reaches");
                let (line, both) = worn_line(o, &wo);
                println!("  worn, without: {line}");
                both_off += both as usize;
                pooled_worn.push((hw_off.0, hw_on.0));
            }
        }
        if let Some(o) = &out {
            if i == 0 {
                era_sheet(&p, &eras).save(&o.join(format!("eras-{seed:02}.png"))).unwrap();
            }
            sheet_on.push((seed, relief_map(&p.grid, &p.height_m, 640, 320, 20.0)));
            if let Some(q) = &off {
                sheet_off.push((seed, relief_map(&q.grid, &q.height_m, 640, 320, 20.0)));
            }
        }
    }
    let mean = |v: &[([f64; 7], [f64; 7])], which: usize| -> [f64; 7] {
        let mut m = [0.0; 7];
        for r in v {
            let x = if which == 0 { r.0 } else { r.1 };
            for k in 0..7 {
                m[k] += x[k] / v.len() as f64;
            }
        }
        m
    };
    if !pooled.is_empty() {
        let (a, b) = (mean(&pooled, 0), mean(&pooled, 1));
        println!("pooled hypsometry ({}): Earth {:?}; without {:?}; with {:?}", BIN_NAMES.join(" "), EARTH, a.map(|v| v.round()), b.map(|v| v.round()));
        if let Some(o) = &out {
            hypso_chart(&[("EARTH", EARTH, [90, 90, 90]), ("WITHOUT", a, [120, 170, 220]), ("WITH DEEP TIME", b, [210, 120, 60])]).save(&o.join("hypsometry.png")).unwrap();
        }
    }
    if worn {
        println!("played areas holding coal and iron within 300 m: with deep time {both_on} of {}, without {both_off}", seeds.len());
    }
    if !pooled_worn.is_empty() {
        let (a, b) = (mean(&pooled_worn, 0), mean(&pooled_worn, 1));
        println!("pooled hypsometry worn at 500 m: without {:?}; with {:?}", a.map(|v| v.round()), b.map(|v| v.round()));
        if let Some(o) = &out {
            hypso_chart(&[("EARTH", EARTH, [90, 90, 90]), ("WITHOUT", a, [120, 170, 220]), ("WITH DEEP TIME", b, [210, 120, 60])]).save(&o.join("hypsometry-worn.png")).unwrap();
        }
    }
    if let Some(o) = &out {
        for (name, sheet) in [("deep-seeds.png", &sheet_on), ("nodeep-seeds.png", &sheet_off)] {
            if sheet.is_empty() {
                continue;
            }
            let (w, h) = (640, 320);
            let rows = sheet.len().div_ceil(2);
            let mut img = Image::new(2 * w + 10, rows * (h + 10), [255, 255, 255]);
            for (k, (seed, im)) in sheet.iter().enumerate() {
                let (x, y) = ((k % 2) * (w + 10), (k / 2) * (h + 10));
                img.blit(im, x, y);
                label(&mut img, x + 4, y + 4, &format!("seed {seed}"));
            }
            img.save(&o.join(name)).unwrap();
        }
    }
}
