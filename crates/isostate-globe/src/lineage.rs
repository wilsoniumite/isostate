//! The living things' history on a planet (Pink 4, Lexi, 9 December 2026: "see
//! if you can find a way to remove realms by using more values in the core
//! generation"; and 10 December, of kinds that "pop up in different places and
//! spread from there, as a way to ditch realms and regions without making
//! everything in the same climate look the same"; Stella's suggestion to Lexi,
//! docs/backlog/for-lexi.md, 7: "Living things from the planet's own history").
//!
//! What lives on a land is what came to it: a lineage of living things begins
//! somewhere, spreads over the land that suits it and that it can reach, and
//! keeps away the like of it that came later. On the Earth that is why a
//! kangaroo and a deer live in alike climates half a world apart: Australia
//! was cut off from the land the deer began on before they began. So here
//! nothing is written by hand of where a kind lives. The planet's history is
//! kept (`History`): its land today on a coarse grid, which land lay together
//! at the end of each era (`Planet::mass`), each cell's climate today, and the
//! ways between the cells, over land and over the sea. Whoever reads it brings
//! its lineages, how far each suits each cell, and spreads them over it
//! (`spread`): each begins on the land of the era its age falls in, where it is
//! suited, by the planet's seed; in each era of the past it walks the land of
//! its time that suits it (the globe keeps which land lay together then, and
//! today's ways show how it lay where it has not drifted apart), and today
//! from cell to cell over the land that suits it and the sea it crosses; of
//! two of one role, the one that came first holds the land, the other fading
//! into it over a band; and land of a role that none of it came to is found in
//! time by the nearest plants' seeds that suit it, carried by chance.
//!
//! The planet is not changed: this reads its records.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::f64::consts::FRAC_PI_2;

use crate::grid::{Grid, angle};
use crate::m;
use crate::plates::Planet;

/// A cell with no piece of land: under the sea.
pub const NONE: u32 = u32::MAX;

/// How fine the history's grid is, cells along a face's side: the planet's own
/// where that is coarser. At the planet's 350 km, a cell is about 9 km across,
/// as a cell of 160 km is to the Earth: fine enough for the land a lineage
/// crosses, coarse enough to keep in the area's file.
pub const HISTORY_N: usize = 64;

/// The widest sea any lineage crosses, radians of the planet's arc: about the
/// Tasman Sea's to the Earth (2,000 km), which birds and floating seeds cross.
pub const WIDE_SEA_RAD: f64 = 0.4;

/// A narrow sea, radians of arc: about the Mozambique Channel's to the Earth
/// (400 km), which the lemurs' forebears crossed and the antelopes did not.
pub const NARROW_SEA_RAD: f64 = 0.07;

/// How far a plant's seeds are carried by chance, over any sea and any land,
/// to land of its role that none of the role came to, radians of arc
/// (`Lineage::chance_rad`, `spread`): some 6,000 km on the Earth, across the
/// Indian Ocean's narrower half or the Tasman twice, short of the Pacific.
pub const CHANCE_RAD: f64 = 1.0;

/// How well a cell is to suit a lineage, 0 to 1, for it to live there and
/// pass through: halfway over the edge of its climates (the catalogue's
/// limits are eased over an edge).
pub const PASS: f32 = 0.5;

/// How far a lineage spreading today goes into land one of its role holds
/// before it is gone from it, radians of arc: it fades as e to the minus its
/// way over this, and is gone where it is under the band's floor (`BAND`).
/// About 640 km to the Earth: the land where two faunas that met late mix, as
/// Mexico's between the Americas'.
pub const REACH_RAD: f32 = 0.1;

/// The band below the best-placed lineage of a role at a cell in which another
/// of the role lives there too, by degrees: one as well placed lives there
/// whole, one half as well not at all.
pub const BAND: f32 = 0.5;

/// The climate of a cell of land today: its latitude, and its months' warmth,
/// at its own height, and rain (`climate::Climate`, January first).
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub lat_deg: f32,
    pub temp_c: [f32; 12],
    pub rain_mm: [f32; 12],
}

