//! What each way carries (the core's docs/rules/traffic.md), as the viewer
//! holds it and shows it: the Traffic map view's ribbons, and the lines of a
//! town's card that say which towns it trades most with.
//!
//! A run that keeps the traffic record has two layers a year: the weight over
//! each link between two neighbouring squares (a byte on a scale by ratio,
//! `isostate_core::traffic::goods_byte`) and the way most of it went (cart,
//! boat, rail or sea). A live game hands the same bytes over each year. The
//! trade between towns is the books': a recorded run's books' tables
//! (`acct_trade_*`) are summed here a pair of towns at a time with the core's
//! own `traffic::pairs`, and a live game sends the year's pairs ready summed.
//!
//! The ribbons are one mesh, laid over the ground along each link with
//! traffic from one square's meeting place to the other's, as wide as what the
//! link carried on the view's scale (`overlay::Scale`, so the three ranges of
//! the other views widen and narrow them as they tint those), in the ink of
//! the way it went. They are made again only when the year, the view or its
//! scale changes, and only while the view is shown, off the main thread
//! (`lay`), along the roads' ways the year's scenery found.

use bevy::prelude::*;
use isostate_core::traffic::{self as tf, Pair};

use crate::meshkit::{self, Builder};
use crate::overlay::{MapOverlay, Scale, M};
use crate::replay::Replay;
use crate::world::{self, Ground};
use crate::Data;

/// The traffic a run keeps, `[year][cell][slot]` and `[year][cell]`; all empty
/// where the run kept none.
#[derive(Clone, Default, Debug)]
pub struct Traffic {
    /// the core's byte of the weight carried over each link
    pub goods: Vec<u8>,
    /// the way most of it went, two bits a link (`isostate_core::traffic::mode_of`)
    pub mode: Vec<u8>,
    /// each year's trade between each pair of towns, by seller and then buyer
    pub pairs: Vec<Vec<Pair>>,
    /// where the ways run, as the simulation keeps them (the core's courses.rs)
    pub ways: Ways,
    /// where the railways run and at what level, as the simulation keeps them: the rail log,
    /// in the ways' log's layout (the core's rail_course.rs; read by `rails.rs`)
    pub rails: Ways,
    /// the paths the goods took, the steps of the towns' trees each year that are new or
    /// changed, in the ways' log's layout (the core's routes.rs; read by `routes.rs`)
    pub routes: Ways,
}

/// The ways' log, year by year (the core's docs/rules/courses.md, "In the
/// record"): each year's places chosen, courses found and links drawn or no
/// longer drawn, read from a record's `way_log` or handed over by a live
/// game a year at a time (`LiveYear::ways`). A year whose log is the whole
/// book (a live game that missed a year) stands alone. The bytes are kept as
/// they come and read by `network::Worn`, which goes through the years in
/// order. Empty in a run that keeps no courses: the courses' or the traffic's
/// rule off, the old island, and a record made before 27 November 2026.
#[derive(Clone, Default, Debug)]
pub struct Ways {
    /// By year: whether its log is the whole book, the bytes, and where the year's begin and end in them.
    years: Vec<Option<(bool, std::sync::Arc<[u8]>, usize, usize)>>,
}

impl Ways {
    /// Whether the run keeps its ways.
    pub fn kept(&self) -> bool {
        self.years.iter().any(Option::is_some)
    }

    /// Year `k`'s log, read, and whether it is the whole book; None for a year not filled.
    /// Bytes that do not read (a file damaged inside the log) are said so, and read as no change.
    pub fn year(&self, k: usize) -> Option<(bool, isostate_core::courses::WaysYear)> {
        let (whole, log, a, b) = self.years.get(k)?.as_ref()?;
        let year = isostate_core::courses::decode_year(&log[*a..*b]).unwrap_or_else(|e| {
            eprintln!("the ways of year {k} do not read ({e}), and are left out");
            Default::default()
        });
        Some((*whole, year))
    }

    /// Year `k`'s bytes as they came, and whether they are the whole book; None for a year not filled.
    pub fn bytes(&self, k: usize) -> Option<(bool, &[u8])> {
        let (whole, log, a, b) = self.years.get(k)?.as_ref()?;
        Some((*whole, &log[*a..*b]))
    }

