//! How much of a planet's land is lowland, and how level it is, against
//! Earth's (docs/designs/globe.md, "The lowland's rulers"): one line a planet
//! and an arm, on planets 1 to 8 and the gate's eight areas.
//!
//!     cargo run --profile work -p isostate-core --example lowland -- --cache DIR --out DIR
//!         [--planets 1-8,gate] [--arms "today:;arcs:arc_yield_km=0.8,arc_bump_m=0"]
//!         [--year 1800] [--against DIR] [--names]
//!
//! An arm is a name and the globe's settings it turns (`Settings::set`'s
//! names, on top of the planet's own knobs, as the gate's planet 12 has
//! `radius=220`); `today:` is the planet as the game comes. For each planet
//! and arm it makes the planet and wears it (a minute or two on all threads),
//! measures the whole planet, finds the played area as the game finds it and
//! keeps that area in `--cache`/ARM under the name the game gives the planet
//! as it comes, so that the game, pointed at that folder, plays the arm's
//! land. Then it starts the game there under the game's rules (six families,
//! the settled start) and plays it to `--year` (1800), on a thread of its own
//! while the next planet is made. Nothing of the game's own is changed:
//! everything here reads.
//!
//! The rulers. On the whole planet (the worn land at its finest, about 460 m,
//! each cell by its area, ice left out):
//! - land under 200 m and under 500 m, its median height, land over 1, 2
//!   and 3 km;
//! - copper and gold within 300 m of the surface (shares of the plates' land),
//!   and limestone and chalk at the surface (share of the worn land);
//! - the islands of 50 to 5,000 km² (the plates' land), and the young ranges'
//!   mean worn height (land the last era thickened by 5 km or more);
//! - the 500 m wear's books (`Worn::books`), km³: rock worn, cover kept on
//!   land, brought to the sea, laid on the delta's front, sent to the deep,
//!   and dust.
//!
//! - the high land by the cause of its crust: the land over 1, 2 and 3 km,
//!   each cell by its area, split by what thickened the plates' cell beneath
//!   it (`Era::what` and `gain_qkm` of each era, each era's gain weighed by
//!   the plates' settling since, `relax_myr`): a collision belt, an arc on a
//!   continent (an Andean margin), an arc on crust an arc made from the ocean
//!   or on the ocean floor (an island arc), a hotspot, a bell's fringe (gain
//!   in an era whose mark is none of these), or none (less than 1 km of
//!   weighed gain: the first crust, the noises, the swell); once on the worn
//!   land and once on the plates' land before the 500 m wear (the planet's
//!   `height_m`), the ice left out of both, so that the wear's part is seen
//!   apart. Where the margins shorten (`shorten`), their folding is booked as
//!   a belt's (Collision), so it is counted with the belts.
//!
//! On the played area, as the game holds it (cells of 2 km, each the mean of
//! its dry 500 m points, land where the game's terrain is; links are pairs of
//! cells side by side, east and south):
//! - land under 200 and 500 m, the median, over 1, 2 and 3 km;
//! - low links: links whose two cells both stand under 200 m, the share
//!   stepping over 53 m (1 in 37.7);
//! - level cells: land whose four links all step 20 m or less, and the share
//!   of them in the best square of 40 km (20 by 20 cells) on the area;
//! - level links at 9 km: points 9 km apart (18 of the game's 500 m points)
//!   across the area, both on land, the share stepping under 36 m (8 m a 2 km);
//! - in `--year`, the land lived on (farms, a town's ground): the share of its
//!   links stepping over 53 m, and the broad tilt, the mean step between the
//!   two cells' broad heights (each the mean of the land cells in the 5 by 5
//!   round it, 10 km) over the same links.
//!
//! Earth's numbers are printed beside them; where they come from is said where
//! they are written down (`EARTH`). They are rulers, not targets.
//!
//! With `--out` it writes `rulers.jsonl` (a line a planet and arm), and for
//! each arm `planet-SEED-ARM.png` (the whole planet, coloured by band of
//! height: under 200 m, 200 to 500, 500 to 1,000, 1 to 2 km, higher; ice
//! white) and `area-SEED-ARM.png` (the played area at 500 m, a band every
//! 50 m, alternate bands darker, so that steps read as stripes; the best
//! 40 km square outlined in red); `place-SEED-ARM.png`, the worn land at
//! 500 m over the first arm's played area, so that every arm is seen over the
//! same place; and `planets.png`, `areas.png` and `places.png`, a row a
//! planet and a column an arm.
//!
//! `--skip 6,7` leaves those planets out of `--planets`. `--fingerprints` prints each planet's fingerprints as it comes (the plates,
//! the rock, the worn land, the area handed over) and makes nothing else.
//! `--against DIR` reads the area of the planet as it comes from a folder of
//! kept planets, where it is kept, and says whether the area made here is the
//! same to the bit (the `today` arm). `--names` prints only the name each
//! planet is kept under, as the game comes, and makes nothing.
#![allow(non_snake_case)]

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use isostate_core::globeland::{self, GlobeParams};
use isostate_core::island::Island;
use isostate_core::land::USE_SECTOR0;
use isostate_core::sim;
use isostate_core::world::World;
use isostate_core::{Params, Rules};
use isostate_globe::picture::{Image, shading};
use isostate_globe::rock::{Rich, Rock};
use isostate_globe::m;
use isostate_globe::{Kind, Planet, What, Worn};

