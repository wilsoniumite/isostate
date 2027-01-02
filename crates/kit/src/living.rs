//! Trees, animals and people.
//!
//! A tree is a faceted crown on a trunk. An animal is told by its outline: how long, how
//! high at the shoulder, how long in the neck, and what it wears on its head.

use crate::blocks::*;
use crate::{AnimalState, Ink, PersonState, TreeState};
use base::{Key, key_of};
use facts::PlantShape;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

// ---------------------------------------------------------------------------- trees

pub(crate) fn tree_size(shape: PlantShape, tall: u16, state: TreeState) -> [f32; 3] {
    let usual = match shape {
        PlantShape::Conifer => 18.0,
        PlantShape::Broadleaf => 15.0,
        PlantShape::Palm => 14.0,
        PlantShape::Umbrella => 9.0,
        PlantShape::Mangrove => 7.0,
        PlantShape::Cactus => 4.0,
        PlantShape::Shrub => 2.0,
        PlantShape::Fern => 1.2,
        PlantShape::Reed => 1.8,
        PlantShape::Grass => 0.8,
        PlantShape::Flower | PlantShape::Heath => 0.4,
    };
    let t = dm(tall, usual).max(0.2);
    let wide = match shape {
        PlantShape::Conifer => t * 0.34,
        PlantShape::Broadleaf => t * 0.62,
        PlantShape::Palm => t * 0.45,
        PlantShape::Umbrella => t * 1.05,
        PlantShape::Mangrove => t * 0.8,
        PlantShape::Cactus => t * 0.45,
        PlantShape::Shrub | PlantShape::Fern => t * 1.2,
        PlantShape::Reed => 1.4,
        PlantShape::Grass | PlantShape::Flower | PlantShape::Heath => (t * 2.5).max(1.0),
    };
    match state {
        TreeState::Stump => [(t * 0.05).max(0.3), (t * 0.05).max(0.3), (t * 0.04).max(0.25)],
        // A stack of logs, as long as people can saw and load.
        TreeState::Stack => [6.0, 3.0, 2.0],
        TreeState::Young => [wide * 0.4, wide * 0.4, t * 0.35],
        _ => [wide, wide, t],
    }
}

