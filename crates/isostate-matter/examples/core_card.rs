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

use isostate_matter::era;
use isostate_matter::principles::{self, Settings};
use isostate_matter::solve::{self, Joint};
use isostate_matter::{history, inventions};
use isostate_matter::templates::{self, EARTH_H, H_GRID, LOCK_LIFT, TUNNEL_COVER, TUNNEL_LEN_KM, BRIDGE_SPANS, BRIDGE_KINDS};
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
    // timber's wall: the height at which the windward leg's pull reaches what one splice of the largest stick
    // holds (templates::timber_wall, data/timber.toml), on a deck of 20 m (arches, girders) and of 200 m (trusses)
    let q = 0.5 * d.world.air_density * settings.design_wind_m_s.powi(2) * 1.3;
    let iron_st = pr.mat(&isostate_matter::materials::timber().splice.iron).map(|i| i.st()).unwrap_or(0.0);
    for k in ["hardwood", "softwood"] {
        let Some(mt) = pr.mat(k) else { continue };
        let st = mt.stick().unwrap();
        say(format!("timber's wall, {}: {:.0} m on a deck of 20 m, {:.0} m on trusses of 200 m (a stick {:.2} m square and {:.1} m long; a splice holds {:.2} MN)",
            mt.name, templates::timber_wall(mt, q, settings.deck_t_m, g, 20.0, iron_st), templates::timber_wall(mt, q, settings.deck_t_m, g, 200.0, iron_st), st.side_m, st.length_m, mt.splice_holds(iron_st) / 1e6));
    }
    say(format!("   the tallest timber trestle built, a ruler: {:.0} m", isostate_matter::materials::timber().ruler.tallest_trestle_m));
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
        // (the viaduct's table is on H_GRID[2..], from 10 m: read at its heights, not by H_GRID's indices, which
        // until 11 December 2026 printed the 50, 100, 200, 700 and 2,000 m prices under 20 to 1,000 m)
        say(format!("   a metre, hand-months: viaduct 20 m {:.2}, 50 m {:.2}, 100 m {:.1}, 300 m {:.1}, 1000 m {:.1}; bank 10 m {:.2}, 30 m {:.2}, 50 m {:.2}; rock cutting 30 m {:.2}, 67 m {:.2}; tunnel (sandstone, 60 m2) 1 km {:.2}, 5 km {:.2}, 20 km {:.2}; bridge 30 m {:.1}, 100 m {:.1}; earth a m3 {:.4}; track a metre a million tonnes {:.3}",
            interp(&tab.viaduct, &vgrid, 20.0) / HOURS_A_MONTH, interp(&tab.viaduct, &vgrid, 50.0) / HOURS_A_MONTH, interp(&tab.viaduct, &vgrid, 100.0) / HOURS_A_MONTH,
            interp(&tab.viaduct, &vgrid, 300.0) / HOURS_A_MONTH, interp(&tab.viaduct, &vgrid, 1000.0) / HOURS_A_MONTH,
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
    // (docs/rules/rail-course.md, "What it measured")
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
    // a viaduct a metre by the material of its piers, at three steps (the wall's picture reads it)
    let by_mat = by_material(&m, &pr, &settings, &vgrid);
    say("\nviaducts by the material of their piers, hand-months a metre (208 hours), each held to its material (principles::allowed_only):".into());
    for (step, rows) in &by_mat {
        for (name, vals) in rows {
            let tallest = vgrid.iter().zip(vals).filter(|x| x.1.is_finite()).map(|x| *x.0).fold(0.0, f64::max);
            say(format!("  {step} {:<34} 20 m {:>8.2}, 50 m {:>8.2}, 100 m {:>8.2}, 300 m {:>8.2}, 1000 m {:>9.2}; tallest priced {}", name,
                interp(vals, &vgrid, 20.0) / HOURS_A_MONTH, interp(vals, &vgrid, 50.0) / HOURS_A_MONTH, interp(vals, &vgrid, 100.0) / HOURS_A_MONTH,
                interp(vals, &vgrid, 300.0) / HOURS_A_MONTH, interp(vals, &vgrid, 1000.0) / HOURS_A_MONTH, if tallest > 0.0 { format!("{} m", fmt(tallest)) } else { "none".into() }));
        }
    }

    let works = ten_works(&d, &settings, &mut say);
    extremes(&d, &settings, &mut say);
    if let Some(dir) = out {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        let mut f = std::fs::File::create(dir.join(format!("card-g{g}.txt"))).unwrap();
        f.write_all(text.as_bytes()).unwrap();
        picture(&tables, &vgrid, g, &dir.join(format!("matter-4-card-g{g}.png")));
        // the table by material, for a later run's picture of before and after
        let mut t = String::new();
        for (step, rows) in &by_mat {
            for (name, vals) in rows {
                t.push_str(&format!("{step}\t{name}\t{}\n", vals.iter().map(|v| format!("{v:e}")).collect::<Vec<_>>().join("\t")));
            }
        }
        std::fs::write(dir.join(format!("by-material-g{g}.tsv")), t).unwrap();
        let before = rest.iter().position(|a| a == "--before").and_then(|i| rest.get(i + 1)).map(|b| read_by_material(&std::path::Path::new(b).join(format!("by-material-g{g}.tsv"))));
        material_picture(&by_mat, before.as_ref(), &vgrid, g, &dir.join(format!("matter-timber-wall-g{g}.png")));
        works_picture(&works, g, &dir.join(format!("matter-ten-works-g{g}.png")));
    }
}

/// The materials the wall's picture and table show, by the crate's keys.
const BY_MAT: [&str; 6] = ["hardwood", "softwood", "brickwork_lime", "ashlar", "wrought_iron", "steel_080"];

/// A metre of viaduct on the grid with its piers held to each material, at 1750, 1850 and 1900: the recursion
/// with the viaduct's rows of other materials taken out (`principles::allowed_only`), the deck at its cheapest.
fn by_material(m: &isostate_matter::menu::Menu, pr: &principles::Principles, s: &Settings, vgrid: &[f64]) -> Vec<(String, Vec<(String, Vec<f64>)>)> {
    let rent = principles::rents(m, s);
    let mut out = Vec::new();
    for step in ["1750", "1850", "1900"] {
        let cap = principles::step(step);
        let mut rows = Vec::new();
        for k in BY_MAT {
            let Some(&mi) = pr.mat_index.get(k) else { continue };
            let allowed = principles::allowed_only(m, pr, &cap, "viaduct", mi);
            let p = solve::recursion(m, &allowed, Joint::Whole, &rent, 50_000);
            let vals: Vec<f64> = vgrid.iter().map(|h| m.good(&format!("prod:viaduct:{}", fmt(*h))).map(|g| p.p[g]).unwrap_or(f64::INFINITY)).collect();
            rows.push((pr.mats[mi].name.clone(), vals));
        }
        out.push((step.to_string(), rows));
    }
    out
}

fn read_by_material(path: &std::path::Path) -> Vec<(String, Vec<(String, Vec<f64>)>)> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut out: Vec<(String, Vec<(String, Vec<f64>)>)> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let vals: Vec<f64> = f[2..].iter().map(|v| v.parse().unwrap()).collect();
        if out.last().map(|x| x.0 != f[0]).unwrap_or(true) {
            out.push((f[0].to_string(), Vec::new()));
        }
        out.last_mut().unwrap().1.push((f[1].to_string(), vals));
    }
    out
}

