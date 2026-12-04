//! The rock of a planet (stage 3): numbers and pictures.
//!
//!     cargo run --profile work -p isostate-globe --example rock -- --seeds 1-8 --out DIR
//!
//! makes each planet and prints a line of its rock's numbers: the time, the
//! layers a land column keeps, how deep the rough stripping cuts, the share of
//! today's land under each rock at the surface (after the stripping), the
//! share of land within 300 m of each rich, how often coal and iron lie near
//! each other, the islands, and what the played area of stage 2 holds. With
//! `--out` it also draws, for each seed:
//!
//! - `geology-NN.png`: a geological map of today's land after the rough
//!   stripping, sediment coloured by the age it was laid (Earth's colours for
//!   the same age), igneous and metamorphic rock by kind, with its legend;
//! - `riches-NN.png`: coal, iron, copper, salt and oil within 300 m;
//! - `sections-NN.png`: two cross-sections across the largest continent;
//! - `area-rock-NN.png`: the played area laid flat, its rock and its riches;
//!
//! and on one sheet, `geology-seeds.png`, every seed's geology. Other options:
//!
//! - `--gains`: for each seed, how much crust the eras added under each mark;
//! - `--islands`: only the islands of 50 to 5,000 km², with `volcano` 0 (as
//!   stages 1 and 2 were) and at the default, and `islands-NN.png`, the two side by side;
//! - `--knob coal=2` and `--set rock.wear=0.5`: knobs and settings, as `globe` takes them;
//! - `--n N`: the plates' grid.

use std::path::PathBuf;
use std::time::Instant;

use rayon::prelude::*;

use isostate_globe::area::{self, Area};
use isostate_globe::grid::{V3, dot, unit};
use isostate_globe::picture::{Image, geology_colour, map_point, relief_map, riches_colour};
use isostate_globe::rock::{Class, Fold, Rich, Rock};
use isostate_globe::{Planet, Settings, What, make};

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

/// Islands of 50 to 5,000 km², and all land in them, km².
fn islands(p: &Planet) -> (usize, f64) {
    let m: Vec<f64> = p.landmasses().into_iter().filter(|&a| (50.0..=5000.0).contains(&a)).collect();
    (m.len(), m.iter().sum())
}

/// The riches the brief asks for, in the order they are drawn and told.
const SHOWN: [Rich; 5] = [Rich::Coal, Rich::Iron, Rich::Copper, Rich::Salt, Rich::Oil];

/// Within this many metres of the surface, a rich counts as near it.
const NEAR_M: f64 = 300.0;

/// Shares of today's land under each rock at the surface, and within 300 m of each rich.
fn shares(p: &Planet) -> ([f64; 17], [f64; 10], f64) {
    let rk = &p.rock;
    let (mut rocks, mut riches, mut all) = ([0.0; 17], [0.0; 10], 0.0);
    for c in 0..p.grid.cells() {
        if !p.is_land(c) {
            continue;
        }
        let a = p.grid.area_km2(c);
        all += a;
        if let Some(l) = rk.surface(c) {
            rocks[l.rock as usize] += a;
        }
        for r in Rich::ALL {
            if rk.within(c, r, NEAR_M) > 0 {
                riches[r as usize] += a;
            }
        }
    }
    (rocks.map(|v| v / all), riches.map(|v| v / all), all)
}

/// Cells within `rings` steps over the grid of cell c.
fn near(p: &Planet, c: usize, rings: usize, test: &dyn Fn(usize) -> bool) -> bool {
    let mut seen = vec![c as u32];
    let mut edge = vec![c as u32];
    for _ in 0..rings {
        let mut next = Vec::new();
        for &d in &edge {
            for &q in p.grid.neighbours(d as usize).all() {
                if !seen.contains(&q) {
                    if test(q as usize) {
                        return true;
                    }
                    seen.push(q);
                    next.push(q);
                }
            }
        }
        edge = next;
    }
    test(c)
}