    /// A number for year `k`'s log as it stands (nought for a year not filled), which changes
    /// when the year is handed over again differently (a take back): its bytes, and whether
    /// they are the whole book.
    pub fn stamp(&self, k: usize) -> u64 {
        let Some(Some((whole, log, a, b))) = self.years.get(k) else { return 0 };
        log[*a..*b].iter().fold(1469598103934665603u64 ^ *whole as u64, |h, &x| (h ^ x as u64).wrapping_mul(1099511628211)) | 1
    }

    /// The years of a record's log: bytes `first[k] .. first[k + 1]` of `log` are year k's.
    pub fn of_record(log: std::sync::Arc<[u8]>, first: &[usize]) -> Ways {
        Ways { years: (0..first.len().saturating_sub(1)).map(|k| Some((false, log.clone(), first[k], first[k + 1]))).collect() }
    }

    /// Write year `k` of `ny` as a game hands it over (`LiveYear::ways`).
    pub fn take_year(&mut self, ny: usize, k: usize, whole: bool, log: &[u8]) {
        if k >= ny {
            return;
        }
        if self.years.len() < ny {
            self.years.resize(ny, None);
        }
        self.years[k] = Some((whole, log.into(), 0, log.len()));
    }

    /// Forget every year from `kept` on, as a take back does (`back::forget`).
    pub fn forget(&mut self, kept: usize) {
        for y in self.years.iter_mut().skip(kept) {
            *y = None;
        }
        if self.years.iter().all(Option::is_none) {
            self.years.clear();
        }
    }
}

impl Traffic {
    /// Whether the run keeps the weight on its links.
    pub fn kept(&self) -> bool {
        !self.goods.is_empty()
    }

    /// The weight a year over square `c`'s link in slot `s` in year `k`, of `n` squares.
    pub fn weight(&self, n: usize, k: usize, c: usize, s: usize) -> f32 {
        self.goods.get((k * n + c) * 4 + s).map_or(0.0, |&b| tf::byte_goods(b))
    }

    /// The way most of that weight went (`isostate_core::traffic::CART` to `SEA`).
    pub fn mode(&self, n: usize, k: usize, c: usize, s: usize) -> u8 {
        self.mode.get(k * n + c).map_or(tf::CART, |&b| tf::mode_of(b, s))
    }

    /// Write year `k` as a live game hands it over.
    pub fn take_year(&mut self, ny: usize, n: usize, k: usize, goods: &[u8], mode: &[u8]) {
        if goods.len() != n * 4 || mode.len() != n {
            return;
        }
        if self.goods.len() != ny * n * 4 {
            self.goods = vec![0; ny * n * 4];
            self.mode = vec![0; ny * n];
        }
        self.goods[k * n * 4..(k + 1) * n * 4].copy_from_slice(goods);
        self.mode[k * n..(k + 1) * n].copy_from_slice(mode);
    }

    /// Keep year `k`'s pairs.
    pub fn take_pairs(&mut self, ny: usize, k: usize, pairs: Vec<Pair>) {
        if self.pairs.len() < ny {
            self.pairs.resize(ny, Vec::new());
        }
        if let Some(p) = self.pairs.get_mut(k) {
            *p = pairs;
        }
    }
}

/// The books' flows between towns of a recorded run, summed a pair at a
/// time for each year: `off` the rows each books' year starts at (one more
/// than the years), `key` (seller, buyer, good) and `val` (quantity, worth,
/// carting) a row each, the books' first year `first` years after the run's.
/// Empty where the tables do not fit together.
pub fn pairs_of_books(off: &[i32], key: &[i32], val: &[f32], weight: &[f64], first: usize, ny: usize) -> Vec<Vec<Pair>> {
    let rows = key.len() / 3;
    if off.is_empty() || val.len() != rows * 3 || key.len() != rows * 3 {
        return Vec::new();
    }
    let mut out = vec![Vec::new(); ny];
    for b in 0..off.len() - 1 {
        let (lo, hi) = (off[b].max(0) as usize, (off[b + 1].max(0) as usize).min(rows));
        let Some(slot) = out.get_mut(first + b) else { break };
        if lo >= hi {
            continue;
        }
        let flows = (lo..hi).map(|i| (key[i * 3] as u16, key[i * 3 + 1] as u16, key[i * 3 + 2] as u16, val[i * 3], val[i * 3 + 1]));
        *slot = tf::pairs(flows, weight);
    }
    out
}

