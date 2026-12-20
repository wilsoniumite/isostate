//! The showcase island (Lexi, 1 December 2026: "Could you create an island
//! purely for showing of arts assets and / or trying different water patterns
//! or other testing? One where there could be one of every building, no sense
//! of time just the choice of the seasons, would make it easy to add and check
//! out new things (like city parks) without needing to add them to the
//! simulation writ large").
//!
//! The island is drawn from a plain text map, one character to a node of the
//! simulation's grid (500 m, four to a cell), as Lexi draws her diagrams: `x`
//! land, `o` sea and the rest below (`LEGEND`). The game has one built in
//! (`assets/showcase.txt`); a `showcase.txt` beside the program, or in the
//! folder it is started from, is read in its place, so a water pattern can be
//! drawn and seen without building the game again. The map is made into the
//! new land's nodes (`land`) and a run of one year with no economy
//! (`replay`), which the viewer draws as it draws any recorded run: the
//! ground, the water, the woods, the towns, their roads and railway, and the
//! carts, trains and boats on them. The fair is laid out on the map's `D`
//! ground (fair.rs).
//!
//! Where each part is, to change it or find it:
//!
//! - the built-in map: `assets/showcase.txt`, made by `assets/showcase_map.py`,
//!   where each part of the island (the fair's ground, the coast, the creeks of
//!   the water bay, the hills, the towns) is set by its numbers; `--check`
//!   there says whether the map is still what the script makes;
//! - reading a map, and the land and the run made of it: here (`parse`,
//!   `land`, `replay`);
//! - what is at the fair, and where: fair.rs (the districts by the sheets'
//!   names, `DISTRICTS`; the sheets left out, `LEFT_OUT`; the ground,
//!   `SWATCHES`; the vehicles, `VEHICLES`; the works' looks, `looks`; the
//!   layout, `plan`);
//! - everything with a name and where it is: find.rs, which the card's Go to
//!   and the tour use, `--showcase --list` prints, and `--showcase --go NAME`
//!   puts the camera on (`--go "coke furnace 1760 38" --shot coke.png`);
//! - the land of biomes, an island of its own on the map's `g` ground: a
//!   district for each of the globe's biomes, its ground and its plants by the
//!   climate of a real place (biomes.rs, and the catalogue of living things,
//!   `living.rs`);
//! - a real place's own land: an island whose mark names a place of that
//!   catalogue (the map's Örnsköldsvik, Cairo and the rest), which grows the
//!   place's plants, each on its kind of ground by the lie of the land (wilds.rs,
//!   and `sites.rs`), and keeps its animals;
//! - drawing it all, the labels and the card: stage.rs.
//!
//! A new thing to show (city parks, say) is a sheet in `isostate-gen`'s
//! `sheets::SHEETS`: it comes to the fair by itself, in the district its name
//! puts it in, and is found by its name. The fair's test says if the fair no
//! longer fits its ground, and by how much: the ground is `FAIR` in the script.

use bevy::math::Vec2;

use crate::newland::{End, Lake, Line, NewLand};
use crate::replay::Replay;
use crate::world::{self, FARM, HEATH, PASTURE, URBAN, WOOD};

pub mod biomes;
pub mod fair;
pub mod find;
pub mod report;
pub mod roam;
pub mod stage;
pub mod what;
pub mod wilds;

/// A part of the game's own interface that the showcase has no use for (the
/// clock, the tabs, the side panel, the timeline, the map views, What's new):
/// kept hidden while the showcase is open.
#[derive(bevy::prelude::Component)]
pub struct NotInShowcase;

/// The map the game has built in.
pub const STANDARD_MAP: &str = include_str!("../assets/showcase.txt");

/// What each character of a map stands for.
pub const LEGEND: &[(char, &str)] = &[
    ('o', "sea"),
    ('x', "lowland, farmed and grazed"),
    ('w', "lowland wood"),
    ('b', "a low, flat shore: beach and dunes"),
    ('d', "a delta's land, low and level, a metre or two over the tides that come up its channels"),
    ('v', "a river's floodplain, low and level, a few metres over the river"),
    ('a', "a river's floodplain that its waters come up over in their season, two to nine metres over their low water"),
    ('c', "high ground at the sea's edge: a cliff"),
    ('h', "hills"),
    ('m', "mountains"),
    ('j', "a mountain's flanks: rising evenly from their foot, the hills round them, to their crests"),
    ('p', "a plateau of rock standing high over the land round it, its scarp steep"),
    ('e', "a high plain: level ground rising gently from where it meets the land round it, and down to the sea's shore"),
    ('k', "a kopje: a tor of granite standing over the land round it"),
    ('u', "dunes: ridges of sand along a beach, standing over the hollows between them"),
    ('s', "sands: old dunes fixed by their scrub and pines, rising gently away from the low ground and the water"),
    ('l', "a marsh's floor that the winter's water comes up over: level, a few decimetres over the sea"),
    ('n', "a lucio: the lowest of a marsh's floor, where its water stands longest"),
    ('~', "a lake"),
    ('r', "a river, from its far end to the sea or a lake; a branch off it, a stream that joins it"),
    ('f', "marsh: a fen inland, a saltmarsh by the sea"),
    ('T', "a town's ground"),
    ('D', "the fair's ground, level, where everything is set out"),
    ('g', "the land of biomes, level, set out in a district for each of the globe's biomes"),
];