/// The share of land with coal within 300 m that has iron within 300 m less than about 20 km away.
fn coal_by_iron(p: &Planet) -> (f64, f64) {
    let rk = &p.rock;
    let rings = (20.0 / p.grid.cell_km()).round().max(1.0) as usize;
    let coal: Vec<usize> = (0..p.grid.cells()).filter(|&c| p.is_land(c) && rk.within(c, Rich::Coal, NEAR_M) > 0).collect();
    let both = coal.par_iter().filter(|&&c| near(p, c, rings, &|q| p.is_land(q) && rk.within(q, Rich::Iron, NEAR_M) > 0)).count();
    let here = coal.iter().filter(|&&c| rk.within(c, Rich::Iron, NEAR_M) > 0).count();
    if coal.is_empty() { (0.0, 0.0) } else { (here as f64 / coal.len() as f64, both as f64 / coal.len() as f64) }
}

fn find_area(p: &Planet) -> Option<Area> {
    let lapse = p.settings.climate.lapse_c_km;
    let hf = |q: V3| p.height_at(q);
    area::best(&p.climate, &hf, lapse, 240.0, 168.0).map(|v| v.0)
}

/// What the area holds within 300 m: the share of its land with each rich.
fn area_riches(p: &Planet, a: &Area) -> [f64; 10] {
    let pts = a.lattice(2.0);
    let mut out = [0.0; 10];
    let mut land = 0.0f64;
    for (_, _, q) in pts {
        let c = p.grid.cell_of(q);
        if p.height_at(q) <= 0.0 {
            continue;
        }
        land += 1.0;
        for r in Rich::ALL {
            if p.rock.within(c, r, NEAR_M) > 0 {
                out[r as usize] += 1.0;
            }
        }
    }
    out.map(|v| v / land.max(1.0))
}

fn pct(v: f64) -> String {
    format!("{:.1}", v * 100.0)
}

/// The rock's numbers of one planet.
fn report(p: &Planet, secs: f64, rock_secs: f64) -> (String, bool) {
    let rk = &p.rock;
    let (rocks, riches, all) = shares(p);
    let land: Vec<usize> = (0..p.grid.cells()).filter(|&c| p.is_land(c)).collect();
    let layers: Vec<usize> = land.iter().map(|&c| rk.count(c)).collect();
    let empty = layers.iter().filter(|&&v| v == 0).count();
    let mut strips: Vec<f32> = land.iter().map(|&c| rk.strip_m[c]).collect();
    strips.sort_by(|a, b| a.total_cmp(b));
    let q = |f: f64| strips[((strips.len() as f64 - 1.0) * f) as usize];
    let mean_strip = strips.iter().map(|&v| v as f64).sum::<f64>() / strips.len() as f64;
    let sed: f64 = Rock::ALL.iter().filter(|r| r.class() == Class::Sedimentary).map(|&r| rocks[r as usize]).sum();
    let (isl, isl_km2) = islands(p);
    let (cb_here, cb_near) = coal_by_iron(p);
    let mut s = format!(
        "seed {:>2} | {:.1} s, rock {:.2} s | land {:.0} km2, columns empty {} | layers on land mean {:.1} max {} | strip m mean {:.0} median {:.0} p90 {:.0} max {:.0} | sedimentary at surface {} | islands 50-5000 km2 {} ({:.0} km2) | coal with iron in the cell {}, within 20 km {}",
        p.seed,
        secs,
        rock_secs,
        all,
        empty,
        layers.iter().sum::<usize>() as f64 / layers.len() as f64,
        layers.iter().max().unwrap_or(&0),
        mean_strip,
        q(0.5),
        q(0.9),
        q(1.0),
        pct(sed),
        isl,
        isl_km2,
        pct(cb_here),
        pct(cb_near)
    );
    s += "\n    surface %:";
    for r in Rock::ALL {
        s += &format!(" {} {}", r.name(), pct(rocks[r as usize]));
    }
    s += "\n    within 300 m %:";
    for r in Rich::ALL {
        s += &format!(" {} {}", r.name(), pct(riches[r as usize]));
    }
    let mut pass = SHOWN[..4].iter().all(|&r| riches[r as usize] > 0.0) && empty == 0;
    match find_area(p) {
        Some(a) => {
            let ar = area_riches(p, &a);
            let both = ar[Rich::Coal as usize] > 0.0 && ar[Rich::Iron as usize] > 0.0;
            s += &format!("\n    area at lat {:.0} lon {:.0}: within 300 m %:", a.lat.to_degrees(), a.lon.to_degrees());
            for r in Rich::ALL {
                s += &format!(" {} {}", r.name(), pct(ar[r as usize]));
            }
            s += &format!(" | coal and iron both: {}", if both { "yes" } else { "NO" });
            pass &= both;
        }
        None => {
            s += "\n    no area";
            pass = false;
        }
    }
    (s, pass)
}

