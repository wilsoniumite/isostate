//! How deep matter digs, by era (docs/designs/matter-depth.md): the reach of a shaft, a pit and a well by
//! decade from `data/reach.toml`; what a metre of well takes by each method; and, from the history run with
//! whatever switches are given, the deepest band in use by decade for coal, iron ore, oil and gas, the
//! energy shares from 1850 to 1900, what binds, what is unmet, and the price of a tonne of oil and of gas
//! from each band in 1870, 1900 and 1950. Two pictures: the reach against the deposits' bands with the
//! bands in use marked, and the prices against depth.
//!
//! cargo run --profile work -p isostate-matter --example depth -- [--set p.era.reach=1] [--set p.era.drilling=1]
//!   [--land FILE] [--out DIR] [--tag NAME]

use std::path::PathBuf;

use isostate_matter::capability::Dug;
use isostate_matter::deposits::DEPTHS;
use isostate_matter::history::{self, Opts, Solve};
use isostate_matter::menu::Kind;
use isostate_matter::picture::Image;
use isostate_matter::sites_land::Land;
use isostate_matter::worlds::{self, Setup};
use isostate_matter::{drilling, principles, reach};

/// The groups of ore followed, each by the deposit types it takes.
const GROUPS: [(&str, &[&str]); 4] = [
    ("coal", &["lignite field", "sub-bituminous coal field", "bituminous coal field", "anthracite field", "peat bog"]),
    ("iron ore", &["banded iron formation", "ironstone of the coal measures", "oolitic ironstone", "titaniferous magnetite"]),
    ("oil", &["oil field"]),
    ("gas", &["natural gas field"]),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let out = PathBuf::from(get("--out").unwrap_or_else(|| std::env::temp_dir().join("matter-depth").to_string_lossy().into_owned()));
    std::fs::create_dir_all(&out).ok();
    let tag = get("--tag").unwrap_or_else(|| "run".into());
    let land: Option<Land> = get("--land").map(|f| Land::from_bytes(&std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).expect("not a land"));
    let mut settings = principles::Settings::default();
    for w in args.windows(2).filter(|w| w[0] == "--set" && w[1].starts_with("p.")) {
        let (k, v) = w[1][2..].split_once('=').expect("--set wants p.name=value");
        settings.set(k, v.parse().unwrap_or_else(|_| panic!("{v} is not a number"))).unwrap_or_else(|e| panic!("{e}"));
    }
    let s = &settings.era;
    println!("switches: reach {}, drilling {}", if s.reach { "on" } else { "off" }, if s.drilling { "on" } else { "off" });

    println!("\nthe reach by decade, m (data/reach.toml; spring pole, cable tool and rotary rig each alone, nought before its key):");
    println!(" year   shaft     pit    well  spring   cable  rotary");
    for y in history::decades().into_iter().step_by(2) {
        let m: Vec<f64> = reach::METHODS.iter().map(|k| reach::method_m(k, y)).collect();
        println!("{y:>5} {:>7.0} {:>7.0} {:>7.0} {:>7.0} {:>7.0} {:>7.0}", reach::shaft_m(y), reach::pit_m(y), reach::well_m(y), m[0], m[1], m[2]);
    }
    let f = reach::file();
    let est = |e: &str| !e.is_empty();
    let n_rec = f.reach.len();
    let n_rec_est = f.reach.iter().filter(|r| est(&r.estimated)).count();
    let n_rate = f.rate.len();
    let n_rate_est = f.rate.iter().filter(|r| est(&r.estimated)).count();
    let n_out = f.output.len();
    let n_out_est = f.output.iter().filter(|r| est(&r.estimated)).count();
    println!("\nlines resting on estimates: records {n_rec_est} of {n_rec}; drilling's numbers {n_rate_est} of {n_rate}; lifetime outputs {n_out_est} of {n_out}");

    println!("\na metre of well by each method (labour and plant h, work MJ, bits m3 of rock, casing kg):");
    for k in reach::METHODS {
        let (l, p, w, b, c) = drilling::metre(k);
        println!("  {:<16} key {}: {l:.2} h + {p:.2} h plant, {w:.0} MJ, {b:.4} m3, {c:.0} kg {}", drilling::words(k), reach::key_year(k), drilling::casing_of(k).unwrap_or("-"));
    }

    let earth_file = worlds::load(&worlds::dir().join("others").join("earth.toml"));
    let e = worlds::setup_with(&earth_file, land.as_ref(), &settings);
    let region = if let Some(l) = &land { format!("played area of seed {}", l.seed) } else { "the generic endowment".into() };
    println!("\nregion: {region}; menu {} goods, {} rows", e.m.goods.len(), e.m.rows.len());
    println!("metres a tonne of ore, typical grade, by method (- where the method never reached the band):");
    for (i, o) in e.d.ores.iter().enumerate() {
        let dt = &e.d.deposits[o.deposit];
        if o.grade != "typical" || !matches!(dt.method.as_str(), "well" | "brine") {
            continue;
        }
        let ms: Vec<String> = reach::METHODS.iter().map(|k| drilling::metres_a_kg(&e.d, i, k).map_or("-".into(), |x| format!("{:.2e}", x * 1000.0))).collect();
        println!("  {:<48} {}", o.name, ms.join("  "));
    }

    let opts = Opts { era: settings.era.clone(), ..Opts::default() };
    let t = std::time::Instant::now();
    let solves = history::run_with(&e.m, &e.top, &e.d, &e.pr, &opts);
    println!("\nthe run: 31 decades in {:.1} s of wall time", t.elapsed().as_secs_f64());

    println!("\nenergy at its first conversion, shares, 1850 to 1900 ({region}):");
    for v in solves.iter().filter(|v| (1850..=1900).contains(&v.year)) {
        let en = history::energy_by_source(&e.m, &v.p, &v.x);
        let tot: f64 = en.values().sum();
        let parts: Vec<String> = en.iter().filter(|x| *x.1 / tot > 0.005).map(|(k, x)| format!("{k} {:.2}", x / tot)).collect();
        let og = (en.get("oil").copied().unwrap_or(0.0) + en.get("gas").copied().unwrap_or(0.0)) / tot;
        println!("  {} {} (oil and gas {:.2})", v.year, parts.join(", "), og);
    }

    println!("\nthe deepest band in use, m (the band's middle; - where none is mined):");
    println!(" year {}", GROUPS.iter().map(|g| format!("{:>9}", g.0)).collect::<String>());
    let in_use = |v: &Solve, names: &[&str]| -> Option<f64> {
        e.m.rows.iter().enumerate().filter(|(r, row)| row.class == "mine" && v.x[*r] > 1e-12).filter_map(|(_, row)| match e.m.goods[row.main].kind {
            Kind::Ore(i) if names.contains(&e.d.deposits[e.d.ores[i].deposit].name.as_str()) => Some(e.d.ores[i].depth_m),
            _ => None,
        }).fold(None, |a: Option<f64>, b| Some(a.map_or(b, |a| a.max(b))))
    };
    for v in &solves {
        let cols: String = GROUPS.iter().map(|g| in_use(v, g.1).map_or(format!("{:>9}", "-"), |d| format!("{d:>9.0}"))).collect();
        println!("{:>5}{cols}", v.year);
    }

    println!("\nwhat binds: the five largest rents by rent x use, h a unit:");
    for v in solves.iter().filter(|v| [1850, 1870, 1900, 1950, 2000].contains(&v.year)) {
        let mut b: Vec<(String, f64, f64)> =
            (0..e.m.sites.len()).filter(|&t| v.rent[t] > 0.0 && v.caps[t].is_some()).map(|t| (e.m.sites[t].name.clone(), v.rent[t], v.rent[t] * v.used[t])).collect();
        b.sort_by(|a, c| c.2.partial_cmp(&a.2).unwrap());
        let top: Vec<String> = b.iter().take(5).map(|x| format!("{} {:.2e}", x.0, x.1)).collect();
        println!("  {} ({} sites): {}", v.year, b.len(), top.join("; "));
    }

    println!("\nunmet (goods in demand nothing known can make):");
    let mut any = false;
    for v in &solves {
        if !v.unmet.is_empty() {
            any = true;
            println!("  {}: {}", v.year, v.unmet.iter().map(|&g| e.m.goods[g].name.clone()).collect::<Vec<_>>().join(", "));
        }
    }
    if !any {
        println!("  none");
    }

    // the price of a tonne of oil (gas) drawn from each band of the typical grade, h: the ore's price over the
    // oil's (gas's) share of it, at the decade's rents
    println!("\nhours a tonne of oil and of gas, typical grade, by the band's depth, at the decade's prices and rents:");
    let mut prices: Vec<(i32, &str, Vec<(f64, f64)>)> = Vec::new();
    for v in solves.iter().filter(|v| [1870, 1900, 1950].contains(&v.year)) {
        for (fluid, ty) in [("oil", "oil field"), ("gas", "natural gas field")] {
            let mut pts = Vec::new();
            for (g, good) in e.m.goods.iter().enumerate() {
                if let Kind::Ore(i) = good.kind {
                    let o = &e.d.ores[i];
                    let dt = &e.d.deposits[o.deposit];
                    if dt.name == ty && o.grade == "typical" && v.p.p[g].is_finite() {
                        let share: f64 = dt.minerals.iter().map(|m| m.1).sum();
                        pts.push((o.depth_m, v.p.p[g] * 1000.0 / share));
                    }
                }
            }
            pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            println!("  {} {fluid}: {}", v.year, if pts.is_empty() { "none within reach".into() } else { pts.iter().map(|p| format!("{:.0} m {:.2} h", p.0, p.1)).collect::<Vec<_>>().join(", ") });
            prices.push((v.year, fluid, pts));
        }
    }

    let img = draw_reach(&e, &solves, &format!("THE REACH BY DECADE AGAINST THE BANDS, {}", region.to_uppercase()));
    img.save(&out.join(format!("depth-reach-{tag}.png"))).unwrap();
    let img = draw_prices(&prices, &format!("HOURS A TONNE BY DEPTH, TYPICAL GRADE, {}", region.to_uppercase()));
    img.save(&out.join(format!("depth-prices-{tag}.png"))).unwrap();
    println!("\npictures: depth-reach-{tag}.png, depth-prices-{tag}.png in {}", out.display());
}