pub(crate) fn tree(b: &mut Blocks, shape: PlantShape, tall: u16, hard: bool, state: TreeState, turn: u8) {
    let [w, d, t] = tree_size(shape, tall, state);
    let o = Vec3::ZERO;
    // Whoever puts a whole year together asks for its parts one by one.
    let state = if let TreeState::Year { .. } = state { TreeState::Leaf } else { state };
    match state {
        TreeState::Stump => return b.drum(o, w, w * 0.85, t, b.sides(6), Ink::Bark, Some(Ink::Timber)),
        TreeState::Stack => {
            for (row, logs) in [(0, 4), (1, 3), (2, 2)] {
                for i in 0..logs {
                    let z = (i as f32 - (logs - 1) as f32 / 2.0) * d / 4.0;
                    let y = t * (0.17 + 0.3 * row as f32);
                    b.bar(vec3(-w / 2.0, y, z), vec3(w / 2.0, y, z), t * 0.32, if (row + i) % 2 == 0 { Ink::Bark } else { Ink::DarkTimber });
                }
            }
            return;
        }
        _ => {}
    }
    // A little taller or shorter than its neighbour, and never leaning.
    let t = t * (0.9 + 0.03 * turn as f32);
    let leaf = match state {
        TreeState::Autumn => [Ink::Russet, Ink::Straw, Ink::Amber, Ink::Rust][turn as usize % 4],
        TreeState::InFlower => Ink::Blossom,
        _ if hard => if turn % 3 == 0 { Ink::Leaf } else { Ink::DarkLeaf },
        _ => if turn % 3 == 0 { Ink::PaleLeaf } else { Ink::Leaf },
    };
    let bare = state == TreeState::Bare;
    let trunk = (t * 0.035).max(0.12);
    match shape {
        PlantShape::Conifer => {
            b.drum(o, trunk * 1.6, trunk, t * 0.3, 5, Ink::Bark, None);
            if bare {
                // A larch in winter, or a dead spruce.
                return twigs(b, t, w, trunk, turn);
            }
            let ink = if state == TreeState::Autumn { Ink::Straw } else { Ink::Needle };
            let tiers = if b.far() { 1 } else if b.near() { 4 } else { 2 };
            for i in 0..tiers {
                let u = i as f32 / tiers as f32;
                let low = t * (0.14 + 0.8 * u);
                let high = if i + 1 == tiers { t } else { low + t * 1.25 / tiers as f32 };
                b.drum(Vec3::Y * low, w * (1.0 - 0.75 * u), 0.0, (high - low).min(t - low), b.sides(8), ink, None);
            }
        }
        PlantShape::Broadleaf => {
            b.drum(o, trunk * 1.8, trunk * 1.2, t * 0.45, 5, Ink::Bark, None);
            if bare {
                return twigs(b, t, w, trunk, turn);
            }
            crown(b, Vec3::Y * t * 0.28, w, t * 0.72, leaf);
            if b.near() {
                // One smaller lump at the side, so that no two are round alike.
                let a = turn as f32 / 8.0 * TAU;
                crown(b, vec3(a.cos() * w * 0.28, t * 0.3, a.sin() * w * 0.28), w * 0.55, t * 0.4, leaf);
            }
        }
        PlantShape::Palm => {
            b.drum(o, trunk * 1.5, trunk, t * 0.9, 5, Ink::Bark, None);
            fronds(b, Vec3::Y * t * 0.9, w * 0.5, t * 0.1, if b.near() { 8 } else { 5 }, Ink::Leaf, turn);
        }
        PlantShape::Umbrella => {
            b.drum(o, trunk * 1.8, trunk * 1.4, t * 0.6, 5, Ink::Bark, None);
            if bare {
                return twigs(b, t, w, trunk, turn);
            }
            for a in [0.6, 2.7, 4.8] {
                b.bar(Vec3::Y * t * 0.5, vec3((a + turn as f32).cos() * w * 0.3, t * 0.8, (a + turn as f32).sin() * w * 0.3), trunk, Ink::Bark);
            }
            let sides = b.sides(9);
            b.drum(Vec3::Y * t * 0.76, w * 0.75, w, t * 0.1, sides, Ink::DarkLeaf, None);
            b.drum(Vec3::Y * t * 0.86, w, w * 0.5, t * 0.14, sides, Ink::Leaf, Some(Ink::Leaf));
        }
        PlantShape::Mangrove => {
            let legs = if b.far() { 3 } else { 6 };
            for i in 0..legs {
                let a = i as f32 * TAU / legs as f32;
                b.bar(vec3(a.cos() * w * 0.3, 0.0, a.sin() * w * 0.3), Vec3::Y * t * 0.35, trunk, Ink::Bark);
            }
            crown(b, Vec3::Y * t * 0.3, w, t * 0.7, Ink::DarkLeaf);
        }
        PlantShape::Cactus => {
            let thick = t * 0.13;
            b.drum(o, thick, thick * 0.9, t, b.sides(7), Ink::Needle, Some(Ink::Needle));
            for (side, y) in [(-1.0, 0.4), (1.0, 0.55)] {
                let arm = vec3(side * w * 0.42, t * y, 0.0);
                b.bar(Vec3::Y * t * y, arm, thick * 0.7, Ink::Needle);
                b.bar(arm, arm + Vec3::Y * t * 0.28, thick * 0.7, Ink::Needle);
            }
        }
        PlantShape::Shrub | PlantShape::Heath => {
            let ink = match (shape, state) {
                (_, TreeState::Bare) => Ink::Bark,
                (PlantShape::Heath, TreeState::Autumn) => Ink::Rust,
                (PlantShape::Heath, _) => Ink::Blossom,
                _ => leaf,
            };
            b.dome(o, w, t, b.sides(7), ink);
        }
        PlantShape::Fern => fronds(b, o, w * 0.5, t, if b.near() { 7 } else { 4 }, leaf, turn),
        PlantShape::Grass | PlantShape::Reed | PlantShape::Flower => {
            let ink = match (shape, state) {
                (PlantShape::Flower, TreeState::Leaf) => Ink::Leaf,
                (_, TreeState::Autumn | TreeState::Bare) => Ink::DryGrass,
                (PlantShape::Reed, _) => Ink::Straw,
                _ => Ink::Grass,
            };
            let blades = if b.far() { 1 } else if b.near() { 7 } else { 3 };
            for i in 0..blades {
                let a = (i as f32 + turn as f32 * 0.37) * 2.4;
                let r = w * 0.4 * ((i as f32 + 0.5) / blades as f32).sqrt() * if blades == 1 { 0.0 } else { 1.0 };
                let foot = vec3(a.cos() * r, 0.0, a.sin() * r);
                let up = t * (0.75 + 0.25 * ((i * 5 + turn as usize) % 4) as f32 / 3.0);
                b.drum(foot, w * 0.18, 0.0, up, 4, ink, None);
                if shape == PlantShape::Flower && state == TreeState::Leaf {
                    b.drum(foot + Vec3::Y * up * 0.8, 0.0, w * 0.16, up * 0.25, 5, Ink::Blossom, Some(Ink::Blossom));
                }
            }
        }
    }
}

