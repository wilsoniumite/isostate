//! A real place's own land on the showcase: an island whose mark on the map names a place of the
//! catalogue of living things (`assets/living.toml`), which grows that place's plants, each on
//! its kind of ground (Lexi, 4 December 2026: "I wanna start with the flora and fauna for
//! Örnsköldsvik"). The map's Örnsköldsvik is the Swedish High Coast in miniature: wooded hills down
//! to the sea, a fjord, a river down its valley, a lake, a mire (`ORNSKOLDSVIK` and the rest in
//! showcase_map.py).
//!
//! The land of biomes (biomes.rs) shows what a climate grows on ordinary ground; here the same
//! climate grows differently by the lie of the land (sites.rs): of Örnsköldsvik's months the
//! Scots pine takes the dry crests and the rock, the spruce the fresh slopes and the hollows, the
//! grey alder the shores, the dwarf shrubs the mire. That is how the globe's land will be clothed:
//! its months say which plants can live at a spot, its shape which of them do.
//!
//! Nothing of the island's own (woods, hedges, farms) grows there (`Fair::keeps_off`); its ground
//! is the woods' floor (`showcase::replay`), toned toward its biome's ground and under the place's
//! own snow in the months it lies (`paint`, terrain.wesl `place_ground`).

use bevy::math::{Vec2, Vec3};
use isostate_gen::flora::{plant, Plant};
use isostate_gen::{Model, Palette, Site as Stand};

use super::Map;
use crate::living::{Catalogue, Site};

/// The plants' slots along a cell's side, as the woods have them (scatter.rs `grid_slots`).
pub const SLOTS: usize = super::biomes::SLOTS;

/// A real place's land.
#[derive(Clone, Debug, Default)]
pub struct Wild {
    /// the place of the catalogue, by its place in it, and its name
    pub place: usize,
    pub name: String,
    /// where its mark stands, in cells
    pub mark: Vec2,
    /// the box round its land, in cells
    pub lo: Vec2,
    pub hi: Vec2,
    /// the map's nodes across, and for each node whether it is of this land (the island the mark
    /// stands on, its lakes and rivers with it)
    pub fw: usize,
    pub nodes: Vec<bool>,
}

/// How far off the coast of a real place's island its islands are its own, in nodes (6 km).
pub const OFFSHORE: usize = 12;

/// The real places' lands on a map: each island with a mark whose name is a place of the
/// catalogue, and the islands off its coast, in the order the marks stand on the map.
pub fn plan(m: &Map, cat: &Catalogue) -> Vec<Wild> {
    let mut out: Vec<Wild> = Vec::new();
    for (k, name) in &m.names {
        let Some(place) = cat.places.iter().position(|p| &p.name == name) else { continue };
        // the island: every node of land (and of its lakes) reached from the mark without
        // crossing the sea
        let mut nodes = vec![false; m.fw * m.fh];
        let mut queue = vec![*k];
        nodes[*k] = true;
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        while let Some(q) = queue.pop() {
            let (i, j) = ((q % m.fw) as isize, (q / m.fw) as isize);
            let p = Vec2::new(i as f32, j as f32) / 4.0;
            lo = lo.min(p);
            hi = hi.max(p + 0.25);
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = (i + a, j + b);
                if x < 0 || y < 0 || x >= m.fw as isize || y >= m.fh as isize {
                    continue;
                }
                let r = y as usize * m.fw + x as usize;
                if !nodes[r] && m.at[r] != 'o' {
                    nodes[r] = true;
                    queue.push(r);
                }
            }
        }
        let mark = Vec2::new((k % m.fw) as f32 + 0.5, (k / m.fw) as f32 + 0.5) / 4.0;
        out.push(Wild { place, name: name.clone(), mark, lo, hi, fw: m.fw, nodes });
    }
    // and the islands off each one's coast: any land within `OFFSHORE` of it that is nothing
    // else's, nor another real place's (each island's own taken first, so that one place's coast
    // does not take the next one's land for its islands)
    let mut taken: Vec<bool> = (0..m.fw * m.fh).map(|r| out.iter().any(|w| w.nodes[r])).collect();
    for w in &mut out {
        let (i0, j0) = ((w.lo.x * 4.0) as usize, (w.lo.y * 4.0) as usize);
        let (i1, j1) = ((w.hi.x * 4.0) as usize, (w.hi.y * 4.0) as usize);
        for j in j0.saturating_sub(OFFSHORE)..(j1 + OFFSHORE).min(m.fh) {
            for i in i0.saturating_sub(OFFSHORE)..(i1 + OFFSHORE).min(m.fw) {
                let r = j * m.fw + i;
                if !taken[r] && matches!(m.at[r], 'h' | 'm' | 'c' | 'w' | 'f') {
                    taken[r] = true;
                    w.nodes[r] = true;
                    let p = Vec2::new(i as f32, j as f32) / 4.0;
                    w.lo = w.lo.min(p);
                    w.hi = w.hi.max(p + 0.25);
                }
            }
        }
    }
    out
}

