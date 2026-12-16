//! A tunnel's cost at its cover (docs/designs/matter-cover.md): a metre of tunnel 60 m2 and 5 km long in each
//! of the crate's rocks, at 1850, 1900, 1950 and 2000, through the year's menu (`era::step_prices`), at every
//! cover on `templates::TUNNEL_COVER`, with every switch off and again with the era's reach (`p.era.reach`) on:
//! the cheapest way and what it rests on, the shares of heat, weight and shafts, the years of building and the
//! interest they would add, and the price list's own term beside it. Then the game's deepest covers, gravity at
//! half and double Earth's, history's deep tunnels as rulers, every tunnel main writes, and a picture.
//!
//!   cargo run --profile work -p isostate-matter --example cover -- [--out DIR] [--dump FILE]
//!
//! `--dump FILE` writes every good's price at each step, one line a good, so two builds can be compared line by
//! line (the haul's commit listed what it moved this way). Prices are in hand-months of 208 hours.

use std::io::Write;

use isostate_matter::cover::{self, CoverRow};
use isostate_matter::menu::Menu;
use isostate_matter::principles::{self, Principles, Settings};
use isostate_matter::templates::{TUNNEL_COVER, TUNNEL_LEN_KM};
use isostate_matter::{Data, World};

const HOURS_A_MONTH: f64 = 208.0;
const YEARS: [&str; 4] = ["1850", "1900", "1950", "2000"];
const ROCKS: [&str; 3] = ["clay", "sandstone", "granite"];

/// The price list's tunnel (docs/rules/rail-course.md, "The price list"): 20.9 hand-months a metre and 0.0111
/// more for each metre of cover.
fn list(cover_m: f64) -> f64 {
    20.9 + 0.0111 * cover_m
}

fn fmt(x: f64) -> String {
    if x == x.round() { format!("{x:.0}") } else { format!("{x}") }
}

