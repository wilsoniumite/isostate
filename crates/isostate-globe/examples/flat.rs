//! The played area handed over (stage 5a): checks and pictures.
//!
//!     cargo run --profile work -p isostate-globe --example flat -- --seeds 1-8 --out DIR
//!
//! makes each planet, wears it, finds its played area (`area::best`, as the
//! examples before it do), lays the area flat onto the core's grid
//! (`flat::hand_over`, `Frame::CORE`) and prints, a block a seed: the time of
//! the hand-over (on the clock, and again on one thread), what is wrong with
//! the water on the flat grid (none, when it lines up), the land's share and
//! the coast's length against the planet's own, coal, iron and the other
//! riches over the area against the planet's, the planet's cells no point read,
//! the rivers' discharge against the planet's and how many of their ways
//! follow the planet's, the lakes, and the climates the search promised
//! against those on the flat grid. With `--out` it draws `flat-NN.png` for
//! each seed of `--pictures` (all, if not named): the area as the core would
//! see it, 8 pixels to a cell of 2 km (the scale of the core's own
//! `land_picture`), in four panels: relief with rivers and lakes, the core's
//! seven rocks, coal and iron within 300 m, and the cells' Köppen classes.
//!
//! Other options: `--n N` (the plates' grid), `--fine N` (`wear.n_fine`),
//! `--set name=value,...` as `globe` takes them, `--quiet` (a line a seed).

use std::path::PathBuf;
use std::time::Instant;