/// The planet's history as the living things read it: its land today on a
/// coarse grid, each cell of it a node, with which land each lay with at the
/// end of each era, its climate, and the ways from it.
#[derive(Clone, Debug, PartialEq)]
pub struct History {
    /// The coarse grid's cells along a face's side (`Grid::new(n, radius_km)`):
    /// nought for a history not on a planet's grid (the Earth's, in the
    /// viewer's tests).
    pub n: usize,
    pub radius_km: f64,
    /// Eras, the last today, each `era_myr` long.
    pub eras: usize,
    pub era_myr: f64,
    /// Each node's cell of the coarse grid.
    pub cell: Vec<u32>,
    /// Each node's area, km².
    pub area_km2: Vec<f32>,
    /// Each node's climate today.
    pub climate: Vec<Sample>,
    /// Each node's piece of land at each era's end (`Planet::mass`, by the most
    /// of its area; `NONE` where most of it lay under the sea), `piece[node *
    /// eras + era]`.
    pub piece: Vec<u32>,
    /// The ways from each node, `way_at[node]..way_at[node + 1]` of the three
    /// below: the node it goes to, its length, and how much of it is over the
    /// sea, radians of the planet's arc (nought over land, and over the sea
    /// between two lands joined when the sea is low: `Planet::mass` today).
    pub way_at: Vec<u32>,
    pub way_to: Vec<u32>,
    pub way_rad: Vec<f32>,
    pub way_sea: Vec<f32>,
}

fn lat_deg(at: [f64; 3]) -> f32 {
    m::asin(at[2].clamp(-1.0, 1.0)).to_degrees() as f32
}

impl History {
    /// Planet `p`'s history: a node of each cell of the coarse grid of which
    /// half the area or more is land today. Ways go to the cells beside and
    /// corner to corner over land, and, from the coast, over the sea to the
    /// nearest node of each other land within `WIDE_SEA_RAD`.
    pub fn of(p: &Planet) -> History {
        let e = p.settings.eras;
        let n = HISTORY_N.min(p.grid.n);
        let g = Grid::new(n, p.grid.radius_km);
        let cells = g.cells();
        // the planet's cells within each of the history's
        let mut within: Vec<Vec<u32>> = vec![Vec::new(); cells];
        for c in 0..p.grid.cells() {
            within[g.cell_of(p.grid.centre(c))].push(c as u32);
        }
        let clim = &p.climate;
        let lapse = p.settings.climate.lapse_c_km as f32 / 1000.0;
        let mut node_of = vec![NONE; cells];
        let (mut cell, mut area_km2, mut climate, mut piece) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (q, fine) in within.iter().enumerate() {
            let area = |c: u32| p.grid.area_km2(c as usize);
            let all: f64 = fine.iter().map(|&c| area(c)).sum();
            let land: Vec<u32> = fine.iter().copied().filter(|&c| p.height_m[c as usize] > 0.0).collect();
            let dry: f64 = land.iter().map(|&c| area(c)).sum();
            if land.is_empty() || dry < 0.5 * all {
                continue;
            }
            node_of[q] = cell.len() as u32;
            cell.push(q as u32);
            area_km2.push(g.area_km2(q) as f32);
            // its climate at the mean height of its land, as the area's cells are
            let height = (land.iter().map(|&c| p.height_m[c as usize] as f64 * area(c)).sum::<f64>() / dry) as f32;
            let at = g.centre(q);
            let k = clim.grid.cell_of(at);
            let up = (height - clim.height_m[k].max(0.0)) * lapse;
            climate.push(Sample { lat_deg: lat_deg(at), temp_c: std::array::from_fn(|m| clim.temp_c[m][k] - up), rain_mm: std::array::from_fn(|m| clim.rain_mm[m][k]) });
            for era in 0..e {
                let mut by: BTreeMap<u32, f64> = BTreeMap::new();
                for &c in fine {
                    *by.entry(p.mass[c as usize * e + era]).or_default() += area(c);
                }
                piece.push(by.iter().fold((NONE, -1.0), |best, (&m, &a)| if a > best.1 { (m, a) } else { best }).0);
            }
        }
        let nodes = cell.len();
        let at = |a: usize| g.centre(cell[a] as usize);
        // today's lands, by the nodes beside or corner to corner
        let mut land = vec![NONE; nodes];
        let mut count = 0;
        for start in 0..nodes {
            if land[start] != NONE {
                continue;
            }
            land[start] = count;
            let mut stack = vec![start];
            while let Some(a) = stack.pop() {
                for &d in g.neighbours(cell[a] as usize).all() {
                    let b = node_of[d as usize];
                    if b != NONE && land[b as usize] == NONE {
                        land[b as usize] = count;
                        stack.push(b as usize);
                    }
                }
            }
            count += 1;
        }
        let mut ways: Vec<Vec<(u32, f32, f32)>> = vec![Vec::new(); nodes];
        let steps = (WIDE_SEA_RAD / (FRAC_PI_2 / n as f64)).ceil() as usize;
        for a in 0..nodes {
            let mut coast = false;
            for &d in g.neighbours(cell[a] as usize).all() {
                let b = node_of[d as usize];
                if b == NONE {
                    coast = true;
                } else {
                    ways[a].push((b, angle(at(a), at(b as usize)) as f32, 0.0));
                }
            }
            if !coast {
                continue;
            }
            // over the sea's cells, as far as the widest crossing, to the
            // nearest node of each other land
            let mut seen: BTreeSet<u32> = BTreeSet::from([cell[a]]);
            let mut front = vec![cell[a]];
            let mut nearest: BTreeMap<u32, (u32, f64)> = BTreeMap::new();
            for _ in 0..steps {
                let mut next = Vec::new();
                for &c in &front {
                    for &d in g.neighbours(c as usize).all() {
                        if !seen.insert(d) {
                            continue;
                        }
                        let b = node_of[d as usize];
                        if b == NONE {
                            next.push(d);
                        } else if land[b as usize] != land[a] {
                            let far = angle(at(a), at(b as usize));
                            let best = nearest.entry(land[b as usize]).or_insert((b, far));
                            if far < best.1 {
                                *best = (b, far);
                            }
                        }
                    }
                }
                front = next;
            }
            for (b, far) in nearest.into_values() {
                if far <= WIDE_SEA_RAD {
                    let joined = piece[a * e + e - 1] != NONE && piece[a * e + e - 1] == piece[b as usize * e + e - 1];
                    ways[a].push((b, far as f32, if joined { 0.0 } else { far as f32 }));
                }
            }
        }
        let mut way_at = vec![0u32];
        let (mut way_to, mut way_rad, mut way_sea) = (Vec::new(), Vec::new(), Vec::new());
        for w in &ways {
            for &(b, len, sea) in w {
                way_to.push(b);
                way_rad.push(len);
                way_sea.push(sea);
            }
            way_at.push(way_to.len() as u32);
        }
        History { n, radius_km: p.grid.radius_km, eras: e, era_myr: p.settings.era_myr, cell, area_km2, climate, piece, way_at, way_to, way_rad, way_sea }
    }

