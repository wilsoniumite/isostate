//! What a game's trees and bushes are, on a planet's land (Pink 4; Lexi, 11 December 2026: "Then
//! work on drawing the trees and animals"). The game says where they stand: its woods, deep and
//! thin, its lone trees and clumps in the fields, its heaths' bushes and the scrub at a wood's edge
//! (scatter.rs `build_year_inner`, by the uses of the land the simulation keeps). What stands there
//! is the catalogue's to say, as on the showcase's real places (showcase/wilds.rs `plants`): each
//! spot of the land is of a place (conditions.rs `of_land`: its months, its rock, the living things
//! that came to it over the planet's history) and of a kind of ground (sites.rs), and each plant
//! that grows on that ground in that place stands there as often as it grows there
//! (`Catalogue::living_kept_on`, the rare ones left out). A tree is one of those that stand tall
//! (`TALL`) and a bush one of those that stand low; where no tall plant grows on the ground, the
//! wood is of what does, and where the catalogue has nothing for the place at all, the island's
//! own trees stand, as they did before. Under a wood's trees stand the plants of its floor, the
//! woods' second layer (`Woods::under`: the hazel and the holly under the oaks, the ferns and the
//! rhododendrons), as on the showcase's real places.
//!
//! A spot's place is its cell's, as far ragged into its neighbours' as the ground's colours are
//! (`conditions::Field::ragged`), so the trees of two places mix along their edge and do not
//! change at the cell's straight side; and a broadleaf goes by its place's year of the leaves
//! (`conditions::LeafYears`, `in_year`).
//!
//! The trees stand in stands a kilometre or two across (`stand_at`; Lexi,
//! 12 December 2026: "Forests in real life are a lot more uniform, there's too much visual clutter
//! with so many kinds of trees so intermingled", and on 13 December: "some forests are uniform and
//! others mix at most two kinds of trees"): a stand is of one kind of tree, or of two, or of three,
//! by the look's shares (look.toml `[stands]`), each of its kinds one of those that grow on its
//! ground at its place, as often as it grows there, so that over the land each kind is still as
//! common as before (`kind_coin`); and its trees reach over its edge into the next stand's, so
//! that two stands blend along a ragged band and meet on no line.
//!
//! The catalogue's models are made to be looked at from near, on the showcase; a game's land has
//! a hundred thousand trees, seen from further off, and its heavier plants are drawn as their
//! outlines (`Outline`, `PLAIN`).
//!
//! Where the trees stand, the ground is their floor, and between them the open ground's grass
//! (`Woods::floor_at`; Lexi, 14 December 2026, "Do Next 8, 5, 4, and Considering 7, 6, 5"): the
//! woods' floor and its flowers lie in a game's woods and not in their glades, nor in the pastures
//! and the heaths round them, as on the showcase's real places (scatter.rs `YearMeshes::floors`).

use std::collections::HashMap;

use bevy::math::{Vec2, Vec3};
use isostate_gen::flora::{plant, Form, Plant};
use isostate_gen::trees::{leaf_group, limbs, Greenery, LEAF_GROUPS};
use isostate_gen::{shade, MeshBuf, Palette, Rgba, Site as Stand};

use crate::conditions::{Field, LeafYear};
use crate::fields::{hash3, hash_at};
use crate::living::{habit, shares_of, Catalogue, Site, Waters};
use crate::look::{Look, Stands};
use crate::world::Ground;

/// How tall a plant must stand to be a tree in a game's woods, in the map's units: about five
/// metres, the height foresters count a tree from (the island's woods' trees are 0.11, more than
/// a four-storey house: isostate_gen `Tree`), at the middle of its sizes (`living::Plant::size`).
pub const TALL: f32 = 0.04;

/// The island's woods' trees' middle size (scatter.rs: 0.62 to 1.25 in a wood, 0.7 to 1.2 by
/// one): a catalogue's tree stands as much taller or lower than its own middle size as the
/// game's tree at its slot would than that, deep in a wood or out at its edge.
pub const TYPICAL: f32 = 0.95;

/// The most vertices a game draws one of the catalogue's plants with: about as many as the
/// island's own oak has (80). A heavier one is drawn as its outline (`Outline`): the rainforest's
/// giants and the bamboo's clumps have a thousand, and all of a game's land's trees drawn so came
/// to six times the island's woods' 9 million (planet 7 in 1750, round 76).
pub const PLAIN: usize = 100;

/// What a game draws of one of the catalogue's plants heavier than `PLAIN`, worked out from its
/// model at size 1: a stem as thick as its own, up into a crown where its own is, as wide and as
/// tall, of its colour, round, or narrowing to a point where its own does; its crown with the
/// leaves that fall where its own falls, and the island's bare limbs (isostate_gen
/// `trees::limbs`) in its own limbs' colour, as wide as the crown, where it has bare limbs. Some
/// 20 to 80 vertices, as the island's own trees have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    /// the stem's top and its thickness at the foot, and its colour
    stem: (f32, f32, Rgba),
    crown: Option<Crown>,
    /// the colour of its bare limbs, where it has any
    limbs: Option<Rgba>,
}

/// An outline's crown (`Outline`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Crown {
    /// its middle, out from the stem the way the plant leans at a turn of nought
    mid: Vec3,
    /// half its width and half its height
    r: f32,
    hy: f32,
    col: Rgba,
    /// whether it narrows to a point, as a spruce's: a cone from its foot to its top
    cone: bool,
    /// whether it is the leaves that fall
    falls: bool,
}

/// How near the upright through its foot a piece of a plant's model is, of its reach, to be of its
/// stem (`Outline::of`).
const STEM: f32 = 0.2;

/// One triangle of a model: its corners, how large it is and its colour.
struct Tri {
    at: [Vec3; 3],
    area: f32,
    col: Rgba,
}

impl Tri {
    fn all(b: &MeshBuf) -> Vec<Tri> {
        b.idx
            .chunks_exact(3)
            .map(|t| {
                let at = [0, 1, 2].map(|k| Vec3::from(b.pos[t[k] as usize]));
                let col = [0, 1, 2].map(|k| b.col[t[k] as usize]).into_iter().fold([0.0; 4], |a, c| std::array::from_fn(|i| a[i] + c[i] / 3.0));
                Tri { at, area: 0.5 * (at[1] - at[0]).cross(at[2] - at[0]).length(), col }
            })
            .collect()
    }

    fn mid(&self) -> Vec3 {
        (self.at[0] + self.at[1] + self.at[2]) / 3.0
    }
}

/// How far a point is from the upright through `about`.
fn out(p: Vec3, about: Vec3) -> f32 {
    (p.x - about.x).hypot(p.z - about.z)
}

/// The colour of some triangles, each as much as it is large, or none.
fn mean_colour(tris: &[&Tri]) -> Option<Rgba> {
    let all: f32 = tris.iter().map(|t| t.area).sum();
    (all > 0.0).then(|| tris.iter().fold([0.0; 4], |a, t| std::array::from_fn(|i| a[i] + t.col[i] * t.area / all)))
}