use isostate_globe::area;
use isostate_globe::flat::{self, Flat, Frame, RiverEnd, abc};
use isostate_globe::grid::V3;
use isostate_globe::picture::{Image, height_colour};
use isostate_globe::rock::Rich;
use isostate_globe::wear::NONE;
use isostate_globe::{Settings, Worn, make, wear};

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

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |name: &str| a.iter().position(|x| x == name).and_then(|i| a.get(i + 1)).cloned();
    let has = |name: &str| a.iter().any(|x| x == name);
    let out = opt("--out").map(PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).unwrap();
    }
    let seeds = parse_seeds(&opt("--seeds").unwrap_or_else(|| "1".into()));
    let pictures: Option<Vec<u64>> = opt("--pictures").map(|s| parse_seeds(&s));
    let mut s = Settings::default();
    if let Some(n) = opt("--n") {
        s.n = n.parse().unwrap();
    }
    if let Some(n) = opt("--fine") {
        s.wear.n_fine = n.parse().unwrap();
    }
    if let Some(list) = opt("--set") {
        for kv in list.split(',') {
            let (k, v) = kv.split_once('=').expect("--set name=value,...");
            s.set(k, v).unwrap();
        }
    }
    let quiet = has("--quiet");
    let frame = Frame::CORE;
    if quiet {
        println!("seed | hand-over s, one thread s | faults | land flat, planet | coast km flat, planet | coal flat/planet, iron flat/planet | lost cells | rivers within 10%, 25%, follow | lakes flat, planet, moved | promised A B C | flat A B C");
    }
    for &seed in &seeds {
        let t = Instant::now();
        let p = make(seed, &s);
        let tm = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let w = wear(&p);
        let tw = t.elapsed().as_secs_f64();
        let lapse = p.settings.climate.lapse_c_km;
        let hf = |q: V3| p.height_at(q);
        let Some((ar, promised)) = area::best(&p.climate, &hf, lapse, 240.0, 168.0) else {
            println!("seed {seed}: no played area");
            continue;
        };
        let t = Instant::now();
        let f = flat::hand_over(&p, &w, &ar, &frame);
        let th = t.elapsed().as_secs_f64();
        let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap();
        let t = Instant::now();
        let f1 = one.install(|| flat::hand_over(&p, &w, &ar, &frame));
        let t1 = t.elapsed().as_secs_f64();
        assert_eq!(f.fingerprint(), f1.fingerprint(), "seed {seed}: one thread and all differ");
        drop(f1);
        let bad = f.faults();
        let k = flat::kept(&w, &f);
        let h = k.holds.clone().unwrap();
        let (pa, pb, pc) = abc(&promised);
        let (fa, fb, fc) = abc(&h);
        let ratio = |r: usize| if k.riches[r].1 > 0.0 { k.riches[r].0 / k.riches[r].1 } else { f64::NAN };
        if quiet {
            println!(
                "{seed} | {th:.2}, {t1:.2} | {} | {:.3}, {:.3} | {:.0}, {:.0} | {:.4}, {:.4} | {} of {} | {:.2}, {:.2}, {:.3} | {}, {}, {} | {:.2} {:.2} {:.2} | {:.2} {:.2} {:.2}",
                if bad.is_empty() { "none".to_string() } else { bad.join("; ") },
                k.land.0,
                k.land.1,
                k.coast_km.0,
                k.coast_km.1,
                ratio(0),
                ratio(1),
                k.lost.0,
                k.lost.1,
                k.rivers.1,
                k.rivers.2,
                k.follows,
                k.lakes.0,
                k.lakes.1,
                k.lakes.2,
                pa,
                pb,
                pc,
                fa,
                fb,
                fc
            );
        } else {
            println!("seed {seed}: planet {tm:.1} s, wear {tw:.1} s; area at {:.1},{:.1} (lat, lon), turned with north {:?}", ar.lat.to_degrees(), ar.lon.to_degrees(), f.north);
            println!("  hand-over {th:.2} s on the clock ({}), {t1:.2} s on one thread", f.times.iter().map(|(n, v)| format!("{n} {v:.2}")).collect::<Vec<_>>().join(", "));
            println!("  water: {}", if bad.is_empty() { "nothing wrong".to_string() } else { bad.join("; ") });
            println!("  cuts along the planet's ways: {} (at most {:.2} m); dry nodes raised to the water's surface: {} (at most {:.2} m)", f.cut.0, f.cut.1, f.raised.0, f.raised.1);
            let cuts: Vec<f32> = f.cut_m.iter().copied().filter(|&v| v > 0.0).collect();
            let over = |m: f32| cuts.iter().filter(|&&v| v > m).count();
            println!("    nodes cut {}: over 1 m {}, 10 m {}, 50 m {}, 200 m {}", cuts.len(), over(1.0), over(10.0), over(50.0), over(200.0));
            for (nodes, most, bbox, edge) in raised_pieces(&w, &f).iter().take(4) {
                println!("    a piece of {nodes} nodes raised up to {most:.2} m, nodes {bbox:?} (i0, j0, i1, j1){}", if *edge { ", at the frame's edge" } else { "" });
            }
            println!("  land {:.4} flat, {:.4} planet; coast {:.0} km flat, {:.0} km planet ({:.3})", k.land.0, k.land.1, k.coast_km.0, k.coast_km.1, k.coast_km.0 / k.coast_km.1);
            println!("  the planet's cells in the frame: {}; read by no point: {}", k.lost.1, k.lost.0);
            for (r, rich) in Rich::ALL.iter().enumerate() {
                println!(
                    "  {:<14} over the area {:>12.0} flat, {:>12.0} planet ({:.4}); land with any {:.4} flat, {:.4} planet",
                    rich.name(),
                    k.riches[r].0,
                    k.riches[r].1,
                    ratio(r),
                    k.near[r].0,
                    k.near[r].1
                );
            }
            println!("  rivers: {} nodes; discharge within 10% of the planet's {:.3}, within 25% {:.3}, median ratio {:.3}; ways that follow the planet's {:.3}", k.rivers.0, k.rivers.1, k.rivers.2, k.rivers.3, k.follows);
            let ends = |e: fn(&RiverEnd) -> bool| f.rivers.iter().filter(|r| e(&r.end)).count();
            println!(
                "  river lines {}: to the sea {}, a lake {}, a river {}, a basin {}, the edge {}",
                f.rivers.len(),
                ends(|e| matches!(e, RiverEnd::Sea)),
                ends(|e| matches!(e, RiverEnd::Lake(_))),
                ends(|e| matches!(e, RiverEnd::River(_))),
                ends(|e| matches!(e, RiverEnd::Basin)),
                ends(|e| matches!(e, RiverEnd::Edge))
            );
            // what the core's meanders would take: its rule (`landwater::mobile`)
            // lets a reach wander where it carries 1 m3/s or more and falls less
            // than 4 in 1,000, read over two points either side along the line
            let (mut all_km, mut mobile_km) = (0.0f64, 0.0f64);
            let step_km = f.frame.cell_m / 1000.0;
            for r in &f.rivers {
                let m = r.x.len();
                for i in 1..m {
                    let seg = ((r.x[i] - r.x[i - 1]) as f64).hypot((r.y[i] - r.y[i - 1]) as f64) * step_km;
                    all_km += seg;
                    let (lo, hi) = (i.saturating_sub(2), (i + 2).min(m - 1));
                    let mut len = 0.0;
                    for j in lo + 1..=hi {
                        len += ((r.x[j] - r.x[j - 1]) as f64).hypot((r.y[j] - r.y[j - 1]) as f64) * step_km * 1000.0;
                    }
                    let fall = if len > 0.0 { (r.level_m[lo] - r.level_m[hi]) as f64 / len } else { 0.0 };
                    if r.q[i] >= 1.0 && fall < 0.004 {
                        mobile_km += seg;
                    }
                }
            }
            println!("  river lines {all_km:.0} km, of them {mobile_km:.0} km ({:.2}) where the core's meanders would move them", mobile_km / all_km.max(1e-9));
            println!("  water in across the edge {:.1} m3/s; out to the sea {:.1}, across the edge {:.1}, into closed lakes and basins {:.1}", k.inflow, k.outflow.0, k.outflow.1, k.outflow.2);
            println!("  lakes: {} on the flat grid, {} of the planet's in the frame, {} moved more than 1 cm (at most {:.2} m)", k.lakes.0, k.lakes.1, k.lakes.2, k.lakes.3);
            let (mut to_sea, mut to_lake, mut to_edge) = (0, 0, 0);
            for (i, l) in f.lakes.iter().enumerate() {
                if l.outlet == NONE {
                    let edge = (0..f.lake.len()).any(|k| f.lake[k] == i as u32 && f.end[k] == flat::END_EDGE);
                    to_edge += edge as usize;
                } else if f.sea[l.outlet as usize] {
                    to_sea += 1;
                } else if f.lake[l.outlet as usize] != NONE {
                    to_lake += 1;
                }
            }
            println!("    lakes spilling straight into the sea {to_sea}, into another lake {to_lake}, across the frame's edge {to_edge}");
            let border_land = border_land(&f);
            println!("  the frame's edge: {:.3} of it is land", border_land);
            println!("  climates: promised lowland A {pa:.3}, B {pb:.3}, lowland C {pc:.3}; on the flat grid {fa:.3}, {fb:.3}, {fc:.3}; classes over 2% of the land {} promised, {} flat", promised.count(0.02), h.count(0.02));
            let shares = |hs: &area::Holds| {
                let mut v: Vec<(usize, f64)> = hs.classes.iter().copied().enumerate().filter(|&(_, s)| s >= 0.02).collect();
                v.sort_by(|a, b| b.1.total_cmp(&a.1));
                v.iter().map(|&(k, s)| format!("{} {s:.3}", isostate_globe::climate::Koppen::ALL[k].name())).collect::<Vec<_>>().join(", ")
            };
            // the search's own reading of the same area on the worn land and the
            // climate run on it: what the wear moved, apart from the hand-over
            let wh = |q: V3| {
                let c = w.grid.cell_of(q);
                w.height_m[c] + w.ice(c)
            };
            let worn = area::holds(&ar, &w.climate, &wh, lapse, 2.0);
            let (wa, wb, wc) = abc(&worn);
            println!("    the search's rule on the worn land: A {wa:.3}, B {wb:.3}, C {wc:.3}, {} classes over 2%", worn.count(0.02));
            println!("    promised: {}", shares(&promised));
            println!("    worn:     {}", shares(&worn));
            println!("    flat:     {}", shares(&h));
        }
        if let Some(o) = &out
            && pictures.as_ref().is_none_or(|v| v.contains(&seed))
        {
            sheet(&w, &f, seed).save(&o.join(format!("flat-{seed:02}.png"))).unwrap();
        }
    }
}