const W: usize = 1200;
const H: usize = 800;
const L: i64 = 110;
const R: i64 = 1160;
const T: i64 = 70;
const B: i64 = 720;

/// Depth to a row of pixels: the square root of the depth, so that the shallow bands can be seen.
fn ydepth(d: f64) -> i64 {
    T + ((d.max(0.0) / 6000.0).sqrt().min(1.0) * (B - T) as f64) as i64
}

fn xyear(y: i32) -> i64 {
    L + ((y - 1750) as f64 / 300.0 * (R - L) as f64) as i64
}

fn draw_reach(e: &Setup, solves: &[Solve], title: &str) -> Image {
    let mut img = Image::new(W, H, [250, 248, 240]);
    img.text(L as usize, 20, title, 3, [40, 40, 40]);
    // the bands, shaded in turn, with their edges labelled
    for (b, &(a, z)) in DEPTHS.iter().enumerate() {
        let c = if b % 2 == 0 { [236, 232, 220] } else { [244, 241, 232] };
        img.rect(L, ydepth(a), R, ydepth(z), c);
        img.text(10, ydepth(a).max(T) as usize, &format!("{:.0} M", a), 2, [90, 90, 90]);
    }
    img.text(10, (B - 6) as usize, "6000 M", 2, [90, 90, 90]);
    for y in (1750..=2050).step_by(50) {
        img.line(xyear(y), T, xyear(y), B, [210, 205, 195]);
        img.text((xyear(y) - 14) as usize, (B + 10) as usize, &y.to_string(), 2, [90, 90, 90]);
    }
    // the bands in use each decade, by way: a mark at the band's middle depth of each ore mined
    let col = |d: Dug| match d {
        Dug::Shaft => [150, 80, 40],
        Dug::Pit => [60, 130, 60],
        Dug::Well => [40, 80, 170],
        Dug::Surface => [120, 120, 120],
    };
    for v in solves {
        let mut seen: Vec<(Dug, i64)> = Vec::new();
        for (r, row) in e.m.rows.iter().enumerate() {
            if row.class != "mine" || v.x[r] <= 1e-12 || row.req.dug == Dug::Surface {
                continue;
            }
            let k = (row.req.dug, ydepth(row.req.depth_m));
            if seen.contains(&k) {
                continue;
            }
            seen.push(k);
            let dx = match row.req.dug {
                Dug::Shaft => -8,
                Dug::Pit => 0,
                _ => 8,
            };
            let x = xyear(v.year) + dx;
            img.rect(x - 3, k.1 - 3, x + 3, k.1 + 3, col(row.req.dug));
        }
    }
    // the three reaches, a line each: the well's widest and first, since it is the shaft's until drilling passes it
    for (way, f, w) in [(Dug::Well, reach::well_m as fn(i32) -> f64, 5), (Dug::Pit, reach::pit_m, 2), (Dug::Shaft, reach::shaft_m, 2)] {
        let mut last: Option<(i64, i64)> = None;
        for y in 1750..=2050 {
            let p = (xyear(y), ydepth(f(y)));
            if let Some(q) = last {
                img.thick(q.0, q.1, p.0, p.1, w, col(way));
            }
            last = Some(p);
        }
    }
    // the well's reach runs past the picture's floor: say from when, and how deep it goes
    if let Some(y) = (1750..=2050).find(|&y| reach::well_m(y) > 6000.0) {
        let deepest = reach::well_m(2050);
        img.text((xyear(y) + 12) as usize, (B - 22) as usize, &format!("WELL PAST 6000 M FROM {y}, TO {deepest:.0} M"), 2, col(Dug::Well));
    }
    let ly = (B + 40) as usize;
    for (i, (name, d)) in [("SHAFT", Dug::Shaft), ("PIT", Dug::Pit), ("WELL", Dug::Well)].iter().enumerate() {
        let x = L as usize + i * 150;
        img.rect(x as i64, ly as i64, x as i64 + 30, ly as i64 + 8, col(*d));
        img.text(x + 40, ly, name, 2, [60, 60, 60]);
    }
    img.text(L as usize + 470, ly, "LINES: THE REACH. SQUARES: EACH BAND MINED THAT DECADE", 2, [60, 60, 60]);
    img
}