/// Earth's numbers beside the rulers, as words.
///
/// - Heights: ETOPO1, NOAA's one arc-minute grid of the ice's surface, read
///   at 20,000 points of an equal-area lattice through OpenTopoData
///   (api.opentopodata.org/v1/etopo1), land above 0 m: all land, and land
///   without Antarctica and Greenland. Over 1, 2 and 3 km from the same
///   points in bands of 0-200, 200-500, 500-1,000, 1,000-2,000, 2,000-3,000,
///   3,000-4,000 and over 4,000 m.
/// - The links: SRTM version 3 at 3 arc-seconds through OpenTopoData
///   (api.opentopodata.org/v1/srtm90m), squares of 40 km read at 500 m and
///   taken in cells of 2 km as the game takes its own: the Midlands (Leicester,
///   Coventry, Northampton), the Paris basin south of Paris, the Po plain
///   (Milan, Lodi, Pavia), the Kantō plain (Saitama), central Bohemia (east of
///   Prague), Saxony (Chemnitz), mid-Wales, the Pennines (Halifax, Burnley),
///   the Swiss plateau (Aarau, Lucerne) and the hills west of the Kantō plain.
/// - Level links at 9 km: SRTM likewise over boxes of 240 by 168 km round
///   the regions where the economies of 1750 to 1900 grew.
const EARTH: [(&str, &str); 12] = [
    ("land under 200 m", "28 % all land, 30 % without the ice sheets"),
    ("land under 500 m", "56 %, 60 %"),
    ("median height", "417 m, 376 m"),
    ("land over 1 km", "25.7 % all land, 19.9 % without the ice sheets"),
    ("land over 2 km", "11.0 %, 5.9 %"),
    ("land over 3 km", "5.0 %, 3.1 %"),
    ("low links over 53 m", "lowlands 0 to 1 %; the Pennines' valley floors 12 %"),
    ("level cells, best 40 km square", "Kantō plain 100 %, Po 98, Midlands 66, Paris 53, Bohemia 36, Saxony 13, Wales 2, Pennines 1, Swiss plateau 1"),
    ("level links at 9 km", "Paris basin 71 %, Ruhr 62, Midlands 55, Saxony 50, Pennines 44, Po 36, Kantō 36, Bohemia 32, Wales 28, Switzerland 16"),
    ("broad tilt", "lowlands 1 to 4 m a link (Midlands 4, Paris 4, Po 2, Kantō 1), Bohemia 9, Saxony 8, the Pennines 16, Kantō's hills 34"),
    ("lived on, links over 53 m", "lowlands 0 to 7 % (Midlands 0, Paris 1, Po 0, Kantō 0, Bohemia 3, Saxony 7); uplands 34 to 50 %"),
    ("copper, gold, limestone", "no ruler: what the arms may lose, counted against today"),
];

