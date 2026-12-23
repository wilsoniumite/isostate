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
//! its months say which plants can live at a spot, its shape which of them do. For now a plant
//! that would be fewer than one in twenty of what grows on its kind of ground is left out of that
//! ground (`living::RARE`), and an animal of which fewer than one would live to every ten square
//! kilometres of the land out of the land (`living::SCARCE`): so the grey alder keeps
//! Örnsköldsvik's shores and the dwarf shrubs its mire, and its rowans, aspens and otters are left
//! out.
//!
//! Nothing of the island's own (woods, hedges, farms) grows there (`Fair::keeps_off`); its ground
//! is the woods' floor (`showcase::replay`), toned toward the ground its conditions give it
//! (conditions.rs: the place's months, its rock and the plants of each kind of ground, `lay`),
//! and under the place's own snow in the months it lies, as cold as each spot is (`sites_grid`).

use bevy::math::{Vec2, Vec3};
use isostate_gen::flora::{plant, Plant};
use isostate_gen::{Model, Palette, Site as Stand};

use super::Map;
use crate::living::{entry, Catalogue, Climate, Leafing, Leaves, OwnYear, Site, Waters};
use crate::woods::Standing;

/// The plants' slots along a cell's side, as the woods have them (scatter.rs `grid_slots`).
pub const SLOTS: usize = super::biomes::SLOTS;
use super::biomes::{draw_plant, stand_of, under_at, DRAWN_BY, STAND, UNDER, UNDER_AT_BY, UNDER_DRAWN_BY, YEAR_BY};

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

/// How wide a river a real place's land is reached across where its waters rise over its land in
/// a season (`living::Place::rises`), in nodes: 5 km, the Amazon's below the meeting of its waters
/// at Manaus being some 4 to 5 km.
pub const ACROSS: isize = 10;

/// The real places' lands on a map: each island with a mark whose name is a place of the
/// catalogue, and the islands off its coast, in the order the marks stand on the map. A place
/// whose river waters its floodplain, a desert (`living::DESERT`), is both banks of its river: the
/// Nile runs through Cairo's island from the sea to the sea, a node wide, and its land is
/// reached across it. So is a place whose waters rise over its land in a season
/// (`living::Place::rises`), across rivers as wide as `ACROSS`: the Rio Negro, the Solimões and
/// the Amazon cut Manaus's island in three, and it is all of them.
pub fn plan(m: &Map, cat: &Catalogue) -> Vec<Wild> {
    let mut out: Vec<Wild> = Vec::new();
    for (k, name) in &m.names {
        let Some(place) = cat.places.iter().position(|p| &p.name == name) else { continue };
        let across = if cat.places[place].waters().desert {
            1
        } else if cat.places[place].rises.is_some() {
            ACROSS
        } else {
            0
        };
        // the island: every node of land (and of its lakes) reached from the mark without
        // crossing the sea, or but a river as wide as `across` where its river waters the
        // floodplain or its waters rise over its land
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
                } else if m.at[r] == 'o' {
                    // the river, crossed to the land beyond it where it is no wider than `across`
                    // (the sea, wider, is not)
                    for d in 2..=across + 1 {
                        let (x, y) = (i + a * d, j + b * d);
                        if x < 0 || y < 0 || x >= m.fw as isize || y >= m.fh as isize {
                            break;
                        }
                        let r = y as usize * m.fw + x as usize;
                        if m.at[r] == 'o' {
                            continue;
                        }
                        if !nodes[r] {
                            nodes[r] = true;
                            queue.push(r);
                        }
                        break;
                    }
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
                if !taken[r] && matches!(m.at[r], 'h' | 'm' | 'j' | 'c' | 'w' | 'f' | 'd' | 'v' | 'a' | 'p' | 'e' | 'k') {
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

/// How far a real place's ground is the ground its conditions give it, from the woods' floor it
/// has, as a game's land's is (conditions.rs `TONED`).
pub use crate::conditions::TONED;

impl Wild {
    /// The box its conditions are laid over (`lay`) and its kinds of ground are worked out over
    /// (`sites_grid`): its land's, and half a cell round it, in cells.
    pub fn painted(&self) -> [Vec2; 2] {
        [self.lo - 0.5, self.hi + 0.5]
    }
}

/// Lay each real place's conditions over the cells of its land (conditions.rs): every cell its
/// box reaches into, its ground toned `TONED` toward the ground they give it.
pub fn lay(wilds: &[Wild], cat: &Catalogue, field: &mut crate::conditions::Field) {
    for w in wilds {
        let [lo, hi] = w.painted();
        field.lay_box(lo, hi, &cat.places[w.place], TONED);
    }
}

/// The kinds of ground over the map for the ground's shader (sites.rs `SiteGrid::over_map`): over
/// each real place's land, as cold as each spot is by its height, the floodplain told from the
/// desert where its river waters it (`living::DESERT`), the land under its waters at their highest
/// where they rise over it in a season (`Place::rises`); the land of biomes' districts level at the
/// heights their places' months were kept at (the ground's own conditions, `g.conditions`, laid
/// first); and fresh ground elsewhere.
pub fn sites_grid(wilds: &[Wild], cat: &Catalogue, st: &Standing, g: &crate::world::Ground) -> crate::sites::SiteGrid {
    use crate::sites::Lie;
    let started = std::time::Instant::now();
    let boxes: Vec<([f32; 2], [f32; 2], Waters)> = wilds
        .iter()
        .map(|w| {
            let [lo, hi] = w.painted();
            (lo.to_array(), hi.to_array(), cat.places[w.place].waters())
        })
        .collect();
    let lie = |lo: [f32; 2], hi: [f32; 2]| match boxes.iter().find(|(a, b, _)| hi[0] > a[0] && hi[1] > a[1] && lo[0] < b[0] && lo[1] < b[1]) {
        Some(&(_, _, waters)) => Some(Lie::Sited(waters)),
        None => g.conditions.at(0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])).map(|(p, _)| Lie::Level(p.station())),
    };
    let mut grid = crate::sites::SiteGrid::over_map(g, g.w, g.h, &lie);
    if !wilds.is_empty() {
        grid.floors = floors(wilds, cat, st, g, grid.w, grid.h);
        eprintln!("showcase: the kinds of ground of {} real places' lands, and their woods' floors, {} by {}, in {:.2} s", wilds.len(), grid.w, grid.h, started.elapsed().as_secs_f32());
    }
    grid
}

/// How far from a spot the plants' slot nearest it is looked for (`floors`), in cells: half as far
/// again as from one slot to the next, which takes in every spot between slots that are each as
/// far out of line as they go.
pub const FLOOR_REACH: f32 = 1.5 / SLOTS as f32;

/// How far each spot of the real places' lands is the woods' floor and how far the open ground's
/// grass (sites.rs `SiteGrid::floors`), on the kinds of ground's grid (`w` by `h` texels,
/// `PER_CELL` to a cell), from what grows on the plants' slots near it (`each_slot`): a slot whose
/// tree makes a floor (`living::habit`: a broadleaf's, shedding or evergreen, or a conifer's) is
/// the woods' floor as far as that shows on its kind of ground (`living::FLOOR`) and the open
/// ground for the rest, as the place's covering has it (`Catalogue::covering`); one with a heath or
/// a mangrove is neither; and one with an open plant, or none, the open ground. Each is counted as
/// many times over as it is of its place's slots on its kind of ground, so that over each kind of
/// ground each comes to one; and a texel is what its nearest slot is (within `FLOOR_REACH`), one
/// of each where none is, the shader reading between texels (sites.rs `lay_floors`). So the
/// ground's shader draws the woods' floor and its flowers under the trees and the open ground and
/// its flowers in the gaps between them, as many of each as before (terrain.wesl
/// `conditions_ground`, `blob_colour`).
pub fn floors(wilds: &[Wild], cat: &Catalogue, st: &Standing, g: &crate::world::Ground, w: usize, h: usize) -> Vec<[f32; 2]> {
    use crate::living::{habit, Habit};
    use rayon::prelude::*;
    let slots: Vec<(Vec2, [f32; 2])> = wilds
        .par_iter()
        .flat_map_iter(|wild| {
            let (site, pan, cold, land) = readers(&cat.places[wild.place], g);
            let (mut each, mut sum, mut n) = (Vec::new(), [[0.0f32; 2]; 6], [0.0f32; 6]);
            each_slot(wild, cat, st, &site, &pan, &cold, &land, |slot| {
                let s = slot.site.index();
                let floor = match slot.grows {
                    Growth::Plant { which, .. } => habit(cat.plants[which].form),
                    _ => Habit::Open,
                }
                .floor_and_open(slot.site);
                sum[s] = [sum[s][0] + floor[0], sum[s][1] + floor[1]];
                n[s] += 1.0;
                each.push((slot.at, s, floor));
            });
            each.into_iter().map(move |(at, s, floor)| (at, std::array::from_fn(|k| if sum[s][k] > 0.0 { floor[k] * n[s] / sum[s][k] } else { 0.0 })))
        })
        .collect();
    // each texel what the slot nearest it is
    crate::sites::lay_floors(&slots, w, h, FLOOR_REACH)
}

/// What grows on a real place's land (`plants`).
pub struct Grown {
    /// its plants built, standing on the ground, but for their flowers (`blossom`)
    pub model: Model,
    /// how many of each of the catalogue's plants there are (in its order) on slots of their own,
    /// and how many under the trees (`Slot::under`, the woods' second layer); and how many slots of
    /// each kind of ground there are (in `Site`'s order)
    pub counts: Vec<usize>,
    pub under: Vec<usize>,
    pub sites: [usize; 6],
    /// how many slots of each kind of ground its hardpan leaves bare (`plants`), and how many
    /// slots a plant would have grown on but for its spot's cold (`Plant::thinned`), for the tests
    #[cfg_attr(not(test), allow(dead_code))]
    pub bare: [usize; 6],
    #[cfg_attr(not(test), allow(dead_code))]
    pub thinned: usize,
    /// where they stand, for its animals to keep out of, and the forks of those a koala sits in
    pub thicket: Thicket,
    /// the flowers of the plants drawn with them (isostate-gen flora.rs `Form::blossoms`: the
    /// wattle's, and the date palm's fruit), apart by the plant and by how much colder than the
    /// place's months the land under them is, so that each is shown in its own weeks
    /// (`Place::bloom`): later on the hills, earlier in the warm valleys
    pub blossom: Vec<Blossom>,
    /// the leaves and the bare limbs of the broadleaves that go by a year other than the place's
    /// own (`Place::leafing`, by which `model`'s go), each year's together: those whose roots reach
    /// deeper than the place's (`Plant::roots`, Tadoba's teak), and where the place's year has
    /// two lows about as low, those that go by the other (`Leaves::tree`)
    pub years: Vec<(Leafing, isostate_gen::Greenery)>,
    /// each plant as it is drawn, for a click to say what it is (what.rs)
    pub stood: Vec<Stood>,
}

/// One of a real place's plants as it is drawn (`Grown::stood`), for a click to say what it is
/// (what.rs): where it stands on the ground, how tall it stands and how far round it it reaches in
/// each band of its height, in cells (`Shape`, at its size); which of the catalogue's plants it
/// is, and the one it stands under where it is of the woods' floor; how much colder its spot is
/// than the place's months (sites.rs `cold_at`), for its flowers' weeks, none where it is drawn
/// without them (a game's land's); and the year its leaves go by.
#[derive(Clone, Copy, Debug)]
pub struct Stood {
    pub at: Vec3,
    pub high: f32,
    pub round: [f32; BANDS],
    pub which: u16,
    pub under: Option<u16>,
    pub cold: Option<f32>,
    pub year: Goes,
}

/// The year a plant's leaves go by (`Stood`): green the year round, as an evergreen's are, or a
/// shedding one's kept (`Plant::evergreen`, `Leaves::Evergreen`); the place's own
/// (`Place::leafing`, the island's where it has none); or the one of `Grown::years` by its place
/// there (on a game's land, of the land's years: `conditions::LeafYears::years`); or bare the year
/// round, as a game's broadleaves are where their place is too cold to leaf in
/// (`conditions::LeafYear::Never`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goes {
    Kept,
    Place,
    Own(u16),
    Bare,
}

impl Stood {
    /// How far round it it reaches at the most.
    pub fn wide(&self) -> f32 {
        self.round.iter().copied().fold(0.0, f32::max)
    }
}

/// The flowers of one of the catalogue's plants (by its place in it) on the land of one
/// coldness: `cold` degrees colder than the place's months, to `BLOSSOM_COLD` (sites.rs
/// `cold_at`).
pub struct Blossom {
    pub plant: usize,
    pub cold: f32,
    pub mesh: isostate_gen::MeshBuf,
}

/// How finely the flowers of a plant are kept apart by the land's cold (`Blossom`), degrees:
/// about the cold of 80 m of height, a day or two of its season.
pub const BLOSSOM_COLD: f32 = 0.5;

/// What grows on a real place's land: its plants built, standing on the ground, how many of each
/// of the catalogue's plants there are, and how many slots of each kind of ground there are
/// (`Grown`). Each slot (`SLOTS` a side to a cell, a little out of line) on the land is given its
/// kind of ground (`site`, from sites.rs), and a plant or none by the catalogue's rule from the
/// place's climate on that ground, by numbers of the slot's own, so the same land grows the same.
/// A plant that would be fewer than one in twenty of what grows on its kind of ground is left out
/// of that ground, its share given to the rest there (`living::RARE`,
/// `Catalogue::living_kept`). A plant drawn with its flowers has them kept apart by how cold its
/// spot is (`cold`, as for the animals), and a plant grows thinner on a spot colder than its least
/// summer asks (`Plant::thinned`: Svalbard's plateaus); a eucalypt's fork is kept for a koala to sit in
/// (`Thicket::roost_near`). Where the place's level ground lies on a hardpan (`pan`, 0 to 1:
/// sites.rs `pan_at`) as many of its slots as that are left bare, the trees thinning out over it
/// and none on it, but on the rock and the shores, the kopjes' clefts and the rivers' own silt.
/// A plant that sheds its leaves goes by the year its roots give it at the place
/// (`Place::leaves_by`), and where that has two lows, by the one or the other by another of the
/// slot's numbers (`YEAR_BY`): the place's own, or one of `Grown::years`, or kept in leaf the
/// year round where it never runs low enough to turn them.
#[allow(clippy::too_many_arguments)]
pub fn plants(w: &Wild, cat: &Catalogue, st: &Standing, pal: &Palette, site: &dyn Fn(f32, f32) -> Option<(Site, bool)>, pan: &dyn Fn(f32, f32) -> f32, ground: &dyn Fn(f32, f32) -> f32, cold: &dyn Fn(f32, f32, Site) -> f32, land: &dyn Fn(Vec2, Vec2) -> bool) -> Grown {
    let mut model = Model::default();
    // (each plant's shape the first time it is drawn here: a place draws few of the catalogue's)
    let mut shapes: Vec<Option<Shape>> = vec![None; cat.plants.len()];
    let mut thicket = Thicket::over(w.lo, w.hi);
    let (mut counts, mut under) = (vec![0; cat.plants.len()], vec![0; cat.plants.len()]);
    let mut sites = [0; 6];
    let mut bare = [0; 6];
    let mut blossom: Vec<Blossom> = Vec::new();
    let mut thinned = 0;
    let place = &cat.places[w.place];
    let own = place.leafing();
    // (the place's years of the leaves, by how much water the ground holds where the roots reach
    // and how far ahead of its filling a tree comes into leaf)
    let mut by_roots: Vec<(OwnYear, Leaves)> = Vec::new();
    let mut years: Vec<(Leafing, isostate_gen::Greenery)> = Vec::new();
    let mut stood: Vec<Stood> = Vec::new();
    each_slot(w, cat, st, site, pan, cold, land, |slot| {
        let s = slot.site.index();
        sites[s] += 1;
        let Growth::Plant { which, cold } = slot.grows else {
            match slot.grows {
                Growth::Bare => bare[s] += 1,
                Growth::Thinned => thinned += 1,
                _ => {}
            }
            return;
        };
        // a plant drawn at a spot, its size, tint and turn and whether it keeps its leaves the year
        // round by four of the slot's numbers (`DRAWN_BY`, `stand_of`, `draw_plant`), and the year
        // it goes by by another (`year_by`); the tree it stands under, for the woods' floor's
        let mut draw = |which: usize, at: Vec2, by: [i32; 4], year_by: i32, over: Option<usize>| {
            let p = &cat.plants[which];
            let shape = *shapes[which].get_or_insert_with(|| shape(p.form, pal));
            let (one, mut kept) = stand_of(p, |k| slot.coin(k), by);
            let (Vec2 { x, y: z }, Plant { size, turn, .. }) = (at, one);
            let y = ground(x, z);
            let stand = Stand::level(Vec3::new(x, y, z), 0.0);
            let mut year = None;
            if p.form.sheds() && !kept {
                match entry(&mut by_roots, p.own(), || place.leaves_of(p.own())).tree(slot.coin(year_by)) {
                    Leaves::Evergreen => kept = true,
                    Leaves::Year(y) if y[0].0 != own => year = y[0].0,
                    _ => {}
                }
            }
            let goes = match year {
                Some(y) => Goes::Own(years.iter().position(|(o, _)| *o == y).unwrap_or(years.len()) as u16),
                None if p.form.sheds() && !kept => Goes::Place,
                None => Goes::Kept,
            };
            stood.push(shape.stood(Vec3::new(x, y, z), size, which, over, Some(cold), goes));
            let gold = match year {
                Some(y) => {
                    // (its limbs and its leaves with the rest of that year's; its evergreen parts
                    // with the place's)
                    let mut g = isostate_gen::Greenery::default();
                    let gold = draw_plant(&mut g, &stand, &one, pal, kept);
                    model.green.evergreen.append(g.evergreen);
                    let of_year = entry(&mut years, y, Default::default);
                    of_year.leaves.append(g.leaves);
                    of_year.bare.append(g.bare);
                    gold
                }
                None => draw_plant(&mut model.green, &stand, &one, pal, kept),
            };
            if p.form.blossoms() {
                // its flowers with those of its plant on land as cold
                let band = (cold / BLOSSOM_COLD).round() * BLOSSOM_COLD;
                match blossom.iter_mut().find(|b| b.plant == which && b.cold == band) {
                    Some(b) => b.mesh.append(gold),
                    None => blossom.push(Blossom { plant: which, cold: band, mesh: gold }),
                }
            }
            // a seat in each gap of its fork's limbs (a gum's one, the Amazon's trees' three)
            if let Some(perch) = p.form.perch() {
                for &gap in perch.gaps {
                    thicket.add_roost(Roost { at, y: y + perch.high * size, out: perch.stem * size, facing: turn + gap });
                }
            }
            thicket.add(at, shape.reach * size);
        };
        draw(which, slot.at, DRAWN_BY, YEAR_BY[0], None);
        counts[which] += 1;
        // and the woods' floor's plant under its crown, if one stands there
        if let Some(u) = slot.under {
            draw(u, under_at(slot.at, slot.coin(UNDER_AT_BY[0]), slot.coin(UNDER_AT_BY[1])), UNDER_DRAWN_BY, YEAR_BY[1], Some(which));
            under[u] += 1;
        }
    });
    blossom.sort_by(|a, b| (a.plant, a.cold).partial_cmp(&(b.plant, b.cold)).unwrap());
    Grown { model, counts, under, sites, bare, thinned, thicket, blossom, years, stood }
}

/// One of a real place's plants' slots on its land (`each_slot`): where it is, its kind of
/// ground, what grows on it, and the plant of the woods' floor that stands under it, where it is
/// a tree that makes a floor and one does (`Catalogue::under`, drawn at `under_at`).
pub struct Slot {
    pub at: Vec2,
    pub site: Site,
    pub grows: Growth,
    pub under: Option<usize>,
    id: i32,
    seed: i32,
}

impl Slot {
    /// One of the slot's own numbers, 0 to 1, by the `k`th of which it is given its place, its
    /// plant and the plant's size, tint and turn, so that the same land grows the same.
    pub fn coin(&self, k: i32) -> f32 {
        crate::world::hash2(self.id, k, self.seed)
    }
}

/// What grows on one of a real place's plants' slots (`Slot`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Growth {
    /// a plant (by its place in the catalogue), on land so many degrees colder than the place's
    /// months (sites.rs `cold_at`)
    Plant { which: usize, cold: f32 },
    /// nothing: its hardpan is left bare
    Bare,
    /// nothing: the plant it would grow is too thin on land as cold (`Plant::thinned`)
    Thinned,
    /// nothing: the catalogue's rule gives it none
    Nothing,
}

/// How a real place's land is read off the showcase's ground `g` (sites.rs), as `each_slot` and
/// `plants` read it: a spot's kind of ground and whether it lies by the sea (`by_the_sea`), its
/// hardpan, how much colder it is than the place's months on a kind of ground, and whether the
/// land between two spots is of a piece, for a stand of trees to reach over (woods.rs
/// `of_a_piece`).
#[allow(clippy::type_complexity)]
pub fn readers<'a>(place: &crate::living::Place, g: &'a crate::world::Ground) -> (impl Fn(f32, f32) -> Option<(Site, bool)> + 'a, impl Fn(f32, f32) -> f32 + 'a, impl Fn(f32, f32, Site) -> f32 + 'a, impl Fn(Vec2, Vec2) -> bool + 'a) {
    let (waters, station) = (place.waters(), place.station());
    (
        move |x, z| crate::sites::site_at(g, x, z, waters).map(|s| (s, crate::sites::by_the_sea(g, x, z, waters))),
        move |x, z| crate::sites::pan_at(g, x, z, waters),
        move |x, z, s| crate::sites::cold_at(g, x, z, Some(s), station),
        move |a, b| crate::woods::of_a_piece(g, a, b),
    )
}

/// Each of a real place's plants' slots on its land, in order (`plants`: `SLOTS` a side to a cell,
/// a little out of line), with its kind of ground (`site`) and what grows on it: bare where its
/// hardpan is (`pan`), as many as that of its level ground; else a plant or none by the catalogue's
/// rule from the place's climate on that ground (and by the sea, where a plant of the salt would
/// stand there: `Catalogue::salt_suits`), by the slot's own numbers, a tree standing with
/// its stand's (`st`, as a game's woods do: woods.rs `Standing`, the stands parted where the land
/// between is not of a piece: `land`), and none where the plant would
/// be too thin for its spot's cold (`cold`); and under a tree that makes a woods' floor, a plant
/// of the floor's or none by the same rule (`Catalogue::under`), and none where it would be too
/// thin.
///
/// The rule picks a slot's plant, and where that is a tree (`woods::TALL`), its stand picks which
/// of the trees on that ground it is (`Standing::coin_at`), each by its share of them there: so
/// the land has as many trees as before, of each kind as many in all, but a stand is of one kind
/// of tree, or of two, and two stands blend along their edge (Lexi's 148 and 158), but at a river,
/// a ridge or a valley, where a stand ends (Lexi's Considering 4).
#[allow(clippy::too_many_arguments)]
pub fn each_slot(w: &Wild, cat: &Catalogue, st: &Standing, site: &dyn Fn(f32, f32) -> Option<(Site, bool)>, pan: &dyn Fn(f32, f32) -> f32, cold: &dyn Fn(f32, f32, Site) -> f32, land: &dyn Fn(Vec2, Vec2) -> bool, mut each: impl FnMut(Slot)) {
    let climate = cat.places[w.place].climate();
    // (each kind of ground's chances, its chances under the trees, and which of what grows on it
    // are trees; and so by the sea, where it grows otherwise)
    let lay = |c: &Climate| {
        let chances = cat.living_kept(c);
        let trees = chances.each_ref().map(|c| {
            let [tall, _] = st.tall_and_low(c);
            tall
        });
        (chances, cat.under_kept(c), trees)
    };
    let inland = lay(&climate);
    let by_sea = cat.salt_suits(&climate).then(|| lay(&climate.by_the_sea()));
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
            let Some((s, sea)) = site(x, z) else { continue };
            let (chances, below, trees) = match &by_sea {
                Some(by_sea) if sea => by_sea,
                _ => &inland,
            };
            let grows = if !matches!(s, Site::Rock | Site::Shore) && coin(6) < pan(x, z) {
                Growth::Bare
            } else if let Some(picked) = cat.pick(&chances[s.index()], |p| coin(20 + p as i32)) {
                let which = if st.tall[picked] { st.pick(land, &trees[s.index()], (x, z), coin(STAND)).unwrap_or(picked) } else { picked };
                let cold = cold(x, z, s);
                if coin(7) >= cat.plants[which].thinned(climate.warmest, cold) { Growth::Thinned } else { Growth::Plant { which, cold } }
            } else {
                Growth::Nothing
            };
            let under = match grows {
                Growth::Plant { which, cold } => cat.under(which, &below[s.index()], |p| coin(UNDER + p as i32)).filter(|&u| coin(13) < cat.plants[u].thinned(climate.warmest, cold)),
                _ => None,
            };
            each(Slot { at: Vec2::new(x, z), site: s, grows, under, id, seed });
        }
    }
}

/// How many square kilometres of each kind of ground a real place's land has (in `Site`'s order),
/// from how many of the plants' slots stand on each (`plants`): `SLOTS` a side to a cell, each a
/// little out of line, so that the shore's narrow band (sites.rs `SHORE`, a twentieth of a cell)
/// gets its share of them, as a grid of spots in line, coarser than the band, would not.
pub fn land_km2(sites: &[usize; 6]) -> [f32; 6] {
    let per = crate::island_map::CELL_KM2 as f32 / (SLOTS * SLOTS) as f32;
    sites.map(|n| n as f32 * per)
}

/// How high an animal's body is, for what it may not walk into: a moose's back, below its head
/// and ears (fauna.rs).
pub const BODY_HIGH: f32 = 0.035;