impl Outline {
    /// A plant's outline, from its model at size 1.
    pub fn of(form: Form, pal: &Palette) -> Outline {
        let mut g = Greenery::default();
        plant(&mut g, &Stand::level(Vec3::ZERO, 0.0), &Plant { form, size: 1.0, tint: 0.5, turn: 0.0 }, pal);
        let (green, leaves) = (Tri::all(&g.evergreen), Tri::all(&g.leaves));
        let reach = green.iter().chain(&leaves).flat_map(|t| t.at).map(|p| out(p, Vec3::ZERO)).fold(0.0, f32::max);
        let (stem, rest): (Vec<&Tri>, Vec<&Tri>) = green.iter().partition(|t| out(t.mid(), Vec3::ZERO) < STEM * reach);
        let falls = !leaves.is_empty();
        let crown: Vec<&Tri> = if falls { leaves.iter().collect() } else { rest };
        let crown = Crown::of(&crown, falls);
        // the stem, up to the crown's middle, as the island's oak's runs up through its crown
        let foot = {
            let all: f32 = stem.iter().map(|t| t.area).sum();
            if all > 0.0 { stem.iter().map(|t| out(t.mid(), Vec3::ZERO) * t.area / all).sum() } else { 0.003 }
        };
        let top = crown.map_or_else(|| stem.iter().flat_map(|t| t.at).map(|p| p.y).fold(0.0, f32::max), |c| if c.cone { c.mid.y - c.hy + 0.2 * c.hy } else { c.mid.y });
        let limbs = mean_colour(&Tri::all(&g.bare).iter().collect::<Vec<_>>());
        Outline { stem: (top, foot.max(0.002), mean_colour(&stem).unwrap_or(*pal.foliage.trunk)), crown, limbs }
    }

    /// Draw the outline of a plant of size `s`, standing at `at`, of a number of its own `tint`
    /// (from 0 to 1: a little lighter or darker) and turned by `turn` (`isostate_gen::flora::Plant`).
    pub fn draw(&self, green: &mut Greenery, at: Vec3, s: f32, tint: f32, turn: f32) {
        let (top, foot, bark) = self.stem;
        if top > 0.0 {
            green.evergreen.frustum(at, foot * s, 0.6 * foot * s, top * s, 3, bark, None);
        }
        let Some(c) = self.crown else { return };
        // the way it leans, turned as the plant is (isostate_gen::flora::plant leans (cos, sin))
        let (sin, cos) = turn.sin_cos();
        let mid = at + Vec3::new(c.mid.x * cos - c.mid.z * sin, c.mid.y, c.mid.x * sin + c.mid.z * cos) * s;
        let col = shade(c.col, 0.9 + 0.2 * tint);
        let b = if c.falls { &mut green.leaves } else { &mut green.evergreen };
        if c.cone {
            b.frustum(mid - Vec3::Y * c.hy * s, c.r * s, 0.0, 2.0 * c.hy * s, 6, col, None);
        } else {
            b.ball(mid, c.r * s, c.hy * s, 5, 3, col, turn);
        }
        if let Some(bark) = self.limbs {
            // the island's limbs reach as far out as its oak's crown, 0.06 at size 1, and as high,
            // 0.11: no further than this crown does either way
            limbs(&mut green.bare, at, (c.r / 0.06).min((c.mid.y + c.hy) / 0.11) * s, turn, bark);
        }
    }

    /// How many vertices it is drawn with.
    #[cfg(test)]
    pub fn vertices(&self) -> usize {
        let mut g = Greenery::default();
        self.draw(&mut g, Vec3::ZERO, 1.0, 0.5, 0.0);
        g.parts().iter().map(|b| b.pos.len()).sum()
    }
}

impl Crown {
    /// The crown of a model's triangles (`Outline::of`): as wide and as tall as they reach (a
    /// ball's corners lying out on it, `CORNERS` of the way), about the middle of their reach; a
    /// cone where they reach out less than `CONE` as far at their top as at their foot (a third of
    /// their height each), and its colour theirs, each as much as it is large.
    fn of(tris: &[&Tri], falls: bool) -> Option<Crown> {
        let col = mean_colour(tris)?;
        let corners = || tris.iter().flat_map(|t| t.at);
        let (lo, hi) = corners().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        let mid = 0.5 * (lo + hi);
        let (r, hy) = (0.25 * ((hi.x - lo.x) + (hi.z - lo.z)), 0.5 * (hi.y - lo.y));
        let reach = |from: f32, to: f32| corners().filter(|p| p.y >= lo.y + from * 2.0 * hy && p.y <= lo.y + to * 2.0 * hy).map(|p| out(p, mid)).fold(0.0, f32::max);
        let cone = reach(2.0 / 3.0, 1.0) < CONE * reach(0.0, 1.0 / 3.0);
        Some(if cone { Crown { mid, r, hy, col, cone, falls } } else { Crown { mid, r: CORNERS * r, hy: CORNERS * hy, col, cone, falls } })
    }
}

/// How far out a model's crown reaches at its top, of how far at its foot, for it to be drawn as a
/// cone (`Crown::of`).
const CONE: f32 = 0.6;

/// How far out on a ball its outermost corners lie, of its half-width (a crown drawn round,
/// `Crown::of`): a little in, the ball's sides being of a few flat faces.
const CORNERS: f32 = 0.95;

/// What stands on a slot of a game's land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grows {
    /// the catalogue's plant (by its place in the catalogue), at the place (by its place in the
    /// field)
    Plant { plant: usize, place: usize },
    /// the island's own, where the catalogue has nothing for the place
    Island,
    /// nothing: the place grows nothing of the kind on that ground
    Bare,
}

/// What a place grows on one kind of ground: its tall plants and its low, each with its share of
/// what they are together, added up (`choose`); and the chances of the plants of its woods' floor
/// under a tree that makes one (`Catalogue::under_kept_on`).
#[derive(Clone, Debug, Default)]
struct OnGround {
    tall: Vec<(usize, f32)>,
    low: Vec<(usize, f32)>,
    under: Vec<f32>,
    /// whether the place grows anything on any ground
    lives: bool,
    /// how much of the ground is the plants' floor and how much the open ground's, by their shares
    /// (`floor_at`)
    floor_and_open: [f32; 2],
}

/// What a game's place's land is to what grows on it (`Woods::land_of`): whether anything grows
/// on any of its ground, whether a plant of the salt does by the sea (`Catalogue::salt_suits`), and
/// what its waters do to its kinds of ground (`living::Place::waters`).
#[derive(Clone, Copy, Debug)]
struct Land {
    lives: bool,
    salt: bool,
    waters: Waters,
}

/// What a game's land grows, by place and kind of ground, worked out as the year's trees are
/// placed and kept for the rest of them. (A copy is for a piece of the year's trees worked out
/// beside the others: scatter.rs `tree_piece`.)
#[derive(Clone)]
pub struct Woods<'a> {
    field: &'a Field,
    cat: &'a Catalogue,
    standing: Standing,
    /// each plant's outline, where it is drawn so (`PLAIN`)
    outline: Vec<Option<Outline>>,
    known: HashMap<(usize, usize, bool), OnGround>,
    /// each place's land (`land_of`)
    lands: HashMap<usize, Land>,
}