// ------------------------------------------------------------------------------------------ the ten works

/// One of the railway's price list's ten works, as data/works.toml gives it with its sources.
#[derive(serde::Deserialize, Clone, Debug)]
pub struct Work {
    pub name: String,
    pub kind: String,
    pub year: i32,
    pub length_m: f64,
    #[serde(default)]
    pub height_m: f64,
    #[serde(default)]
    pub material: String,
    #[serde(default)]
    pub bores: f64,
    #[serde(default)]
    pub rock: String,
    pub list_hm: f64,
    #[allow(dead_code)]
    pub wage: String,
    #[serde(default)]
    pub floor: bool,
    pub day_lo: f64,
    pub day_hi: f64,
}

#[derive(serde::Deserialize)]
struct WorksFile {
    work: Vec<Work>,
}

/// A work priced in one reading: hours a metre of the work, the material chosen, and its deck if a viaduct.
#[derive(Clone, Debug)]
pub struct Reading {
    pub hours_m: f64,
    pub mat: String,
    pub deck: String,
}

/// A work in both readings.
pub struct Priced {
    pub work: Work,
    pub own: Reading,
    pub cheap: Reading,
}

impl Priced {
    /// The list's figure as hours a metre of the work, at a working day of `day` hours: its hand-months a metre
    /// (a viaduct's for each metre of its height) over 22 working days.
    pub fn list_h(&self, day: f64) -> f64 {
        let w = &self.work;
        let per_m = if w.kind == "viaduct" { w.list_hm * w.height_m } else { w.list_hm };
        per_m * 22.0 * day
    }
    /// Card over list, at the long day (the low ratio) and the short (the high).
    pub fn ratios(&self, r: &Reading) -> (f64, f64) {
        (r.hours_m / self.list_h(self.work.day_hi), r.hours_m / self.list_h(self.work.day_lo))
    }
}