/// One of a town's partners in a year: what it sold the town and what it
/// bought from it, each its worth, weight and leading goods.
#[derive(Clone, Debug, PartialEq)]
pub struct Partner {
    pub town: usize,
    /// what the town sold the partner
    pub sold: Option<Pair>,
    /// what the town bought from the partner
    pub bought: Option<Pair>,
}

impl Partner {
    pub fn worth(&self) -> f32 {
        self.sold.map_or(0.0, |p| p.value) + self.bought.map_or(0.0, |p| p.value)
    }
}

/// Town `t`'s largest partners in year `k`, by the worth of the trade both
/// ways, at most `most` of them.
pub fn partners(r: &Replay, k: usize, t: usize, most: usize) -> Vec<Partner> {
    let Some(pairs) = r.traffic.pairs.get(k) else { return Vec::new() };
    let mut by: Vec<Partner> = Vec::new();
    for p in pairs {
        let (other, sold) = if p.from as usize == t {
            (p.to as usize, true)
        } else if p.to as usize == t {
            (p.from as usize, false)
        } else {
            continue;
        };
        let i = match by.iter().position(|q| q.town == other) {
            Some(i) => i,
            None => {
                by.push(Partner { town: other, sold: None, bought: None });
                by.len() - 1
            }
        };
        if sold {
            by[i].sold = Some(*p);
        } else {
            by[i].bought = Some(*p);
        }
    }
    by.sort_by(|a, b| b.worth().total_cmp(&a.worth()).then(a.town.cmp(&b.town)));
    by.truncate(most);
    by
}

/// How many partners a town's page lists (town_page.rs).
pub const PARTNERS: usize = 5;

// ------------------------------------------------------------------ the carts

/// The weight carted along a carters' round (`trains::road_routes`) in year
/// `k`: the mean, over the links between squares it passes, of what each
/// carried by cart (nothing where the link's weight went by rail or water).
/// The links are the round's own (`TrainPath::cells`); a path that does not
/// say them is read by the squares its points lie in.
pub fn cart_weight_along(r: &Replay, k: usize, p: &crate::trains::TrainPath) -> f32 {
    let mut cells: Vec<usize> = p.cells.clone();
    for q in p.pts.iter().filter(|_| p.cells.is_empty()) {
        if q.x < 0.0 || q.z < 0.0 || q.x as usize >= r.w || q.z as usize >= r.h {
            continue;
        }
        let c = q.z as usize * r.w + q.x as usize;
        if cells.last() != Some(&c) {
            cells.push(c);
        }
    }
    let (mut sum, mut links) = (0.0f32, 0usize);
    for s in cells.windows(2) {
        if let Some((c, slot)) = tf::link(r.w, s[0], s[1]) {
            links += 1;
            if r.traffic.mode(r.n, k, c, slot) == tf::CART {
                sum += r.traffic.weight(r.n, k, c, slot);
            }
        }
    }
    if links == 0 { 0.0 } else { sum / links as f32 }
}

/// How many carts each round has, from what is carted along it: one on every
/// round (so that a road the railway took the freight from is not empty),
/// two on the busier rounds and three on the busiest, by their rank among
/// the year's rounds that carry anything by cart: the lower 40 per cent one,
/// the next 35 two, the top quarter three: 1.85 a round where there is
/// carting, against 1.35 drawn by chance before, and they stand where it is.
pub fn carts_by_weight(w: &[f32]) -> Vec<usize> {
    let mut busy: Vec<usize> = (0..w.len()).filter(|&i| w[i] > 0.0).collect();
    busy.sort_by(|&a, &b| w[a].total_cmp(&w[b]).then(a.cmp(&b)));
    let mut out = vec![1; w.len()];
    let n = busy.len() as f32;
    for (rank, &i) in busy.iter().enumerate() {
        let at = rank as f32 / n.max(1.0);
        out[i] = if at >= 0.75 { 3 } else if at >= 0.4 { 2 } else { 1 };
    }
    out
}