/// A price on the cover grid, read between its points in the logarithm (as `templates::on_grid` reads a table):
/// infinite past a point with no price.
fn on_cover(vals: &[f64], x: f64) -> f64 {
    let grid = &TUNNEL_COVER;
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

/// What a cover-graded row's price rests on, hours a metre at the step's prices: (heat: its cooling's work or
/// its hours risen; weight: the ring, where the weight asks for more than the least ring; shafts: sinking and
/// hoisting them and hoisting the heading's spoil up them). Read again from cover.rs's functions as the
/// template writes them.
fn parts(cr: &CoverRow, w: &World, m: &Menu, pr: &Principles, p: &[f64]) -> (f64, f64, f64) {
    let rk = cover::rock(&cr.rock);
    let price = |k: &str| m.good(k).map(|g| p[g]).unwrap_or(f64::NAN);
    let work = price("work");
    let t_rock = cover::rock_c(w, cr.cover_m);
    let (_, drive) = cr.years();
    let heat = cover::heat_mj(&rk, cr.bore_m2, t_rock - cover::workable_c(), drive * cover::YEAR_S / 2.0);
    let h = match cr.cooling.as_str() {
        "cooled by air and water" => {
            let (t_in, d) = if cr.shafts { (cover::shaft_air_c(w, cr.cover_m), cr.cover_m / 1000.0 + 0.25) } else { (w.ambient_c, cr.len_km / 4.0) };
            cover::air_work_mj(w, heat, t_in, d).unwrap_or(0.0) * work
        }
        "cooled by refrigerating plant" => heat / cover::cop(w) * work,
        "its hours risen in the heat" => {
            let (hrs, face) = match cr.how.as_str() {
                "dug by hand" => (2.0, 3.0),
                "dug in a shield" => (0.6, 1.5),
                "blasted, drilled by hand" => (0.5, 4.5),
                "blasted, drilled by machine" => (0.5, 0.8),
                _ => (if cr.rock == "granite" { 0.5 } else { 0.3 }, 0.0),
            };
            let k = if cr.rock == "granite" || cr.rock == "clay" { 1.0 } else { 0.6 };
            let face = if cr.rock == "clay" { face } else { face * k };
            (1.0 / cover::share_worked(t_rock) - 1.0) * cr.bore_m2 * (hrs + face)
        }
        _ => 0.0,
    };
    let g = w.g;
    // the ring above the least ring (half a metre in clay and sandstone, none in granite), in its cheapest lining
    let weight = if cover::support_pa(&rk, g, cr.cover_m) > 0.0 {
        let a = (cr.bore_m2 / std::f64::consts::PI).sqrt();
        let t_min = if cr.rock == "granite" { 0.0 } else { cover::fig("lining_min_m") };
        let least = ["brickwork_lime", "brickwork_cement", "concrete", "reinforced_concrete", "ashlar"].iter().filter_map(|k| pr.mat(k)).map(|mt| {
            let kg = std::f64::consts::PI * ((a + t_min).powi(2) - a * a) * mt.rho;
            let (l, pl) = principles::build_hours(mt, kg);
            kg * p[mt.good] + l + pl
        }).fold(f64::INFINITY, f64::min);
        price(&format!("prod:tunnel_lining:{}:{}:{}", cr.rock, fmt(cr.bore_m2), fmt(cr.cover_m))) - if t_min > 0.0 { least } else { 0.0 }
    } else {
        0.0
    };
    let shafts = if cr.shafts {
        let n = cr.len_km - 1.0;
        let v = n * 20.0 * cr.cover_m / (cr.len_km * 1000.0);
        let br = if cr.rock == "clay" { 3.0 * v * price("prod:earth_moved") } else { (if cr.rock == "granite" { 1.0 } else { 0.6 }) * v * price("prod:rock_blasted") };
        br + (v * rk.rho * g * cr.cover_m / 2.0 / 0.3 / 1e6 + rk.rho * g * cr.cover_m / 0.3 / 1e6 * cr.bore_m2) * work
    } else {
        0.0
    };
    (h, weight, shafts)
}

/// The cheapest of a product at a step: its price and the cover-graded row that makes it, if any.
fn best<'a>(m: &Menu, p: &isostate_matter::solve::Prices, rows: &'a [Option<CoverRow>], key: &str) -> (f64, Option<&'a CoverRow>) {
    let Some(g) = m.good(key) else { return (f64::NAN, None) };
    (p.p[g], p.best[g].and_then(|r| rows[r].as_ref()))
}

fn short(cr: &CoverRow) -> String {
    let cool = if cr.cooling.is_empty() { "cool enough".to_string() } else { cr.cooling.clone() };
    format!("{}, {}, {}", cr.how, if cr.shafts { "shafts" } else { "portals" }, cool)
}