/// The covers a work is read at, from the price list where it gives one (docs/rules/rail-course.md, "The price
/// list": Blea Moor's "150 m of cover"). A work with none is read on the tunnels that stand for shafts from 200 m,
/// as before matter-cover: neither the list nor data/works.toml gives the other five tunnels' covers.
pub fn cover_of(w: &Work) -> Option<f64> {
    if w.name.starts_with("Blea Moor") { Some(150.0) } else { None }
}

/// A price on the cover grid, read between its points in the logarithm (examples/cover.rs's `on_cover`):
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

/// The ten works of the railway's price list (docs/rules/rail-course.md, "The price list"), each at its year on
/// the menu with inventions (`inventions::build`), at its size, in its own material (brick or stone piers on
/// arches of the same, a brick-lined bore) and again at the card's cheapest, set against its own figure in the
/// list. The card's hours become the list's hand-months by the working day of the hand whose wage the list used,
/// 22 days a month, at each end of the day the sources give (data/works.toml). Its own section, so that later
/// mends re-run it as it is (matter-mended's since 15 December 2026).
///
/// The year's menu is era's entry at the work's year (`era::step_prices` on `history::capability_with(year)`:
/// the year priced with every switch off stands for the decade before, then the year's menu to its fixed
/// point), so `--set p.era.*` reaches every work; both readings are the recursion on that menu. With every
/// switch off the year's menu is the menu itself and the readings are what they were. A tunnel with a cover
/// (`cover_of`) is read on matter-cover's tunnels at that cover.
pub fn ten_works(d: &Data, s: &Settings, say: &mut dyn FnMut(String)) -> Vec<Priced> {
    let f: WorksFile = toml::from_str(include_str!("../data/works.toml")).unwrap_or_else(|e| panic!("works.toml: {e}"));
    let (m0, pr, top) = inventions::build(d, s);
    let vgrid: Vec<f64> = H_GRID[2..].to_vec();
    say(format!("\nthe ten works of the railway's price list, each at its year on the menu with inventions ({} goods, {} rows), at its size, in its own material and at the card's cheapest;", m0.goods.len(), m0.rows.len()));
    say(format!("each year's menu through era's entry ({}); card over list at the long and the short end of the working day (hours a day in brackets); most of the card's rows are unread (data/SOURCES.md's marks), so are these ratios:",
        if s.era.any() { format!("{:?}", s.era) } else { "every switch off".into() }));
    let mut out = Vec::new();
    for w in f.work {
        let cap = history::capability_with(w.year, &top, &s.era);
        let at = era::step_prices(&m0, d, &pr, &cap);
        let m: &isostate_matter::menu::Menu = &at.menu;
        let rent = principles::rents(m, s);
        // the readings' allowed rows: in its own material, and every row
        let own_allowed = if w.kind == "viaduct" {
            let mi = pr.mat_index[&w.material];
            let mut a = principles::allowed_only(m, &pr, &cap, "viaduct", mi);
            // brick or stone piers on arches of the same: the viaduct's arch-decked rows, the arch's rows of the material
            for (ri, info) in &pr.info {
                if (info.template == "viaduct" && !info.label.starts_with("prod:arch:")) || (info.template == "arch" && info.mat != Some(mi)) {
                    a[*ri] = false;
                }
            }
            a
        } else if cover_of(&w).is_some() {
            // at a cover the bore's rows carry no material of their own; its ring does: brick rings only
            let mi = pr.mat_index["brickwork_lime"];
            let mut a = m.allowed(&cap);
            for (ri, info) in &pr.info {
                if info.template == "tunnel" && info.mat.is_some() && info.mat != Some(mi) {
                    a[*ri] = false;
                }
            }
            a
        } else {
            principles::allowed_only(m, &pr, &cap, "tunnel", pr.mat_index["brickwork_lime"])
        };
        let cover = cover_of(&w);
        let read = |allowed: &[bool]| -> Reading {
            let p = solve::recursion(m, allowed, Joint::Whole, &rent, 50_000);
            let price = |k: &str| m.good(k).map(|g| p.p[g]).unwrap_or(f64::INFINITY);
            let name_of = |g: Option<usize>| g.and_then(|g| principles::material_of(m, &pr, &p, g)).map(|i| pr.mats[i].name.clone()).unwrap_or("none".into());
            if w.kind == "viaduct" {
                let vals: Vec<f64> = vgrid.iter().map(|h| price(&format!("prod:viaduct:{}", fmt(*h)))).collect();
                let key = format!("prod:viaduct:{}", fmt(templates::at_or_above(&vgrid, w.height_m)));
                let g = m.good(&key);
                let deck = g.and_then(|g| p.best[g]).and_then(|ri| m.rows[ri].ins.first().copied()).map(|(dg, _)| {
                    let mat = name_of(Some(dg));
                    format!("{} of {mat}", m.goods[dg].name)
                }).unwrap_or("none".into());
                Reading { hours_m: interp(&vals, &vgrid, w.height_m), mat: name_of(g), deck }
            } else {
                let bore = if w.bores >= 2.0 { 30.0 } else { 60.0 };
                // at its cover where it has one (between the cover grid's points in the logarithm), else the tunnels
                // that stand for shafts from 200 m
                let at_len = |l: f64| -> f64 {
                    match cover {
                        Some(c) => on_cover(&TUNNEL_COVER.iter().map(|cv| price(&format!("prod:tunnel:{}:{}:{}:{}", w.rock, fmt(bore), fmt(l), fmt(*cv)))).collect::<Vec<f64>>(), c),
                        None => price(&format!("prod:tunnel:{}:{}:{}", w.rock, fmt(bore), fmt(l))),
                    }
                };
                let vals: Vec<f64> = TUNNEL_LEN_KM.iter().map(|l| at_len(*l)).collect();
                let len_key = fmt(templates::at_or_above(&TUNNEL_LEN_KM, w.length_m / 1000.0));
                // the material named: at a cover, its ring's (at the grid's cover at or above)
                let key = match cover {
                    Some(c) => format!("prod:tunnel_lining:{}:{}:{}", w.rock, fmt(bore), fmt(templates::at_or_above(&TUNNEL_COVER, c))),
                    None => format!("prod:tunnel:{}:{}:{}", w.rock, fmt(bore), len_key),
                };
                let lined = if w.rock == "granite" { ", unlined".to_string() } else { String::new() };
                Reading { hours_m: interp(&vals, &TUNNEL_LEN_KM, w.length_m / 1000.0) * w.bores.max(1.0), mat: format!("{}{lined}", name_of(m.good(&key))), deck: String::new() }
            }
        };
        let own = read(&own_allowed);
        let cheap = read(&m.allowed(&cap));
        if s.era.passes() {
            say(format!("  ({} at {}: the year's menu settled in {} rounds{})", w.name, w.year, at.rounds, if at.settled { "" } else { ", NOT settled" }));
        }
        let pw = Priced { work: w.clone(), own, cheap };
        let size = if w.kind == "viaduct" {
            format!("{:.0} m long, priced at {} m{}", w.length_m, w.height_m, if w.name.starts_with("Lockwood") { " (its average)" } else { "" })
        } else {
            format!("{:.0} m in {}, {}, {}", w.length_m, w.rock, if w.bores >= 2.0 { "a single bore of 30 m2 counted twice" } else { "a double bore of 60 m2" },
                match cover { Some(c) => format!("at {c:.0} m of cover (the price list's)"), None => "its cover not given: shafts from 200 m".into() })
        };
        let (ol, oh) = pw.ratios(&pw.own);
        let (cl, ch) = pw.ratios(&pw.cheap);
        say(format!("  {:<22} {} {}: list {} hand-months a metre{}", w.name, w.year, size, if w.kind == "viaduct" { format!("{:.2} x {} m = {:.1}", w.list_hm, w.height_m, w.list_hm * w.height_m) } else { format!("{:.1}", w.list_hm) },
            if w.floor { " (a floor)" } else { "" }));
        say(format!("      own material: {:.1} to {:.1} hand-months a metre ({} to {} h), ratio {:.2} to {:.2}; {}{}", pw.own.hours_m / 22.0 / w.day_hi, pw.own.hours_m / 22.0 / w.day_lo, w.day_hi, w.day_lo, ol, oh,
            pw.own.mat, if pw.own.deck.is_empty() { String::new() } else { format!(", deck {}", pw.own.deck) }));
        say(format!("      the cheapest: {:.1} to {:.1} hand-months a metre, ratio {:.2} to {:.2}; {}{}", pw.cheap.hours_m / 22.0 / w.day_hi, pw.cheap.hours_m / 22.0 / w.day_lo, cl, ch,
            pw.cheap.mat, if pw.cheap.deck.is_empty() { String::new() } else { format!(", deck {}", pw.cheap.deck) }));
        out.push(pw);
    }
    // the medians, the ranges and the round's ruler: the median within 0.5 to 2, none outside 0.33 to 3
    let summary = |label: &str, pick: &dyn Fn(&Priced) -> f64| -> String {
        let mut v: Vec<f64> = out.iter().map(pick).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let n = v.len();
        let med = if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 };
        let inside = med >= 0.5 && med <= 2.0;
        let out_of = v.iter().filter(|x| !(**x >= 0.33 && **x <= 3.0)).count();
        format!("  {label}: median {med:.2}, range {:.2} to {:.2}; the ruler: median {} 0.5 to 2, {out_of} of {n} outside 0.33 to 3", v[0], v[n - 1], if inside { "within" } else { "outside" })
    };
    say("the ten together (Blea Moor's list figure is a floor, so its ratio is a ceiling):".into());
    say(summary("own material, the long day", &|p: &Priced| p.ratios(&p.own).0));
    say(summary("own material, the short day", &|p: &Priced| p.ratios(&p.own).1));
    say(summary("the cheapest, the long day", &|p: &Priced| p.ratios(&p.cheap).0));
    say(summary("the cheapest, the short day", &|p: &Priced| p.ratios(&p.cheap).1));
    out
}