fn seeds(s: &str) -> Vec<(u64, &'static str)> {
    let mut out: Vec<(u64, &'static str)> = Vec::new();
    for part in s.split(',') {
        let more: Vec<(u64, &'static str)> = if part == "gate" {
            globeland::GATE_AREAS.iter().map(|a| (a.0, a.1)).collect()
        } else if let Some((a, b)) = part.split_once('-') {
            (a.parse::<u64>().unwrap()..=b.parse::<u64>().unwrap()).map(|v| (v, "")).collect()
        } else {
            vec![(part.parse().unwrap(), "")]
        };
        for m in more {
            if !out.contains(&m) {
                out.push(m);
            }
        }
    }
    out
}

/// The game's parameters for a planet: the game's rules, the settled start,
/// six families, the planet's own island's settings (the gate's knobs).
fn params(seed: u64, words: &str, year: i64) -> Params {
    let mut P = Rules::Game.params();
    isostate_core::landfall::set_start(&mut P, "settled").unwrap();
    P.n_families = 6;
    P.end_year = Some(year);
    if !words.is_empty() {
        Island::parse(words).unwrap().set(&mut P).unwrap();
    }
    P.seed = seed;
    P
}

// ------------------------------------------------------------------ the whole planet

#[derive(Clone, Default)]
struct Whole {
    land_share: f64,
    under200: f64,
    under500: f64,
    median: f64,
    over1k: f64,
    over2k: f64,
    over3k: f64,
    top: f64,
    /// The land over 1, 2 and 3 km by the cause of its crust (`CAUSES`), km²:
    /// on the worn land and on the plates' land before the 500 m wear.
    split_worn: [[f64; 6]; 3],
    split_plates: [[f64; 6]; 3],
    copper: f64,
    gold: f64,
    limestone: f64,
    islands: usize,
    young_m: f64,
    young_cells: usize,
    secs: f64,
    /// The 500 m wear's books summed over its grids and the flats, km³
    /// (`Worn::books`): worn, kept on land, brought to the sea, on the
    /// front, to the deep, dust.
    books: [f64; 6],
}

fn whole(p: &Planet, w: &Worn) -> Whole {
    let g = &w.grid;
    let mut v: Vec<(f32, f64)> = Vec::new();
    let (mut all, mut lime, mut surface) = (0.0, 0.0, 0.0);
    for c in 0..g.cells() {
        let a = g.area_km2(c);
        surface += a;
        if w.sea[c] || w.height_m[c] <= 0.0 {
            continue;
        }
        all += a;
        if w.ice(c) > 1.0 {
            continue;
        }
        v.push((w.height_m[c], a));
        if w.rock[c] == Rock::Limestone as u8 || w.rock[c] == Rock::Chalk as u8 {
            lime += a;
        }
    }
    let tot: f64 = v.iter().map(|x| x.1).sum();
    let share = |f: &dyn Fn(f32) -> bool| v.iter().filter(|x| f(x.0)).map(|x| x.1).sum::<f64>() / tot;
    let (u2, u5, o2) = (share(&|h| h < 200.0), share(&|h| h < 500.0), share(&|h| h > 2000.0));
    let (o1, o3) = (share(&|h| h > 1000.0), share(&|h| h > 3000.0));
    let top = v.iter().fold(0.0f64, |m, x| m.max(x.0 as f64));
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut got = 0.0;
    let median = v.iter().find(|x| {
        got += x.1;
        got >= tot / 2.0
    });
    let pg = &p.grid;
    let causes: Vec<u8> = (0..pg.cells()).map(|c| cause(p, c)).collect();
    let mut split_worn = [[0.0; 6]; 3];
    for c in 0..g.cells() {
        if w.sea[c] || w.height_m[c] <= 1000.0 || w.ice(c) > 1.0 {
            continue;
        }
        let k = causes[pg.cell_of(g.centre(c))] as usize;
        for (b, top) in [1000.0, 2000.0, 3000.0].iter().enumerate() {
            if w.height_m[c] > *top {
                split_worn[b][k] += g.area_km2(c);
            }
        }
    }
    let mut split_plates = [[0.0; 6]; 3];
    for c in 0..pg.cells() {
        if p.height_m[c] <= 1000.0 || w.ice(g.cell_of(pg.centre(c))) > 1.0 {
            continue;
        }
        for (b, top) in [1000.0, 2000.0, 3000.0].iter().enumerate() {
            if p.height_m[c] > *top {
                split_plates[b][causes[c] as usize] += pg.area_km2(c);
            }
        }
    }
    let (mut pl, mut cu, mut au) = (0.0, 0.0, 0.0);
    let e = p.settings.eras;
    let (mut young_sum, mut young_cells) = (0.0, 0);
    for c in 0..pg.cells() {
        if !p.is_land(c) {
            continue;
        }
        // the young ranges: land thickened 5 km or more in the last era, at its worn height
        if p.past[c * e + e - 1].gain_qkm >= 20 {
            young_sum += g.sample(&w.height_m, pg.centre(c)) as f64;
            young_cells += 1;
        }
        let a = pg.area_km2(c);
        pl += a;
        if p.rock.near(c, Rich::Copper) {
            cu += a;
        }
        if p.rock.near(c, Rich::Gold) {
            au += a;
        }
    }
    Whole {
        land_share: all / surface,
        under200: u2,
        under500: u5,
        median: median.map_or(0.0, |x| x.0 as f64),
        over1k: o1,
        over2k: o2,
        over3k: o3,
        top,
        split_worn,
        split_plates,
        copper: cu / pl,
        gold: au / pl,
        limestone: lime / tot,
        islands: p.landmasses().into_iter().filter(|a| (50.0..=5000.0).contains(a)).count(),
        young_m: if young_cells > 0 { young_sum / young_cells as f64 } else { 0.0 },
        young_cells,
        secs: 0.0,
        books: w.books.iter().fold([0.0; 6], |s, b| [s[0] + b.worn_km3, s[1] + b.land_km3, s[2] + b.to_sea_km3, s[3] + b.front_km3, s[4] + b.deep_km3, s[5] + b.dust_km3]),
    }
}

/// The causes of the high land's crust, in the order `cause` numbers them.
const CAUSES: [&str; 6] = ["belt", "Andean arc", "island arc", "hotspot", "fringe", "none"];

/// What thickened a cell of the plates: each era's gain (`gain_qkm`) by its
/// mark (`what`), weighed by the plates' settling since (e to the minus the
/// years since over `relax_myr`), and the cause with the most; none where
/// the weighed gain is under 1 km. An arc on continental crust is an Andean
/// margin; on crust an arc made from the ocean, or on the ocean floor, an
/// island arc.
fn cause(p: &Planet, c: usize) -> u8 {
    let s = &p.settings;
    let past = p.past_of(c);
    let e = past.len();
    let keep = m::exp(-s.era_myr / s.relax_myr);
    let mut by = [0.0f64; 5];
    for (k, r) in past.iter().enumerate() {
        let g = r.gain_qkm as f64 / 4.0;
        if g <= 0.0 {
            continue;
        }
        let i = match r.what {
            What::Collision => 0,
            What::Arc => if p.kind[c] == Kind::Continent { 1 } else { 2 },
            What::Hotspot => 3,
            _ => 4,
        };
        by[i] += g * m::powi(keep, (e - 1 - k) as i32);
    }
    if by.iter().sum::<f64>() < 1.0 {
        return 5;
    }
    (0..5).fold(0, |b, i| if by[i] > by[b] { i } else { b }) as u8
}

/// The shares of a split by cause, as words: "belt 61, Andean arc 20, ...".
fn split_words(v: &[f64; 6]) -> String {
    let t: f64 = v.iter().sum();
    if t <= 0.0 {
        return "none".into();
    }
    CAUSES.iter().zip(v).map(|(n, a)| format!("{n} {:.0}", 100.0 * a / t)).collect::<Vec<_>>().join(", ")
}

/// The whole planet in latitude and longitude, coloured by band of height.
fn planet_picture(w: &Worn, pw: usize, ph: usize) -> Image {
    let g = &w.grid;
    let shade = shading(g, &w.height_m, pw, ph, 20.0);
    let mut img = Image::new(pw, ph, [0, 0, 0]);
    for y in 0..ph {
        for x in 0..pw {
            let at = isostate_globe::picture::map_point(x, y, pw, ph);
            let c = g.cell_of(at);
            let k = shade[y * pw + x] as f64;
            let rgb = if w.ice(c) > 1.0 {
                [238.0, 242.0, 246.0]
            } else if w.sea[c] || w.height_m[c] <= 0.0 {
                if w.height_m[c] > -200.0 { [150.0, 196.0, 222.0] } else { [70.0, 116.0, 168.0] }
            } else {
                let b = band(w.height_m[c] as f64);
                [b[0] * k, b[1] * k, b[2] * k]
            };
            img.set(x, y, rgb.map(|v| v.clamp(0.0, 255.0) as u8));
        }
    }
    img
}

/// The colour of land by band: under 200 m, 200 to 500, 500 to 1,000, 1 to 2 km, higher.
fn band(h: f64) -> [f64; 3] {
    if h < 200.0 {
        [70.0, 138.0, 70.0]
    } else if h < 500.0 {
        [150.0, 182.0, 96.0]
    } else if h < 1000.0 {
        [206.0, 190.0, 120.0]
    } else if h < 2000.0 {
        [160.0, 116.0, 78.0]
    } else {
        [150.0, 146.0, 150.0]
    }
}

// ------------------------------------------------------------------ the played area

#[derive(Clone, Default)]
struct Ground {
    land_cells: usize,
    under200: f64,
    under500: f64,
    median: f64,
    over1k: f64,
    over2k: f64,
    over3k: f64,
    low_links: usize,
    low_rough: usize,
    land_links: usize,
    land_rough: usize,
    level_cells: usize,
    best_square: f64,
    best_at: (usize, usize),
    links9: usize,
    level9: usize,
    lived_cells: usize,
    lived_links: usize,
    lived_rough: usize,
    lived_tilt_sum: f64,
}

/// Each cell's mean height over its dry points, and whether it is land, as the game holds them.
fn cells(w: &World) -> (Vec<f64>, Vec<bool>) {
    let lf = w.landform.as_deref().expect("a piece of a globe has its landform");
    let (W, H, k) = (w.W, w.H, lf.fine);
    let mut mean = vec![0.0; W * H];
    for y in 0..H {
        for x in 0..W {
            let (mut s, mut n) = (0.0, 0);
            for j in 0..k {
                for i in 0..k {
                    let v = lf.height[(y * k + j) * lf.fw + x * k + i] as f64;
                    if v > 0.0 {
                        s += v;
                        n += 1;
                    }
                }
            }
            mean[y * W + x] = if n > 0 { s / n as f64 } else { 0.0 };
        }
    }
    let land = (0..W * H).map(|c| (1..=3).contains(&w.terrain[c])).collect();
    (mean, land)
}

/// The links east and south between cells both in `sel`: (a, b).
fn links(W: usize, H: usize, sel: &[bool]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for y in 0..H {
        for x in 0..W {
            let c = y * W + x;
            if !sel[c] {
                continue;
            }
            if x + 1 < W && sel[c + 1] {
                out.push((c, c + 1));
            }
            if y + 1 < H && sel[c + W] {
                out.push((c, c + W));
            }
        }
    }
    out
}

fn ground(w: &World) -> Ground {
    let (W, H) = (w.W, w.H);
    let (mean, land) = cells(w);
    let mut g = Ground::default();
    let mut hs: Vec<f64> = (0..W * H).filter(|&c| land[c]).map(|c| mean[c]).collect();
    g.land_cells = hs.len();
    let n = hs.len().max(1) as f64;
    g.under200 = hs.iter().filter(|&&h| h < 200.0).count() as f64 / n;
    g.under500 = hs.iter().filter(|&&h| h < 500.0).count() as f64 / n;
    g.over1k = hs.iter().filter(|&&h| h > 1000.0).count() as f64 / n;
    g.over2k = hs.iter().filter(|&&h| h > 2000.0).count() as f64 / n;
    g.over3k = hs.iter().filter(|&&h| h > 3000.0).count() as f64 / n;
    hs.sort_by(f64::total_cmp);
    g.median = hs.get(hs.len() / 2).copied().unwrap_or(0.0);
    let low: Vec<bool> = (0..W * H).map(|c| land[c] && mean[c] < 200.0).collect();
    let step = |(a, b): &(usize, usize)| (mean[*a] - mean[*b]).abs();
    let ll = links(W, H, &low);
    g.low_links = ll.len();
    g.low_rough = ll.iter().filter(|l| step(l) > 53.0).count();
    let al = links(W, H, &land);
    g.land_links = al.len();
    g.land_rough = al.iter().filter(|l| step(l) > 53.0).count();
    // level cells: land whose four links are all on land and all step 20 m or less
    let level: Vec<bool> = (0..W * H)
        .map(|c| {
            let (x, y) = (c % W, c / W);
            if !land[c] || x == 0 || y == 0 || x + 1 == W || y + 1 == H {
                return false;
            }
            [c - 1, c + 1, c - W, c + W].iter().all(|&d| land[d] && (mean[d] - mean[c]).abs() <= 20.0)
        })
        .collect();
    g.level_cells = level.iter().filter(|&&v| v).count();
    let side = 20;
    for y0 in 0..=H.saturating_sub(side) {
        for x0 in 0..=W.saturating_sub(side) {
            let k = (0..side * side).filter(|&i| level[(y0 + i / side) * W + x0 + i % side]).count();
            let s = k as f64 / (side * side) as f64;
            if s > g.best_square {
                g.best_square = s;
                g.best_at = (x0, y0);
            }
        }
    }
    // level links at 9 km: points 18 of the game's 500 m points apart
    let lf = w.landform.as_deref().unwrap();
    let (fw, fh) = (lf.fw, lf.fh);
    let pts: Vec<(usize, usize)> = (0..fh).step_by(18).flat_map(|y| (0..fw).step_by(18).map(move |x| (x, y))).collect();
    let at = |x: usize, y: usize| lf.height[y * fw + x] as f64;
    for &(x, y) in &pts {
        for (xx, yy) in [(x + 18, y), (x, y + 18)] {
            if xx < fw && yy < fh && at(x, y) > 0.0 && at(xx, yy) > 0.0 {
                g.links9 += 1;
                if (at(x, y) - at(xx, yy)).abs() < 36.0 {
                    g.level9 += 1;
                }
            }
        }
    }
    g
}

/// The land lived on in the year the game was played to: farms, a town's ground.
fn lived(g: &mut Ground, s: &sim::Sim) {
    let w = &s.st.world;
    let (W, H) = (w.W, w.H);
    let (mean, land) = cells(w);
    let farm = USE_SECTOR0 + s.content.sector_name.iter().position(|n| n == "farm").expect("the game farms") as u8;
    let on: Vec<bool> = (0..W * H).map(|c| land[c] && (s.st.land_use[c] == farm || s.st.land_use[c] == s.st.uses.urban || s.st.urban[c])).collect();
    // the broad land: the mean of the land cells in the 5 by 5 round each
    let broad: Vec<f64> = (0..W * H)
        .map(|c| {
            let (x, y) = ((c % W) as isize, (c / W) as isize);
            let (mut sum, mut n) = (0.0, 0);
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let (xx, yy) = (x + dx, y + dy);
                    if xx >= 0 && yy >= 0 && (xx as usize) < W && (yy as usize) < H && land[yy as usize * W + xx as usize] {
                        sum += mean[yy as usize * W + xx as usize];
                        n += 1;
                    }
                }
            }
            if n > 0 { sum / n as f64 } else { 0.0 }
        })
        .collect();
    let l = links(W, H, &on);
    g.lived_cells = on.iter().filter(|&&v| v).count();
    g.lived_links = l.len();
    g.lived_rough = l.iter().filter(|&&(a, b)| (mean[a] - mean[b]).abs() > 53.0).count();
    g.lived_tilt_sum = l.iter().map(|&(a, b)| (broad[a] - broad[b]).abs()).sum();
}