/// How much crust the eras added under each mark, on today's land.
fn gains(p: &Planet) -> String {
    let e = p.eras();
    let mut s = format!("seed {:>2} gains on today's land:", p.seed);
    for what in [What::Arc, What::Collision, What::Hotspot, What::Rift] {
        let mut v: Vec<f32> = Vec::new();
        let (mut marked, mut all) = (0.0, 0.0);
        let mut over = [0.0f64; 4];
        for c in 0..p.grid.cells() {
            if !p.is_land(c) {
                continue;
            }
            let a = p.grid.area_km2(c);
            all += a;
            let rec = &p.past[c * e..(c + 1) * e];
            let most = rec.iter().filter(|r| r.what == what).map(|r| r.gain_qkm as f32 / 4.0).fold(-1.0f32, f32::max);
            if most >= 0.0 {
                marked += a;
                v.push(most);
                for (k, t) in [0.5, 2.0, 4.0, 8.0].iter().enumerate() {
                    if most as f64 >= *t {
                        over[k] += a;
                    }
                }
            }
        }
        v.sort_by(|a, b| a.total_cmp(b));
        let q = |f: f64| if v.is_empty() { 0.0 } else { v[((v.len() as f64 - 1.0) * f) as usize] };
        s += &format!(
            "\n    {:<9} marked {} | most km added in one era: median {:.1} p90 {:.1} max {:.1} | land with >=0.5 km {} >=2 {} >=4 {} >=8 {}",
            what.name(),
            pct(marked / all),
            q(0.5),
            q(0.9),
            q(1.0),
            pct(over[0] / all),
            pct(over[1] / all),
            pct(over[2] / all),
            pct(over[3] / all)
        );
    }
    s
}

/// The geological map: today's land after the rough stripping, the sea pale.
fn geology_map(p: &Planet, w: usize, h: usize) -> Image {
    let e = p.eras();
    let shade = isostate_globe::picture::shading(&p.grid, &p.height_m, w, h, 3.0);
    let rgb: Vec<[u8; 3]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let q = map_point(i % w, i / w, w, h);
            let hh = p.height_at(q);
            let c = p.grid.cell_of(q);
            if hh <= 0.0 || !p.is_land(c) {
                let t = (hh as f64 / -6000.0).clamp(0.0, 1.0);
                return [(222.0 - 50.0 * t) as u8, (232.0 - 40.0 * t) as u8, (238.0 - 26.0 * t) as u8];
            }
            let col = p.rock.surface(c).map_or([0, 0, 0], |l| geology_colour(l, e, p.settings.era_myr));
            let k = 0.75 + 0.25 * shade[i] as f64;
            [(col[0] as f64 * k).min(255.0) as u8, (col[1] as f64 * k).min(255.0) as u8, (col[2] as f64 * k).min(255.0) as u8]
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % w, i / w, *c);
    }
    img
}