/// The pieces of dry land the hand-over raised above the planet's water
/// surface, the largest first: nodes, the most raised, m, the box they lie
/// in, and whether it touches the frame's edge.
fn raised_pieces(w: &Worn, f: &Flat) -> Vec<(usize, f64, (usize, usize, usize, usize), bool)> {
    let n = f.fw * f.fh;
    let up: Vec<f64> = (0..n).map(|k| if f.sea[k] || f.lake[k] != NONE { 0.0 } else { f.surface_m[k] - w.water.surface[f.cell[k] as usize] }).collect();
    let mut seen = vec![false; n];
    let mut out = Vec::new();
    for s in 0..n {
        if seen[s] || up[s] <= 0.01 {
            continue;
        }
        let mut stack = vec![s];
        seen[s] = true;
        let (mut cnt, mut most, mut bb, mut edge) = (0, 0.0f64, (usize::MAX, usize::MAX, 0, 0), false);
        while let Some(k) = stack.pop() {
            cnt += 1;
            most = most.max(up[k]);
            let (i, j) = (k % f.fw, k / f.fw);
            bb = (bb.0.min(i), bb.1.min(j), bb.2.max(i), bb.3.max(j));
            edge |= i == 0 || j == 0 || i + 1 == f.fw || j + 1 == f.fh;
            for dj in -1..=1isize {
                for di in -1..=1isize {
                    let (x, y) = (i as isize + di, j as isize + dj);
                    if x >= 0 && y >= 0 && (x as usize) < f.fw && (y as usize) < f.fh {
                        let d = y as usize * f.fw + x as usize;
                        if !seen[d] && up[d] > 0.01 {
                            seen[d] = true;
                            stack.push(d);
                        }
                    }
                }
            }
        }
        out.push((cnt, most, bb, edge));
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out
}

/// The share of the frame's edge that is land.
fn border_land(f: &Flat) -> f64 {
    let (mut land, mut all) = (0usize, 0usize);
    for k in 0..f.fw * f.fh {
        let (i, j) = (k % f.fw, k / f.fw);
        if i == 0 || j == 0 || i + 1 == f.fw || j + 1 == f.fh {
            all += 1;
            if !f.sea[k] {
                land += 1;
            }
        }
    }
    land as f64 / all as f64
}

fn light(dzdx: f64, dzdy: f64) -> f64 {
    let n = isostate_globe::grid::unit([-dzdx, -dzdy, 1.0]);
    let l = isostate_globe::grid::unit([-1.0, -1.0, 1.4]);
    (0.35 + 0.9 * isostate_globe::grid::dot(n, l) / isostate_globe::grid::dot([0.0, 0.0, 1.0], l)).clamp(0.25, 1.6)
}

const LAKE: [u8; 3] = [70, 120, 190];
const SALT: [u8; 3] = [238, 238, 226];
const PX: usize = 2; // pixels to a node: 8 to a cell of 2 km, 250 m a pixel

fn river_colour(q: f64) -> [u8; 3] {
    let t = ((q.log10() - 0.3) / 2.7).clamp(0.0, 1.0);
    [(90.0 - 60.0 * t) as u8, (150.0 - 70.0 * t) as u8, (230.0 - 30.0 * t) as u8]
}

/// The core's seven rocks, coloured as a geological map might.
const ROCKS: [[u8; 3]; 7] = [[196, 120, 140], [120, 110, 150], [214, 190, 120], [200, 170, 110], [150, 170, 120], [70, 70, 70], [236, 226, 170]];
const ROCK_NAMES: [&str; 7] = ["basement", "cap", "soft", "band", "vale", "coal measures", "alluvium"];

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Relief,
    Rock,
    Riches,
    Climate,
}