/// The year the island is seen in: late enough for the railway.
pub const YEAR: i32 = 1880;
/// How high the fair's ground and the towns' stand, metres.
pub const LEVEL: f32 = 4.0;
/// A high plain's height (`e`; Lexi, 8 December 2026, "Add Amazon, Serengeti, Andalusia, and
/// Mongolia"): metres at its foot, where it meets the land round it; how much it rises in each
/// node (500 m) it lies from there; its top; and how much it falls in each node of its last ones
/// down to the sea's shore. The Serengeti's plains rise from Seronera's valley, some 1,520 m up,
/// to 1,734 m at Naabi Hill, 47 km south-east, one in two hundred and twenty; on the island one
/// in a hundred and ten, twice as steep, its land being squeezed, and level enough still for the
/// hardpan under them (sites.rs `PAN_GRADE`), from 6 m over the island's sea to 110 m.
/// Its fall to the shore, over its last node, is a bank down to the sea, steep and narrow, so that
/// the plain keeps its level ground, and its hardpan, to the coast.
pub const PLAIN: [f32; 4] = [6.0, 4.5, 110.0, 90.0];
/// A mountain's flanks (`j`; Lexi, 8 December 2026, "Add Amazon, Serengeti, Andalusia, and
/// Mongolia"): how much they rise in each node (500 m) they lie from their foot, where they meet
/// the land round them, over the hills' height (`h`), and how far over it they rise at the most.
/// A mountain (`m`) is a block of high ground eased into the land round it over a node or two, its
/// flanks a narrow step; these rise the whole way from their foot to their crests, so that a face
/// a few kilometres broad turns one way. Hustai's ridges rise some 300 to 600 m over the steppe in
/// two to four kilometres, one in six or seven, their north and east faces under the birch (sites.rs
/// `shade_of`); on the island, its heights squeezed and its land stretched, one in seven over a
/// node, to 330 m over the hills.
pub const FLANK: [f32; 2] = [70.0, 330.0];
/// How far a kopje (`k`) stands over the land round it, metres, from the first to the second: the
/// Serengeti's granite tors, ten to sixty metres over the plains, Moru's highest; drawn from the
/// height at which the top of one is bare rock (sites.rs `ROCK_RISE`).
pub const KOPJE: [f32; 2] = [22.0, 62.0];
/// How far a dune's ridge (`u`) stands over the land round it, metres, from the first to the
/// second (Lexi, 8 December 2026, "Add Amazon, Serengeti, Andalusia, and Mongolia"): Doñana's
/// mobile dunes, whose crests stand some 12 to 25 m over the corrales between them, the ridges
/// a kilometre or so apart. A ridge a node wide with its corrales either side stands half as far
/// over the land 800 m round it, dry ground and not rock (sites.rs `ROCK_RISE`), and the corrales
/// lie under it, moist where they lie lowest, as the real ones' pines stand in the damp.
pub const DUNE: [f32; 2] = [10.0, 22.0];
/// The sands' heights (`s`): metres at their foot, where they meet the low ground and the water;
/// how much they rise in each node they lie from there; how rough they are, in metres, from a
/// few nodes off; and how much they fall in each node of their last ones down to the sea's shore.
/// Doñana's cotos stand some 10 to 35 m, rising west and north away from the marsh to El Abalario's
/// 40 to 100 m, and fall to the marsh at the vera, its foot, 3 to 10 m up (GBIF's records' heights,
/// 8 December 2026).
pub const SANDS: [f32; 4] = [6.0, 0.7, 14.0, 8.0];
/// The old dunes the sands (`s`) were laid in: metres from their crests to their hollows' floors
/// at the most, and nodes from one crest to the next. Doñana's cotos lie in the ridges the wind
/// laid them in, running north-west to south-east along the Atlantic's coast, their crests the
/// dry sand's (the monte blanco's halimium and rosemary) and their hollows near the ground water
/// (the monte negro's heath, the navazos), some metres apart and a kilometre and more from crest
/// to crest; some stretches more marked than others. The land drawn between the nodes rounds
/// them off: their crests come to a tenth of the island's land as dry ground (sites.rs
/// `DRY_RISE`), as Doñana's dunes and dry sand are of its land.
pub const OLD_DUNES: [f32; 2] = [16.0, 3.4];

/// A map read from its text.
#[derive(Clone, Debug)]
pub struct Map {
    /// the nodes across and down (whole cells of four)
    pub fw: usize,
    pub fh: usize,
    /// per node, row-major: its character
    pub at: Vec<char>,
    /// the places named on the map: a digit standing on the map, and what it names
    pub names: Vec<(usize, String)>,
}

impl Map {
    pub fn w(&self) -> usize {
        self.fw / 4
    }

    pub fn h(&self) -> usize {
        self.fh / 4
    }

    fn get(&self, i: isize, j: isize) -> char {
        if i < 0 || j < 0 || i >= self.fw as isize || j >= self.fh as isize { 'o' } else { self.at[j as usize * self.fw + i as usize] }
    }
}

/// Whether a character on a map marks a place to name: a digit, or a capital letter the legend
/// has no use for (the digits alone ran out: Lexi, 3 December 2026, the water bay "missing some
/// examples"), and of any alphabet, Á, Ñ or Ö as well as A, N or O (the plain ones ran out too:
/// Lexi, 8 December 2026, "Add Amazon, Serengeti, Andalusia, and Mongolia").
fn is_mark(c: char) -> bool {
    c.is_ascii_digit() || c.is_uppercase() && !LEGEND.iter().any(|&(l, _)| l == c)
}

/// Read a map. Lines starting `#` are notes; a line `1 = The L-bend` names
/// the place where the digit 1 stands on the map (the digit is ground of the
/// kind to its left; a capital letter the legend has no use for names a place
/// as well, `A = A tideway`). The map's other lines are its rows, top row
/// first; rows shorter than the longest, and the edges up to a whole cell, are
/// sea.
pub fn parse(text: &str) -> Result<Map, String> {
    let mut rows: Vec<Vec<char>> = Vec::new();
    let mut named: Vec<(char, String)> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim_end();
        if line.trim_start().starts_with('#') {
            continue;
        }
        let t = line.trim();
        if let Some((d, words)) = t.split_once('=') {
            let d = d.trim();
            let mut cs = d.chars();
            match (cs.next(), cs.next()) {
                (Some(c), None) if is_mark(c) => {
                    named.push((c, words.trim().to_string()));
                    continue;
                }
                _ => return Err(format!("line {}: a name goes after a single digit or capital letter, as \"1 = The L-bend\"", n + 1)),
            }
        }
        if t.is_empty() && rows.is_empty() {
            continue;
        }
        rows.push(line.chars().collect());
    }
    while rows.last().is_some_and(|r| r.iter().all(|c| c.is_whitespace())) {
        rows.pop();
    }
    if rows.is_empty() {
        return Err("the map has no rows".into());
    }
    let wide = rows.iter().map(Vec::len).max().unwrap_or(0);
    let (fw, fh) = (wide.div_ceil(4).max(1) * 4, rows.len().div_ceil(4) * 4);
    let mut at = vec!['o'; fw * fh];
    let mut marks: Vec<(char, usize)> = Vec::new();
    for (j, row) in rows.iter().enumerate() {
        for (i, &c) in row.iter().enumerate() {
            let c = if c == ' ' { 'o' } else { c };
            let k = j * fw + i;
            if is_mark(c) {
                marks.push((c, k));
                at[k] = if i > 0 { at[k - 1] } else { 'o' };
            } else if LEGEND.iter().any(|&(l, _)| l == c) {
                at[k] = c;
            } else {
                return Err(format!("row {}, column {}: \"{c}\" is not on the map's legend", j + 1, i + 1));
            }
        }
    }
    let names = marks.iter().map(|&(c, k)| (k, named.iter().find(|(d, _)| *d == c).map_or_else(|| format!("Place {c}"), |(_, w)| w.clone()))).collect();
    Ok(Map { fw, fh, at, names })
}