impl Wild {
    /// Whether a spot of the map (in cells) is of this land, or within half a node of it (the
    /// shore's slots with it).
    pub fn covers(&self, x: f32, z: f32) -> bool {
        if x < self.lo.x - 0.25 || z < self.lo.y - 0.25 || x > self.hi.x + 0.25 || z > self.hi.y + 0.25 {
            return false;
        }
        let fh = self.nodes.len() / self.fw.max(1);
        [(0.0, 0.0), (0.125, 0.0), (-0.125, 0.0), (0.0, 0.125), (0.0, -0.125)].iter().any(|&(a, b)| {
            let (i, j) = (((x + a) * 4.0).floor(), ((z + b) * 4.0).floor());
            i >= 0.0 && j >= 0.0 && (i as usize) < self.fw && (j as usize) < fh && self.nodes[j as usize * self.fw + i as usize]
        })
    }

    /// Whether a cell of the map (`w` across) is mostly of this land.
    pub fn has_cell(&self, c: usize, w: usize) -> bool {
        let (cx, cy) = (c % w, c / w);
        let fh = self.nodes.len() / self.fw.max(1);
        let n = (0..16)
            .filter(|q| {
                let (i, j) = (cx * 4 + q % 4, cy * 4 + q / 4);
                i < self.fw && j < fh && self.nodes[j * self.fw + i]
            })
            .count();
        n > 8
    }
}

/// How far a real place's ground is its own kinds of ground (terrain.wesl `place_ground`), from the
/// woods' floor it has: nearly all, keeping a little of the woods' glades and rides.
pub const TONED: f32 = 0.85;

impl Wild {
    /// The box the ground's shader paints it over (`paint`) and its kinds of ground are worked out
    /// over (`kinds_of_ground_grid`): its land's, and half a cell round it, in cells.
    pub fn painted(&self) -> [Vec2; 2] {
        [self.lo - 0.5, self.hi + 0.5]
    }
}

/// The real places' lands as the ground's shader reads them, laid into the land of biomes' (whose
/// districts they use up to): each one's months in a district after the land of biomes', its box,
/// and how its ground is painted, as many as the shader holds (`terrain::WILDS`).
pub fn paint(wilds: &[Wild], cat: &Catalogue, land: &mut crate::terrain::BiomeLand) {
    let first = land.grid.w.max(0.0) as usize;
    for (i, w) in wilds.iter().enumerate().take(crate::terrain::WILDS) {
        let d = first + i;
        if d >= crate::terrain::BIOME_DISTRICTS {
            break;
        }
        let place = &cat.places[w.place];
        for m in 0..12 {
            land.temperature[d * 3 + m / 4][m % 4] = place.temperature[m];
            land.rain[d * 3 + m / 4][m % 4] = place.rain[m];
        }
        land.biome[d / 4][d % 4] = place.biome.index() as f32;
        let [lo, hi] = w.painted();
        land.wild_area[i] = bevy::math::Vec4::new(lo.x, lo.y, hi.x, hi.y);
        let look = place.ground.map_or(-1.0, |g| g.index() as f32);
        land.wild[i] = bevy::math::Vec4::new(d as f32, TONED, 1.0, look);
        land.wild_year[i] = place.ground_year().map_or(bevy::math::Vec4::ZERO, |y| bevy::math::Vec4::new(y.out, y.turn, y.gold, y.bare));
    }
}

/// The kinds of ground over the real places' lands, for the ground's shader (`paint` gives it their
/// months and boxes): each over its box, as cold as each spot is against the place's months, one
/// under the other in a texture (`terrain::sites_image`); and where each one's is in it, from 0 to
/// 1 (`terrain::BiomeLand::wild_atlas`).
pub fn kinds_of_ground_grid(wilds: &[Wild], cat: &Catalogue, g: &crate::world::Ground) -> (crate::sites::SiteGrid, [bevy::math::Vec4; crate::terrain::WILDS]) {
    let mut atlas = [bevy::math::Vec4::ZERO; crate::terrain::WILDS];
    let grids: Vec<crate::sites::SiteGrid> = wilds
        .iter()
        .take(crate::terrain::WILDS)
        .map(|w| {
            let started = std::time::Instant::now();
            let [lo, hi] = w.painted();
            let grid = crate::sites::SiteGrid::over(g, lo.to_array(), hi.to_array(), cat.places[w.place].station());
            eprintln!("showcase: {}'s kinds of ground, {} by {}, in {:.2} s", w.name, grid.w, grid.h, started.elapsed().as_secs_f32());
            grid
        })
        .collect();
    if grids.is_empty() {
        return (Default::default(), atlas);
    }
    let (w, h) = (grids.iter().map(|k| k.w).max().unwrap_or(1), grids.iter().map(|k| k.h).sum::<usize>());
    let mut texels = vec![[0.0, 0.0, 0.0, 0.0]; w * h];
    let mut top = 0;
    for (i, k) in grids.iter().enumerate() {
        for j in 0..k.h {
            texels[(top + j) * w..(top + j) * w + k.w].copy_from_slice(&k.texels[j * k.w..(j + 1) * k.w]);
        }
        atlas[i] = bevy::math::Vec4::new(0.0, top as f32 / h as f32, k.w as f32 / w as f32, (top + k.h) as f32 / h as f32);
        top += k.h;
    }
    (crate::sites::SiteGrid { w, h, texels }, atlas)
}