/// One panel of the area as the core would see it.
fn panel(f: &Flat, show: Panel) -> Image {
    let (wpx, hpx) = (f.fw * PX, f.fh * PX);
    let mut img = Image::new(wpx, hpx, [0, 0, 0]);
    let dx = f.frame.dx_m();
    let shade = |k: usize| -> f64 {
        let (i, j) = (k % f.fw, k / f.fw);
        let h = |k: usize| f.surface_m[k].max(0.0);
        let e = if i + 1 < f.fw { h(k + 1) } else { h(k) };
        let s = if j + 1 < f.fh { h(k + f.fw) } else { h(k) };
        light((e - h(k)) / dx * 3.0, (s - h(k)) / dx * 3.0)
    };
    for k in 0..f.fw * f.fh {
        let (i, j) = (k % f.fw, k / f.fw);
        let col: [u8; 3] = if f.sea[k] {
            height_colour((f.ground_m[k] as f64).min(-1.0)).map(|v| v.clamp(0.0, 255.0) as u8)
        } else if f.lake[k] != NONE {
            if f.lakes[f.lake[k] as usize].salt { SALT } else { LAKE }
        } else {
            let s = shade(k);
            match show {
                Panel::Relief => {
                    if f.ice_m[k] > 0.0 {
                        [236.0, 242.0, 250.0].map(|v: f64| (v * (0.55 + 0.45 * s).min(1.05)).clamp(0.0, 255.0) as u8)
                    } else {
                        height_colour((f.ground_m[k] as f64).max(1.0)).map(|v| (v * s).clamp(0.0, 255.0) as u8)
                    }
                }
                Panel::Rock => ROCKS.get(f.core_rock[k] as usize).copied().unwrap_or([0, 0, 0]).map(|v| (v as f64 * (0.75 + 0.25 * s)).clamp(0.0, 255.0) as u8),
                Panel::Riches => {
                    let coal = (f.riches[k][0] / 255.0).min(1.0) as f64;
                    let iron = (f.riches[k][1] / 255.0).min(1.0) as f64;
                    let base = 225.0 * (0.85 + 0.15 * s);
                    let mut c = [base, base, base * 0.96];
                    if coal > 0.0 {
                        let t = 0.45 + 0.55 * coal.sqrt();
                        c = c.map(|v| v * (1.0 - t) + 20.0 * t);
                    }
                    if iron > 0.0 {
                        let t = 0.45 + 0.55 * iron.sqrt();
                        let red = [200.0, 50.0, 30.0];
                        c = [c[0] * (1.0 - t) + red[0] * t, c[1] * (1.0 - t) + red[1] * t, c[2] * (1.0 - t) + red[2] * t];
                    }
                    c.map(|v| v.clamp(0.0, 255.0) as u8)
                }
                Panel::Climate => {
                    let c = (j / f.frame.fine) * f.frame.w + i / f.frame.fine;
                    f.koppen[c].colour().map(|v| (v as f64 * (0.8 + 0.2 * s)).clamp(0.0, 255.0) as u8)
                }
            }
        };
        for dy in 0..PX {
            for dx in 0..PX {
                img.set(i * PX + dx, j * PX + dy, col);
            }
        }
    }
    if show == Panel::Relief || show == Panel::Rock {
        // rivers, at the core's drawing width (11 Q^0.5 m, 2.75 times the
        // planet's 4 Q^0.5), smallest first
        let mut segs: Vec<(f64, f64, f64, f64, f64, f32)> = Vec::new();
        for r in &f.rivers {
            for i in 1..r.x.len() {
                segs.push((r.x[i - 1] as f64, r.y[i - 1] as f64, r.x[i] as f64, r.y[i] as f64, r.q[i - 1] as f64, r.width_m[i - 1]));
            }
        }
        segs.sort_by(|a, b| a.4.total_cmp(&b.4));
        let cpx = (f.frame.fine * PX) as f64;
        let m_px = f.frame.cell_m / cpx;
        for (x0, y0, x1, y1, q, wm) in segs {
            let px = (wm as f64 * 2.75 / m_px).round().clamp(1.0, 7.0) as usize;
            let col = if show == Panel::Rock { [40, 70, 160] } else { river_colour(q) };
            img.line(x0 * cpx, y0 * cpx, x1 * cpx, y1 * cpx, px, col);
        }
    }
    img
}