fn draw_prices(prices: &[(i32, &str, Vec<(f64, f64)>)], title: &str) -> Image {
    let mut img = Image::new(W, H, [250, 248, 240]);
    img.text(L as usize, 20, title, 3, [40, 40, 40]);
    let all: Vec<f64> = prices.iter().flat_map(|p| p.2.iter().map(|x| x.1)).filter(|x| *x > 0.0).collect();
    if all.is_empty() {
        img.text(L as usize, 100, "NO WELL WITHIN REACH", 3, [40, 40, 40]);
        return img;
    }
    let lo = all.iter().cloned().fold(f64::INFINITY, f64::min).log10().floor();
    let hi = all.iter().cloned().fold(0.0, f64::max).log10().ceil().max(lo + 1.0);
    let xd = |d: f64| L + (d / 6000.0 * (R - L) as f64) as i64;
    let yp = |p: f64| B - ((p.log10() - lo) / (hi - lo) * (B - T) as f64) as i64;
    for dec in (lo as i32)..=(hi as i32) {
        let y = yp(10f64.powi(dec));
        img.line(L, y, R, y, [215, 210, 200]);
        img.text(10, (y - 4).max(0) as usize, &format!("1E{dec} H"), 2, [90, 90, 90]);
    }
    for &(a, _) in DEPTHS.iter() {
        img.line(xd(a), T, xd(a), B, [215, 210, 200]);
        if a != 100.0 {
            img.text(xd(a) as usize, (B + 10) as usize, &format!("{a:.0} M"), 2, [90, 90, 90]);
        }
    }
    img.text((xd(6000.0) - 50) as usize, (B + 10) as usize, "6000 M", 2, [90, 90, 90]);
    let none: Vec<String> = prices.iter().filter(|p| p.2.is_empty()).map(|p| format!("{} {}", p.1.to_uppercase(), p.0)).collect();
    if !none.is_empty() {
        img.text(L as usize, (B + 40) as usize, &format!("NONE WITHIN REACH: {}", none.join(", ")), 2, [60, 60, 60]);
    }
    let colour = |y: i32, fluid: &str| -> [u8; 3] {
        let k = match y {
            1870 => 0.35,
            1900 => 0.65,
            _ => 1.0,
        };
        let base: [f64; 3] = if fluid == "oil" { [120.0, 60.0, 20.0] } else { [30.0, 90.0, 170.0] };
        [(250.0 - (250.0 - base[0]) * k) as u8, (250.0 - (250.0 - base[1]) * k) as u8, (250.0 - (250.0 - base[2]) * k) as u8]
    };
    for (y, fluid, pts) in prices {
        let c = colour(*y, fluid);
        for w in pts.windows(2) {
            img.thick(xd(w[0].0), yp(w[0].1), xd(w[1].0), yp(w[1].1), 2, c);
        }
        for p in pts {
            img.rect(xd(p.0) - 4, yp(p.1) - 4, xd(p.0) + 4, yp(p.1) + 4, c);
        }
        // a line that another year's lies on (the same depths, each within 5 per cent) is labelled once, with
        // both years, at the later year's line, so that the earlier line hidden beneath it is named
        let same = |q: &Vec<(f64, f64)>| q.len() == pts.len() && q.iter().zip(pts.iter()).all(|(a, b)| a.0 == b.0 && (a.1 / b.1 - 1.0).abs() < 0.05);
        if prices.iter().any(|o| o.1 == *fluid && o.0 > *y && same(&o.2)) {
            continue;
        }
        let years: Vec<String> = prices.iter().filter(|o| o.1 == *fluid && o.0 <= *y && same(&o.2)).map(|o| o.0.to_string()).collect();
        if let Some(p) = pts.last() {
            img.text((xd(p.0) + 8) as usize, (yp(p.1) - 4) as usize, &format!("{} {}", fluid.to_uppercase(), years.join(" AND ")), 2, c);
        }
    }
    img
}