/// A lump of leaves: widest below its middle, a little pointed at the top.
fn crown(b: &mut Blocks, foot: Vec3, w: f32, t: f32, ink: Ink) {
    let sides = b.sides(8);
    b.drum(foot, w * 0.45, w, t * 0.38, sides, ink, None);
    if b.far() {
        b.drum(foot + Vec3::Y * t * 0.38, w, w * 0.25, t * 0.62, sides, ink, Some(ink));
    } else {
        b.drum(foot + Vec3::Y * t * 0.38, w, w * 0.78, t * 0.34, sides, ink, None);
        b.drum(foot + Vec3::Y * t * 0.72, w * 0.78, w * 0.2, t * 0.28, sides, ink, Some(ink));
    }
}

/// Branches of a tree without leaves.
fn twigs(b: &mut Blocks, t: f32, w: f32, trunk: f32, turn: u8) {
    b.drum(Vec3::Y * t * 0.3, trunk, 0.0, t * 0.68, 4, Ink::Bark, None);
    let many = if b.far() { 2 } else if b.near() { 9 } else { 5 };
    for i in 0..many {
        let a = i as f32 * 2.4 + turn as f32;
        let from = t * (0.35 + 0.35 * i as f32 / many as f32);
        let out = w * 0.42 * (1.0 - 0.4 * i as f32 / many as f32);
        b.bar(Vec3::Y * from, vec3(a.cos() * out, (from + t * 0.28).min(t), a.sin() * out), trunk * 0.5, Ink::Bark);
    }
}

/// Leaves that spring from one point and hang over.
fn fronds(b: &mut Blocks, from: Vec3, long: f32, up: f32, many: usize, ink: Ink, turn: u8) {
    for i in 0..many {
        let a = (i as f32 + turn as f32 * 0.13) / many as f32 * TAU;
        let (way, side) = (vec3(a.cos(), 0.0, a.sin()), vec3(-a.sin(), 0.0, a.cos()) * long * 0.13);
        let knee = from + way * long * 0.55 + Vec3::Y * up;
        let tip = from + way * long + Vec3::Y * (up * 0.2 - long * 0.15);
        b.plate([from + side, from - side, knee - side, knee + side], 0.05, ink);
        b.plate([knee + side, knee - side, tip - side * 0.2, tip + side * 0.2], 0.05, ink);
    }
}

