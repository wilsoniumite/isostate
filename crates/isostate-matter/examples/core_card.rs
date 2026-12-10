//! Stage 4, the ways' card as a first consumer of matter: what building the
//! card's table costs for a world and a step, what reading it costs, the
//! heights and depths at which a way should leave its earthworks for a viaduct
//! or a tunnel, and what the railway's courses of the gate's eight areas
//! (`docs/rules/rail-course.md`, "What it measured") would cost on it
//! (docs/designs/matter-core.md, "The ways' card").
//!
//!   cargo run --profile work -p isostate-matter --example core_card -- [--set g=4.905] [--out DIR]
//!
//! The core's finder hands over a way's quantities (its length, climb, earth and
//! structures by kind, span and height) and its card (`finder::Card` on main since
//! 10 December 2026) prices them in hand-months; tunnels and viaducts are counted
//! there and not priced, their earth priced to 67 m and 47 m only. Matter's card
//! (`templates::card`) prices every structure from the solved menu. A finder prices
//! many squares in each search and cannot wait on a solve, so the card is a table:
//! each structure's price a metre on the template's grid, read once a step and
//! interpolated in the logarithm (`templates::on_grid`).

use std::io::Write;

use isostate_matter::principles::{self, Settings};
use isostate_matter::templates::{self, EARTH_H, H_GRID, LOCK_LIFT, TUNNEL_LEN_KM, BRIDGE_SPANS, BRIDGE_KINDS};
use isostate_matter::Data;

const HOURS_A_MONTH: f64 = 208.0;

/// A price on a grid, as `templates::on_grid` reads one, from a table of numbers by index: interpolated
/// in the logarithm, infinite past the last finite point, flat below the first.
fn interp(vals: &[f64], grid: &[f64], x: f64) -> f64 {
    if x <= grid[0] {
        return vals[0];
    }
    for i in 1..grid.len() {
        if x <= grid[i] {
            let (a, b) = (vals[i - 1], vals[i]);
            if !a.is_finite() || !b.is_finite() {
                return f64::INFINITY;
            }
            let t = (x.ln() - grid[i - 1].ln()) / (grid[i].ln() - grid[i - 1].ln());
            return (a.ln() + t * (b.ln() - a.ln())).exp();
        }
    }
    f64::INFINITY
}

fn fmt(x: f64) -> String {
    if x == x.round() { format!("{x:.0}") } else { format!("{x}") }
}