/// The map to use, and where it was read from: `showcase.txt` beside the
/// program or in the folder it was started from, if there is one, else the
/// one built in. A map that cannot be read is said, and the built-in one used.
pub fn map() -> (Map, String) {
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("showcase.txt")));
    for path in beside.into_iter().chain([std::path::PathBuf::from("showcase.txt")]) {
        if let Ok(text) = std::fs::read_to_string(&path) {
            match parse(&text) {
                Ok(m) => return (m, path.display().to_string()),
                Err(e) => eprintln!("showcase: {} could not be read ({e}); the built-in map is used", path.display()),
            }
        }
    }
    (parse(STANDARD_MAP).expect("the built-in showcase map reads"), "the built-in map".into())
}

/// A look file to open the showcase in, if there is one: `look.toml` beside the program or in
/// the folder it was started from. A colour changed there shows after F5.
pub fn look_file() -> Option<String> {
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("look.toml")));
    beside.into_iter().chain([std::path::PathBuf::from("look.toml")]).find(|p| p.is_file()).map(|p| p.display().to_string())
}

/// Whether a character is the sea's or a lake's.
fn wet(c: char) -> bool {
    c == 'o' || c == '~'
}

/// How far each node of a map `fw` by `fh` nodes lies from the nearest node `from` takes, in
/// nodes (a node itself so taken, nought; and no farther than the map's breadth where none is):
/// the land's distance from its foot, for the sands' heights (`SANDS`).
fn reach(fw: usize, fh: usize, from: &dyn Fn(usize) -> bool) -> Vec<f32> {
    let far = (fw + fh) as f32;
    let mut d: Vec<f32> = (0..fw * fh).map(|k| if from(k) { 0.0 } else { far }).collect();
    let diagonal = std::f32::consts::SQRT_2;
    // two sweeps, down and back up, each node taking its neighbours' distance and the step
    for pass in 0..2 {
        for t in 0..fw * fh {
            let k = if pass == 0 { t } else { fw * fh - 1 - t };
            let (i, j) = ((k % fw) as isize, (k / fw) as isize);
            let s = if pass == 0 { -1 } else { 1 };
            for (a, b, step) in [(s, 0, 1.0), (-1, s, diagonal), (0, s, 1.0), (1, s, diagonal)] {
                let (u, v) = (i + a, j + b);
                if u >= 0 && v >= 0 && u < fw as isize && v < fh as isize {
                    let q = v as usize * fw + u as usize;
                    d[k] = d[k].min(d[q] + step);
                }
            }
        }
    }
    d
}