/// What grows on a real place's land: its plants built, standing on the ground, how many of each
/// of the catalogue's plants there are (in its order), and how many slots of each kind of ground
/// there are (in `Site`'s order). Each slot (`SLOTS` a side to a cell, a little out of line) on the
/// land is given its kind of ground (`site`, from sites.rs), and a plant or none by the catalogue's
/// rule from the place's climate on that ground, by numbers of the slot's own, so the same land
/// grows the same.
pub fn plants(w: &Wild, cat: &Catalogue, pal: &Palette, site: &dyn Fn(f32, f32) -> Option<Site>, ground: &dyn Fn(f32, f32) -> f32) -> (Model, Vec<usize>, [usize; 6], Thicket) {
    let mut model = Model::default();
    let reach: Vec<f32> = cat.plants.iter().map(|p| reach(p.form, pal)).collect();
    let mut thicket = Thicket::over(w.lo, w.hi);
    let mut counts = vec![0; cat.plants.len()];
    let mut sites = [0; 6];
    let chances = cat.living_on_each(&cat.places[w.place].climate());
    let (x0, z0) = (w.lo.x.floor(), w.lo.y.floor());
    let (nx, nz) = (((w.hi.x.ceil() - x0) as usize) * SLOTS, ((w.hi.y.ceil() - z0) as usize) * SLOTS);
    let seed = 470 + w.place as i32;
    for j in 0..nz {
        for i in 0..nx {
            let id = (j * nx + i) as i32;
            let coin = |k: i32| crate::world::hash2(id, k, seed);
            let x = x0 + (i as f32 + 0.5 + 0.9 * (coin(1) - 0.5)) / SLOTS as f32;
            let z = z0 + (j as f32 + 0.5 + 0.9 * (coin(2) - 0.5)) / SLOTS as f32;
            if !w.covers(x, z) {
                continue;
            }
            let Some(s) = site(x, z) else { continue };
            sites[s.index()] += 1;
            let Some(which) = cat.pick(&chances[s.index()], |p| coin(20 + p as i32)) else { continue };
            let p = &cat.plants[which];
            let size = p.size[0] + (p.size[1] - p.size[0]) * coin(3);
            plant(&mut model.green, &Stand::level(Vec3::new(x, ground(x, z), z), 0.0), &Plant { form: p.form, size, tint: coin(4), turn: coin(5) * std::f32::consts::TAU }, pal);
            thicket.add(Vec2::new(x, z), reach[which] * size);
            counts[which] += 1;
        }
    }
    (model, counts, sites, thicket)
}

/// How high an animal's body is, for what it may not walk into: a moose's back, below its head
/// and ears (fauna.rs).
pub const BODY_HIGH: f32 = 0.035;

/// How far round a plant (at size 1) its parts reach that are below an animal's back
/// (`BODY_HIGH`): a spruce's skirt of boughs, a Scots pine's bare trunk, a birch's trunk and the
/// lowest of its crown. None for what is lower than a fox's knees (the heather, the low shrubs),
/// which they walk through.
pub fn reach(form: isostate_gen::flora::Form, pal: &Palette) -> f32 {
    let mut g = isostate_gen::Greenery::default();
    plant(&mut g, &Stand::level(Vec3::ZERO, 0.0), &Plant { form, size: 1.0, tint: 0.5, turn: 0.0 }, pal);
    let all = || g.evergreen.pos.iter().chain(&g.leaves.pos).chain(&g.bare.pos);
    if all().all(|p| p[1] < 0.02) {
        return 0.0;
    }
    all().filter(|p| p[1] < BODY_HIGH).map(|p| p[0].hypot(p[2])).fold(0.0, f32::max)
}

/// Where a real place's plants stand, for its animals to keep out of: each plant's middle and how
/// far its lower parts reach (`reach`), in squares of a quarter of a cell.
#[derive(Clone, Debug, Default)]
pub struct Thicket {
    lo: Vec2,
    w: usize,
    h: usize,
    squares: Vec<Vec<(Vec2, f32)>>,
}

/// A thicket's squares a side to a cell.
const THICKET: f32 = 4.0;

impl Thicket {
    pub fn over(lo: Vec2, hi: Vec2) -> Thicket {
        let lo = lo - 1.0;
        let (w, h) = (((hi.x + 1.0 - lo.x) * THICKET).ceil() as usize, ((hi.y + 1.0 - lo.y) * THICKET).ceil() as usize);
        Thicket { lo, w, h, squares: vec![Vec::new(); w * h] }
    }

