//! The played area handed over (stages 5a and 5a2): checks and pictures.
//!
//!     cargo run --profile work -p isostate-globe --example flat -- --seeds 1-8 --out DIR
//!
//! makes each planet, wears it, finds its played area on the worn land
//! (`flat::played`; and, to say how far it moved, on the planet before the
//! wear, as stage 5a did), lays the area flat onto the hand-over's frame north
//! up (`flat::hand_over`, `Frame::CORE_GLOBE`; `--frame core` for the core's
//! landscape frame, the area turned) and prints a line a seed (what was
//! lowered and raised, how far the area moved, the frontier's land) and then,
//! unless `--quiet`, a block a seed: the time of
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
//! seven rocks, coal and iron within 300 m, and the cells' Köppen classes;
//! rivers from `--river-q` m³/s (0.3, the core's least stream; 2 is the
//! planet's), and the frontier: a dark band where the edge is land, a green
//! mark where water runs in and a red one where it runs out.
//!
//! Other options: `--n N` (the plates' grid), `--fine N` (`wear.n_fine`),
//! `--set name=value,...` as `globe` takes them, `--quiet` (the line a seed
//! only), `--compare-cuts` (stage 5a's cuts and 5a2's side by side),
//! `--ground nearest` (stage 5a2's ground, the cell under each node's middle;
//! the default is 5a3's, read smoothly), `--nodes N` (nodes to a cell's
//! side: 4, the core's 500 m, or 5, 400 m), `--compare-ground` (5a2's ground
//! and 5a3's side by side on one area, with the speckle, the cuts, the plugs
//! and the lakes, and each lake that moved or came apart; with
//! `--compare-nodes N` a third row, smooth on N nodes to a cell's side),
//! `--zoom X0,Y0,X1,Y1` or `--zoom auto` (with `--out`: those cells, or 36
//! about 5a2's deepest cut, close up at 4 pixels a node, by 5a2's ground and
//! by these rules, nodes lowered tinted red and raised blue,
//! `zoom-NN-before.png` and `-after.png`), and
//! `--atlas NAME` (with `--out`: every seed's relief and rivers on one sheet).
//! `FLAT_DEBUG` set in the environment prints, for each lake that moved, the
//! nodes between it and its planet's outlet.

use std::path::PathBuf;
use std::time::Instant;