/// The map's nodes made the new land: heights by the legend, a little rough
/// on the hills; the sea deepening away from the shore; a lake's bed under
/// its water; each river a line from its far end to the sea.
pub fn land(m: &Map, fair: &fair::Fair) -> NewLand {
    let (fw, fh) = (m.fw, m.fh);
    let n = fw * fh;
    let xy = |k: usize| ((k % fw) as f32 + 0.5, (k / fw) as f32 + 0.5);
    let rough = |k: usize| {
        let (x, y) = xy(k);
        0.5 + 0.5 * (0.65 * world::vnoise(x * 0.18, y * 0.18, 701) + 0.35 * world::vnoise(x * 0.5, y * 0.5, 703))
    };
    // the land's own height
    let mut height: Vec<f32> = (0..n)
        .map(|k| match m.at[k] {
            'x' | 'w' => LEVEL + 1.5 * rough(k),
            'b' => 1.2,
            // (a delta's floor: the Sundarbans' stands 0.9 to 2.1 m over the sea, and its basins,
            // the marsh in the middle of each island, lower)
            'd' => 1.0 + rough(k),
            // (a river's floodplain: the Nile's at Cairo stands some 23 m over the sea, 4 to 6 m
            // over the river's pool)
            'v' => LEVEL + rough(k),
            // (a floodplain the river comes up over for months each year, as the Amazon's várzea
            // does at Manaus, some ten metres from its low water to its high: from two to nine
            // metres over the low water, its higher ground, the levees, under the water the
            // shortest while and its lowest the longest, so that the flood comes in over it
            // little by little: living.rs `Place::rises`)
            'a' => 2.0 + 7.0 * rough(k),
            // (a plateau: the Mokattam rises to 205 m over the sea, its scarp some 180 m over
            // the floodplain, drawn a little lower; not eased into the land round it, as hills
            // are, so that its scarp stays steep)
            'p' => 120.0 + 50.0 * rough(k),
            // (a marsh's floor that the winter's water comes up over: Doñana's marisma, level
            // and a few decimetres over the sea, its vetas, the old levees and bars, the highest
            // of it, standing out of the water at its highest, and its lucios the lowest; the
            // real marsh stands a metre or two over the Atlantic, which does not matter for its
            // ground, its water being the winter's rain and not the sea's: living.rs
            // `Place::rises`)
            'l' => 0.05 + 0.85 * rough(k),
            'n' => 0.02 + 0.06 * rough(k),
            // (set again once the rivers are laid: a little over the tide, or the river nearest)
            'f' => 0.3,
            'c' => 28.0 + 10.0 * rough(k),
            // (and a mountain's flanks: the hills', rising from their foot, below)
            'h' | 'j' => 45.0 + 90.0 * rough(k),
            'm' => 220.0 + 260.0 * rough(k),
            // (a high plain, a kopje, sands and dunes: set below, from the land round them)
            'e' | 'k' | 's' | 'u' => LEVEL,
            'T' | 'D' | 'g' => LEVEL,
            'r' => LEVEL,
            _ => 0.0,
        })
        .collect();
    // a high plain: rising from its foot, the land round it that is neither plain nor kopje (the
    // sea none of it), `PLAIN` metres to each node it lies from there, to its top, and coming down
    // to the sea's shore over its last nodes; a little rough
    let around = |k: usize, want: &dyn Fn(char) -> bool| {
        let (i, j) = ((k % fw) as isize, (k / fw) as isize);
        [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].iter().any(|&(a, b)| want(m.get(i + a, j + b)))
    };
    let plain: Vec<usize> = (0..n).filter(|&k| m.at[k] == 'e').collect();
    if !plain.is_empty() {
        let foot: Vec<(f32, f32)> = (0..n).filter(|&k| !matches!(m.at[k], 'o' | '~' | 'e' | 'k') && around(k, &|c| c == 'e')).map(xy).collect();
        let shore: Vec<(f32, f32)> = (0..n).filter(|&k| m.at[k] == 'o' && around(k, &|c| c == 'e')).map(xy).collect();
        let [low, rise, top, fall] = PLAIN;
        let nearest = |at: (f32, f32), of: &[(f32, f32)]| of.iter().map(|&(x, y)| (x - at.0).hypot(y - at.1)).fold(f32::MAX, f32::min);
        for k in plain {
            let up = (low + rise * nearest(xy(k), &foot)).min(top);
            let down = LEVEL + fall * (nearest(xy(k), &shore) - 1.0);
            height[k] = up.min(down) + 2.0 * rough(k);
        }
    }
    // a mountain's flanks: rising from their foot, the land round them (the sea none of it),
    // `FLANK` metres to each node they lie from there, over the hills' height
    let flanks: Vec<usize> = (0..n).filter(|&k| m.at[k] == 'j').collect();
    if !flanks.is_empty() {
        let foot = reach(fw, fh, &|k| m.at[k] != 'j');
        let [rise, most] = FLANK;
        for k in flanks {
            height[k] += (rise * foot[k]).min(most);
        }
    }
    // hills and mountains eased into what is round them, twice, so they are no blocks
    for _ in 0..2 {
        let was = height.clone();
        for k in (0..n).filter(|&k| matches!(m.at[k], 'h' | 'm' | 'j')) {
            let (i, j) = ((k % fw) as isize, (k / fw) as isize);
            let mut sum = 0.0;
            let mut count = 0.0;
            for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let c = m.get(i + a, j + b);
                // (a kopje on a hill is set over it below, not eased into it)
                if !wet(c) && c != 'k' {
                    sum += was[((j + b) * fw as isize + i + a) as usize];
                    count += 1.0;
                }
            }
            height[k] = sum / count;
        }
    }
    // a kopje: `KOPJE` metres over the land round it (all but the sea, the lakes and the other
    // kopjes within two nodes), not eased, so that it stands steep out of the plain
    let [over, most] = KOPJE;
    for k in (0..n).filter(|&k| m.at[k] == 'k') {
        let (i, j) = ((k % fw) as isize, (k / fw) as isize);
        let (mut sum, mut count) = (0.0, 0.0);
        for b in -2..=2isize {
            for a in -2..=2isize {
                let c = m.get(i + a, j + b);
                if c != 'k' && !wet(c) {
                    sum += height[((j + b) * fw as isize + i + a) as usize];
                    count += 1.0;
                }
            }
        }
        height[k] = if count > 0.0 { sum / count } else { LEVEL } + over + (most - over) * rough(k);
    }
    // sands: rising from their foot, the low ground and the water (all but the sands, the dunes
    // and the sea), `SANDS` metres to each node they lie from there, rough but at their foot, and
    // coming down to the sea's shore over their last nodes; then the dunes' ridges, `DUNE` metres
    // over the land round them (all but the sea, the lakes and the other ridges within two nodes)
    if m.at.iter().any(|&c| c == 's') {
        let low = reach(fw, fh, &|k| !matches!(m.at[k], 's' | 'u' | 'o'));
        let sea = reach(fw, fh, &|k| m.at[k] == 'o');
        let [foot, rise, rough_m, fall] = SANDS;
        let [ridge, apart] = OLD_DUNES;
        for k in (0..n).filter(|&k| m.at[k] == 's') {
            // the old dunes' ridges, north-west to south-east, more marked in some stretches
            let (x, y) = xy(k);
            let across = (x - y) * std::f32::consts::FRAC_1_SQRT_2 / apart + 0.25 * world::vnoise(x * 0.15, y * 0.15, 709);
            let marked = 0.5 + 0.5 * world::vnoise(x * 0.12, y * 0.12, 711);
            let dunes = 0.5 * ridge * marked * (std::f32::consts::TAU * across).cos();
            let up = foot + rise * low[k] + rough_m * rough(k) * (low[k] / 4.0).min(1.0) + dunes * (low[k] / 3.0).min(1.0);
            height[k] = up.min(LEVEL + fall * (sea[k] - 1.0));
        }
    }
    let [over, most] = DUNE;
    for k in (0..n).filter(|&k| m.at[k] == 'u') {
        let (i, j) = ((k % fw) as isize, (k / fw) as isize);
        let (mut sum, mut count) = (0.0, 0.0);
        for b in -2..=2isize {
            for a in -2..=2isize {
                let c = m.get(i + a, j + b);
                if c != 'u' && !wet(c) {
                    sum += height[((j + b) * fw as isize + i + a) as usize];
                    count += 1.0;
                }
            }
        }
        height[k] = if count > 0.0 { sum / count } else { LEVEL } + over + (most - over) * rough(k);
    }
    // the sea, deeper the further from land: a few metres by the shore, to eighty
    let mut dist = vec![u32::MAX; n];
    let mut queue = std::collections::VecDeque::new();
    for k in (0..n).filter(|&k| m.at[k] != 'o') {
        dist[k] = 0;
        queue.push_back(k);
    }
    while let Some(k) = queue.pop_front() {
        let (i, j) = ((k % fw) as isize, (k / fw) as isize);
        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (x, y) = (i + a, j + b);
            if x >= 0 && y >= 0 && x < fw as isize && y < fh as isize {
                let q = y as usize * fw + x as usize;
                if dist[q] == u32::MAX {
                    dist[q] = dist[k] + 1;
                    queue.push_back(q);
                }
            }
        }
    }
    for k in (0..n).filter(|&k| m.at[k] == 'o') {
        height[k] = -(2.5 + 3.5 * dist[k] as f32).min(80.0);
    }
    // the lakes: each patch of `~` one lake, its water a little under the lowest land round it
    let mut lake = vec![0u8; n];
    let mut lakes: Vec<Lake> = Vec::new();
    for start in 0..n {
        if m.at[start] != '~' || lake[start] != 0 || lakes.len() >= 254 {
            continue;
        }
        let id = lakes.len() as u8 + 1;
        let mut patch = vec![start];
        lake[start] = id;
        let mut i = 0;
        let mut shore = f32::MAX;
        while i < patch.len() {
            let k = patch[i];
            i += 1;
            let (x, y) = ((k % fw) as isize, (k / fw) as isize);
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let c = m.get(x + a, y + b);
                if c == '~' {
                    let q = ((y + b) * fw as isize + x + a) as usize;
                    if lake[q] == 0 {
                        lake[q] = id;
                        patch.push(q);
                    }
                } else if c != 'o' {
                    shore = shore.min(height[((y + b) * fw as isize + x + a) as usize]);
                }
            }
        }
        let level = if shore == f32::MAX { LEVEL } else { (shore - 0.8).max(1.0) };
        for &k in &patch {
            height[k] = level - 4.0;
        }
        let (sx, sy) = patch.iter().fold((0.0, 0.0), |a, &k| (a.0 + xy(k).0, a.1 + xy(k).1));
        let (cx, cy) = (sx / patch.len() as f32 / 4.0, sy / patch.len() as f32 / 4.0);
        lakes.push(Lake { level, area_km2: patch.len() as f32 * 0.25, depth: 4.0, x: cx, y: cy, outlet: (cx, cy), outflow: 0.0 });
    }
    // the rivers: each run of `r` a river from its far end to where it ends, the sea where the run
    // comes to it and else a lake it comes to; a run that leaves a lake for the sea rises in the
    // lake; and a branch of a run off its river is a stream that joins the river there
    let step = |k: usize, dirs: &[(isize, isize)]| -> Vec<usize> {
        let (x, y) = ((k % fw) as isize, (k / fw) as isize);
        dirs.iter()
            .filter_map(|&(a, b)| {
                let (u, v) = (x + a, y + b);
                (u >= 0 && v >= 0 && u < fw as isize && v < fh as isize).then(|| v as usize * fw + u as usize)
            })
            .collect()
    };
    const FOUR: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    const EIGHT: [(isize, isize); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
    // the ways back to `from` through the nodes `within` lets in, and every node reached, nearest first
    let ways = |from: usize, within: &dyn Fn(usize) -> bool| {
        let mut back = std::collections::HashMap::new();
        back.insert(from, from);
        let mut order = vec![from];
        let mut i = 0;
        while i < order.len() {
            let k = order[i];
            i += 1;
            for q in step(k, &EIGHT) {
                if within(q) && !back.contains_key(&q) {
                    back.insert(q, k);
                    order.push(q);
                }
            }
        }
        (back, order)
    };
    // the way from `to` back to the node the ways began at
    let way_back = |back: &std::collections::HashMap<usize, usize>, to: usize| {
        let mut path = vec![to];
        while back[path.last().unwrap()] != *path.last().unwrap() {
            path.push(back[path.last().unwrap()]);
        }
        path
    };
    let node_pt = |k: usize| Vec2::new(xy(k).0 / 4.0, xy(k).1 / 4.0);
    // the land along each node's banks: the lowest of the land round it, but the rivers, the sea,
    // the lakes and the marsh (`f`, set from the river below); none where there is none
    let bank: Vec<f32> = (0..n)
        .map(|k| step(k, &EIGHT).into_iter().filter(|&q| !matches!(m.at[q], 'r' | 'f' | 'o' | '~')).map(|q| height[q]).fold(f32::MAX, f32::min))
        .collect();
    let mut flow = vec![0.0f32; n];
    let mut lines: Vec<Line> = Vec::new();
    let mut seen = vec![false; n];
    for start in 0..n {
        if m.at[start] != 'r' || seen[start] {
            continue;
        }
        let mut patch = vec![start];
        seen[start] = true;
        let mut i = 0;
        while i < patch.len() {
            let k = patch[i];
            i += 1;
            for q in step(k, &EIGHT) {
                if m.at[q] == 'r' && !seen[q] {
                    seen[q] = true;
                    patch.push(q);
                }
            }
        }
        let by = |k: usize, want: &dyn Fn(usize) -> bool| step(k, &FOUR).into_iter().find(|&q| want(q));
        let sea = |q: usize| m.at[q] == 'o';
        let a_lake = |q: usize| lake[q] != 0;
        // where it ends: the sea, else a lake
        let Some((mouth, water, end)) = patch.iter().find_map(|&k| by(k, &sea).map(|q| (k, q, End::Sea))).or_else(|| patch.iter().find_map(|&k| by(k, &a_lake).map(|q| (k, q, End::Lake(lake[q] as usize - 1))))) else {
            continue;
        };
        let in_patch: std::collections::HashSet<usize> = patch.iter().copied().collect();
        let (back, order) = ways(mouth, &|q| in_patch.contains(&q));
        // the river: from the lake it leaves, if it leaves one for the sea, else from its far end
        let source = match end {
            End::Sea => patch.iter().copied().find(|&k| k != mouth && by(k, &a_lake).is_some()),
            _ => None,
        };
        let stem = way_back(&back, source.unwrap_or(*order.last().unwrap()));
        let main = lines.len();
        lay_river(&stem, water, end, false, &mut lines, &mut lakes, &mut height, &mut flow, &lake, &bank, &node_pt, &step);
        // the streams that join it, each from its own far end
        let on_stem: std::collections::HashSet<usize> = stem.iter().copied().collect();
        let mut left: std::collections::HashSet<usize> = patch.iter().copied().filter(|k| !on_stem.contains(k)).collect();
        while let Some(start) = left.iter().copied().filter(|&k| step(k, &EIGHT).iter().any(|q| on_stem.contains(q))).min() {
            let (back, order) = ways(start, &|q| left.contains(&q));
            let joins = step(start, &EIGHT).into_iter().find(|q| on_stem.contains(q)).unwrap();
            let way = way_back(&back, *order.last().unwrap());
            lay_river(&way, joins, End::River(main), true, &mut lines, &mut lakes, &mut height, &mut flow, &lake, &bank, &node_pt, &step);
            for k in order {
                left.remove(&k);
            }
        }
    }
    // marsh (`f`): by the sea a saltmarsh, a little over the tide; inland a fen, a little over the
    // river nearest it
    for k in (0..n).filter(|&k| m.at[k] == 'f') {
        let (x, y) = ((k % fw) as isize, (k / fw) as isize);
        let mut by_sea = false;
        let mut river = f32::MAX;
        for b in -4..=4isize {
            for a in -4..=4isize {
                match m.get(x + a, y + b) {
                    'o' => by_sea = true,
                    'r' => river = river.min(height[((y + b) * fw as isize + x + a) as usize]),
                    _ => {}
                }
            }
        }
        height[k] = if by_sea { 0.3 } else if river < f32::MAX { river + 0.25 } else { LEVEL - 0.5 };
    }
    let (w, h) = (m.w(), m.h());
    // the swatch of marsh: its nodes wet, to its square's edges; and a river's floodplain its
    // flood plain
    let mut wet: Vec<u8> = m
        .at
        .iter()
        .map(|&c| match c {
            'f' => crate::newland::WET_MARSH,
            'v' | 'a' | 'l' | 'n' => crate::newland::WET_PLAIN,
            _ => 0,
        })
        .collect();
    // a river through a fen runs through marsh, not through a strip of dry ground of its own
    for k in 0..fw * fh {
        let (i, j) = (k % fw, k / fw);
        let fen = |di: isize, dj: isize| {
            let (a, b) = (i as isize + di, j as isize + dj);
            a >= 0 && b >= 0 && (a as usize) < fw && (b as usize) < fh && m.at[b as usize * fw + a as usize] == 'f'
        };
        if m.at[k] == 'r' && (fen(-1, 0) && fen(1, 0) || fen(0, -1) && fen(0, 1)) {
            wet[k] = crate::newland::WET_MARSH;
        }
    }
    for (k, s) in fair.swatches.iter().enumerate().filter(|(_, s)| s.marsh) {
        let (i0, j0) = ((s.lo.x as usize * 4).saturating_sub(4), (s.lo.y as usize * 4).saturating_sub(4));
        for j in j0..(j0 + (fair::SWATCH + 2) * 4).min(fh) {
            for i in i0..(i0 + (fair::SWATCH + 2) * 4).min(fw) {
                if m.at[j * fw + i] != 'o' && fair.swatch_at((i as f32 + 0.5) / 4.0, (j as f32 + 0.5) / 4.0) == Some(k) {
                    wet[j * fw + i] = crate::newland::WET_MARSH;
                }
            }
        }
    }
    let lake_cell = (0..w * h).map(|c| (0..16).filter(|&q| lake[((c / w) * 4 + q / 4) * fw + (c % w) * 4 + q % 4] != 0).count() >= 8).collect();
    NewLand {
        w,
        h,
        fine: 4,
        fw,
        fh,
        height,
        rock: vec![0; n],
        lake,
        wet,
        flow,
        lines,
        oxbows: Vec::new(),
        lakes,
        drowned: 0.0,
        lake_cell,
        shore: vec![false; w * h],
        estuary: vec![false; w * h],
        middles: Default::default(),
        living: None,
        deposits: Default::default(),
        year: None,
    }
}