/// A plant's model at size 1 (`isostate_gen::flora::plant`).
fn model(form: Form, pal: &Palette) -> Greenery {
    let mut g = Greenery::default();
    plant(&mut g, &Stand::level(Vec3::ZERO, 0.0), &Plant { form, size: 1.0, tint: 0.5, turn: 0.0 }, pal);
    g
}

/// How tall a plant stands at size 1: its highest part.
pub fn height(form: Form, pal: &Palette) -> f32 {
    let g = model(form, pal);
    g.evergreen.pos.iter().chain(&g.leaves.pos).chain(&g.bare.pos).map(|p| p[1]).fold(0.0, f32::max)
}

/// How many vertices a plant's model has, at any size (a tree's flowers are not drawn in a game).
pub fn vertices(form: Form, pal: &Palette) -> usize {
    let g = model(form, pal);
    [&g.evergreen, &g.leaves, &g.bare].iter().map(|b| b.pos.len()).sum()
}

/// Pick one of these by a number from 0 to 1, each as often as its share.
fn choose(of: &[(usize, f32)], coin: f32) -> Option<usize> {
    let all: f32 = of.iter().map(|&(_, s)| s).sum();
    if all <= 0.0 {
        return None;
    }
    let mut at = coin.clamp(0.0, 0.999_999) * all;
    for &(i, s) in of {
        if at < s {
            return Some(i);
        }
        at -= s;
    }
    of.last().map(|&(i, _)| i)
}

/// A stand's own numbers, apart from the hash's other uses (`hash3`): where its middle is, and
/// what it grows; and a tree's own, for how far over its stand's edge it stands.
const MIDDLE: u32 = 0x5717_0000;
const DRAWS: u32 = 0x5717_0010;
const OVER: u32 = 0x5717_0020;
/// What tells a stand of a spot the land parts from every stand's middle round it from the stand
/// of the nearest of them (`stand_at`): its own draws.
const ALONE: u32 = 0x8000_0000;

/// How many metres the land between a spot and a stand's middle may stand over both or lie under
/// both for the stand to reach over it (`of_a_piece`): more, and a ridge or a valley lies between
/// them.
pub const RIDGE: f32 = 12.0;
/// How far apart the land's height is looked at along the way between a spot and a stand's
/// middle (`of_a_piece`), in cells: 100 m.
const LIE_STEP: f32 = 0.05;
/// The least step along the way between a spot and a stand's middle in looking for water between
/// them (`of_a_piece`), in cells (20 m): a way that comes within half of it of the water is taken
/// to cross it, so that none steps over a river, the narrowest as wide as it (newland/one_ground.rs
/// `MIN_HALF`).
const WET_STEP: f32 = 0.01;

/// Whether the land between a spot and a stand's middle (in cells) is of a piece, for the stand to
/// reach over it to the spot (`stand_at`; Lexi's Considering 4: "a stand's edge along a river, a
/// ridge or a change of ground, as real woods' are"): no water between them, the sea's, a lake's or
/// a river's (world.rs `wet_dist`, walked from the spot in steps as long as the water is far, and
/// never shorter than `WET_STEP`), and no ridge nor valley, the land nowhere between standing over
/// both by more than `RIDGE` metres nor lying under both by more (sites.rs `metres_at`, every
/// `LIE_STEP`). (A slope that sags or bulges between a spot high on it and a middle low on it
/// parts nothing: so a stand's edge runs along the crest and the valley's floor, and not in bands
/// down the slopes between.)
pub fn of_a_piece(g: &Ground, a: Vec2, b: Vec2) -> bool {
    let (len, m) = (a.distance(b), |p: Vec2| crate::sites::metres_at(g, p.x, p.y));
    let (ma, mb) = (m(a), m(b));
    let (low, high) = (ma.min(mb) - RIDGE, ma.max(mb) + RIDGE);
    let steps = (len / LIE_STEP).ceil() as usize;
    if (1..steps).any(|k| !(low..=high).contains(&m(a.lerp(b, k as f32 / steps as f32)))) {
        return false;
    }
    let mut along = 0.0;
    while along < len - 0.5 * WET_STEP {
        let p = a.lerp(b, along / len);
        let d = crate::world::wet_dist(g, p.x, p.y);
        if along > 0.0 && d < 0.5 * WET_STEP {
            return false;
        }
        along += (0.8 * d).max(WET_STEP);
    }
    true
}

/// The middle of the stand of the square `a`, `b` of the stands' (`Stands::apart` wide), in
/// squares: somewhere in it, by numbers of its own (`stand_at`).
fn middle(a: i32, b: i32) -> Vec2 {
    let (u, v) = (a as u32, b as u32);
    Vec2::new(a as f32 + hash3(u, v, MIDDLE), b as f32 + hash3(u, v, MIDDLE + 1))
}

/// The stand a spot (in cells) is in: of the stands' middles round it, one somewhere in each
/// square `apart` wide (`Stands`), the nearest to the spot moved by numbers of its own, `blend` in
/// all each way, so that two stands blend along their edge and meet on no line; but of those the
/// land between the spot and it is of a piece (`land`: `of_a_piece`), so that a stand ends at a
/// river, a ridge or a valley and its trees stand on its own side of it; and where the land parts
/// the spot from all of them, a stand of its own (`ALONE`).
fn stand_at(st: &Stands, x: f32, z: f32, land: impl Fn(Vec2, Vec2) -> bool) -> (u32, u32) {
    let over = |k| (hash_at(x, z, OVER + k) - 0.5) * st.blend;
    let at = Vec2::new(x + over(0), z + over(1)) / st.apart;
    let (i, j) = (at.x.floor() as i32, at.y.floor() as i32);
    let mut round: [(f32, Vec2, (u32, u32)); 9] = std::array::from_fn(|k| {
        let (a, b) = (i - 1 + k as i32 / 3, j - 1 + k as i32 % 3);
        let middle = middle(a, b);
        (at.distance_squared(middle), middle * st.apart, (a as u32, b as u32))
    });
    round.sort_by(|p, q| p.0.total_cmp(&q.0));
    let spot = Vec2::new(x, z);
    round.iter().find(|&&(_, middle, _)| land(spot, middle)).map_or((round[0].2 .0 ^ ALONE, round[0].2 .1), |&(_, _, uv)| uv)
}

/// The number a tree of a stand picks its plant by (`choose`), by a number of the tree's own
/// (`coin`): the stand has one kind, two or three, as many as a number of its own draws by their
/// shares (`Stands::kinds`), and each kind is drawn by a number of its own; of two, the second is a
/// quarter to a half of its trees, by a number of the stand's, and of three, they are a half,
/// three tenths and a fifth of them. Two of its draws may give the same plant, and then it has
/// fewer kinds.
fn kind_coin(st: &Stands, (u, v): (u32, u32), coin: f32) -> f32 {
    let draw = |k: u32| hash3(u, v, DRAWS + k);
    let which = match choose(&[(1, st.kinds[0]), (2, st.kinds[1]), (3, st.kinds[2])], draw(0)) {
        Some(2) => (coin >= 0.75 - 0.25 * draw(1)) as u32,
        Some(3) => (coin >= 0.5) as u32 + (coin >= 0.8) as u32,
        _ => 0,
    };
    draw(2 + which)
}