// ---------------------------------------------------------------------------- animals

#[derive(Clone, Copy, PartialEq)]
enum Wears { Nothing, Horns, Antlers, Trunk, Ears, Beak }

#[derive(Clone, Copy)]
struct Beast {
    /// Along the back and up to it, in metres.
    long: f32,
    high: f32,
    /// How far the head stands above the back, as a share of the height.
    neck: f32,
    legs: usize,
    ink: Ink,
    wears: Wears,
    hump: u8,
}

const fn four(long: f32, high: f32, neck: f32, ink: Ink, wears: Wears) -> Beast {
    Beast { long, high, neck, legs: 4, ink, wears, hump: 0 }
}
const fn bird(long: f32, high: f32, neck: f32, ink: Ink) -> Beast {
    Beast { long, high, neck, legs: 2, ink, wears: Wears::Beak, hump: 0 }
}

/// Animals by the names they have in the facts, one row for each kind of outline. One
/// that stands in no row is drawn as a plain beast of middling size.
static BEASTS: &[(&[&str], Beast)] = &[
    // Kept
    (&["dairy_cows"], four(2.3, 1.45, 0.15, Ink::WhiteHide, Wears::Horns)),
    (&["beef_cattle", "oxen"], four(2.4, 1.45, 0.12, Ink::Hide, Wears::Horns)),
    (&["horses", "wild_horse", "wild_ass", "zebra"], four(2.2, 1.55, 0.5, Ink::Hide, Wears::Ears)),
    (&["sheep", "wild_sheep"], four(1.2, 0.8, 0.2, Ink::WhiteHide, Wears::Nothing)),
    (&["goats", "ibex", "chamois"], four(1.2, 0.8, 0.35, Ink::Hide, Wears::Horns)),
    (&["pigs"], four(1.4, 0.75, 0.0, Ink::WhiteHide, Wears::Ears)),
    (&["wild_boar", "warthog", "tapir", "capybara", "wombat", "giant_anteater"], four(1.3, 0.8, 0.0, Ink::DarkHide, Wears::Ears)),
    (&["hens", "grouse", "pheasant", "grey_partridge", "wild_turkey", "kiwi", "lyrebird", "roadrunner"], bird(0.45, 0.4, 0.4, Ink::Hide)),
    (&["reindeer", "wild_reindeer", "red_deer", "moose"], four(2.0, 1.35, 0.45, Ink::Hide, Wears::Antlers)),
    (&["water_buffalo", "cape_buffalo", "gaur", "bison", "musk_ox", "wildebeest"], four(2.6, 1.6, 0.0, Ink::DarkHide, Wears::Horns)),
    (&["camels", "two_humped_camel"], Beast { long: 2.7, high: 1.85, neck: 0.35, legs: 4, ink: Ink::Hide, wears: Wears::Ears, hump: 2 }),
    (&["dromedary"], Beast { long: 2.7, high: 1.85, neck: 0.4, legs: 4, ink: Ink::Hide, wears: Wears::Ears, hump: 1 }),
    // Wild
    (&["roe_deer", "white_tailed_deer", "fallow_deer", "spotted_deer"], four(1.3, 0.85, 0.5, Ink::Hide, Wears::Antlers)),
    (&["steppe_antelope", "pronghorn", "oryx", "sand_gazelle", "impala"], four(1.3, 0.9, 0.5, Ink::Hide, Wears::Horns)),
    (&["guanaco"], four(1.5, 1.1, 0.7, Ink::Hide, Wears::Ears)),
    (&["giraffe"], four(2.6, 2.9, 0.85, Ink::Straw, Wears::Ears)),
    (&["elephant", "forest_elephant"], four(4.0, 3.0, 0.05, Ink::Iron, Wears::Trunk)),
    (&["rhinoceros", "hippopotamus"], four(3.4, 1.6, 0.0, Ink::Iron, Wears::Ears)),
    (&["brown_bear", "black_bear", "wolverine"], four(1.9, 1.05, 0.1, Ink::DarkHide, Wears::Ears)),
    (&["polar_bear"], four(2.2, 1.3, 0.1, Ink::WhiteHide, Wears::Ears)),
    (&["lion", "cheetah", "puma", "jaguar", "tiger", "lynx"], four(1.7, 0.9, 0.12, Ink::Hide, Wears::Ears)),
    (&["wolf", "coyote", "golden_wolf", "spotted_hyena"], four(1.2, 0.75, 0.2, Ink::DarkHide, Wears::Ears)),
    (&["fox", "fennec"], four(0.7, 0.38, 0.2, Ink::Rust, Wears::Ears)),
    (&["arctic_fox"], four(0.65, 0.34, 0.2, Ink::WhiteHide, Wears::Ears)),
    (&["hare", "rabbit", "arctic_hare", "desert_hare", "prairie_dog", "marmot", "red_squirrel", "lemming"], four(0.45, 0.28, 0.4, Ink::Hide, Wears::Ears)),
    (&["badger", "beaver", "otter", "raccoon", "sable", "hedgehog", "platypus", "koala", "sloth"], four(0.75, 0.32, 0.05, Ink::DarkHide, Wears::Nothing)),
    (&["red_kangaroo", "wallaby"], Beast { long: 0.9, high: 1.1, neck: 0.45, legs: 2, ink: Ink::Rust, wears: Wears::Ears, hump: 0 }),
    (&["baboon", "macaque", "howler_monkey", "chimpanzee", "orangutan"], four(0.8, 0.65, 0.3, Ink::DarkHide, Wears::Nothing)),
    (&["crocodile", "caiman", "monitor_lizard"], four(3.2, 0.4, 0.0, Ink::Needle, Wears::Nothing)),
    (&["tortoise", "sea_turtle"], four(0.8, 0.4, 0.0, Ink::DarkTimber, Wears::Nothing)),
    (&["seal", "walrus"], Beast { long: 1.9, high: 0.55, neck: 0.3, legs: 0, ink: Ink::DarkHide, wears: Wears::Nothing, hump: 0 }),
    (&["rattlesnake"], Beast { long: 1.0, high: 0.1, neck: 0.5, legs: 0, ink: Ink::Hide, wears: Wears::Nothing, hump: 0 }),
    (&["ostrich", "emu", "rhea", "great_bustard"], bird(1.2, 1.4, 0.75, Ink::DarkHide)),
    (&["crane", "heron", "stork", "flamingo"], bird(0.8, 0.8, 0.7, Ink::WhiteHide)),
    (&["swan", "pelican", "barnacle_goose", "gull"], bird(0.8, 0.45, 0.6, Ink::WhiteHide)),
    (&["mallard", "penguin", "peafowl", "parrot", "tawny_owl", "fruit_bat"], bird(0.5, 0.4, 0.4, Ink::DarkHide)),
    (&["snowy_owl"], bird(0.5, 0.5, 0.3, Ink::WhiteHide)),
    (&["griffon_vulture", "golden_eagle", "condor"], bird(0.9, 0.7, 0.3, Ink::DarkHide)),
];