use isostate_globe::m;
use isostate_globe::area;
use isostate_globe::flat::{self, Cuts, Flat, Frame, Ground, RiverEnd, Rules, abc};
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
    let mut frame = if opt("--frame").as_deref() == Some("core") { Frame::CORE } else { Frame::CORE_GLOBE };
    if let Some(v) = opt("--nodes") {
        // nodes to a cell's side: 4 (500 m, the core's), 5 (400 m)
        frame.fine = v.parse().unwrap();
    }
    let rules = if opt("--ground").as_deref() == Some("nearest") { Rules::STAGE_5A2 } else { Rules::DEFAULT };
    let compare_ground = has("--compare-ground");
    let compare_cuts = has("--compare-cuts");
    let river_q: f32 = opt("--river-q").map_or(0.3, |v| v.parse().unwrap());
    let zoom = opt("--zoom");
    let atlas = opt("--atlas");
    let mut atlas_panels: Vec<(u64, Image)> = Vec::new();
    {
        println!("seed | lowered | raised | speckle: gentle rms m, share over 1 m; land rms m, share over 1 m | area moved | edge land | hand-over s, one thread s | faults | land flat, planet | coast km flat, planet | coal flat/planet, iron flat/planet | lost cells | rivers within 10%, 25%, follow | lakes flat, planet, moved | promised A B C % | flat A B C %");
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
        // the area the search finds on the planet before the wear (stage 5a's),
        // and on the worn land (`flat::played`, the game's)
        let before = area::best(&p.climate, &hf, lapse, flat::AREA_NS_KM, flat::AREA_EW_KM);
        let t = Instant::now();
        let Some((ar, promised)) = flat::played(&p, &w) else {
            println!("seed {seed}: no played area");
            continue;
        };
        let ts = t.elapsed().as_secs_f64();
        let moved_km = before.as_ref().map_or(f64::NAN, |(b, _)| isostate_globe::grid::angle(isostate_globe::grid::from_lat_lon(b.lat, b.lon), isostate_globe::grid::from_lat_lon(ar.lat, ar.lon)) * ar.radius_km);
        if compare_cuts {
            compare(&p, &w, &ar, &frame, seed);
        }
        if compare_ground {
            compare_grounds(&p, &w, &ar, &frame, seed, opt("--compare-nodes").map(|v| v.parse().unwrap()));
        }
        let t = Instant::now();
        let f = flat::hand_over_by(&p, &w, &ar, &frame, rules);
        let th = t.elapsed().as_secs_f64();
        let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap();
        let t = Instant::now();
        let f1 = one.install(|| flat::hand_over_by(&p, &w, &ar, &frame, rules));
        let t1 = t.elapsed().as_secs_f64();
        assert_eq!(f.fingerprint(), f1.fingerprint(), "seed {seed}: one thread and all differ");
        drop(f1);
        let bad = f.faults();
        let k = flat::kept(&w, &f);
        let h = k.holds.clone().unwrap();
        let (pa, pb, pc) = abc(&promised);
        let (fa, fb, fc) = abc(&h);
        let ratio = |r: usize| if k.riches[r].1 > 0.0 { k.riches[r].0 / k.riches[r].1 } else { f64::NAN };
        {
            let all: Vec<f32> = f.cut_m.iter().zip(&f.reread_m).map(|(a, b)| a + b).collect();
            let (l0, l1, l2) = spread(&all);
            let (u0, u1, u2) = spread(&f.raised_m.iter().map(|&v| if v > 0.01 { v } else { 0.0 }).collect::<Vec<f32>>());
            let sp = f.speckle(&w, RELIEF_M, OFF_M);
            print!(
                "{seed} | lowered {l0}, over 50 m {l1}, most {l2:.1} | raised {u0}, over 50 m {u1}, most {u2:.1} | speckle {:.2}, {:.3}; {:.2}, {:.3} | area moved {moved_km:.0} km | edge land {:.3} | ",
                sp.gentle_rms_m,
                sp.gentle_off,
                sp.land_rms_m,
                sp.land_off,
                f.frontier.land_share()
            );
            let (pa, pb, pc, fa, fb, fc) = (pa * 100.0, pb * 100.0, pc * 100.0, fa * 100.0, fb * 100.0, fc * 100.0);
            println!(
                "{th:.2}, {t1:.2} | {} | {:.3}, {:.3} | {:.0}, {:.0} | {:.4}, {:.4} | {} of {} | {:.3}, {:.3}, {:.3} | {}, {}, {} | {:.1} {:.1} {:.1} | {:.1} {:.1} {:.1}",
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
        }
        if !quiet {
            println!("seed {seed}: planet {tm:.1} s, wear {tw:.1} s; area at {:.1},{:.1} (lat, lon), north {:?}", ar.lat.to_degrees(), ar.lon.to_degrees(), f.north);
            if let Some((b, bh)) = &before {
                let (ba, bb, bc) = abc(bh);
                println!("  area chosen on the worn land in {ts:.1} s, {moved_km:.0} km from the one chosen before the wear (at {:.1},{:.1}, promising A {ba:.3}, B {bb:.3}, C {bc:.3})", b.lat.to_degrees(), b.lon.to_degrees());
            }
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
                    let seg = m::hypot((r.x[i] - r.x[i - 1]) as f64, (r.y[i] - r.y[i - 1]) as f64) * step_km;
                    all_km += seg;
                    let (lo, hi) = (i.saturating_sub(2), (i + 2).min(m - 1));
                    let mut len = 0.0;
                    for j in lo + 1..=hi {
                        len += m::hypot((r.x[j] - r.x[j - 1]) as f64, (r.y[j] - r.y[j - 1]) as f64) * step_km * 1000.0;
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
            lake_report(&w, &f);
            let bytes = flat_bytes(&f);
            println!("  the Flat holds {:.1} MB ({} by {} nodes of {:.0} m)", bytes as f64 / 1e6, f.fw, f.fh, f.frame.dx_m());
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
        let rivers = f.rivers_at(river_q, &p.settings.wear);
        if !quiet {
            let fr = &f.frontier;
            let big = |v: &[flat::Crossing]| (v.iter().filter(|c| c.q >= 0.3).count(), v.iter().filter(|c| c.river.is_some()).count(), v.iter().map(|c| c.q as f64).sum::<f64>(), v.iter().map(|c| c.q).fold(0.0, f32::max));
            let (i0, i1, i2, i3) = big(&fr.inflow);
            let (o0, o1, o2, o3) = big(&fr.outflow);
            println!(
                "  the frontier: {} nodes, land {:.3}, lake {}; water in at {} nodes ({i0} of 0.3 m3/s or more, {i1} on a river line), {i2:.1} m3/s, the most {i3:.1}; out at {} nodes ({o0} of 0.3 or more, {o1} on a river line), {o2:.1} m3/s, the most {o3:.1}",
                fr.nodes.len(),
                fr.land_share(),
                fr.kind.iter().filter(|&&k| k == flat::EDGE_LAKE).count(),
                fr.inflow.len(),
                fr.outflow.len()
            );
            println!("  river lines from {river_q} m3/s: {}", rivers.len());
        }
        if let Some(o) = &out
            && pictures.as_ref().is_none_or(|v| v.contains(&seed))
        {
            sheet(&f, &rivers, river_q, seed).save(&o.join(format!("flat-{seed:02}.png"))).unwrap();
            if let Some(z) = &zoom {
                // a close view, 4 pixels a node, by stage 5a's cuts and by these:
                // nodes lowered 10 m or more tinted red, raised 10 m or more blue
                let before = flat::hand_over_by(&p, &w, &ar, &frame, Rules::STAGE_5A2);
                let (x0, y0, x1, y1) = if z == "auto" {
                    // 36 cells square about stage 5a's deepest cut
                    let k = (0..before.cut_m.len()).max_by(|&a, &b| before.cut_m[a].total_cmp(&before.cut_m[b])).unwrap();
                    let (ci, cj) = (k % before.fw / frame.fine, k / before.fw / frame.fine);
                    let (x0, y0) = (ci.saturating_sub(18).min(frame.w - 36), cj.saturating_sub(18).min(frame.h - 36));
                    (x0, y0, x0 + 36, y0 + 36)
                } else {
                    let n: Vec<usize> = z.split(',').map(|x| x.parse().unwrap()).collect();
                    (n[0], n[1], n[2], n[3])
                };
                println!("  close view: cells {x0}-{x1} across, {y0}-{y1} down");
                for (name, ff) in [("before", &before), ("after", &f)] {
                    let rv = ff.rivers_at(river_q, &p.settings.wear);
                    let im = panel(ff, Panel::Relief, &rv, 4);
                    let s = 4 * frame.fine;
                    let mut c = Image::new((x1 - x0) * s, (y1 - y0) * s + 30, [255, 255, 255]);
                    for y in 0..(y1 - y0) * s {
                        for x in 0..(x1 - x0) * s {
                            let (px, py) = (x0 * s + x, y0 * s + y);
                            let k = (py / 4) * ff.fw + px / 4;
                            let mut col = im.get(px, py).map(|v| v as f64);
                            let low = (ff.cut_m[k] + ff.reread_m[k]) as f64;
                            let up = ff.raised_m[k] as f64;
                            for (m, tint) in [(low, [230.0, 30.0, 30.0]), (up, [30.0, 60.0, 230.0])] {
                                if m >= 10.0 {
                                    let t = 0.35 + 0.6 * (m / 200.0).min(1.0);
                                    col = [col[0] * (1.0 - t) + tint[0] * t, col[1] * (1.0 - t) + tint[1] * t, col[2] * (1.0 - t) + tint[2] * t];
                                }
                            }
                            c.set(x, y + 30, col.map(|v| v.clamp(0.0, 255.0) as u8));
                        }
                    }
                    let cuts = if name == "before" { "5a2: nearest cell" } else { "5a3: smooth" };
                    c.text(6, 6, &format!("seed {seed}, cells {x0}-{x1}, {y0}-{y1}, {cuts}; red lowered, blue raised"), 2, [0, 0, 0]);
                    c.save(&o.join(format!("zoom-{seed:02}-{name}.png"))).unwrap();
                }
            }
        }
        // the atlas takes every seed run, not only those with full pictures
        if out.is_some() && atlas.is_some() {
            atlas_panels.push((seed, panel(&f, Panel::Relief, &rivers, 1)));
        }
    }
    if let (Some(o), Some(name)) = (&out, &atlas) {
        if atlas_panels.is_empty() {
            return;
        }
        let (pw, ph) = (atlas_panels[0].1.w, atlas_panels[0].1.h);
        let cols = 4;
        let rows = atlas_panels.len().div_ceil(cols);
        let mut img = Image::new(cols * (pw + 12) + 12, rows * (ph + 30) + 40, [255, 255, 255]);
        img.text(12, 8, &format!("the played areas, north up, {} by {} km, relief and rivers from {river_q} m3/s, the frontier dark", frame.w_km(), frame.h_km()), 2, [0, 0, 0]);
        for (i, (seed, im)) in atlas_panels.iter().enumerate() {
            let (x, y) = (12 + (i % cols) * (pw + 12), 40 + (i / cols) * (ph + 30));
            img.text(x, y, &format!("seed {seed}"), 2, [0, 0, 0]);
            img.blit(im, x, y + 20);
        }
        img.save(&o.join(name)).unwrap();
    }
}

/// How many of a field's nodes are above 0, above 50 m, and the most.
fn spread(v: &[f32]) -> (usize, usize, f32) {
    let on: Vec<f32> = v.iter().copied().filter(|&x| x > 0.0).collect();
    (on.len(), on.iter().filter(|&&x| x > 50.0).count(), on.iter().copied().fold(0.0, f32::max))
}

/// The rules for cutting the planet's ways in, side by side on one area.
fn compare(p: &isostate_globe::Planet, w: &Worn, ar: &area::Area, frame: &Frame, seed: u64) {
    let rules = [
        ("5a: the line", Cuts::STAGE_5A),
        ("the chain, any depth", Cuts { reread: false, deepest_m: f64::INFINITY, ..Cuts::DEFAULT }),
        ("the chain, read again, any depth", Cuts { reread: true, deepest_m: f64::INFINITY, ..Cuts::DEFAULT }),
        ("the chain, 50 m at most", Cuts { reread: false, ..Cuts::DEFAULT }),
        ("the chain, read again, 50 m at most (5a2)", Cuts::DEFAULT),
    ];
    println!("seed {seed}: rule | s | faults | cut nodes, over 50 m, deepest | read again, over 50 m, most | lowered in all, over 50 m, most | raised, most | rivers within 10%, follow");
    for (name, c) in rules {
        let t = Instant::now();
        let f = flat::hand_over_with(p, w, ar, frame, c);
        let s = t.elapsed().as_secs_f64();
        let k = flat::kept(w, &f);
        let all: Vec<f32> = f.cut_m.iter().zip(&f.reread_m).map(|(a, b)| a + b).collect();
        let (c0, c1, c2) = spread(&f.cut_m);
        let (r0, r1, r2) = spread(&f.reread_m);
        let (a0, a1, a2) = spread(&all);
        println!(
            "  {name} | {s:.2} | {} | {c0}, {c1}, {c2:.0} | {r0}, {r1}, {r2:.0} | {a0}, {a1}, {a2:.0} | {}, {:.1} | {:.3}, {:.3}",
            f.faults().len(),
            f.raised.0,
            f.raised.1,
            k.rivers.1,
            k.follows
        );
        // the deepest: how the planet stands about the cell under the node's middle
        let mut deep: Vec<(f32, usize)> = all.iter().enumerate().filter(|v| *v.1 > 50.0).map(|(i, &v)| (v, i)).collect();
        deep.sort_by(|a, b| b.0.total_cmp(&a.0));
        for &(v, kk) in deep.iter().take(3) {
            let dx = f.frame.dx_m() / 1000.0;
            let a = w.grid.cell_of(f.point(((kk % f.fw) as f64 + 0.5) * dx, ((kk / f.fw) as f64 + 0.5) * dx));
            let s = w.water.surface[a];
            let low = w.grid.neighbours(a).all().iter().map(|&d| w.water.surface[d as usize]).fold(f64::INFINITY, f64::min);
            println!("    node ({}, {}) lowered {v:.0} m: its cell's water {s:.0} m, the lowest of its eight neighbours' {low:.0} m (a fall of {:.0} m in one cell)", kk % f.fw, kk / f.fw, s - low);
        }
        for (nodes, most, bbox, edge) in raised_pieces(w, &f).iter().take(2) {
            println!("    raised: a piece of {nodes} nodes, up to {most:.1} m, nodes {bbox:?}{}", if *edge { ", at the frame's edge" } else { "" });
        }
    }
}

/// The pieces of dry land the hand-over raised above the planet's water
/// surface, the largest first: nodes, the most raised, m, the box they lie
/// in, and whether it touches the frame's edge.
fn raised_pieces(w: &Worn, f: &Flat) -> Vec<(usize, f64, (usize, usize, usize, usize), bool)> {
    let n = f.fw * f.fh;
    let _ = w;
    let up: Vec<f64> = f.raised_m.iter().map(|&v| v as f64).collect();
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

/// The speckle's gentle land: where the planet's water surface spans less
/// than 20 m over a cell and its eight neighbours; and a node "off" when it
/// stands more than 1 m off its four side neighbours' mean.
const RELIEF_M: f64 = 20.0;
const OFF_M: f64 = 1.0;

/// The two rules for the ground, 5a2's nearest cell and 5a3's smooth reading,
/// side by side on one area.
fn compare_grounds(p: &isostate_globe::Planet, w: &Worn, ar: &area::Area, frame: &Frame, seed: u64, nodes: Option<usize>) {
    println!("seed {seed}: ground | s | faults | speckle gentle rms m, off, nodes, the planet's own rms m; land rms m, off | lowered (cut), over 50 m, most | raised, over 50 m, most, largest piece | lakes flat, planet, moved, most m | lost | coal, iron | rivers within 10%, follow | MB");
    let mut rows = vec![("nearest (5a2)".to_string(), Ground::Nearest, *frame), ("smooth (5a3)".to_string(), Ground::Smooth, *frame)];
    if let Some(n) = nodes {
        rows.push((format!("smooth, {n} nodes a cell"), Ground::Smooth, Frame { fine: n, ..*frame }));
    }
    for (name, ground, frame) in rows {
        let t = Instant::now();
        let f = flat::hand_over_by(p, w, ar, &frame, Rules { ground, cuts: Cuts::DEFAULT });
        let s = t.elapsed().as_secs_f64();
        let k = flat::kept(w, &f);
        let sp = f.speckle(w, RELIEF_M, OFF_M);
        let all: Vec<f32> = f.cut_m.iter().zip(&f.reread_m).map(|(a, b)| a + b).collect();
        let (a0, a1, a2) = spread(&all);
        let (c0, _, _) = spread(&f.cut_m);
        let (u0, u1, u2) = spread(&f.raised_m.iter().map(|&v| if v > 0.01 { v } else { 0.0 }).collect::<Vec<f32>>());
        let pieces = raised_pieces(w, &f);
        let big = pieces.iter().map(|v| v.0).max().unwrap_or(0);
        let ratio = |r: usize| if k.riches[r].1 > 0.0 { k.riches[r].0 / k.riches[r].1 } else { f64::NAN };
        println!(
            "  {name} | {s:.2} | {} | {:.2}, {:.3}, {}, {:.2}; {:.2}, {:.3} | {a0} ({c0}), {a1}, {a2:.0} | {u0}, {u1}, {u2:.0}, {big} | {}, {}, {}, {:.2}, joined {} | {} | {:.4}, {:.4} | {:.3}, {:.3} | {:.1}",
            f.faults().len(),
            sp.gentle_rms_m,
            sp.gentle_off,
            sp.gentle,
            sp.planet_rms_m,
            sp.land_rms_m,
            sp.land_off,
            k.lakes.0,
            k.lakes.1,
            k.lakes.2,
            k.lakes.3,
            f.joined,
            k.lost.0,
            ratio(0),
            ratio(1),
            k.rivers.1,
            k.follows,
            flat_bytes(&f) as f64 / 1e6
        );
        if ground == Ground::Smooth {
            lake_report(w, &f);
        }
    }
}

/// The lakes that moved or came apart: each flat lake whose level is not the
/// planet's, and each planet lake laid as more than one piece, with what
/// stands about its outlet.
fn lake_report(w: &Worn, f: &Flat) {
    let wt = &w.water;
    // the planet's lakes in the frame that no node holds, and their cells
    let mut absent: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
    for c in 0..wt.lake.len() {
        let gl = wt.lake[c];
        if gl != NONE && !w.sea[c] && f.holds_point(w.grid.centre(c)) && !f.lakes.iter().any(|l| l.globe == gl) {
            *absent.entry(gl).or_default() += 1;
        }
    }
    for (gl, cells) in &absent {
        println!("    the planet's lake {gl}: {cells} cells in the frame, held by no node (level {:.2} m)", wt.lakes[*gl as usize].level_m);
    }
    for (i, l) in f.lakes.iter().enumerate() {
        let gk = &wt.lakes[l.globe as usize];
        let pieces = f.lakes.iter().filter(|o| o.globe == l.globe).count();
        let moved = (l.level_m - l.globe_level_m).abs();
        if moved <= 0.01 && pieces == 1 {
            continue;
        }
        let nodes = f.lake.iter().filter(|&&v| v == i as u32).count();
        // the planet's cells of this lake, and how many some node is read at
        let cells: Vec<usize> = (0..wt.lake.len()).filter(|&c| wt.lake[c] == l.globe && f.holds_point(w.grid.centre(c))).collect();
        let held = cells.iter().filter(|&&c| f.cell.contains(&(c as u32))).count();
        let out = gk.outlet;
        let out_held = out != NONE && f.cell.contains(&out);
        let out_in = out != NONE && f.holds_point(w.grid.centre(out as usize));
        println!(
            "    lake {i} (planet's {}): level {:.2} m flat, {:.2} planet ({:+.2}), planet's rim {:.2}, flat rim {:.2}; {} nodes, {:.2} km2 flat, {:.2} km2 planet, {} of its {} cells in the frame held; {} pieces; outlet {}: planet's {}{}{}, its water {:.2} m; flat outlet node {}",
            l.globe,
            l.level_m,
            l.globe_level_m,
            l.level_m - l.globe_level_m,
            gk.rim_m,
            l.rim_m,
            nodes,
            l.area_km2,
            gk.area_km2,
            held,
            cells.len(),
            pieces,
            if gk.outlet == NONE { "closed" } else { "open" },
            out,
            if out_in { ", in the frame" } else { ", outside the frame" },
            if out_held { ", held by a node" } else { ", held by no node" },
            if out != NONE { wt.surface[out as usize] } else { f64::NAN },
            if l.outlet == NONE { "none".to_string() } else { format!("{} ({}, {}) at {:.2} m", l.outlet, l.outlet as usize % f.fw, l.outlet as usize / f.fw, f.surface_m[l.outlet as usize]) }
        );
        // the planet's way out: from the lake's cells to the outlet and on
        let rcvs: Vec<String> = cells.iter().take(4).map(|&c| format!("{c}->{}", wt.rcv[c] as i64)).collect();
        let mut chain = Vec::new();
        let mut c = out;
        for _ in 0..6 {
            if c == NONE {
                break;
            }
            let cu = c as usize;
            let nodes: Vec<usize> = (0..f.cell.len()).filter(|&k| f.cell[k] == c).collect();
            let zs: Vec<String> = nodes.iter().take(4).map(|&k| format!("{:.2}{}", f.surface_m[k], if f.cut_m[k] > 0.0 || f.reread_m[k] > 0.0 { "*" } else { "" })).collect();
            chain.push(format!("{c} ({:.2} m{}, nodes [{}])", wt.surface[cu], if w.sea[cu] { ", sea" } else { "" }, zs.join(" ")));
            if w.sea[cu] {
                break;
            }
            c = wt.rcv[cu];
        }
        println!("      lake cells {}; way out {}", rcvs.join(" "), chain.join(" -> "));
        if std::env::var("FLAT_DEBUG").is_ok() && out != NONE {
            // the nodes between the lake and its planet's outlet
            let lk: Vec<usize> = (0..f.lake.len()).filter(|&k| f.lake[k] == i as u32).collect();
            let on: Vec<usize> = (0..f.cell.len()).filter(|&k| f.cell[k] == out).collect();
            let d = |a: usize, b: usize| (a % f.fw).abs_diff(b % f.fw).max((a / f.fw).abs_diff(b / f.fw));
            let best = lk.iter().flat_map(|&a| on.iter().map(move |&b| (d(a, b), a, b))).min();
            if let Some((dist, a, b)) = best {
                println!("      nearest lake node {a} and outlet node {b}: {dist} nodes apart");
                let (ci, cj) = ((a % f.fw + b % f.fw) / 2, (a / f.fw + b / f.fw) / 2);
                for j in cj.saturating_sub(3)..=(cj + 3).min(f.fh - 1) {
                    let row: Vec<String> = (ci.saturating_sub(3)..=(ci + 3).min(f.fw - 1))
                        .map(|ii| {
                            let k = j * f.fw + ii;
                            let tag = if f.lake[k] == i as u32 { "L" } else if f.cell[k] == out { "O" } else if f.sea[k] { "S" } else { "." };
                            format!("{tag}{:7.2}", f.surface_m[k])
                        })
                        .collect();
                    println!("        {}", row.join(" "));
                }
            }
        }
    }
}

/// The bytes a `Flat` holds, roughly: its arrays by node and by cell.
fn flat_bytes(f: &Flat) -> usize {
    let n = f.fw * f.fh;
    // by node: cell 4, sea 1, ground, ice, laid 12, rock 2, riches 36, rcv 4,
    // end 1, order 4, surface 8, q and area 8, lake 4, cut, raised, reread 12
    let node = 4 + 1 + 12 + 2 + 36 + 4 + 1 + 4 + 8 + 8 + 4 + 12;
    let cells = f.frame.w * f.frame.h * (3 * 48 + 1);
    let rivers: usize = f.rivers.iter().map(|r| r.x.len() * 24).sum();
    n * node + cells + rivers + f.globe_cells.len() * 13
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
    let t = ((m::log10(q) - 0.3) / 2.7).clamp(0.0, 1.0);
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

/// A Köppen class's colour: the usual (Beck and others 2018), but savanna
/// (Aw), which is near alike the continental Dfb there, in violet.
fn koppen_colour(k: isostate_globe::Koppen) -> [u8; 3] {
    if k == isostate_globe::Koppen::Aw { [120, 60, 200] } else { k.colour() }
}

/// The frontier's colour on land: the wilderness the game does not enter.
const FRONTIER: [u8; 3] = [96, 72, 52];

/// One panel of the area as the core would see it, its rivers `rivers`, at
/// `px` pixels a node.
fn panel(f: &Flat, show: Panel, rivers: &[flat::River], px: usize) -> Image {
    let (wpx, hpx) = (f.fw * px, f.fh * px);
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
                    koppen_colour(f.koppen[c]).map(|v| (v as f64 * (0.8 + 0.2 * s)).clamp(0.0, 255.0) as u8)
                }
            }
        };
        for dy in 0..px {
            for dx in 0..px {
                img.set(i * px + dx, j * px + dy, col);
            }
        }
    }
    if show == Panel::Relief || show == Panel::Rock {
        // rivers, at the core's drawing width (11 Q^0.5 m, 2.75 times the
        // planet's 4 Q^0.5), smallest first
        let mut segs: Vec<(f64, f64, f64, f64, f64, f32)> = Vec::new();
        for r in rivers {
            for i in 1..r.x.len() {
                segs.push((r.x[i - 1] as f64, r.y[i - 1] as f64, r.x[i] as f64, r.y[i] as f64, r.q[i - 1] as f64, r.width_m[i - 1]));
            }
        }
        segs.sort_by(|a, b| a.4.total_cmp(&b.4));
        let cpx = (f.frame.fine * px) as f64;
        let m_px = f.frame.cell_m / cpx;
        for (x0, y0, x1, y1, q, wm) in segs {
            let wpx = (wm as f64 * 2.75 / m_px).round().clamp(1.0, 7.0 * px as f64 / PX as f64) as usize;
            let col = if show == Panel::Rock { [40, 70, 160] } else { river_colour(q) };
            img.line(x0 * cpx, y0 * cpx, x1 * cpx, y1 * cpx, wpx, col);
        }
    }
    frontier(f, &mut img, px);
    img
}

