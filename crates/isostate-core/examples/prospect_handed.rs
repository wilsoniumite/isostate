//! Prospecting's stage 1 (docs/designs/prospecting.md, "S1. The depth handed
//! over"): what the globe hands the core of each node's deposit, read back
//! from the world as the game makes it (`Landform::deposits`). No rule reads
//! it yet.
//!
//!     cargo run --profile work -p isostate-core --example prospect_handed -- [PLANETS] [--island SEEDS] [--pictures DIR] [--hash]
//!
//! PLANETS as `sweep --seeds` takes them (`1-8`, `gate`); `none` for none.
//! `--island SEEDS` adds the tests' frozen island (`1-8` when not given;
//! `none` for none). Planets are read from the kept planets as a game reads
//! them, so a kept planet takes a second and one not kept a minute or more.
//!
//! For each land it prints a hash of `World::coal` and of `World::ore`, to
//! the bit, so that the fields can be held against another build's (`--hash`
//! prints those alone, which any build since the globe can print). Then, for
//! coal and for ore, read from the deposits alone (`prospect::shares`):
//! - the squares holding any, and the share of the field that shows at the
//!   surface against the share concealed;
//! - the share by the depth to its node's top, 0-50, 50-150 and 150-300 m;
//! - the mean share of a square's dry nodes that hold workable deposit;
//! - the bodies, workable nodes joined at their sides or corners: their
//!   count and the largest, km²;
//! - the check that the deposits are the fields': the largest difference
//!   between a square's field and the mean of its dry nodes' grades, floored
//!   and capped as the field is.
//!
//! On a planet it also reads the concealed share with stage 0's own weights
//! (`examples/prospect_hidden.rs`: each node weighs its share of its square's
//! field over the nodes the planet calls dry, not the economy), which is the
//! number stage 0's table printed, to be set against it.
#![allow(non_snake_case)]
use isostate_core::island::Island;
use isostate_core::landcells::Landform;
use isostate_core::params::{default_params, test_island};
use isostate_core::prospect::{self, Deposit, Deposits, Shares};
use isostate_core::world::World;
use isostate_globe::picture::Image;

fn fnv(v: &[f64]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in v {
        for b in x.to_bits().to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    }
    h
}

fn pc(v: f64) -> String {
    if v.is_nan() { "-".to_string() } else { format!("{:.1}", (100.0 * v).abs()) }
}

/// Workable nodes joined at sides or corners: each body's size in nodes, largest first.
fn bodies(ds: &Deposits, d: &Deposit) -> Vec<usize> {
    let (fw, fh) = (ds.fw, ds.fh);
    let mut seen = vec![false; fw * fh];
    let mut out = Vec::new();
    for s in 0..fw * fh {
        if seen[s] || !d.holds(s) {
            continue;
        }
        seen[s] = true;
        let (mut stack, mut n) = (vec![s], 0);
        while let Some(k) = stack.pop() {
            n += 1;
            let (x, y) = ((k % fw) as isize, (k / fw) as isize);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < fw as isize && ny < fh as isize {
                        let j = ny as usize * fw + nx as usize;
                        if !seen[j] && d.holds(j) {
                            seen[j] = true;
                            stack.push(j);
                        }
                    }
                }
            }
        }
        out.push(n);
    }
    out.sort_unstable_by(|a, b| b.cmp(a));
    out
}

/// A node the economy may hold deposit on: dry (not sea, not under a lake) on a land square.
fn dry(w: &World, lf: &Landform, k: usize) -> bool {
    let c = (k / lf.fw / lf.fine) * w.W + (k % lf.fw) / lf.fine;
    w.land[c] && lf.lake_id[k] == 0 && lf.height[k] >= 0.0
}

/// The largest difference between a square's field and the mean of its dry nodes' grades,
/// floored and capped as the field is; and how many squares differ by more than 1e-5.
fn check(field: &[f64], w: &World, lf: &Landform, ds: &Deposits, d: &Deposit) -> (f64, usize) {
    let (mut most, mut off) = (0.0f64, 0usize);
    for c in 0..field.len() {
        let (mut sum, mut n) = (0.0f64, 0usize);
        for k in ds.nodes(c, w.W) {
            if dry(w, lf, k) {
                sum += d.grade[k] as f64;
                n += 1;
            }
        }
        let mean = if n > 0 { sum / n as f64 } else { 0.0 };
        let made = if mean > d.floor { mean.min(1.0) } else { 0.0 };
        // (a mean within a rounding of the floor may fall either side of it as the sums' order goes)
        let diff = if (mean - d.floor).abs() < 1e-6 { 0.0 } else { (made - field[c]).abs() };
        most = most.max(diff);
        off += (diff > 1e-5) as usize;
    }
    (most, off)
}

struct Row {
    name: String,
    squares: usize,
    s: Shares,
    s0: Option<f64>,
    cover: f64,
    bodies: Vec<usize>,
    node_km2: f64,
    check: (f64, usize),
}