/// The played area at 500 m: a band every 50 m, alternate bands darker; the best 40 km square in red.
fn area_picture(w: &World, g: &Ground) -> Image {
    let lf = w.landform.as_deref().unwrap();
    let (fw, fh, k) = (lf.fw, lf.fh, lf.fine);
    let mut img = Image::new(fw, fh, [0, 0, 0]);
    for y in 0..fh {
        for x in 0..fw {
            let h = lf.height[y * fw + x] as f64;
            let rgb = if h <= 0.0 {
                [110.0, 160.0, 205.0]
            } else {
                let b = band(h);
                let dark = if ((h / 50.0).floor() as i64) % 2 == 1 { 0.86 } else { 1.0 };
                [b[0] * dark, b[1] * dark, b[2] * dark]
            };
            img.set(x, y, rgb.map(|v| v.clamp(0.0, 255.0) as u8));
        }
    }
    if g.best_square > 0.0 {
        let (x0, y0) = (g.best_at.0 * k, g.best_at.1 * k);
        let s = 20 * k;
        for i in 0..s {
            for (x, y) in [(x0 + i, y0), (x0 + i, y0 + s - 1), (x0, y0 + i), (x0 + s - 1, y0 + i)] {
                if x < fw && y < fh {
                    img.set(x, y, [220, 30, 30]);
                }
            }
        }
    }
    img
}