// ------------------------------------------------------------------ the ribbons

/// The narrowest and the widest ribbon, in squares (a turnpike's ribbon is
/// 0.034), seen over the whole island (`FAR`). Between them a ribbon widens
/// as the square of where its weight stands on the scale, so that the few
/// busiest ways stand out from the many middling ones, as main lines do on a
/// map of a country's traffic. Nearer, every ribbon is narrower (`nearer`),
/// so that a town is not under them.
pub const NARROW: f32 = 0.018;
pub const WIDE: f32 = 0.42;
/// The camera's distance the widths are for, in squares: the whole island.
const FAR: f32 = 134.0;
/// Ways carrying less than this part of the scale's low end are not drawn at all.
const FAINT: f32 = 1.0 / 30.0;

/// How much narrower the ribbons are drawn with the camera `dist` squares
/// off: by the distance to the power 0.6, in steps of half a doubling (so
/// that they are laid again only a few times in a zoom), never wider than
/// over the whole island. Returns the step and the factor.
pub fn nearer(dist: f32) -> (i32, f32) {
    let step = (2.0 * (dist.max(1.0) / FAR).log2()).round().clamp(-14.0, 0.0) as i32;
    (step, 2f32.powf(0.6 * step as f32 / 2.0))
}
/// How far above the ground a ribbon lies: over the roads' ribbons.
const LIFT: f32 = 0.022;
/// How often along a link a ribbon takes the ground's height, in squares.
const STEP: f32 = 0.2;

/// The ink of each way a load goes: a cart's in brown, a boat's in river
/// blue, a train's in coal black, a ship's in a paler sea blue.
pub const INKS: [u32; 4] = [0x8a4f2a, 0x2f6d93, 0x2e2b2a, 0x6f93b0];
/// The ink of what goes by land, under a Colour row.
const LAND_UNDER: u32 = 0x3f2618;
/// The paper the narrowest ribbons fade toward.
const PAPER: u32 = 0xe6dccb;

/// The ink `t` of the way from `a` to `b`, mixed as the eye sees them (in sRGB).
fn mix(a: u32, b: u32, t: f32) -> [f32; 4] {
    let ch = |h: u32, s: u32| ((h >> s) & 0xff) as f32;
    let f = |s: u32| ((ch(a, s) + (ch(b, s) - ch(a, s)) * t.clamp(0.0, 1.0)).round() as u32) << s;
    meshkit::hex(f(16) | f(8) | f(0))
}

/// The ribbon's middle line from `a` to `b`, at the ground's height (never below the sea's) plus `LIFT`.
fn line(g: &Ground, a: (f32, f32), b: (f32, f32)) -> Vec<Vec3> {
    let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let n = ((len / STEP).ceil() as usize).max(1);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let (x, z) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            Vec3::new(x, world::height_at(g, x, z).max(0.0) + LIFT, z)
        })
        .collect()
}

/// The links of year `k` drawn on the scale: (square, slot, weight, mode),
/// heaviest last so that they lie on top.
///
/// A link carted along between two squares of made road is drawn only where
/// the map draws the road (`network::drawn_links`), so that no ribbon runs
/// where there is no road under it: what the year's carting took over a
/// link the carts had not yet worn is left out (on island 7, 6.7 per cent
/// of the carting's weight by length in 1850, 0.5 in 1900, 0.1 in 2050), and
/// what is drawn follows the road's own way (`network::course`). Carting over
/// tracks and open ground, which the map has never drawn as a road, is
/// drawn as before.
pub fn drawn_links(r: &Replay, worn: &crate::network::Worn, k: usize, sc: &Scale) -> Vec<(usize, usize, f32, u8)> {
    let mut out = Vec::new();
    if !r.traffic.kept() {
        return out;
    }
    let roads: std::collections::HashSet<(usize, usize)> = crate::network::drawn_links(r, worn, k).into_iter().map(|(c, m, _)| (c, m)).collect();
    // (with every road drawn, `ISOSTATE_WORN=off`, every link is drawn, as before)
    let made = |c: usize| crate::network::by_wear() && r.trans[k * r.n + c] & 3 >= 2;
    for c in 0..r.n {
        for s in 0..4 {
            let w = r.traffic.weight(r.n, k, c, s);
            if w <= 0.0 || w < sc.lo * FAINT {
                continue;
            }
            if let Some(d) = tf::other_end(r.w, r.h, c, s) {
                let mode = r.traffic.mode(r.n, k, c, s);
                if mode == tf::CART && made(c) && made(d) && !roads.contains(&(c, d)) {
                    continue;
                }
                out.push((c, s, w, mode));
            }
        }
    }
    out.sort_by(|a, b| a.2.total_cmp(&b.2));
    out
}