    fn square(&self, p: Vec2) -> Option<(usize, usize)> {
        let q = (p - self.lo) * THICKET;
        (q.x >= 0.0 && q.y >= 0.0 && (q.x as usize) < self.w && (q.y as usize) < self.h).then_some((q.x as usize, q.y as usize))
    }

    pub fn add(&mut self, at: Vec2, reach: f32) {
        if reach <= 0.0 {
            return;
        }
        if let Some((i, j)) = self.square(at) {
            self.squares[j * self.w + i].push((at, reach));
        }
    }

    /// Whether a body `r` round at a spot is clear of every plant's lower parts.
    pub fn clear(&self, p: Vec2, r: f32) -> bool {
        let Some((i, j)) = self.square(p) else { return true };
        for b in j.saturating_sub(1)..(j + 2).min(self.h) {
            for a in i.saturating_sub(1)..(i + 2).min(self.w) {
                if self.squares[b * self.w + a].iter().any(|&(at, reach)| at.distance_squared(p) < (reach + r) * (reach + r)) {
                    return false;
                }
            }
        }
        true
    }

    /// Whether a body `r` round can go straight from one spot to another without touching a
    /// plant: looked at every `r` along the way.
    pub fn clear_way(&self, from: Vec2, to: Vec2, r: f32) -> bool {
        let n = (from.distance(to) / r.max(1e-4)).ceil().max(1.0) as usize;
        (1..=n).all(|k| self.clear(from.lerp(to, k as f32 / n as f32), r))
    }
}

/// How far apart the spots are that a group of animals may stand on, in cells: half a cell, a
/// square kilometre.
pub const SPOT: f32 = 0.5;

/// One of a real place's animals as it is first set down (roam.rs walks it about from there).
#[derive(Clone, Copy, Debug)]
pub struct Beast {
    /// which animal of the catalogue, by its place in it (the tests count them by it)
    #[allow(dead_code)]
    pub kind: usize,
    pub form: isostate_gen::fauna::Form,
    /// where it stands, in cells, and which way it faces (radians, fauna.rs `Animal::turn`)
    pub at: Vec2,
    pub heading: f32,
    /// its size, 1 a grown one (fauna.rs), its young the catalogue's `young` and a little more
    pub size: f32,
    pub antlers: bool,
    pub winter: bool,
    /// a number of its own from 0 to 1: its shade of coat
    pub tint: f32,
    /// grazing when set down, its head low
    pub grazing: bool,
    /// the one of its group it keeps with (by its place in the herd), none for the first, and
    /// where it keeps from it, in cells
    pub leader: Option<usize>,
    pub offset: Vec2,
}

impl Beast {
    /// How far round it is, for what it may not walk into: a little less than half its length.
    pub fn round(&self) -> f32 {
        0.35 * self.form.length() * self.size
    }
}

/// A real place's animals at one time of year.
#[derive(Default)]
pub struct Herd {
    /// each of them, the first of each group before the rest of it
    pub beasts: Vec<Beast>,
    /// how many of each of the catalogue's animals are drawn, in its order
    pub counts: Vec<usize>,
}