fn beast(key: Key) -> Beast {
    BEASTS
        .iter()
        .find(|(names, _)| names.iter().any(|name| key_of(name) == key))
        .map_or(four(1.4, 0.95, 0.3, Ink::Hide, Wears::Ears), |(_, beast)| *beast)
}

/// Hives are kept like a herd, and look like nothing of the sort.
fn is_hive(key: Key) -> bool { key == key_of("bees") }

pub(crate) fn animal_size(key: Key) -> [f32; 3] {
    if is_hive(key) {
        return [0.7, 0.7, 0.9];
    }
    let k = beast(key);
    // From the tail to the muzzle; the head goes before the shoulder.
    [k.long * 0.36, k.long * 1.35, k.high * (1.0 + k.neck)]
}

pub(crate) fn animal(b: &mut Blocks, key: Key, state: AnimalState, turn: u8) {
    if is_hive(key) {
        b.stand(Vec3::ZERO, 0.6, 0.6, 0.3, Ink::Timber);
        b.dome(Vec3::Y * 0.3, 0.6, 0.6, b.sides(8), Ink::Thatch);
        return;
    }
    let k = beast(key);
    one(b, &k, Vec3::ZERO, 1.0, state, turn);
    if state == AnimalState::WithYoung {
        one(b, &k, vec3(k.long * 0.5, 0.0, k.long * 0.3), 0.55, AnimalState::Standing, turn + 1);
    }
}