/// Lay a river along `path` (nodes, from its far end to the one by the water it ends in), on into
/// the node `water` (the sea's, a lake's, or the river's it joins), and set the ground along it a
/// little over its water. A river whose far end is by a lake rises in it. Its level falls evenly
/// from where it rises to the water it ends in; a stream is narrower than a river.
#[allow(clippy::too_many_arguments)]
fn lay_river(
    path: &[usize],
    water: usize,
    end: End,
    stream: bool,
    lines: &mut Vec<Line>,
    lakes: &mut [Lake],
    height: &mut [f32],
    flow: &mut [f32],
    lake: &[u8],
    bank: &[f32],
    node_pt: &dyn Fn(usize) -> Vec2,
    step: &dyn Fn(usize, &[(isize, isize)]) -> Vec<usize>,
) {
    let from_lake = step(path[0], &[(1, 0), (-1, 0), (0, 1), (0, -1)]).into_iter().find(|&q| lake[q] != 0);
    let mut pts: Vec<Vec2> = from_lake.map(node_pt).into_iter().chain(path.iter().map(|&k| node_pt(k))).collect();
    pts.push(node_pt(water));
    let lead = from_lake.is_some() as usize;
    let end_level = match end {
        // (the showcase lays no globe's river)
        End::Sea | End::Land => 0.0,
        End::Lake(l) => lakes[l].level,
        End::River(r) => {
            let at = node_pt(water);
            let line = &lines[r];
            line.pts.iter().zip(&line.level).min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at))).map_or(0.0, |(_, l)| *l)
        }
    };
    let top = match from_lake {
        Some(q) => lakes[lake[q] as usize - 1].level,
        None => path.iter().map(|&k| height[k]).fold(LEVEL, f32::max) - 1.0,
    }
    .max(end_level + 0.6);
    if let Some(q) = from_lake {
        let l = &mut lakes[lake[q] as usize - 1];
        l.outlet = (node_pt(q).x, node_pt(q).y);
        l.outflow = 8.0;
    }
    let count = pts.len();
    let t = |i: usize| i as f32 / (count - 1).max(1) as f32;
    let mut level: Vec<f32> = (0..count).map(|i| top + (end_level - top) * t(i)).collect();
    // its water never standing over the land along its banks (`BANK`), nor rising on its way
    // down, nor falling below where it ends: a caño across Doñana's marsh, whose floor stands
    // a few decimetres over the sea, runs at the sea's level and not on a bank of its own
    for (i, &k) in path.iter().enumerate() {
        let at = i + lead;
        let mut l = level[at].min(bank[k] - BANK);
        if at > 0 {
            l = l.min(level[at - 1]);
        }
        level[at] = l.max(end_level);
    }
    let (w0, w1, f0, f1) = if stream { (4.0, 10.0, 0.5, 4.0) } else { (6.0, 28.0, 1.0, 15.0) };
    for (i, &k) in path.iter().enumerate() {
        let l = level[i + lead];
        flow[k] = f0 + (f1 - f0) * t(i + lead);
        height[k] = height[k].min(l + 1.0).max(l + 0.3).min(bank[k].max(l + 0.3));
    }
    lines.push(Line {
        width: (0..count).map(|i| w0 + (w1 - w0) * t(i)).collect(),
        level,
        flow: (0..count).map(|i| f0 + (f1 - f0) * t(i)).collect(),
        pts,
        end,
    });
}