/// The wild animals of a real place's land, for its summer (the first) and its winter
/// (`Place::winter_at`). Each spot of the land (`SPOT` apart, a little
/// out of line) is given a group of each animal or none, by how many live to a square kilometre
/// (`density`), how far its kind of ground is their home at that time of year, how far the climate
/// suits them, and in winter how much colder the spot is than the place's months (`cold`, for the
/// snow); one drawn for `DRAWN` that live. The groups stand together, all turned about the same
/// way: in summer a mother and her young, smaller, or one alone, a male with antlers or a female;
/// in winter the grown ones in their winter coats, the antlers shed. Each on land and clear of the
/// trees (`Thicket`), moved a little where its spot is not. By numbers of the spot's own, so the
/// same land keeps the same animals.
pub fn animals(w: &Wild, cat: &Catalogue, site: &dyn Fn(f32, f32) -> Option<Site>, cold: &dyn Fn(f32, f32, Site) -> f32, thicket: &Thicket) -> [Herd; 2] {
    use isostate_gen::fauna::Form;
    let place = &cat.places[w.place];
    let (x0, z0) = (w.lo.x.floor(), w.lo.y.floor());
    let (nx, nz) = (((w.hi.x.ceil() - x0) / SPOT) as usize, ((w.hi.y.ceil() - z0) / SPOT) as usize);
    let km2 = crate::island_map::CELL_KM2 as f32 * SPOT * SPOT;
    [false, true].map(|winter| {
        let mut herd = Herd { counts: vec![0; cat.animals.len()], ..Default::default() };
        for (k, a) in cat.animals.iter().enumerate() {
            // (none of another part of the world's, whatever the climate: `Animal::lives_in`)
            let suits = a.suits_place(place);
            if suits <= 0.0 {
                continue;
            }
            let seed = 900 + w.place as i32 * 7 + k as i32 * 31 + if winter { 500 } else { 0 };
            for j in 0..nz {
                for i in 0..nx {
                    let id = (j * nx + i) as i32;
                    let coin = |q: i32| crate::world::hash2(id, q, seed);
                    let x = x0 + (i as f32 + 0.5 + 0.9 * (coin(1) - 0.5)) * SPOT;
                    let z = z0 + (j as f32 + 0.5 + 0.9 * (coin(2) - 0.5)) * SPOT;
                    if !w.covers(x, z) {
                        continue;
                    }
                    let Some(s) = site(x, z) else { continue };
                    let snow = if winter { a.winter_cold.powf(cold(x, z, s).max(0.0)) } else { 1.0 };
                    let groups = a.density * km2 * a.home(s, winter) * suits * snow / crate::living::DRAWN / a.mean_group(winter);
                    if coin(3) >= groups {
                        continue;
                    }
                    let [lo, hi] = if winter { a.winter_group } else { a.group };
                    let n = (lo + (coin(4) * (hi - lo + 1) as f32) as u32).min(hi);
                    let heading = coin(5) * std::f32::consts::TAU;
                    // alone in summer, a male with his antlers half the time; with others, a mother
                    let male = !winter && n == 1 && coin(6) < 0.5 && a.form != Form::Fox;
                    let length = a.form.length();
                    let mut first = None;
                    for m in 0..n {
                        let c = |q: i32| coin(100 + m as i32 * 10 + q);
                        let young = if winter || m == 0 { None } else { a.young };
                        // the young never smaller than the catalogue has them, nor the grown
                        // ones than the lab draws them (the scale, isostate-gen registry.rs)
                        let size = match young {
                            Some(y) => y * (1.0 + 0.1 * c(3)),
                            None => 0.9 + 0.2 * c(3),
                        };
                        let (r, around) = if m == 0 { (0.0, 0.0) } else { (length * (1.0 + 0.8 * c(1)), c(2) * std::f32::consts::TAU) };
                        let want = Vec2::new(x, z) + r * Vec2::from_angle(around);
                        let mut one = Beast { kind: k, form: a.form, at: want, heading: heading + (c(4) - 0.5) * 1.2, size, antlers: male, winter, tint: c(6), grazing: c(5) < 0.45, leader: first, offset: Vec2::ZERO };
                        // on land and clear of the trees: where it was put, or a little off
                        let Some(at) = (0..8).map(|t| if t == 0 { want } else { want + length * (0.6 + 0.3 * t as f32) * Vec2::from_angle(c(7) * 6.3 + t as f32 * 2.4) }).find(|p| w.covers(p.x, p.y) && site(p.x, p.y).is_some() && thicket.clear(*p, one.round())) else { continue };
                        one.at = at;
                        if let Some(l) = first {
                            one.offset = at - herd.beasts[l].at;
                        } else {
                            first = Some(herd.beasts.len());
                        }
                        herd.counts[k] += 1;
                        herd.beasts.push(one);
                    }
                }
            }
        }
        herd
    })
}

/// What lives on a real place's land, for its label: a line to each animal drawn there, how many
/// in summer and in winter, after a line saying what one drawn stands for.
pub fn what_lives(cat: &Catalogue, summer: &[usize], winter: &[usize]) -> Vec<String> {
    let mut out = vec![format!("animals, one drawn for {}:", crate::living::DRAWN)];
    for (i, a) in cat.animals.iter().enumerate() {
        if summer[i] + winter[i] > 0 {
            out.push(format!("{} {} in summer, {} in winter", a.name, summer[i], winter[i]));
        }
    }
    if out.len() == 1 {
        return Vec::new();
    }
    out
}