/// Every step's prices with the settings given.
fn priced(m: &Menu, d: &Data, pr: &Principles, s: &Settings) -> Vec<(String, isostate_matter::solve::Prices)> {
    principles::steps_with(s).into_iter().map(|cap| {
        let at = isostate_matter::era::step_prices(m, d, pr, &cap);
        (cap.name.clone(), at.p)
    }).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (world, settings, rest) = Settings::from_args(&args);
    let get = |k: &str| rest.iter().position(|a| a == k).and_then(|i| rest.get(i + 1)).cloned();
    let out = std::path::PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-cover").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let d = Data::load(world.clone());
    let t = std::time::Instant::now();
    let (m, pr) = principles::build(&d, &settings);
    println!("the menu: {} goods, {} rows, built in {:.3} s; world: {}, the rock warming {} K a km, a refrigerating plant's coefficient {:.2}",
        m.goods.len(), m.rows.len(), t.elapsed().as_secs_f64(), d.world.describe(), d.world.geothermal_k_km, cover::cop(&d.world));
    let rows = cover::rows(&m, &pr);
    println!("cover-graded rows: {}; rings: {} products", rows.iter().filter(|r| r.is_some()).count(),
        pr.products.iter().filter(|p| p.key.starts_with("prod:tunnel_lining:")).count());

    let mut keys: Vec<(&String, usize)> = m.index.iter().map(|(k, &g)| (k, g)).collect();
    keys.sort();
    let off = priced(&m, &d, &pr, &settings);
    let mut on_s = settings.clone();
    on_s.era.reach = true;
    let on = priced(&m, &d, &pr, &on_s);
    if let Some(f) = get("--dump") {
        let mut o = std::io::BufWriter::new(std::fs::File::create(&f).expect("--dump"));
        for (name, p) in &off {
            for (k, g) in &keys {
                writeln!(o, "{name} {k} {:.9e}", p.p[*g]).unwrap();
            }
        }
    }

    println!("\nthe rock's temperature, C, at each cover (the surface {} C and {} K a km): {}", d.world.ambient_c, d.world.geothermal_k_km,
        TUNNEL_COVER.iter().map(|c| format!("{} m {:.0}", fmt(*c), cover::rock_c(&d.world, *c))).collect::<Vec<_>>().join(", "));
    println!("the air at a shaft's foot, C: {}", TUNNEL_COVER.iter().map(|c| format!("{} m {:.1}", fmt(*c), cover::shaft_air_c(&d.world, *c))).collect::<Vec<_>>().join(", "));
    for rock in ROCKS {
        let rk = cover::rock(rock);
        println!("{rock}: vertical stress MPa {}; the ring's pressure MPa {}", TUNNEL_COVER.iter().map(|c| format!("{:.1}", cover::stress_pa(&rk, d.world.g, *c) / 1e6)).collect::<Vec<_>>().join(" "),
            TUNNEL_COVER.iter().map(|c| format!("{:.1}", cover::support_pa(&rk, d.world.g, *c) / 1e6)).collect::<Vec<_>>().join(" "));
    }

    // the table: a metre of tunnel 60 m2, 5 km long, by rock, year and cover
    let mut curves: Vec<(String, String, bool, Vec<f64>)> = Vec::new();
    for (label, priced, reach) in [("every switch off", &off, false), ("with p.era.reach=1", &on, true)] {
        println!("\nTHE TABLE, {label}: a metre of tunnel 60 m2 and 5 km long, hand-months; the cheapest way; shares of its price from heat, weight and shafts; years of building and the interest on half the cost over them at 6 and 12 per cent; the list's 20.9 + 0.0111 a metre of cover");
        for rock in ROCKS {
            for y in YEARS {
                let Some((_, p)) = priced.iter().find(|x| x.0 == y) else { continue };
                println!("  {rock}, {y}:");
                let mut vals = Vec::new();
                for &cv in TUNNEL_COVER.iter() {
                    let (price, cr) = best(&m, p, &rows, &format!("prod:tunnel:{rock}:60:5:{}", fmt(cv)));
                    vals.push(price);
                    let Some(cr) = cr.filter(|_| price.is_finite()) else {
                        println!("    {:>5} m: no way (list {:.1})", fmt(cv), list(cv));
                        continue;
                    };
                    let (h, wt, sh) = parts(cr, &d.world, &m, &pr, &p.p);
                    let (yrs, _) = cr.years();
                    println!("    {:>5} m: {:>8.2}  {:<70} heat {:>3.0}% weight {:>3.0}% shafts {:>3.0}%  {:>5.1} years, interest {:>3.0}% / {:>3.0}%  (list {:.1})",
                        fmt(cv), price / HOURS_A_MONTH, short(cr), 100.0 * h / price, 100.0 * wt.max(0.0) / price, 100.0 * sh / price, yrs,
                        100.0 * cover::interest_share(settings.era.r, yrs), 100.0 * cover::interest_share(0.12, yrs), list(cv));
                }
                curves.push((rock.to_string(), y.to_string(), reach, vals));
            }
        }
    }

    // where portals beat shafts, and cooling beats hours: the cheapest of each kind of row, by cover
    println!("\nWHICH WAY, every switch off, 60 m2 5 km: the cheapest row by shafts and from the portals (and each with the interest on half its cost over its years at 6 per cent), and the cheapest cooled and with its hours risen, hand-months (- none)");
    for (rock, y) in ["sandstone", "granite"].iter().flat_map(|r| YEARS.iter().map(move |y| (*r, *y))) {
        let Some((_, p)) = off.iter().find(|x| x.0 == y) else { continue };
        let allowed = m.allowed(&principles::steps().into_iter().find(|c| c.name == y).unwrap());
        let mut line = Vec::new();
        for &cv in TUNNEL_COVER.iter() {
            let key = format!("prod:tunnel:{rock}:60:5:{}", fmt(cv));
            let g = m.good(&key).unwrap();
            let rent = principles::rents(&m, &settings);
            let mut by = [f64::INFINITY; 6];
            for (ri, cr) in rows.iter().enumerate() {
                let Some(cr) = cr else { continue };
                if !allowed[ri] || m.rows[ri].out_of(g) <= 0.0 {
                    continue;
                }
                let c = principles::unit_cost(&m, &m.rows[ri], &p.p, &rent);
                let i = if cr.shafts { 0 } else { 1 };
                by[i] = by[i].min(c);
                by[4 + i] = by[4 + i].min(c * (1.0 + cover::interest_share(settings.era.r, cr.years().0)));
                if cr.cooling == "its hours risen in the heat" {
                    by[3] = by[3].min(c);
                } else if !cr.cooling.is_empty() {
                    by[2] = by[2].min(c);
                }
            }
            let f = |x: f64| if x.is_finite() { format!("{:.1}", x / HOURS_A_MONTH) } else { "-".into() };
            line.push(format!("{} m shafts {} portals {} (with interest {} / {}) cooled {} hours {}", fmt(cv), f(by[0]), f(by[1]), f(by[4]), f(by[5]), f(by[2]), f(by[3])));
        }
        println!("  {rock} {y}: {}", line.join("; "));
    }

    // the game's extremes (docs/rules/rail-course.md, "What the bank measured")
    println!("\nTHE GAME'S DEEPEST COVERS, a metre of tunnel 60 m2 5 km, hand-months, read between the grid's covers (all off / reach on), the list beside:");
    for (cv, y, at) in [(1709.0, "1850", "a line settled in 1850"), (2843.0, "1900", "1900"), (2843.0, "2000", "2050 (the card's 2000 step)")] {
        let mut parts_s = Vec::new();
        for rock in ROCKS {
            let a = curves.iter().find(|c| c.0 == rock && c.1 == y && !c.2).map(|c| on_cover(&c.3, cv)).unwrap_or(f64::NAN);
            let b = curves.iter().find(|c| c.0 == rock && c.1 == y && c.2).map(|c| on_cover(&c.3, cv)).unwrap_or(f64::NAN);
            parts_s.push(format!("{rock} {:.1} / {:.1}", a / HOURS_A_MONTH, b / HOURS_A_MONTH));
        }
        println!("  {} m in {at}: {}; list {:.1}", fmt(cv), parts_s.join(", "), list(cv));
    }

    // gravity
    println!("\nGRAVITY: a metre of tunnel 60 m2 5 km in granite and in sandstone in 1900, all off, hand-months by cover {:?} (- no way)", TUNNEL_COVER);
    for gk in [0.5, 1.0, 2.0] {
        let mut w = world.clone();
        w.g = world.g * gk;
        let dg = Data::load(w);
        let (mg, prg) = principles::build(&dg, &settings);
        let cap = principles::step_with("1900", &settings);
        let p = isostate_matter::era::step_prices(&mg, &dg, &prg, &cap).p;
        let vals: Vec<String> = ["granite", "sandstone"].iter().map(|rock| {
            let v: Vec<String> = TUNNEL_COVER.iter().map(|cv| mg.good(&format!("prod:tunnel:{rock}:60:5:{}", fmt(*cv))).map(|g| p.p[g] / HOURS_A_MONTH)
                .map(|x| if x.is_finite() { format!("{x:.1}") } else { "-".into() }).unwrap()).collect();
            format!("{rock} {}", v.join(" "))
        }).collect();
        println!("  g = {:.3}: {}", dg.world.g, vals.join("; "));
    }

    // the rulers
    println!("\nRULERS, history's deep tunnels (data/cover.toml), each beside the card at its cover, step and the grid's length at or above its own, all off:");
    for r in &cover::file().ruler {
        let Some((_, p)) = off.iter().find(|x| x.0 == r.year.to_string()) else { continue };
        let len = TUNNEL_LEN_KM.iter().copied().find(|l| *l >= r.length_km).unwrap_or(TUNNEL_LEN_KM[TUNNEL_LEN_KM.len() - 1]);
        let rock_t = cover::rock_c(&d.world, r.cover_m);
        if r.cover_m > 0.0 {
            let vals: Vec<f64> = TUNNEL_COVER.iter().map(|cv| best(&m, p, &rows, &format!("prod:tunnel:{}:60:{}:{}", r.rock, fmt(len), fmt(*cv))).0).collect();
            let at = TUNNEL_COVER.iter().copied().find(|cv| *cv >= r.cover_m).unwrap_or(5000.0);
            let (_, cr) = best(&m, p, &rows, &format!("prod:tunnel:{}:60:{}:{}", r.rock, fmt(len), fmt(at)));
            println!("  {}: cover {} m, {} years; the card ({} km, step {}): {:.1} hand-months a metre, the rock at {:.0} C; at {} m the cheapest is {} in {:.1} years",
                r.name, fmt(r.cover_m), r.years, fmt(len), r.year, on_cover(&vals, r.cover_m) / HOURS_A_MONTH, rock_t, fmt(at),
                cr.map(short).unwrap_or("none".into()), cr.map(|c| c.years().0).unwrap_or(f64::NAN));
        } else {
            let (price, cr) = best(&m, p, &rows, &format!("prod:tunnel:{}:60:{}:1000", r.rock, fmt(len)));
            println!("  {}: no cover on its page, {} years; the card at 1,000 m ({} km, step {}): {:.1} hand-months a metre, {} in {:.1} years",
                r.name, r.years, fmt(len), r.year, price / HOURS_A_MONTH, cr.map(short).unwrap_or("none".into()), cr.map(|c| c.years().0).unwrap_or(f64::NAN));
        }
        println!("    its page: {}", r.says);
    }

    // every tunnel main writes
    let tunnels: Vec<(&String, usize)> = keys.iter().filter(|k| k.0.starts_with("prod:tunnel:") && k.0.split(':').count() == 5).copied().collect();
    println!("\nEVERY TUNNEL MAIN WRITES, all off, hand-months a metre:");
    for (name, p) in &off {
        let line: Vec<String> = tunnels.iter().map(|(k, g)| format!("{} {:.2}", &k[12..], p.p[*g] / HOURS_A_MONTH)).collect();
        println!("  step {name}: {}", line.join(", "));
    }

    picture(&curves, &d.world, &out.join("cover.png"));
}