/// How a plant (at size 1) stands, read off its model (`shape`).
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// how far round it its parts reach that are below an animal's back (`BODY_HIGH`): a spruce's
    /// skirt of boughs, a Scots pine's bare trunk, a birch's trunk and the lowest of its crown.
    /// None for what is lower than a fox's knees (the heather, the low shrubs), which they walk
    /// through
    pub reach: f32,
    /// how tall it is, and how far round it it reaches in each band of its height (`BANDS`), its
    /// flowers and its fruit with the rest (for a click to say what it is: what.rs)
    pub high: f32,
    pub round: [f32; BANDS],
}

impl Shape {
    /// One of the catalogue's plants (`which`) as it is drawn at a spot (`Stood`), at its size: the
    /// one it stands under, its spot's cold (none where it is drawn without its flowers) and the
    /// year its leaves go by.
    pub fn stood(&self, at: Vec3, size: f32, which: usize, under: Option<usize>, cold: Option<f32>, year: Goes) -> Stood {
        Stood { at, high: self.high * size, round: self.round.map(|r| r * size), which: which as u16, under: under.map(|u| u as u16), cold, year }
    }
}

/// How many bands of its height a plant's reach round it is kept in (`Shape::round`), from its
/// foot up: a spruce wide at its foot and narrow at its top, a birch's thin trunk under its crown.
pub const BANDS: usize = 8;

/// A plant's `Shape`, at size 1.
pub fn shape(form: isostate_gen::flora::Form, pal: &Palette) -> Shape {
    let mut g = isostate_gen::Greenery::default();
    plant(&mut g, &Stand::level(Vec3::ZERO, 0.0), &Plant { form, size: 1.0, tint: 0.5, turn: 0.0 }, pal);
    let all = || g.evergreen.pos.iter().chain(&g.leaves.pos).chain(&g.bare.pos);
    let reach = reach_of(all().map(|&p| Vec3::from(p)));
    let high = all().chain(&g.blossom.pos).map(|p| p[1]).fold(0.0, f32::max);
    // each band as far round as the edges of the model's triangles reach in it: the most at one
    // end of an edge's part in it, as how far round a straight line reaches is greatest at its ends
    let mut round = [0f32; BANDS];
    let band = |y: f32| ((y / high.max(1e-6) * BANDS as f32).max(0.0) as usize).min(BANDS - 1);
    for m in [&g.evergreen, &g.leaves, &g.bare, &g.blossom] {
        for tri in m.idx.chunks_exact(3) {
            for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
                let (p, q) = (Vec3::from(m.pos[a as usize]), Vec3::from(m.pos[b as usize]));
                let (lo, hi) = if p.y <= q.y { (p, q) } else { (q, p) };
                let at = |y: f32| if hi.y - lo.y > 1e-9 { lo.lerp(hi, ((y - lo.y) / (hi.y - lo.y)).clamp(0.0, 1.0)) } else { lo };
                for (k, r) in round.iter_mut().enumerate().take(band(hi.y) + 1).skip(band(lo.y)) {
                    let (y0, y1) = (high * k as f32 / BANDS as f32, high * (k + 1) as f32 / BANDS as f32);
                    let (a, b) = (at(y0.max(lo.y)), at(y1.min(hi.y)));
                    *r = (*r).max(a.x.hypot(a.z)).max(b.x.hypot(b.z));
                }
            }
        }
    }
    Shape { reach, high, round }
}

/// How far round a plant its parts reach that are below an animal's back (`Shape::reach`), from the
/// corners of its model, each from its foot; a game's trees' as they are drawn (scatter.rs).
pub fn reach_of(corners: impl Iterator<Item = Vec3> + Clone) -> f32 {
    if corners.clone().all(|p| p.y < 0.02) {
        return 0.0;
    }
    corners.filter(|p| p.y < BODY_HIGH).map(|p| p.x.hypot(p.z)).fold(0.0, f32::max)
}

/// Where a real place's plants stand, for its animals to keep out of: each plant's middle and how
/// far its lower parts reach (`Shape::reach`), in squares of a quarter of a cell; and the seats in the
/// forks of the trees a koala or a monkey sits in (`Roost`), by the same squares.
#[derive(Clone, Debug, Default)]
pub struct Thicket {
    lo: Vec2,
    w: usize,
    h: usize,
    squares: Vec<Vec<(Vec2, f32)>>,
    roosts: Vec<Roost>,
    roosts_in: Vec<Vec<usize>>,
}

/// A seat in a tree's fork that an animal of the trees may sit in (isostate-gen flora.rs `Perch`:
/// a gap between its limbs), on the map: the tree's middle (in cells), the fork's height, how far
/// out from the middle the stem's side is there, and which way out of the fork it faces (radians,
/// as an animal's heading). A tree has as many as its fork has gaps, one animal to each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roost {
    pub at: Vec2,
    pub y: f32,
    pub out: f32,
    pub facing: f32,
}

impl Roost {
    /// Where an animal of a form sits in it, at its size: out from the stem by the stem's side
    /// and its own seat (fauna.rs `Form::seat`), its back against the stem.
    pub fn seat(&self, form: isostate_gen::fauna::Form, size: f32) -> Vec2 {
        self.at + Vec2::from_angle(self.facing) * (self.out + form.seat() * size)
    }
}

/// A thicket's squares a side to a cell.
const THICKET: f32 = 4.0;

impl Thicket {
    pub fn over(lo: Vec2, hi: Vec2) -> Thicket {
        let lo = lo - 1.0;
        let (w, h) = (((hi.x + 1.0 - lo.x) * THICKET).ceil() as usize, ((hi.y + 1.0 - lo.y) * THICKET).ceil() as usize);
        Thicket { lo, w, h, squares: vec![Vec::new(); w * h], roosts: Vec::new(), roosts_in: vec![Vec::new(); w * h] }
    }

    pub fn add_roost(&mut self, r: Roost) {
        if let Some((i, j)) = self.square(r.at) {
            self.roosts_in[j * self.w + i].push(self.roosts.len());
            self.roosts.push(r);
        }
    }

    /// How many seats in the forks there are to sit in.
    pub fn roosts(&self) -> usize {
        self.roosts.len()
    }

    pub fn roost(&self, k: usize) -> Roost {
        self.roosts[k]
    }

    /// The nearest seat in a fork to a spot, within `within` (cells), that is not `taken` (by its
    /// number).
    pub fn roost_near(&self, p: Vec2, within: f32, taken: &[bool]) -> Option<usize> {
        let q = (p - self.lo) * THICKET;
        let r = (within * THICKET).ceil() as isize;
        let (ci, cj) = (q.x.floor() as isize, q.y.floor() as isize);
        let mut best: Option<(f32, usize)> = None;
        for j in (cj - r).max(0)..(cj + r + 1).min(self.h as isize) {
            for i in (ci - r).max(0)..(ci + r + 1).min(self.w as isize) {
                for &k in &self.roosts_in[j as usize * self.w + i as usize] {
                    let d = self.roosts[k].at.distance(p);
                    if d <= within && !taken.get(k).copied().unwrap_or(false) && best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, k));
                    }
                }
            }
        }
        best.map(|(_, k)| k)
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

    /// Where its plants stand.
    #[cfg(test)]
    pub fn stands(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.squares.iter().flatten().map(|&(at, _)| at)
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
    /// which animal of the catalogue, by its place in it (the tests count them by it, and its name
    /// is said when it is followed: roam.rs); none of them for the farm's (`FARMED`)
    pub kind: usize,
    /// the place it is of: the catalogue's on the showcase, the land's on a game's (wildlife.rs)
    pub place: usize,
    pub form: isostate_gen::fauna::Form,
    /// where it stands, in cells, and which way it faces (radians, fauna.rs `Animal::turn`)
    pub at: Vec2,
    pub heading: f32,
    /// its size, 1 a grown one (fauna.rs), its young the catalogue's `young` and a little more
    pub size: f32,
    /// a male drawn as one (fauna.rs `Animal::male`): a buck with his antlers, a boar with his tusks
    pub male: bool,
    /// in its winter coat: in a winter, and at a high water outside the tropics (`animals`)
    pub winter: bool,
    /// a number of its own from 0 to 1: its shade of coat
    pub tint: f32,
    /// grazing when set down, its head low
    pub grazing: bool,
    /// the one of its group it keeps with (by its place in the herd), none for the first, and
    /// where it keeps from it, in cells
    pub leader: Option<usize>,
    pub offset: Vec2,
    /// for one that sits in the trees (fauna.rs `Form::perches`), the height of the fork it sits
    /// in (`Roost`): it stays there, its back to the stem
    pub perched: Option<f32>,
}

/// The kind (`Beast::kind`) of the farm's animals, which are not the catalogue's (flocks.rs).
pub const FARMED: usize = usize::MAX;

impl Beast {
    /// What it is called: the catalogue's name for it, or its form's where it has none there.
    pub fn name(&self, cat: &'static Catalogue) -> &'static str {
        cat.animals.get(self.kind).map_or(self.form.name(), |a| a.name.as_str())
    }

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
/// (`Place::winter_at`); or where it has no winter but its waters rise over its land in a season,
/// for its low water and its high water (`Place::lean_at`), none at high water on the land under
/// them at their highest (`Place::high_water`; `metres`, how high a spot of the land stands); or
/// where it has a dry season (`Place::has_dry_season`), for the rains and the dry season those
/// that keep other ground in it (`living::Animal::dry`: the Serengeti's wildebeest, gone in it),
/// and the rest, which keep the same ground the year round, in a third set, for the whole of it
/// (the lion, the giraffe: set down once, and walking about the year round). Each spot of the
/// land (`SPOT` apart, a little out of line) has its chance of a group of each animal, by how many
/// live to a square kilometre (`density`), how far its kind of ground is their home at that time of
/// year, how far the climate suits them, and in winter how much colder the spot is than the
/// place's months (`cold`, for the snow); one drawn for `DRAWN` that live. As many groups as those
/// chances add up to, to one, are set at the spots whose coins are the lowest for their chances,
/// so that each spot has about its own chance of one and the land as many as its animals' numbers
/// say; the coins the same in each part of the year, so that those that move with it move for it
/// and no other reason. The groups stand together, all turned about the same way: in summer a mother and her young, smaller, or one alone, a male with antlers or a female,
/// or a herd with its young and, where they keep with it, its males among it (`Animal::males`);
/// in winter the grown ones in their winter coats, the antlers shed. Each on ground that is its
/// home at that time of year and clear of the trees (`Thicket`), moved a little where its spot is
/// not; but one that sits in the trees (the
/// koala, the Amazon's monkeys and its sloth) in a seat in the fork of the nearest of them it may
/// sit in that no other has taken (`Thicket::roost_near`, within `ROOST`: a gap between the fork's
/// limbs, so a troop fills a tree's before the next tree's), or none where there is none, and at
/// the high water over it too. A grazer's home only as far as its ground is open
/// (`living::Animal::grazes`, `Catalogue::homes`). By numbers of the place's and the animal's
/// own, so the same land keeps the same animals. An animal of which fewer than one would
/// live to every ten square kilometres of the land in summer is left out the year round
/// (`living::SCARCE`, `Catalogue::common_animals`), the land's kinds of ground counted by the
/// plants' slots on each (`sites`, from `plants`; `land_km2`).
pub fn animals(w: &Wild, cat: &Catalogue, site: &dyn Fn(f32, f32) -> Option<Site>, metres: &dyn Fn(f32, f32) -> f32, sites: &[usize; 6], cold: &dyn Fn(f32, f32, Site) -> f32, thicket: &Thicket) -> [Herd; 3] {
    let kept = cat.common_animals(&cat.places[w.place], &land_km2(sites));
    herds(w, cat, site, metres, &kept, cold, thicket)
}

/// How far from its spot an animal of the trees looks for a fork to sit in, in cells (`herds`):
/// 1.4 km, about as far as a stand of trees is across (look.toml `[stands]`), so that a troop
/// whose spot is in a stand of trees it cannot sit in finds the next stand's, as it would go.
pub const ROOST: f32 = 0.7;

/// Of an animal's chance of a group at a spot (`herds`), the share the snow leaves it there in
/// winter, the spot `cold` degrees colder than the place's months (`living::Animal::winter_cold`);
/// all of it in any other part of the year.
fn snow_share(a: &crate::living::Animal, winter: bool, cold: f32) -> f32 {
    if winter { a.winter_cold.powf(cold.max(0.0)) } else { 1.0 }
}

/// How far from the equator the tropics reach, in degrees of latitude (`herds`): outside them a
/// place's high water comes in its winter months, and its deer are in their winter coats for it.
pub const TROPICS: f32 = 23.44;

/// A real place's animals as `animals` sets them down, of the catalogue's animals those that
/// `kept` says (in its order): for the rest of its year, for its lean part, and for the whole of
/// it (`animals`; the third set is a dry season's alone). Each animal's spots are its own, a little
/// out of line by its own numbers.
fn herds(w: &Wild, cat: &Catalogue, site: &dyn Fn(f32, f32) -> Option<Site>, metres: &dyn Fn(f32, f32) -> f32, kept: &[bool], cold: &dyn Fn(f32, f32, Site) -> f32, thicket: &Thicket) -> [Herd; 3] {
    let keeps = [Keeps::of(cat, w.place, &cat.places[w.place], kept)];
    let (x0, z0) = (w.lo.x.floor(), w.lo.y.floor());
    let (nx, nz) = (((w.hi.x.ceil() - x0) / SPOT) as usize, ((w.hi.y.ceil() - z0) / SPOT) as usize);
    // (the same coins in each part of the year: those that move with it, move for it)
    let seed = |k: usize| 900 + w.place as i32 * 7 + k as i32 * 31;
    // each animal's spots of the land, with their kind of ground, read once for every part of the
    // year (none for an animal of another part of the world's, whatever the climate:
    // `Animal::lives_in`; none for one too rare to set down)
    let spots: Vec<Vec<Spot>> = keeps[0]
        .suits
        .iter()
        .enumerate()
        .map(|(k, &suits)| {
            let mut out = Vec::new();
            if suits <= 0.0 {
                return out;
            }
            for j in 0..nz {
                for i in 0..nx {
                    let id = (j * nx + i) as i32;
                    let coin = |q: i32| crate::world::hash2(id, q, seed(k));
                    let x = x0 + (i as f32 + 0.5 + 0.9 * (coin(1) - 0.5)) * SPOT;
                    let z = z0 + (j as f32 + 0.5 + 0.9 * (coin(2) - 0.5)) * SPOT;
                    if w.covers(x, z) {
                        out.push(Spot { id, at: Vec2::new(x, z), site: site(x, z), keeps: 0 });
                    }
                }
            }
            out
        })
        .collect();
    let spots: Vec<&[Spot]> = spots.iter().map(|s| &s[..]).collect();
    let range = Range { covers: &|p| w.covers(p.x, p.y), site: &|p, _| site(p.x, p.y), metres: &|p| metres(p.x, p.y), cold: &|p, s, _| cold(p.x, p.y, s), thicket, numbers: |_| 1.0 };
    set_down(cat, &keeps, &spots, &range, &seed)
}

/// What a place keeps of the catalogue's animals, for setting them down (`set_down`): how well it
/// suits each it keeps (none for the rest), how far each kind of ground is each one's home in the
/// rest of its year and in its lean part (`Catalogue::homes`), and what its lean part is.
#[derive(Clone, Debug)]
pub struct Keeps {
    /// the place, as its animals carry it (`Beast::place`)
    pub place: usize,
    suits: Vec<f32>,
    homes: [Vec<[f32; 6]>; 2],
    lean: bool,
    dry_season: bool,
    winter: bool,
    high: f32,
    /// whether it is outside the tropics (`TROPICS`)
    outside: bool,
}

impl Keeps {
    /// A place's, `place` being its number as its animals carry it, of the catalogue's animals
    /// those that `kept` says.
    pub fn of(cat: &Catalogue, place: usize, p: &crate::living::Place, kept: &[bool]) -> Keeps {
        let suits = cat.animals.iter().zip(kept).map(|(a, &kept)| if kept { a.suits_place(p) } else { 0.0 }).collect();
        Keeps::with(cat, place, p, suits, None)
    }

    /// A place's, keeping of the catalogue's animals those not too rare on its land
    /// (`Catalogue::common_animals`: `km2`, how many square kilometres of each kind of ground it
    /// has), how well it suits each and its homes read once: a game's places' (wildlife.rs).
    pub fn of_land(cat: &Catalogue, place: usize, p: &crate::living::Place, km2: &[f32; 6]) -> Keeps {
        let suits: Vec<f32> = cat.animals.iter().map(|a| a.suits_place(p)).collect();
        if !suits.iter().any(|&s| s > 0.0) {
            return Keeps::with(cat, place, p, suits, None);
        }
        let first = cat.homes(p, false);
        let kept = cat.common_of(km2, &first, &suits);
        let suits = suits.iter().zip(kept).map(|(&s, kept)| if kept { s } else { 0.0 }).collect();
        Keeps::with(cat, place, p, suits, Some(first))
    }

    /// With how well it suits each animal, and its homes for the rest of its year where they are
    /// read already.
    fn with(cat: &Catalogue, place: usize, p: &crate::living::Place, suits: Vec<f32>, first: Option<Vec<[f32; 6]>>) -> Keeps {
        let (any, lean) = (suits.iter().any(|&s| s > 0.0), p.lean());
        let homes = [if any { first.unwrap_or_else(|| cat.homes(p, false)) } else { Vec::new() }, if any && lean.is_some() { cat.homes(p, true) } else { Vec::new() }];
        Keeps { place, suits, homes, lean: lean.is_some(), dry_season: lean == Some(crate::living::Lean::DrySeason), winter: p.has_winter(), high: p.high_water(), outside: p.latitude.abs() > TROPICS }
    }

    /// Whether it keeps any animal at all.
    pub fn any(&self) -> bool {
        self.suits.iter().any(|&s| s > 0.0)
    }

    /// The animals it keeps, by their rows in the catalogue (the land's report: land_report.rs).
    pub fn animals(&self) -> impl Iterator<Item = usize> + '_ {
        self.suits.iter().enumerate().filter(|&(_, &s)| s > 0.0).map(|(i, _)| i)
    }
}

/// A spot of a land that a group of animals may be set down on (`set_down`): its own number,
/// where it is (in cells), its kind of ground, and the place it is of, by its place among the
/// `Keeps`.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub id: i32,
    pub at: Vec2,
    pub site: Option<Site>,
    pub keeps: usize,
}

/// The land animals are set down on (`set_down`): a real place's on the showcase, or a game's
/// wild land (wildlife.rs).
pub struct Range<'a> {
    /// whether one may stand at a spot: on the land
    pub covers: &'a dyn Fn(Vec2) -> bool,
    /// a spot's kind of ground at a place (by its place among the `Keeps`), if it is land
    pub site: &'a dyn Fn(Vec2, usize) -> Option<Site>,
    /// how high a spot stands, metres, for a place's waters where they rise
    pub metres: &'a dyn Fn(Vec2) -> f32,
    /// how much colder a spot of a kind of ground is than its place's months (by its place among
    /// the `Keeps`)
    pub cold: &'a dyn Fn(Vec2, Site, usize) -> f32,
    /// where the plants stand, and the seats in their forks
    pub thicket: &'a Thicket,
    /// how many of each animal are set down for the numbers the catalogue gives it: a real
    /// place's, all of them; a game's fewer (wildlife.rs `numbers`)
    pub numbers: fn(&crate::living::Animal) -> f32,
}