/// The card's table for one step: each kind's price a metre (hours) on its grid.
struct Table {
    viaduct: Vec<f64>,
    bank: Vec<f64>,
    cut_soil: Vec<f64>,
    cut_rock: Vec<f64>,
    tunnel: Vec<f64>,
    bridge: Vec<f64>,
    lock: Vec<f64>,
    earth_m3: f64,
    track_m_mt: f64,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, settings, rest) = Settings::from_args(&args);
    let out = rest.iter().position(|a| a == "--out").and_then(|i| rest.get(i + 1)).cloned();
    let d = Data::load(world);
    let g = d.world.g;
    let mut text = String::new();
    let mut say = |s: String| {
        println!("{s}");
        text.push_str(&s);
        text.push('\n');
    };
    say(format!("world: g = {g} m/s2"));
    let t = std::time::Instant::now();
    let (m, pr) = principles::build(&d, &settings);
    let build_s = t.elapsed().as_secs_f64();
    say(format!("the menu: {} goods, {} rows, built in {build_s:.3} s", m.goods.len(), m.rows.len()));
    let vgrid: Vec<f64> = H_GRID[2..].to_vec();
    let mut tables: Vec<(String, Table)> = Vec::new();
    for cap in principles::steps() {
        let t = std::time::Instant::now();
        let p = principles::prices(&m, &settings, &cap);
        let solve_s = t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        let price = |k: &str| m.good(k).map(|g| p.p[g]).unwrap_or(f64::INFINITY);
        let tab = Table {
            viaduct: vgrid.iter().map(|h| price(&format!("prod:viaduct:{}", fmt(*h)))).collect(),
            bank: EARTH_H.iter().map(|h| price(&format!("prod:embankment:{}", fmt(*h)))).collect(),
            cut_soil: EARTH_H.iter().map(|h| price(&format!("prod:cutting:{}:soil", fmt(*h)))).collect(),
            cut_rock: EARTH_H.iter().map(|h| price(&format!("prod:cutting:{}:rock", fmt(*h)))).collect(),
            tunnel: TUNNEL_LEN_KM.iter().map(|l| price(&format!("prod:tunnel:sandstone:60:{}", fmt(*l)))).collect(),
            bridge: BRIDGE_SPANS.iter().map(|s| BRIDGE_KINDS.iter().map(|k| price(&format!("prod:bridge:{}:{k}", fmt(*s)))).fold(f64::INFINITY, f64::min)).collect(),
            lock: LOCK_LIFT.iter().map(|h| price(&format!("prod:lock:{}", fmt(*h)))).collect(),
            earth_m3: price("prod:earth_moved"),
            track_m_mt: price("prod:track:18"),
        };
        let read_s = t.elapsed().as_secs_f64();
        let entries = tab.viaduct.len() + tab.bank.len() + tab.cut_soil.len() + tab.cut_rock.len() + tab.tunnel.len() + tab.bridge.len() + tab.lock.len() + 2;
        // the crossovers: the height from which a viaduct costs less a metre than a bank, the depth from
        // which a kilometre-long tunnel costs less than a cutting in rock
        let mut cross_v = f64::NAN;
        let mut cross_t = f64::NAN;
        let mut h = 1.0f64;
        while h <= 500.0 {
            let v = interp(&tab.viaduct, &vgrid, h);
            let b = interp(&tab.bank, &EARTH_H, h);
            if cross_v.is_nan() && v < b {
                cross_v = h;
            }
            let c = interp(&tab.cut_rock, &EARTH_H, h);
            if cross_t.is_nan() && tab.tunnel[0] < c {
                cross_t = h;
            }
            h *= 1.05;
        }
        let wall = vgrid.iter().zip(&tab.viaduct).filter(|x| x.1.is_finite()).map(|x| *x.0).fold(0.0, f64::max);
        let mats: Vec<String> = [20.0, 50.0, 100.0, 300.0, 1000.0].iter().map(|h| {
            let g = m.good(&format!("prod:viaduct:{}", fmt(*h)));
            let mat = g.and_then(|g| principles::material_of(&m, &pr, &p, g)).map(|i| pr.mats[i].name.clone()).unwrap_or("none".into());
            format!("{} m {mat}", fmt(*h))
        }).collect();
        say(format!("step {}: the recursion {solve_s:.4} s, the table read in {:.1} us ({entries} numbers, {} bytes); a viaduct from {} m, a km-long tunnel from {} m of rock; tallest viaduct on the grid {wall} m; viaducts of {}",
            cap.name, read_s * 1e6, entries * 8, if cross_v.is_nan() { "-".into() } else { format!("{cross_v:.0}") }, if cross_t.is_nan() { "-".into() } else { format!("{cross_t:.0}") }, mats.join(", ")));
        say(format!("   a metre, hand-months: viaduct 20 m {:.1}, 50 m {:.1}, 100 m {:.1}, 300 m {:.1}, 1000 m {:.1}; bank 10 m {:.2}, 30 m {:.2}, 50 m {:.2}; rock cutting 30 m {:.2}, 67 m {:.2}; tunnel (sandstone, 60 m2) 1 km {:.2}, 5 km {:.2}, 20 km {:.2}; bridge 30 m {:.1}, 100 m {:.1}; earth a m3 {:.4}; track a metre a million tonnes {:.3}",
            tab.viaduct[3] / HOURS_A_MONTH, tab.viaduct[5] / HOURS_A_MONTH, tab.viaduct[7] / HOURS_A_MONTH, tab.viaduct[10] / HOURS_A_MONTH, tab.viaduct[13] / HOURS_A_MONTH,
            tab.bank[3] / HOURS_A_MONTH, tab.bank[5] / HOURS_A_MONTH, tab.bank[6] / HOURS_A_MONTH,
            interp(&tab.cut_rock, &EARTH_H, 30.0) / HOURS_A_MONTH,
            interp(&tab.cut_rock, &EARTH_H, 67.0) / HOURS_A_MONTH,
            tab.tunnel[0] / HOURS_A_MONTH, tab.tunnel[1] / HOURS_A_MONTH, tab.tunnel[2] / HOURS_A_MONTH, tab.bridge[0] / HOURS_A_MONTH, tab.bridge[1] / HOURS_A_MONTH,
            tab.earth_m3 / HOURS_A_MONTH, tab.track_m_mt / HOURS_A_MONTH));
        tables.push((cap.name.clone(), tab));
    }

    // reading the table against calling the card: a finder's price of a viaduct of any height
    let tab = &tables.iter().find(|t| t.0 == "1900").unwrap().1;
    let n = 10_000_000usize;
    let t = std::time::Instant::now();
    let mut acc = 0.0;
    let mut h = 7.0f64;
    for _ in 0..n {
        h = if h > 900.0 { 7.0 } else { h * 1.013 };
        acc += interp(&tab.viaduct, &vgrid, h);
    }
    let per_table = t.elapsed().as_secs_f64() / n as f64;
    let cap = principles::step("1900");
    let p = principles::prices(&m, &settings, &cap);
    let way = templates::Way { mode: "railway".into(), length_m: 2000.0, climb_m: 20.0, fall_m: 0.0, earth_m3: 5000.0,
        structures: vec![templates::Structure { kind: "viaduct".into(), span_m: 0.0, height_m: 60.0, length_m: 300.0 }] };
    let k = 100_000usize;
    let t = std::time::Instant::now();
    for i in 0..k {
        let mut w = way.clone();
        w.structures[0].height_m = 20.0 + (i % 50) as f64;
        acc += templates::card(&m, &p.p, g, &w, 1.0).build_h;
    }
    let per_card = t.elapsed().as_secs_f64() / k as f64;
    say(format!("reading: a viaduct's price from the table {:.0} ns; the whole card for a link (line, earth, one viaduct) from the solved menu {:.1} us (sum {acc:.3e})",
        per_table * 1e9, per_card * 1e6));

    // the railway's courses of the gate's eight areas, settled start to 1850 and to 2050
    // (docs/rules/rail-course.md, "What it measured"; .claude/night/reports/go/roads-5b/last/agg.txt)
    // km of line; then (km, the greatest height or depth) of bank, bridge, cutting, tunnel and viaduct
    let sets = [
        ("settled to 1850", "1850", 7670.0, [(908.5, 47.0), (67.1, 45.0), (855.8, 67.0), (1814.5, 1886.0), (975.9, 1067.0)], 22_246.0),
        ("settled to 1900", "1900", 15708.0, [(1884.8, 47.0), (108.2, 47.0), (1796.8, 67.0), (3676.4, 3257.0), (2108.3, 1067.0)], 22_229.0),
        ("settled to 2050", "2000", 21825.0, [(2532.9, 47.0), (137.0, 47.0), (2471.3, 67.0), (5324.6, 4260.0), (3225.0, 1912.0)], 23_351.0),
    ];
    say("\nthe railway's courses (5b's measure) priced on matter's card, hand-months a km of line; a viaduct or a tunnel at its threshold (47 m, 67 m) and at half its greatest:".into());
    for (label, step, km, kinds, bill) in sets {
        let tab = &tables.iter().find(|t| t.0 == step).unwrap().1;
        let v = |h: f64| interp(&tab.viaduct, &vgrid, h);
        let bank = |h: f64| interp(&tab.bank, &EARTH_H, h);
        let cut = |h: f64| interp(&tab.cut_soil, &EARTH_H, h);
        let tunnel = tab.tunnel[1];
        let line = tab.track_m_mt * 1.0;
        let low = 1000.0 * (kinds[0].0 * bank(kinds[0].1 / 2.0) + kinds[1].0 * tab.bridge[0] + kinds[2].0 * cut(kinds[2].1 / 2.0) + kinds[3].0 * tunnel + kinds[4].0 * v(47.0) + km * line);
        let high = 1000.0 * (kinds[0].0 * bank(kinds[0].1 / 2.0) + kinds[1].0 * tab.bridge[0] + kinds[2].0 * cut(kinds[2].1 / 2.0) + kinds[3].0 * tunnel + kinds[4].0 * v(kinds[4].1 / 2.0) + km * line);
        let parts = [("banks", kinds[0].0 * bank(kinds[0].1 / 2.0)), ("bridges", kinds[1].0 * tab.bridge[0]), ("cuttings", kinds[2].0 * cut(kinds[2].1 / 2.0)),
            ("tunnels", kinds[3].0 * tunnel), ("viaducts at 47 m", kinds[4].0 * v(47.0)), ("track", km * line)];
        let tot: f64 = parts.iter().map(|x| x.1).sum();
        say(format!("  {label} (step {step}): {:.0} to {:.0} hand-months a km, against 5b's bill of {bill:.0}; shares: {}", low / km / HOURS_A_MONTH, high / km / HOURS_A_MONTH,
            parts.iter().map(|x| format!("{} {:.0} %", x.0, 100.0 * x.1 / tot)).collect::<Vec<_>>().join(", ")));
    }
    if let Some(dir) = out {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        let mut f = std::fs::File::create(dir.join(format!("card-g{g}.txt"))).unwrap();
        f.write_all(text.as_bytes()).unwrap();
        picture(&tables, &vgrid, g, &dir.join(format!("matter-4-card-g{g}.png")));
    }
}