/// One extreme priced: the step, the kind and its size, the card at its cheapest and in its own material
/// (brick piers on brick arches; a tunnel has its cheapest only), and the list's straight line, hand-months
/// (208 hours) a metre of length.
#[derive(Clone, Debug)]
pub struct Extreme {
    pub step: String,
    pub kind: String,
    pub size_m: f64,
    pub what: String,
    pub cheap_hm: f64,
    pub own_hm: f64,
    pub list_hm: f64,
}

/// The extremes the game's railway builds (docs/rules/rail-course.md, "What the bank measured": viaducts to
/// 2,358 m from 1950, tunnels under 1,709 m of rock by 1850 and 2,415 to 2,843 m by 1900 and 2050), and
/// history's tallest and deepest beside them: the Viaduc des Fades (1901 to 1909, rail 132.5 m over the valley,
/// masonry piers; French Wikipedia, read 15 December 2026), the Simplon (2,150 m of cover, 1898 to 1905) and
/// the Gotthard base tunnel (2,450 m, 1999 to 2011; both as docs/designs/matter-cover.md read them). Each a
/// metre, at the steps 1850, 1900 and 2000 (for 2050) through era's entry, beside the list's straight lines:
/// 0.90 hand-months a metre of length for each metre of a viaduct's height, and 20.9 a metre of tunnel with
/// 0.0111 more for each metre of cover. Tunnels are read 60 m2 and 5 km long, in granite and in sandstone.
pub fn extremes(d: &Data, s: &Settings, say: &mut dyn FnMut(String)) -> Vec<Extreme> {
    let (m0, pr, _top) = inventions::build(d, s);
    let vgrid: Vec<f64> = H_GRID[2..].to_vec();
    let heights = [(47.0, "the core's threshold"), (132.5, "the Viaduc des Fades, 1909"), (1067.0, "the game's tallest to 1850 and 1900, settled"), (1912.0, "the game's tallest to 2050, settled"),
        (2358.0, "the game's tallest of all, from 1950")];
    let covers = [(150.0, "Blea Moor, 1875"), (1709.0, "the game's deepest by 1850"), (2150.0, "the Simplon, 1905"), (2450.0, "the Gotthard base tunnel, 2011"), (2843.0, "the game's deepest by 1900 and 2050")];
    say(format!("\nthe extremes the game's railway builds, a metre in hand-months of 208 hours, the card through era's entry ({}) against the list's straight lines:",
        if s.era.any() { "the switches set" } else { "every switch off" }));
    let mut out = Vec::new();
    for step in ["1850", "1900", "2000"] {
        let cap = era::step_capability(principles::step(step), &s.era);
        let at = era::step_prices(&m0, d, &pr, &cap);
        let m: &isostate_matter::menu::Menu = &at.menu;
        let rent = principles::rents(m, s);
        let cheap = solve::recursion(m, &m.allowed(&cap), Joint::Whole, &rent, 50_000);
        let mi = pr.mat_index["brickwork_lime"];
        let mut own_a = principles::allowed_only(m, &pr, &cap, "viaduct", mi);
        for (ri, info) in &pr.info {
            if (info.template == "viaduct" && !info.label.starts_with("prod:arch:")) || (info.template == "arch" && info.mat != Some(mi)) {
                own_a[*ri] = false;
            }
        }
        let own = solve::recursion(m, &own_a, Joint::Whole, &rent, 50_000);
        let vals = |p: &isostate_matter::solve::Prices| -> Vec<f64> { vgrid.iter().map(|h| m.good(&format!("prod:viaduct:{}", fmt(*h))).map(|g| p.p[g]).unwrap_or(f64::INFINITY)).collect() };
        let (vc, vo) = (vals(&cheap), vals(&own));
        say(format!("  step {step} ({} rounds{}):", at.rounds, if at.settled { "" } else { ", NOT settled" }));
        for (h, what) in heights {
            let (c, o) = (interp(&vc, &vgrid, h) / HOURS_A_MONTH, interp(&vo, &vgrid, h) / HOURS_A_MONTH);
            let l = 0.90 * h;
            say(format!("    viaduct {h:>6.1} m ({what}): card {} cheapest, {} in brick; the list {l:.1}; card over list {} and {}", fmt2(c), fmt2(o), fmt2(c / l), fmt2(o / l)));
            out.push(Extreme { step: step.into(), kind: "viaduct".into(), size_m: h, what: what.into(), cheap_hm: c, own_hm: o, list_hm: l });
        }
        for rock in ["granite", "sandstone"] {
            for (cv, what) in covers {
                let v: Vec<f64> = TUNNEL_COVER.iter().map(|x| m.good(&format!("prod:tunnel:{rock}:60:5:{}", fmt(*x))).map(|g| cheap.p[g]).unwrap_or(f64::INFINITY)).collect();
                let c = on_cover(&v, cv) / HOURS_A_MONTH;
                let l = 20.9 + 0.0111 * cv;
                say(format!("    tunnel in {rock} under {cv:>6.0} m ({what}): card {} cheapest; the list {l:.1}; card over list {}", fmt2(c), fmt2(c / l)));
                out.push(Extreme { step: step.into(), kind: format!("tunnel, {rock}"), size_m: cv, what: what.into(), cheap_hm: c, own_hm: f64::NAN, list_hm: l });
            }
        }
    }
    out
}