/// The worn land over a frame of the planet (the first arm's played area, so
/// that every arm is drawn over the same place), a pixel every 500 m from
/// the north-west corner, banded as `area_picture`; ice white.
fn place_picture(w: &Worn, a: &isostate_globe::area::Area) -> Image {
    let step = 0.5;
    let (nx, ny) = ((a.ew_km / step).round() as usize, (a.ns_km / step).round() as usize);
    let pts = a.lattice(step);
    let mut img = Image::new(nx, ny, [0, 0, 0]);
    for (i, &(_, _, q)) in pts.iter().enumerate() {
        let c = w.grid.cell_of(q);
        let h = w.height_m[c] as f64;
        let rgb = if w.ice(c) > 1.0 {
            [238.0, 242.0, 246.0]
        } else if w.sea[c] || h <= 0.0 {
            if h > -120.0 { [150.0, 196.0, 222.0] } else { [110.0, 160.0, 205.0] }
        } else {
            let b = band(h);
            let dark = if ((h / 50.0).floor() as i64) % 2 == 1 { 0.86 } else { 1.0 };
            [b[0] * dark, b[1] * dark, b[2] * dark]
        };
        img.set(i % nx, i / nx, rgb.map(|v| v.clamp(0.0, 255.0) as u8));
    }
    img
}

// ------------------------------------------------------------------ the lines

struct Row {
    seed: u64,
    words: &'static str,
    arm: String,
    whole: Whole,
    ground: Ground,
    same: Option<bool>,
}

fn pc(v: f64) -> String {
    format!("{:.1}", 100.0 * v)
}

fn share(a: usize, b: usize) -> String {
    if b == 0 { "-".to_string() } else { pc(a as f64 / b as f64) }
}