fn row(name: &str, field: &[f64], w: &World, lf: &Landform, d: &Deposit, s0: Option<f64>) -> Row {
    let ds = &lf.deposits;
    let squares: Vec<usize> = (0..field.len()).filter(|&c| field[c] > 0.0).collect();
    let cover = squares
        .iter()
        .map(|&c| {
            let nodes: Vec<usize> = ds.nodes(c, w.W).filter(|&k| dry(w, lf, k)).collect();
            nodes.iter().filter(|&&k| d.holds(k)).count() as f64 / nodes.len().max(1) as f64
        })
        .sum::<f64>()
        / squares.len().max(1) as f64;
    let dx_km = 2.0 / lf.fine as f64;
    Row { name: name.to_string(), squares: squares.len(), s: prospect::shares(field, w.W, ds, d), s0, cover, bodies: bodies(ds, d), node_km2: dx_km * dx_km, check: check(field, w, lf, ds, d) }
}

const HEAD: &str = "| land, kind | squares | concealed, % (stage 0's weights) | top at 0-50 / 50-150 / 150-300 m, % | a square's nodes workable, mean % | bodies (largest, km²) | field against nodes: most off, squares off |\n|---|---|---|---|---|---|---|";

fn line(r: &Row) -> String {
    let s0 = r.s0.map_or(String::new(), |v| format!(" ({})", pc(v)));
    format!(
        "| {} | {} | {}{} | {} / {} / {} | {:.0} | {} ({:.0}) | {:.1e}, {} |",
        r.name,
        r.squares,
        pc(r.s.hidden),
        s0,
        pc(r.s.by_top[0]),
        pc(r.s.by_top[1]),
        pc(r.s.by_top[2]),
        100.0 * r.cover,
        r.bodies.len(),
        r.bodies.first().copied().unwrap_or(0) as f64 * r.node_km2,
        r.check.0,
        r.check.1
    )
}

/// Stage 0's concealed share of a planet's kind, from the kept area: each node weighs
/// `field[c] * riches[k] / (the riches of the square's nodes the planet calls dry)`.
fn s0_hidden(field: &[f64], W: usize, a: &isostate_core::globeland::Area, riches: &[f32], shown: &[f32]) -> f64 {
    let none = isostate_globe::wear::NONE;
    let fw = a.fw();
    let sq = |k: usize| (k / fw / a.fine) * W + (k % fw) / a.fine;
    let dry = |k: usize| !a.sea[k] && a.lake[k] == none;
    let mut sum = vec![0.0f64; field.len()];
    for k in 0..riches.len() {
        if dry(k) {
            sum[sq(k)] += riches[k] as f64;
        }
    }
    let (mut total, mut sh) = (0.0f64, 0.0f64);
    for k in 0..riches.len() {
        let c = sq(k);
        if !dry(k) || field[c] <= 0.0 || sum[c] <= 0.0 || riches[k] <= 0.0 {
            continue;
        }
        let w = field[c] * riches[k] as f64 / sum[c];
        total += w;
        sh += w * shown[k] as f64 / riches[k] as f64;
    }
    1.0 - sh / total
}

/// A map of a land's coal and ore as handed over: what shows, and what is
/// concealed by the depth to its top; squares with the field in full colour,
/// nodes holding some in squares without it faint.
fn picture(w: &World, lf: &Landform, d: &Deposit, field: &[f64], scale: usize) -> Image {
    const SEA: [u8; 3] = [168, 196, 216];
    const PAPER: [u8; 3] = [242, 237, 224];
    const SHOWN: [u8; 3] = [20, 20, 20];
    const B: [[u8; 3]; 3] = [[150, 60, 20], [222, 130, 50], [240, 200, 120]];
    let mix = |a: [u8; 3], b: [u8; 3], t: f64| [0, 1, 2].map(|i| (a[i] as f64 * (1.0 - t) + b[i] as f64 * t).round() as u8);
    let (fw, fh) = (lf.fw, lf.fh);
    let mut img = Image::new(fw * scale, fh * scale, PAPER);
    let (zmin, zmax) = (0.0f32, lf.height.iter().copied().fold(1.0f32, f32::max));
    for k in 0..fw * fh {
        let c = (k / fw / lf.fine) * w.W + (k % fw) / lf.fine;
        let col = if !dry(w, lf, k) {
            SEA
        } else {
            let t = ((lf.height[k] - zmin) / (zmax - zmin)).clamp(0.0, 1.0) as f64;
            let base = mix(if lf.is_wild(c) { [222, 218, 205] } else { PAPER }, [190, 180, 160], 0.35 * t);
            if d.grade[k] <= 0.0 {
                base
            } else {
                let col = if d.shows(k) { SHOWN } else { B[prospect::BANDS_M.iter().position(|&b| d.top_m[k] < b).unwrap_or(2)] };
                if field[c] > 0.0 { col } else { mix(col, base, 0.6) }
            }
        };
        img.rect(((k % fw) * scale) as isize, ((k / fw) * scale) as isize, scale, scale, col);
    }
    img
}