    pub fn nodes(&self) -> usize {
        self.cell.len()
    }

    /// The ways from node `a`: the node each goes to, its length, and how much
    /// of it is over the sea, radians.
    pub fn ways(&self, a: usize) -> impl Iterator<Item = (usize, f32, f32)> + '_ {
        (self.way_at[a] as usize..self.way_at[a + 1] as usize).map(|w| (self.way_to[w] as usize, self.way_rad[w], self.way_sea[w]))
    }

    /// The coarse grid the nodes are cells of.
    pub fn grid(&self) -> Grid {
        Grid::new(self.n.max(1), self.radius_km)
    }

    /// Each cell of the coarse grid's node, `NONE` for the sea's.
    pub fn node_of_cell(&self) -> Vec<u32> {
        let mut out = vec![NONE; if self.n == 0 { 0 } else { 6 * self.n * self.n }];
        for (a, &c) in self.cell.iter().enumerate() {
            out[c as usize] = a as u32;
        }
        out
    }

    /// Each node's part of its piece of land in era `k`, `NONE` where it was
    /// sea: the nodes a piece's ways of today join, keeping to the piece. A
    /// piece in more parts than one has drifted apart since, its land between
    /// gone, so its parts are joined by no way that is left (`spread`).
    pub fn parts(&self, k: usize) -> Vec<u32> {
        let piece = |a: usize| self.piece[a * self.eras + k];
        let mut root: Vec<u32> = (0..self.nodes() as u32).collect();
        fn find(r: &mut [u32], mut a: u32) -> u32 {
            while r[a as usize] != a {
                r[a as usize] = r[r[a as usize] as usize];
                a = r[a as usize];
            }
            a
        }
        for a in 0..self.nodes() {
            for (b, _, _) in self.ways(a) {
                if piece(a) != NONE && piece(a) == piece(b) {
                    let (x, y) = (find(&mut root, a as u32), find(&mut root, b as u32));
                    root[x as usize] = y;
                }
            }
        }
        (0..self.nodes()).map(|a| if piece(a) == NONE { NONE } else { find(&mut root, a as u32) }).collect()
    }

    /// The era a lineage `age_myr` old began in: the last era's end is today.
    pub fn era_of(&self, age_myr: f64) -> usize {
        (self.eras - 1).saturating_sub((age_myr / self.era_myr).round() as usize)
    }

    /// The history's own number, for where its lineages begin (`origins`): a
    /// hash of its land and its pieces, so the same planet's is the same.
    pub fn seed(&self) -> u64 {
        let mut x = 0xcbf2_9ce4_8422_2325u64;
        for v in self.cell.iter().chain(&self.piece) {
            x = (x ^ *v as u64).wrapping_mul(0x100_0000_01b3);
        }
        x
    }
}