/// The frontier drawn over a panel: a dark band along the edge where it is
/// land, and a mark where water runs in (green) or out (red), sized by what it
/// carries; only what carries 0.3 m³/s or more, the core's least stream.
fn frontier(f: &Flat, img: &mut Image, px: usize) {
    let fr = &f.frontier;
    let band = (2 * px).max(2);
    for (e, &k) in fr.nodes.iter().enumerate() {
        if fr.kind[e] != flat::EDGE_LAND {
            continue;
        }
        let (i, j) = (k as usize % f.fw, k as usize / f.fw);
        // the band lies along the edge the node is on, dashed every 4 nodes
        if (i + j) / 4 % 2 == 1 {
            continue;
        }
        let (x0, y0) = (i * px, j * px);
        for dy in 0..px {
            for dx in 0..px {
                let (x, y) = (x0 + dx, y0 + dy);
                for t in 0..band {
                    let (xx, yy) = if j == 0 { (x, t) } else if j + 1 == f.fh { (x, img.h - 1 - t) } else if i == 0 { (t, y) } else { (img.w - 1 - t, y) };
                    img.set(xx.min(img.w - 1), yy.min(img.h - 1), FRONTIER);
                }
            }
        }
    }
    let mark = |img: &mut Image, c: &flat::Crossing, col: [u8; 3]| {
        if c.q < 0.3 {
            return;
        }
        let e = fr.nodes[c.edge as usize] as usize;
        let (i, j) = (e % f.fw, e / f.fw);
        let s = ((3.0 + 3.0 * m::log10(c.q as f64).max(0.0)) * px as f64) as usize;
        let (cx, cy) = (i * px + px / 2, j * px + px / 2);
        img.rect(cx as isize - s as isize / 2, cy as isize - s as isize / 2, s, s, [255, 255, 255]);
        img.rect(cx as isize - s as isize / 2 + 1, cy as isize - s as isize / 2 + 1, s.saturating_sub(2), s.saturating_sub(2), col);
    };
    for c in &fr.inflow {
        mark(img, c, [40, 160, 70]);
    }
    for c in &fr.outflow {
        mark(img, c, [200, 50, 40]);
    }
}