fn line(r: &Row) -> String {
    let (w, g) = (&r.whole, &r.ground);
    format!(
        "planet {:>2}{:<11} {:<8} | planet: land {}% of the surface, <200 {} <500 {} median {:.0} m >1km {} >2km {} >3km {} top {:.0} m; copper {} gold {} limestone {} islands {} young ranges {:.0} m | area: <200 {} <500 {} median {:.0} >1km {} >2km {} >3km {}; low links >53 m {} of {}; level cells {} best 40 km {}; level links 9 km {} | {} lived: >53 m {} of {}, broad tilt {:.1} m | books, km³: worn {:.0}, kept on land {:.0}, to the sea {:.0}, on the front {:.0}, to the deep {:.0}, dust {:.0}{}\n    high land by cause, worn: >1km {}; >2km {}; >3km {}\n    high land by cause, before the 500 m wear: >1km {}; >2km {}; >3km {}",
        r.seed,
        if r.words.is_empty() { String::new() } else { format!(" ({})", r.words) },
        r.arm,
        pc(w.land_share),
        pc(w.under200),
        pc(w.under500),
        w.median,
        pc(w.over1k),
        pc(w.over2k),
        pc(w.over3k),
        w.top,
        pc(w.copper),
        pc(w.gold),
        pc(w.limestone),
        w.islands,
        w.young_m,
        pc(g.under200),
        pc(g.under500),
        g.median,
        pc(g.over1k),
        pc(g.over2k),
        pc(g.over3k),
        share(g.low_rough, g.low_links),
        g.low_links,
        share(g.level_cells, g.land_cells),
        pc(g.best_square),
        share(g.level9, g.links9),
        g.lived_cells,
        share(g.lived_rough, g.lived_links),
        g.lived_links,
        if g.lived_links > 0 { g.lived_tilt_sum / g.lived_links as f64 } else { 0.0 },
        w.books[0],
        w.books[1],
        w.books[2],
        w.books[3],
        w.books[4],
        w.books[5],
        match r.same {
            Some(true) => "; the area as kept, to the bit",
            Some(false) => "; NOT the area as kept",
            None => "",
        },
        split_words(&w.split_worn[0]),
        split_words(&w.split_worn[1]),
        split_words(&w.split_worn[2]),
        split_words(&w.split_plates[0]),
        split_words(&w.split_plates[1]),
        split_words(&w.split_plates[2]),
    )
}

fn json(r: &Row) -> serde_json::Value {
    let (w, g) = (&r.whole, &r.ground);
    let mut v = serde_json::json!({
        "planet": r.seed, "words": r.words, "arm": r.arm,
        "planet_land_share": w.land_share, "planet_under200": w.under200, "planet_under500": w.under500,
        "planet_median_m": w.median, "planet_over2k": w.over2k, "planet_top_m": w.top,
        "copper": w.copper, "gold": w.gold, "limestone": w.limestone, "islands": w.islands, "young_m": w.young_m, "young_cells": w.young_cells, "make_s": w.secs,
        "area_land_cells": g.land_cells, "area_under200": g.under200, "area_under500": g.under500,
        "area_median_m": g.median, "area_over2k": g.over2k,
        "low_links": g.low_links, "low_rough": g.low_rough, "land_links": g.land_links, "land_rough": g.land_rough,
        "level_cells": g.level_cells, "best_square": g.best_square, "best_at": [g.best_at.0, g.best_at.1],
        "links9": g.links9, "level9": g.level9,
        "lived_cells": g.lived_cells, "lived_links": g.lived_links, "lived_rough": g.lived_rough, "lived_tilt_sum": g.lived_tilt_sum,
        "same_as_kept": r.same,
    });
    v["high"] = serde_json::json!({"planet_over1k": w.over1k, "planet_over3k": w.over3k, "area_over1k": g.over1k, "area_over3k": g.over3k});
    v["split"] = serde_json::json!({"causes": CAUSES, "worn_km2": w.split_worn, "plates_km2": w.split_plates});
    v["books_km3"] = serde_json::json!({"worn": w.books[0], "land": w.books[1], "to_sea": w.books[2], "front": w.books[3], "deep": w.books[4], "dust": w.books[5]});
    v
}

/// A split by cause summed over a set of rows.
fn pooled(rows: &[&Row], f: impl Fn(&Whole) -> &[f64; 6]) -> [f64; 6] {
    rows.iter().fold([0.0; 6], |mut s, r| {
        for (a, b) in s.iter_mut().zip(f(&r.whole)) {
            *a += b;
        }
        s
    })
}