/// A lineage, as the spread reads it: how long ago it began, the role it holds
/// (two lineages of one role keep each other off), how wide a sea it crosses
/// (radians of arc; nought for none), how far it is carried by chance to land
/// of its role that none of the role came to (`CHANCE_RAD` for a plant's
/// seeds; nought for the beasts, which go only as far as they walk and swim),
/// and its own share of the planet's seed (a hash of its name, so that a
/// lineage added does not move the others).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lineage {
    pub age_myr: f64,
    pub role: u32,
    pub sea_rad: f32,
    pub chance_rad: f32,
    pub key: u64,
}

fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Where each lineage begins: a node it suits (`PASS`, `fit[l * nodes +
/// node]`) on the land of the era its age falls in, drawn by its area and how
/// well it suits it, by the seed and the lineage's own key; none where no land
/// of that era suits it.
pub fn origins(h: &History, lineages: &[Lineage], fit: &[f32], seed: u64) -> Vec<Option<usize>> {
    let (nodes, e) = (h.nodes(), h.eras);
    lineages
        .iter()
        .enumerate()
        .map(|(l, lin)| {
            let f = &fit[l * nodes..(l + 1) * nodes];
            let k0 = h.era_of(lin.age_myr);
            let weigh = |n: usize| if f[n] >= PASS && h.piece[n * e + k0] != NONE { (h.area_km2[n] * f[n]) as f64 } else { 0.0 };
            let total: f64 = (0..nodes).map(weigh).sum();
            if total <= 0.0 {
                return None;
            }
            let mut x = seed ^ lin.key;
            let mut left = (splitmix(&mut x) >> 11) as f64 / (1u64 << 53) as f64 * total;
            (0..nodes).filter(|&n| weigh(n) > 0.0).find(|&n| {
                left -= weigh(n);
                left < 0.0
            })
            .or_else(|| (0..nodes).rev().find(|&n| weigh(n) > 0.0))
        })
        .collect()
}