/// Whether the ways at sea are drawn as ships sail them (`sea_lanes`), as they are unless
/// `ISOSTATE_SEA_LANES=off`, which draws them link by link as before 11 December 2026 (for
/// setting the two side by side).
pub fn sea_lanes_on() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !*OFF.get_or_init(|| std::env::var("ISOSTATE_SEA_LANES").is_ok_and(|v| v == "off"))
}

/// The lanes the year's links at sea are drawn as (`sea_lanes::lanes`): the links of `links`
/// that went by sea, from where the ways of one square meet to where the other's do.
pub fn sea_lanes(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize, links: &[(usize, usize, f32, u8)]) -> (Vec<crate::sea_lanes::Lane>, f32) {
    use crate::sea_lanes::{Link, Node};
    let mut index: std::collections::HashMap<usize, usize> = Default::default();
    let mut nodes: Vec<Node> = Vec::new();
    let mut sea: Vec<Link> = Vec::new();
    // the squares where the sea meets another way (a river, a canal, the land's carting)
    let ashore: std::collections::HashSet<usize> = links.iter().filter(|l| l.3 != tf::SEA).flat_map(|&(c, s, _, _)| [Some(c), tf::other_end(r.w, r.h, c, s)]).flatten().collect();
    for &(c, s, w, m) in links {
        if m != tf::SEA {
            continue;
        }
        let Some(d) = tf::other_end(r.w, r.h, c, s) else { continue };
        let mut id = |c: usize| {
            *index.entry(c).or_insert_with(|| {
                let at = crate::network::ways_meet(r, g, cen, k, c);
                let land = world::height_at(g, at.x, at.y) >= 0.0;
                nodes.push(Node { sq: ((c % r.w) as i32, (c / r.w) as i32), at, pinned: land || ashore.contains(&c), land });
                nodes.len() - 1
            })
        };
        let (a, b) = (id(c), id(d));
        sea.push(Link { a, b, w });
    }
    if sea.is_empty() {
        return (Vec::new(), 0.0);
    }
    crate::sea_lanes::lanes(&nodes, &sea, sea_clear(r, g))
}

/// How far each spot is from dry land (`sea_lanes::Clear`), worked out once a ground.
fn sea_clear<'a>(r: &Replay, g: &'a Ground) -> &'a crate::sea_lanes::Clear {
    use crate::sea_lanes::{Clear, CLEAR_STEP};
    g.sea_clear.get_or_init(|| world::timed("sea's distance from the shore", || Clear::new(Vec2::ZERO, Vec2::new(r.w as f32, r.h as f32), CLEAR_STEP, |x, z| world::height_at(g, x, z) < 0.0)))
}

/// Whether to print what the ribbons at sea are each time they are laid (`sea_lanes::stats`).
fn sea_stats_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ISOSTATE_SEA_STATS").is_some())
}

/// What is laid, lightest first: a link between two squares, or a length of a lane at sea.
enum Piece {
    Link(usize, usize, f32, u8),
    Sea(f32, Vec<Vec2>),
}

impl Piece {
    fn weight(&self) -> f32 {
        match self {
            Piece::Link(_, _, w, _) | Piece::Sea(w, _) => *w,
        }
    }
}