/// Animals set down on a land (`Range`) of one place or many (`keeps`), at each animal's spots
/// (`spots`, in the catalogue's order), by each animal's own numbers (`seed`): for the rest of the
/// year, for its lean part, and for the whole of it (`animals`), each spot by its own place's year.
/// So a game's land, of thousands of places, keeps its animals by the rule a real place's does.
pub fn set_down(cat: &Catalogue, keeps: &[Keeps], spots: &[&[Spot]], range: &Range, seed: &dyn Fn(usize) -> i32) -> [Herd; 3] {
    let km2 = crate::island_map::CELL_KM2 as f32 * SPOT * SPOT;
    let thicket = range.thicket;
    [(false, false), (true, false), (false, true)].map(|(lean, year)| {
        let mut herd = Herd { counts: vec![0; cat.animals.len()], ..Default::default() };
        // the seats in the forks the animals of the trees have taken, one to a seat
        let mut taken = vec![false; thicket.roosts()];
        // a place's part of the year: its winter, in their winter coats on their winter's ground;
        // or its high water, on their ground for it (the catalogue's `winter` rows, as for a
        // winter: `Place::rises`), none on the land under it but those of the trees, which keep
        // to the flooded forest's crowns; or its dry season, on their ground for it, in their
        // groups of the rains. (And in their winter coats at a high water outside the tropics,
        // which comes in its place's winter months, when the deer have moulted to them whatever
        // the cold: Doñana's marsh is under water from November to June; their antlers are shed
        // only in a winter, the red deer's stags carrying theirs to March and the fallow bucks to
        // April.) A visitor of the coldest months is set down with the whole year's, out of the
        // high water's reach where the place's waters rise, whenever they do.
        let part = |kp: &Keeps, visits: bool| {
            let winter = lean && kp.winter;
            let high = if visits || lean && !winter { kp.high } else { 0.0 };
            (winter, high, winter || high > 0.0 && kp.outside, lean && !kp.dry_season)
        };
        for (k, a) in cat.animals.iter().enumerate() {
            let seed = seed(k);
            let coin = |id: i32, q: i32| crate::world::hash2(id, q, seed);
            let numbers = (range.numbers)(a);
            // each spot of its land with its chance of a group, by its ground and the snow on it
            let (mut chosen, mut chances) = (Vec::new(), 0.0);
            for (n, sp) in spots[k].iter().enumerate() {
                let kp = &keeps[sp.keeps];
                // none for a lean part of the year the place never has, nor for the whole year
                // but where a dry season leaves some animals on their ground; and where the place
                // has a dry season, one that keeps other ground in it in the rains' set and the
                // dry season's, and the rest in the whole year's; and a visitor of the coldest
                // months in the whole year's alone, shown in them (`living::Animal::visits`,
                // `visitors_apart`)
                let elsewhere = if a.visits { !year } else { lean && !kp.lean || year && !kp.dry_season || kp.dry_season && a.dry.is_some() == year };
                if elsewhere || kp.suits[k] <= 0.0 {
                    continue;
                }
                let (winter, high, _, winter_rows) = part(kp, a.visits);
                // its ground at the spot at this part of the year, if any: none of the land under
                // the high water but for those of the trees
                let Some(s) = sp.site.filter(|_| a.form.perches() || high <= 0.0 || (range.metres)(sp.at) >= high) else { continue };
                // (the cold read only for a winter: it is all of the chance in any other part)
                let snow = if winter { snow_share(a, winter, (range.cold)(sp.at, s, sp.keeps)) } else { 1.0 };
                let groups = a.density * numbers * km2 * kp.homes[lean as usize][k][s.index()] * kp.suits[k] * snow / a.drawn / a.mean_group(winter_rows);
                if groups > 0.0 {
                    chosen.push((coin(sp.id, 3) / groups, n));
                    chances += groups;
                }
            }
            // and as many groups as those chances add up to, to one, set down at the spots whose
            // coins are the lowest for their chances (the spots in order where their coins tie)
            chosen.sort_by(|a, b| a.0.total_cmp(&b.0));
            let many = (chances + crate::world::hash2(-1, 0, seed)) as usize;
            for &(_, n) in chosen.iter().take(many) {
                let sp = &spots[k][n];
                let (id, kp) = (sp.id, &keeps[sp.keeps]);
                let (winter, high, coat, winter_rows) = part(kp, a.visits);
                let homes = &kp.homes[lean as usize][k];
                // land that is its home at this part of the year: out of the high water
                let home = |p: Vec2| (high <= 0.0 || (range.metres)(p) >= high) && (range.site)(p, sp.keeps).is_some_and(|s| homes[s.index()] > 0.0);
                let coin = |q: i32| coin(id, q);
                let [lo, hi] = if winter_rows { a.winter_group } else { a.group };
                let n = (lo + (coin(4) * (hi - lo + 1) as f32) as u32).min(hi);
                let heading = coin(5) * std::f32::consts::TAU;
                // alone, a male half the time, where its males are drawn apart: a buck with
                // his antlers in summer (shed in winter), a boar with his tusks; with others, a
                // mother, and in a herd that its males keep with, its share of them among it
                let shown = a.form.males_apart() && !(winter && a.form.antlered());
                let male = n == 1 && coin(6) < 0.5 && shown;
                let length = a.form.length();
                let mut first = None;
                for m in 0..n {
                    let c = |q: i32| coin(100 + m as i32 * 10 + q);
                    // after the first set down, her young, or in a herd its share of young among
                    // it (where the first had no room, the next is her: no young alone)
                    let lead = first.is_none();
                    let grown = winter || lead || (a.young_share < 1.0 && c(8) >= a.young_share);
                    let young = if grown { None } else { a.young };
                    let male = if lead { male } else { grown && shown && c(9) < a.males };
                    // the young never smaller than the catalogue has them, nor the grown
                    // ones than the lab draws them (the scale, isostate-gen registry.rs)
                    let size = match young {
                        Some(y) => y * (1.0 + 0.1 * c(3)),
                        None => 0.9 + 0.2 * c(3),
                    };
                    let (r, around) = if m == 0 { (0.0, 0.0) } else { (length * (1.0 + 0.8 * c(1)), c(2) * std::f32::consts::TAU) };
                    let want = sp.at + r * Vec2::from_angle(around);
                    let mut one = Beast { kind: k, place: kp.place, form: a.form, at: want, heading: heading + (c(4) - 0.5) * 1.2, size, male, winter: coat, tint: c(6), grazing: c(5) < 0.45, leader: first, offset: Vec2::ZERO, perched: None };
                    let at = if a.form.perches() {
                        // in the nearest fork free to sit in, facing out of it
                        let Some(f) = thicket.roost_near(want, ROOST, &taken) else { continue };
                        taken[f] = true;
                        let roost = thicket.roost(f);
                        one.heading = roost.facing;
                        one.perched = Some(roost.y);
                        roost.seat(a.form, size)
                    } else {
                        // on land that is its home at this part of the year and clear of the
                        // trees: where it was put, or a little off (the first of the group's own
                        // spot is that)
                        let Some(at) = (0..8).map(|t| if t == 0 { want } else { want + length * (0.6 + 0.3 * t as f32) * Vec2::from_angle(c(7) * 6.3 + t as f32 * 2.4) }).find(|&p| (m == 0 && p == want || (range.covers)(p) && home(p)) && thicket.clear(p, one.round())) else { continue };
                        at
                    };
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
        herd
    })
}

/// A set of animals parted by their kind (`set_down`'s whole year's): the rest first, and the
/// visitors of the coldest months (`living::Animal::visits`) second, to be shown in them alone;
/// each group kept whole, its first before the rest of it.
pub fn visitors_apart(cat: &Catalogue, beasts: Vec<Beast>) -> [Vec<Beast>; 2] {
    let mut out: [Vec<Beast>; 2] = Default::default();
    // each beast's new place in its set, for the rest of its group to keep with it by
    let mut moved = vec![0; beasts.len()];
    for (n, mut b) in beasts.into_iter().enumerate() {
        let side = cat.animals[b.kind].visits as usize;
        b.leader = b.leader.map(|l| moved[l]);
        moved[n] = out[side].len();
        out[side].push(b);
    }
    out
}

/// What lives on a real place's land, for its label: a line to each animal drawn there, how many
/// in each of its two parts of the year, in summer and in winter, at low water and at high water,
/// or in the rains and in the dry season (`seasons`: `Place::seasons`; `first` and `lean`), or
/// the year round where it has no lean part or keeps the same ground through it (`year`: a dry
/// season's, `animals`), or in the coldest months for a visitor of them (`year` too:
/// `living::Animal::visits`), after a line saying what one drawn stands for, and on an animal's own
/// line where it is drawn otherwise (`living::Animal::drawn`).
pub fn what_lives(cat: &Catalogue, first: &[usize], lean: &[usize], year: &[usize], seasons: Option<[&str; 2]>) -> Vec<String> {
    let mut out = vec![format!("animals, one drawn for {}:", crate::living::DRAWN)];
    for (i, a) in cat.animals.iter().enumerate() {
        if first[i] + lean[i] + year[i] > 0 {
            let when = match seasons {
                _ if a.visits => format!("{} in the coldest months", year[i]),
                Some([one, two]) if first[i] + lean[i] > 0 => format!("{} {one}, {} {two}", first[i], lean[i]),
                _ => format!("{} the year round", first[i] + year[i]),
            };
            let drawn = if a.drawn == crate::living::DRAWN {
                String::new()
            } else if a.drawn == 1.0 {
                ", every one drawn".to_string()
            } else {
                format!(", one drawn for {}", a.drawn)
            };
            out.push(format!("{} {when}{drawn}", a.name));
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

/// A real place's land's plants (`plants`) on the showcase's ground `g`, its kinds of ground, its
/// hardpan and how cold each spot of it is read off the ground (sites.rs): as the stage grows them
/// (stage.rs `grow_wilds`), the tests try them and `--places` counts them (report.rs); its trees
/// in stands by `st`, made once for all the places (`Standing::of`).
pub fn grow(w: &Wild, cat: &Catalogue, st: &Standing, pal: &Palette, g: &crate::world::Ground) -> Grown {
    let ground = |x: f32, z: f32| crate::world::height_at(g, x, z).max(0.0);
    let (site, pan, cold, land) = readers(&cat.places[w.place], g);
    plants(w, cat, st, pal, &site, &pan, &ground, &cold, &land)
}

/// A real place's animals (`animals`) on the showcase's ground `g`, among the plants `grow` has
/// grown there.
pub fn keep(w: &Wild, cat: &Catalogue, g: &crate::world::Ground, grown: &Grown) -> [Herd; 3] {
    let waters = cat.places[w.place].waters();
    let site = |x: f32, z: f32| crate::sites::site_at(g, x, z, waters);
    let metres = |x: f32, z: f32| crate::sites::metres_at(g, x, z);
    let station = cat.places[w.place].station();
    let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(g, x, z, Some(s), station);
    animals(w, cat, &site, &metres, &grown.sites, &cold, &grown.thicket)
}

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;

    use super::*;
    use crate::look::Look;

    /// A real place's plants (`grow`), its trees in the look's stands.
    fn grown(w: &Wild, cat: &Catalogue, look: &Look, g: &crate::world::Ground) -> Grown {
        grow(w, cat, &Standing::of(cat, look), look, g)
    }

    /// The showcase's standard map, its fair and its ground, made the first time a test asks for
    /// them (some three seconds): each real place's test grows its own island on them.
    fn standard() -> &'static (super::super::Map, super::super::fair::Fair, crate::world::Ground) {
        static MADE: OnceLock<(super::super::Map, super::super::fair::Fair, crate::world::Ground)> = OnceLock::new();
        MADE.get_or_init(|| {
            let look = crate::look::Look::standard();
            let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
            let fair = super::super::fair::plan(&m, &look.palette);
            let g = crate::world::build_ground(&super::super::replay(&m, &fair));
            (m, fair, g)
        })
    }

    /// Where the mark of a name the map puts stands, in kilometres.
    fn mark(m: &super::super::Map, name: &str) -> Vec2 {
        let k = m.names.iter().find(|(_, n)| n == name).map(|(k, _)| *k).unwrap_or_else(|| panic!("no mark {name}"));
        Vec2::new((k % m.fw) as f32 + 0.5, (k / m.fw) as f32 + 0.5) / 4.0
    }

    /// The kinds of ground about a mark of the map: 25 spots, a sixteenth of a cell apart, over
    /// the quarter of a cell round it.
    fn near_mark(m: &super::super::Map, name: &str, site: &dyn Fn(f32, f32) -> Option<Site>) -> Vec<Option<Site>> {
        let p = mark(m, name);
        (0..25).map(|t| site(p.x + 0.0625 * (t % 5) as f32 - 0.125, p.y + 0.0625 * (t / 5) as f32 - 0.125)).collect()
    }

    /// The plant with the largest of these shares (one to each of the catalogue's plants).
    fn most_of(cat: &Catalogue, shares: &[f32]) -> String {
        cat.plants[(0..shares.len()).max_by(|&a, &b| shares[a].total_cmp(&shares[b])).unwrap()].name.clone()
    }

    /// A real place's land as thickly grown as all of its plants would have it, the share of those
    /// left out given to the rest: as many of its slots (`Grown::sites`) grow a plant by the
    /// chances kept (`Catalogue::living_kept`, each plant taking its chance of the slots the ones
    /// before it left) as by all of its plants (`Catalogue::shares_on`), to a thousandth; and the
    /// plants drawn, with those their spots' cold thinned out (`Grown::thinned`), are as many as
    /// those chances have it, within three times the spread that chance alone gives a sum of so
    /// many coin tosses. That spread is the larger part of a small island's count: Ballarat's land
    /// grows about a quarter of Pittsburgh's trees, and its count is 2% off its chances' by chance
    /// alone.
    fn as_thickly_grown(cat: &Catalogue, place: &crate::living::Place, sites: &[usize; 6], drawn: usize, thinned: usize, said: &[String]) {
        let drawn = drawn + thinned;
        let c = place.climate();
        let (mut all, mut kept, mut spread) = (0.0f32, 0.0f32, 0.0f32);
        for s in Site::ALL {
            let n = sites[s.index()] as f32;
            let some = 1.0 - cat.living_kept_on(&c, s).iter().fold(1.0, |left, ch| left * (1.0 - ch));
            all += n * cat.shares_on(&c, s).iter().sum::<f32>();
            kept += n * some;
            spread += n * some * (1.0 - some);
        }
        assert!((kept - all).abs() < 1e-3 * all, "{}: {kept:.1} slots grown by the plants kept, {all:.1} by all", place.name);
        let spread = spread.sqrt();
        assert!((drawn as f32 - kept).abs() < 3.0 * spread, "{}: {drawn} drawn, {kept:.0} would be, give or take {spread:.0}: {said:?}", place.name);
    }

    /// How many of an animal its density says on a place's land (`km2` of each kind of ground, the
    /// share of each it keeps to `homes`), and the spread of the count that coming in groups of its
    /// sizes (in winter or not) makes of it: that of a count of groups, as many as the mean group
    /// goes into it, each of the square of a size. A count drawn is as said within two and a half
    /// times that, and one more (`within`).
    fn as_many_as(a: &crate::living::Animal, place: &crate::living::Place, km2: &[f32; 6], homes: &[f32; 6], winter: bool) -> (f32, f32) {
        let full: f32 = Site::ALL.into_iter().map(|s| a.density * km2[s.index()] * homes[s.index()] * a.suits_place(place) / a.drawn).sum();
        let [lo, hi] = if winter { a.winter_group } else { a.group };
        let square = (lo..=hi).map(|s| (s * s) as f32).sum::<f32>() / (hi - lo + 1) as f32;
        (full, (full / a.mean_group(winter) * square).sqrt())
    }

    fn within(got: f32, (full, spread): (f32, f32)) -> bool {
        (got - full).abs() <= 2.5 * spread + 1.0
    }

    #[test]
    fn the_map_s_real_places_are_islands_of_their_own() {
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let cat = Catalogue::standard();
        let wilds = plan(&m, cat);
        let names: Vec<&str> = wilds.iter().map(|w| cat.places[w.place].name.as_str()).collect();
        assert_eq!(names, ["Örnsköldsvik", "Coalbrookdale", "Ouro Preto", "Pittsburgh", "Ballarat", "Sundarbans", "Cairo", "Serengeti", "Manaus", "Doñana", "Hustai", "Svalbard", "Tarim", "Tadoba"]);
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
        // ridges, its valleys, the wet hollow and its river; Pittsburgh its hills, the rivers'
        // floodplains, the marsh and the rivers; Ballarat its hills, its cones, its plain, the
        // reedbeds and the swamp, the lake and the river and its creeks; the Sundarbans its delta's
        // land and its basins; Cairo the Nile's floodplain, the Mokattam's and Tura's plateau, the
        // desert's terraces, its higher desert and the marsh by the river (the Nile itself is the
        // sea's, open to it at both ends); the Serengeti the low wooded land about Seronera, the high
        // plain rising from it to the south-east, the hills, the kopjes, the black-cotton flats, Lake
        // Magadi and Retima's pool, and the rivers; Manaus its terra firme's plateau and the lower
        // ground along the bank, the floodplain the rivers come up over, its lakes in their floating
        // meadows and the igarapes (the rivers themselves the sea's); Doñana its sands, the mobile
        // dunes behind the beach, the vera along the marsh's edge, the marsh's floor and its
        // lucios, the lagoons on the sands and the caños (the Guadalquivir the sea's); Hustai the
        // steppe's hills, its ridge and spurs (a mountain's flanks), the tors on them, the Tuul's floodplain and the valleys' floors,
        // the oxbows, the marsh and the streams (the Tuul the sea's); Svalbard its mountainsides, the
        // dalen's slopes, the Adventdalen's floor, its marshes, the delta and the Adventelva and its
        // tributaries (the fjord the sea's); the Tarim its floodplain, the
        // desert's plain, the sands and the dunes' ridges, the reed marsh, the oxbows and the channel
        // from one of them to the river (the river itself the sea's, open to it at both ends);
        // Tadoba its hills, their plateaus, the plain, the Andhari's floodplain, the lakes, the
        // marsh at Tadoba lake's head, and the Andhari, the lake's stream and the nallahs
        let has = |w: &Wild, c: char| m.at.iter().zip(&w.nodes).any(|(&a, &b)| b && a == c);
        for (w, kinds) in wilds.iter().zip(["hf~rc", "hmwf~r", "hmwfr", "hwfr", "hmwf~r", "df", "vpchf", "wehkf~r", "hcaf~r", "suwblnr~", "hjkv~fr", "jhvfdr", "vwsuf~r", "hpwv~fr"]) {
            for c in kinds.chars() {
                assert!(has(w, c), "{}: no {c:?}", w.name);
            }
        }
        // the Nile runs through Cairo's island from the sea in the north to the sea in the south,
        // so that the bank its mark stands on is but part of its land: the rest, the west bank and
        // the river's islands, is reached across the river. And so with Manaus's rivers: the city's
        // bank is the terra firme north of them, and the land between the rivers, Careiro island
        // and the floodplain beyond the Parana do Careiro are across them
        for (name, most) in [("Cairo", 2.0 / 3.0), ("Manaus", 0.75)] {
            let wild = wilds.iter().find(|w| w.name == name).unwrap();
            let k = m.names.iter().find(|(_, n)| n == name).map(|(k, _)| *k).unwrap();
            let mut bank = vec![false; m.fw * m.fh];
            let mut queue = vec![k];
            bank[k] = true;
            while let Some(q) = queue.pop() {
                let (i, j) = (q % m.fw, q / m.fw);
                for (x, y) in [(i + 1, j), (i.wrapping_sub(1), j), (i, j + 1), (i, j.wrapping_sub(1))] {
                    if x < m.fw && y < m.fh && !bank[y * m.fw + x] && m.at[y * m.fw + x] != 'o' {
                        bank[y * m.fw + x] = true;
                        queue.push(y * m.fw + x);
                    }
                }
            }
            let (mine, all) = (bank.iter().filter(|&&b| b).count(), wild.nodes.iter().filter(|&&b| b).count());
            assert!((mine as f32) < most * all as f32, "{name}: the mark's bank is {mine} nodes of its {all}");
            assert!(bank.iter().zip(&wild.nodes).all(|(&b, &c)| !b || c), "{name}: its mark's bank all its own");
        }
    }

    /// Each real place's land has its own conditions, over its own box, toned toward the ground they
    /// give it; and the boxes are apart, so that a spot is one place's only.
    #[test]
    fn each_real_place_has_its_own_conditions() {
        let look = crate::look::Look::standard();
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let fair = super::super::fair::plan(&m, &look.palette);
        let cat = Catalogue::standard();
        let mut field = crate::conditions::Field::new(m.fw / 4, m.fh / 4);
        fair.biomes.lay(cat, &mut field);
        let districts = field.places.len();
        lay(&fair.wilds, cat, &mut field);
        // each place once, whatever its cells: Cairo, the hot desert's district on the land of
        // biomes and a real place's island too, is one place laid on both
        let both: Vec<&str> = fair.wilds.iter().filter(|w| fair.biomes.districts.iter().any(|d| d.place == w.place)).map(|w| w.name.as_str()).collect();
        assert_eq!(both, ["Cairo"]);
        assert_eq!(field.places.len(), districts + fair.wilds.len() - both.len(), "each place once, whatever its cells");
        for w in &fair.wilds {
            let place = &cat.places[w.place];
            assert_eq!(field.at(w.mark.x, w.mark.y), Some((place, TONED)), "{}", w.name);
            // to its box's corners, as far as they are on the map
            let [lo, hi] = w.painted();
            let hi = hi.min(Vec2::new(field.w as f32, field.h as f32));
            assert_eq!(field.at(lo.x + 0.01, lo.y + 0.01).map(|f| f.0), Some(place), "{}", w.name);
            assert_eq!(field.at(hi.x - 0.01, hi.y - 0.01).map(|f| f.0), Some(place), "{}", w.name);
        }
        assert!(fair.wilds.iter().any(|w| w.name == "Ouro Preto"));
        // the boxes apart, so that a spot is painted as one place only
        for (i, a) in fair.wilds.iter().enumerate() {
            for b in &fair.wilds[i + 1..] {
                let ([a0, a1], [b0, b1]) = (a.painted(), b.painted());
                assert!(a1.x <= b0.x || b1.x <= a0.x || a1.y <= b0.y || b1.y <= a0.y, "{} and {}", a.name, b.name);
            }
        }
    }

    /// The islands' shores told from a river's (the hundred-and-forty-sixth round): of the High
    /// Coast's and Doñana's, whose islands' seas are the sea, the land within `sites::SALT` of it is
    /// by the sea (`sites::by_the_sea`), its shore with it, and the rest of the island not; of
    /// Coalbrookdale's, whose sea is the Severn's (`inland`), and Manaus's, the Rio Negro's (its
    /// `base`), none.
    #[test]
    fn the_islands_shores_by_the_sea_are_told_from_a_river_s() {
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let by_sea = |name: &str| {
            let w = fair.wilds.iter().find(|w| w.name == name).unwrap_or_else(|| panic!("no {name}"));
            let (site, ..) = readers(&cat.places[w.place], g);
            let mut n = [[0usize; 2]; 6];
            let (x0, z0) = (w.lo.x.floor(), w.lo.y.floor());
            for j in 0..((w.hi.y.ceil() - z0) as usize * SLOTS) {
                for i in 0..((w.hi.x.ceil() - x0) as usize * SLOTS) {
                    let (x, z) = (x0 + (i as f32 + 0.5) / SLOTS as f32, z0 + (j as f32 + 0.5) / SLOTS as f32);
                    if let Some((s, sea)) = site(x, z).filter(|_| w.covers(x, z)) {
                        n[s.index()][sea as usize] += 1;
                    }
                }
            }
            n
        };
        for name in ["Örnsköldsvik", "Doñana"] {
            let n = by_sea(name);
            let (sea, inland): (usize, usize) = (n.iter().map(|k| k[1]).sum(), n.iter().map(|k| k[0]).sum());
            assert!(n[Site::Shore.index()][1] > 0 && sea > 0 && inland > sea, "{name}: {n:?}");
        }
        for name in ["Coalbrookdale", "Manaus"] {
            let n = by_sea(name);
            assert!(n.iter().all(|k| k[1] == 0) && n[Site::Shore.index()][0] > 0, "{name}: {n:?}");
        }
    }

    /// Each plant drawn is kept where it stands, for a click to name it (what.rs), and a click on
    /// one from above, or from the side through its crown, names it.
    #[test]
    fn each_plant_drawn_is_kept_where_it_stands_for_a_click_to_name_it() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = &fair.wilds[0];
        let Grown { counts, under, stood, years, .. } = grown(w, cat, &look, &g);
        assert_eq!(stood.len(), counts.iter().sum::<usize>() + under.iter().sum::<usize>());
        assert!(stood.iter().all(|s| (s.at.y - crate::world::height_at(&g, s.at.x, s.at.z).max(0.0)).abs() < 1e-5 && s.high > 0.0 && s.wide() > 0.0));
        // a spruce narrower at its top than at its foot, and a birch's trunk narrower than its crown
        let shape = |name: &str| {
            let k = cat.plants.iter().position(|p| p.name == name).unwrap();
            shape(cat.plants[k].form, &look.palette)
        };
        let (spruce, birch) = (shape("spruce"), shape("birch"));
        assert!(spruce.round[BANDS - 1] < 0.5 * spruce.round[1], "{:?}", spruce.round);
        assert!(birch.round[0] < 0.3 * birch.round[BANDS / 2 + 1], "{:?}", birch.round);
        let tall = |name: &str| {
            let k = cat.plants.iter().position(|p| p.name == name).unwrap() as u16;
            stood.iter().filter(|s| s.which == k).map(|s| s.high).fold(0.0, f32::max)
        };
        // the spruces tall, and the lowest plant low
        let low = stood.iter().map(|s| s.high).fold(f32::MAX, f32::min);
        assert!(tall("spruce") > 0.08 && low < 0.01, "{} {low}", tall("spruce"));
        let mut stands = crate::showcase::what::Stands::default();
        stands.add(w.place, years.iter().map(|(y, _)| *y).collect(), stood.clone());
        let px = crate::tree_fade::pixel_per_cell(30f32.to_radians(), 1000.0);
        let ground = |o: Vec3, d: Vec3| (0..4000).map(|i| i as f32 * 0.002).find(|&t| {
            let p = o + d * t;
            p.y <= crate::world::height_at(&g, p.x, p.z).max(0.0)
        });
        // of the trees, the tallest twenty: each named from above its top (but where a crown as
        // tall reaches over it), and from the side, through the middle of its height (where no
        // tree nearer stands in the way)
        let mut trees: Vec<&Stood> = stood.iter().collect();
        trees.sort_by(|a, b| b.high.total_cmp(&a.high));
        let named = |o: Vec3, d: Vec3, s: &Stood| stands.under(o, d, ground(o, d).unwrap_or(f32::INFINITY), px).and_then(|(k, i, _)| stands.get(k, i)).is_some_and(|(_, n)| n.at == s.at);
        let (mut from_above, mut from_side) = (0, 0);
        for s in &trees[..20] {
            from_above += usize::from(named(s.at + Vec3::Y * (s.high + 1.0), Vec3::NEG_Y, s));
            let mid = s.at + Vec3::Y * (0.5 * s.high);
            let o = mid + Vec3::new(-1.0, 0.2, 0.0);
            from_side += usize::from(named(o, (mid - o).normalize(), s));
        }
        assert!(from_above >= 17 && from_side >= 5, "{from_above} from above, {from_side} from the side, of 20");
    }

    /// What the land grows: every kind of ground, fresh the most but not the most part of it, and
    /// of Örnsköldsvik's months the spruce the most and the Scots pine near it (Skogsstyrelsen
    /// counts them near even on the High Coast), the birch the most of the rest, the juniper on
    /// the rock, the grey alder on the shores and the dwarf shrubs on the mire, and none of another
    /// land's trees (the oak wants a longer summer, the larch a harder winter). The aspen and the
    /// rowan would be fewer than one in twenty of what grows on every kind of ground, and are left
    /// out (`living::RARE`); and the land is as thickly grown as with them.
    #[test]
    fn ornskoldsvik_grows_its_trees_by_its_ground() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = &fair.wilds[0];
        let Grown { counts, sites, thinned, .. } = grown(w, cat, &look, &g);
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
        let drawn: usize = counts.iter().sum();
        assert!(n("birch") * 20 > drawn, "{said:?}");
        for name in ["juniper", "grey alder", "bog shrubs"] {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for name in ["aspen", "rowan", "oak", "beech", "larch", "olive and holm oak", "palm"] {
            assert_eq!(n(name), 0, "{name}: {said:?}");
        }
        // as thickly grown as all of its plants would have it, the share of those left out given
        // to the rest
        as_thickly_grown(cat, &cat.places[w.place], &sites, drawn, thinned, &said);
    }

    /// A real place's trees stand in stands, as a game's do (woods.rs `Standing`; Lexi's 148 and
    /// 158): a tree's neighbour on the next slot is of its kind far more often than with stands
    /// too small to hold two trees, which pick each tree by itself; and the land has as many trees,
    /// and its low plants where they were, each the same.
    #[test]
    fn a_real_place_s_trees_stand_in_stands() {
        let look = Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let tall = Standing::of(cat, &look).tall;
        for name in ["Örnsköldsvik", "Pittsburgh"] {
            let w = fair.wilds.iter().find(|w| w.name == name).unwrap();
            let (site, pan, cold, land) = readers(&cat.places[w.place], g);
            let slots = |stands: crate::look::Stands| {
                let st = Standing { stands, tall: tall.clone() };
                let mut all = Vec::new();
                each_slot(w, cat, &st, &site, &pan, &cold, &land, |slot| all.push((slot.at, slot.grows)));
                all
            };
            let together = slots(look.stands);
            let alone = slots(crate::look::Stands { apart: 1e-3, blend: 0.0, ..look.stands });
            assert_eq!(together.len(), alone.len());
            // a tree or a slot thinned of one, and next to the slot before it in its row and a tree
            // there, the same kind or not
            let tree = |g: &Growth| match *g {
                Growth::Plant { which, .. } => tall[which].then_some(Some(which)),
                Growth::Thinned => Some(None),
                _ => None,
            };
            let mut trees = [0, 0];
            let mut same = [[0, 0]; 2];
            for (k, all) in [&together, &alone].into_iter().enumerate() {
                for (i, &(at, grows)) in all.iter().enumerate() {
                    if let Some(t) = tree(&grows) {
                        trees[k] += 1;
                        let next = i.checked_sub(1).map(|j| all[j]).filter(|&(a, _)| a.distance(at) < 0.3);
                        if let (Some(t), Some(Some(n))) = (t, next.map(|(_, g)| tree(&g).flatten())) {
                            same[k][(t == n) as usize] += 1;
                        }
                    } else {
                        assert_eq!(grows, alone[i].1, "{name}: a slot of no tree changed");
                    }
                }
            }
            assert_eq!(trees[0], trees[1], "{name}: as many trees");
            let share = |[other, alike]: [usize; 2]| alike as f32 / (alike + other) as f32;
            let (stood, picked) = (share(same[0]), share(same[1]));
            eprintln!("{name}: {stood:.2} of the trees next to a tree are of its kind in stands, {picked:.2} picked one by one");
            assert!(same[1].iter().sum::<usize>() > 1000 && stood > picked + 0.15, "{name}: {stood} in stands, {picked} one by one");
        }
    }

    /// The land between two spots is of a piece for a stand to reach over (woods.rs `of_a_piece`)
    /// where no water lies between them and no ridge nor valley: on the islands of Örnsköldsvik,
    /// Pittsburgh and the Sundarbans, of pairs of spots on the land half a cell apart, as far as a
    /// stand's middle is from most of its trees, every one whose straight way crosses the water (the
    /// sea's, a lake's or a river's, looked at every 4 m) is parted; every one whose way keeps 40 m
    /// from it and whose land stands nowhere 3 m short of `RIDGE` over both or under both (looked at
    /// every 20 m) is not; every one dry all the way whose land stands 3 m more than that over both
    /// or under both is; and there are many of each but the last, which the islands' low hills
    /// seldom make.
    #[test]
    fn the_land_between_parts_the_stands_at_the_water_and_at_the_ridges() {
        use crate::woods::{of_a_piece, RIDGE};
        let (_, fair, g) = standard();
        let (wet, metres) = (|p: Vec2| crate::world::wet_dist(g, p.x, p.y), |p: Vec2| crate::sites::metres_at(g, p.x, p.y));
        let (mut crossed, mut whole, mut ridged) = (0, 0, 0);
        for name in ["Örnsköldsvik", "Pittsburgh", "Sundarbans"] {
            let w = fair.wilds.iter().find(|w| w.name == name).unwrap();
            for i in 0..6000 {
                let coin = |k: u32| crate::fields::hash3(i, k, 147);
                let a = w.lo + (w.hi - w.lo) * Vec2::new(coin(1), coin(2));
                let b = a + Vec2::from_angle(coin(3) * std::f32::consts::TAU) * 0.5;
                if ![a, b].iter().all(|p| w.covers(p.x, p.y) && crate::sites::on_ground(g, p.x, p.y).is_some()) {
                    continue;
                }
                let along = |step: f32| (0..=(0.5 / step).round() as usize).map(move |k| a.lerp(b, k as f32 * step / 0.5));
                let nearest = along(0.002).map(wet).fold(f32::MAX, f32::min);
                let (ma, mb) = (metres(a), metres(b));
                let over = along(0.01).map(|p| (metres(p) - ma.max(mb)).max(ma.min(mb) - metres(p))).fold(f32::MIN, f32::max);
                let parted = !of_a_piece(g, a, b);
                if nearest < 0.0 {
                    assert!(parted, "{name}: {a} to {b} crosses the water, {nearest}");
                    crossed += 1;
                } else if nearest > 0.02 && over < RIDGE - 3.0 {
                    assert!(!parted, "{name}: {a} to {b}, the land {over} m over or under both, the water {nearest} off");
                    whole += 1;
                } else if over > RIDGE + 3.0 {
                    assert!(parted, "{name}: {a} to {b}, the land {over} m over or under both");
                    ridged += 1;
                }
            }
        }
        eprintln!("{crossed} ways over the water, {whole} of a piece, {ridged} over a ridge or a valley");
        assert!(crossed > 200 && whole > 3000, "{crossed} over the water, {whole} of a piece");
    }

    /// Coalbrookdale and Ouro Preto each grow their own trees by their ground: the oak and the ash
    /// the gorge's woods, the birch among them and the hazel and the holly under them (the woods'
    /// floor's, `Grown::under`), the yew, the juniper and the hawthorn
    /// on the limestone's rock, the alder and the willow by the water; the Atlantic forest Ouro
    /// Preto's valleys, the candeia and the cerrado's trees its stony slopes, the canela-de-ema its
    /// ridges, the ipê among the forest, the macaúba and the jerivá (its palms), the embaúba and the
    /// tree ferns by its streams. What would be fewer than one in twenty of what grows on every
    /// kind of ground is left out (`living::RARE`): Coalbrookdale's aspen and rowan.
    /// Coalbrookdale keeps the roe deer and the fox the year round, having no winter (its otters
    /// too few to a square kilometre, and left out: `living::SCARCE`); Ouro Preto the capybara and
    /// the collared peccary, the rest of the catalogue's animals being of other parts of the world
    /// or of the Amazon's lowland heat.
    /// And their kinds of ground lie one under the other in the ground's texture, each in rows of
    /// its own.
    #[test]
    fn coalbrookdale_and_ouro_preto_grow_their_own_trees_by_their_ground() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, Waters::default());
        let grown = |name: &str| {
            let w = fair.wilds.iter().find(|w| w.name == name).unwrap();
            let Grown { counts, under, sites, thicket, .. } = grown(w, cat, &look, &g);
            let station = cat.places[w.place].station();
            let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), station);
            (counts, under, sites, animals(w, cat, &site, &|x, z| crate::sites::metres_at(&g, x, z), &sites, &cold, &thicket))
        };
        let n = |counts: &[usize], name: &str| counts[cat.plants.iter().position(|p| p.name == name).unwrap()];
        let said = |counts: &[usize]| cat.plants.iter().zip(counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect::<Vec<_>>();
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        let (counts, under, sites, [summer, winter, year]) = grown("Coalbrookdale");
        assert!(year.beasts.is_empty(), "no dry season at Coalbrookdale");
        let s = said(&counts);
        eprintln!("Coalbrookdale: {}; {s:?}", kinds_of_ground(&sites));
        for kind in [Site::Dry, Site::Fresh, Site::Moist, Site::Wet, Site::Shore] {
            assert!(sites[kind.index()] > 0, "no {} ground: {}", kind.name(), kinds_of_ground(&sites));
        }
        let most = n(&counts, "oak").max(n(&counts, "ash"));
        assert!(counts.iter().all(|&c| c <= most), "{s:?}");
        for name in ["oak", "beech", "ash", "birch", "yew", "juniper", "hawthorn", "alder", "willow"] {
            assert!(n(&counts, name) > 0, "no {name}: {s:?}");
        }
        for name in ["hazel", "holly"] {
            assert!(n(&counts, name) == 0 && n(&under, name) > 0, "{name} under the trees alone: {s:?} and under them {:?}", said(&under));
        }
        for name in ["aspen", "rowan", "spruce", "pine", "grey alder", "atlantic forest", "candeia", "olive and holm oak"] {
            assert_eq!(n(&counts, name), 0, "{name}: {s:?}");
        }
        assert!(summer.counts[k("roe deer")] > 0 && summer.counts[k("fox")] > 0 && summer.counts[k("otter")] == 0 && summer.counts[k("moose")] == 0, "{:?}", summer.counts);
        assert!(winter.beasts.is_empty(), "no winter at Coalbrookdale, so no winter's set");
        // (Ouro Preto's dry season, June to August, leaves its animals on their ground: all of
        // them of the whole year's set)
        let (counts, _, sites, [rains, winter, summer]) = grown("Ouro Preto");
        assert!(rains.beasts.is_empty(), "Ouro Preto's animals the same the year round");
        let s = said(&counts);
        eprintln!("Ouro Preto: {}; {s:?}", kinds_of_ground(&sites));
        assert!(counts.iter().all(|&c| c <= n(&counts, "atlantic forest")), "{s:?}");
        for name in ["ipê", "embaúba", "candeia", "cerrado tree", "tree fern", "canela-de-ema", "macaúba and jerivá"] {
            assert!(n(&counts, name) > 0, "no {name}: {s:?}");
        }
        // (the palm of the Old World's warm lands, and the Amazon's trees, whose lowland heat Ouro
        // Preto's highland never has)
        for name in ["oak", "beech", "pequi and pau-terra", "ash", "spruce", "pine", "birch", "rainforest giant", "palm", "matamatá and abiurana", "patauá and bacaba", "açaí", "buriti"] {
            assert_eq!(n(&counts, name), 0, "{name}: {s:?}");
        }
        let ours = [k("capybara"), k("collared peccary")];
        assert!(summer.beasts.iter().all(|b| ours.contains(&b.kind)) && ours.iter().all(|&a| summer.counts[a] > 0), "{:?}", summer.counts);
        assert!(winter.beasts.is_empty(), "no winter at Ouro Preto, and none of its animals keeps other ground in its dry season");
        // the kinds of ground over the map, eight texels to a cell: over each place's land as its
        // ground lies (some rock and dry ground, the shore at its edge, the heights colder than its
        // months), and fresh and no colder elsewhere. Pittsburgh's months were kept at its airport,
        // on the plateau's top as high as its hills: none of its land is colder, and its valleys are
        // warmer. The Sundarbans, a delta's land a metre or two over the tides, has no dry ground,
        // and is colder only where its basins and its moist ground keep the night's cold
        // (`sites::cold_at`). Doñana, the wind's sand, has no rock, and its dry ground is the old
        // dunes' crests, a node or so wide, which the texels' softening brings under a half but in
        // a few spots. (The grid's cold is from the sea's level, as the field's months are kept:
        // less its place's station's, it is how much colder than its months a spot is.)
        let grid = sites_grid(&fair.wilds, cat, &Standing::of(cat, &Look::standard()), &g);
        assert_eq!((grid.w, grid.h), (g.w * crate::sites::PER_CELL, g.h * crate::sites::PER_CELL));
        for w in &fair.wilds {
            let [lo, hi] = w.painted();
            let station = crate::sites::LAPSE * cat.places[w.place].station();
            let (mut dry, mut colder, mut warmer) = (0, 0, 0);
            for j in 0..40 {
                for i in 0..40 {
                    let (x, z) = (lo.x + (hi.x - lo.x) * (i as f32 + 0.5) / 40.0, lo.y + (hi.y - lo.y) * (j as f32 + 0.5) / 40.0);
                    let k = grid.at(x, z);
                    dry += usize::from(k[0] > 0.4);
                    colder += usize::from(k[3] - station > 0.5);
                    warmer += usize::from(k[3] - station < -0.5);
                }
            }
            let up_on_the_hills = w.name == "Pittsburgh";
            let dry_ground = match w.name.as_str() {
                "Sundarbans" => dry == 0,
                "Doñana" => dry > 0,
                _ => dry > 20,
            };
            assert!(dry_ground && if up_on_the_hills { warmer > 20 } else { colder > 20 }, "{}: {dry} dry, {colder} colder, {warmer} warmer of 1600", w.name);
        }
        // the land of biomes fresh and level, at the height its district's months were kept
        let b = &fair.biomes;
        let m = (b.lo + b.hi) * 0.5;
        let (k, level) = (grid.at(m.x, m.y), g.conditions.at(m.x, m.y).map_or(0.0, |(p, _)| crate::sites::LAPSE * p.station()));
        assert!(k[..3] == [0.0; 3] && (k[3] - level).abs() < 1e-3, "the land of biomes is fresh and level ground: {k:?}, its level {level}");
    }

    /// The woods' floor and the open ground over each real place's land (`floors`), read at its
    /// plants' slots as the shader reads them: over each kind of ground each comes to about one
    /// where thirty slots' worth or more of it stand there (fewer stand on a texel or two each, and
    /// read as much of their neighbours' as of their own), so that a flower of either is as many as
    /// before; the woods' floor more under the trees that
    /// make one than in the gaps between them, and the open ground the other way about, on each
    /// kind of ground that has enough of both (the gorge's crests, the forest-steppe's slopes, the
    /// boreal forest's mires); and the mean over the land of biomes, where none is worked out.
    #[test]
    fn the_woods_flowers_are_laid_under_the_trees_and_the_open_grounds_in_the_gaps() {
        use crate::living::{habit, Habit, FLOOR};
        let (_, fair, g) = standard();
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let st = Standing::of(cat, &look);
        let grid = sites_grid(&fair.wilds, cat, &st, g);
        assert_eq!(grid.floors.len(), grid.w * grid.h);
        let mut both = Vec::new();
        for w in &fair.wilds {
            let (site, pan, cold, land) = readers(&cat.places[w.place], g);
            // by the kind of ground and by what stands on the slot, the gaps' grass or nothing, a
            // tree that makes a floor, or a heath or a mangrove, which is neither: how many, and the
            // woods' floor and the open ground read there, summed
            let (mut n, mut read) = ([[0.0f32; 3]; 6], [[[0.0f32; 2]; 3]; 6]);
            each_slot(w, cat, &st, &site, &pan, &cold, &land, |slot| {
                let kind = match slot.grows {
                    Growth::Plant { which, .. } => match habit(cat.plants[which].form) {
                        h if h.floors() => 1,
                        Habit::Open => 0,
                        _ => 2,
                    },
                    _ => 0,
                };
                let [woods, open] = grid.floor_at(slot.at.x, slot.at.y);
                let s = slot.site.index();
                n[s][kind] += 1.0;
                read[s][kind] = [read[s][kind][0] + woods, read[s][kind][1] + open];
            });
            for s in Site::ALL {
                let ([gaps, trees, neither], [in_gaps, under, in_neither]) = (n[s.index()], read[s.index()]);
                let all = gaps + trees + neither;
                if all < 300.0 {
                    continue;
                }
                let mean = |k: usize| (in_gaps[k] + under[k] + in_neither[k]) / all;
                let tell = format!("{} {s:?}: {trees} slots under trees, {gaps} in the gaps, {neither} with a heath or a mangrove; read {:?} and {:?}", w.name, under.map(|v| v / trees), in_gaps.map(|v| v / gaps));
                if trees * FLOOR[s.index()] >= 30.0 {
                    assert!((mean(0) - 1.0).abs() < 0.2, "the woods' floor's mean {}: {tell}", mean(0));
                }
                if gaps + trees * (1.0 - FLOOR[s.index()]) >= 30.0 {
                    assert!((mean(1) - 1.0).abs() < 0.2, "the open ground's mean {}: {tell}", mean(1));
                }
                if trees >= 0.1 * all && gaps >= 0.1 * all {
                    assert!(under[0] / trees > 1.5 * in_gaps[0] / gaps && in_gaps[1] / gaps > 1.1 * under[1] / trees, "{tell}");
                    both.push(format!("{} {s:?}", w.name));
                }
            }
        }
        assert!(both.len() >= 6, "kinds of ground with enough of both: {both:?}");
        let m = (fair.biomes.lo + fair.biomes.hi) * 0.5;
        assert_eq!(grid.floor_at(m.x, m.y), [1.0; 2], "the land of biomes has the mean");
    }

    /// The woods' second layer at a real place (`Slot::under`): with the hazel and the holly said
    /// to be of the woods' floor (`in = "woods"`), Coalbrookdale grows them under its trees that
    /// make a floor and under nothing else, as many on each kind of ground as its trees and the
    /// chances under them say (`Catalogue::under_kept_on`, and as far as its spots' cold leaves
    /// them, `Plant::thinned`), within three times the spread chance gives, and both of them; draws
    /// them as the slots have them (`Grown::under`), a fifth to a third of the way from the trunk
    /// to the next slot (`under_at`); and with no plant of the woods' floor grows none.
    #[test]
    fn coalbrookdale_grows_hazel_and_holly_under_its_trees_where_they_are_of_the_woods_floor() {
        use crate::living::{habit, on_the_woods_floor, STANDARD};
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::read(&on_the_woods_floor(STANDARD, &["hazel", "holly"])).unwrap();
        let w = fair.wilds.iter().find(|w| w.name == "Coalbrookdale").unwrap();
        let place = &cat.places[w.place];
        let (site, pan, cold, land) = readers(place, g);
        let c = place.climate();
        let below = cat.under_kept(&c);
        let (mut under, mut would, mut spread) = ([0.0f32; 6], [0.0f32; 6], [0.0f32; 6]);
        let mut drawn = vec![0usize; cat.plants.len()];
        each_slot(w, &cat, &Standing::of(&cat, &look), &site, &pan, &cold, &land, |slot| {
            let s = slot.site.index();
            let Growth::Plant { which, cold } = slot.grows else {
                assert_eq!(slot.under, None);
                return;
            };
            if habit(cat.plants[which].form).floors() {
                // (each plant of the floor its chance of what those before it left, as far as the
                // spot's cold leaves it)
                let mut left = 1.0;
                let p: f32 = below[s]
                    .iter()
                    .enumerate()
                    .map(|(u, &ch)| {
                        let took = left * ch;
                        left -= took;
                        took * cat.plants[u].thinned(c.warmest, cold)
                    })
                    .sum();
                would[s] += p;
                spread[s] += p * (1.0 - p);
            } else {
                assert_eq!(slot.under, None, "under the {}", cat.plants[which].name);
            }
            if let Some(u) = slot.under {
                assert!(cat.plants[u].grows_in.under(), "{}", cat.plants[u].name);
                under[s] += 1.0;
                drawn[u] += 1;
            }
        });
        for s in Site::ALL {
            let i = s.index();
            assert!((under[i] - would[i]).abs() <= 3.0 * spread[i].sqrt() + 1.0, "{s:?}: {} under the trees, {:.1} would be", under[i], would[i]);
        }
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap();
        assert!(drawn[at("hazel")] > 100 && drawn[at("holly")] > 10, "hazel {}, holly {}", drawn[at("hazel")], drawn[at("holly")]);
        assert_eq!(grown(w, &cat, &look, g).under, drawn);
        let none = Catalogue::read(&on_the_woods_floor(STANDARD, &[])).unwrap();
        each_slot(w, &none, &Standing::of(&none, &look), &site, &pan, &cold, &land, |slot| assert_eq!(slot.under, None));
        for (turn, out) in [(0.0, 0.0), (0.3, 1.0), (0.8, 0.5)] {
            let d = under_at(Vec2::ZERO, turn, out).length() * SLOTS as f32;
            assert!((0.2 - 1e-5..=0.35 + 1e-5).contains(&d), "{d}");
        }
    }

    /// A year of its own for a row (Lexi, 12 December 2026: "then 2, 3, 4, 5, 8, 10 from
    /// Considering"): a stand that keeps its leaves the year round (`living::Plant::keeps`) is
    /// drawn with them among the evergreens and its bare limbs not at all (`draw_plant`), a fern's
    /// green fronds through the winter in place of its dead ones lying flat; one that does not,
    /// and the rest, as they were. At Coalbrookdale, with every shedding row saying half of it
    /// keeps them, about half of its broadleaves' leaves go to the evergreens, every one that
    /// leaves them, and with all, none are left to fall.
    #[test]
    fn a_row_that_keeps_its_leaves_is_drawn_in_leaf_the_year_round() {
        let look = crate::look::Look::standard();
        let pal = &look.palette;
        let stand = Stand::level(Vec3::ZERO, 0.0);
        let one = |form: &str| Plant { form: isostate_gen::flora::Form::named(form).unwrap(), size: 1.0, tint: 0.4, turn: 0.3 };
        let alone = |form: &str| {
            let mut g = isostate_gen::Greenery::default();
            plant(&mut g, &stand, &one(form), pal);
            g
        };
        let drawn = |form: &str, kept: bool| {
            let mut g = isostate_gen::Greenery::default();
            let gold = draw_plant(&mut g, &stand, &one(form), pal, kept);
            (g, gold)
        };
        let fern = alone("wood fern");
        assert!(!fern.leaves.pos.is_empty() && !fern.bare.pos.is_empty());
        let (kept, gold) = drawn("wood fern", true);
        assert!(kept.leaves.pos.is_empty() && kept.bare.pos.is_empty() && gold.pos.is_empty());
        assert_eq!(kept.evergreen.pos.len(), fern.evergreen.pos.len() + fern.leaves.pos.len());
        let (shed, _) = drawn("wood fern", false);
        assert_eq!([shed.evergreen.pos.len(), shed.leaves.pos.len(), shed.bare.pos.len()], [fern.evergreen.pos.len(), fern.leaves.pos.len(), fern.bare.pos.len()]);
        // (a plant's flowers given back apart, kept or not)
        let wattle = alone("wattle");
        let (drawn_wattle, gold) = drawn("wattle", false);
        assert!(drawn_wattle.blossom.pos.is_empty() && gold.pos.len() == wattle.blossom.pos.len() && !gold.pos.is_empty());
        // a place's broadleaves by the share each row says
        let (_, fair, g) = standard();
        let w = fair.wilds.iter().find(|w| w.name == "Coalbrookdale").unwrap();
        let keeping = |share: f32| {
            // (the rows that say their own already, none of which grows at Coalbrookdale, as
            // they say)
            let standard = Catalogue::standard();
            let shedding = standard.plants.iter().filter(|p| p.form.sheds() && p.evergreen == 0.0).map(|p| p.name.as_str());
            let text = if share > 0.0 { crate::living::with_line(crate::living::STANDARD, shedding, &format!("evergreen = {share}")) } else { crate::living::STANDARD.to_string() };
            let green = grown(w, &Catalogue::read(&text).unwrap(), &look, g).model.green;
            [green.evergreen.pos.len(), green.leaves.pos.len(), green.bare.pos.len()]
        };
        let ([e0, l0, b0], [e1, l1, b1], [e2, l2, b2]) = (keeping(0.0), keeping(0.5), keeping(1.0));
        assert!(l0 > 10_000 && b0 > 10_000, "{l0} leaves, {b0} bare");
        assert_eq!(e1 - e0, l0 - l1);
        assert!((0.4..0.6).contains(&(l1 as f32 / l0 as f32)) && (0.4..0.6).contains(&(b1 as f32 / b0 as f32)), "{l1} of {l0} leaves, {b1} of {b0} bare");
        assert!(l2 == 0 && b2 == 0 && e2 == e0 + l0, "{e2} {l2} {b2}");
    }

    #[test]
    fn ornskoldsvik_keeps_its_moose_deer_and_foxes_by_ground_and_season() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = &fair.wilds[0];
        let place = &cat.places[w.place];
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let grown = grown(w, cat, &look, &g);
        let [summer, winter, _] = keep(w, cat, &g, &grown);
        let Grown { sites, thicket, .. } = &grown;
        let km2: f32 = land_km2(sites).iter().sum();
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
        // the moose in the moist ground and the mires in summer, on the dry pine ground in winter
        assert!(on(&summer, "moose", &[Site::Moist, Site::Wet]) > on(&winter, "moose", &[Site::Moist, Site::Wet]) + 0.04);
        assert!(on(&winter, "moose", &[Site::Dry]) > on(&summer, "moose", &[Site::Dry]) + 0.04);
        // and down off the heights in winter, where the snow lies deepest (the land a degree and
        // more colder than the town's months, 150 m and more above it: a tenth of Örnsköldsvik's
        // land): of their chances of a
        // group (their home's, thinned by the snow) the share on the heights in winter well under
        // summer's; and of the groups drawn by those chances, no more up there in winter than in
        // summer (two or three in a season, the heights a tenth of the land: too few to weigh by
        // their share, which a group more or less turns); of 3,600 spots of the land, each's
        // ground, how much colder it is, and whether it is on the heights
        let spots: Vec<(Site, f32, bool)> = (0..3600)
            .filter_map(|t| {
                let (x, z) = (w.lo.x + (w.hi.x - w.lo.x) * ((t % 60) as f32 + 0.5) / 60.0, w.lo.y + (w.hi.y - w.lo.y) * ((t / 60) as f32 + 0.5) / 60.0);
                let s = site(x, z).filter(|_| w.covers(x, z))?;
                Some((s, cold(x, z, s), cold(x, z, Site::Fresh) > 1.0))
            })
            .collect();
        let chance_high = |name: &str, winter: bool| {
            let a = &cat.animals[k(name)];
            let home = cat.homes(place, winter)[k(name)];
            let (mut all, mut up) = (0.0, 0.0);
            for &(s, cold, high) in &spots {
                let chance = home[s.index()] * snow_share(a, winter, cold);
                all += chance;
                if high {
                    up += chance;
                }
            }
            up / all
        };
        let groups_high = |h: &Herd, name: &str| h.beasts.iter().filter(|b| b.kind == k(name) && b.leader.is_none() && cold(b.at.x, b.at.y, Site::Fresh) > 1.0).count();
        for name in ["moose", "roe deer"] {
            let (summer_up, winter_up) = (chance_high(name, false), chance_high(name, true));
            assert!(winter_up < 0.6 * summer_up, "{name}: {winter_up} of its chances on the heights in winter, {summer_up} in summer");
            assert!(groups_high(&winter, name) <= groups_high(&summer, name), "{name}: {} groups on the heights in winter, {} in summer", groups_high(&winter, name), groups_high(&summer, name));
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

    /// Pittsburgh grows its own trees by its ground (Lexi, 7 December 2026: "Add Pittsburgh next"):
    /// the oak and the hickory the most of its hills, the red maple and the black cherry among them,
    /// the tulip tree, the sugar maple, the beech and the hemlock in its hollows, the sycamore, the
    /// silver maple and the black willow along its rivers; none of Europe's, whose climate it is as
    /// much as theirs (living.rs `Realm`). What would be fewer than one in twenty of what grows on
    /// a kind of ground is left out of it (`living::RARE`): the tulip tree and the sugar maple off
    /// the dry ridges, the sycamore off the hollows. It keeps the white-tailed deer, the raccoon and
    /// the red fox the year round, the deer in herds in winter on the sheltered ground; the raccoons
    /// most by the water; the wild turkey's flocks, a tom now and then among the hens (round
    /// 129); the black bear in summer, asleep in its den in winter; no moose (its
    /// summer too hot), nor Europe's roe deer or otter; nor the grey wolf or the puma, whose months
    /// these are, too few to be kept (`living::SCARCE`).
    #[test]
    fn pittsburgh_grows_its_own_trees_and_keeps_its_deer_and_raccoons() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Pittsburgh").expect("Pittsburgh is on the map");
        let place = &cat.places[w.place];
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, sites, thicket, .. } = grown(w, cat, &look, &g);
        let n = |name: &str| counts[cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"))];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Pittsburgh: {}; {said:?}", kinds_of_ground(&sites));
        for kind in [Site::Dry, Site::Fresh, Site::Moist, Site::Wet, Site::Shore] {
            assert!(sites[kind.index()] > 0, "no {} ground: {}", kind.name(), kinds_of_ground(&sites));
        }
        assert!(counts.iter().all(|&c| c <= n("oak and hickory")), "{said:?}");
        for name in ["tulip tree", "sycamore and cottonwood", "sugar maple and beech", "hemlock", "red maple and black cherry", "silver maple and box-elder", "black willow"] {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !crate::living::lives_at(&p.realms, &p.regions, place.realm, place.region)) {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        // the rare left out of a kind of ground, and not of the others
        let kept = |name: &str, s: Site| cat.common_plants(&place.climate(), s)[cat.plants.iter().position(|p| p.name == name).unwrap()];
        assert!(!kept("tulip tree", Site::Dry) && !kept("sugar maple and beech", Site::Dry) && !kept("sycamore and cottonwood", Site::Moist));
        assert!(kept("tulip tree", Site::Moist) && kept("sugar maple and beech", Site::Fresh) && kept("sycamore and cottonwood", Site::Shore));
        // the animals: the deer, the raccoon, the fox and the turkey, as many as their densities
        // and the land say, give or take what of the land is less their home
        let [summer, winter, _] = animals(w, cat, &site, &|x, z| crate::sites::metres_at(&g, x, z), &sites, &cold, &thicket);
        let km2: f32 = land_km2(&sites).iter().sum();
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        eprintln!("Pittsburgh: summer {}, winter {} on {km2:.0} km²", herd(&summer), herd(&winter));
        assert!(place.has_winter(), "December to February under 2 °C");
        for h in [&summer, &winter] {
            for name in ["white-tailed deer", "raccoon", "fox", "wild turkey"] {
                let a = &cat.animals[k(name)];
                let full = a.density * km2 / a.drawn;
                let n = h.counts[k(name)] as f32;
                assert!(n > 0.25 * full && n < 1.1 * full, "{name}: {n} drawn, {full} at most: {}", herd(h));
            }
            for name in ["moose", "roe deer", "otter", "capybara", "grey wolf", "puma", "brown bear"] {
                assert_eq!(h.counts[k(name)], 0, "{name}: {}", herd(h));
            }
            assert!(h.beasts.iter().all(|b| site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round())));
            // only the bucks carry antlers, alone in summer; in winter they are shed; and the
            // turkey's toms, the year round
            assert!(h.beasts.iter().all(|b| !b.male || (b.kind == k("white-tailed deer") && !b.winter && b.leader.is_none()) || b.kind == k("wild turkey")));
        }
        assert!(summer.beasts.iter().any(|b| b.male), "bucks in summer");
        // the black bear of its woods, 1750's as now, in summer; in its den in winter
        let bear = &cat.animals[k("black bear")];
        let n = summer.counts[k("black bear")] as f32;
        assert!(n > 0.25 * bear.density * km2 / bear.drawn && n < 1.1 * bear.density * km2 / bear.drawn, "{n} black bears: {}", herd(&summer));
        assert_eq!(winter.counts[k("black bear")], 0);
        // the raccoons most by the water and in the hollows, the deer over all the land
        let on = |h: &Herd, name: &str, kinds: &[Site]| {
            let mine: Vec<Vec2> = h.beasts.iter().filter(|b| b.kind == k(name)).map(|b| b.at).collect();
            mine.iter().filter(|p| site(p.x, p.y).is_some_and(|s| kinds.contains(&s))).count() as f32 / mine.len() as f32
        };
        let watery = [Site::Moist, Site::Wet, Site::Shore];
        let land_watery = watery.iter().map(|s| sites[s.index()]).sum::<usize>() as f32 / sites.iter().sum::<usize>() as f32;
        assert!(on(&summer, "raccoon", &watery) > 1.5 * land_watery, "{} of the raccoons on {land_watery} of the land", on(&summer, "raccoon", &watery));
        // in summer the does with their fawns, in winter in herds
        let deer = |h: &Herd| h.beasts.iter().filter(|b| b.kind == k("white-tailed deer")).count();
        let followers = |h: &Herd| h.beasts.iter().filter(|b| b.kind == k("white-tailed deer") && b.leader.is_some()).count();
        assert!(summer.beasts.iter().any(|b| b.kind == k("white-tailed deer") && b.size < 0.85), "fawns in summer");
        assert!(followers(&winter) * 2 > deer(&winter), "{} of {} in herds in winter", followers(&winter), deer(&winter));
    }

    /// The Sundarbans grows its mangroves by its ground (Lexi, 7 December 2026: "go for 2 and 7 from
    /// list one"): a delta's land, no rock and no dry ground on it, its islands' tidal basins the
    /// most of it and the channels' banks the rest; and on it the mangroves only, the salt in all
    /// its ground keeping off the palm and the acacia that its months would grow
    /// (`living::Habit::Mangrove`). The gewa and the sundari the most, the goran in the basins and
    /// on the higher ground, the keora and the baen on the new mud of the shore, the golpata by the
    /// creeks, the hental on the higher ground, the passur and the kankra along the channels. What
    /// would be fewer than one in twenty of what grows on a kind of ground is left out of it
    /// (`living::RARE`): the keora and the golpata off the basins, the baen and the hental off the
    /// moist ground. It keeps the chital in herds with their stags and fawns, the wild boar's
    /// sounders and its lone boars, the rhesus macaque's troops, the fishing cat, the water monitor,
    /// the otter and the red junglefowl, a cock among his hens (round 129), the year round, having
    /// no winter; the tiger, three to every hundred square
    /// kilometres, is too few to set down (`living::SCARCE`); and none of another realm's.
    #[test]
    fn the_sundarbans_grows_its_mangroves_and_keeps_its_deer_and_monkeys() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Sundarbans").expect("the Sundarbans is on the map");
        let place = &cat.places[w.place];
        assert!(place.tides && !place.has_winter(), "the tides come up its channels, and it has no winter");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, sites, thinned, thicket, .. } = grown(w, cat, &look, &g);
        let n = |name: &str| counts[cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"))];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Sundarbans: {}; {said:?}", kinds_of_ground(&sites));
        // the ground: a delta's, a metre or two over the tides, so no rock and no dry ground; the
        // basins the most of it but not the most part, and the banks of the channels the rest
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        assert!(share(Site::Rock) == 0.0 && share(Site::Dry) < 0.02, "{}", kinds_of_ground(&sites));
        assert!(Site::ALL.iter().all(|&s| share(Site::Wet) >= share(s)) && share(Site::Wet) < 0.55, "{}", kinds_of_ground(&sites));
        for s in [Site::Fresh, Site::Moist, Site::Shore] {
            assert!(share(s) > 0.07, "{}", kinds_of_ground(&sites));
        }
        // the mangroves only, and each of them; the gewa and the sundari the most
        for (p, &c) in cat.plants.iter().zip(&counts) {
            assert!(c == 0 || crate::living::habit(p.form) == crate::living::Habit::Mangrove, "{}: {said:?}", p.name);
        }
        for name in ["sundari", "keora", "passur and kankra", "baen", "gewa", "golpata", "hental", "goran"] {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        let most = n("gewa").max(n("sundari"));
        assert!(counts.iter().all(|&c| c <= most), "{said:?}");
        // the rare left out of a kind of ground, and not of the others
        let kept = |name: &str, s: Site| cat.common_plants(&place.climate(), s)[cat.plants.iter().position(|p| p.name == name).unwrap()];
        assert!(!kept("keora", Site::Wet) && !kept("golpata", Site::Wet) && !kept("baen", Site::Moist) && !kept("hental", Site::Moist));
        assert!(kept("keora", Site::Shore) && kept("golpata", Site::Moist) && kept("baen", Site::Wet) && kept("hental", Site::Fresh));
        // as thickly grown as all of its plants would have it, the share of those left out given
        // to the rest
        as_thickly_grown(cat, place, &sites, counts.iter().sum(), thinned, &said);
        // the animals: as many as their densities and the land say, give or take what of the land
        // is less their home; the tiger too few to set down, but there were every animal kept
        // (no winter in the Sundarbans; its dry season, November to April, leaves its animals on
        // their ground, so that they are all of the whole year's set)
        let [rains, dry, summer] = animals(w, cat, &site, &|x, z| crate::sites::metres_at(&g, x, z), &sites, &cold, &thicket);
        assert!(place.has_dry_season() && rains.beasts.is_empty() && dry.beasts.is_empty(), "the Sundarbans' animals the same the year round");
        let km2: f32 = land_km2(&sites).iter().sum();
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        eprintln!("Sundarbans: the year round {} on {km2:.0} km²", herd(&summer));
        for name in ["chital", "wild boar", "rhesus macaque", "fishing cat", "water monitor", "red junglefowl"] {
            let a = &cat.animals[k(name)];
            let full = a.density * km2 / a.drawn;
            let got = summer.counts[k(name)] as f32;
            assert!(got > 0.25 * full && got < 1.1 * full, "{name}: {got} drawn, {full} at most: {}", herd(&summer));
        }
        assert!(summer.counts[k("otter")] > 0, "{}", herd(&summer));
        for name in ["tiger", "moose", "roe deer", "fox", "capybara", "white-tailed deer", "raccoon"] {
            assert_eq!(summer.counts[k(name)], 0, "{name}: {}", herd(&summer));
        }
        // (the tiger alone: it sits in no tree, and comes to as many with the others or without)
        let tigers = herds(w, cat, &site, &|x, z| crate::sites::metres_at(&g, x, z), &(0..cat.animals.len()).map(|i| i == k("tiger")).collect::<Vec<_>>(), &cold, &thicket);
        assert!(tigers[2].counts[k("tiger")] > 0, "the tigers, were they kept: {}", herd(&tigers[2]));
        assert!(summer.beasts.iter().all(|b| site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round())));
        // the chital's stags among their herds, the boars alone, the junglefowl's cocks, and no
        // other males drawn
        let (chital, boar) = (k("chital"), k("wild boar"));
        assert!(summer.beasts.iter().all(|b| !b.male || (b.kind == chital && b.leader.is_some()) || (b.kind == boar && b.leader.is_none()) || b.kind == k("red junglefowl")));
        let stags = summer.beasts.iter().filter(|b| b.kind == chital && b.male).count();
        let deer = summer.counts[chital];
        assert!(stags * 20 > deer && stags * 4 < deer, "{stags} stags of {deer} chital");
        assert!(summer.beasts.iter().any(|b| b.kind == boar && b.male), "lone boars");
        // the young: the fawns, the piglets and the young macaques among their herds
        for (name, under) in [("chital", 0.85), ("wild boar", 0.7), ("rhesus macaque", 0.9)] {
            assert!(summer.beasts.iter().any(|b| b.kind == k(name) && b.size < under && b.leader.is_some()), "no young {name}");
        }
        // the fishing cats and the monitors most by the water; the chital most away from it
        let on = |name: &str, kinds: &[Site]| {
            let mine: Vec<Vec2> = summer.beasts.iter().filter(|b| b.kind == k(name)).map(|b| b.at).collect();
            mine.iter().filter(|p| site(p.x, p.y).is_some_and(|s| kinds.contains(&s))).count() as f32 / mine.len() as f32
        };
        let watery = [Site::Wet, Site::Shore];
        let land_watery = watery.iter().map(|s| sites[s.index()]).sum::<usize>() as f32 / all as f32;
        for name in ["fishing cat", "water monitor"] {
            assert!(on(name, &watery) > 1.15 * land_watery, "{} of the {name}s on {land_watery} of the land", on(name, &watery));
        }
        assert!(on("chital", &watery) < land_watery, "{} of the chital on {land_watery} of the land", on("chital", &watery));
    }

    /// Ballarat grows its own trees by its ground (Lexi, 7 December 2026: "go for 2 and 7 from list
    /// one"): its gums, the manna gum on the plain and the creek flats, the messmate with the
    /// peppermints on the dry ridges and the cones, the swamp gum and the blackwood by the water,
    /// the wattles among them and the sheoaks on the stony ground; none of another realm's,
    /// whatever its climate would grow (living.rs `Realm`). The wattles' flowers are drawn apart
    /// by how cold the land is, each set shown in its own weeks (`Blossom`): on the plain at the
    /// months' own time, later on the hills and the cones. It keeps the year round, having no
    /// winter, the eastern grey kangaroo in mobs, its bucks among the does and their joeys at foot;
    /// the swamp wallaby, the echidna and the common wombat alone, a wombat now and then with her
    /// young; the rabbit about its warrens; the fox; the brolga and the emu (round 129); and the
    /// koala, each in the fork of a gum of its own (`Roost`), its back against the stem.
    #[test]
    fn ballarat_grows_its_gums_and_keeps_its_kangaroos_and_koalas() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Ballarat").expect("Ballarat is on the map");
        let place = &cat.places[w.place];
        assert!(!place.has_winter(), "none of its months under 2 °C");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, under, sites, thinned, thicket, blossom, .. } = grown(w, cat, &look, &g);
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let n = |name: &str| counts[at(name)];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Ballarat: {}; {said:?}", kinds_of_ground(&sites));
        for kind in [Site::Dry, Site::Fresh, Site::Moist, Site::Wet, Site::Shore] {
            assert!(sites[kind.index()] > 0, "no {} ground: {}", kind.name(), kinds_of_ground(&sites));
        }
        // the plain and the hills' gentle slopes the most of it, the dry ridges and the cones'
        // flanks next
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        assert!(Site::ALL.iter().all(|&s| share(Site::Fresh) >= share(s)) && share(Site::Dry) > 0.1, "{}", kinds_of_ground(&sites));
        // its own trees, each of them, and its ferns, the bracken on the open ground and the hard
        // and shield ferns under the trees (the woods' floor), its reed, bulrushes (round 151) and
        // sedges by the water, and its epacrids, the southern heaths, on the ridges (the
        // hundred-and-thirty-ninth round), and none of another realm's; the manna gum or the
        // messmate the most
        let ours = ["messmate and scentbark", "manna gum and candlebark", "peppermints", "swamp gum and yarra gum", "blackwood", "silver and black wattle", "sheoaks", "southern bracken", "common reed", "bulrushes", "tussock sedges", "epacrids", "flatsedges"];
        for name in ours {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !ours.contains(&p.name.as_str())) {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        let floor: Vec<&str> = cat.plants.iter().zip(&under).filter(|(_, u)| **u > 0).map(|(p, _)| p.name.as_str()).collect();
        assert_eq!(floor, ["hard and shield ferns"], "under the trees");
        let most = n("manna gum and candlebark").max(n("messmate and scentbark"));
        assert!(counts.iter().all(|&c| c <= most), "{said:?}");
        // as thickly grown as all of its plants would have it, the share of those left out given
        // to the rest
        as_thickly_grown(cat, place, &sites, counts.iter().sum(), thinned, &said);
        // the wattles' flowers, the only ones drawn but the reed's plumes, the bulrushes' heads
        // (round 151), the sedges' spikes and the epacrids' (the hundred-and-thirty-ninth round),
        // in sets by the land's coldness, each a half degree apart: some on land no colder than
        // the months, some on the hills and the cones
        let wattle = at("silver and black wattle");
        let marsh = [at("common reed"), at("bulrushes"), at("tussock sedges")];
        let bands: Vec<f32> = blossom.iter().filter(|b| b.plant == wattle).map(|b| b.cold).collect();
        eprintln!("Ballarat: the wattles' flowers in sets {bands:?}");
        assert!(blossom.iter().all(|b| (b.plant == wattle || b.plant == at("epacrids") || marsh.contains(&b.plant)) && !b.mesh.is_empty()), "{bands:?}");
        assert!(bands.windows(2).all(|p| p[1] - p[0] >= BLOSSOM_COLD - 1e-4), "{bands:?}");
        assert!(bands.iter().any(|&b| b <= 0.0) && bands.iter().any(|&b| b >= 1.0), "{bands:?}");
        // a colder set out later: in the first week of August on the plain, but not yet on the
        // cones' flanks; at the end of October the other way about
        let blooms = cat.plants[wattle].blooms.unwrap();
        // (the phase of the year on a day of a month: 0 is the 21st of December)
        let day = |month: usize, d: f32| {
            let before: f32 = [31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0][..month - 1].iter().sum();
            ((10.0 + before + d) / 365.0).rem_euclid(1.0)
        };
        let out = |m: usize, d: f32, cold: f32| place.shows(blooms, day(m, d), cold) >= 0.5;
        let (first, last) = (bands[0], *bands.last().unwrap());
        assert!(out(8, 7.0, first) && !out(8, 7.0, last) && !out(10, 25.0, first) && out(10, 25.0, last), "{bands:?}");
        // the animals: as many as their densities and the land say, give or take what of the land
        // is less their home; none of another realm's
        let [summer, winter, _] = animals(w, cat, &site, &|x, z| crate::sites::metres_at(&g, x, z), &sites, &cold, &thicket);
        assert!(winter.beasts.is_empty(), "no winter at Ballarat, so no winter's set");
        let km2: f32 = land_km2(&sites).iter().sum();
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        eprintln!("Ballarat: the year round {} on {km2:.0} km²", herd(&summer));
        let ours = ["eastern grey kangaroo", "swamp wallaby", "koala", "common wombat", "echidna", "rabbit", "fox", "brolga", "emu"];
        for name in ours {
            let a = &cat.animals[k(name)];
            let full = a.density * km2 / a.drawn;
            let got = summer.counts[k(name)] as f32;
            assert!(got > 0.25 * full && got < 1.1 * full, "{name}: {got} drawn, {full} at most: {}", herd(&summer));
        }
        for (i, a) in cat.animals.iter().enumerate() {
            if !ours.contains(&a.name.as_str()) {
                assert_eq!(summer.counts[i], 0, "{}: {}", a.name, herd(&summer));
            }
        }
        // the koalas each in a gum's fork of its own, its back to the stem, the rest on the ground
        // clear of the trees
        let koala = k("koala");
        let mut used = vec![false; thicket.roosts()];
        for b in &summer.beasts {
            if b.kind != koala {
                assert!(b.perched.is_none() && site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round()), "{}", cat.animals[b.kind].name);
                continue;
            }
            let y = b.perched.expect("a koala sits in a tree");
            let r = (0..thicket.roosts()).find(|&r| (thicket.roost(r).seat(b.form, b.size) - b.at).length() < 1e-4).expect("a koala at a gum's fork");
            assert!(!used[r], "two koalas in one fork");
            used[r] = true;
            let roost = thicket.roost(r);
            assert!(roost.y == y && roost.y > 0.0 && (roost.facing - b.heading).abs() < 1e-5 && b.leader.is_none());
        }
        // the koalas most where the manna gum and the swamp gum are, on the creek flats and by the
        // water, not on the dry ridges
        let on = |name: &str, kinds: &[Site]| {
            let mine: Vec<Vec2> = summer.beasts.iter().filter(|b| b.kind == k(name)).map(|b| b.at).collect();
            mine.iter().filter(|p| site(p.x, p.y).is_some_and(|s| kinds.contains(&s))).count() as f32 / mine.len() as f32
        };
        let flats = [Site::Moist, Site::Shore];
        let land_flats = flats.iter().map(|s| share(*s)).sum::<f32>();
        assert!(on("koala", &flats) > land_flats, "{} of the koalas on {land_flats} of the land", on("koala", &flats));
        assert!(on("eastern grey kangaroo", &[Site::Fresh]) > 0.9 * share(Site::Fresh), "{} of the kangaroos on the fresh ground", on("eastern grey kangaroo", &[Site::Fresh]));
        // the kangaroos in mobs, the bucks among them and the joeys at foot; no other males drawn
        let roo = k("eastern grey kangaroo");
        let roos: Vec<&Beast> = summer.beasts.iter().filter(|b| b.kind == roo).collect();
        let followers = roos.iter().filter(|b| b.leader.is_some()).count();
        let bucks = roos.iter().filter(|b| b.male).count();
        assert!(followers * 3 > roos.len() * 2, "{followers} of {} in mobs", roos.len());
        assert!(bucks * 10 > roos.len() && bucks * 2 < roos.len(), "{bucks} bucks of {}", roos.len());
        assert!(roos.iter().any(|b| b.size < 0.85 && b.leader.is_some()), "no joeys");
        assert!(summer.beasts.iter().all(|b| !b.male || b.kind == roo));
        // the wallabies, the koalas and the echidnas alone
        for name in ["swamp wallaby", "koala", "echidna"] {
            assert!(summer.beasts.iter().filter(|b| b.kind == k(name)).all(|b| b.leader.is_none()), "{name}s not alone");
        }
    }

    /// Cairo grows the Nile's trees on the ground its river waters and the desert's shrubs off it
    /// (Lexi, 7 December 2026: "and Cairo from the second one"). The floodplain, watered the year
    /// round by the river and its canals (`living::DESERT`), is moist ground the most of it,
    /// shore along the river and its islands, and wet in the marsh; the desert beyond its edges is
    /// rock on the scarps of the Mokattam and Tura and in Wadi Degla, dry and fresh on the terraces
    /// and the plateaus' tops. On the watered ground the date palm the most, the sunt and the
    /// tamarisk with it and the safsaf willow by the water; on the desert the saltbush alone, and
    /// none of the valley's trees, which want water its rain does not give; none of another
    /// realm's (the cactus is the Americas'). The dates, the only fruit drawn, ripen in sets by
    /// the land's coldness: from the middle of August on the warmest of the watered ground, by the
    /// shore, a week or two later on the coldest, the marsh's, and none left by November. It
    /// keeps the year round, having no winter, the golden
    /// wolf's families, the Egyptian mongoose on the watered ground, a mother now and then with
    /// her young behind her, the Cape hare most on the desert, and the fox, and the herds'
    /// dromedaries out on the desert the most, their calves among them; none of another realm's,
    /// and neither the rabbit nor the macaque, which want more rain than Cairo's.
    #[test]
    fn cairo_grows_the_nile_s_trees_on_its_watered_ground_and_the_desert_s_shrubs_off_it() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Cairo").expect("Cairo is on the map");
        let place = &cat.places[w.place];
        assert!(place.climate().desert == 1.0 && !place.tides && !place.has_winter(), "the Nile waters its floodplain, and it has no winter");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, sites, thinned, thicket, blossom, .. } = grown(w, cat, &look, &g);
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let n = |name: &str| counts[at(name)];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Cairo: {}; {said:?}", kinds_of_ground(&sites));
        // every kind of ground; the floodplain's watered ground a good part of the land but not
        // the most part of it, its moist ground the most of that; rock on the scarps
        for s in Site::ALL {
            assert!(sites[s.index()] > 0, "no {} ground: {}", s.name(), kinds_of_ground(&sites));
        }
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        let watered = [Site::Moist, Site::Wet, Site::Shore];
        let desert = [Site::Rock, Site::Dry, Site::Fresh];
        let land_watered: f32 = watered.iter().map(|&s| share(s)).sum();
        assert!((0.3..0.55).contains(&land_watered), "{land_watered} of it watered: {}", kinds_of_ground(&sites));
        assert!(share(Site::Moist) > share(Site::Shore) + share(Site::Wet), "{}", kinds_of_ground(&sites));
        assert!(share(Site::Rock) > 0.03, "{}", kinds_of_ground(&sites));
        // the valley's trees and the Nile's reed on the watered ground and the desert's shrubs
        // off it, each of them, and nothing else; the date palm the most of the trees (the
        // shrubs, on the more of the land, are more)
        let ours = ["date palm", "sunt", "tamarisk", "safsaf willow", "saltbush and creosote", "common reed", "flatsedges"];
        for name in ours {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !ours.contains(&p.name.as_str())) {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        assert!(ours[..4].iter().all(|&t| n(t) <= n("date palm")), "{said:?}");
        let c = place.climate();
        for s in Site::ALL {
            let kept = cat.living_kept_on(&c, s);
            let off: &[&str] = if watered.contains(&s) { &["saltbush and creosote"] } else { &ours[..4] };
            for name in off {
                assert_eq!(kept[at(name)], 0.0, "{name} on {} ground", s.name());
            }
        }
        // as thickly grown as all of its plants would have it, the share of those left out given
        // to the rest
        as_thickly_grown(cat, place, &sites, counts.iter().sum(), thinned, &said);
        // the dates, the only fruit drawn (and the reed's plumes), in sets by the land's
        // coldness, each a half degree apart: the shore's warmest, the marsh's coldest
        let palm = at("date palm");
        let bands: Vec<f32> = blossom.iter().filter(|b| b.plant == palm).map(|b| b.cold).collect();
        eprintln!("Cairo: the dates in sets {bands:?}");
        assert!(blossom.iter().all(|b| (b.plant == palm || b.plant == at("common reed")) && !b.mesh.is_empty()), "{bands:?}");
        assert!(bands.windows(2).all(|p| p[1] - p[0] >= BLOSSOM_COLD - 1e-4), "{bands:?}");
        let (first, last) = (bands[0], *bands.last().unwrap());
        assert!(last - first >= 1.0, "{bands:?}");
        // none while the months still warm, to the middle of August; on the warmest land in the
        // third week of August, not yet on the coldest; on all of it in the middle of September;
        // gone from the warmest by the middle of October, not yet from the coldest; and from all of
        // it by the middle of November
        let blooms = cat.plants[palm].blooms.unwrap();
        // (the phase of the year on a day of a month: 0 is the 21st of December)
        let day = |month: usize, d: f32| {
            let before: f32 = [31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0][..month - 1].iter().sum();
            ((10.0 + before + d) / 365.0).rem_euclid(1.0)
        };
        let out = |m: usize, d: f32, cold: f32| place.shows(blooms, day(m, d), cold) >= 0.5;
        for (m, d) in [(6, 15.0), (7, 15.0), (8, 5.0)] {
            assert!(bands.iter().all(|&b| !out(m, d, b)), "dates on {d} {m}: {bands:?}");
        }
        assert!(out(8, 22.0, first) && !out(8, 22.0, last), "{bands:?}");
        assert!(bands.iter().all(|&b| out(9, 15.0, b)), "{bands:?}");
        assert!(!out(10, 15.0, first) && out(10, 15.0, last), "{bands:?}");
        assert!(bands.iter().all(|&b| !out(11, 15.0, b)), "{bands:?}");
        // the animals: as many as their densities and the land say, give or take what of the land
        // is less their home; none of another realm's, nor those that want more rain
        let [summer, winter, _] = animals(w, cat, &site, &|x, z| crate::sites::metres_at(&g, x, z), &sites, &cold, &thicket);
        assert!(winter.beasts.is_empty(), "no winter at Cairo, so no winter's set");
        let km2: f32 = land_km2(&sites).iter().sum();
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        eprintln!("Cairo: the year round {} on {km2:.0} km²", herd(&summer));
        let living = ["golden wolf", "egyptian mongoose", "cape hare", "fox", "dromedary"];
        for name in living {
            let a = &cat.animals[k(name)];
            let full = a.density * km2 / a.drawn;
            let got = summer.counts[k(name)] as f32;
            assert!(got > 0.25 * full && got < 1.1 * full, "{name}: {got} drawn, {full} at most: {}", herd(&summer));
        }
        for (i, a) in cat.animals.iter().enumerate() {
            if !living.contains(&a.name.as_str()) {
                assert_eq!(summer.counts[i], 0, "{}: {}", a.name, herd(&summer));
            }
        }
        // all on the land, clear of the trees, none in a tree, no male drawn apart
        assert!(summer.beasts.iter().all(|b| b.perched.is_none() && !b.male && site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round())));
        // the mongooses on the watered ground, few off it; the hares and the dromedaries most on
        // the desert, more of them than of the land
        let on = |name: &str, kinds: &[Site]| {
            let mine: Vec<Vec2> = summer.beasts.iter().filter(|b| b.kind == k(name)).map(|b| b.at).collect();
            mine.iter().filter(|p| site(p.x, p.y).is_some_and(|s| kinds.contains(&s))).count() as f32 / mine.len() as f32
        };
        assert!(on("egyptian mongoose", &watered) > 0.85, "{} of the mongooses on the watered ground", on("egyptian mongoose", &watered));
        for name in ["cape hare", "dromedary"] {
            assert!(on(name, &desert) > 1.0 - land_watered, "{} of the {name}s on {} of the land, the desert", on(name, &desert), 1.0 - land_watered);
        }
        // the wolves in their families, some; the mongooses' young behind their mothers; the
        // dromedaries in their herds, their calves among them
        let (wolf, mongoose, camel) = (k("golden wolf"), k("egyptian mongoose"), k("dromedary"));
        assert!(summer.beasts.iter().any(|b| b.kind == wolf && b.leader.is_some()), "the wolves all alone");
        assert!(summer.beasts.iter().filter(|b| b.kind == wolf).all(|b| b.size >= 0.85), "no wolf cubs drawn: they keep to the den");
        assert!(summer.beasts.iter().any(|b| b.kind == mongoose && b.size < 0.85 && b.leader.is_some()), "no young mongooses");
        assert!(summer.beasts.iter().any(|b| b.kind == camel && b.size < 0.85), "no dromedary calves");
        for name in ["cape hare", "fox"] {
            assert!(summer.beasts.iter().filter(|b| b.kind == k(name)).all(|b| b.leader.is_none()), "{name}s not alone");
        }
    }

    /// The otters along the water's edge at Örnsköldsvik, Coalbrookdale, the Sundarbans, Doñana,
    /// Hustai and the Tarim, every one drawn, a mother with her cubs or one alone; the capybaras at Ouro Preto and at
    /// Manaus in groups by the water, their young among them; neither at another's place
    /// (Pittsburgh's otter is another animal, Ballarat has none, and the otter does not name the
    /// Sahara and Arabia among its regions, so not Cairo's); none with antlers; and no
    /// second set where the place has neither a winter nor a high water (Manaus's own test looks
    /// at its high water). The otters are so few at Örnsköldsvik and at
    /// Coalbrookdale, one to every sixty square kilometres of their land or so, that they are left
    /// out of both (`living::SCARCE`): they are looked at here as they would be were every animal
    /// kept. The Sundarbans, its land all channels' banks and tidal basins, keeps them; Doñana does
    /// not, its marsh's floor wet ground that keeps few, one to every twelve square kilometres of
    /// its land; nor Hustai, whose Tuul is the sea along its south and east coasts and whose
    /// streams are few, one to every hundred square kilometres of its land or so; nor the Tarim,
    /// whose shores are a narrow strip along its one river.
    #[test]
    fn the_otters_and_the_capybaras_keep_by_the_water() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        for w in &fair.wilds {
            let place = &cat.places[w.place];
            let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
            let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
            let Grown { sites, thicket, .. } = grown(w, cat, &look, &g);
            // as the catalogue has them the otters are too few to set down but in the
            // Sundarbans, and the capybaras are set down at Ouro Preto and at Manaus; where a
            // place has a dry season (Ouro Preto's, the Sundarbans'), both are of the whole
            // year's set, keeping the same ground through it
            // (every animal, the rare ones too, set down once: the otters and the capybaras sit in
            // no tree, and come to as many with the others or without them)
            let dry_season = place.has_dry_season();
            let [first, winter, year] = herds(w, cat, &site, &|x, z| crate::sites::metres_at(&g, x, z), &vec![true; cat.animals.len()], &cold, &thicket);
            let summer = if dry_season { year } else { first };
            let km2 = land_km2(&sites);
            let kept = cat.common_animals(place, &km2);
            let as_is = |name: &str| if kept[k(name)] { summer.counts[k(name)] } else { 0 };
            assert_eq!(as_is("otter") > 0, place.name == "Sundarbans", "{}: {:?}", w.name, summer.counts);
            assert_eq!(as_is("capybara") > 0, ["Ouro Preto", "Manaus"].contains(&place.name.as_str()), "{}: {:?}", w.name, summer.counts);
            // a second set where the place has a winter or a high water, and none where it has
            // neither (a dry season's, of the animals that keep other ground in it, the
            // Serengeti's own test looks at)
            if !dry_season {
                assert_eq!(winter.beasts.is_empty(), !place.has_lean(), "{}", w.name);
            }
            for (h, lean) in [(&summer, false), (&winter, true)] {
                // (a place's high water, where it has no winter: none on the land the water is
                // over, which the count below does not know of; Manaus's own test looks at it)
                let winter = lean && place.has_winter();
                if h.beasts.is_empty() || lean && !winter {
                    continue;
                }
                for name in ["otter", "capybara"] {
                    let a = &cat.animals[k(name)];
                    let mine: Vec<&Beast> = h.beasts.iter().filter(|b| b.kind == k(name)).collect();
                    // as many as its density on each kind of ground says, drawn as it says
                    let home = &cat.homes(place, winter)[k(name)];
                    let (full, spread) = as_many_as(a, place, &km2, home, winter);
                    let kinds: Vec<String> = Site::ALL.into_iter().map(|s| format!("{} {}", s.name(), mine.iter().filter(|b| site(b.at.x, b.at.y) == Some(s)).count())).collect();
                    eprintln!("{} ({}): {name} {} drawn, {full:.1} said; on {kinds:?}; land {}", w.name, if winter { "winter" } else { "summer" }, mine.len(), kinds_of_ground(&sites));
                    // give or take what coming in groups makes of it (`as_many_as`)
                    let n = mine.len() as f32;
                    assert!(within(n, (full, spread)), "{}: {n} {name}s drawn, {full} said, give or take {spread}", w.name);
                    if mine.is_empty() {
                        continue;
                    }
                    // most by the water: on the shore and the wet ground, or a step from it, seven
                    // in ten of them at the least, or all but one of a few (the Tarim's three, were
                    // they kept, two by its river and one out on its floodplain, kilometres broad
                    // and with no brook through it, that the otter's very little of the moist
                    // ground makes more of than elsewhere)
                    let by_water = |p: Vec2| (0..9).any(|t| site(p.x + 0.35 * (t % 3) as f32 - 0.35, p.y + 0.35 * (t / 3) as f32 - 0.35).is_none_or(|s| matches!(s, Site::Shore | Site::Wet)));
                    let near = mine.iter().filter(|b| by_water(b.at)).count();
                    assert!(mine.len() - near <= (3 * mine.len() / 10).max(1), "{}: {near} of {} {name}s by the water", w.name, mine.len());
                    assert!(mine.iter().all(|b| !b.male));
                }
            }
            let count = |name: &str| summer.counts[k(name)];
            match place.name.as_str() {
                // (Doñana's on the marsh's floor, along its caños and its lucios, Hustai's along
                // the Tuul, and the Tarim's along its river, a few, its shores a narrow strip; the
                // capybara the Americas' alone)
                "Örnsköldsvik" | "Coalbrookdale" | "Sundarbans" | "Doñana" | "Hustai" | "Tarim" => {
                    assert!(count("otter") > 0 && count("capybara") == 0, "{}: {:?}", w.name, summer.counts);
                    // every one drawn, alone or a mother and her cubs, the cubs smaller
                    let otters: Vec<&Beast> = summer.beasts.iter().filter(|b| b.kind == k("otter")).collect();
                    assert!(otters.iter().all(|b| b.leader.is_some() == (b.size < 0.85)), "{}: the first grown, the rest cubs", w.name);
                }
                // the otter of its rivers is the North American river otter, another animal
                // (and Ballarat's rivers have none: the rakali, the water rat, is not drawn; East
                // Africa's otters are Africa's own, other animals too; and the otter is not of the
                // Sahara and Arabia, its region, so not of Cairo's Nile)
                // (nor is it of the high Arctic: Svalbard has none, its waters frozen eight months of
                // the year; nor of India's peninsula, its regions the Himalaya's and the Ghats':
                // Tadoba has none)
                "Pittsburgh" | "Ballarat" | "Serengeti" | "Cairo" | "Svalbard" | "Tadoba" => assert!(count("otter") == 0 && count("capybara") == 0, "{}: {:?}", w.name, summer.counts),
                // (Manaus's along the floodplain's banks and in its swamps, fewer where the forest
                // closes over their grass)
                "Manaus" => {
                    assert!(count("capybara") >= 10 && count("otter") == 0, "{}: {:?}", w.name, summer.counts);
                    // in groups, the first of each grown, and young among them, fewer than the grown
                    let capybaras: Vec<&Beast> = summer.beasts.iter().filter(|b| b.kind == k("capybara")).collect();
                    let young = capybaras.iter().filter(|b| b.size < 0.85).count();
                    assert!(young > 0 && young * 2 < capybaras.len(), "{young} young of {}", capybaras.len());
                    assert!(capybaras.iter().filter(|b| b.leader.is_none()).all(|b| b.size >= 0.9));
                    assert!(capybaras.iter().filter(|b| b.leader.is_some()).count() * 2 > capybaras.len());
                }
                // (Ouro Preto's banks seven tenths under their embaúbas, tree ferns and palms, so a
                // group or so where the banks' grass would keep three: Lexi, 8 December 2026, "Add
                // Amazon")
                "Ouro Preto" => {
                    assert!(count("capybara") >= 1 && count("otter") == 0, "{}: {:?}", w.name, summer.counts);
                    let capybaras: Vec<&Beast> = summer.beasts.iter().filter(|b| b.kind == k("capybara")).collect();
                    assert!(capybaras.iter().filter(|b| b.leader.is_none()).all(|b| b.size >= 0.9));
                }
                other => panic!("a real place the test does not know: {other}"),
            }
        }
    }

    /// Manaus on the showcase (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and
    /// Mongolia"): the Amazon where its waters meet, its rivers at their low water (the sea), the
    /// land under their high water the floodplain's and the flooded forest's, wet ground. Every
    /// kind of ground, the terra firme's fresh the most and the floodplain's wet ground a good part
    /// of the rest; its own trees alone, the matamatá the most and the arapari after it; as thickly
    /// grown as all of its plants would have it; none drawn in flower. Each matamatá and arapari
    /// has three seats in its fork, one in each gap of its three limbs. Its animals at the low
    /// water and at the high: the monkeys and the sloth each in a seat of its own, facing out of
    /// it, the rest on the land and clear of the trees; as many as their densities say, give or
    /// take what coming in groups makes of it, but the squirrel monkeys, whose troops of twenty to
    /// forty find seats in the trees drawn near them for two in three of them or so; the squirrel
    /// monkeys most over the floodplain and its banks, the tamarins over the terra firme. At the
    /// high water none on the land under it but those of the trees, which keep to the crowns over
    /// the water; the capybaras gone with their banks, the caimans fewer, out in the water and not
    /// drawn. Its label says which part of the year.
    #[test]
    fn manaus_grows_its_forests_by_the_water_and_keeps_its_monkeys_in_the_trees() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Manaus").expect("Manaus is on the map");
        let place = &cat.places[w.place];
        assert!(place.rises.is_some() && !place.has_winter(), "its river rises over its floodplain, and it has no winter");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let metres = |x: f32, z: f32| crate::sites::metres_at(&g, x, z);
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, under, sites, thinned, thicket, blossom, .. } = grown(w, cat, &look, &g);
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let n = |name: &str| counts[at(name)];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Manaus: {}; {said:?}", kinds_of_ground(&sites));
        // every kind of ground; the terra firme's fresh the most, the floodplain's wet ground a
        // fifth to a third of the land; a little rock, the bluffs' faces
        for s in Site::ALL {
            assert!(sites[s.index()] > 0, "no {} ground: {}", s.name(), kinds_of_ground(&sites));
        }
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        assert!(Site::ALL.iter().all(|&s| share(s) <= share(Site::Fresh)), "{}", kinds_of_ground(&sites));
        assert!((0.15..0.35).contains(&share(Site::Wet)) && share(Site::Rock) < 0.1, "{}", kinds_of_ground(&sites));
        // its own trees, each of them, and the guadua of its banks (round 151), and nothing else;
        // the matamatá the most, the arapari after it
        let ours = ["samaúma", "angelim and piquiá", "buriti", "patauá and bacaba", "açaí", "matamatá and abiurana", "capitari", "arapari and macacarecuia", "jauari", "embaúba", "guadua", "flatsedges"];
        for name in ours {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !ours.contains(&p.name.as_str())) {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        let (matamata, arapari) = (n("matamatá and abiurana"), n("arapari and macacarecuia"));
        assert!(ours.iter().all(|&t| n(t) <= matamata) && ours.iter().filter(|&&t| t != "matamatá and abiurana").all(|&t| n(t) <= arapari), "{said:?}");
        as_thickly_grown(cat, place, &sites, counts.iter().sum(), thinned, &said);
        // under the trees, the Americas' treelets and their heliconias, the treelets the more;
        // the heliconias' flowers the only ones, as they flower in the rains and the dry months
        let floor: Vec<&str> = cat.plants.iter().zip(&under).filter(|(_, u)| **u > 0).map(|(p, _)| p.name.as_str()).collect();
        let (treelets, heliconias) = ("melastomes and wild coffees", "heliconias and arrowroots");
        assert_eq!(floor, [treelets, heliconias], "under the trees");
        assert!(under[at(treelets)] > under[at(heliconias)], "{floor:?}");
        assert!(!blossom.is_empty() && blossom.iter().all(|b| b.plant == at(heliconias) && !b.mesh.is_empty()), "the heliconias' flowers, the only ones");
        // three seats in each matamatá's and each arapari's fork, and none in another tree
        assert_eq!(thicket.roosts(), 3 * (matamata + arapari));
        // the animals at the low water and at the high
        let [low, high, _] = animals(w, cat, &site, &metres, &sites, &cold, &thicket);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).filter(|(_, n)| **n > 0).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        let km2 = land_km2(&sites);
        eprintln!("Manaus: at low water {}, at high water {}, on {:.0} km²", herd(&low), herd(&high), km2.iter().sum::<f32>());
        let kept = ["capybara", "pied tamarin", "red howler", "squirrel monkey", "sloth", "agouti", "collared peccary", "spectacled caiman"];
        for (i, a) in cat.animals.iter().enumerate() {
            assert_eq!(low.counts[i] > 0, kept.contains(&a.name.as_str()), "{}: {}", a.name, herd(&low));
        }
        let high_water = place.high_water();
        for (h, lean) in [(&low, false), (&high, true)] {
            // the monkeys and the sloth each in a seat of its own, its back to the stem and facing
            // out of the gap; the rest on the land, clear of the trees, and at the high water off
            // the land under it
            let mut used = vec![false; thicket.roosts()];
            for b in &h.beasts {
                let a = &cat.animals[b.kind];
                if !a.form.perches() {
                    assert!(b.perched.is_none() && site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round()), "{}", a.name);
                    assert!(!lean || metres(b.at.x, b.at.y) >= high_water, "a {} on the land under the high water", a.name);
                    continue;
                }
                let y = b.perched.unwrap_or_else(|| panic!("a {} in a tree", a.name));
                let r = (0..thicket.roosts()).find(|&r| (thicket.roost(r).seat(b.form, b.size) - b.at).length() < 1e-4).unwrap_or_else(|| panic!("a {} at a fork's seat", a.name));
                assert!(!used[r], "two in one seat");
                used[r] = true;
                let roost = thicket.roost(r);
                assert!(roost.y == y && roost.y > 0.0 && (roost.facing - b.heading).abs() < 1e-5, "{}", a.name);
            }
        }
        // as many as their densities and the land say at the low water, give or take what coming
        // in groups makes of it (as `the_otters_and_the_capybaras_keep_by_the_water` has it); the
        // animals of the trees, but the squirrel monkeys, nearly all seated
        let homes = cat.homes(place, false);
        for name in kept {
            let (i, a) = (k(name), &cat.animals[k(name)]);
            let (full, spread) = as_many_as(a, place, &km2, &homes[i], false);
            let got = low.counts[i] as f32;
            eprintln!("  {name}: {got} drawn at low water, {full:.1} said, give or take {spread:.1}; {} at high water", high.counts[i]);
            assert!(within(got, (full, spread)), "{name}: {got} drawn, {full} said, give or take {spread}");
            if a.form.perches() {
                let most = if name == "squirrel monkey" { 0.6 } else { 0.75 };
                assert!(got > most * full, "{name}: {got} seated of {full}");
            }
        }
        // the squirrel monkeys most over the floodplain and its banks (0.60 of them with the
        // rainforest's floor of the woods' floor's, 0.595 of the shade's, its banks' woods a
        // little thinner: round 144), the tamarins over the terra firme; and at the high water
        // some over the water, in the flooded forest's crowns
        let over = |h: &Herd, name: &str, kinds: &[Site]| {
            let mine: Vec<Vec2> = h.beasts.iter().filter(|b| b.kind == k(name)).map(|b| b.at).collect();
            mine.iter().filter(|p| site(p.x, p.y).is_some_and(|s| kinds.contains(&s))).count() as f32 / mine.len() as f32
        };
        let floodplain = [Site::Moist, Site::Wet, Site::Shore];
        assert!(over(&low, "squirrel monkey", &floodplain) > 0.55, "{} of the squirrel monkeys over the floodplain", over(&low, "squirrel monkey", &floodplain));
        assert!(over(&low, "pied tamarin", &[Site::Dry, Site::Fresh, Site::Moist]) > 0.7, "{} of the tamarins over the terra firme", over(&low, "pied tamarin", &[Site::Dry, Site::Fresh, Site::Moist]));
        assert!(high.beasts.iter().any(|b| b.perched.is_some() && metres(b.at.x, b.at.y) < high_water), "none in the crowns over the high water");
        // the capybaras gone at the high water with their banks, the caimans fewer, out in the
        // water and not drawn; the animals of the trees as many
        assert!(high.counts[k("capybara")] * 5 < low.counts[k("capybara")], "{}", herd(&high));
        assert!(high.counts[k("spectacled caiman")] * 3 < low.counts[k("spectacled caiman")], "{}", herd(&high));
        for name in ["pied tamarin", "red howler", "squirrel monkey", "sloth"] {
            let (l, h) = (low.counts[k(name)] as f32, high.counts[k(name)] as f32);
            assert!(h > 0.75 * l && h < 1.3 * l, "{name}: {l} and {h}");
        }
        // its label: how many at the low water and at the high
        let lives = what_lives(cat, &low.counts, &high.counts, &vec![0; cat.animals.len()], place.seasons());
        eprintln!("{lives:?}");
        assert_eq!(lives[0], "animals, one drawn for 10:");
        for name in kept {
            let line = lives.iter().find(|l| l.starts_with(&format!("{name} "))).unwrap_or_else(|| panic!("no {name}: {lives:?}"));
            assert_eq!(*line, format!("{name} {} at low water, {} at high water", low.counts[k(name)], high.counts[k(name)]));
        }
    }

    /// The Serengeti on the showcase (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia,
    /// and Mongolia"): Seronera and the plains south and south-east of it, its year the rains and
    /// the dry season. Every kind of ground, fresh the most; the high plain's level ground dry
    /// over its hardpan and bare of trees where the hardpan is whole, a good part of the land, the
    /// trees thinning out toward it from the woodland's edge; the kopjes rock, their figs and
    /// candelabra trees on them; the black-cotton flats wet, the whistling thorn's; its own trees
    /// alone, the umbrella thorn the most of the fresh ground's and the fever tree of the banks';
    /// as thickly grown as its plants would have it on the slots the hardpan leaves; its sausage
    /// trees drawn with their fruit. Its animals: in the rains the wildebeest the most of them, on
    /// the plains, and the zebra and the gazelles with them; in the dry season no wildebeest, the
    /// zebra few, the gazelles off the high plain, the buffalo and the elephants by the rivers; the
    /// impala, the giraffe, the warthog, the hippos and the ostriches drawn once for the year,
    /// keeping the same ground through it, and so the crowned crane, the marabou and the kori
    /// bustard; the white stork, Europe's, in the rains only (round 129). As many as their densities and the land say, give or
    /// take what coming in groups makes of it. Its label says which part of the year.
    #[test]
    fn the_serengeti_grows_its_thorn_trees_and_keeps_its_herds_by_the_season() {
        let look = crate::look::Look::standard();
        let (m, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Serengeti").expect("the Serengeti is on the map");
        let place = &cat.places[w.place];
        assert!(place.has_dry_season() && !place.has_winter() && place.hardpan.is_some(), "a dry season, no winter, and a hardpan");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let pan = |x: f32, z: f32| crate::sites::pan_at(&g, x, z, place.waters());
        let metres = |x: f32, z: f32| crate::sites::metres_at(&g, x, z);
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, sites, thinned, bare, thicket, blossom, .. } = grown(w, cat, &look, &g);
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let n = |name: &str| counts[at(name)];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Serengeti: {}; {said:?}; bare {bare:?}", kinds_of_ground(&sites));
        // every kind of ground, fresh the most
        for s in Site::ALL {
            assert!(sites[s.index()] > 0, "no {} ground: {}", s.name(), kinds_of_ground(&sites));
        }
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        assert!(Site::ALL.iter().all(|&s| share(s) <= share(Site::Fresh)), "{}", kinds_of_ground(&sites));
        // the high plain over its hardpan: of the spots of the land a quarter of a cell apart, those
        // on the hardpan whole dry or rock, never fresh, a good part of the land, and on the high
        // plain all but a few; and the trees of the level ground, dry and fresh, thinning out over
        // it by the hardpan at their own spots: off it as many as their ground grows, over its edge
        // fewer, and where it is whole next to none (the kopjes' rock and the shores grow theirs)
        let c = place.climate();
        let letter = |x: f32, z: f32| m.get((x * 4.0).floor() as isize, (z * 4.0).floor() as isize);
        let (mut whole, mut land, mut fresh_on_it, mut off_the_plain) = (0, 0, 0, 0);
        // (off the hardpan, over its edge, on it whole: the trees the spots there would grow without
        // it, `SLOTS` a side to a cell and sixteen spots, and those on them)
        let band = |p: f32| if p < 0.05 { 0 } else if p < 0.95 { 1 } else { 2 };
        let cover: [f32; 6] = Site::ALL.map(|s| cat.shares_on(&c, s).iter().sum::<f32>());
        let (mut would, mut grew) = ([0.0f32; 3], [0usize; 3]);
        for j in 0..((w.hi.y - w.lo.y) * 4.0) as usize {
            for i in 0..((w.hi.x - w.lo.x) * 4.0) as usize {
                let (x, z) = (w.lo.x + (i as f32 + 0.5) / 4.0, w.lo.y + (j as f32 + 0.5) / 4.0);
                let Some(s) = site(x, z).filter(|_| w.covers(x, z)) else { continue };
                land += 1;
                let p = pan(x, z);
                if p >= 0.95 {
                    whole += 1;
                    fresh_on_it += (s == Site::Fresh) as usize;
                    off_the_plain += !matches!(letter(x, z), 'e' | 'k') as usize;
                }
                if matches!(s, Site::Fresh | Site::Dry) {
                    would[band(p)] += cover[s.index()] * (SLOTS * SLOTS) as f32 / 16.0;
                }
            }
        }
        for t in thicket.stands().filter(|t| w.covers(t.x, t.y)) {
            if let Some(Site::Fresh | Site::Dry) = site(t.x, t.y) {
                grew[band(pan(t.x, t.y))] += 1;
            }
        }
        let thinning: [f32; 3] = std::array::from_fn(|b| grew[b] as f32 / would[b].max(1.0));
        eprintln!("  on the hardpan whole {whole} of {land} spots, {off_the_plain} of them off the high plain; of the trees the level ground would grow, off the hardpan, over its edge and on it whole, {thinning:?} ({grew:?})");
        assert!(fresh_on_it == 0, "{fresh_on_it} fresh spots on the hardpan");
        assert!((0.1..0.3).contains(&(whole as f32 / land as f32)), "{whole} of {land} spots on the hardpan whole");
        assert!(off_the_plain * 50 < whole, "{off_the_plain} of the {whole} spots on the hardpan whole off the high plain");
        assert!(thinning[0] > 0.85 && (0.2..0.8).contains(&thinning[1]) && thinning[2] < 0.1, "the trees thinning over the hardpan: {thinning:?}");
        // its own trees alone, each of them; the umbrella thorn the most of the fresh ground's, the
        // fever tree the most of the banks', the whistling thorn of the black-cotton flats
        let ours = ["sycamore fig", "rock figs", "fever tree", "sausage tree", "umbrella thorn", "splendid and red thorn", "candelabra tree", "desert date", "wild date palm", "corkwood", "gum arabic and hook thorn", "whistling thorn", "flatsedges"];
        for name in ours {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !ours.contains(&p.name.as_str())) {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        let most_on = |s: Site| most_of(cat, &cat.living_kept_on(&c, s));
        assert_eq!((most_on(Site::Fresh).as_str(), most_on(Site::Shore).as_str(), most_on(Site::Wet).as_str()), ("umbrella thorn", "fever tree", "whistling thorn"));
        let grown: [usize; 6] = std::array::from_fn(|k| sites[k] - bare[k]);
        as_thickly_grown(cat, place, &grown, counts.iter().sum(), thinned, &said);
        // the sausage trees with their fruit, and nothing else so drawn
        assert!(!blossom.is_empty() && blossom.iter().all(|b| b.plant == at("sausage tree")));
        // the animals in the rains, in the dry season, and the year round
        let [rains, dry, year] = animals(w, cat, &site, &metres, &sites, &cold, &thicket);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name}"));
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).filter(|(_, n)| **n > 0).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        let km2 = land_km2(&sites);
        eprintln!("Serengeti: in the rains {}, in the dry season {}, the year round {}, on {:.0} km² ({km2:?})", herd(&rains), herd(&dry), herd(&year), km2.iter().sum::<f32>());
        // its fourteen and its four big birds and nothing else: those that keep other ground in
        // the dry season in the rains' set and the dry season's (but the wildebeest and the
        // stork, gone in it), the rest in the year's alone
        let movers = ["wildebeest", "plains zebra", "thomson's gazelle", "african buffalo", "african elephant", "lion", "spotted hyena", "golden wolf", "white stork"];
        let stayers = ["cape hare", "impala", "masai giraffe", "warthog", "hippopotamus", "ostrich", "grey crowned crane", "marabou", "kori bustard"];
        for (i, a) in cat.animals.iter().enumerate() {
            let (moves, stays) = (movers.iter().any(|n| k(n) == i), stayers.iter().any(|n| k(n) == i));
            let want = (moves, moves && !["wildebeest", "white stork"].contains(&a.name.as_str()), stays);
            assert_eq!((rains.counts[i] > 0, dry.counts[i] > 0, year.counts[i] > 0), want, "{}: in the rains {}, in the dry season {}, the year round {}", a.name, herd(&rains), herd(&dry), herd(&year));
        }
        // each as many as its density and the land say in each part of the year it is drawn for,
        // give or take what coming in groups makes of it (as `the_otters_and_the_capybaras_keep_by_the_water`
        // has it)
        let (in_rains, in_dry) = (cat.homes(place, false), cat.homes(place, true));
        for name in movers.iter().chain(&stayers) {
            let (i, a) = (k(name), &cat.animals[k(name)]);
            let sets = if movers.contains(name) { vec![(&rains, &in_rains[i], "in the rains"), (&dry, &in_dry[i], "in the dry season")] } else { vec![(&year, &in_rains[i], "the year round")] };
            for (h, homes, when) in sets {
                let (full, spread) = as_many_as(a, place, &km2, homes, false);
                let got = h.counts[i] as f32;
                eprintln!("  {name} {when}: {got} drawn, {full:.1} said, give or take {spread:.1}");
                assert!(within(got, (full, spread)), "{name} {when}: {got} drawn, {full} said, give or take {spread}");
            }
        }
        // in the rains the wildebeest the most of them, and most of them on the high plain's
        // short grass; in the dry season the zebras a tenth as many, the gazelles off the short
        // grass, and the buffalo by the water
        let on = |h: &Herd, name: &str, kinds: &[Site]| {
            let theirs: Vec<Vec2> = h.beasts.iter().filter(|b| b.kind == k(name)).map(|b| b.at).collect();
            theirs.iter().filter(|p| site(p.x, p.y).is_some_and(|s| kinds.contains(&s))).count() as f32 / theirs.len().max(1) as f32
        };
        assert!(rains.counts.iter().all(|&n| n <= rains.counts[k("wildebeest")]), "{}", herd(&rains));
        assert!(on(&rains, "wildebeest", &[Site::Dry]) > 0.5, "{} of the wildebeest on dry ground", on(&rains, "wildebeest", &[Site::Dry]));
        assert!(dry.counts[k("plains zebra")] * 5 < rains.counts[k("plains zebra")], "{} {}", herd(&rains), herd(&dry));
        let (gazelles_then, gazelles_now) = (on(&rains, "thomson's gazelle", &[Site::Dry]), on(&dry, "thomson's gazelle", &[Site::Dry]));
        assert!(gazelles_now < 0.5 * gazelles_then, "{gazelles_then} of the gazelles on dry ground in the rains, {gazelles_now} in the dry season");
        let water = [Site::Moist, Site::Wet, Site::Shore];
        // the buffalo to the water in the dry season, a herd about its first beast (`herds`), so
        // the most of it and not the whole of it on the water's ground
        let (buffalo_then, buffalo_now) = (on(&rains, "african buffalo", &water), on(&dry, "african buffalo", &water));
        assert!(buffalo_now > 0.6 && buffalo_now > 2.0 * buffalo_then, "{buffalo_then} and {buffalo_now} of the buffalo by the water");
        // its label: those that move in the rains and in the dry season, the rest the year round,
        // and the plains' four that live in their hundreds of thousands one drawn for a hundred
        let lives = what_lives(cat, &rains.counts, &dry.counts, &year.counts, place.seasons());
        eprintln!("{lives:?}");
        assert_eq!(lives[0], "animals, one drawn for 10:");
        assert_eq!(lives.len(), 1 + movers.len() + stayers.len(), "{lives:?}");
        for name in movers.iter().chain(&stayers) {
            let i = k(name);
            let when = if movers.contains(name) { format!("{} in the rains, {} in the dry season", rains.counts[i], dry.counts[i]) } else { format!("{} the year round", year.counts[i]) };
            let drawn = if ["wildebeest", "plains zebra", "thomson's gazelle", "impala"].contains(name) { ", one drawn for 100" } else { "" };
            assert!(lives.contains(&format!("{name} {when}{drawn}")), "{name}: {lives:?}");
        }
    }

    /// Doñana on the showcase (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and
    /// Mongolia"): the Guadalquivir's last marsh and the sands between it and the Atlantic, its year
    /// the low water and the high, no winter and no dry season of the rains' kind. No rock, the
    /// sands all; the fresh ground the most of it, the marsh's wet floor a third of it and more, the
    /// old dunes' crests dry; its own plants alone, the stone pine the most of them and of the fresh
    /// ground, the halimium the dry crests', the heath and gorse the hollows'; as thickly grown as
    /// its plants would have it; none drawn in flower (the halimium's yellow is the ground's,
    /// `Place::bloom`). Its nine animals on the land at the low water and at the high, none on the
    /// marsh's floor under the high water; the deer and the boar out on the marsh's grazing at the
    /// low water and back on the sands at the high, the lynx in the scrub at both; as many as their
    /// densities and the land say at the low water, give or take what coming in groups makes of it;
    /// and the white stork, the great bustard and the pheasant with them (round 129), the stork
    /// nesting at the high water. Its label says how many at the low water and at the high. (Its hare is the Iberian hare's
    /// row since the stand-ins' round, drawn as the Cape hare, which the regions keep to Africa
    /// and Arabia.)
    #[test]
    fn donana_grows_its_pines_and_scrub_on_the_sands_and_keeps_its_deer_by_the_marsh_s_water() {
        let look = crate::look::Look::standard();
        let (_, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Doñana").expect("Doñana is on the map");
        let place = &cat.places[w.place];
        let c = place.climate();
        assert!(place.rises.is_some() && !place.has_winter() && !place.has_dry_season() && c.sand, "the marsh's water rises over its floor, no winter, no dry season, and on the sand");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let metres = |x: f32, z: f32| crate::sites::metres_at(&g, x, z);
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, sites, thinned, thicket, blossom, .. } = grown(w, cat, &look, &g);
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let n = |name: &str| counts[at(name)];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Doñana: {}; {said:?}", kinds_of_ground(&sites));
        // no rock, every other kind of ground; the fresh and the wet the most, the wet a third of
        // the land or more (the marsh is the largest of Doñana's lands), the dry the old dunes'
        // crests, a tenth or so
        assert_eq!(sites[Site::Rock.index()], 0, "{}", kinds_of_ground(&sites));
        for s in Site::ALL.into_iter().filter(|&s| s != Site::Rock) {
            assert!(sites[s.index()] > 0, "no {} ground: {}", s.name(), kinds_of_ground(&sites));
        }
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        assert!(Site::ALL.iter().filter(|&&s| s != Site::Fresh && s != Site::Wet).all(|&s| share(s) < share(Site::Fresh).min(share(Site::Wet))), "{}", kinds_of_ground(&sites));
        assert!((0.3..0.45).contains(&share(Site::Wet)) && (0.05..0.15).contains(&share(Site::Dry)), "{}", kinds_of_ground(&sites));
        // its own plants, each of them, and nothing else; the stone pine the most, the halimium
        // after it; the pine the most of the fresh ground's, the halimium of the dry's, the heath
        // and gorse of the moist's, and the tamarisk, the reed, the cattails (round 151), the
        // sedges and the glasswort alone the wet's; and a few joint-firs on the dry sands (the
        // hundred-and-thirty-ninth round)
        let ours = ["mediterranean pine", "halimium and rosemary", "lentisk", "heath and gorse", "phoenician juniper", "olive and holm oak", "cork oak", "african tamarisk", "common reed", "cattails", "tussock sedges", "glasswort", "Mediterranean joint-firs", "flatsedges"];
        for name in ours {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !ours.contains(&p.name.as_str())) {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        let (pine, halimium) = (n("mediterranean pine"), n("halimium and rosemary"));
        assert!(ours.iter().all(|&t| n(t) <= pine) && ours.iter().filter(|&&t| t != "mediterranean pine").all(|&t| n(t) <= halimium), "{said:?}");
        // (of the slots: each takes the first plant whose chance it falls under, `shares_on`)
        let most_on = |s: Site| most_of(cat, &cat.shares_on(&c, s));
        assert_eq!(
            [Site::Dry, Site::Fresh, Site::Moist].map(most_on),
            ["halimium and rosemary", "mediterranean pine", "heath and gorse"].map(String::from)
        );
        // (and the cattails with the reed since round 151, their heads among the drawn flowers,
        // and the flatsedges since round 163)
        let marsh = ["african tamarisk", "common reed", "cattails", "tussock sedges", "glasswort", "flatsedges"].map(at);
        assert!(cat.shares_on(&c, Site::Wet).iter().enumerate().all(|(i, &v)| v == 0.0 || marsh.contains(&i)), "the tamarisk, the reed, the cattails, the sedges, the glasswort and the flatsedges alone on the marsh's floor");
        as_thickly_grown(cat, place, &sites, counts.iter().sum(), thinned, &said);
        assert!(blossom.iter().all(|b| [at("common reed"), at("cattails"), at("tussock sedges"), at("Mediterranean joint-firs")].contains(&b.plant)), "none drawn in flower but the reed's plumes, the cattails' heads, the sedges' spikes and the joint-firs' cones");
        assert_eq!(thicket.roosts(), 0, "none to sit in");
        // the animals at the low water and at the high, and the cranes of its coldest months
        let [low, high, year] = animals(w, cat, &site, &metres, &sites, &cold, &thicket);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name}"));
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).filter(|(_, n)| **n > 0).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        let km2 = land_km2(&sites);
        eprintln!("Doñana: at low water {}, at high water {}, on {:.0} km² ({km2:?})", herd(&low), herd(&high), km2.iter().sum::<f32>());
        let kept = ["fox", "rabbit", "egyptian mongoose", "red deer", "fallow deer", "wild boar", "iberian lynx", "badger", "iberian hare", "white stork", "great bustard", "pheasant"];
        for (i, a) in cat.animals.iter().enumerate() {
            let here = kept.iter().any(|n| k(n) == i);
            assert_eq!((low.counts[i] > 0, high.counts[i] > 0), (here, here), "{}: at low water {}, at high water {}", a.name, herd(&low), herd(&high));
        }
        // the common crane in the whole year's set alone (`living::Animal::visits`: Considering
        // 2), shown in its coldest months and not in its summer, on the land the high water does
        // not reach, clear of the plants; each group's first before the rest of it
        let high_water = place.high_water();
        let crane = cat.animals.iter().position(|a| a.name == "common crane" && a.visits).expect("the crane's winter");
        assert!(year.counts[crane] > 0 && year.beasts.iter().all(|b| b.kind == crane), "{}", herd(&year));
        assert!(year.beasts.iter().all(|b| metres(b.at.x, b.at.y) >= high_water && thicket.clear(b.at, b.round())));
        let n = year.beasts.len();
        let [rest, visiting] = visitors_apart(cat, year.beasts);
        assert!(rest.is_empty() && visiting.len() == n);
        assert!(visiting.iter().enumerate().all(|(i, b)| b.leader.is_none_or(|l| l < i && visiting[l].leader.is_none())));
        assert!(place.coldest_at(0.05) && !place.coldest_at(0.5));
        // each on the land, clear of the plants, and at the high water off the land under it
        for (h, lean) in [(&low, false), (&high, true)] {
            for b in &h.beasts {
                let a = &cat.animals[b.kind];
                assert!(b.perched.is_none() && site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round()), "{}", a.name);
                assert!(!lean || metres(b.at.x, b.at.y) >= high_water, "a {} on the land under the high water", a.name);
            }
        }
        // as many as their densities and the land say at the low water, give or take what coming
        // in groups makes of it (as `the_otters_and_the_capybaras_keep_by_the_water` has it)
        let homes = cat.homes(place, false);
        for name in kept {
            let (i, a) = (k(name), &cat.animals[k(name)]);
            let (full, spread) = as_many_as(a, place, &km2, &homes[i], false);
            let got = low.counts[i] as f32;
            eprintln!("  {name}: {got} drawn at low water, {full:.1} said, give or take {spread:.1}; {} at high water", high.counts[i]);
            assert!(within(got, (full, spread)), "{name}: {got} drawn, {full} said, give or take {spread}");
        }
        // the red deer, the fallow deer and the boar out on the marsh's grazing at the low water
        // and back on the sands at the high; the lynx in the scrub, the fresh and the moist ground,
        // at both
        let on = |h: &Herd, name: &str, kinds: &[Site]| {
            let theirs: Vec<Vec2> = h.beasts.iter().filter(|b| b.kind == k(name)).map(|b| b.at).collect();
            theirs.iter().filter(|p| site(p.x, p.y).is_some_and(|s| kinds.contains(&s))).count() as f32 / theirs.len().max(1) as f32
        };
        for name in ["red deer", "fallow deer", "wild boar"] {
            let (then, now) = (on(&low, name, &[Site::Wet]), on(&high, name, &[Site::Wet]));
            assert!(then > 0.1 && then > 2.0 * now, "{name}: {then} on the marsh's floor at the low water, {now} at the high");
            let (then, now) = (on(&low, name, &[Site::Dry, Site::Fresh]), on(&high, name, &[Site::Dry, Site::Fresh]));
            assert!(now > then, "{name}: {then} on the sands at the low water, {now} at the high");
        }
        for h in [&low, &high] {
            let scrub = on(h, "iberian lynx", &[Site::Fresh, Site::Moist]);
            assert!(scrub > 0.7, "{scrub} of the lynxes in the scrub");
        }
        // in their winter coats at the high water, which comes in its winter months, and in their
        // summer ones at the low, the stags and the bucks with their antlers at both (it has no
        // winter to shed them in); its young at both
        assert!(high.beasts.iter().all(|b| b.winter) && low.beasts.iter().all(|b| !b.winter));
        for name in ["red deer", "fallow deer"] {
            for h in [&low, &high] {
                assert!(h.beasts.iter().any(|b| b.kind == k(name) && b.male), "no {name} stag or buck");
                assert!(h.beasts.iter().any(|b| b.kind == k(name) && b.size < 0.9), "no {name} young");
            }
        }
        // its label: how many at the low water and at the high
        let lives = what_lives(cat, &low.counts, &high.counts, &vec![0; cat.animals.len()], place.seasons());
        eprintln!("{lives:?}");
        assert_eq!(lives[0], "animals, one drawn for 10:");
        assert_eq!(lives.len(), 1 + kept.len(), "{lives:?}");
        for name in kept {
            let i = k(name);
            assert!(lives.contains(&format!("{name} {} at low water, {} at high water", low.counts[i], high.counts[i])), "{name}: {lives:?}");
        }
    }

    /// Hustai on the showcase (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and
    /// Mongolia"): Hustai Nuruu in the forest-steppe, its year a long hard winter and a short
    /// summer, no high water and no dry season of the rains' kind. Its open ground the steppe's,
    /// dry, the most of it by far; the slopes over its ridge's upper heights that face from the
    /// afternoon's sun fresh, the birch woods', a little of it (`sites::shade_of`); the granite's
    /// crags and crests rock; the Tuul's floodplain and the valleys' floors moist, their banks the
    /// shore. Its own plants alone, each of them: the fringed sagewort the most, and the most of the
    /// dry ground's (the eighty-first round), the caragana the most of the rock's and the most of
    /// the rest; the birch the most of the fresh ground's and on no other ground but a
    /// few on the rock; the Siberian willows the shore's, the elm and the poplar among them; as
    /// thickly grown as its plants would have it; the caragana and the sagewort drawn in flower,
    /// the only ones (each in its own weeks, `Place::bloom`). Its
    /// seven animals in summer, and in winter all but the marmots, asleep in their burrows, and the
    /// demoiselle crane in summer only (round 129), and the greylag and the swan goose (round
    /// 143); as
    /// many as their densities and the land say in summer, give or take what coming in groups
    /// makes of it; the takhi in their harems with their foals, the maral's stags with their
    /// antlers in summer and none drawn apart in winter, when they are shed; the gazelle's bucks
    /// with their horns the year round. Its label says how many in summer and in winter.
    #[test]
    fn hustai_grows_its_birch_on_the_shaded_slopes_and_keeps_its_takhi_on_the_steppe() {
        let look = crate::look::Look::standard();
        let (m, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Hustai").expect("Hustai is on the map");
        let place = &cat.places[w.place];
        let c = place.climate();
        assert!(place.has_winter() && !place.has_dry_season() && place.rises.is_none() && place.shaded.is_some(), "a winter, no dry season, no high water, and its shaded slopes");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let metres = |x: f32, z: f32| crate::sites::metres_at(&g, x, z);
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, sites, thinned, thicket, blossom, .. } = grown(w, cat, &look, &g);
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let n = |name: &str| counts[at(name)];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Hustai: {}; {said:?}", kinds_of_ground(&sites));
        // the dry ground the most by far; the fresh a little, the shaded slopes; the rock, the
        // moist and the shore each some (its marsh's wet ground, a patch on the floodplain, too
        // little to count on)
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        assert!(share(Site::Dry) > 0.6 && Site::ALL.iter().filter(|&&s| s != Site::Dry).all(|&s| share(s) < 0.25), "{}", kinds_of_ground(&sites));
        assert!((0.003..0.05).contains(&share(Site::Fresh)), "{}", kinds_of_ground(&sites));
        for s in [Site::Rock, Site::Moist, Site::Shore] {
            assert!(share(s) > 0.005, "{}: {}", s.name(), kinds_of_ground(&sites));
        }
        // the West forest's mark by its birch woods: fresh ground within half a kilometre
        let west = mark(m, "The West forest");
        let near: Vec<Option<Site>> = (0..25).map(|t| site(west.x + 0.0625 * (t % 5) as f32 - 0.125, west.y + 0.0625 * (t / 5) as f32 - 0.125)).collect();
        eprintln!("by the West forest's mark: {near:?}");
        assert!(near.contains(&Some(Site::Fresh)), "{near:?}");
        // its own plants, each of them, the Tuul's reed, cattails (round 151) and sedges and the
        // stony steppe's joint-firs (the hundred-and-thirty-ninth round) among them, and nothing
        // else; the sagewort the most, the caragana the most of the rest
        let ours = ["caragana and spiraea", "asian white birch", "siberian elm", "siberian willows", "laurel poplar", "fringed sagewort", "common reed", "cattails", "tussock sedges", "joint-firs"];
        for name in ours {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !ours.contains(&p.name.as_str())) {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        assert!(counts.iter().all(|&c| c <= n("fringed sagewort")), "{said:?}");
        assert!(counts.iter().all(|&c| c <= n("caragana and spiraea") || c == n("fringed sagewort")), "{said:?}");
        // (of the slots: each takes the first plant whose chance it falls under, `shares_on`)
        let most_on = |s: Site| most_of(cat, &cat.shares_on(&c, s));
        assert_eq!(
            [Site::Rock, Site::Dry, Site::Fresh, Site::Shore].map(most_on),
            ["caragana and spiraea", "fringed sagewort", "asian white birch", "siberian willows"].map(String::from)
        );
        let birch = at("asian white birch");
        for s in Site::ALL {
            assert_eq!(cat.shares_on(&c, s)[birch] > 0.0, matches!(s, Site::Rock | Site::Fresh), "the birch on {}", s.name());
        }
        as_thickly_grown(cat, place, &sites, counts.iter().sum(), thinned, &said);
        let flowering = [at("caragana and spiraea"), at("fringed sagewort")];
        let marsh = [at("common reed"), at("cattails"), at("tussock sedges"), at("joint-firs")];
        assert!(blossom.iter().all(|b| (flowering.contains(&b.plant) || marsh.contains(&b.plant)) && !b.mesh.is_empty()), "the caragana's flowers and the sagewort's, the only ones but the reed's plumes, the cattails' heads (round 151), the sedges' spikes and the joint-firs' cones");
        assert!(flowering.iter().all(|&p| blossom.iter().any(|b| b.plant == p)), "the caragana's flowers and the sagewort's, both");
        assert_eq!(thicket.roosts(), 0, "none to sit in");
        // the animals in summer and in winter
        let [summer, winter, _] = animals(w, cat, &site, &metres, &sites, &cold, &thicket);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name}"));
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).filter(|(_, n)| **n > 0).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        let km2 = land_km2(&sites);
        eprintln!("Hustai: in summer {}, in winter {}, on {:.0} km² ({km2:?})", herd(&summer), herd(&winter), km2.iter().sum::<f32>());
        let kept = ["fox", "takhi", "maral", "tarbagan marmot", "mongolian gazelle", "corsac", "tolai hare", "demoiselle crane", "greylag goose", "swan goose", "black-billed capercaillie", "hazel grouse"];
        for (i, a) in cat.animals.iter().enumerate() {
            let here = kept.iter().any(|n| k(n) == i);
            let awake = here && !["tarbagan marmot", "demoiselle crane", "greylag goose", "swan goose"].contains(&a.name.as_str());
            assert_eq!((summer.counts[i] > 0, winter.counts[i] > 0), (here, awake), "{}: in summer {}, in winter {}", a.name, herd(&summer), herd(&winter));
        }
        for h in [&summer, &winter] {
            for b in &h.beasts {
                assert!(b.perched.is_none() && site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round()), "{}", cat.animals[b.kind].name);
            }
        }
        // as many as their densities and the land say in summer, give or take what coming in
        // groups makes of it (as `the_otters_and_the_capybaras_keep_by_the_water` has it)
        let homes = cat.homes(place, false);
        for name in kept {
            let (i, a) = (k(name), &cat.animals[k(name)]);
            let (full, spread) = as_many_as(a, place, &km2, &homes[i], false);
            let got = summer.counts[i] as f32;
            eprintln!("  {name}: {got} drawn in summer, {full:.1} said, give or take {spread:.1}; {} in winter", winter.counts[i]);
            assert!(within(got, (full, spread)), "{name}: {got} drawn, {full} said, give or take {spread}");
        }
        // the takhi in harems, a stallion's or a bachelor band, foals among them in summer
        let takhi: Vec<&Beast> = summer.beasts.iter().filter(|b| b.kind == k("takhi")).collect();
        assert!(takhi.iter().filter(|b| b.leader.is_some()).count() * 2 > takhi.len(), "in bands");
        assert!(takhi.iter().any(|b| b.size < 0.85), "foals in summer");
        // the maral's stags with their antlers in summer, shed in winter; the gazelle's bucks
        // with their horns at both
        assert!(summer.beasts.iter().any(|b| b.kind == k("maral") && b.male), "no maral stag in summer");
        assert!(winter.beasts.iter().all(|b| !(b.kind == k("maral") && b.male)), "a maral stag drawn with antlers in winter");
        for h in [&summer, &winter] {
            assert!(h.beasts.iter().any(|b| b.kind == k("mongolian gazelle") && b.male), "no gazelle buck");
        }
        assert!(winter.beasts.iter().all(|b| b.winter) && summer.beasts.iter().all(|b| !b.winter));
        // its label: how many in summer and in winter, the marmot one drawn for a hundred
        let lives = what_lives(cat, &summer.counts, &winter.counts, &vec![0; cat.animals.len()], place.seasons());
        eprintln!("{lives:?}");
        assert_eq!(lives[0], "animals, one drawn for 10:");
        assert_eq!(lives.len(), 1 + kept.len(), "{lives:?}");
        for name in kept {
            let i = k(name);
            let drawn = if name == "tarbagan marmot" { ", one drawn for 100" } else { "" };
            assert!(lives.contains(&format!("{name} {} in summer, {} in winter{drawn}", summer.counts[i], winter.counts[i])), "{name}: {lives:?}");
        }
    }

    /// The Tarim on the showcase (the cold desert's, the first of the globe's biomes after Lexi's
    /// four without a real place of its own): the poplar forest along the Tarim's middle reach by
    /// Yuli, its year a cold dry winter and a hot dry summer, the river watering its floodplain the
    /// year round (`living::DESERT`), no high water over its land and no dry season of the
    /// rains' kind. Its floodplain moist, its banks the shore, the reed marsh by the western oxbow
    /// wet; off it the desert: the plain on the north fresh, as the sands' hollows on the south
    /// are, and the dunes' ridges dry, the Taklamakan's mark among them. Its own plants alone, each
    /// of them: the desert poplar the most of the moist ground's and on none of the desert's; the
    /// saltcedar the most of the shore's; the camelthorn the most of the fresh ground's; the saxaul
    /// and the calligonum on the dunes; as thickly grown as its plants would have it; the saltcedar
    /// drawn in flower, the only one. Its six animals in summer and in winter, all of them about
    /// the year round, and the pheasant of its reeds and thickets (round 129); as many as their densities and the land say in summer, give or take what
    /// coming in groups makes of it; the Yarkand deer on the floodplain the most, its stags with
    /// their antlers in summer and none drawn apart in winter; the gazelle's bucks with their horns
    /// the year round, off the floodplain the most, and so the herds' Bactrian camels. Its label
    /// says how many in summer and in winter.
    #[test]
    fn the_tarim_grows_its_poplars_on_the_floodplain_and_its_saxaul_on_the_dunes() {
        let look = crate::look::Look::standard();
        let (m, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Tarim").expect("the Tarim is on the map");
        let place = &cat.places[w.place];
        let c = place.climate();
        assert!(place.has_winter() && !place.has_dry_season() && place.rises.is_none() && place.climate().desert == 1.0, "a winter, no dry season, no high water, and its river watering its floodplain");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let metres = |x: f32, z: f32| crate::sites::metres_at(&g, x, z);
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, sites, thinned, thicket, blossom, .. } = grown(w, cat, &look, &g);
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let n = |name: &str| counts[at(name)];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("the Tarim: {}; {said:?}", kinds_of_ground(&sites));
        // the desert's fresh ground the most; the floodplain's moist ground and the dunes' dry
        // ground each a good part; the shore and the marsh's wet ground a little; the rock next to
        // none, the sand having none
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        assert!(share(Site::Fresh) > 0.4 && Site::ALL.iter().all(|&s| s == Site::Fresh || share(s) < share(Site::Fresh)), "{}", kinds_of_ground(&sites));
        assert!(share(Site::Moist) > 0.15 && share(Site::Dry) > 0.1, "{}", kinds_of_ground(&sites));
        assert!(share(Site::Shore) > 0.003 && share(Site::Wet) > 0.0005 && share(Site::Rock) < 0.01, "{}", kinds_of_ground(&sites));
        // the marks: the Taklamakan's among the dunes, dry ground within a quarter of a
        // kilometre; the oxbow's by its water, its shore or the water itself; the desert's edge on
        // the plain's fresh ground; the place's own among the poplars, on the floodplain
        let near = |name: &str| near_mark(m, name, &site);
        for (name, want) in [("The Taklamakan", &[Some(Site::Dry)][..]), ("An oxbow lake", &[None, Some(Site::Shore)]), ("The desert's edge", &[Some(Site::Fresh)]), ("Tarim", &[Some(Site::Moist)])] {
            assert!(near(name).iter().any(|s| want.contains(s)), "by {name}'s mark: {:?}", near(name));
        }
        // its own plants, each of them, the river's reed and cattails (round 151), the salt flats'
        // glassworts and the cold desert's dwarf shrubs, the reaumuria and the joint-firs (the
        // hundred-and-thirty-ninth round), among them, and nothing else
        let ours = ["desert poplar", "russian olive", "saltcedar", "saxaul", "camelthorn", "licorice and salt tree", "nitre bush and saltworts", "calligonum", "common reed", "cattails", "salt-flat glassworts", "reaumuria", "joint-firs"];
        for name in ours {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !ours.contains(&p.name.as_str())) {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        // (of the slots: each takes the first plant whose chance it falls under, `shares_on`)
        let most_on = |s: Site| most_of(cat, &cat.shares_on(&c, s));
        assert_eq!([Site::Fresh, Site::Moist, Site::Shore].map(most_on), ["camelthorn", "desert poplar", "saltcedar"].map(String::from));
        let poplar = at("desert poplar");
        for s in Site::ALL {
            assert_eq!(cat.shares_on(&c, s)[poplar] > 0.0, matches!(s, Site::Moist | Site::Wet | Site::Shore), "the poplar on {}", s.name());
        }
        for name in ["saxaul", "calligonum"] {
            assert!(cat.shares_on(&c, Site::Dry)[at(name)] > 0.0, "{name} on the dunes");
        }
        as_thickly_grown(cat, place, &sites, counts.iter().sum(), thinned, &said);
        assert!(blossom.iter().any(|b| b.plant == at("saltcedar")) && blossom.iter().all(|b| [at("saltcedar"), at("common reed"), at("cattails"), at("reaumuria"), at("joint-firs")].contains(&b.plant) && !b.mesh.is_empty()), "the saltcedar's flowers, the only ones but the reed's plumes, the cattails' heads (round 151), the reaumuria's flowers and the joint-firs' cones");
        assert_eq!(thicket.roosts(), 0, "none to sit in");
        // the animals in summer and in winter
        let [summer, winter, _] = animals(w, cat, &site, &metres, &sites, &cold, &thicket);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name}"));
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).filter(|(_, n)| **n > 0).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        let km2 = land_km2(&sites);
        eprintln!("the Tarim: in summer {}, in winter {}, on {:.0} km² ({km2:?})", herd(&summer), herd(&winter), km2.iter().sum::<f32>());
        let kept = ["fox", "yarkand deer", "goitered gazelle", "yarkand hare", "wild boar", "bactrian camel", "pheasant"];
        for (i, a) in cat.animals.iter().enumerate() {
            let here = kept.iter().any(|n| k(n) == i);
            assert_eq!((summer.counts[i] > 0, winter.counts[i] > 0), (here, here), "{}: in summer {}, in winter {}", a.name, herd(&summer), herd(&winter));
        }
        for h in [&summer, &winter] {
            for b in &h.beasts {
                assert!(b.perched.is_none() && site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round()), "{}", cat.animals[b.kind].name);
            }
        }
        // as many as their densities and the land say in summer, give or take what coming in
        // groups makes of it (as `the_otters_and_the_capybaras_keep_by_the_water` has it)
        let homes = cat.homes(place, false);
        for name in kept {
            let (i, a) = (k(name), &cat.animals[k(name)]);
            let (full, spread) = as_many_as(a, place, &km2, &homes[i], false);
            let got = summer.counts[i] as f32;
            eprintln!("  {name}: {got} drawn in summer, {full:.1} said, give or take {spread:.1}; {} in winter", winter.counts[i]);
            assert!(within(got, (full, spread)), "{name}: {got} drawn, {full} said, give or take {spread}");
        }
        // the deer on the floodplain the most, the gazelle and the camels off it the most
        let on_floodplain = |name: &str, h: &Herd| {
            let mine: Vec<&Beast> = h.beasts.iter().filter(|b| b.kind == k(name)).collect();
            let wet = mine.iter().filter(|b| matches!(site(b.at.x, b.at.y), Some(Site::Moist | Site::Wet | Site::Shore))).count();
            (wet, mine.len())
        };
        let (deer, all_deer) = on_floodplain("yarkand deer", &summer);
        assert!(deer * 3 > all_deer * 2, "{deer} of {all_deer} deer on the floodplain");
        for name in ["goitered gazelle", "bactrian camel"] {
            let (on, all) = on_floodplain(name, &summer);
            assert!(on * 2 < all, "{on} of {all} of the {name}s on the floodplain");
        }
        // the deer's stags with their antlers in summer, none drawn apart in winter; the
        // gazelle's bucks with their horns at both
        assert!(summer.beasts.iter().any(|b| b.kind == k("yarkand deer") && b.male), "no Yarkand stag in summer");
        assert!(winter.beasts.iter().all(|b| !(b.kind == k("yarkand deer") && b.male)), "a Yarkand stag drawn with antlers in winter");
        for h in [&summer, &winter] {
            assert!(h.beasts.iter().any(|b| b.kind == k("goitered gazelle") && b.male), "no gazelle buck");
        }
        assert!(winter.beasts.iter().all(|b| b.winter) && summer.beasts.iter().all(|b| !b.winter));
        // its label: how many in summer and in winter
        let lives = what_lives(cat, &summer.counts, &winter.counts, &vec![0; cat.animals.len()], place.seasons());
        eprintln!("{lives:?}");
        assert_eq!(lives[0], "animals, one drawn for 10:");
        assert_eq!(lives.len(), 1 + kept.len(), "{lives:?}");
        for name in kept {
            let i = k(name);
            assert!(lives.contains(&format!("{name} {} in summer, {} in winter", summer.counts[i], winter.counts[i])), "{name}: {lives:?}");
        }
    }

    /// Svalbard on the showcase (the tundra's, Lexi, 9 December 2026: "then do the tundra"):
    /// Adventdalen by Longyearbyen, between flat-topped mountains whose plateaus are the
    /// fell-field's. Every kind of ground: the flanks' dry ground the most, and the plateaus' fresh
    /// ground after it; the steepest of the flanks rock, the valley's floor moist, the marshes' wet
    /// ground and the shores some. Its own plants alone: the mountain avens the most of the dry
    /// ground's, the bell heather of the fresh's, the polar willow of the moist's, the cottongrass
    /// of the wet's, the water sedges with it;
    /// fewer on the plateaus than their ground would have, the bell heather and the avens, whose
    /// summers must be warmer than the plateaus' (`Plant::thinned`), but not the polar willow, the
    /// cottongrass and the sedges, which want no warmer; as thickly grown as its plants would have it but for
    /// that; the avens drawn in flower. Its four animals in summer, the geese gone in winter; as
    /// many as their densities and the land say, give or take what coming in groups makes of it;
    /// the reindeer's bulls with their antlers in summer and none drawn apart in winter; the geese
    /// on the valley's floor and by the water the most. Its label says how many in summer and in
    /// winter.
    #[test]
    fn svalbard_grows_its_heath_in_the_valley_and_thins_out_on_the_plateaus() {
        let look = crate::look::Look::standard();
        let (m, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Svalbard").expect("Svalbard is on the map");
        let place = &cat.places[w.place];
        let c = place.climate();
        assert!(place.has_winter() && !place.has_dry_season() && place.rises.is_none() && place.climate().desert == 0.0, "a winter, no dry season and no high water");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let metres = |x: f32, z: f32| crate::sites::metres_at(&g, x, z);
        let cold = |x: f32, z: f32, s: Site| crate::sites::cold_at(&g, x, z, Some(s), place.station());
        let Grown { counts, sites, thinned, thicket, blossom, .. } = grown(w, cat, &look, &g);
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let n = |name: &str| counts[at(name)];
        let said: Vec<String> = cat.plants.iter().zip(&counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Svalbard: {}; {said:?}; {thinned} thinned", kinds_of_ground(&sites));
        // the flanks' dry ground the most and the plateaus' fresh ground after it; the steepest of
        // the flanks rock; the valley's floor moist; the marshes' wet ground and the shores some
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        assert!(share(Site::Dry) > share(Site::Fresh) && Site::ALL.iter().all(|&s| matches!(s, Site::Dry | Site::Fresh) || share(s) < share(Site::Fresh)), "{}", kinds_of_ground(&sites));
        assert!(share(Site::Rock) > 0.03 && share(Site::Moist) > 0.05, "{}", kinds_of_ground(&sites));
        assert!(share(Site::Wet) > 0.003 && share(Site::Shore) > 0.005, "{}", kinds_of_ground(&sites));
        // the marks: the place's own on the valley's floor; the delta's on its flats by the
        // water; Platåberget's on its plateau; Hiorthfjellet's on its steep flank above the fjord;
        // Endalen's in its valley, on its slopes or by its stream
        let near = |name: &str| near_mark(m, name, &site);
        for (name, want) in [
            ("Svalbard", &[Some(Site::Moist)][..]),
            ("The Adventelva's delta", &[None, Some(Site::Shore), Some(Site::Moist)]),
            ("Platåberget", &[Some(Site::Fresh)]),
            ("Hiorthfjellet", &[Some(Site::Rock), Some(Site::Dry)]),
            ("Endalen", &[Some(Site::Dry), Some(Site::Shore)]),
        ] {
            eprintln!("  by {name}: {:?}", near(name));
            assert!(near(name).iter().any(|s| want.contains(s)), "by {name}'s mark: {:?}", near(name));
        }
        // its own plants, each of them, and nothing else
        let ours = ["cottongrass", "water sedges", "bell heather", "mountain avens", "polar willow"];
        for name in ours {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !ours.contains(&p.name.as_str())) {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        let most_on = |s: Site| most_of(cat, &cat.shares_on(&c, s));
        assert_eq!(
            [Site::Dry, Site::Fresh, Site::Moist, Site::Wet].map(most_on),
            ["mountain avens", "bell heather", "polar willow", "cottongrass"].map(String::from)
        );
        // thinner on the plateaus: grown as if none of the land were colder than the months, the
        // bell heather and the avens more, the polar willow, the cottongrass and the sedges as many
        let warm = |_: f32, _: f32, _: Site| 0.0;
        let ground = |x: f32, z: f32| crate::world::height_at(&g, x, z).max(0.0);
        let pan = |_: f32, _: f32| 0.0;
        let (sited, .., land) = readers(place, &g);
        let warmer = plants(w, cat, &Standing::of(cat, &look), &look, &sited, &pan, &ground, &warm, &land);
        eprintln!("  as if warm: {:?}", cat.plants.iter().zip(&warmer.counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect::<Vec<_>>());
        assert_eq!(warmer.thinned, 0);
        for name in ["bell heather", "mountain avens"] {
            assert!(warmer.counts[at(name)] > n(name), "{name}: {} as if warm, {} drawn", warmer.counts[at(name)], n(name));
        }
        for name in ["polar willow", "cottongrass", "water sedges"] {
            assert_eq!(warmer.counts[at(name)], n(name), "{name}");
        }
        assert!(thinned > 0 && thinned == warmer.counts.iter().sum::<usize>() - counts.iter().sum::<usize>());
        as_thickly_grown(cat, place, &sites, counts.iter().sum(), thinned, &said);
        eprintln!("  in flower: {:?}", blossom.iter().map(|b| (cat.plants[b.plant].name.as_str(), b.cold)).collect::<Vec<_>>());
        assert!(blossom.iter().any(|b| b.plant == at("mountain avens") && !b.mesh.is_empty()), "the avens' flowers");
        assert_eq!(thicket.roosts(), 0, "none to sit in");
        // the animals in summer and in winter
        let [summer, winter, _] = animals(w, cat, &site, &metres, &sites, &cold, &thicket);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name}"));
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).filter(|(_, n)| **n > 0).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        let km2 = land_km2(&sites);
        eprintln!("Svalbard: in summer {}, in winter {}, on {:.0} km² ({km2:?})", herd(&summer), herd(&winter), km2.iter().sum::<f32>());
        let kept = ["reindeer", "arctic fox", "rock ptarmigan", "barnacle goose"];
        for (season, h) in [("summer", &summer), ("winter", &winter)] {
            for name in kept {
                // (spread over the island, for pictures of them close)
                let spots: Vec<String> = h.beasts.iter().filter(|b| b.kind == k(name) && b.leader.is_none()).map(|b| format!("{:.2},{:.2} {:?}", b.at.x, b.at.y, site(b.at.x, b.at.y))).collect();
                eprintln!("  {name} in {season}: {:?}", spots.iter().step_by(spots.len().div_ceil(6).max(1)).collect::<Vec<_>>());
            }
        }
        for (i, a) in cat.animals.iter().enumerate() {
            let here = kept.iter().any(|n| k(n) == i);
            let stays = here && i != k("barnacle goose");
            assert_eq!((summer.counts[i] > 0, winter.counts[i] > 0), (here, stays), "{}: in summer {}, in winter {}", a.name, herd(&summer), herd(&winter));
        }
        for h in [&summer, &winter] {
            for b in &h.beasts {
                assert!(b.perched.is_none() && site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round()), "{}", cat.animals[b.kind].name);
            }
        }
        // as many as their densities and the land say in summer, give or take what coming in
        // groups makes of it
        let homes = cat.homes(place, false);
        for name in kept {
            let (i, a) = (k(name), &cat.animals[k(name)]);
            let (full, spread) = as_many_as(a, place, &km2, &homes[i], false);
            let got = summer.counts[i] as f32;
            eprintln!("  {name}: {got} drawn in summer, {full:.1} said, give or take {spread:.1}; {} in winter", winter.counts[i]);
            assert!(within(got, (full, spread)), "{name}: {got} drawn, {full} said, give or take {spread}");
        }
        // the geese on the valley's floor and by the water the most
        let geese: Vec<&Beast> = summer.beasts.iter().filter(|b| b.kind == k("barnacle goose")).collect();
        let low = geese.iter().filter(|b| matches!(site(b.at.x, b.at.y), Some(Site::Moist | Site::Wet | Site::Shore))).count();
        assert!(low * 3 > geese.len() * 2, "{low} of {} geese on the floor", geese.len());
        // the reindeer's bulls with their antlers in summer, none drawn apart in winter; the
        // calves and the goslings among them in summer
        let reindeer = k("reindeer");
        assert!(summer.beasts.iter().any(|b| b.kind == reindeer && b.male), "no reindeer bull in summer");
        assert!(winter.beasts.iter().all(|b| !(b.kind == reindeer && b.male)), "a reindeer bull drawn with antlers in winter");
        for name in ["reindeer", "barnacle goose"] {
            assert!(summer.beasts.iter().any(|b| b.kind == k(name) && b.size < 0.85), "no young {name}");
        }
        assert!(winter.beasts.iter().all(|b| b.winter) && summer.beasts.iter().all(|b| !b.winter));
        // its label: how many in summer and in winter
        let lives = what_lives(cat, &summer.counts, &winter.counts, &vec![0; cat.animals.len()], place.seasons());
        eprintln!("{lives:?}");
        assert_eq!(lives.len(), 1 + kept.len(), "{lives:?}");
        for name in kept {
            let i = k(name);
            assert!(lives.iter().any(|l| l.starts_with(name) && l.contains(&summer.counts[i].to_string())), "{name}: {lives:?}");
        }
    }

    /// Tadoba on the showcase (the tropical dry forest's; Lexi, 9 December 2026: "Add another
    /// biome"): the Tadoba-Andhari reserve, its year the rains and the long dry season, no winter.
    /// The plain's fresh ground the most, the hills' and the ridges' dry ground and rock a fifth of
    /// it, the valleys' and the water's moist ground some; the laterite on the plateaus' flat tops a
    /// hardpan, dry ground and its trees thinned. Its own plants alone, and the sunt, the Nile
    /// acacia, which is India's babul too, on the lakes' shores: the teak the most of the fresh and
    /// the moist ground's, the kulu and the salai of the rock's, the arjun and the jamun of the
    /// shores'; as thickly grown as its plants would have it but for the hardpan; the teak, the semal
    /// and the palash drawn in flower. Its broadleaves bare in the hot months and in leaf in the
    /// rains. Its six animals the year round, and the peafowl and the red junglefowl (round 129),
    /// none keeping other ground in the dry season; as many as their densities and the land say,
    /// give or take what coming in groups makes of it; neither the tiger, the sarus crane and the
    /// lesser adjutant, too few to a square kilometre (`living::SCARCE`), nor the rhesus macaque,
    /// whose warmest month is cooler. Its label says how many the year round.
    #[test]
    fn tadoba_grows_its_teak_on_the_plain_and_its_ghost_trees_on_the_ridges() {
        let look = crate::look::Look::standard();
        let (m, fair, g) = standard();
        let cat = Catalogue::standard();
        let w = fair.wilds.iter().find(|w| w.name == "Tadoba").expect("Tadoba is on the map");
        let place = &cat.places[w.place];
        let c = place.climate();
        assert!(place.has_dry_season() && !place.has_winter() && place.rises.is_none() && place.climate().desert == 0.0 && place.hardpan.is_some(), "a dry season, no winter, no high water, and a hardpan");
        let site = |x: f32, z: f32| crate::sites::site_at(&g, x, z, place.waters());
        let grown = grown(w, cat, &look, &g);
        let Grown { counts, sites, thinned, bare, thicket, blossom, .. } = &grown;
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let n = |name: &str| counts[at(name)];
        let said: Vec<String> = cat.plants.iter().zip(counts).filter(|(_, c)| **c > 0).map(|(p, c)| format!("{} {c}", p.name)).collect();
        eprintln!("Tadoba: {}; {said:?}; bare {bare:?}", kinds_of_ground(sites));
        // the plain's fresh ground the most; the dry ground and the rock a fifth of it and more,
        // the moist ground some; the shores and the marsh a little
        let all: usize = sites.iter().sum();
        let share = |s: Site| sites[s.index()] as f32 / all as f32;
        assert!(share(Site::Fresh) > 0.4 && Site::ALL.iter().all(|&s| s == Site::Fresh || share(s) < share(Site::Fresh)), "{}", kinds_of_ground(&sites));
        assert!(share(Site::Dry) + share(Site::Rock) > 0.18 && share(Site::Rock) > 0.03 && share(Site::Moist) > 0.06, "{}", kinds_of_ground(&sites));
        assert!(share(Site::Shore) > 0.003 && share(Site::Wet) > 0.0005, "{}", kinds_of_ground(&sites));
        // the marks: the place's own on the plain; Tadoba lake's by its water; the Chimur hills'
        // on their plateau; the Andhari's on its floodplain or its banks; Kolsa's by its lake
        let near = |name: &str| near_mark(m, name, &site);
        for (name, want) in [
            ("Tadoba", &[Some(Site::Fresh)][..]),
            ("Tadoba lake", &[None, Some(Site::Shore)]),
            ("The Chimur hills", &[Some(Site::Fresh), Some(Site::Dry), Some(Site::Rock)]),
            ("The Andhari", &[Some(Site::Moist), Some(Site::Shore)]),
            ("Kolsa", &[None, Some(Site::Shore)]),
        ] {
            eprintln!("  by {name}: {:?}", near(name));
            assert!(near(name).iter().any(|s| want.contains(s)), "by {name}'s mark: {:?}", near(name));
        }
        // its own plants, each of them, and the babul; nothing else
        let ours = ["semal", "teak", "ain, dhaura and bija", "arjun and jamun", "mahua", "kulu and salai", "tendu and bhirra", "palash", "bamboo", "flatsedges"];
        for name in ours {
            assert!(n(name) > 0, "no {name}: {said:?}");
        }
        for p in cat.plants.iter().filter(|p| !ours.contains(&p.name.as_str()) && p.name != "sunt") {
            assert_eq!(n(&p.name), 0, "{}: {said:?}", p.name);
        }
        let most_on = |s: Site| most_of(cat, &cat.shares_on(&c, s));
        eprintln!("  the most on each: {:?}", Site::ALL.map(most_on));
        assert_eq!([Site::Rock, Site::Fresh, Site::Moist, Site::Shore].map(most_on), ["kulu and salai", "teak", "teak", "arjun and jamun"].map(String::from));
        // the hardpan's: the plateaus' tops dry, and their trees thinned
        assert!(bare.iter().sum::<usize>() > 0, "no trees thinned over the hardpan: {bare:?}");
        let off_pan: [usize; 6] = std::array::from_fn(|k| sites[k] - bare[k]);
        as_thickly_grown(cat, place, &off_pan, counts.iter().sum(), *thinned, &said);
        // in flower: the teak through the rains, the semal and the palash on their bare crowns
        // late in the dry season
        let flowering: std::collections::BTreeSet<&str> = blossom.iter().filter(|b| !b.mesh.is_empty()).map(|b| cat.plants[b.plant].name.as_str()).collect();
        assert_eq!(flowering.into_iter().collect::<Vec<_>>(), ["palash", "semal", "teak"]);
        // the animals: the year round, none keeping other ground in the dry season
        let [rains, dry, year] = keep(w, cat, &g, &grown);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name}"));
        let herd = |h: &Herd| format!("{:?}", cat.animals.iter().zip(&h.counts).filter(|(_, n)| **n > 0).map(|(a, n)| format!("{} {n}", a.name)).collect::<Vec<_>>());
        let km2 = land_km2(&sites);
        eprintln!("Tadoba: in the rains {}, in the dry season {}, the year round {}, on {:.0} km² ({km2:?})", herd(&rains), herd(&dry), herd(&year), km2.iter().sum::<f32>());
        // its eight and nothing else: not the tiger, the sarus crane or the adjutant, too few
        // (`SCARCE`), nor the rhesus macaque
        let kept = ["chital", "wild boar", "sambar", "gaur", "sloth bear", "grey langur", "peafowl", "red junglefowl"];
        for (i, a) in cat.animals.iter().enumerate() {
            let here = kept.iter().any(|n| k(n) == i);
            assert_eq!((rains.counts[i] > 0, dry.counts[i] > 0, year.counts[i] > 0), (false, false, here), "{}: the year round {}", a.name, herd(&year));
        }
        for b in &year.beasts {
            assert!(b.perched.is_none() && site(b.at.x, b.at.y).is_some() && thicket.clear(b.at, b.round()), "{}", cat.animals[b.kind].name);
        }
        // as many as their densities and the land say, give or take what coming in groups makes
        // of it
        let homes = cat.homes(place, false);
        for i in kept.map(k) {
            let a = &cat.animals[i];
            let (full, spread) = as_many_as(a, place, &km2, &homes[i], false);
            let got = year.counts[i] as f32;
            eprintln!("  {}: {got} drawn, {full:.1} said, give or take {spread:.1}", a.name);
            assert!(within(got, (full, spread)), "{}: {got} drawn, {full} said, give or take {spread}", a.name);
        }
        // its label: each the year round, the sloth bear every one drawn
        let lives = what_lives(cat, &rains.counts, &dry.counts, &year.counts, place.seasons());
        eprintln!("{lives:?}");
        assert_eq!(lives.len(), 1 + kept.len(), "{lives:?}");
        assert!(lives.contains(&format!("sloth bear {} the year round, every one drawn", year.counts[k("sloth bear")])), "{lives:?}");
    }
}