/// A number to three significant figures or so, "none" where the card has no price.
fn fmt2(x: f64) -> String {
    if !x.is_finite() {
        "none".into()
    } else if x.abs() >= 100.0 {
        format!("{x:.0}")
    } else if x.abs() >= 1.0 {
        format!("{x:.2}")
    } else {
        format!("{x:.3}")
    }
}

/// Hand-months a metre of viaduct against its height, by the material of its piers, at 1750 and 1850: after
/// the wall solid, before it (where a run before the wall is given) dashed and thin; timber's tallest priced
/// height marked.
fn material_picture(now: &[(String, Vec<(String, Vec<f64>)>)], before: Option<&Vec<(String, Vec<(String, Vec<f64>)>)>>, vgrid: &[f64], g: f64, path: &std::path::Path) {
    use isostate_matter::picture::{palette, Image};
    let (w, h) = (1700usize, 860usize);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(40, 16, &format!("A METRE OF VIADUCT BY THE MATERIAL OF ITS PIERS: HAND-MONTHS (208 H) AGAINST HEIGHT, LOG BOTH WAYS, G = {g}"), 3, [20, 20, 20]);
    img.text(40, 44, if before.is_some() { "SOLID: WITH TIMBER'S WALL. DASHED: BEFORE IT. GREY UPRIGHTS: TIMBER'S TALLEST PRICED HEIGHT (OAK, PINE)" } else { "SOLID: AS PRICED NOW. GREY UPRIGHTS: TIMBER'S TALLEST PRICED HEIGHT" }, 2, [90, 90, 90]);
    let (lx0, lx1, ly0, ly1) = (1.0f64, 4.0f64, -2.0f64, 4.0f64);
    for (pi, step) in ["1750", "1850"].iter().enumerate() {
        let Some((_, rows)) = now.iter().find(|x| x.0 == *step) else { continue };
        let (x0, y0, x1, y1) = (110 + pi as i64 * 800, 110i64, 110 + pi as i64 * 800 + 700, 720i64);
        let px = |x: f64| x0 + ((x.log10() - lx0) / (lx1 - lx0) * (x1 - x0) as f64) as i64;
        let py = |y: f64| y1 - ((y.log10().clamp(ly0, ly1) - ly0) / (ly1 - ly0) * (y1 - y0) as f64) as i64;
        for e in (lx0 as i32)..=(lx1 as i32) {
            let x = px(10f64.powi(e));
            img.line(x, y0, x, y1, [228, 228, 228]);
            img.text(x as usize - 14, y1 as usize + 12, &format!("{} M", 10i64.pow(e as u32)), 2, [60, 60, 60]);
        }
        for e in (ly0 as i32)..=(ly1 as i32) {
            let y = py(10f64.powi(e));
            img.line(x0, y, x1, y, [228, 228, 228]);
            img.text(x0 as usize - 60, y as usize - 6, &format!("1E{e}"), 2, [60, 60, 60]);
        }
        img.text(x0 as usize + 280, 80, step, 4, [20, 20, 20]);
        let curve = |img: &mut Image, vals: &[f64], c: [u8; 3], dashed: bool| {
            // points off the top are left out, not drawn at the edge
            let pts: Vec<(i64, i64)> = vgrid.iter().zip(vals).filter(|p| p.1.is_finite() && (p.1 / HOURS_A_MONTH).log10() <= ly1).map(|(x, y)| (px(*x), py(y / HOURS_A_MONTH))).collect();
            for w2 in pts.windows(2) {
                if dashed {
                    let (dx, dy) = ((w2[1].0 - w2[0].0) as f64, (w2[1].1 - w2[0].1) as f64);
                    let len = (dx * dx + dy * dy).sqrt().max(1.0);
                    let mut t = 0.0;
                    while t < len {
                        let t1 = (t + 7.0).min(len);
                        let at = |u: f64| (w2[0].0 + (dx * u / len) as i64, w2[0].1 + (dy * u / len) as i64);
                        let (a, b) = (at(t), at(t1));
                        img.thick(a.0, a.1, b.0, b.1, 2, c);
                        t += 13.0;
                    }
                } else {
                    img.thick(w2[0].0, w2[0].1, w2[1].0, w2[1].1, 3, c);
                }
            }
            if !dashed {
                for p in &pts {
                    img.rect(p.0 - 3, p.1 - 3, p.0 + 4, p.1 + 4, c);
                }
            }
        };
        for (mi, (name, vals)) in rows.iter().enumerate() {
            let c = palette(mi);
            if let Some(b) = before.and_then(|b| b.iter().find(|x| x.0 == *step)).and_then(|x| x.1.iter().find(|r| r.0 == *name)) {
                curve(&mut img, &b.1, c, true);
            }
            curve(&mut img, vals, c, false);
            if name.starts_with("timber") {
                let tallest = vgrid.iter().zip(vals).filter(|x| x.1.is_finite()).map(|x| *x.0).fold(0.0, f64::max);
                if tallest > 0.0 && tallest < 10_000.0 {
                    img.thick(px(tallest), y0, px(tallest), y1, 2, [160, 160, 160]);
                    img.text(px(tallest) as usize + 6, y0 as usize + 8 + mi * 18, &format!("{} M", fmt(tallest)), 2, c);
                }
            }
            if pi == 0 {
                let ly = 760 + (mi as i64 / 3) * 26;
                let lx = 110 + (mi as i64 % 3) * 520;
                img.rect(lx, ly, lx + 30, ly + 12, c);
                img.text(lx as usize + 40, ly as usize, name, 2, c);
            }
        }
        img.frame(x0, y0, x1, y1, [40, 40, 40]);
    }
    img.text(620, 838, "HEIGHT OF THE VIADUCT", 2, [40, 40, 40]);
    img.save(path).unwrap();
    eprintln!("{}", path.display());
}