/// The four panels of one seed's area, with titles and keys.
fn sheet(_w: &Worn, f: &Flat, seed: u64) -> Image {
    let panels = [(Panel::Relief, "relief, rivers and lakes"), (Panel::Rock, "the core's seven rocks"), (Panel::Riches, "coal (black) and iron (red) within 300 m"), (Panel::Climate, "koppen classes by cell")];
    let imgs: Vec<Image> = panels.iter().map(|&(p, _)| panel(f, p)).collect();
    let (pw, ph) = (imgs[0].w, imgs[0].h);
    let head = 64;
    let key = 40;
    let mut img = Image::new(2 * pw + 30, 2 * (ph + head + key) + 50, [255, 255, 255]);
    let north = if f.north.0 < 0.0 { "north to the left" } else { "north up" };
    img.text(10, 8, &format!("seed {seed}: the played area as the core would see it, 120 by 84 cells of 2 km, nodes of 500 m, {north}"), 3, [0, 0, 0]);
    img.text(10, 32, &format!("area at {:.1},{:.1}. 8 pixels a cell, as the core's land_picture", f.area.lat.to_degrees(), f.area.lon.to_degrees()), 2, [60, 60, 60]);
    for (n, im) in imgs.iter().enumerate() {
        let (x, y) = ((n % 2) * (pw + 10) + 10, 50 + (n / 2) * (ph + head + key));
        img.text(x, y + 30, panels[n].1, 3, [0, 0, 0]);
        img.blit(im, x, y + head);
        // a key under the panel
        let ky = y + head + ph + 8;
        match panels[n].0 {
            Panel::Rock => {
                let mut kx = x;
                for (i, c) in ROCKS.iter().enumerate() {
                    img.rect(kx as isize, ky as isize, 18, 18, *c);
                    img.text(kx + 22, ky + 3, ROCK_NAMES[i], 2, [0, 0, 0]);
                    kx += 22 + ROCK_NAMES[i].len() * 8 + 18;
                }
            }
            Panel::Climate => {
                let mut seen: Vec<isostate_globe::Koppen> = Vec::new();
                let ground = f.cell_ground();
                for (c, &k) in f.koppen.iter().enumerate() {
                    let land = ground[c].1 >= 0.5;
                    if land && !seen.contains(&k) {
                        seen.push(k);
                    }
                }
                seen.sort_by_key(|k| *k as u8);
                let mut kx = x;
                for k in seen {
                    img.rect(kx as isize, ky as isize, 18, 18, k.colour());
                    img.text(kx + 22, ky + 3, k.name(), 2, [0, 0, 0]);
                    kx += 22 + k.name().len() * 8 + 14;
                }
            }
            _ => {}
        }
    }
    img
}