fn sheet(name: &str, w: &World, lf: &Landform, rows: [&Row; 2], path: &std::path::Path) {
    let scale = if lf.fw > 400 { 1 } else { 2 };
    let pics = [picture(w, lf, &lf.deposits.coal, &w.coal, scale), picture(w, lf, &lf.deposits.ore, &w.ore, scale)];
    let (pad, head, foot) = (12, 56, 120);
    let width = pics.iter().map(|p| p.w + pad).sum::<usize>() + pad;
    let mut img = Image::new(width, pics[0].h + head + foot, [250, 248, 240]);
    img.text(pad, 6, &format!("{name}: the deposits handed over (prospecting S1)"), 2, [30, 30, 30]);
    let mut x = pad;
    for (p, (kind, r)) in pics.iter().zip([("coal", rows[0]), ("ore", rows[1])]) {
        img.blit(p, x, head);
        img.text(x, 30, &format!("{kind}: {}% concealed, {} bodies", pc(r.s.hidden), r.bodies.len()), 2, [60, 60, 60]);
        x += p.w + pad;
    }
    let ly = head + pics[0].h + 10;
    let keys: [([u8; 3], &str); 4] = [
        ([20, 20, 20], "shows: at the rock surface, under 5 m of cover or less"),
        ([150, 60, 20], "concealed, its top 0-50 m down"),
        ([222, 130, 50], "concealed, its top 50-150 m down"),
        ([240, 200, 120], "concealed, its top 150-300 m down"),
    ];
    for (i, (c, s)) in keys.iter().enumerate() {
        img.rect(pad as isize, (ly + i * 20) as isize, 14, 14, *c);
        img.text(pad + 22, ly + i * 20 + 1, s, 2, [30, 30, 30]);
    }
    img.text(pad, ly + 86, "faint: nodes holding some, in squares with no field today", 2, [30, 30, 30]);
    img.save(path).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut planets = "1-8".to_string();
    let mut islands = "1-8".to_string();
    let mut pictures: Option<std::path::PathBuf> = None;
    let mut only_hash = false;
    let mut i = 0;
    while i < a.len() {
        match a[i].as_str() {
            "--island" => {
                islands = a[i + 1].clone();
                i += 1;
            }
            "--pictures" => {
                pictures = Some(a[i + 1].clone().into());
                i += 1;
            }
            "--hash" => only_hash = true,
            s => planets = s.to_string(),
        }
        i += 1;
    }
    if let Some(d) = &pictures {
        std::fs::create_dir_all(d).unwrap();
    }
    let mut lands: Vec<(String, World, Option<isostate_core::globeland::Area>)> = Vec::new();
    if islands != "none" {
        for seed in isostate_core::sweep::parse_seeds(&islands).unwrap() {
            let mut P = test_island();
            P.seed = seed;
            lands.push((format!("test island {seed}"), isostate_core::landcells::land_alone(seed, P.W, P.H, &P.land), None));
        }
    }
    let (seeds, own) = if planets == "none" { (Vec::new(), Vec::new()) } else { isostate_core::sweep::parse_areas(&planets).unwrap() };
    for seed in seeds {
        let words = own.iter().find(|(s, _)| *s == seed).map(|(_, i)| i.words()).unwrap_or_default();
        let mut P = default_params();
        P.seed = seed;
        Island::parse(&words).and_then(|i| i.set(&mut P)).unwrap();
        let w = isostate_core::landcells::land_alone(seed, P.W, P.H, &P.land);
        let area = if only_hash { None } else { isostate_core::globeland::area(seed, &P.land.globe).ok() };
        lands.push((format!("planet {seed}{}{words}", if words.is_empty() { "" } else { ", " }), w, area));
    }
    let mut lines = Vec::new();
    for (name, w, area) in &lands {
        println!("{name}: coal {:016x} ore {:016x}", fnv(&w.coal), fnv(&w.ore));
        if only_hash {
            continue;
        }
        let lf = w.landform.as_deref().expect("the land's form");
        let s0c = area.as_ref().map(|a| s0_hidden(&w.coal, w.W, a, &a.coal, &a.coal_shown));
        let s0o = area.as_ref().map(|a| s0_hidden(&w.ore, w.W, a, &a.iron, &a.iron_shown));
        let rc = row(&format!("{name}, coal"), &w.coal, w, lf, &lf.deposits.coal, s0c);
        let ro = row(&format!("{name}, ore"), &w.ore, w, lf, &lf.deposits.ore, s0o);
        for r in [&rc, &ro] {
            lines.push(line(r));
            println!("{}", lines.last().unwrap());
        }
        if let Some(d) = &pictures {
            sheet(name, w, lf, [&rc, &ro], &d.join(format!("{}.png", name.replace([' ', ','], "-").replace("--", "-"))));
        }
    }
    if !only_hash {
        println!("\n{HEAD}");
        for l in &lines {
            println!("{l}");
        }
    }
}