/// The ten works' ratios, card over list, on a logarithm: in their own material (filled) and at the card's
/// cheapest (hollow), each a bar from the long working day to the short; the round's ruler shaded (0.33 to 3
/// light, 0.5 to 2 darker).
fn works_picture(works: &[Priced], g: f64, path: &std::path::Path) {
    use isostate_matter::picture::Image;
    let (w, h) = (1400usize, 120 + works.len() * 56 + 90);
    let mut img = Image::new(w, h, [255, 255, 255]);
    img.text(30, 16, &format!("THE TEN WORKS: MATTER'S CARD OVER THE PRICE LIST, LOG SCALE, G = {g}"), 3, [20, 20, 20]);
    img.text(30, 44, "FILLED: IN ITS OWN MATERIAL. HOLLOW: AT THE CARD'S CHEAPEST. EACH BAR RUNS FROM THE LONG WORKING DAY TO THE SHORT", 2, [90, 90, 90]);
    img.text(30, 64, "SHADED: THIS ROUND'S RULER, 0.5 TO 2 (DARK) AND 0.33 TO 3 (LIGHT). BLEA MOOR'S LIST FIGURE IS A FLOOR", 2, [90, 90, 90]);
    let (x0, x1) = (360i64, 1360i64);
    let (y0, y1) = (100i64, 100 + works.len() as i64 * 56);
    let (l0, l1) = (-3.0f64, 1.0f64);
    let px = |r: f64| x0 + ((r.log10().clamp(l0, l1) - l0) / (l1 - l0) * (x1 - x0) as f64) as i64;
    img.rect(px(0.33), y0, px(3.0), y1, [236, 244, 236]);
    img.rect(px(0.5), y0, px(2.0), y1, [206, 230, 206]);
    for r in [0.001, 0.01, 0.1, 1.0, 10.0] {
        let x = px(r);
        img.line(x, y0, x, y1, if r == 1.0 { [80, 80, 80] } else { [210, 210, 210] });
        img.text(x as usize - 12, y1 as usize + 10, &format!("{r}"), 2, [60, 60, 60]);
    }
    for (i, pw) in works.iter().enumerate() {
        let yc = y0 + 28 + i as i64 * 56;
        let c = if pw.work.kind == "tunnel" { [31, 119, 180] } else { [214, 39, 40] };
        img.text(30, yc as usize - 6, &pw.work.name, 2, [30, 30, 30]);
        for (k, r) in [&pw.own, &pw.cheap].iter().enumerate() {
            let (lo, hi) = pw.ratios(r);
            if !lo.is_finite() {
                continue;
            }
            let y = yc - 8 + k as i64 * 16;
            img.thick(px(lo), y, px(hi), y, 3, c);
            if k == 0 {
                img.rect(px(lo) - 5, y - 5, px(lo) + 6, y + 6, c);
                img.rect(px(hi) - 5, y - 5, px(hi) + 6, y + 6, c);
            } else {
                img.frame(px(lo) - 5, y - 5, px(lo) + 5, y + 5, c);
                img.frame(px(hi) - 5, y - 5, px(hi) + 5, y + 5, c);
            }
            // the material chosen, its name up to the first bracket
            let short: String = r.mat.split('(').next().unwrap_or("").trim().to_string();
            img.text(px(hi) as usize + 12, y as usize - 4, &short, 1, [90, 90, 90]);
        }
    }
    img.frame(x0, y0, x1, y1, [40, 40, 40]);
    img.text(700, h - 40, "CARD OVER LIST (BLUE: TUNNELS, RED: VIADUCTS)", 2, [40, 40, 40]);
    img.save(path).unwrap();
    eprintln!("{}", path.display());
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