/// How far each lineage lives at each node, 0 to 1, `out[node * lineages + l]`,
/// spread from where it begins (`origins`; `begin` in its place where given,
/// as the Earth's lineages' own beginnings are), over the land that suits it
/// (`PASS`) and no other, as a desert or a range too cold is a wall to it.
/// Era by era from the one it began in to the last before today, it walks the
/// ways that keep to each era's piece of land (`parts`), all of it in the
/// era's time; and where a piece's land between its parts is gone, it comes to
/// the other parts wherever they suit it. Today it goes from node to node,
/// over as much sea as it crosses, as far as it gets.
/// Land that suits a role and that none of the role's lineages came to is
/// found in time over any sea and any land, as islands and the basins behind
/// deserts and ranges are, by the seeds blown and floated and carried by
/// birds: by the nearest of the role that suit it, faded by how far they came
/// as a newcomer is (`BAND`), from no further than each is carried by chance
/// (`Lineage::chance_rad`). So hardly any land is bare that a tree suits; a
/// role far from any of it that suits is wanting there, as the Old World's
/// deserts want the cactus; and the beasts' are wanting wherever they did not
/// walk or swim, as New Zealand's were.
/// What held a node before today lives there whole. What
/// came to it today is kept off by what held it, of its role, as far as their
/// climates are its own (`alike`): it is placed by how well it suits the node,
/// faded by how far it came (`REACH_RAD`), against the best suited of the
/// holders as far as it is alike; as well placed, it lives there whole, half
/// as well not at all, and between by degrees (`BAND`). So the land a lineage
/// held before another came is its own but for a band at its edge, unless the
/// holder suits only some of the newcomer's climates; and lineages that come
/// to a land at the same time share it, as Africa's grazers do.
pub fn spread(h: &History, lineages: &[Lineage], fit: &[f32], seed: u64, begin: Option<&[Option<usize>]>) -> Vec<f32> {
    let (nodes, e, nl) = (h.nodes(), h.eras, lineages.len());
    assert_eq!(fit.len(), nl * nodes, "a fit for each lineage at each node");
    let drawn;
    let begin = match begin {
        Some(b) => b,
        None => {
            drawn = origins(h, lineages, fit, seed);
            &drawn
        }
    };
    let (mut placed, mut held) = (vec![0.0f32; nl * nodes], vec![false; nl * nodes]);
    let first = lineages.iter().map(|l| h.era_of(l.age_myr)).min().unwrap_or(e - 1);
    let parts: Vec<Vec<u32>> = (0..e - 1).map(|k| if k < first { Vec::new() } else { h.parts(k) }).collect();
    for (l, lin) in lineages.iter().enumerate() {
        let Some(origin) = begin[l] else { continue };
        let f = &fit[l * nodes..(l + 1) * nodes];
        let mut here = vec![false; nodes];
        here[origin] = true;
        // the eras of the past: walking the ways that keep to a piece, and to
        // the parts of its pieces that no way it walks reaches
        let old = h.era_of(lin.age_myr) < e - 1;
        for k in h.era_of(lin.age_myr)..e - 1 {
            let piece = |a: usize| h.piece[a * e + k];
            let mut walk: Vec<usize> = (0..nodes).filter(|&a| here[a]).collect();
            while !walk.is_empty() {
                while let Some(a) = walk.pop() {
                    for (b, _, _) in h.ways(a) {
                        if !here[b] && f[b] >= PASS && piece(a) != NONE && piece(a) == piece(b) {
                            here[b] = true;
                            walk.push(b);
                        }
                    }
                }
                let on: BTreeSet<u32> = (0..nodes).filter(|&a| here[a]).map(piece).filter(|&m| m != NONE).collect();
                let reached: BTreeSet<u32> = (0..nodes).filter(|&a| here[a] && piece(a) != NONE).map(|a| parts[k][a]).collect();
                walk = (0..nodes).filter(|&a| !here[a] && f[a] >= PASS && on.contains(&piece(a)) && !reached.contains(&parts[k][a])).collect();
                for &a in &walk {
                    here[a] = true;
                }
            }
        }
        // today: from node to node, the nearest first
        let far = walk(h, &here, lin.sea_rad, |b| f[b] >= PASS);
        for a in 0..nodes {
            if far[a].is_finite() {
                placed[l * nodes + a] = f[a] * m::expf(-far[a] / REACH_RAD);
                held[l * nodes + a] = old && here[a];
            }
        }
    }
    // what came today, against what held the node of its role as far as their
    // climates are its own
    let like = alike(lineages, fit, nodes);
    let mut out = vec![0.0f32; nodes * nl];
    for a in 0..nodes {
        for l in 0..nl {
            let s = placed[l * nodes + a];
            if s <= 0.0 {
                continue;
            }
            let against = if held[l * nodes + a] { 0.0 } else { (0..nl).filter(|&m| m != l && lineages[m].role == lineages[l].role && held[m * nodes + a]).map(|m| placed[m * nodes + a] * like[l * nl + m]).fold(0.0f32, f32::max) };
            out[a * nl + l] = band(s / against);
        }
    }
    // the land of a role that none of it came to, found in time over any sea
    // and land by the nearest that suit it, not too far: by the log of how
    // well each is placed
    let roles: BTreeSet<u32> = lineages.iter().map(|l| l.role).collect();
    for r in roles {
        let of: Vec<usize> = (0..nl).filter(|&l| lineages[l].role == r).collect();
        let empty: Vec<bool> = (0..nodes).map(|a| of.iter().all(|&l| out[a * nl + l] == 0.0) && of.iter().any(|&l| fit[l * nodes + a] >= PASS)).collect();
        if !empty.contains(&true) {
            continue;
        }
        let mut came = vec![f32::NEG_INFINITY; of.len() * nodes];
        for (i, &l) in of.iter().enumerate() {
            let f = &fit[l * nodes..(l + 1) * nodes];
            let lives: Vec<bool> = (0..nodes).map(|a| out[a * nl + l] > 0.0).collect();
            let far = walk(h, &lives, f32::INFINITY, |_| true);
            for a in (0..nodes).filter(|&a| empty[a] && f[a] >= PASS && far[a] <= lineages[l].chance_rad) {
                came[i * nodes + a] = m::lnf(f[a]) - far[a] / REACH_RAD;
            }
        }
        for a in (0..nodes).filter(|&a| empty[a]) {
            let best = (0..of.len()).map(|i| came[i * nodes + a]).fold(f32::NEG_INFINITY, f32::max);
            for (i, &l) in of.iter().enumerate().filter(|_| best.is_finite()) {
                out[a * nl + l] = band(m::expf(came[i * nodes + a] - best));
            }
        }
    }
    out
}