/// What a real place's land is, for its label: each kind of ground and its share of the land, the
/// most first ("fresh 41%"), in a line.
pub fn kinds_of_ground(sites: &[usize; 6]) -> String {
    let all: usize = sites.iter().sum();
    let mut there: Vec<(Site, usize)> = Site::ALL.into_iter().zip(sites.iter().copied()).filter(|&(_, n)| n > 0).collect();
    there.sort_by(|a, b| b.1.cmp(&a.1));
    there.iter().map(|&(s, n)| format!("{} {}%", s.name(), ((n * 100) as f32 / all.max(1) as f32).round())).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_s_real_places_are_islands_of_their_own() {
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let cat = Catalogue::standard();
        let wilds = plan(&m, cat);
        let names: Vec<&str> = wilds.iter().map(|w| cat.places[w.place].name.as_str()).collect();
        assert_eq!(names, ["Örnsköldsvik", "Coalbrookdale", "Ouro Preto"]);
        for w in &wilds {
            assert!(w.covers(w.mark.x, w.mark.y), "{}", w.name);
            // an island of some size, apart from the rest: none of the fair's, the land of
            // biomes', the main island's or another real place's ground is in it
            let land = w.nodes.iter().filter(|&&b| b).count();
            assert!(land > 2000, "{}: {land} nodes", w.name);
            for (k, &c) in m.at.iter().enumerate() {
                if w.nodes[k] {
                    assert!(!matches!(c, 'D' | 'g' | 'T' | 'x' | 'o'), "{}: a node of {c:?} in it", w.name);
                    assert_eq!(wilds.iter().filter(|o| o.nodes[k]).count(), 1, "{}: a node of another's in it", w.name);
                }
            }
        }
        // Örnsköldsvik has hills, a mire, a lake, a river and cliffs; Coalbrookdale its gorge's
        // heights, the dale, the fen, the mere and the furnace pools and the Severn; Ouro Preto its
        // ridges, its valleys, the wet hollow and its river
        let has = |w: &Wild, c: char| m.at.iter().zip(&w.nodes).any(|(&a, &b)| b && a == c);
        for (w, kinds) in wilds.iter().zip(["hf~rc", "hmwf~r", "hmwfr"]) {
            for c in kinds.chars() {
                assert!(has(w, c), "{}: no {c:?}", w.name);
            }
        }
    }

    /// Each real place is painted as itself: in a district of its own after the land of biomes',
    /// under its own months, over its own box, in its own kinds of ground's colours.
    #[test]
    fn each_real_place_is_painted_as_itself() {
        let look = crate::look::Look::standard();
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let fair = super::super::fair::plan(&m, &look.palette);
        let cat = Catalogue::standard();
        let mut land = fair.biomes.shader(cat);
        let first = land.grid.w as usize;
        paint(&fair.wilds, cat, &mut land);
        for (i, w) in fair.wilds.iter().enumerate() {
            let place = &cat.places[w.place];
            let d = land.wild[i].x as usize;
            assert_eq!(d, first + i, "{}", w.name);
            // its July and its rain in December
            assert_eq!((land.temperature[d * 3 + 1][2], land.rain[d * 3 + 2][3]), (place.temperature[6], place.rain[11]), "{}", w.name);
            assert_eq!(land.wild[i].w, place.ground.unwrap().index() as f32, "{}", w.name);
            let [lo, hi] = w.painted();
            assert_eq!(land.wild_area[i], bevy::math::Vec4::new(lo.x, lo.y, hi.x, hi.y));
            assert!(land.wild[i].z == 1.0 && land.wild[i].y == TONED);
            // Ouro Preto's ground by its dry season's year, as its trees go; the others' by
            // their months' warmth and rain
            match place.ground_year() {
                Some(y) => assert_eq!((w.name.as_str(), land.wild_year[i]), ("Ouro Preto", bevy::math::Vec4::new(y.out, y.turn, y.gold, y.bare))),
                None => assert_eq!(land.wild_year[i], bevy::math::Vec4::ZERO, "{}", w.name),
            }
        }
        assert!(fair.wilds.iter().any(|w| w.name == "Ouro Preto"));
        assert_eq!(land.wild[crate::terrain::WILDS - 1].z, 0.0, "no fourth place");
        // the boxes apart, so that a spot is painted as one place only
        for (i, a) in fair.wilds.iter().enumerate() {
            for b in &fair.wilds[i + 1..] {
                let ([a0, a1], [b0, b1]) = (a.painted(), b.painted());
                assert!(a1.x <= b0.x || b1.x <= a0.x || a1.y <= b0.y || b1.y <= a0.y, "{} and {}", a.name, b.name);
            }
        }
    }

    /// What the land grows: every kind of ground, fresh the most but not the most part of it, and
    /// of Örnsköldsvik's months the spruce the most and the Scots pine near it (Skogsstyrelsen
    /// counts them near even on the High Coast), each of the rest a few, and none of another land's
    /// trees (the oak wants a longer summer, the larch a harder winter).
    #[test]
    fn ornskoldsvik_grows_its_trees_by_its_ground() {
        let look = crate::look::Look::standard();
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let fair = super::super::fair::plan(&m, &look.palette);
        let r = super::super::replay(&m, &fair);
        let g = crate::world::build_ground(&r);
        let cat = Catalogue::standard();
        let w = &fair.wilds[0];
        let ground = |x: f32, z: f32| crate::world::height_at(&g, x, z).max(0.0);
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z);
        let (_, counts, sites, _) = plants(w, cat, &look.palette, &site, &ground);
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        let ground_said = kinds_of_ground(&sites);
        for s in Site::ALL {
            assert!(share(s) > 0.01, "{ground_said}");
        }
        assert!(Site::ALL.iter().all(|&s| share(Site::Fresh) >= share(s)) && share(Site::Fresh) < 0.55, "{ground_said}");
        assert!(share(Site::Rock) + share(Site::Dry) > 0.3, "{ground_said}");
        let n = |name: &str| counts[cat.plants.iter().position(|p| p.name == name).unwrap()];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        assert!(counts.iter().all(|&c| c <= n("spruce")), "{said:?}");
        assert!(n("pine") * 2 > n("spruce"), "{said:?}");
        for name in ["birch", "aspen", "grey alder", "rowan", "juniper", "bog shrubs"] {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for name in ["oak and beech", "larch", "olive and holm oak", "palm"] {
            assert_eq!(n(name), 0, "{name}: {said:?}");
        }
    }

    /// Coalbrookdale and Ouro Preto each grow their own trees by their ground: the oak and the ash
    /// the gorge's woods, the alder and the willow by the water, the yew on the limestone; the
    /// Atlantic forest Ouro Preto's valleys, the candeia and the cerrado's trees its stony slopes,
    /// the canela-de-ema its ridges. Coalbrookdale keeps the roe deer and the fox, Ouro Preto
    /// none of the catalogue's animals, which are of other parts of the world. And their kinds of
    /// ground lie one under the other in the ground's texture, each in rows of its own.
    #[test]
    fn coalbrookdale_and_ouro_preto_grow_their_own_trees_by_their_ground() {
        let look = crate::look::Look::standard();
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let fair = super::super::fair::plan(&m, &look.palette);
        let r = super::super::replay(&m, &fair);
        let g = crate::world::build_ground(&r);
        let cat = Catalogue::standard();
        let ground = |x: f32, z: f32| crate::world::height_at(&g, x, z).max(0.0);
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z);
        let grown = |name: &str| {
            let w = fair.wilds.iter().find(|w| w.name == name).unwrap();
            let (_, counts, sites, thicket) = plants(w, cat, &look.palette, &site, &ground);
            let station = cat.places[w.place].station();
            let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), station);
            (counts, sites, animals(w, cat, &site, &cold, &thicket))
        };
        let n = |counts: &[usize], name: &str| counts[cat.plants.iter().position(|p| p.name == name).unwrap()];
        let said = |counts: &[usize]| cat.plants.iter().zip(counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect::<Vec<_>>();
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        let (counts, sites, [summer, winter]) = grown("Coalbrookdale");
        let s = said(&counts);
        eprintln!("Coalbrookdale: {}; {s:?}", kinds_of_ground(&sites));
        for kind in [Site::Dry, Site::Fresh, Site::Moist, Site::Wet, Site::Shore] {
            assert!(sites[kind.index()] > 0, "no {} ground: {}", kind.name(), kinds_of_ground(&sites));
        }
        let most = n(&counts, "oak and beech").max(n(&counts, "ash"));
        assert!(counts.iter().all(|&c| c <= most), "{s:?}");
        for name in ["oak and beech", "ash", "alder", "willow", "birch", "yew", "hawthorn", "hazel"] {
            assert!(n(&counts, name) > 0, "no {name}: {s:?}");
        }
        for name in ["spruce", "pine", "grey alder", "atlantic forest", "candeia", "olive and holm oak"] {
            assert_eq!(n(&counts, name), 0, "{name}: {s:?}");
        }
        for h in [&summer, &winter] {
            assert!(h.counts[k("roe deer")] > 0 && h.counts[k("fox")] > 0 && h.counts[k("moose")] == 0, "{:?}", h.counts);
        }
        let (counts, sites, [summer, winter]) = grown("Ouro Preto");
        let s = said(&counts);
        eprintln!("Ouro Preto: {}; {s:?}", kinds_of_ground(&sites));
        assert!(counts.iter().all(|&c| c <= n(&counts, "atlantic forest")), "{s:?}");
        for name in ["ipê", "embaúba", "candeia", "cerrado tree", "tree fern", "canela-de-ema", "palm"] {
            assert!(n(&counts, name) > 0, "no {name}: {s:?}");
        }
        for name in ["oak and beech", "ash", "spruce", "pine", "birch", "rainforest giant"] {
            assert_eq!(n(&counts, name), 0, "{name}: {s:?}");
        }
        assert!(summer.beasts.is_empty() && winter.beasts.is_empty());
        // the kinds of ground of all three, one under the other, each its box's rows, eight to a cell
        let (grid, atlas) = kinds_of_ground_grid(&fair.wilds, cat, &g);
        let mut top = 0.0;
        for (i, w) in fair.wilds.iter().enumerate() {
            let a = atlas[i];
            let [lo, hi] = w.painted();
            let per = crate::sites::PER_CELL as f32;
            assert!(a.x == 0.0 && (a.y - top).abs() < 1e-6 && a.z <= 1.0, "{}: {a:?}", w.name);
            assert!(((a.w - a.y) * grid.h as f32 - (hi.y - lo.y) * per).abs() < 0.01 && (a.z * grid.w as f32 - (hi.x - lo.x) * per).abs() < 0.01, "{}: {a:?}", w.name);
            top = a.w;
        }
        assert!((top - 1.0).abs() < 1e-6 && grid.texels.len() == grid.w * grid.h);
    }

    #[test]
    fn ornskoldsvik_keeps_its_moose_deer_and_foxes_by_ground_and_season() {
        let look = crate::look::Look::standard();
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let fair = super::super::fair::plan(&m, &look.palette);
        let r = super::super::replay(&m, &fair);
        let g = crate::world::build_ground(&r);
        let cat = Catalogue::standard();
        let w = &fair.wilds[0];
        let place = &cat.places[w.place];
        let ground = |x: f32, z: f32| crate::world::height_at(&g, x, z).max(0.0);
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z);
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let (_, _, sites, thicket) = plants(w, cat, &look.palette, &site, &ground);
        let [summer, winter] = animals(w, cat, &site, &cold, &thicket);
        let km2 = sites.iter().sum::<usize>() as f32 / (SLOTS * SLOTS) as f32 * crate::island_map::CELL_KM2 as f32;
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        let said = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        for h in [&summer, &winter] {
            for name in ["moose", "roe deer", "fox"] {
                // each as many as its density and the land say, give or take what of the land is
                // less its home, and the drawn ones stand on land
                let a = &cat.animals[k(name)];
                let full = a.density * km2 / crate::living::DRAWN;
                let n = h.counts[k(name)] as f32;
                assert!(n > 0.25 * full && n < 1.1 * full, "{name}: {n} drawn, {full} at most: {}", said(h));
            }
            // on land, clear of the trees, the young smaller than the grown ones but not smaller
            // than the scale lets them be drawn (registry.rs), and each group's first its own
            assert!(h.beasts.iter().all(|b| site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round())));
            assert!(h.beasts.iter().all(|b| b.size >= 0.6 && b.size <= 1.1));
            assert!(h.beasts.iter().enumerate().all(|(i, b)| b.leader.is_none_or(|l| l < i && h.beasts[l].leader.is_none() && h.beasts[l].kind == b.kind)));
            assert_eq!(h.beasts.len(), h.counts.iter().sum::<usize>());
        }
        // the woods are thick enough that keeping out of them says something: of the land round
        // the animals (which stand where it is clear), one spot in twenty and more is under a
        // tree's boughs or by its trunk
        let (mut under, mut all) = (0, 0);
        for b in &summer.beasts {
            for t in 0..8 {
                let p = b.at + 0.3 * Vec2::from_angle(t as f32 * 0.8);
                if site(p.x, p.y).is_some() {
                    all += 1;
                    under += usize::from(!thicket.clear(p, 0.0));
                }
            }
        }
        assert!(under * 20 > all, "{under} of {all} spots under a tree");
        // the share of an animal's drawn ones on kinds of ground, and their mean cold
        let on = |h: &Herd, name: &str, kinds: &[Site]| {
            let mine: Vec<Vec2> = h.beasts.iter().filter(|b| b.kind == k(name)).map(|b| b.at).collect();
            mine.iter().filter(|p| site(p.x, p.y).is_some_and(|s| kinds.contains(&s))).count() as f32 / mine.len() as f32
        };
        // the share of them on the heights, the land a degree and more colder than the town's
        // months (150 m and more above it: a tenth of Örnsköldsvik's land)
        let high = |h: &Herd, name: &str| {
            let mine: Vec<f32> = h.beasts.iter().filter(|b| b.kind == k(name)).map(|b| cold(b.at.x, b.at.y, Site::Fresh)).collect();
            mine.iter().filter(|&&c| c > 1.0).count() as f32 / mine.len() as f32
        };
        // the moose in the moist ground and the mires in summer, on the dry pine ground in winter
        assert!(on(&summer, "moose", &[Site::Moist, Site::Wet]) > on(&winter, "moose", &[Site::Moist, Site::Wet]) + 0.04);
        assert!(on(&winter, "moose", &[Site::Dry]) > on(&summer, "moose", &[Site::Dry]) + 0.04);
        // and down off the heights in winter, where the snow lies deepest
        for name in ["moose", "roe deer"] {
            assert!(high(&winter, name) < 0.6 * high(&summer, name), "{name}: {} on the heights in winter, {} in summer", high(&winter, name), high(&summer, name));
        }
        assert_eq!(on(&winter, "roe deer", &[Site::Rock, Site::Wet]), 0.0);
        // in summer some keep in groups, mothers with their young; the foxes alone
        assert!(summer.beasts.iter().filter(|b| b.kind == k("moose") && b.leader.is_some()).count() > 0);
        // a few to look at
        for (name, h) in [("summer", &summer), ("winter", &winter)] {
            let firsts: Vec<String> = cat.animals.iter().enumerate().filter_map(|(i, a)| h.beasts.iter().find(|b| b.kind == i).map(|b| format!("{} at {:.2},{:.2}", a.name, b.at.x, b.at.y))).collect();
            eprintln!("{name}: {} on {km2:.0} km²; {}", said(h), firsts.join("; "));
        }
    }
}