/// The means of a set of rows (planets 1 to 8, or the gate's eight), link shares pooled.
fn summary(name: &str, rows: &[&Row]) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let n = rows.len() as f64;
    let m = |f: &dyn Fn(&Row) -> f64| rows.iter().map(|r| f(r)).sum::<f64>() / n;
    let sum = |f: &dyn Fn(&Ground) -> usize| rows.iter().map(|r| f(&r.ground)).sum::<usize>();
    let tilt: f64 = rows.iter().map(|r| r.ground.lived_tilt_sum).sum::<f64>() / sum(&|g| g.lived_links).max(1) as f64;
    format!(
        "{name:<22} | planet: land {}%, <200 {} <500 {} median {:.0} m >1km {} >2km {} >3km {} top {:.0} m; copper {} gold {} limestone {} islands {:.1} young ranges {:.0} m | area: <200 {} <500 {} median {:.0} >1km {} >2km {} >3km {}; low links >53 m {} (pooled); level cells {} best 40 km {} (mean); level links 9 km {} | lived: >53 m {}, broad tilt {:.1} m (pooled)\n{:<22} | high land by cause, pooled, worn: >1km {}; >2km {}; >3km {} | before the 500 m wear: >1km {}; >2km {}; >3km {}",
        pc(m(&|r| r.whole.land_share)),
        pc(m(&|r| r.whole.under200)),
        pc(m(&|r| r.whole.under500)),
        m(&|r| r.whole.median),
        pc(m(&|r| r.whole.over1k)),
        pc(m(&|r| r.whole.over2k)),
        pc(m(&|r| r.whole.over3k)),
        m(&|r| r.whole.top),
        pc(m(&|r| r.whole.copper)),
        pc(m(&|r| r.whole.gold)),
        pc(m(&|r| r.whole.limestone)),
        m(&|r| r.whole.islands as f64),
        m(&|r| r.whole.young_m),
        pc(m(&|r| r.ground.under200)),
        pc(m(&|r| r.ground.under500)),
        m(&|r| r.ground.median),
        pc(m(&|r| r.ground.over1k)),
        pc(m(&|r| r.ground.over2k)),
        pc(m(&|r| r.ground.over3k)),
        share(sum(&|g| g.low_rough), sum(&|g| g.low_links)),
        share(sum(&|g| g.level_cells), sum(&|g| g.land_cells)),
        pc(m(&|r| r.ground.best_square)),
        share(sum(&|g| g.level9), sum(&|g| g.links9)),
        share(sum(&|g| g.lived_rough), sum(&|g| g.lived_links)),
        tilt,
        "",
        split_words(&pooled(rows, |w| &w.split_worn[0])),
        split_words(&pooled(rows, |w| &w.split_worn[1])),
        split_words(&pooled(rows, |w| &w.split_worn[2])),
        split_words(&pooled(rows, |w| &w.split_plates[0])),
        split_words(&pooled(rows, |w| &w.split_plates[1])),
        split_words(&pooled(rows, |w| &w.split_plates[2])),
    )
}

/// Pictures in a grid, a row a planet and a column an arm, each with its label.
fn sheet(pics: &BTreeMap<(usize, usize), (String, Image)>, rows: usize, cols: usize) -> Option<Image> {
    let (cw, ch) = pics.values().fold((0, 0), |(w, h), (_, i)| (w.max(i.w), h.max(i.h)));
    if cw == 0 {
        return None;
    }
    let pad = 4;
    let mut img = Image::new(cols * (cw + pad) + pad, rows * (ch + pad + 14) + pad, [250, 248, 244]);
    for (&(r, c), (label, p)) in pics {
        let (x, y) = (pad + c * (cw + pad), pad + r * (ch + pad + 14));
        img.text(x, y + 1, label, 2, [30, 30, 30]);
        img.blit(p, x, y + 14);
    }
    Some(img)
}

// ------------------------------------------------------------------ main