/// The widest a ribbon is drawn under a Colour row, in squares over the whole island: the
/// traffic is then one row of several, below the colour and the towns in weight.
pub const WIDE_UNDER: f32 = 0.15;

/// A ribbon's width and how far its ink goes from the paper, for weight `w` at `t` on the scale.
/// Alone, it widens as the square of `t`, so the main lines stand out. Under a Colour row
/// (`light`), it widens as the square root of the weight itself, to `WIDE_UNDER` at the scale's
/// top, in a lighter ink, so that the price under it still reads.
pub fn ribbon_look(w: f32, t: f32, sc: &Scale, light: bool) -> (f32, f32) {
    if light {
        let s = (w / sc.hi.max(1e-9)).clamp(0.0, 1.0).sqrt();
        (NARROW + (WIDE_UNDER - NARROW) * s, 0.45 + 0.4 * t)
    } else {
        (NARROW + (WIDE - NARROW) * t * t, 0.35 + 0.65 * t)
    }
}

/// The ribbons of year `k` on scale `sc`, `near` times as wide as over the whole island, and
/// lighter under a Colour row (`light`, `ribbon_look`).
/// The links at sea are drawn as lanes (`sea_lanes`) unless `sea_lanes_on` says not.
#[allow(clippy::too_many_arguments)]
pub fn ribbons(r: &Replay, g: &Ground, cen: &[(f32, f32)], k: usize, sc: &Scale, near: f32, light: bool) -> Builder {
    let mut b = Builder::default();
    let made = |c: usize| crate::network::by_wear() && r.trans[k * r.n + c] & 3 >= 2;
    let links = drawn_links(r, &g.worn, k, sc);
    let lanes_on = sea_lanes_on();
    let mut pieces: Vec<Piece> = links.iter().filter(|l| !lanes_on || l.3 != tf::SEA).map(|&(c, s, w, m)| Piece::Link(c, s, w, m)).collect();
    if lanes_on {
        // each lane in lengths of one weight
        let (lanes, folded) = sea_lanes(r, g, cen, k, &links);
        if sea_stats_on() {
            eprintln!("sea lanes: {:.2} per cent of the tonne-squares at sea in threads folded away", 100.0 * folded);
        }
        for lane in lanes {
            let mut i = 0;
            while i < lane.w.len() {
                let mut j = i + 1;
                while j < lane.w.len() && lane.w[j] == lane.w[i] {
                    j += 1;
                }
                pieces.push(Piece::Sea(lane.w[i], lane.pts[i..=j].to_vec()));
                i = j;
            }
        }
        pieces.sort_by(|a, b| a.weight().total_cmp(&b.weight()));
    }
    let t0 = std::time::Instant::now();
    if sea_stats_on() {
        let dry = |p: Vec2| world::height_at(g, p.x, p.y) >= 0.0;
        let lines: Vec<(Vec<Vec2>, bool, bool)> = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Sea(_, way) => Some((way.clone(), dry(way[0]), dry(*way.last().unwrap_or(&way[0])))),
                Piece::Link(c, s, _, m) if *m == tf::SEA => {
                    let d = tf::other_end(r.w, r.h, *c, *s)?;
                    let (a, b) = (crate::network::ways_meet(r, g, cen, k, *c), crate::network::ways_meet(r, g, cen, k, d));
                    Some((vec![a, b], dry(a), dry(b)))
                }
                _ => None,
            })
            .collect();
        eprintln!("sea lanes {} in year {}: {}", if lanes_on { "drawn as sailed" } else { "link by link" }, r.y0 + k as i32, crate::sea_lanes::stats(&lines, sea_clear(r, g)));
    }
    for (i, piece) in pieces.into_iter().enumerate() {
        let w = piece.weight();
        let t = sc.at(w);
        let (width, ink) = ribbon_look(w, t, sc, light);
        let width = width * near;
        let (c, s, m) = match piece {
            Piece::Link(c, s, _, m) => (c, s, m),
            Piece::Sea(_, way) => {
                let col = mix(PAPER, INKS[tf::SEA as usize], ink);
                let mut pts: Vec<Vec3> = way.windows(2).enumerate().flat_map(|(j, p)| line(g, (p[0].x, p[0].y), (p[1].x, p[1].y)).into_iter().skip(if j == 0 { 0 } else { 1 })).collect();
                let up = 1e-6 * i as f32;
                pts.iter_mut().for_each(|p| p.y += up);
                b.ribbon(&pts, width, col);
                continue;
            }
        };
        let Some(d) = tf::other_end(r.w, r.h, c, s) else { continue };
        // (under a Colour row what goes by land is one rust ink, road and rail alike, so the flows
        // read as one row and not as the roads' grey)
        let ink_of = if light && (m == tf::CART || m == tf::RAIL) { LAND_UNDER } else { INKS[m as usize & 3] };
        let col = mix(PAPER, ink_of, ink);
        // carting on a made road follows the road's own course (its curve, or round a meander or a
        // lake, as `network::course` draws it)
        let mut pts = if m == tf::CART && made(c) && made(d) {
            let way = crate::network::course(r, g, cen, c, d, k);
            way.pts.windows(2).enumerate().flat_map(|(j, p)| {
                let seg = line(g, (p[0].x, p[0].y), (p[1].x, p[1].y));
                // (each length after the first begins where the last ended)
                seg.into_iter().skip(if j == 0 { 0 } else { 1 })
            }).collect()
        } else {
            // (from where the ways of the one square meet to where the other's do)
            let (a, b) = (crate::network::ways_meet(r, g, cen, k, c), crate::network::ways_meet(r, g, cen, k, d));
            line(g, (a.x, a.y), (b.x, b.y))
        };
        // a hair higher for each one laid, so the heavier lie over the lighter where they meet
        let up = 1e-6 * i as f32;
        pts.iter_mut().for_each(|p| p.y += up);
        b.ribbon(&pts, width, col);
        // highways (the core's docs/rules/highways.md): a link between two squares of
        // trunk road (the record's 64) has a dark line down its middle, a bypass's (128) a red one
        let (tc, td) = (r.trans[k * r.n + c], r.trans[k * r.n + d]);
        if tc & 64 != 0 && td & 64 != 0 && !light {
            let bypass = tc & 128 != 0 || td & 128 != 0;
            pts.iter_mut().for_each(|p| p.y += 1e-4);
            b.ribbon(&pts, 0.3 * width, meshkit::hex(if bypass { 0xb3261e } else { 0x262626 }));
        }
    }
    if sea_stats_on() {
        eprintln!("sea lanes: the ribbons laid in {:.1} ms (the lanes worked out before)", t0.elapsed().as_secs_f64() * 1e3);
    }
    b
}