/// The card's table as a picture: hand-months a metre against height (or depth), logarithms both ways,
/// at 1750, 1850, 1900 and 2000: viaducts solid, banks dashed, rock cuttings dotted, a kilometre of tunnel
/// as a level line. The core's thresholds (47 m, 67 m) and the 1,204 m viaduct marked.
fn picture(tables: &[(String, Table)], vgrid: &[f64], g: f64, path: &std::path::Path) {
    use isostate_matter::picture::{palette, Image};
    let (w, h) = (1200usize, 780usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    let (x0, y0, x1, y1) = (110i64, 80i64, 1150i64, 660i64);
    let (lx0, lx1, ly0, ly1) = (0.0f64, 4.0f64, -2.0f64, 4.0f64);
    let px = |x: f64| x0 + ((x.log10() - lx0) / (lx1 - lx0) * (x1 - x0) as f64) as i64;
    let py = |y: f64| y1 - ((y.log10().clamp(ly0, ly1) - ly0) / (ly1 - ly0) * (y1 - y0) as f64) as i64;
    img.text(110, 20, &format!("MATTER'S CARD: HAND-MONTHS A METRE AGAINST HEIGHT OR DEPTH (LOG BOTH WAYS), G = {g}"), 3, [20, 20, 20]);
    img.text(110, 48, "SOLID: VIADUCT. DASHED: BANK. DOTTED: CUTTING IN ROCK. LEVEL: A KM OF TUNNEL. GREY: THE CORE'S 47 M AND 67 M, AND 1,204 M", 2, [90, 90, 90]);
    for e in (lx0 as i32)..=(lx1 as i32) {
        let x = px(10f64.powi(e));
        img.line(x, y0, x, y1, [228, 228, 228]);
        img.text(x as usize - 14, y1 as usize + 12, &format!("{} M", 10i64.pow(e as u32)), 2, [60, 60, 60]);
    }
    for e in (ly0 as i32)..=(ly1 as i32) {
        let y = py(10f64.powi(e));
        img.line(x0, y, x1, y, [228, 228, 228]);
        img.text(20, y as usize - 6, &format!("1E{e}"), 3, [60, 60, 60]);
    }
    for m in [47.0, 67.0, 1204.0] {
        img.thick(px(m), y0, px(m), y1, 2, [175, 175, 175]);
    }
    img.frame(x0, y0, x1, y1, [40, 40, 40]);
    img.text(520, 720, "HEIGHT OF A VIADUCT OR BANK, DEPTH OF A CUTTING", 3, [40, 40, 40]);
    let shown = ["1750", "1850", "1900", "2000"];
    for (si, name) in shown.iter().enumerate() {
        let Some((_, t)) = tables.iter().find(|t| t.0 == *name) else { continue };
        let c = palette(si);
        let curve = |img: &mut Image, xs: &[f64], ys: &[f64], every: usize| {
            let pts: Vec<(i64, i64)> = xs.iter().zip(ys).filter(|p| p.1.is_finite() && *p.0 <= 10_000.0).map(|(x, y)| (px(*x), py(y / HOURS_A_MONTH))).collect();
            for (k, w2) in pts.windows(2).enumerate() {
                if every == 0 || k % 2 == 0 {
                    img.thick(w2[0].0, w2[0].1, w2[1].0, w2[1].1, if every == 0 { 3 } else { 2 }, c);
                }
            }
            for p in &pts {
                img.rect(p.0 - 3, p.1 - 3, p.0 + 3, p.1 + 3, c);
            }
        };
        curve(&mut img, vgrid, &t.viaduct, 0);
        curve(&mut img, &EARTH_H, &t.bank, 1);
        let rock: Vec<f64> = t.cut_rock.clone();
        for (x, y) in EARTH_H.iter().zip(&rock) {
            if y.is_finite() {
                let (cx, cy) = (px(*x), py(y / HOURS_A_MONTH));
                img.frame(cx - 4, cy - 4, cx + 4, cy + 4, c);
            }
        }
        let ty = py(t.tunnel[0] / HOURS_A_MONTH);
        let mut x = x0;
        while x < x1 {
            img.line(x, ty, (x + 14).min(x1), ty, c);
            x += 22;
        }
        let ly = 96 + si as i64 * 24;
        img.rect(140, ly, 170, ly + 12, c);
        img.text(180, ly as usize, name, 3, c);
    }
    img.save(path).unwrap();
    eprintln!("{}", path.display());
}