/// A metre of tunnel 60 m2 and 5 km long against its cover, log both ways, a panel for each year: one line for
/// each rock (solid with every switch off, dashed with the era's reach), the price list's straight line grey.
fn picture(curves: &[(String, String, bool, Vec<f64>)], w: &World, path: &std::path::Path) {
    use isostate_matter::picture::{palette, Image};
    let (pw, ph) = (600i64, 420i64);
    let mut img = Image::new(2 * pw as usize + 40, 2 * ph as usize + 120, [255, 255, 255]);
    img.text(30, 16, &format!("A METRE OF TUNNEL, 60 M2, 5 KM, HAND-MONTHS AGAINST ITS COVER (LOG BOTH WAYS), G = {}", w.g), 3, [20, 20, 20]);
    img.text(30, 44, "SOLID: EVERY SWITCH OFF. DASHED: THE ERA'S REACH. GREY: THE PRICE LIST, 20.9 + 0.0111 A METRE OF COVER. A LINE ENDS WHERE NO RING CAN HOLD THE ROCK", 2, [90, 90, 90]);
    for (ri, rock) in ROCKS.iter().enumerate() {
        let x = 30 + ri * 200;
        img.rect(x as i64, 66, x as i64 + 30, 78, palette(ri));
        img.text(x + 40, 66, &rock.to_uppercase(), 3, palette(ri));
    }
    let (lx0, lx1, ly0, ly1) = (50f64.log10(), 5000f64.log10(), -1.0f64, 3.0f64);
    for (yi, y) in YEARS.iter().enumerate() {
        let ox = 20 + (yi as i64 % 2) * (pw + 10);
        let oy = 100 + (yi as i64 / 2) * (ph + 10);
        let (x0, y0, x1, y1) = (ox + 70, oy + 30, ox + pw - 20, oy + ph - 50);
        let px = |x: f64| x0 + ((x.log10() - lx0) / (lx1 - lx0) * (x1 - x0) as f64) as i64;
        let py = |v: f64| y1 - ((v.log10().clamp(ly0, ly1) - ly0) / (ly1 - ly0) * (y1 - y0) as f64) as i64;
        img.text(ox as usize + 70, oy as usize + 4, y, 3, [20, 20, 20]);
        for c in TUNNEL_COVER {
            let x = px(c);
            img.line(x, y0, x, y1, [230, 230, 230]);
            img.text(x as usize - 12, y1 as usize + 10, &fmt(c), 2, [60, 60, 60]);
        }
        for e in (ly0 as i32)..=(ly1 as i32) {
            let yy = py(10f64.powi(e));
            img.line(x0, yy, x1, yy, [230, 230, 230]);
            img.text(ox as usize + 10, yy as usize - 6, &format!("{}", 10f64.powi(e)), 2, [60, 60, 60]);
        }
        img.text(x0 as usize + 150, y1 as usize + 28, "COVER, M", 2, [60, 60, 60]);
        // the list
        let mut last: Option<(i64, i64)> = None;
        let mut c = 50.0f64;
        while c <= 5000.0 {
            let pt = (px(c), py(list(c)));
            if let Some(l) = last {
                img.thick(l.0, l.1, pt.0, pt.1, 3, [170, 170, 170]);
            }
            last = Some(pt);
            c *= 1.1;
        }
        for (ri, rock) in ROCKS.iter().enumerate() {
            for reach in [false, true] {
                let Some(cv) = curves.iter().find(|c| c.0 == *rock && c.1 == *y && c.2 == reach) else { continue };
                let pts: Vec<(i64, i64)> = TUNNEL_COVER.iter().zip(&cv.3).filter(|p| p.1.is_finite()).map(|(x, v)| (px(*x), py(v / HOURS_A_MONTH))).collect();
                for w2 in pts.windows(2) {
                    if reach {
                        // dashed: every other fifth of the segment
                        for k in 0..10 {
                            if k % 2 == 0 {
                                let (a, b) = (k as f64 / 10.0, (k + 1) as f64 / 10.0);
                                let lerp = |t: f64| (w2[0].0 + ((w2[1].0 - w2[0].0) as f64 * t) as i64, w2[0].1 + ((w2[1].1 - w2[0].1) as f64 * t) as i64);
                                let (p0, p1) = (lerp(a), lerp(b));
                                img.thick(p0.0, p0.1 - 4, p1.0, p1.1 - 4, 2, palette(ri));
                            }
                        }
                    } else {
                        img.thick(w2[0].0, w2[0].1, w2[1].0, w2[1].1, 3, palette(ri));
                    }
                }
                if !reach {
                    for p in &pts {
                        img.rect(p.0 - 3, p.1 - 3, p.0 + 3, p.1 + 3, palette(ri));
                    }
                }
            }
        }
        img.frame(x0, y0, x1, y1, [40, 40, 40]);
    }
    img.save(path).unwrap();
    eprintln!("{}", path.display());
}