/// The ribbons' entity.
#[derive(Component)]
pub(crate) struct Ribbons;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(Update, lay.after(crate::overlay::paint));
}

pub(crate) fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mat = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, ..default() });
    commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(Builder::default()))), MeshMaterial3d(mat), Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster, Ribbons));
}

/// Lay the ribbons again when the view, the year or the scale changes; hide
/// them when another view or the plain map is shown. Nothing is worked out
/// while the view is not shown.
///
/// The ribbons are of the year whose roads are on screen (`carts::Roads::year`),
/// which is the clock's but for the second or two a new year's scenery takes
/// to be built: so they lie on the roads drawn, and every course they follow
/// was found with that year's scenery, off the main thread
/// (`road_course::Courses::find_year`), and is only read here. They are laid
/// off the main thread too (20 ms or more for a year, which the frame the
/// view opened or the year turned in once waited for), and put on screen
/// when laid; until then the ribbons laid last stay, if they are of the same
/// year, and none are shown if not.
#[allow(clippy::too_many_arguments)]
pub(crate) fn lay(ov: Res<MapOverlay>, roads: Res<crate::carts::Roads>, data: Res<Data>, orbit: Res<crate::Orbit>, mut meshes: ResMut<Assets<Mesh>>, mut q: Query<(&Mesh3d, &mut Visibility), With<Ribbons>>, hand: Option<Res<crate::handover::HandOver>>, mut laying: Local<Laying>) {
    let _frames = crate::frames::span(crate::frames::Sys::MapView);
    let Ok((mesh, mut vis)) = q.single_mut() else { return };
    let shown = ov.stack.get(crate::overlay::Row::Flows) == Some(M::TRAFFIC) && data.r.traffic.kept();
    let (Some(sc), Some(k)) = (ov.flow_scale().filter(|_| shown), roads.year()) else {
        vis.set_if_neq(Visibility::Hidden);
        (laying.asked, laying.task) = (None, None);
        return;
    };
    let r = &data.r;
    let k = k.min(r.ny - 1);
    let (step, near) = nearer(orbit.dist);
    let light = ov.stack.get(crate::overlay::Row::Colour).is_some();
    let key = (k, r.filled, [sc.lo.to_bits(), sc.hi.to_bits()], step, light);
    if laying.asked != Some(key) {
        laying.asked = Some(key);
        let (r, g, cen) = (data.r.clone(), data.g.clone(), data.cen.clone());
        let laid = async move { meshkit::into_mesh(world::timed("year traffic", || ribbons(&r, &g, &cen, k, &sc, near, light))) };
        if hand.is_some_and(|h| !h.in_pieces()) {
            // (pictures, which take a year whole and must not be taken before the ribbons are
            // laid, lay them here, as before)
            if let Some(mut old) = meshes.get_mut(&mesh.0) {
                *old = bevy::tasks::block_on(laid);
            }
            (laying.task, laying.drawn) = (None, Some(key));
        } else {
            laying.task = Some((key, bevy::tasks::AsyncComputeTaskPool::get().spawn(laid)));
        }
    }
    let asked = laying.asked;
    let ready = laying.task.as_mut().filter(|(at, _)| Some(*at) == asked).and_then(|(at, t)| bevy::tasks::futures::check_ready(t).map(|m| (*at, m)));
    if let Some((at, m)) = ready {
        laying.task = None;
        if let Some(mut old) = meshes.get_mut(&mesh.0) {
            *old = m;
        }
        laying.drawn = Some(at);
    }
    vis.set_if_neq(if laying.drawn.is_some_and(|d| d.0 == k) { Visibility::Inherited } else { Visibility::Hidden });
}