fn one(b: &mut Blocks, k: &Beast, at: Vec3, times: f32, state: AnimalState, turn: u8) {
    let (long, high) = (k.long * times, k.high * times);
    let ink = match (state, k.ink) {
        (AnimalState::WinterCoat, Ink::Hide | Ink::Rust) => Ink::WhiteHide,
        (_, ink) => ink,
    };
    let wide = long * 0.3;
    // How much of the height is legs.
    let belly = if k.legs == 0 { 0.0 } else if k.legs == 2 { high * 0.45 } else { high * 0.48 };
    let grazing = state == AnimalState::Grazing;
    b.put(at, 0.0, |b| {
        b.cube(vec3(-wide / 2.0, belly, -long / 2.0), vec3(wide / 2.0, high, long / 2.0), ink);
        // Half a step forward when it walks.
        let step = if state == AnimalState::Walking { long * 0.12 } else { 0.0 };
        let leg = (long * 0.08).max(0.03);
        if !b.far() && k.legs > 0 {
            for (i, (x, z)) in [(-0.32, -0.4), (0.32, -0.4), (-0.32, 0.4), (0.32, 0.4)].into_iter().take(k.legs.max(2)).enumerate() {
                let z = if k.legs == 2 { 0.0 } else { z };
                let swing = if i % 2 == 0 { step } else { -step };
                b.bar(vec3(x * wide, belly, z * long), vec3(x * wide, 0.0, z * long + swing), leg, ink);
            }
        }
        let shoulder = vec3(0.0, high * 0.85, -long * 0.48);
        let head = if grazing { vec3(0.0, high * 0.12, -long * 0.72) } else { vec3(0.0, high * (0.95 + k.neck), -long * (0.6 + 0.12 * (1.0 - k.neck))) };
        let size = long * if k.legs == 2 { 0.16 } else { 0.2 };
        b.bar(shoulder, head, size * 0.75, ink);
        b.cube(head - vec3(size * 0.4, size * 0.45, size * 1.0), head + vec3(size * 0.4, size * 0.45, size * 0.3), ink);
        for i in 0..k.hump {
            let z = if k.hump == 1 { 0.0 } else { long * (-0.2 + 0.4 * i as f32) };
            b.drum(vec3(0.0, high, z), wide, 0.0, high * 0.18, 5, ink, None);
        }
        if b.far() {
            return;
        }
        let top = head + Vec3::Y * size * 0.45;
        match k.wears {
            Wears::Nothing => {}
            Wears::Ears => for x in [-0.3, 0.3] { b.bar(top + Vec3::X * x * size, top + vec3(x * size * 1.4, size * 0.5, 0.0), size * 0.18, ink); },
            Wears::Horns => for x in [-0.3, 0.3] { b.bar(top + Vec3::X * x * size, top + vec3(x * size * 3.2, size * 0.6, 0.0), size * 0.16, Ink::Straw); },
            // Half of them, as half of them have none.
            Wears::Antlers => if turn % 2 == 0 {
                for x in [-0.3, 0.3] {
                    let fork = top + vec3(x * size * 2.4, size * 1.2, size * 0.4);
                    b.bar(top + Vec3::X * x * size, fork, size * 0.14, Ink::Timber);
                    b.bar(fork, fork + vec3(x * size * 1.2, size * 0.9, -size * 0.5), size * 0.12, Ink::Timber);
                }
            },
            Wears::Trunk => {
                b.bar(head - Vec3::Z * size * 0.9, vec3(0.0, high * 0.15, head.z - size * 1.3), size * 0.35, ink);
                for x in [-0.45, 0.45] {
                    b.cube(head + vec3(x * size * 1.3 - 0.05, -size * 0.5, 0.0), head + vec3(x * size * 1.3 + 0.05, size * 0.5, size * 0.8), ink);
                }
            }
            Wears::Beak => b.bar(head - Vec3::Z * size, head - Vec3::Z * size * 1.7, size * 0.2, Ink::Straw),
        }
    });
}