/// What lives on land that the history's grid holds only as part of a node, by
/// the land's own climate (a game's cell, whose months are its own and not its
/// node's): the spread gone on one step from the node, by its own rule. A
/// node's climate is its coarse cell's, and land a few hundred kilometres from
/// its middle, or beyond a coast where the node's cell is mostly sea, can have
/// months that suit little of what lives at the node: the rain the year round
/// where the node has four dry months. Built once for a history, its fits and
/// its spread (`spread`'s `out`); `at` for each piece of land.
#[derive(Clone, Debug)]
pub struct Beyond<'a> {
    h: &'a History,
    lineages: &'a [Lineage],
    fit: &'a [f32],
    out: &'a [f32],
    like: Vec<f32>,
    /// how far each node is from the nearest node each lineage lives at, over
    /// any sea and land, `far[l * nodes + a]`: for the seeds carried by chance
    far: Vec<f32>,
}

impl<'a> Beyond<'a> {
    pub fn of(h: &'a History, lineages: &'a [Lineage], fit: &'a [f32], out: &'a [f32]) -> Beyond<'a> {
        let (nodes, nl) = (h.nodes(), lineages.len());
        assert_eq!((fit.len(), out.len()), (nl * nodes, nl * nodes), "a fit and a share of each lineage at each node");
        let mut far = vec![f32::INFINITY; nl * nodes];
        for l in (0..nl).filter(|&l| lineages[l].chance_rad > 0.0) {
            let lives: Vec<bool> = (0..nodes).map(|a| out[a * nl + l] > 0.0).collect();
            if lives.contains(&true) {
                far[l * nodes..(l + 1) * nodes].copy_from_slice(&walk(h, &lives, f32::INFINITY, |_| true));
            }
        }
        Beyond { h, lineages, fit, out, like: alike(lineages, fit, nodes), far }
    }

    /// How far each lineage lives, 0 to 1, on land of node `a`'s whose own
    /// climate suits each as `fit` says (`fit[l]`). What lives at the node and
    /// suits the land lives on it as at the node; what does not suit it, not
    /// at all. What the node's own climate kept off and the land's does not
    /// comes to it from a node next to it that it lives at, by a way over no
    /// wider sea than it crosses: placed by how well the land suits it, faded
    /// by the way's length (`REACH_RAD`), against what holds the land of its
    /// role as far as their climates are its own, as the spread keeps a
    /// newcomer off (`BAND`). And where none of a role lives on the land and one suits it, the
    /// nearest that suit it are carried to it by chance, as the spread's seeds
    /// are. So land whose climate is its node's has the node's living things.
    pub fn at(&self, a: usize, fit: &[f32]) -> Vec<f32> {
        let (nodes, nl, lin) = (self.h.nodes(), self.lineages.len(), self.lineages);
        assert_eq!(fit.len(), nl, "a fit for each lineage");
        let at_node = &self.out[a * nl..(a + 1) * nl];
        let holds = |l: usize| at_node[l] > 0.0 && fit[l] >= PASS;
        let mut out: Vec<f32> = (0..nl).map(|l| if holds(l) { at_node[l] } else { 0.0 }).collect();
        // what the node's climate kept off, from the nodes next to it
        for l in (0..nl).filter(|&l| fit[l] >= PASS && self.fit[l * nodes + a] < PASS) {
            let against = (0..nl).filter(|&m| m != l && lin[m].role == lin[l].role && holds(m)).map(|m| fit[m] * self.like[l * nl + m]).fold(0.0f32, f32::max);
            let near = self.h.ways(a).filter(|&(b, _, sea)| sea <= lin[l].sea_rad && self.out[b * nl + l] > 0.0).map(|(_, len, _)| len).fold(f32::INFINITY, f32::min);
            if near.is_finite() {
                out[l] = band(fit[l] * m::expf(-near / REACH_RAD) / against);
            }
        }
        // the seeds carried by chance, to a role none of which is on the land
        let roles: BTreeSet<u32> = lin.iter().map(|l| l.role).collect();
        for r in roles {
            let of: Vec<usize> = (0..nl).filter(|&l| lin[l].role == r).collect();
            if of.iter().any(|&l| out[l] > 0.0) {
                continue;
            }
            let came: Vec<f32> = of.iter().map(|&l| if fit[l] >= PASS && self.far[l * nodes + a] <= lin[l].chance_rad { m::lnf(fit[l]) - self.far[l * nodes + a] / REACH_RAD } else { f32::NEG_INFINITY }).collect();
            let best = came.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            if best.is_finite() {
                for (&l, &c) in of.iter().zip(&came) {
                    out[l] = band(m::expf(c - best));
                }
            }
        }
        out
    }

    /// How far node `a` is from the nearest node lineage `l` lives at, radians, over any sea and
    /// land: as far as its seeds would be carried to land of `a`'s (`at`); infinite for one not
    /// carried by chance, or that lives nowhere.
    pub fn far(&self, a: usize, l: usize) -> f32 {
        self.far[l * self.h.nodes() + a]
    }
}