/// What a laying of the ribbons is for: the year, the run's years, the scale, the camera's step
/// and whether they lie under a Colour row.
type LayKey = (usize, usize, [u32; 2], i32, bool);

/// What `lay` keeps from frame to frame: the ribbons asked for (their year,
/// the run's years, the scale and the camera's step), those being laid, and
/// those on screen.
#[derive(Default)]
pub(crate) struct Laying {
    asked: Option<LayKey>,
    task: Option<(LayKey, bevy::tasks::Task<Mesh>)>,
    drawn: Option<LayKey>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_busiest_rounds_have_the_most_carts_and_every_round_has_one() {
        let w = [0.0, 5.0, 1.0, 9.0, 3.0, 0.0, 7.0, 2.0];
        let n = carts_by_weight(&w);
        assert_eq!(n, vec![1, 2, 1, 3, 1, 1, 2, 1]);
        assert!(carts_by_weight(&[]).is_empty());
    }

    #[test]
    fn the_books_flows_are_summed_a_pair_at_a_time_in_their_years() {
        // two books' years starting the run's second year: three flows and then one
        let off = [0, 3, 4];
        let key = [0, 1, 0, 0, 1, 1, 1, 0, 0, 2, 0, 1];
        let val = [10.0, 5.0, 0.1, 2.0, 30.0, 0.2, 4.0, 2.0, 0.0, 1.0, 1.0, 0.0];
        let p = pairs_of_books(&off, &key, &val, &[1.0, 3.0], 1, 4);
        assert_eq!(p.len(), 4);
        assert!(p[0].is_empty() && p[3].is_empty());
        assert_eq!(p[1].len(), 2);
        assert_eq!((p[1][0].from, p[1][0].to, p[1][0].value, p[1][0].weight, p[1][0].lead[0]), (0, 1, 35.0, 16.0, 1));
        assert_eq!((p[2][0].from, p[2][0].to), (2, 0));
        // a table that does not fit together gives nothing
        assert!(pairs_of_books(&off, &key[..5], &val, &[1.0], 0, 4).is_empty());
    }
}