/// The legend of the geological map: the eras' colours, and the rocks drawn by kind.
fn geology_legend(e: usize, era_myr: f64, w: usize) -> Image {
    let mut img = Image::new(w, 150, [250, 248, 240]);
    img.text(8, 6, "SEDIMENT BY THE ERA IT WAS LAID, IN EARTH'S COLOURS FOR THE SAME AGE (MYR AGO):", 2, [30, 30, 30]);
    let cw = (w - 16) / (e + 1).max(1);
    for k in 0..=e {
        let l = isostate_globe::rock::Layer { thick_m: 1, rock: Rock::Shale, era: k as u8, fold: Fold::Flat, marks: 0, rich: [Rich::None; 2], amount: [0; 2] };
        let x = 8 + k * cw;
        img.rect(x as isize, 22, cw - 6, 18, geology_colour(&l, e, era_myr));
        let name = if k == 0 { "OLDER".to_string() } else { format!("{:.0}-{:.0}", (e - k + 1) as f64 * era_myr, (e - k) as f64 * era_myr) };
        img.text(x, 44, &name, 2, [30, 30, 30]);
    }
    img.text(8, 62, "OTHER ROCK BY KIND:", 2, [30, 30, 30]);
    let kinds = [Rock::Gneiss, Rock::Granite, Rock::Basalt, Rock::Andesite, Rock::Slate, Rock::Schist, Rock::Marble, Rock::Quartzite, Rock::Alluvium];
    let cw = (w - 16) / kinds.len();
    for (k, r) in kinds.iter().enumerate() {
        let l = isostate_globe::rock::Layer { thick_m: 1, rock: *r, era: e as u8, fold: Fold::Flat, marks: 0, rich: [Rich::None; 2], amount: [0; 2] };
        let x = 8 + k * cw;
        img.rect(x as isize, 78, cw - 6, 18, geology_colour(&l, e, era_myr));
        img.text(x, 100, r.name(), 2, [30, 30, 30]);
    }
    img.text(8, 122, "COAL MEASURES DARKER, EVAPORITE PALER, TILLITE GREYER THAN THE ERA'S OWN COLOUR; LIMESTONE AND CHALK BLUER", 2, [30, 30, 30]);
    img
}

/// The riches within 300 m: the land pale, each rich its own colour; where
/// several lie together they take turns in stripes.
fn riches_map(p: &Planet, w: usize, h: usize) -> Image {
    let shade = isostate_globe::picture::shading(&p.grid, &p.height_m, w, h, 3.0);
    let rgb: Vec<[u8; 3]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let q = map_point(x, y, w, h);
            let hh = p.height_at(q);
            let c = p.grid.cell_of(q);
            if hh <= 0.0 || !p.is_land(c) {
                return [226, 234, 240];
            }
            let here: Vec<Rich> = SHOWN.iter().copied().filter(|&r| p.rock.within(c, r, NEAR_M) > 0 || (r == Rich::Oil && p.rock.within(c, Rich::Gas, NEAR_M) > 0)).collect();
            let k = shade[i] as f64;
            let col = if here.is_empty() { [214, 210, 196] } else { riches_colour(here[((x + y) / 4) % here.len()]) };
            [(col[0] as f64 * k).min(255.0) as u8, (col[1] as f64 * k).min(255.0) as u8, (col[2] as f64 * k).min(255.0) as u8]
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % w, i / w, *c);
    }
    img
}

fn riches_legend(w: usize) -> Image {
    let mut img = Image::new(w, 40, [250, 248, 240]);
    let cw = (w - 16) / (SHOWN.len() + 1);
    for (k, r) in SHOWN.iter().enumerate() {
        let x = 8 + k * cw;
        img.rect(x as isize, 8, 30, 18, riches_colour(*r));
        img.text(x + 36, 10, if *r == Rich::Oil { "oil or gas" } else { r.name() }, 2, [30, 30, 30]);
    }
    let x = 8 + SHOWN.len() * cw;
    img.text(x, 10, "WITHIN 300 M; STRIPES WHERE SEVERAL", 2, [30, 30, 30]);
    img
}

fn label(img: &mut Image, s: &str) {
    let (w, sz) = (s.len() * 8 + 6, 2);
    for y in 0..16 {
        for x in 0..w.min(img.w) {
            img.set(x, y, [250, 248, 240]);
        }
    }
    img.text(4, 3, s, sz, [30, 30, 30]);
}