// ---------------------------------------------------------------------------- people

pub(crate) const PERSON: [f32; 3] = [0.6, 0.5, 1.7];

/// Dress of four ages: long coats and skirts, dark cloth and hats, plain short coats,
/// bright and light.
pub(crate) fn person(b: &mut Blocks, dress: u8, state: PersonState, turn: u8) {
    let t = PERSON[2] * (0.92 + 0.02 * turn as f32);
    let cloth = [Ink::Cloth1, Ink::Cloth2, Ink::Cloth3, Ink::Paint1, Ink::Paint2][(turn as usize + dress as usize * 2) % 5];
    let long = dress < 2 && turn % 2 == 0;
    let hip = t * 0.5;
    if long || b.far() {
        b.drum(Vec3::ZERO, 0.6, 0.32, hip, 5, cloth, None);
    } else {
        let stride = if matches!(state, PersonState::Walking | PersonState::Passing | PersonState::Late) { 0.18 } else { 0.05 };
        b.bar(vec3(-0.1, 0.0, -stride), vec3(-0.08, hip, 0.0), 0.16, Ink::DarkHide);
        b.bar(vec3(0.1, 0.0, stride), vec3(0.08, hip, 0.0), 0.16, Ink::DarkHide);
    }
    let lean = if state == PersonState::Working { -0.3 } else { 0.0 };
    let neck = vec3(0.0, t * 0.84, lean);
    b.bar(vec3(0.0, hip, 0.0), neck, 0.36, cloth);
    b.drum(neck, 0.22, 0.2, t * 0.14, 5, Ink::Plaster, Some(Ink::DarkHide));
    if dress < 2 && !b.far() {
        b.drum(neck + Vec3::Y * t * 0.14, 0.42, 0.24, t * 0.05, 6, Ink::DarkHide, Some(Ink::DarkHide));
    }
    if b.far() {
        return;
    }
    let hands = match state {
        PersonState::Walking | PersonState::Passing | PersonState::Late | PersonState::Playing | PersonState::Waiting | PersonState::Sitting => [vec3(-0.26, hip, 0.12), vec3(0.26, hip, -0.12)],
        PersonState::Carrying | PersonState::Buying | PersonState::Selling => [vec3(-0.2, t * 0.6, -0.35), vec3(0.2, t * 0.6, -0.35)],
        _ => [vec3(-0.15, t * 0.42, -0.6), vec3(0.15, t * 0.42, -0.6)],
    };
    for (i, hand) in hands.into_iter().enumerate() {
        let x = if i == 0 { -0.22 } else { 0.22 };
        b.bar(neck + vec3(x, -0.08, 0.0), hand, 0.12, cloth);
    }
    match state {
        PersonState::Carrying | PersonState::Buying | PersonState::Selling => b.cube(vec3(-0.28, t * 0.58, -0.62), vec3(0.28, t * 0.8, -0.28), Ink::Straw),
        PersonState::Working => {
            let a = PI * 0.3;
            b.bar(vec3(0.0, 0.05, -0.95), vec3(0.0, a.sin() * 1.3, -0.3), 0.06, Ink::Timber);
        }
        _ => {}
    }
}
