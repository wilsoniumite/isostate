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
/// catalogue, and the islands off its coast.
pub fn plan(m: &Map, cat: &Catalogue) -> Vec<Wild> {
    let mut out = Vec::new();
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
        // and the islands off its coast: any land within `OFFSHORE` of it that is nothing else's
        let (i0, j0) = ((lo.x * 4.0) as usize, (lo.y * 4.0) as usize);
        let (i1, j1) = ((hi.x * 4.0) as usize, (hi.y * 4.0) as usize);
        for j in j0.saturating_sub(OFFSHORE)..(j1 + OFFSHORE).min(m.fh) {
            for i in i0.saturating_sub(OFFSHORE)..(i1 + OFFSHORE).min(m.fw) {
                let r = j * m.fw + i;
                if !nodes[r] && matches!(m.at[r], 'h' | 'm' | 'c' | 'w' | 'f') {
                    nodes[r] = true;
                    let p = Vec2::new(i as f32, j as f32) / 4.0;
                    lo = lo.min(p);
                    hi = hi.max(p + 0.25);
                }
            }
        }
        let mark = Vec2::new((k % m.fw) as f32 + 0.5, (k / m.fw) as f32 + 0.5) / 4.0;
        out.push(Wild { place, name: name.clone(), mark, lo, hi, fw: m.fw, nodes });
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

/// The real places' lands as the ground's shader reads them, laid into the land of biomes' (whose
/// districts it uses up to): the first, its months in the district after the land of biomes'.
pub fn paint(wilds: &[Wild], cat: &Catalogue, land: &mut crate::terrain::BiomeLand) {
    let Some(w) = wilds.first() else { return };
    let d = (land.grid.w.max(0.0) as usize).min(crate::terrain::BIOME_DISTRICTS - 1);
    let place = &cat.places[w.place];
    for m in 0..12 {
        land.temperature[d * 3 + m / 4][m % 4] = place.temperature[m];
        land.rain[d * 3 + m / 4][m % 4] = place.rain[m];
    }
    land.biome[d / 4][d % 4] = place.biome.index() as f32;
    land.wild_area = bevy::math::Vec4::new(w.lo.x - 0.5, w.lo.y - 0.5, w.hi.x + 0.5, w.hi.y + 0.5);
    land.wild = bevy::math::Vec4::new(d as f32, TONED, 1.0, 0.0);
}

/// The kinds of ground over the first real place's land, for the ground's shader (`paint` gives
/// it its months and box): over the same box, as cold as each spot is against the place's months.
pub fn kinds_of_ground_grid(wilds: &[Wild], cat: &Catalogue, g: &crate::world::Ground) -> crate::sites::SiteGrid {
    let Some(w) = wilds.first() else { return Default::default() };
    let started = std::time::Instant::now();
    let grid = crate::sites::SiteGrid::over(g, [w.lo.x - 0.5, w.lo.y - 0.5], [w.hi.x + 0.5, w.hi.y + 0.5], cat.places[w.place].height);
    eprintln!("showcase: {}'s kinds of ground, {} by {}, in {:.2} s", w.name, grid.w, grid.h, started.elapsed().as_secs_f32());
    grid
}

/// What grows on a real place's land: its plants built, standing on the ground, how many of each
/// of the catalogue's plants there are (in its order), and how many slots of each kind of ground
/// there are (in `Site`'s order). Each slot (`SLOTS` a side to a cell, a little out of line) on the
/// land is given its kind of ground (`site`, from sites.rs), and a plant or none by the catalogue's
/// rule from the place's climate on that ground, by numbers of the slot's own, so the same land
/// grows the same.
pub fn plants(w: &Wild, cat: &Catalogue, pal: &Palette, site: &dyn Fn(f32, f32) -> Option<Site>, ground: &dyn Fn(f32, f32) -> f32) -> (Model, Vec<usize>, [usize; 6]) {
    let mut model = Model::default();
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
            counts[which] += 1;
        }
    }
    (model, counts, sites)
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
    fn the_map_s_ornskoldsvik_is_an_island_of_its_own() {
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let cat = Catalogue::standard();
        let wilds = plan(&m, cat);
        assert_eq!(wilds.len(), 1, "{:?}", wilds.iter().map(|w| &w.name).collect::<Vec<_>>());
        let w = &wilds[0];
        assert_eq!(cat.places[w.place].name, "Örnsköldsvik");
        assert!(w.covers(w.mark.x, w.mark.y));
        // an island of some size, apart from the rest: none of the fair's, the land of biomes' or
        // the main island's ground is in it
        let land = w.nodes.iter().filter(|&&b| b).count();
        assert!(land > 3000, "{land} nodes");
        for (k, &c) in m.at.iter().enumerate() {
            if w.nodes[k] {
                assert!(!matches!(c, 'D' | 'g' | 'T' | 'x' | 'o'), "a node of {c:?} in it");
            }
        }
        // it has hills, a mire, a lake and a river
        for c in ['h', 'f', '~', 'r', 'c'] {
            assert!(m.at.iter().zip(&w.nodes).any(|(&a, &b)| b && a == c), "no {c:?}");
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
        let (_, counts, sites) = plants(w, cat, &look.palette, &site, &ground);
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
}