/// One program sets the folder of kept planets for all its threads: whoever keeps or reads an
/// area holds this while the folder is its arm's.
static FOLDER: Mutex<()> = Mutex::new(());

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| args.iter().position(|a| a == k).map(|i| args[i + 1].clone());
    let skip: Vec<u64> = opt("--skip").map_or(Vec::new(), |s| s.split(',').map(|v| v.parse().unwrap()).collect());
    let planets: Vec<(u64, &str)> = seeds(&opt("--planets").unwrap_or("1-8,gate".into())).into_iter().filter(|p| !skip.contains(&p.0)).collect();
    if args.iter().any(|a| a == "--names") {
        for &(seed, words) in &planets {
            let g = params(seed, words, 1800).land.globe;
            let p = globeland::cache_path(seed, &g).unwrap();
            println!("planet {seed:>2} {words:<12} {}", p.file_name().unwrap().to_string_lossy());
        }
        return;
    }
    if args.iter().any(|a| a == "--fingerprints") {
        for &(seed, words) in &planets {
            let s = params(seed, words, 1800).land.globe.settings().unwrap();
            let t = Instant::now();
            let p = isostate_globe::make(seed, &s);
            let w = isostate_globe::wear(&p);
            let a = globeland::chosen(&p, &w, None).unwrap();
            let f = isostate_globe::flat::hand_over(&p, &w, &a, &isostate_globe::flat::Frame::CORE_GLOBE);
            println!(
                "planet {seed:>2} {words:<12} plates {:016x} rock {:016x} worn {:016x} area {:016x} ({:.0} s)",
                p.fingerprint(),
                p.rock_fingerprint(),
                w.fingerprint(),
                f.fingerprint(),
                t.elapsed().as_secs_f64()
            );
        }
        return;
    }
    let cache =PathBuf::from(opt("--cache").expect("--cache DIR: where the arms' areas are kept"));
    let out = opt("--out").map(PathBuf::from);
    let year: i64 = opt("--year").map_or(1800, |y| y.parse().unwrap());
    let against = opt("--against").map(PathBuf::from);
    let arms: Vec<(String, Vec<(String, String)>)> = opt("--arms")
        .unwrap_or("today:".into())
        .split(';')
        .filter(|a| !a.trim().is_empty())
        .map(|a| {
            let (name, sets) = a.split_once(':').unwrap_or((a, ""));
            let sets = sets.split(',').filter(|s| !s.is_empty()).map(|s| s.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).expect("NAME=VALUE")).collect();
            (name.trim().to_string(), sets)
        })
        .collect();
    if let Some(o) = &out {
        std::fs::create_dir_all(o).unwrap();
    }
    for (name, sets) in &arms {
        println!("arm {name}: {}", if sets.is_empty() { "the planet as it comes".to_string() } else { sets.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(", ") });
    }
    println!("Earth, beside the rulers:");
    for (k, v) in EARTH {
        println!("  {k}: {v}");
    }
    let rows: Arc<Mutex<Vec<Row>>> = Arc::new(Mutex::new(Vec::new()));
    let planet_pics: Arc<Mutex<BTreeMap<(usize, usize), (String, Image)>>> = Arc::new(Mutex::new(BTreeMap::new()));
    let area_pics: Arc<Mutex<BTreeMap<(usize, usize), (String, Image)>>> = Arc::new(Mutex::new(BTreeMap::new()));
    let mut place_pics: BTreeMap<(usize, usize), (String, Image)> = BTreeMap::new();
    let jsonl = out.as_ref().map(|o| Arc::new(Mutex::new(std::fs::File::create(o.join("rulers.jsonl")).unwrap())));
    let mut running = Vec::new();
    for (pi, &(seed, words)) in planets.iter().enumerate() {
        // the first arm's played area: every arm's land is drawn over it too
        let mut place: Option<isostate_globe::area::Area> = None;
        for (ai, (arm, sets)) in arms.iter().enumerate() {
            let P = params(seed, words, year);
            let g: GlobeParams = P.land.globe.clone();
            let mut s = g.settings().unwrap();
            for (k, v) in sets {
                s.set(k, v).unwrap_or_else(|e| panic!("arm {arm}: {e}"));
            }
            let t = Instant::now();
            let p = isostate_globe::make(seed, &s);
            let w = isostate_globe::wear(&p);
            let mut wh = whole(&p, &w);
            let chosen = globeland::chosen(&p, &w, None).unwrap_or_else(|| panic!("planet {seed}, arm {arm}: no area half land"));
            let f = isostate_globe::flat::hand_over(&p, &w, &chosen, &isostate_globe::flat::Frame::CORE_GLOBE);
            let area = globeland::Area::from_flat(&p, &w, &f);
            wh.secs = t.elapsed().as_secs_f64();
            if out.is_some() {
                let img = planet_picture(&w, 480, 240);
                planet_pics.lock().unwrap().insert((pi, ai), (format!("planet {seed}, {arm}"), img));
                let at = *place.get_or_insert(chosen);
                let img = place_picture(&w, &at);
                img.save(&out.as_ref().unwrap().join(format!("place-{seed}-{arm}.png"))).unwrap();
                place_pics.insert((pi, ai), (format!("planet {seed}, {arm}"), img.shrink(2)));
            }
            drop((p, w, f));
            let same = against.as_ref().filter(|_| sets.is_empty()).map(|dir| {
                let name = globeland::cache_path(seed, &g).unwrap();
                std::fs::read(dir.join(name.file_name().unwrap())).ok().and_then(|b| globeland::from_bytes(&b)).map(|kept| kept == area)
            });
            let dir = cache.join(arm);
            std::fs::create_dir_all(&dir).unwrap();
            {
                let _f = FOLDER.lock().unwrap();
                globeland::set_cache_dir(dir.clone());
                globeland::keep(seed, &g, &area).unwrap();
            }
            eprintln!("planet {seed} {arm}: made in {:.0} s", wh.secs);
            let (arm, rows, area_pics, jsonl, out) = (arm.clone(), rows.clone(), area_pics.clone(), jsonl.clone(), out.clone());
            running.push(std::thread::spawn(move || {
                let mut sm = {
                    let _f = FOLDER.lock().unwrap();
                    globeland::set_cache_dir(dir);
                    sim::start(&P, Rules::Game.content())
                };
                let mut gr = ground(&sm.st.world);
                let pic = area_picture(&sm.st.world, &gr);
                while sm.year <= year {
                    sim::run_year(&mut sm).expect("the books are kept");
                }
                lived(&mut gr, &sm);
                let row = Row { seed, words, arm: arm.clone(), whole: wh, ground: gr, same: same.flatten() };
                println!("{}", line(&row));
                if let Some(j) = &jsonl {
                    let mut f = j.lock().unwrap();
                    writeln!(f, "{}", json(&row)).unwrap();
                }
                if let Some(o) = &out {
                    pic.save(&o.join(format!("area-{seed}-{arm}.png"))).unwrap();
                    area_pics.lock().unwrap().insert((pi, ai), (format!("planet {seed}, {arm}"), pic.shrink(2)));
                }
                rows.lock().unwrap().push(row);
            }));
        }
        if let Some(o) = &out {
            for (&(p2, a2), (_, img)) in planet_pics.lock().unwrap().iter().filter(|(k, _)| k.0 == pi) {
                img.save(&o.join(format!("planet-{}-{}.png", planets[p2].0, arms[a2].0))).unwrap();
            }
        }
    }
    for r in running {
        r.join().expect("a planet's run");
    }
    let rows = rows.lock().unwrap();
    println!();
    for (arm, _) in &arms {
        let of = |gate: bool| -> Vec<&Row> {
            let mut v: Vec<&Row> = rows.iter().filter(|r| &r.arm == arm && if gate { globeland::GATE_AREAS.iter().any(|a| (a.0, a.1) == (r.seed, r.words)) } else { (1..=8).contains(&r.seed) && r.words.is_empty() }).collect();
            v.sort_by_key(|r| r.seed);
            v
        };
        println!("{}", summary(&format!("{arm}, planets 1-8"), &of(false)));
        println!("{}", summary(&format!("{arm}, the gate's eight"), &of(true)));
    }
    if let Some(o) = &out {
        if let Some(img) = sheet(&planet_pics.lock().unwrap(), planets.len(), arms.len()) {
            img.save(&o.join("planets.png")).unwrap();
        }
        if let Some(img) = sheet(&area_pics.lock().unwrap(), planets.len(), arms.len()) {
            img.save(&o.join("areas.png")).unwrap();
        }
        if let Some(img) = sheet(&place_pics, planets.len(), arms.len()) {
            img.save(&o.join("places.png")).unwrap();
        }
    }
}