/// How far a lineage lives at a node, 0 to 1, placed there `x` times as well
/// as what keeps it off: whole as well placed, not at all half as well, and
/// between by degrees (`BAND`).
fn band(x: f32) -> f32 {
    if x >= 1.0 { 1.0 } else { ((x - (1.0 - BAND)) / BAND).clamp(0.0, 1.0) }
}

/// How far each node is from the nodes `from`, radians, over the land that is
/// `open` and seas no wider than `sea_rad`, the nearest first; infinite where
/// it does not get.
fn walk(h: &History, from: &[bool], sea_rad: f32, open: impl Fn(usize) -> bool) -> Vec<f32> {
    let mut far = vec![f32::INFINITY; h.nodes()];
    let mut heap = BinaryHeap::new();
    for a in (0..h.nodes()).filter(|&a| from[a]) {
        far[a] = 0.0;
        heap.push(Reverse((0u32, a)));
    }
    while let Some(Reverse((d, a))) = heap.pop() {
        let d = f32::from_bits(d);
        if d > far[a] {
            continue;
        }
        for (b, len, sea) in h.ways(a) {
            if sea > sea_rad || !open(b) || d + len >= far[b] {
                continue;
            }
            far[b] = d + len;
            heap.push(Reverse((far[b].to_bits(), b)));
        }
    }
    far
}

/// How far each lineage's climates are another's of its role, 0 to 1,
/// `out[l * lineages + m]`: of how well the nodes suit `l` (`fit`), the share
/// that suits `m` as well. A lineage of the wet tropics is all a lineage of the
/// tropics', wet and dry; the second only partly the first's.
pub fn alike(lineages: &[Lineage], fit: &[f32], nodes: usize) -> Vec<f32> {
    let nl = lineages.len();
    let mut out = vec![0.0f32; nl * nl];
    for l in 0..nl {
        let f = &fit[l * nodes..(l + 1) * nodes];
        let all: f32 = f.iter().sum();
        if all <= 0.0 {
            continue;
        }
        for m in (0..nl).filter(|&m| lineages[m].role == lineages[l].role) {
            let g = &fit[m * nodes..(m + 1) * nodes];
            out[l * nl + m] = f.iter().zip(g).map(|(a, b)| a.min(*b)).sum::<f32>() / all;
        }
    }
    out
}