/// Which of a catalogue's plants are trees (`TALL`), and how the trees stand together (`Stands`):
/// what a game's woods (`Woods`) and the showcase's real places (showcase/wilds.rs `each_slot`)
/// share.
#[derive(Clone)]
pub struct Standing {
    pub stands: Stands,
    pub tall: Vec<bool>,
}

impl Standing {
    pub fn of(cat: &Catalogue, lk: &Look) -> Standing {
        let tall = cat.plants.iter().map(|p| height(p.form, lk) * 0.5 * (p.size[0] + p.size[1]) >= TALL).collect();
        Standing { stands: lk.stands, tall }
    }

    /// The number a tree at a spot (in cells) picks its plant by, from a number of its own: of
    /// its stand's kinds (`stand_at`, `kind_coin`), its stand as the land between parts it from
    /// the next (`land`: `of_a_piece`).
    pub fn coin_at(&self, land: impl Fn(Vec2, Vec2) -> bool, (x, z): (f32, f32), coin: f32) -> f32 {
        kind_coin(&self.stands, stand_at(&self.stands, x, z, land), coin)
    }

    /// A kind of ground's trees and its low plants (`tall`), each with its share of the slots by
    /// these chances (`shares_of`): what a slot's tree is picked of (`pick`), and the low what a
    /// game's wood falls back on where no tree grows (`Woods::tall_or_low`).
    pub fn tall_and_low(&self, chances: &[f32]) -> [Vec<(usize, f32)>; 2] {
        let shares = shares_of(chances);
        let of = |t: bool| shares.iter().enumerate().filter(|&(i, &s)| s > 0.0 && self.tall[i] == t).map(|(i, &s)| (i, s)).collect();
        [of(true), of(false)]
    }

    /// The tree a slot at a spot (in cells) is of these trees (`tall_and_low`), by a number of its
    /// own: of its stand's kinds (`coin_at`, the land between parting the stands: `land`), each as
    /// often as it grows there.
    pub fn pick(&self, land: impl Fn(Vec2, Vec2) -> bool, trees: &[(usize, f32)], at: (f32, f32), coin: f32) -> Option<usize> {
        // (and no stand looked for where there is one tree or none to pick)
        choose(trees, if trees.len() > 1 { self.coin_at(land, at, coin) } else { coin })
    }
}

impl<'a> Woods<'a> {
    /// What a game's land grows, if it is a planet's (its field has years of the leaves:
    /// conditions.rs `of_land`); none on the island of old and on the showcase.
    pub fn of(field: &'a Field, cat: &'a Catalogue, lk: &Look) -> Option<Woods<'a>> {
        if !on_planet(field) {
            return None;
        }
        let outline = cat.plants.iter().map(|p| (vertices(p.form, lk) > PLAIN).then(|| Outline::of(p.form, lk))).collect();
        Some(Woods { field, cat, standing: Standing::of(cat, lk), outline, known: HashMap::new(), lands: HashMap::new() })
    }

    /// The place at a spot (in cells), as ragged as the ground's colours (`Field::ragged_place_at`).
    pub fn place_at(&self, x: f32, z: f32, coins: (f32, f32)) -> Option<usize> {
        self.field.ragged_place_at(x, z, coins)
    }

    /// A place's land (`Land`), worked out the first time it is asked for: its climate only then,
    /// as it takes a while.
    fn land_of(&mut self, place: usize) -> Land {
        let (cat, field) = (self.cat, self.field);
        *self.lands.entry(place).or_insert_with(|| {
            let p = &field.places[place];
            let c = p.climate();
            Land { lives: Site::ALL.into_iter().any(|s| cat.living_kept_on(&c, s).iter().any(|&ch| ch > 0.0)), salt: cat.salt_suits(&c), waters: p.waters() }
        })
    }

    /// What grows on a kind of ground at a place, by the sea or not (`spot`), worked out the
    /// first time it is asked for: its place's climate only then, as it takes a while.
    fn ground(&mut self, place: usize, site: Site, sea: bool) -> &OnGround {
        let Land { lives, salt, .. } = self.land_of(place);
        let (cat, field, standing) = (self.cat, self.field, &self.standing);
        // (by the sea as the rest of the place's land, where no plant of the salt would stand)
        let sea = sea && salt;
        self.known.entry((place, site.index(), sea)).or_insert_with(|| {
            let own = field.places[place].climate();
            let c = if sea { own.by_the_sea() } else { own };
            let [tall, low] = standing.tall_and_low(&cat.living_kept_on(&c, site));
            // (the ground as `Catalogue::covering` covers it: each plant's share of it its floor
            // and its open ground, as its habit has them, and what no plant takes the open ground)
            let shares = cat.shares_on(&c, site);
            let mut floor_and_open = [0.0, (1.0 - shares.iter().sum::<f32>()).max(0.0)];
            for (p, s) in cat.plants.iter().zip(shares) {
                let [floor, open] = habit(p.form).floor_and_open(site);
                floor_and_open = [floor_and_open[0] + s * floor, floor_and_open[1] + s * open];
            }
            OnGround { tall, low, under: cat.under_kept_on(&c, site), lives, floor_and_open }
        })
    }

    /// How far a slot of a game's wild land is the woods' floor and how far the open ground's
    /// grass, each over how far its kind of ground at its place is so by the plants' shares there
    /// (`Catalogue::shares_on`, which the ground's covers and flowers are worked out from:
    /// `Catalogue::covering`), as what stands on it makes it (`plant`, of the catalogue's; none in
    /// a gap): under a tree that makes a floor, its floor as far as that shows on its kind of
    /// ground, and the open ground the rest; under a heath or a mangrove neither; under an open
    /// plant, and in a gap, the open ground (`living::Habit::floor_and_open`). So a wood's slots
    /// are its floor and a glade's and a pasture's the open ground, each as much over its mean as
    /// its place has less of it; and 1, the mean, where the place has none of it (sites.rs
    /// `SiteGrid::floors`, the shader's `floor_tex`).
    pub fn floor_at(&mut self, place: usize, site: Site, sea: bool, plant: Option<usize>) -> [f32; 2] {
        let cat = self.cat;
        let of = self.ground(place, site, sea).floor_and_open;
        let laid = plant.map_or([0.0, 1.0], |p| habit(cat.plants[p].form).floor_and_open(site));
        std::array::from_fn(|k| if of[k] > 1e-3 { laid[k] / of[k] } else { 1.0 })
    }

    /// The same of a slot nothing stands on, at a spot (in cells), its place along a cell's ragged
    /// edge by the slot's own numbers (`place_at`); none off the places' land.
    pub fn gap_at(&mut self, g: &Ground, (x, z): (f32, f32), coins: (f32, f32)) -> Option<[f32; 2]> {
        let place = self.place_at(x, z, coins)?;
        let (site, sea) = self.spot(g, x, z, place)?;
        Some(self.floor_at(place, site, sea, None))
    }

    /// What a spot's kind of ground is, at its place (sites.rs `site_at`), and whether it lies by
    /// the sea, its ground salt (sites.rs `by_the_sea`), where a plant of the salt stands
    /// (`living::Plant::salt`): a lake's shores and a river's are fresh, and the land of a place
    /// none of whose plants is of the salt is as fresh by the sea as away from it.
    pub fn spot(&mut self, g: &Ground, x: f32, z: f32, place: usize) -> Option<(Site, bool)> {
        let Land { salt, waters, .. } = self.land_of(place);
        let site = crate::sites::site_at(g, x, z, waters)?;
        Some((site, salt && crate::sites::by_the_sea(g, x, z, waters)))
    }

    /// The tree on a slot of a wood or a field at a spot (in cells), by a number of its own (0 to
    /// 1): of its stand's kinds (`stand_at`, `kind_coin`, the stands parted by the land between:
    /// `land`, `of_a_piece`), each one of the tall plants that grow on its ground, each as often as
    /// it grows there, or, where none does, one of the low.
    pub fn tree(&mut self, land: impl Fn(Vec2, Vec2) -> bool, place: usize, site: Site, sea: bool, (x, z): (f32, f32), coin: f32) -> Grows {
        // (and no stand looked for where there is one plant or none to pick: `choose`)
        let on = self.ground(place, site, sea);
        let many = on.tall.len() > 1 || (on.tall.is_empty() && on.low.len() > 1);
        let coin = if many { self.standing.coin_at(land, (x, z), coin) } else { coin };
        self.tall_or_low(place, site, sea, coin)
    }

    /// One of the tall plants that grow on a kind of ground at a place, by a number from 0 to 1,
    /// each as often as it grows there, or, where none does, one of the low.
    fn tall_or_low(&mut self, place: usize, site: Site, sea: bool, coin: f32) -> Grows {
        let on = self.ground(place, site, sea);
        match choose(&on.tall, coin).or_else(|| choose(&on.low, coin)) {
            Some(plant) => Grows::Plant { plant, place },
            None if on.lives => Grows::Bare,
            None => Grows::Island,
        }
    }

    /// The bush on a slot of a heath or of the scrub at a wood's edge: one of the low plants that
    /// grow on its ground.
    pub fn bush(&mut self, place: usize, site: Site, sea: bool, coin: f32) -> Grows {
        let on = self.ground(place, site, sea);
        match choose(&on.low, coin) {
            Some(plant) => Grows::Plant { plant, place },
            None if on.lives => Grows::Bare,
            None => Grows::Island,
        }
    }

    /// What stands under a wood's tree (`plant`, of the catalogue's, at `place`) on its kind of
    /// ground: a plant of the woods' floor that grows there, each as often as it does under the
    /// trees there, or nothing; nothing under a tree that makes no floor (`Catalogue::under`). Each
    /// plant of the floor goes by its own number (`coin`, by its place in the catalogue).
    pub fn under(&mut self, place: usize, site: Site, sea: bool, plant: usize, coin: impl Fn(usize) -> f32) -> Option<usize> {
        let cat = self.cat;
        let on = self.ground(place, site, sea);
        cat.under(plant, &on.under, coin)
    }

    /// The catalogue's plant drawn at a slot: its form, and a size between its least and its most
    /// by a number of the slot's own, as much over or under that as the game's tree there is over
    /// or under the island's middle size (`scale`, `TYPICAL`).
    pub fn drawn(&self, plant: usize, coin: f32, scale: f32, tint: f32, turn: f32) -> Plant {
        let p = &self.cat.plants[plant];
        Plant { form: p.form, size: (p.size[0] + (p.size[1] - p.size[0]) * coin) * scale / TYPICAL, tint, turn }
    }

    /// A stand's year, drawn so by `in_year`: in leaf the year round where its row keeps its leaves
    /// by a number of the slot's own (`keep`, `living::Plant::keeps`: the Christmas, the sword and
    /// the hard ferns' fronds green through the winter); else the year its place's trees whose
    /// roots reach as deep as its row's go by, by another (`year`, `conditions::LeafYears::tree`:
    /// where the place's year has two lows about as low, as many by each as its share, and
    /// Tadoba's teak by the store its roots reach).
    pub fn year_of(&self, plant: usize, keep: f32, place: usize, year: f32) -> LeafYear {
        let p = &self.cat.plants[plant];
        if p.keeps(keep) { LeafYear::Always } else { self.field.leaf.tree(place, p.own(), year) }
    }

    /// Draw one of the catalogue's plants (`drawn`) standing at `at`: its model, or its outline
    /// where that is heavier than a game draws (`PLAIN`).
    pub fn draw(&self, green: &mut Greenery, at: Vec3, plant_no: usize, one: &Plant, pal: &Palette) {
        match &self.outline[plant_no] {
            Some(o) => o.draw(green, at, one.size, one.tint, one.turn),
            None => plant(green, &Stand::level(at, 0.0), one, pal),
        }
    }
}