/// The largest landmass's middle, as a point of the sphere.
fn largest_middle(p: &Planet) -> V3 {
    let n = p.grid.cells();
    let mut seen = vec![false; n];
    let mut best: (f64, V3) = (0.0, [1.0, 0.0, 0.0]);
    for start in 0..n {
        if seen[start] || !p.is_land(start) {
            continue;
        }
        seen[start] = true;
        let mut stack = vec![start];
        let (mut area, mut m) = (0.0, [0.0; 3]);
        while let Some(c) = stack.pop() {
            let a = p.grid.area_km2(c);
            area += a;
            let q = p.grid.centre(c);
            m = [m[0] + q[0] * a, m[1] + q[1] * a, m[2] + q[2] * a];
            for &d in p.grid.neighbours(c).sides() {
                let du = d as usize;
                if !seen[du] && p.is_land(du) {
                    seen[du] = true;
                    stack.push(du);
                }
            }
        }
        if area > best.0 {
            best = (area, unit(m));
        }
    }
    best.1
}

/// A cross-section `len_km` long through `mid`, along a bearing (degrees from
/// north), the vertical stretched `vex` times, down to `depth_m` below the sea.
fn section(p: &Planet, mid: V3, bearing_deg: f64, len_km: f64, vex: f64, depth_m: f64, w: usize, title: &str) -> Image {
    let e = p.eras();
    let r = p.grid.radius_km;
    let z = [0.0, 0.0, 1.0];
    let east = unit(isostate_globe::grid::cross(z, mid));
    let north = isostate_globe::grid::cross(mid, east);
    let b = bearing_deg.to_radians();
    let dir = [north[0] * b.cos() + east[0] * b.sin(), north[1] * b.cos() + east[1] * b.sin(), north[2] * b.cos() + east[2] * b.sin()];
    let px_km = w as f64 / len_km;
    let top_m = 5000.0;
    let m_px = 1000.0 / px_km / vex; // metres a pixel down
    let hpx = ((top_m + depth_m) / m_px) as usize;
    let mut img = Image::new(w, hpx + 40, [250, 248, 240]);
    for x in 0..w {
        let d = (x as f64 + 0.5) / px_km - len_km / 2.0;
        let a = d / r;
        let q = unit([mid[0] * a.cos() + dir[0] * a.sin(), mid[1] * a.cos() + dir[1] * a.sin(), mid[2] * a.cos() + dir[2] * a.sin()]);
        let c = p.grid.cell_of(q);
        let ground = p.height_at(q) as f64;
        let y_of = |m: f64| ((top_m - m) / m_px) as isize + 20;
        // the sky, and the sea above the ground
        for y in 20..y_of(ground.max(0.0)).max(20) {
            img.set(x, y as usize, [236, 240, 246]);
        }
        if ground < 0.0 {
            for y in y_of(0.0)..y_of(ground) {
                img.set(x, y as usize, [170, 200, 225]);
            }
        }
        let strip = if ground > 0.0 && p.is_land(c) { p.rock.strip_m[c] as f64 } else { 0.0 };
        let surf = ground;
        // stripped ground shown as a faint ghost above the surface
        let top_laid = surf + strip;
        if strip > 0.0 {
            for y in y_of(top_laid)..y_of(surf) {
                if y >= 20 {
                    let o = img.get(x, y as usize);
                    img.set(x, y as usize, [o[0] - 12, o[1] - 12, o[2] - 6]);
                }
            }
        }
        let mut d_m = 0.0;
        for l in p.rock.of(c).iter().rev() {
            let t0 = top_laid - d_m;
            d_m += l.thick_m as f64;
            let t1 = top_laid - d_m;
            let (ya, yb) = (y_of(t0.min(surf)), y_of(t1));
            if t1 >= surf {
                continue;
            }
            let base = geology_colour(l, e, p.settings.era_myr);
            for y in ya.max(20)..yb.min(hpx as isize + 20) {
                let yy = y as usize;
                // folds and tilts drawn as stripes in the layer
                let depth_px = (y - ya) as f64;
                let line = match l.fold {
                    Fold::Flat => false,
                    Fold::Tilted => ((x as f64 * 0.6 + depth_px) as i64).rem_euclid(14) == 0,
                    Fold::Folded => ((depth_px + 6.0 * (x as f64 / 7.0).sin()) as i64).rem_euclid(7) == 0,
                };
                let col = if line { [base[0] / 2 + 20, base[1] / 2 + 20, base[2] / 2 + 20] } else { base };
                img.set(x, yy, col);
            }
            if yb >= 20 && yb < hpx as isize + 20 {
                img.set(x, yb as usize, [90, 80, 70]);
            }
            if t1 < -depth_m {
                break;
            }
        }
        // the ground line
        let yg = y_of(surf);
        if yg >= 20 {
            img.set(x, yg as usize, [20, 20, 20]);
        }
    }
    // a scale: the sea's level, and every 2 km of height
    let mut k = -depth_m;
    while k <= top_m {
        let y = ((top_m - k) / m_px) as usize + 20;
        img.text(2, y.saturating_sub(4), &format!("{:.0}", k / 1000.0), 1, [60, 60, 60]);
        k += 2000.0;
    }
    for y in 0..14 {
        for x in 0..w {
            img.set(x, y, [250, 248, 240]);
        }
    }
    img.text(4, 3, title, 2, [30, 30, 30]);
    img.text(4, hpx + 26, &format!("{:.0} KM ACROSS, HEIGHTS IN KM AT LEFT, VERTICAL STRETCHED {:.0} TIMES; STRIPES: TILTED OR FOLDED; FAINT: THE ROUGH STRIPPING", len_km, vex), 2, [30, 30, 30]);
    img
}