/// How far under the land along its banks a river's water stands at the most, metres
/// (`lay_river`).
const BANK: f32 = 0.3;

/// The towns' names, in the order their ground comes on the map, top row first.
pub const TOWN_NAMES: &[&str] = &["Showhaven", "Fairfield", "Sampleby", "Gallery Bay"];

/// What the cell `c` mostly is on the map, of its sixteen nodes.
fn mostly(m: &Map, c: usize) -> char {
    let (w, fw) = (m.w(), m.fw);
    let mut counts: Vec<(char, usize)> = Vec::new();
    for q in 0..16 {
        let ch = m.at[((c / w) * 4 + q / 4) * fw + (c % w) * 4 + q % 4];
        match counts.iter_mut().find(|(c, _)| *c == ch) {
            Some(e) => e.1 += 1,
            None => counts.push((ch, 1)),
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    counts[0].0
}

/// The showcase's ground `g`, made of its run `r`, laid as the fair asks: each swatch of ground
/// its own through and through, square to its straight edges; and the ground of the land of
/// biomes and of each real place's land worked out from its conditions, each district's place's
/// and each real place's, over its kinds of ground, its woods' floors where its trees stand by the
/// look's stands (`Look::stands`). As the showcase opens, and as `--places` and its test
/// (report.rs) read it.
pub fn lay_ground(fair: &fair::Fair, g: &mut world::Ground, r: &Replay, lk: &crate::look::Look) {
    fair::shape_swatches(fair, &mut g.land, r);
    g.squares = fair.squares();
    let cat = crate::living::Catalogue::standard();
    g.conditions = crate::conditions::Field::new(g.w, g.h);
    fair.biomes.lay(cat, &mut g.conditions);
    wilds::lay(&fair.wilds, cat, &mut g.conditions);
    g.sites = wilds::sites_grid(&fair.wilds, cat, &crate::woods::Standing::of(cat, lk), g);
}

/// The map made a run of one year, `YEAR`, with no economy: the land as
/// `land` makes it; each cell's ground by what the map mostly has there
/// (farmed and grazed lowland with some wood, as the test islands have it;
/// woods; rough grazing and heath on the hills; heath on the mountains;
/// built ground for a town); a town on each patch of `T`; and a main road and
/// a railway from each town to the next.
pub fn replay(m: &Map, fair: &fair::Fair) -> Replay {
    let land = land(m, fair);
    let (w, h) = (m.w(), m.h());
    let n = w * h;
    let wet_cell: Vec<bool> = (0..n).map(|c| (0..16).filter(|&q| wet(m.at[((c / w) * 4 + q / 4) * m.fw + (c % w) * 4 + q % 4])).count() > 8).collect();
    let peak = |c: usize| (0..16).map(|q| land.height[((c / w) * 4 + q / 4) * m.fw + (c % w) * 4 + q % 4]).fold(f32::MIN, f32::max);
    let terrain: Vec<u8> = (0..n).map(|c| if wet_cell[c] { 0 } else if peak(c) >= 200.0 { 3 } else if peak(c) >= 40.0 { 2 } else { 1 }).collect();
    // the towns: each patch of `T` cells, at its middle cell
    let kind: Vec<char> = (0..n).map(|c| mostly(m, c)).collect();
    let mut town_cells: Vec<usize> = Vec::new();
    let mut done = vec![false; n];
    for c in 0..n {
        if kind[c] != 'T' || done[c] {
            continue;
        }
        let mut patch = vec![c];
        done[c] = true;
        let mut i = 0;
        while i < patch.len() {
            let k = patch[i];
            i += 1;
            for q in [k.wrapping_sub(1), k + 1, k.wrapping_sub(w), k + w] {
                if q < n && kind[q] == 'T' && !done[q] && (q % w).abs_diff(k % w) <= 1 {
                    done[q] = true;
                    patch.push(q);
                }
            }
        }
        let (sx, sy) = patch.iter().fold((0usize, 0usize), |a, &k| (a.0 + k % w, a.1 + k / w));
        let mid = (sy / patch.len()) * w + sx / patch.len();
        town_cells.push(if patch.contains(&mid) { mid } else { patch[0] });
    }
    let mut r = crate::replay::made_up(1, w, h, terrain, vec![0; n], vec![0; n], vec![-1; n], &town_cells, Some(land));
    r.y0 = YEAR;
    for (t, town) in r.header.towns.iter_mut().enumerate() {
        town.name = TOWN_NAMES.get(t).map_or_else(|| format!("Town {}", t + 1), |s| s.to_string());
        town.founded = YEAR - 120;
    }
    // (towns of some size: a harbour puts out a boat for each 6,000 or so of its town's people)
    for t in 0..r.n_towns {
        r.town_pop[t] = 30000.0;
        r.town_urban[t] = 24000.0;
    }
    // each cell's ground
    for c in 0..n {
        if r.terrain[c] == 0 {
            continue;
        }
        let odd = (c % w + c / w) % 2 == 1;
        // (a real place's land is the woods' floor: its own plants are grown on it, wilds.rs)
        let wild = fair.wilds.iter().any(|wl| wl.has_cell(c, w));
        let (a, b, s) = match kind[c] {
            _ if wild => (WOOD, WOOD, 255),
            'w' => (WOOD, WOOD, 255),
            'T' => (URBAN, URBAN, 255),
            'D' | 'g' => (PASTURE, PASTURE, 255),
            'h' => if odd { (PASTURE, HEATH, 153) } else { (PASTURE, WOOD, 128) },
            'm' | 'j' => if odd { (HEATH, WOOD, 179) } else { (HEATH, HEATH, 255) },
            _ => match (r.terrain[c], odd) {
                (1, false) => (FARM, PASTURE, 153),
                (1, true) => (FARM, WOOD, 179),
                (2, false) => (PASTURE, WOOD, 128),
                (2, true) => (PASTURE, HEATH, 153),
                (_, false) => (WOOD, HEATH, 102),
                (_, true) => (PASTURE, HEATH, 77),
            },
        };
        (r.mix_a[c], r.mix_b[c], r.mix_s[c]) = (a, b, s);
        if kind[c] == 'T' {
            r.use_[c] = r.header.urban_use();
            r.inten[c] = 200;
        }
    }
    // the fair's swatches of ground, each a square of cells of one kind
    for s in &fair.swatches {
        for dy in 0..fair::SWATCH {
            for dx in 0..fair::SWATCH {
                let c = s.cell + dy * w + dx;
                (r.mix_a[c], r.mix_b[c], r.mix_s[c]) = (s.class, s.class, 255);
            }
        }
    }
    // a main road and a railway from each town to the next, straight across the cells between;
    // and a main road round the fair, a cell out from its ground, joined to each town (carts set
    // out on a round from about one road's square in thirty: trains::road_routes)
    let mut lay = |a: (usize, usize), b: (usize, usize), bits: u8| {
        let ((x0, y0), (x1, y1)) = ((a.0 as f32, a.1 as f32), (b.0 as f32, b.1 as f32));
        let steps = ((x1 - x0).abs().max((y1 - y0).abs()) as usize).max(1);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let (x, y) = ((x0 + (x1 - x0) * t).round() as usize, (y0 + (y1 - y0) * t).round() as usize);
            let c = y.min(h - 1) * w + x.min(w - 1);
            if r.terrain[c] > 0 {
                r.trans[c] = (r.trans[c] & !3) | 3 | bits;
            }
        }
    };
    let at = |c: usize| (c % w, c / w);
    for pair in town_cells.windows(2) {
        lay(at(pair[0]), at(pair[1]), 4);
    }
    let (lo, hi) = fair.ground;
    if lo.x < hi.x {
        let (x0, y0) = ((lo.x.floor() as usize).saturating_sub(1), (lo.y.floor() as usize).saturating_sub(1));
        let (x1, y1) = ((hi.x.ceil() as usize).min(w - 1), (hi.y.ceil() as usize).min(h - 1));
        for (a, b) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] {
            lay(a, b, 0);
        }
        for &t in &town_cells {
            let (tx, ty) = at(t);
            lay((x1, ty.clamp(y0, y1)), (tx, ty), 0);
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every river on the built-in map runs on to the sea or a lake: a river that reaches
    /// neither is not laid (`land`) and stands as a bank of land at the map's level, as the caños
    /// across Doñana's marsh did while the Lucio del Rey's mark stood on one of them and cut it.
    #[test]
    fn every_river_on_the_map_reaches_the_sea_or_a_lake() {
        let m = parse(STANDARD_MAP).unwrap();
        let land = land(&m, &fair::Fair::default());
        let (fw, fh) = (m.fw as isize, m.fh as isize);
        let at = |x: isize, y: isize| if x < 0 || y < 0 || x >= fw || y >= fh { None } else { Some((y * fw + x) as usize) };
        let mut seen = vec![false; m.at.len()];
        let mut cut = Vec::new();
        for start in (0..m.at.len()).filter(|&k| m.at[k] == 'r') {
            if seen[start] {
                continue;
            }
            seen[start] = true;
            let (mut patch, mut i) = (vec![start], 0);
            while i < patch.len() {
                let (x, y) = ((patch[i] % m.fw) as isize, (patch[i] / m.fw) as isize);
                i += 1;
                for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    if let Some(q) = at(x + a, y + b).filter(|&q| m.at[q] == 'r' && !seen[q]) {
                        seen[q] = true;
                        patch.push(q);
                    }
                }
            }
            let ends = patch.iter().any(|&k| {
                let (x, y) = ((k % m.fw) as isize, (k / m.fw) as isize);
                [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| at(x + a, y + b).is_some_and(|q| m.at[q] == 'o' || land.lake[q] != 0))
            });
            if !ends {
                cut.push((start % m.fw, start / m.fw, patch.len()));
            }
        }
        assert!(cut.is_empty(), "rivers (node x, y and how many nodes) that reach neither the sea nor a lake: {cut:?}");
    }

    #[test]
    fn the_built_in_map_reads_and_makes_an_island() {
        let m = parse(STANDARD_MAP).unwrap();
        assert!(m.fw % 4 == 0 && m.fh % 4 == 0 && m.w() >= 20 && m.h() >= 16, "{} by {}", m.fw, m.fh);
        let r = replay(&m, &fair::Fair::default());
        let land = r.terrain.iter().filter(|&&t| t > 0).count();
        assert!(land > r.n / 4, "{land} land cells of {}", r.n);
        assert!(r.n_towns >= 2, "{} towns", r.n_towns);
        // every place named on the map has a name
        assert!(!m.names.is_empty() && m.names.iter().all(|(_, s)| !s.is_empty() && !s.starts_with("Place ")), "{:?}", m.names);
        // and the ground is made of it without a fault
        let g = world::build_ground(&r);
        assert!(g.laid.is_some());
    }

    #[test]
    fn a_map_is_read_as_drawn() {
        let m = parse("# a note\n1 = A creek\nxxxx\nxo1o\nx~~x\n").unwrap();
        assert_eq!((m.fw, m.fh), (4, 4));
        assert_eq!(m.at[4..8], ['x', 'o', 'o', 'o']);
        assert_eq!(m.names, vec![(6, "A creek".to_string())]);
        assert!(parse("xxqx\n").unwrap_err().contains("\"q\""));
        assert!(parse("12 = no\nxxxx\n").is_err());
        // a capital letter the legend has no use for names a place too; T and D are ground
        let m = parse("A = A tideway\nxAxx\nxTDx\n").unwrap();
        assert_eq!(m.names, vec![(1, "A tideway".to_string())]);
        assert_eq!(m.at[4..8], ['x', 'T', 'D', 'x']);
        assert!(parse("D = no\nxxxx\n").is_err());
        // and a capital letter of any alphabet: an accented one is a node like any other
        let m = parse("Ñ = Doñana\nxxÑx\nxxxx\n").unwrap();
        assert_eq!((m.fw, m.names.clone()), (4, vec![(2, "Doñana".to_string())]));
        assert_eq!(m.at[0..4], ['x', 'x', 'x', 'x']);
    }

    #[test]
    #[ignore]
    fn measure_every_sheet() {
        use isostate_gen::houses::Detail;
        use isostate_gen::sheets::SHEETS;
        let look = crate::look::Look::standard();
        let (mut cells_all, mut area_all) = (0usize, 0.0f32);
        let mut tri = [0usize; 3];
        for sheet in SHEETS {
            let mut w_sum = 0.0f32;
            let mut depth = 0.0f32;
            let mut n = 0;
            for (li, d) in [Detail::Far, Detail::Play, Detail::Near].into_iter().enumerate() {
                let cells = crate::lab::cells_of(sheet, &look.palette, 30.0, d);
                for c in cells.iter().flatten() {
                    let m = &c.model;
                    tri[li] += [&m.solid, &m.smoke, &m.flat, &m.green.evergreen, &m.green.leaves, &m.green.bare].iter().map(|x| x.triangles()).sum::<usize>();
                }
                if d == Detail::Near {
                    let mut rows_w = 0.0f32;
                    for row in &cells {
                        let (mut rw, mut rd) = (0.0f32, 0.0f32);
                        for c in row {
                            n += 1;
                            let (lo, hi) = c.model.bounds().unwrap_or_default();
                            rw += (hi.x - lo.x).max(0.03) + 0.02;
                            rd = rd.max(hi.z - lo.z);
                        }
                        rows_w = rows_w.max(rw);
                        depth += rd + 0.04;
                    }
                    w_sum = rows_w;
                }
            }
            cells_all += n;
            area_all += w_sum * depth;
            eprintln!("{:<24} {:>3} cells  {:>6.2} x {:>6.2} cells", sheet.name, n, w_sum, depth);
        }
        eprintln!("all: {cells_all} cells, {area_all:.1} cells of ground; triangles far {} play {} near {}", tri[0], tri[1], tri[2]);
    }
}