/// Whether a land's field is a planet's, whose woods are the catalogue's (`Woods::of`).
pub fn on_planet(field: &Field) -> bool {
    !field.leaf.of.is_empty()
}

/// A broadleaf's year at a spot, by a number of its own (`v`): its place's on a game's land
/// (`conditions::Field::leaf_at`, the one or the other of two where its year has two lows), or,
/// on the island of old, one of the island's groups (`leaf_group`).
pub fn year_at(g: &Ground, x: f32, z: f32, v: f32) -> LeafYear {
    g.conditions.leaf_at(x, z, v).unwrap_or(LeafYear::Group(leaf_group(v)))
}

/// Put a tree's or a garden's meshes, drawn already, into the year's trees by a broadleaf's year
/// (`in_year`).
pub fn put(trees: &mut [Greenery; LEAF_GROUPS], year: LeafYear, green: Greenery) {
    in_year(trees, year, |t| {
        let Greenery { evergreen, leaves, bare, blossom } = green;
        t.evergreen.append(evergreen);
        t.leaves.append(leaves);
        t.bare.append(bare);
        t.blossom.append(blossom);
    })
}

/// Draw a tree, a bush or a house's garden into the year's trees by a broadleaf's year: into its
/// group's meshes; where its leaves are out the year round, its leaves with the evergreens and its
/// bare limbs not at all; where they never come out, its bare limbs with the evergreens and its
/// leaves not at all. (A tree's flowers are not drawn in a game.)
pub fn in_year<R>(trees: &mut [Greenery; LEAF_GROUPS], year: LeafYear, draw: impl FnOnce(&mut Greenery) -> R) -> R {
    match year {
        LeafYear::Group(k) => draw(&mut trees[k % LEAF_GROUPS]),
        LeafYear::Always | LeafYear::Never => {
            let mut one = Greenery::default();
            let r = draw(&mut one);
            let Greenery { evergreen, leaves, bare, .. } = one;
            trees[0].evergreen.append(evergreen);
            trees[0].evergreen.append(if year == LeafYear::Always { leaves } else { bare });
            r
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conditions::LeafYears;
    use std::collections::HashSet;

    /// A game's land of the catalogue's places, a cell to each, with its years of the leaves.
    fn land_of(names: &[&str]) -> Field {
        let cat = Catalogue::standard();
        let mut field = Field::new(names.len(), 1);
        for (x, n) in names.iter().enumerate() {
            field.lay(x, 0, cat.places.iter().find(|p| p.name == *n).unwrap(), 1.0);
        }
        field.leaf = LeafYears::of(&field, cat, LEAF_GROUPS);
        field
    }

    /// The outline of a plant heavier than a game draws (`PLAIN`) is drawn with no more than that,
    /// and stands about as tall as its model, nearly as wide, and of the same kind: its leaves
    /// fall where the model's do and it has bare limbs where the model has; a hemlock's and a
    /// holly's narrow to a point and a palm's, an acacia's and a stone pine's spread flat.
    #[test]
    fn a_heavy_plant_is_drawn_as_its_outline() {
        let look = Look::standard();
        let reach = |g: &Greenery| [&g.evergreen, &g.leaves].iter().flat_map(|b| b.pos.iter()).map(|p| p[0].hypot(p[2])).fold(0.0, f32::max);
        let top = |g: &Greenery| g.parts().iter().flat_map(|b| b.pos.iter()).map(|p| p[1]).fold(0.0, f32::max);
        let mut heavy = 0;
        for form in Form::ALL.into_iter().filter(|&f| vertices(f, &look) > PLAIN) {
            heavy += 1;
            let (whole, o) = (model(form, &look), Outline::of(form, &look));
            let mut drawn = Greenery::default();
            o.draw(&mut drawn, Vec3::ZERO, 1.0, 0.5, 0.0);
            let name = form.name();
            assert!(o.vertices() <= PLAIN, "{name}: {} vertices", o.vertices());
            assert!((top(&drawn) - height(form, &look)).abs() <= 0.12 * height(form, &look) + 0.004, "{name}: {} tall, not {}", top(&drawn), height(form, &look));
            let (wide, was) = (reach(&drawn), reach(&whole));
            assert!(wide > 0.5 * was && wide < 1.1 * was, "{name}: {wide} wide, not {was}");
            assert_eq!(drawn.leaves.is_empty(), whole.leaves.is_empty(), "{name}: its leaves");
            assert_eq!(drawn.bare.is_empty(), whole.bare.is_empty(), "{name}: its bare limbs");
        }
        assert!(heavy > 50, "{heavy}");
        let crown = |f: Form| Outline::of(f, &look).crown.unwrap();
        for f in [Form::Hemlock, Form::Holly] {
            assert!(crown(f).cone, "{}", f.name());
        }
        for f in [Form::Palm, Form::Acacia, Form::StonePine] {
            assert!(!crown(f).cone && crown(f).hy < crown(f).r, "{}", f.name());
        }
    }

    /// A game draws a plant as its model where that is light enough (`PLAIN`), the oak's, and as
    /// its outline where it is not, the samaúma's.
    #[test]
    fn a_game_draws_its_light_plants_whole_and_its_heavy_in_outline() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let field = land_of(&["Manaus"]);
        let w = Woods::of(&field, cat, &look).unwrap();
        for (name, form) in [("oak", Form::Oak), ("samaúma", Form::Samauma)] {
            let i = cat.plants.iter().position(|p| p.form == form).unwrap_or_else(|| panic!("no {name}"));
            let mut g = Greenery::default();
            w.draw(&mut g, Vec3::ZERO, i, &w.drawn(i, 0.5, TYPICAL, 0.5, 0.0), &look);
            let n: usize = [&g.evergreen, &g.leaves, &g.bare].iter().map(|b| b.pos.len()).sum();
            let whole = vertices(form, &look);
            if whole > PLAIN {
                assert_eq!(n, Outline::of(form, &look).vertices(), "{name}");
            } else {
                assert_eq!(n, whole, "{name}");
            }
        }
    }

    fn plant_named(name: &str) -> usize {
        Catalogue::standard().plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"))
    }

    /// Which of the catalogue's plants are a game's trees and which its bushes (`TALL`): the
    /// woods' oaks and spruces, the savanna's acacias, the palms and the rainforest's giants
    /// stand tall; the dwarf willows and birches, the bogs' shrubs, Doñana's heath and its
    /// halimium low. And none is a tree on the island of old, whose field has no places.
    #[test]
    fn the_tall_plants_are_the_trees_and_the_low_the_bushes() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let field = land_of(&["Coalbrookdale"]);
        let w = Woods::of(&field, cat, &look).unwrap();
        for n in ["oak", "spruce", "acacia", "palm", "rainforest giant", "date palm", "sundari"] {
            assert!(w.standing.tall[plant_named(n)], "{n} is low");
        }
        for n in ["dwarf willow and birch", "bog shrubs", "heath and gorse", "halimium and rosemary"] {
            assert!(!w.standing.tall[plant_named(n)], "{n} is tall");
        }
        assert!(Woods::of(&Field::new(4, 4), cat, &look).is_none());
    }

    /// A tree on a game's land is one of the tall plants that grow on its ground at its place,
    /// each as often as it grows there (`Catalogue::living_kept_on`, the rare ones left out), and a
    /// bush one of the low; where no tall plant grows, as on Svalbard's tundra, the wood is of what
    /// does; and a place's own number gives the same plant every time. Over many stands, each kind
    /// stands as often as it grows there, whatever stands its trees are in (`kind_coin`).
    #[test]
    fn a_game_s_trees_are_what_grows_on_their_ground_at_their_place() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let field = land_of(&["Coalbrookdale", "Svalbard"]);
        let mut w = Woods::of(&field, cat, &look).unwrap();
        for (place, site) in [(0, Site::Fresh), (0, Site::Wet), (1, Site::Fresh)] {
            let shares = shares_of(&cat.living_kept_on(&field.places[place].climate(), site));
            let any_tall = shares.iter().enumerate().any(|(i, &s)| s > 0.0 && w.standing.tall[i]);
            let mut count = vec![0usize; cat.plants.len()];
            // a tree to a stand, each well apart from the last
            let n = 20000;
            for i in 0..n {
                let (at, coin) = ((1.37 * i as f32 + 0.2, 0.5), (i as f32 * 0.618_034).fract());
                let Grows::Plant { plant, place: on } = w.tree(|_, _| true, place, site, false, at, coin) else { panic!("nothing grows on {site:?} at {}", field.places[place].name) };
                assert_eq!(on, place);
                assert!(shares[plant] > 0.0 && w.standing.tall[plant] == any_tall, "{} on {site:?}", cat.plants[plant].name);
                assert_eq!(w.tree(|_, _| true, place, site, false, at, coin), Grows::Plant { plant, place });
                count[plant] += 1;
            }
            let all: f32 = shares.iter().enumerate().filter(|&(i, _)| w.standing.tall[i] == any_tall).map(|(_, s)| s).sum();
            for (i, &c) in count.iter().enumerate().filter(|&(_, &c)| c > 0) {
                let want = shares[i] / all;
                assert!((c as f32 / n as f32 - want).abs() < 0.015, "{}: {c} of {n} for a share of {want}", cat.plants[i].name);
            }
            if place == 1 {
                assert!(!any_tall, "Svalbard grows trees");
            }
            if let Grows::Plant { plant, .. } = w.bush(place, site, false, 0.5) {
                assert!(!w.standing.tall[plant]);
            }
        }
    }

    /// A game's wood stands in stands (Lexi 148, 158): with the look's shares, half of them of one
    /// kind of tree and half of two, and none of more; and where they are all of three, of three
    /// or fewer. A stand of two or three may draw the same tree twice, and is then of fewer, as
    /// often as the trees' shares say: of Coalbrookdale's fresh ground's trees, a stand of two
    /// draws one twice as often as the sum of their shares squared.
    #[test]
    fn a_game_s_wood_stands_in_stands_of_one_kind_of_tree_or_a_few() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        assert_eq!(look.stands.kinds, [0.5, 0.5, 0.0]);
        let field = land_of(&["Coalbrookdale"]);
        let mut w = Woods::of(&field, cat, &look).unwrap();
        let shares = shares_of(&cat.living_kept_on(&field.places[0].climate(), Site::Fresh));
        let all: f32 = shares.iter().enumerate().filter(|&(i, _)| w.standing.tall[i]).map(|(_, s)| s).sum();
        let p: Vec<f32> = shares.iter().enumerate().filter(|&(i, &s)| s > 0.0 && w.standing.tall[i]).map(|(_, s)| s / all).collect();
        assert!(p.len() >= 3, "{} trees", p.len());
        let twice: f32 = p.iter().map(|s| s * s).sum();
        // all three different: six ways round, each of three different trees
        let n = p.len();
        let thrice_apart: f32 = 6.0 * (0..n).flat_map(|a| (a + 1..n).flat_map(move |b| (b + 1..n).map(move |c| (a, b, c)))).map(|(a, b, c)| p[a] * p[b] * p[c]).sum::<f32>();
        for (kinds, most, want) in [(look.stands.kinds, 2, 0.5 * (1.0 - twice)), ([0.0, 0.0, 1.0], 3, thrice_apart)] {
            let st = Stands { kinds, ..look.stands };
            let (stands, mut full) = (2000, 0);
            for s in 0..stands {
                let grows: HashSet<usize> = (0..200)
                    .map(|t| match w.tall_or_low(0, Site::Fresh, false, kind_coin(&st, (s, 7), (t as f32 + 0.5) / 200.0)) {
                        Grows::Plant { plant, .. } => plant,
                        other => panic!("{other:?}"),
                    })
                    .collect();
                assert!(grows.len() <= most, "a stand of {} kinds for {kinds:?}", grows.len());
                full += (grows.len() == most) as usize;
            }
            let got = full as f32 / stands as f32;
            assert!((got - want).abs() < 0.04, "{got} of the stands are of {most} kinds for {kinds:?}, and {want} should be");
        }
    }

    /// A game's stands are a kilometre or two across (a line over the land crosses one every 600
    /// metres to 2 kilometres), and a tree stands over its stand's edge into
    /// the next by no more than the look's blend, in all: along the line, a spot's trees are of one
    /// stand away from an edge and of two near one, for about as far as that each side of it; with
    /// no blend, of one everywhere.
    #[test]
    fn a_game_s_stands_blend_along_their_edges() {
        let look = Look::standard();
        for blend in [look.stands.blend, 0.0] {
            let st = Stands { blend, ..look.stands };
            let (steps, length) = (2000, 20.0);
            let (mut mixed, mut seen) = (0, HashSet::new());
            for i in 0..steps {
                let x = 3.0 + length * i as f32 / steps as f32;
                let here: HashSet<(u32, u32)> = (0..24).map(|t| stand_at(&st, x + t as f32 * 1e-4, 5.3, |_, _| true)).collect();
                mixed += (here.len() > 1) as usize;
                seen.extend(here);
            }
            let along = length / seen.len() as f32;
            assert!((0.3..=1.0).contains(&along), "a stand every {along} cells along the line");
            let share = mixed as f32 / steps as f32;
            if blend > 0.0 {
                assert!((0.1..=0.6).contains(&share), "{share} of the line where two stands meet");
            } else {
                assert!(share < 0.02, "{share} of the line where two stands meet, with no blend");
            }
        }
    }

    /// A stand ends where the land between parts it (`stand_at`'s `land`; Lexi's Considering 4):
    /// with a river along x = 10, no stand has trees on both its banks, where with none many do;
    /// a spot further from the river than a stand's middle can be from its trees is of the stand it
    /// was; and on a strip between two rivers narrower than a stand, a spot is of a stand whose
    /// middle is on the strip, or of one of its own (`ALONE`), and some of each.
    #[test]
    fn a_stand_ends_where_the_land_between_parts_it() {
        let st = Look::standard().stands;
        let river = |a: Vec2, b: Vec2| (a.x < 10.0) == (b.x < 10.0);
        let (mut banks, mut over) = ([HashSet::new(), HashSet::new()], [HashSet::new(), HashSet::new()]);
        for i in 0..20000 {
            let (x, z) = (6.0 + 8.0 * hash3(i, 1, 147), 40.0 * hash3(i, 2, 147));
            let (parted, whole) = (stand_at(&st, x, z, river), stand_at(&st, x, z, |_, _| true));
            banks[(x >= 10.0) as usize].insert(parted);
            over[(x >= 10.0) as usize].insert(whole);
            if (x - 10.0).abs() > 2.0 * st.apart {
                assert_eq!(parted, whole, "at {x}, {z}");
            }
        }
        assert!(banks[0].is_disjoint(&banks[1]));
        let both = over[0].intersection(&over[1]).count();
        assert!(both > 20, "{both} stands on both banks with no river");
        let strip = |p: Vec2| (10.0..10.3).contains(&p.x);
        let (mut alone, mut on) = (0, 0);
        for i in 0..5000 {
            let (x, z) = (10.0 + 0.3 * hash3(i, 3, 147), 40.0 * hash3(i, 4, 147));
            let (u, v) = stand_at(&st, x, z, |a, b| strip(a) == strip(b));
            if u & ALONE != 0 {
                alone += 1;
            } else {
                let middle = middle(u as i32, v as i32) * st.apart;
                assert!(strip(middle), "at {x}, {z}: a stand whose middle is at {middle}");
                on += 1;
            }
        }
        assert!(alone > 100 && on > 100, "{alone} of a stand of their own, {on} of one on the strip");
    }

    /// A game's woods' floor lies under its trees and the open ground in the gaps between them,
    /// each over how much of its kind of ground at its place the plants' shares make it
    /// (`Woods::floor_at`): over the plants by their shares and the gaps, each comes to one, its
    /// mean; under Coalbrookdale's oaks on its fresh ground the floor is all and the open ground
    /// none, and in a gap the other way about; on its rock, where an oak's floor shows little
    /// (`living::FLOOR`), the open ground as well; under its heath neither; and Svalbard's
    /// tundra, which has no woods' floor, is at its mean of the floor everywhere.
    #[test]
    fn a_game_s_woods_floor_lies_under_its_trees_and_the_open_ground_between_them() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let field = land_of(&["Coalbrookdale", "Svalbard"]);
        let mut w = Woods::of(&field, cat, &look).unwrap();
        for (place, site) in [(0, Site::Fresh), (0, Site::Rock), (0, Site::Dry), (1, Site::Fresh)] {
            let shares = cat.shares_on(&field.places[place].climate(), site);
            let gaps = (1.0 - shares.iter().sum::<f32>()).max(0.0);
            let mut mean = w.floor_at(place, site, false, None).map(|v| v * gaps);
            for (p, &s) in shares.iter().enumerate().filter(|(_, s)| **s > 0.0) {
                let [floor, open] = w.floor_at(place, site, false, Some(p));
                mean = [mean[0] + s * floor, mean[1] + s * open];
            }
            assert!(mean.iter().all(|m| (m - 1.0).abs() < 1e-3), "{} {site:?}: {mean:?}", field.places[place].name);
        }
        let (oak, heath) = (plant_named("oak"), plant_named("heath and gorse"));
        let ([floor, open], gap) = (w.floor_at(0, Site::Fresh, false, Some(oak)), w.floor_at(0, Site::Fresh, false, None));
        assert!(floor > 1.0 && open == 0.0 && gap[0] == 0.0 && gap[1] > 1.0, "under an oak {floor}, {open}; in a gap {gap:?}");
        let rock = w.floor_at(0, Site::Rock, false, Some(oak));
        assert!(rock[0] > 0.0 && rock[1] > 0.0, "under an oak on the rock {rock:?}");
        assert_eq!(w.floor_at(0, Site::Dry, false, Some(heath)), [0.0, 0.0]);
        assert_eq!(w.floor_at(1, Site::Fresh, false, None)[0], 1.0);
    }

    /// Under a game's wood's tree stands a plant of its floor where its place grows one there,
    /// each as often as it does under the trees there (`Catalogue::under_kept_on`), and the same
    /// for the same numbers; nothing under a plant that makes no floor, and nothing where the
    /// place has no plant of the woods' floor: Coalbrookdale's oaks have their hollies and hazels
    /// under them, its heath nothing, and Svalbard's tundra nothing at all.
    #[test]
    fn a_game_s_wood_has_its_floor_under_its_trees() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let field = land_of(&["Coalbrookdale", "Svalbard"]);
        let mut w = Woods::of(&field, cat, &look).unwrap();
        let (oak, heath) = (plant_named("oak"), plant_named("heath and gorse"));
        let shares = shares_of(&cat.under_kept_on(&field.places[0].climate(), Site::Fresh));
        let n = 4000;
        let mut count = vec![0usize; cat.plants.len()];
        for i in 0..n {
            let coin = |p: usize| crate::fields::hash3(i, p as u32, 11);
            if let Some(u) = w.under(0, Site::Fresh, false, oak, coin) {
                assert!(cat.plants[u].grows_in.under(), "{}", cat.plants[u].name);
                assert_eq!(w.under(0, Site::Fresh, false, oak, coin), Some(u));
                count[u] += 1;
            }
            assert_eq!(w.under(0, Site::Fresh, false, heath, coin), None);
            assert_eq!(w.under(1, Site::Fresh, false, oak, coin), None);
        }
        for (i, &want) in shares.iter().enumerate() {
            let got = count[i] as f32 / n as f32;
            assert!((got - want).abs() < 0.03, "{}: {got} under the oaks for a share of {want}", cat.plants[i].name);
        }
        assert!(count[plant_named("hazel")] > 0 && count[plant_named("holly")] > 0);
    }

    /// A stand whose row keeps its leaves the year round (`Woods::year_of`, round 106: the
    /// Christmas, the sword and the hard ferns) goes in leaf the year round, as many of the row's
    /// as it says, its fronds among the evergreens and none lying dead; the rest, and every stand
    /// of a row that says nothing, in their place's year.
    #[test]
    fn a_game_s_evergreen_ferns_keep_their_fronds_through_the_winter() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let field = land_of(&["Pittsburgh"]);
        let w = Woods::of(&field, cat, &look).unwrap();
        let (ferns, oak) = (plant_named("christmas, cinnamon and ostrich ferns"), plant_named("oak and hickory"));
        let year = field.leaf.of[0];
        assert!(matches!(year, LeafYear::Group(_)));
        let n = 4000;
        let kept = (0..n).filter(|&i| w.year_of(ferns, crate::fields::hash3(i, 6, 3), 0, crate::fields::hash3(i, 8, 3)) == LeafYear::Always).count();
        assert!((0.66..0.74).contains(&(kept as f32 / n as f32)), "{kept} of {n}");
        assert!((0..n).all(|i| w.year_of(oak, crate::fields::hash3(i, 6, 3), 0, crate::fields::hash3(i, 8, 3)) == year));
        assert_eq!(w.year_of(ferns, 0.9, 0, 0.5), year);
        // (drawn so, its fronds green and none dead)
        let mut trees: [Greenery; LEAF_GROUPS] = Default::default();
        in_year(&mut trees, w.year_of(ferns, 0.1, 0, 0.5), |t| w.draw(t, Vec3::ZERO, ferns, &w.drawn(ferns, 0.5, TYPICAL, 0.5, 0.0), &look));
        assert!(trees.iter().all(|t| t.leaves.pos.is_empty() && t.bare.pos.is_empty()) && trees[0].evergreen.pos.len() > 20);
    }

    /// A tree goes into its year's group's meshes; where its leaves are out the year round, its
    /// leaves go with the evergreens and its bare limbs not at all; where they never come out, its
    /// bare limbs go with the evergreens and its leaves not at all.
    #[test]
    fn a_tree_is_drawn_into_its_year_s_meshes() {
        let look = Look::standard();
        let oak = |t: &mut Greenery| isostate_gen::trees::tree(t, &Stand::level(Vec3::ZERO, 0.0), &isostate_gen::trees::Tree { species: isostate_gen::trees::Species::Broadleaf, size: 1.0, tint: 0.5, turn: 0.0 }, &look);
        let mut one = Greenery::default();
        oak(&mut one);
        let n = |b: &isostate_gen::MeshBuf| b.pos.len();
        let (stem, leaves, bare) = (n(&one.evergreen), n(&one.leaves), n(&one.bare));
        assert!(stem > 0 && leaves > 0 && bare > 0);
        for (year, want) in [(LeafYear::Group(2), [0, 0, 0, 0]), (LeafYear::Always, [stem + leaves, 0, 0, 0]), (LeafYear::Never, [stem + bare, 0, 0, 0])] {
            let mut trees: [Greenery; LEAF_GROUPS] = Default::default();
            in_year(&mut trees, year, oak);
            let green: Vec<usize> = trees.iter().map(|t| n(&t.evergreen)).collect();
            match year {
                LeafYear::Group(k) => {
                    assert_eq!((n(&trees[k].evergreen), n(&trees[k].leaves), n(&trees[k].bare)), (stem, leaves, bare));
                    assert_eq!(trees.iter().map(|t| n(&t.leaves)).sum::<usize>(), leaves);
                }
                _ => {
                    assert_eq!(green, want);
                    assert!(trees.iter().all(|t| t.leaves.pos.is_empty() && t.bare.pos.is_empty()));
                }
            }
            // and the same drawn already and put
            let mut put_in: [Greenery; LEAF_GROUPS] = Default::default();
            let mut drawn = Greenery::default();
            oak(&mut drawn);
            put(&mut put_in, year, drawn);
            assert_eq!(put_in.iter().map(|t| (n(&t.evergreen), n(&t.leaves), n(&t.bare))).collect::<Vec<_>>(), trees.iter().map(|t| (n(&t.evergreen), n(&t.leaves), n(&t.bare))).collect::<Vec<_>>());
        }
    }
}