/// The played area laid flat at 3 pixels a km: its geology and its riches side by side.
fn area_rock(p: &Planet, a: &Area) -> Image {
    let px = 3.0;
    let (w, h) = ((a.ew_km * px) as usize, (a.ns_km * px) as usize);
    let e = p.eras();
    let pts: Vec<V3> = (0..w * h).map(|i| a.point(-a.ew_km / 2.0 + ((i % w) as f64 + 0.5) / px, a.ns_km / 2.0 - ((i / w) as f64 + 0.5) / px)).collect();
    let hs: Vec<f32> = pts.par_iter().map(|&q| p.height_at(q)).collect();
    let light = unit([-1.0, 1.0, 1.4]);
    let shade = |x: usize, y: usize| -> f64 {
        let at = |xx: isize, yy: isize| hs[(yy.clamp(0, h as isize - 1) as usize) * w + xx.clamp(0, w as isize - 1) as usize].max(0.0) as f64;
        let (xi, yi) = (x as isize, y as isize);
        let dzdx = (at(xi + 1, yi) - at(xi - 1, yi)) / (2.0 * 1000.0 / px) * 3.0;
        let dzdy = (at(xi, yi + 1) - at(xi, yi - 1)) / (2.0 * 1000.0 / px) * 3.0;
        (dot(unit([-dzdx, dzdy, 1.0]), light) / light[2]).clamp(0.5, 1.3)
    };
    let mut geo = Image::new(w, h, [0, 0, 0]);
    let mut rich = Image::new(w, h, [0, 0, 0]);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let c = p.grid.cell_of(pts[i]);
            if hs[i] <= 0.0 {
                geo.set(x, y, [200, 220, 232]);
                rich.set(x, y, [200, 220, 232]);
                continue;
            }
            let k = shade(x, y);
            let g = p.rock.surface(c).map_or([0, 0, 0], |l| geology_colour(l, e, p.settings.era_myr));
            geo.set(x, y, [(g[0] as f64 * k).min(255.0) as u8, (g[1] as f64 * k).min(255.0) as u8, (g[2] as f64 * k).min(255.0) as u8]);
            let here: Vec<Rich> = SHOWN.iter().copied().filter(|&r| p.rock.within(c, r, NEAR_M) > 0 || (r == Rich::Oil && p.rock.within(c, Rich::Gas, NEAR_M) > 0)).collect();
            let col = if here.is_empty() { [214, 210, 196] } else { riches_colour(here[((x + y) / 4) % here.len()]) };
            rich.set(x, y, [(col[0] as f64 * k).min(255.0) as u8, (col[1] as f64 * k).min(255.0) as u8, (col[2] as f64 * k).min(255.0) as u8]);
        }
    }
    let mut sheet = Image::new(2 * w + 24, h + 60, [240, 238, 230]);
    sheet.blit(&geo, 8, 30);
    sheet.blit(&rich, w + 16, 30);
    sheet.text(8, 8, &format!("SEED {} PLAYED AREA, 240 KM N-S BY 168 KM E-W AT LAT {:.0}: ROCK AT THE SURFACE", p.seed, a.lat.to_degrees()), 2, [30, 30, 30]);
    sheet.text(w + 16, 20, "RICHES WITHIN 300 M", 2, [30, 30, 30]);
    sheet.text(8, h + 38, "NORTH UP. COLOURS AS THE GEOLOGICAL MAP AND THE RICHES MAP", 2, [30, 30, 30]);
    sheet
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
    if has("--fingerprint") {
        for &seed in &seeds {
            let t = Instant::now();
            let p = make(seed, &s);
            println!("seed {} n {} fingerprint {:016x} rock {:016x} {:.1} s", seed, s.n, p.fingerprint(), p.rock_fingerprint(), t.elapsed().as_secs_f64());
        }
        return;
    }
    if has("--islands") {
        for &seed in &seeds {
            let mut s0 = s.clone();
            s0.volcano = 0.0;
            let p0 = make(seed, &s0);
            let p1 = make(seed, &s);
            let (i0, k0) = islands(&p0);
            let (i1, k1) = islands(&p1);
            let m0 = p0.landmasses();
            let m1 = p1.landmasses();
            let big0: Vec<String> = m0.iter().filter(|&&v| v > 10_000.0).map(|v| format!("{:.0}", v / 1000.0)).collect();
            let big1: Vec<String> = m1.iter().filter(|&&v| v > 10_000.0).map(|v| format!("{:.0}", v / 1000.0)).collect();
            // land that changed: cells land in one and sea in the other
            let (mut changed, mut land0) = (0.0, 0.0);
            for c in 0..p0.grid.cells() {
                let a = p0.grid.area_km2(c);
                if p0.is_land(c) {
                    land0 += a;
                }
                if p0.is_land(c) != p1.is_land(c) {
                    changed += a;
                }
            }
            println!(
                "seed {:>2} | islands 50-5000 km2 before {} ({:.0} km2) after {} ({:.0} km2) | land changed {:.0} km2 ({:.1}% of the land) | landmasses over 10,000 km2 (1000 km2) before {} after {} | arc crust before {:.3}% after {:.3}%",
                seed,
                i0,
                k0,
                i1,
                k1,
                changed,
                100.0 * changed / land0,
                big0.join(" "),
                big1.join(" "),
                100.0 * (0..p0.grid.cells()).filter(|&c| p0.kind[c] == isostate_globe::Kind::Arc).map(|c| p0.grid.area_km2(c)).sum::<f64>() / p0.grid.total_area_km2(),
                100.0 * (0..p1.grid.cells()).filter(|&c| p1.kind[c] == isostate_globe::Kind::Arc).map(|c| p1.grid.area_km2(c)).sum::<f64>() / p1.grid.total_area_km2(),
            );
            if let Some(o) = &out {
                let (w, h) = (1440, 720);
                let mut sheet = Image::new(w, 2 * h + 8, [240, 238, 230]);
                let mut m = relief_map(&p0.grid, &p0.height_m, w, h, 3.0);
                label(&mut m, &format!("SEED {} BEFORE (VOLCANO 0): {} ISLANDS OF 50 TO 5,000 KM2", seed, i0));
                sheet.blit(&m, 0, 0);
                let mut m = relief_map(&p1.grid, &p1.height_m, w, h, 3.0);
                label(&mut m, &format!("SEED {} AFTER (VOLCANO {}): {} ISLANDS OF 50 TO 5,000 KM2", seed, s.volcano, i1));
                sheet.blit(&m, 0, h + 8);
                sheet.save(&o.join(format!("islands-{:02}.png", seed))).unwrap();
            }
        }
        return;
    }
    let (gw, gh) = (720, 360);
    let mut sheet = Image::new(2 * (gw + 8) + 8, seeds.len().div_ceil(2) * (gh + 8) + 8 + 150, [240, 238, 230]);
    let mut passed = 0;
    for (k, &seed) in seeds.iter().enumerate() {
        let t = Instant::now();
        let p = make(seed, &s);
        let secs = t.elapsed().as_secs_f64();
        // the rock alone, laid again for its time
        let t = Instant::now();
        let warmth: Vec<f32> = p.era_warmth_c.iter().map(|&v| v + s.climate.warmth_c as f32).collect();
        let _ = isostate_globe::rock::columns(&p.grid, &p.past, p.eras(), &p.kind, &p.age_myr.iter().map(|&v| (p.eras() as f64 * s.era_myr) as f32 - v).collect::<Vec<_>>(), &(0..p.grid.cells()).map(|c| { let q = p.grid.centre(c); [q[0] as f32, q[1] as f32, q[2] as f32] }).collect::<Vec<_>>(), &p.height_m, &warmth, s.era_myr, 1, &s.rock);
        let rock_secs = t.elapsed().as_secs_f64();
        if has("--gains") {
            println!("{}", gains(&p));
        }
        let (line, pass) = report(&p, secs, rock_secs);
        println!("{}{}", line, if pass { "" } else { "\n    MISSED" });
        passed += pass as usize;
        let Some(o) = &out else { continue };
        let (w, h) = (1440, 720);
        let mut g = geology_map(&p, w, h);
        label(&mut g, &format!("SEED {} GEOLOGY OF TODAY'S LAND AFTER THE ROUGH STRIPPING", seed));
        let leg = geology_legend(p.eras(), s.era_myr, w);
        let mut gs = Image::new(w, h + leg.h, [250, 248, 240]);
        gs.blit(&g, 0, 0);
        gs.blit(&leg, 0, h);
        gs.save(&o.join(format!("geology-{:02}.png", seed))).unwrap();
        let mut small = geology_map(&p, gw, gh);
        label(&mut small, &format!("SEED {}", seed));
        sheet.blit(&small, 8 + (k % 2) * (gw + 8), 8 + (k / 2) * (gh + 8));
        let mut r = riches_map(&p, w, h);
        label(&mut r, &format!("SEED {} RICHES WITHIN 300 M OF THE SURFACE AFTER THE ROUGH STRIPPING", seed));
        let rl = riches_legend(w);
        let mut rs = Image::new(w, h + rl.h, [250, 248, 240]);
        rs.blit(&r, 0, 0);
        rs.blit(&rl, 0, h);
        rs.save(&o.join(format!("riches-{:02}.png", seed))).unwrap();
        let mid = largest_middle(&p);
        let (sw, len) = (1400, 500.0);
        let s1 = section(&p, mid, 90.0, len, 20.0, 8000.0, sw, &format!("SEED {} SECTION WEST TO EAST THROUGH THE LARGEST CONTINENT'S MIDDLE", seed));
        let s2 = section(&p, mid, 0.0, len, 20.0, 8000.0, sw, &format!("SEED {} SECTION SOUTH TO NORTH THROUGH THE SAME POINT", seed));
        let leg = geology_legend(p.eras(), s.era_myr, sw);
        let mut ss = Image::new(sw, s1.h + s2.h + leg.h + 8, [250, 248, 240]);
        ss.blit(&s1, 0, 0);
        ss.blit(&s2, 0, s1.h + 4);
        ss.blit(&leg, 0, s1.h + s2.h + 8);
        ss.save(&o.join(format!("sections-{:02}.png", seed))).unwrap();
        if let Some(a) = find_area(&p) {
            area_rock(&p, &a).save(&o.join(format!("area-rock-{:02}.png", seed))).unwrap();
        }
    }
    println!("played areas with coal and iron within 300 m, and every seed with land near coal, iron, copper and salt: {} of {}", passed, seeds.len());
    if let Some(o) = &out {
        let leg = geology_legend(s.eras, s.era_myr, sheet.w);
        let y = sheet.h - 150;
        sheet.blit(&leg, 0, y);
        sheet.save(&o.join("geology-seeds.png")).unwrap();
        println!("wrote {}", o.display());
    }
}