/// The four panels of one seed's area, with titles and keys.
fn sheet(f: &Flat, rivers: &[flat::River], river_q: f32, seed: u64) -> Image {
    let panels = [(Panel::Relief, "relief, rivers and lakes"), (Panel::Rock, "the core's seven rocks"), (Panel::Riches, "coal (black) and iron (red) within 300 m"), (Panel::Climate, "koppen classes by cell")];
    let imgs: Vec<Image> = panels.iter().map(|&(p, _)| panel(f, p, rivers, PX)).collect();
    let (pw, ph) = (imgs[0].w, imgs[0].h);
    let head = 64;
    let key = 40;
    let mut img = Image::new(2 * pw + 30, 2 * (ph + head + key) + 50, [255, 255, 255]);
    let north = if f.north.0 < 0.0 { "north to the left" } else { "north up" };
    img.text(10, 8, &format!("seed {seed}: the played area as the core would see it, {} by {} cells of 2 km, {north}", f.frame.w, f.frame.h), 3, [0, 0, 0]);
    img.text(10, 32, &format!("area at {:.1},{:.1}. 8 pixels a cell. rivers from {river_q} m3/s", f.area.lat.to_degrees(), f.area.lon.to_degrees()), 2, [60, 60, 60]);
    for (n, im) in imgs.iter().enumerate() {
        let (x, y) = ((n % 2) * (pw + 10) + 10, 50 + (n / 2) * (ph + head + key));
        img.text(x, y + 30, panels[n].1, 3, [0, 0, 0]);
        img.blit(im, x, y + head);
        // a key under the panel
        let ky = y + head + ph + 8;
        match panels[n].0 {
            Panel::Relief => {
                img.rect(x as isize, ky as isize, 18, 18, FRONTIER);
                img.text(x + 22, ky + 3, "frontier", 2, [0, 0, 0]);
                img.rect(x as isize + 110, ky as isize, 18, 18, [40, 160, 70]);
                img.text(x + 132, ky + 3, "water in", 2, [0, 0, 0]);
                img.rect(x as isize + 220, ky as isize, 18, 18, [200, 50, 40]);
                img.text(x + 242, ky + 3, "water out", 2, [0, 0, 0]);
            }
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
                    img.rect(kx as isize, ky as isize, 18, 18, koppen_colour(k));
                    img.text(kx + 22, ky + 3, k.name(), 2, [0, 0, 0]);
                    kx += 22 + k.name().len() * 8 + 14;
                }
            }
            _ => {}
        }
    }
    img
}
