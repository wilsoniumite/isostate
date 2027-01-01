//! Plants and animals, by their own names in the facts. All of what is drawn here is Lexi's:
//! her 111 wild plants and 111 wild animals, with their colours.
//!
//! The facts name more kinds than were drawn. A kind without a drawing of its own borrows that of a
//! near relation, as `comparison/assets.csv` pairs them, and where there is none it is the stand-in
//! for its shape. A plant is as tall as the piece says. An animal is as tall as it is in
//! life (`TALL`), because the old ones were drawn two to three times too large beside a house.

use crate::hand::Hand;
use crate::old::colour::shade;
use crate::old::fauna::{self, Animal, animal};
use crate::old::flora::{self, Plant, plant};
use crate::old::trees::{bush, limbs};
use crate::old::{Greenery, MeshBuf, Palette, Rgba, Site};
use crate::stuff::palette;
use crate::taken::{Taking, marks};
use base::{Key, key_of};
use facts::PlantShape;
use glam::Vec3;
use kit::{ALWAYS, AnimalState, Behaves, Detail, Dye, IN_LEAF, Kit, Mesh, OUT_OF_LEAF, Piece, PieceWhat, Plain, TreeState};
use std::collections::BTreeMap;
use std::sync::OnceLock;

// ---------------------------------------------------------------------------- plants

use flora::Form as P;

/// Which drawing answers to which plant of the facts. First those that were drawn as themselves,
/// then their near relations.
const PLANTS: &[(&[&str], P)] = &[
    (&["oak", "hickory", "sweet_chestnut"], P::Oak),
    (&["aleppo_pine", "white_pine", "monterey_pine"], P::Pine),
    (&["mahogany", "meranti"], P::RainforestGiant),
    (&["coconut_palm", "oil_palm_wild", "chilean_palm", "palmyra_palm"], P::Palm),
    (&["umbrella_thorn", "mesquite"], P::Acacia),
    (&["saguaro", "prickly_pear"], P::Cactus),
    (&["creosote_bush", "chamise"], P::DryShrub),
    (&["wild_olive", "holm_oak", "soapbark"], P::Olive),
    (&["cypress", "japanese_cedar"], P::Cypress),
    (&["spruce", "fir", "black_spruce", "douglas_fir", "coast_redwood"], P::Spruce),
    (&["larch", "swamp_cypress"], P::Larch),
    (&["birch"], P::Birch),
    (&["dwarf_birch", "crowberry", "bilberry"], P::DwarfShrub),
    (&["scots_pine", "mountain_pine", "lodgepole_pine", "yellow_pine"], P::ScotsPine),
    (&["aspen"], P::Aspen),
    (&["alder"], P::GreyAlder),
    (&["rowan"], P::Rowan),
    (&["juniper"], P::Juniper),
    (&["ash", "walnut"], P::Ash),
    (&["crack_willow"], P::Willow),
    (&["yew"], P::Yew),
    (&["holly"], P::Holly),
    (&["hawthorn", "blackthorn"], P::Hawthorn),
    (&["hazel"], P::Hazel),
    (&["ipe_tree"], P::Ipe),
    (&["banksia"], P::Candeia),
    (&["tree_fern"], P::TreeFern),
    (&["grass_tree", "cabbage_tree"], P::Vellozia),
    (&["maple", "beech", "hornbeam", "wild_cherry", "southern_beech"], P::Maple),
    (&["tulip_tree"], P::TulipTree),
    (&["western_hemlock", "podocarp"], P::Hemlock),
    (&["grey_mangrove"], P::Baen),
    (&["red_mangrove"], P::Goran),
    (&["nipa_palm"], P::Golpata),
    (&["river_gum", "mountain_ash_gum", "blue_gum"], P::SmoothGum),
    (&["ironbark"], P::Stringybark),
    (&["snow_gum"], P::SwampGum),
    (&["golden_wattle"], P::Wattle),
    (&["date_palm"], P::DatePalm),
    (&["desert_acacia"], P::Sunt),
    (&["tamarisk"], P::Tamarisk),
    (&["kapok"], P::Samauma),
    (&["kauri"], P::Angelim),
    (&["rubber_tree"], P::Matamata),
    (&["savanna_acacia"], P::WhistlingThorn),
    (&["fever_tree"], P::FeverTree),
    (&["strangler_fig"], P::SycamoreFig),
    (&["baobab"], P::Corkwood),
    (&["candelabra_tree"], P::CandelabraTree),
    (&["stone_pine", "cedar", "parana_pine", "monkey_puzzle"], P::StonePine),
    (&["cork_oak"], P::CorkOak),
    (&["myrtle"], P::Lentisk),
    (&["rosemary"], P::BesomHeath),
    (&["rockrose"], P::Halimium),
    (&["elm", "lime_tree", "quebracho"], P::Elm),
    (&["black_poplar"], P::DesertPoplar),
    (&["saxaul"], P::Saxaul),
    (&["cottongrass"], P::Cottongrass),
    (&["saxifrage", "cushion_plant", "arctic_poppy"], P::Avens),
    (&["dwarf_willow"], P::PolarWillow),
    (&["teak"], P::Teak),
    (&["sal", "ebony"], P::Ain),
    (&["bamboo"], P::Bamboo),
    (&["steppe_wormwood"], P::Wormwood),
    (&["sagebrush"], P::Sagebrush),
    (&["gorse"], P::Gorse),
    (&["alpine_rhododendron"], P::Rhododendron),
    (&["bracken"], P::Bracken),
    (&["protea"], P::Treelet),
    (&["heliconia", "wild_banana"], P::Heliconia),
    (&["reeds", "pampas_grass", "elephant_grass"], P::Reed),
    (&["papyrus"], P::Papyrus),
    (&["sedge", "marram_grass", "tussock_grass", "feather_grass"], P::Sedge),
    (&["cordgrass", "red_grass", "bluestem"], P::Flatsedge),
    (&["glasswort"], P::Glasswort),
    (&["saltbush"], P::Reaumuria),
    (&["moor_heather", "lavender"], P::Heather),
    (&["bulrush"], P::Cattail),
    (&["strawberry_tree"], P::StrawberryTree),
    (&["camphor_tree"], P::Bay),
];

/// Blades of grass that lean out of one root, a few of them with their ears.
fn tuft(tall: u16, state: TreeState, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let t = if tall > 0 { f32::from(tall) / 10.0 } else { 0.5 };
    let wide = (t * 0.7).clamp(0.3, 1.1);
    let dry = matches!(state, TreeState::Autumn | TreeState::Bare);
    let green = if dry { *h.pal.thatch.rick } else { let c = *h.pal.foliage.vegetables; [c[0] * 1.1, c[1], c[2] * 0.9, marks::LEAF] };
    let ear = shade(*h.pal.thatch.rick, 1.1);
    for i in 0..h.by(15, 9, 4) {
        let (a, far) = (i as f32 * 2.4, wide * (0.25 + 0.75 * h.luck(10 + i)));
        let (dx, dz) = (a.cos(), a.sin());
        let (b, high) = (t * 0.045 + 0.02, t * (0.6 + 0.4 * h.luck(30 + i)));
        let foot = [dx * wide * 0.12, dz * wide * 0.12];
        let tip = [dx * far, high, dz * far];
        let c = shade(green, 0.84 + 0.07 * (i % 4) as f32);
        for s in [1.0f32, -1.0] { h.face(&[[foot[0] - dz * b, 0.0, foot[1] + dx * b], [foot[0] + dz * b, 0.0, foot[1] - dx * b], tip], c, [dx * s, 0.5, dz * s]); }
        if i % 3 == 0 && !h.far() { h.tube([tip[0] * 0.9, high * 0.9, tip[2] * 0.9], [tip[0] * 1.12, high * 1.14, tip[2] * 1.12], b * 0.9, b * 0.3, 4, ear, None); }
    }
    h.done()
}

/// How the flowers that nobody had drawn carry their blossoms.
#[derive(Clone, Copy, PartialEq)]
enum Blossom { Spike, Bells, Cup, Star, OnWater }
const FLOWERS: &[(&str, Blossom, &str, &str)] = &[
    ("bluebell", Blossom::Bells, "#5b63c4", "#7d84dc"),
    ("wood_anemone", Blossom::Star, "#f6f3ee", "#e8c94a"),
    ("foxglove", Blossom::Spike, "#b8508f", "#d98abf"),
    ("fireweed", Blossom::Spike, "#c2458c", "#d977ac"),
    ("ox_eye_daisy", Blossom::Star, "#faf8f2", "#e9b92c"),
    ("field_poppy", Blossom::Cup, "#d03a26", "#2c2426"),
    ("wild_tulip", Blossom::Cup, "#d9402f", "#f0c02e"),
    ("coneflower", Blossom::Star, "#cf6f9d", "#8a4a26"),
    ("orchid", Blossom::Spike, "#c879c4", "#f0d8ee"),
    ("water_lily", Blossom::OnWater, "#f8f4f0", "#ecc64a"),
    ("marsh_marigold", Blossom::Cup, "#f2c11f", "#d99a12"),
];

/// A tuft of flowers, as tall as the piece says: leaves at the foot and a few stems with their
/// blossoms, larger than life like everything one is to know by its colour.
fn flowers(key: Key, tall: u16, state: TreeState, turn: u8, detail: Detail) -> Option<Mesh> {
    let (_, how, petal, heart) = *FLOWERS.iter().find(|f| key_of(f.0) == key).unwrap_or(&("", Blossom::Star, "#e9c33a", "#b5701f"));
    let (petal, heart) = (crate::wares::ink(petal), crate::wares::ink(heart));
    let mut h = Hand::new(turn, detail);
    let t = if tall > 0 { f32::from(tall) / 10.0 } else { 0.4 };
    let wide = (t * 1.1).clamp(0.35, 0.9);
    let green = { let c = *h.pal.foliage.hedge; [c[0] * 1.25, c[1] * 1.3, c[2], marks::LEAF] };
    let up = [0.0, 1.0, 0.0];
    let blooms = !matches!(state, TreeState::Bare | TreeState::Young);
    if how == Blossom::OnWater {
        for i in 0..h.by(7, 5, 3) { let a = i as f32 * 2.4; let r = 0.42 * (i as f32).sqrt(); h.disc([a.cos() * r, 0.03 + 0.004 * i as f32, a.sin() * r], 0.3, 8, up, shade(green, 0.9 + 0.05 * (i % 3) as f32)); }
        if blooms { for (x, z) in [(0.1, 0.1), (-0.55, 0.42)] { h.turned([x, 0.05, z], &[[0.05, 0.0], [0.2, 0.09], [0.16, 0.15]], 7, petal); h.disc([x, 0.14, z], 0.1, 6, up, heart); } }
        return h.done();
    }
    for i in 0..h.by(9, 6, 4) {
        let a = i as f32 * 2.4;
        let (dx, dz) = (a.cos(), a.sin());
        let reach = wide * (0.35 + 0.25 * h.luck(20 + i));
        h.face(&[[dx * 0.05 - dz * 0.05, 0.0, dz * 0.05 + dx * 0.05], [dx * 0.05 + dz * 0.05, 0.0, dz * 0.05 - dx * 0.05], [dx * reach, t * 0.42, dz * reach]], shade(green, 0.86 + 0.06 * (i % 3) as f32), [dx, 0.8, dz]);
    }
    for i in 0..h.by(8, 6, 3) {
        let (a, r) = (i as f32 * 2.4 + 0.7, wide * 0.17 * (i as f32).sqrt());
        let high = t * (0.74 + 0.26 * h.luck(40 + i));
        let (foot, head) = ([a.cos() * r * 0.5, 0.0, a.sin() * r * 0.5], [a.cos() * r * 1.2, high, a.sin() * r * 1.2]);
        if !h.far() { h.bar(foot, head, t * 0.03, green); }
        if !blooms { continue; }
        let k = (t * 0.17).clamp(0.05, 0.13);
        match how {
            Blossom::Spike => { let [x, y, z] = head; h.turned([x, y - high * 0.42, z], &[[k * 0.7, 0.0], [k * 1.15, high * 0.1], [k * 0.6, high * 0.32], [0.0, high * 0.44]], 6, if i % 2 == 0 { petal } else { heart }); }
            Blossom::Bells => { let [x, y, z] = head; for n in 0..3 { let b = a + n as f32 * 1.4; h.turned([x + b.cos() * k, y - k * 1.6 - n as f32 * k * 1.1, z + b.sin() * k], &[[k * 0.75, 0.0], [k * 0.55, k * 0.8], [0.0, k * 1.3]], 5, if n == 1 { heart } else { petal }); } }
            Blossom::Cup => { h.turned(head, &[[k * 0.3, -k * 0.2], [k * 1.25, k * 0.5], [k * 1.3, k * 1.1]], 6, petal); h.disc([head[0], head[1] + k * 0.75, head[2]], k * 0.95, 6, up, heart); }
            _ => { h.turned(head, &[[0.0, -k * 0.2], [k * 1.75, k * 0.25], [k * 0.5, k * 0.45]], 7, petal); h.disc([head[0], head[1] + k * 0.5, head[2]], k * 0.6, 6, up, heart); }
        }
    }
    h.done()
}

/// Swords in a ring, the outer ones lying and the inner ones upright: an agave, or an aloe with its
/// red spike.
fn swords(key: Key, tall: u16, state: TreeState, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let aloe = key == key_of("aloe");
    let t = if tall > 0 { f32::from(tall) / 10.0 } else { 1.3 };
    let green = { let c = crate::wares::ink(if aloe { "#6f9a63" } else { "#7f9c8c" }); [c[0], c[1], c[2], marks::NEEDLES] };
    let n = h.by(20, 13, 7);
    for i in 0..n {
        // From the outermost inward, each a little further round than the last.
        let (a, in_) = (i as f32 * 2.4 + f32::from(turn), i as f32 / n as f32);
        let (dx, dz) = (a.cos(), a.sin());
        let (far, high) = (t * (0.78 - 0.62 * in_), t * (0.34 + 0.6 * in_) * (0.9 + 0.1 * h.luck(i as i32)));
        let half = t * if aloe { 0.055 } else { 0.085 };
        let at = |along: f32, up: f32, side: f32| [dx * along - dz * side, up, dz * along + dx * side];
        // Broadest a third of the way out, hollow above, and a thorn for a point.
        let (foot, mid, tip) = (at(t * 0.05, 0.0, 0.0), (0.45 * far, 0.52 * high), at(far, high, 0.0));
        let keel = at(mid.0, mid.1 - half * 0.7, 0.0);
        let c = shade(green, 0.84 + 0.05 * (i % 4) as f32);
        for s in [-1.0f32, 1.0] {
            let edge = at(mid.0, mid.1, half * s);
            let look = [-dx * 0.3 + dz * s * 0.5, 0.8, -dz * 0.3 - dx * s * 0.5];
            h.face(&[foot, edge, keel], shade(c, if s > 0.0 { 1.06 } else { 0.94 }), look);
            h.face(&[keel, edge, tip], shade(c, if s > 0.0 { 1.12 } else { 1.0 }), look);
        }
    }
    if aloe && state == TreeState::InFlower {
        h.bar([0.0, t * 0.3, 0.0], [0.0, t * 1.25, 0.0], t * 0.035, green);
        h.turned([0.0, t * 1.05, 0.0], &[[t * 0.03, 0.0], [t * 0.075, t * 0.08], [t * 0.05, t * 0.3], [0.0, t * 0.42]], h.by(7, 6, 4), crate::wares::ink("#d9582f"));
    }
    h.done()
}

/// What lies on the ground in cushions: mosses, and the pale lichen that reindeer live on.
fn cushions(key: Key, tall: u16, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let t = if tall > 0 { f32::from(tall) / 10.0 } else { 0.2 };
    let hue = if key == key_of("reindeer_lichen") { "#c3c9ae" } else if key == key_of("bog_moss") { "#a3a350" } else { "#7d9a45" };
    let c = { let c = crate::wares::ink(hue); [c[0], c[1], c[2], marks::NEEDLES] };
    for i in 0..h.by(9, 6, 3) {
        let (a, r) = (i as f32 * 2.4 + f32::from(turn), t * 0.95 * (i as f32).sqrt());
        let (wide, high) = (t * (0.75 + 0.45 * h.luck(i)), t * (0.6 + 0.4 * h.luck(20 + i)));
        h.turned([a.cos() * r, 0.0, a.sin() * r], &[[wide, 0.0], [wide * 0.86, high * 0.62], [0.0, high]], h.by(8, 6, 4), shade(c, 0.9 + 0.06 * (i % 4) as f32));
    }
    h.done()
}

fn form_of(key: Key, shape: PlantShape) -> Option<P> {
    static KNOWN: OnceLock<BTreeMap<Key, P>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| PLANTS.iter().flat_map(|(names, form)| names.iter().map(|n| (key_of(n), *form))).collect());
    known.get(&key).copied().or(match shape {
        // Fruit trees in rows have no name of their own, and somebody planted a tree all the same.
        PlantShape::Broadleaf => Some(P::Oak),
        PlantShape::Conifer => Some(P::Pine),
        PlantShape::Palm => Some(P::Palm),
        PlantShape::Umbrella => Some(P::Acacia),
        PlantShape::Mangrove => Some(P::Baen),
        _ => None,
    })
}

pub(crate) fn tree(key: Key, shape: PlantShape, tall: u16, state: TreeState, turn: u8, detail: Detail) -> Option<Mesh> {
    if matches!(state, TreeState::Stump | TreeState::Stack) { return None; }
    let pal = palette();
    let (tint, round) = ((f32::from(turn) * 0.37 + 0.11).fract(), f32::from(turn) * 0.79);
    let site = Site::level(Vec3::ZERO, 0.0);
    let mut green = Greenery::default();
    let broom = key == key_of("broom") || key == key_of("bramble");
    let shrub_without_name = shape == PlantShape::Shrub && form_of(key, shape).is_none();
    let form = form_of(key, shape);
    match form {
        _ if broom => bush(&mut green, &site, 0.8, round, pal),
        Some(form) => plant(&mut green, &site, &Plant { form, size: 1.0, tint, turn: round }, pal),
        None if shrub_without_name => bush(&mut green, &site, 0.7, round, pal),
        None if shape == PlantShape::Flower => return flowers(key, tall, state, turn, detail),
        None if shape == PlantShape::Grass => return tuft(tall, state, turn, detail),
        None if ["agave", "aloe"].iter().any(|n| key == key_of(n)) => return swords(key, tall, state, turn, detail),
        None if ["reindeer_lichen", "feather_moss", "bog_moss"].iter().any(|n| key == key_of(n)) => return cushions(key, tall, turn, detail),
        None => return None,
    }
    // As the piece says, or as the kind is where it says nothing. All of a plant grows alike.
    let height = {
        let what = PieceWhat::Tree { key, shape, tall, hard: true, state: if state == TreeState::Young { TreeState::Young } else { TreeState::Leaf } };
        // A young one is a share of what it will be, and the stand-ins know which.
        let stands = high(&Plain.make(&Piece { what, turn: 3 }, Detail::Far));
        stands / 0.99
    };
    let crown = [&green.evergreen, &green.leaves, &green.bare].into_iter().filter_map(|b| b.bounds()).map(|b| b.1.y).fold(0.0f32, f32::max);
    if crown <= 0.0 { return None; }
    if state == TreeState::Bare && green.bare.is_empty() && !green.leaves.is_empty() { limbs(&mut green.bare, Vec3::ZERO, crown / 0.11, round, *pal.foliage.bare_limb); }
    // The scene leaves so much room round a crown as its shape wants. A crown drawn much wider would
    // stand in its neighbours, and over the road.
    let reach = [&green.evergreen, &green.leaves].into_iter().filter_map(|b| b.bounds()).map(|(lo, hi)| (hi.x - lo.x).max(hi.z - lo.z)).fold(0.0f32, f32::max) * height / crown;
    let room = Plain.stands_on(&Piece { what: PieceWhat::Tree { key, shape, tall, hard: true, state: if state == TreeState::Young { state } else { TreeState::Leaf } }, turn })[0] * 1.35;
    let high = height / crown;
    let woody = matches!(shape, PlantShape::Broadleaf | PlantShape::Conifer | PlantShape::Umbrella | PlantShape::Mangrove);
    let taking = Taking { scale: [if woody && reach > room { high * room / reach } else { high }, high], ..Taking::front() };
    let mut out = Mesh::default();
    // The crown of a fir is green all year, its stem is not.
    let needles = |c: Rgba| if shape == PlantShape::Conifer && c[1] > c[0] * 1.05 { [c[0], c[1], c[2], marks::NEEDLES] } else { c };
    taking.add(&green.evergreen, &mut out, needles, |_| true);
    let leaf = |c: Rgba| [c[0], c[1], c[2], marks::LEAF];
    let autumn = pal.foliage.tint_autumn;
    // The old game turned every leaf by one measure, and an oak came out olive. Each goes on from there
    // toward a colour of its own, as light as it was.
    let toward: [f32; 3] = [[0.62, 0.36, 0.07], [0.66, 0.24, 0.06], [0.72, 0.50, 0.12], [0.50, 0.17, 0.06]][usize::from(turn) % 4];
    let turned = |c: Rgba| {
        let t = [c[0] * autumn[0], c[1] * autumn[1], c[2] * autumn[2]];
        let light = |c: [f32; 3]| c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
        let k = light(t) / light(toward);
        [t[0] * 0.4 + toward[0] * k * 0.6, t[1] * 0.4 + toward[1] * k * 0.6, t[2] * 0.4 + toward[2] * k * 0.6, 1.0]
    };
    match state {
        TreeState::Bare => taking.plain(&green.bare, &mut out),
        TreeState::Autumn => taking.add(&green.leaves, &mut out, turned, |_| true),
        _ => taking.add(&green.leaves, &mut out, leaf, |_| true),
    }
    if state == TreeState::InFlower {
        if green.blossom.is_empty() {
            // Its flowers were never drawn: they lie on the crown, nearly white with a touch of pink, as light as each leaf was. Mixed with its green they
            // came out as grey as stones, and all over it in pink it was taken for a boulder. So its young leaves look out below and here and there between them.
            let petals = |c: Rgba| { let l = 0.5 * (c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722); [0.86 + l, 0.71 + l, 0.74 + l, 1.0].map(|x: f32| x.min(1.0)) };
            let young = |c: Rgba| [c[0] * 0.75 + 0.20, c[1] * 0.75 + 0.27, c[2] * 0.75 + 0.14, marks::LEAF];
            let (low, high) = green.leaves.bounds().map_or((0.0, 1.0), |b| (b.0.y, b.1.y));
            let green_still = |at: &[[f32; 3]; 3]| { let m = at.iter().fold([0.0f32; 3], |m, p| [m[0] + p[0], m[1] + p[1], m[2] + p[2]]); (m[0] * 911.7 + m[1] * 357.3 + m[2] * 631.1 + f32::from(turn) * 0.37).rem_euclid(1.0) < 0.14 || m[1] / 3.0 < low + (high - low) * 0.34 };
            if key == Key(0) { out = Mesh::default(); taking.plain(&green.evergreen, &mut out); taking.add(&green.leaves, &mut out, petals, |at| !green_still(at)); taking.add(&green.leaves, &mut out, young, green_still); }
        } else {
            taking.plain(&green.blossom, &mut out);
        }
    }
    Some(if detail == Detail::Far { on_a_post(out) } else { thinned(out, detail) })
}

/// A plant with all its year in one mesh ([`TreeState::Year`]): its blossom, the plant in leaf, and the same plant bare. Every tuft of
/// leaves has a number of its own, so that they come and go bit by bit and not all at one blow.
pub(crate) fn year(key: Key, shape: PlantShape, tall: u16, hard: bool, [sheds, blooms]: [bool; 2], turn: u8, detail: Detail) -> Mesh {
    let make = |state, detail| crate::Drawn.make(&Piece { what: PieceWhat::Tree { key, shape, tall, hard, state }, turn }, detail);
    let is_leaf = |d: Dye| matches!(d, Dye::Own(_, Behaves::Leaf));
    let leafy = make(TreeState::Leaf, detail);
    let mut out = Mesh::default();
    if blooms { add_numbered(&mut out, &blossom(&make, &leafy, detail), &|_| true, ALWAYS, Behaves::Petal); }
    let petals = out.corners.len() as u32;
    // Which colour they turn is their kind's own, as in the mesh that is made for the autumn alone (`tree`).
    let turns = [Behaves::TurnsAmber, Behaves::TurnsRusset, Behaves::TurnsYellow, Behaves::TurnsRed][usize::from(turn) % 4];
    let falls = leafy.dyes.iter().any(|d| is_leaf(*d));
    add_numbered(&mut out, &leafy, &is_leaf, if sheds && !falls { IN_LEAF } else { ALWAYS }, if sheds { turns } else { Behaves::Leaf });
    if !sheds { out.numbers.iter_mut().zip(&out.dyes).for_each(|(n, d)| if is_leaf(*d) { *n = ALWAYS }); }
    out.stretches = [petals, out.corners.len() as u32 - petals];
    if sheds { add_numbered(&mut out, &make(TreeState::Bare, detail), &|_| false, if falls { ALWAYS } else { OUT_OF_LEAF }, Behaves::Plain); }
    out
}

/// What a plant wears more than its leaves while it flowers.
fn blossom(make: &dyn Fn(TreeState, Detail) -> Mesh, leafy: &Mesh, detail: Detail) -> Mesh {
    // Blossom that was drawn comes after all else in the mesh of a plant in flower.
    let (green, flowers) = (make(TreeState::Leaf, Detail::Near), make(TreeState::InFlower, Detail::Near));
    let all = |m: &Mesh, of: &dyn Fn(usize) -> bool| {
        let own: Vec<u32> = (0..m.corners.len() as u32 / 3).filter(|n| of(m.corners[*n as usize * 3] as usize)).collect();
        let mut out = Mesh::default();
        add(&mut out, m, &own);
        out
    };
    if flowers.points.len() > green.points.len() { return thinned(all(&flowers, &|p| p >= green.points.len()), detail); }
    // Elsewhere it lies on the crown, and is that crown in another colour. So that one sees it, it lies a little further out.
    let flowers = make(TreeState::InFlower, detail);
    if flowers.points.len() != leafy.points.len() { return Mesh::default(); }
    let mut out = all(&flowers, &|p| flowers.dyes[p] != leafy.dyes[p]);
    let n = out.points.len().max(1) as f32;
    let middle: [f32; 3] = std::array::from_fn(|k| out.points.iter().map(|p| p[k]).sum::<f32>() / n);
    for p in &mut out.points { for k in 0..3 { p[k] = middle[k] + (p[k] - middle[k]) * 1.035; } }
    out
}

/// Takes a shape over into another, and gives each tuft of what `comes` and goes a number, and the same manner to all of it. Where many
/// faces hang together in one crown each face has a number of its own. All else has the number `rest`.
fn add_numbered(out: &mut Mesh, m: &Mesh, comes: &dyn Fn(Dye) -> bool, rest: u8, as_what: Behaves) {
    const A_TUFT: usize = 12;
    let mut of = vec![rest; m.corners.len() / 3];
    let mut next = 0u64;
    let mut number = || { next += 1; (Key(0x1eaf).and(next).0 >> 40) as u32 % u32::from(OUT_OF_LEAF) };
    for part in parts(m) {
        let mine: Vec<u32> = part.triangles.into_iter().filter(|t| comes(m.dyes[m.corners[*t as usize * 3] as usize])).collect();
        if mine.is_empty() { continue; }
        if mine.len() <= A_TUFT {
            let n = number() as u8;
            for t in mine { of[t as usize] = n; }
            continue;
        }
        // The triangles of one face have corners in common, and lie next to one another.
        let mut last: Option<([u32; 3], u8)> = None;
        for t in mine {
            let own: [u32; 3] = std::array::from_fn(|k| m.corners[t as usize * 3 + k]);
            let n = match last { Some((c, n)) if own.iter().any(|k| c.contains(k)) => n, _ => number() as u8 };
            of[t as usize] = n;
            last = Some((own, n));
        }
    }
    let mut mine: BTreeMap<(u32, u8), u32> = BTreeMap::new();
    for (t, n) in of.into_iter().enumerate() {
        for i in &m.corners[t * 3..t * 3 + 3] {
            let k = *mine.entry((*i, n)).or_insert_with(|| {
                let i = *i as usize;
                let dye = match m.dyes[i] { Dye::Own(c, _) if comes(m.dyes[i]) => Dye::Own(c, as_what), Dye::Ink(kit::Ink::Blossom) if as_what == Behaves::Petal => Dye::Own([243, 205, 210], as_what), d => d };
                out.points.push(m.points[i]);
                out.faces.push(m.faces[i]);
                out.dyes.push(dye);
                out.numbers.push(n);
                out.points.len() as u32 - 1
            });
            out.corners.push(k);
        }
    }
}

/// A tree as it is drawn far off: the largest parts of its crown, and one straight post from the ground up into it in the place of trunk
/// and boughs. When the largest parts of all were kept, one kind lost its boughs and the crown hung in the air, and the next, whose boughs
/// are one with the trunk, lost its crown and stood there as four bare sticks.
fn on_a_post(whole: Mesh) -> Mesh {
    let left = thinned(whole.clone(), Detail::Far);
    if left.points.len() == whole.points.len() { return left; }
    let tall = high(&whole);
    let foot = whole.points.iter().enumerate().min_by(|a, b| a.1[1].total_cmp(&b.1[1])).map_or(0, |p| p.0);
    let Some(bark) = whole.dyes.get(foot).copied() else { return left };
    // Whatever has the colour of its foot is wood. So a tree without leaves and a cactus are all wood, and keep their own shape.
    let hue = |d: Dye| { let c = if let Dye::Own(c, _) = d { c.map(|v| f32::from(v) * f32::from(v)) } else { [1.0; 3] }; c.map(|v| v / c.iter().sum::<f32>().max(1.0)) };
    let is_wood = |p: &Part| hue(whole.dyes[whole.corners[p.triangles[0] as usize * 3] as usize]).iter().zip(hue(bark)).all(|(a, b)| (a - b).abs() < 0.05);
    let mut leaves: Vec<u32> = parts(&whole).iter().filter(|p| !is_wood(p)).flat_map(|p| p.triangles.iter().copied()).collect();
    leaves.sort_unstable();
    let mut crown = Mesh::default();
    add(&mut crown, &whole, &leaves);
    let crown = thinned(crown, Detail::Far);
    let (lo, hi) = crown.points.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), p| (std::array::from_fn(|k| lo[k].min(p[k])), std::array::from_fn(|k| hi[k].max(p[k]))));
    // What is green down to the ground hides its trunk.
    if crown.points.is_empty() || lo[1] < tall * 0.12 { return left; }
    let mut out = crown;
    let mut h = Hand::new(0, Detail::Far);
    // What is made by hand is turned round when it is done, with its front to the other side.
    h.bar([0.0; 3], [(lo[0] + hi[0]) * -0.5, lo[1] + (hi[1] - lo[1]) * 0.8, (lo[2] + hi[2]) * -0.5], tall * 0.07, [1.0; 4]);
    if let Some(post) = h.done() {
        let first = out.points.len() as u32;
        out.points.extend(post.points);
        out.faces.extend(post.faces);
        out.dyes.extend(post.dyes.iter().map(|_| bark));
        out.corners.extend(post.corners.iter().map(|c| c + first));
    }
    out
}

fn high(m: &Mesh) -> f32 { m.points.iter().map(|p| p[1]).fold(0.0, f32::max) }

// ---------------------------------------------------------------------------- fewer parts from afar

/// Whatever hangs together, a tuft, an ear, a limb: how far it reaches, and its triangles.
struct Part { lo: [f32; 3], hi: [f32; 3], triangles: Vec<u32> }

/// What a shape is put together of, in the order of its corners.
fn parts(m: &Mesh) -> Vec<Part> {
    // Corners at one place belong together.
    let mut places: BTreeMap<[i32; 3], u32> = BTreeMap::new();
    let at: Vec<u32> = m.points.iter().map(|p| { let next = places.len() as u32; *places.entry(p.map(|v| (v * 512.0).round() as i32)).or_insert(next) }).collect();
    let mut of: Vec<u32> = (0..places.len() as u32).collect();
    fn root(of: &mut [u32], mut a: u32) -> u32 { while of[a as usize] != a { of[a as usize] = of[of[a as usize] as usize]; a = of[a as usize]; } a }
    for t in m.corners.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| root(&mut of, at[i as usize]));
        of[b as usize] = a;
        let c = root(&mut of, c);
        of[c as usize] = root(&mut of, a);
    }
    let mut out: BTreeMap<u32, Part> = BTreeMap::new();
    for (n, t) in m.corners.chunks_exact(3).enumerate() {
        let r = root(&mut of, at[t[0] as usize]);
        let part = out.entry(r).or_insert(Part { lo: [f32::MAX; 3], hi: [f32::MIN; 3], triangles: Vec::new() });
        part.triangles.push(n as u32);
        for i in t { for k in 0..3 { part.lo[k] = part.lo[k].min(m.points[*i as usize][k]); part.hi[k] = part.hi[k].max(m.points[*i as usize][k]); } }
    }
    out.into_values().collect()
}

/// What was drawn at one level of detail only loses its smallest parts as one goes away from it:
/// first what is less than a dot at the usual height, then all but the outline.
fn thinned(m: Mesh, detail: Detail) -> Mesh {
    let (least, most) = match detail { Detail::Near => return m, Detail::Usual => (0.045, 220), Detail::Far => (0.16, 36) };
    if m.corners.len() / 3 <= most / 2 { return m; }
    let parts = parts(&m);
    let size = |b: &Part| (0..3).map(|k| b.hi[k] - b.lo[k]).fold(0.0, f32::max);
    let whole = m.points.iter().flatten().fold(0.0f32, |s, v| s.max(v.abs()));
    let mut order: Vec<(f32, usize)> = parts.iter().enumerate().map(|(n, p)| (size(p), n)).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let (mut keep, mut sum) = (Vec::new(), 0);
    for (n, (size, part)) in order.into_iter().enumerate() {
        let triangles = &parts[part].triangles;
        if n > 0 && (size < whole * least || sum + triangles.len() > most) { continue; }
        keep.extend_from_slice(triangles);
        sum += triangles.len();
    }
    keep.sort_unstable();
    let mut out = Mesh::default();
    add(&mut out, &m, &keep);
    out
}

/// Takes some triangles of a shape over into another.
fn add(out: &mut Mesh, m: &Mesh, triangles: &[u32]) {
    let mut mine = vec![u32::MAX; m.points.len()];
    for n in triangles {
        for i in &m.corners[*n as usize * 3..*n as usize * 3 + 3] {
            let i = *i as usize;
            if mine[i] == u32::MAX {
                mine[i] = out.points.len() as u32;
                out.points.push(m.points[i]);
                out.faces.push(m.faces[i]);
                out.dyes.push(m.dyes[i]);
            }
            out.corners.push(mine[i]);
        }
    }
}

// ---------------------------------------------------------------------------- animals

use fauna::Form as A;

const ANIMALS: &[(&[&str], A)] = &[
    (&["moose"], A::Moose),
    (&["roe_deer"], A::RoeDeer),
    (&["fox"], A::Fox),
    (&["otter"], A::Otter),
    (&["capybara"], A::Capybara),
    (&["white_tailed_deer"], A::WhiteTailedDeer),
    (&["raccoon"], A::Raccoon),
    (&["spotted_deer"], A::Chital),
    (&["wild_boar", "pigs"], A::WildBoar),
    (&["macaque", "baboon", "chimpanzee"], A::Macaque),
    (&["tiger", "jaguar"], A::Tiger),
    (&["monitor_lizard"], A::WaterMonitor),
    (&["red_kangaroo"], A::Kangaroo),
    (&["wallaby"], A::SwampWallaby),
    (&["koala"], A::Koala),
    (&["wombat"], A::Wombat),
    (&["hedgehog"], A::Echidna),
    (&["rabbit"], A::Rabbit),
    (&["golden_wolf", "coyote"], A::GoldenWolf),
    (&["sable"], A::Mongoose),
    (&["hare", "desert_hare"], A::CapeHare),
    (&["howler_monkey"], A::Howler),
    (&["sloth"], A::Sloth),
    (&["tapir"], A::Peccary),
    (&["caiman", "crocodile"], A::Caiman),
    (&["wildebeest"], A::Wildebeest),
    (&["zebra"], A::Zebra),
    (&["impala", "pronghorn", "oryx"], A::Impala),
    (&["cape_buffalo", "water_buffalo"], A::Buffalo),
    (&["giraffe"], A::Giraffe),
    (&["elephant", "forest_elephant"], A::Elephant),
    (&["warthog"], A::Warthog),
    (&["hippopotamus"], A::Hippo),
    (&["lion"], A::Lion),
    (&["spotted_hyena"], A::Hyena),
    (&["ostrich"], A::Ostrich),
    (&["red_deer"], A::RedDeer),
    (&["fallow_deer"], A::FallowDeer),
    (&["lynx"], A::Lynx),
    (&["badger", "wolverine"], A::Badger),
    (&["wild_horse", "horses"], A::Takhi),
    (&["marmot", "prairie_dog"], A::Marmot),
    (&["steppe_antelope"], A::MongolianGazelle),
    (&["fennec"], A::Corsac),
    (&["sand_gazelle", "ibex", "chamois", "goats"], A::GoiteredGazelle),
    (&["wild_reindeer", "reindeer"], A::Reindeer),
    (&["arctic_fox"], A::ArcticFox),
    (&["barnacle_goose"], A::BarnacleGoose),
    (&["gaur", "dairy_cows", "beef_cattle", "oxen"], A::Gaur),
    (&["two_humped_camel", "camels"], A::BactrianCamel),
    (&["dromedary"], A::Dromedary),
    (&["bison"], A::Bison),
    (&["musk_ox"], A::MuskOx),
    (&["guanaco"], A::Guanaco),
    (&["wolf"], A::Wolf),
    (&["brown_bear", "polar_bear"], A::BrownBear),
    (&["black_bear"], A::BlackBear),
    (&["puma", "cheetah"], A::Puma),
    (&["arctic_hare"], A::MountainHare),
    (&["lemming"], A::Lemming),
    (&["crane", "heron", "flamingo"], A::Crane),
    (&["stork"], A::WhiteStork),
    (&["great_bustard"], A::GreatBustard),
    (&["rhea"], A::Rhea),
    (&["emu"], A::Emu),
    (&["wild_turkey"], A::Turkey),
    (&["pheasant"], A::Pheasant),
    (&["peafowl"], A::Peafowl),
    (&["beaver"], A::Beaver),
    (&["grouse"], A::BlackGrouse),
    (&["grey_partridge"], A::HazelGrouse),
    (&["mallard"], A::CanadaGoose),
    (&["swan"], A::SwanGoose),
    (&["wild_ass"], A::Khulan),
    (&["hens"], A::Junglefowl),
];

/// Metres to the top of the head of a grown female without horns, watching. The stand-ins go by
/// outline, so that a bustard was as tall there as an ostrich and a wolverine as a bear.
const TALL: &[(&str, f32)] = &[
    ("dairy_cows", 1.6), ("beef_cattle", 1.6), ("oxen", 1.65), ("horses", 1.9), ("sheep", 0.95), ("goats", 1.0), ("pigs", 0.8), ("hens", 0.4), ("camels", 2.3), ("reindeer", 1.35), ("water_buffalo", 1.6),
    ("wild_reindeer", 1.5), ("musk_ox", 1.35), ("arctic_fox", 0.42), ("lemming", 0.12), ("arctic_hare", 0.5), ("barnacle_goose", 0.65), ("polar_bear", 1.6), ("chamois", 1.0), ("marmot", 0.32), ("moose", 2.1), ("brown_bear", 1.35),
    ("wolf", 0.95), ("beaver", 0.38), ("grouse", 0.42), ("wolverine", 0.5), ("lynx", 0.75), ("sable", 0.26), ("red_deer", 1.6), ("roe_deer", 1.0), ("white_tailed_deer", 1.25), ("fox", 0.5), ("badger", 0.36), ("wild_boar", 0.9), ("hare", 0.5),
    ("rabbit", 0.33), ("hedgehog", 0.2), ("black_bear", 1.05), ("raccoon", 0.37), ("wild_turkey", 0.95), ("pheasant", 0.45), ("grey_partridge", 0.3), ("otter", 0.32), ("crane", 1.2), ("heron", 0.95), ("fallow_deer", 1.15),
    ("wild_sheep", 1.0), ("ibex", 1.1), ("stork", 1.05), ("wild_horse", 1.65), ("steppe_antelope", 0.95), ("bison", 1.75), ("pronghorn", 1.15), ("prairie_dog", 0.3), ("coyote", 0.7), ("two_humped_camel", 2.3), ("wild_ass", 1.5),
    ("great_bustard", 0.95), ("dromedary", 2.3), ("golden_wolf", 0.65), ("desert_hare", 0.5), ("oryx", 1.5), ("sand_gazelle", 0.95), ("fennec", 0.32), ("monitor_lizard", 0.32), ("elephant", 3.3), ("giraffe", 4.8), ("zebra", 1.65),
    ("wildebeest", 1.5), ("cape_buffalo", 1.65), ("lion", 1.1), ("cheetah", 0.9), ("spotted_hyena", 0.95), ("hippopotamus", 1.55), ("ostrich", 2.4), ("impala", 1.2), ("warthog", 0.75), ("baboon", 0.8), ("crocodile", 0.5), ("tiger", 1.1),
    ("forest_elephant", 2.7), ("gaur", 1.8), ("spotted_deer", 1.15), ("macaque", 0.55), ("howler_monkey", 0.55), ("chimpanzee", 0.9), ("sloth", 0.5), ("jaguar", 0.85), ("tapir", 1.05), ("capybara", 0.6), ("peafowl", 0.95),
    ("red_kangaroo", 1.5), ("wallaby", 0.8), ("emu", 1.7), ("koala", 0.6), ("wombat", 0.42), ("guanaco", 1.6), ("puma", 0.85), ("rhea", 1.4), ("swan", 1.1), ("mallard", 0.4), ("flamingo", 1.3), ("caiman", 0.36),
];

/// The coats of what people keep. Nobody drew cattle, pigs, goats or horses before, so each wears
/// the shape of the wild kind it comes from, or of one as near, in the coat that breeders gave it.
fn coats() -> &'static BTreeMap<Key, Box<Palette>> {
    static COATS: OnceLock<BTreeMap<Key, Box<Palette>>> = OnceLock::new();
    COATS.get_or_init(|| KEPT.iter().map(|name| (key_of(name), coat_of(name))).collect())
}

const KEPT: [&str; 17] = ["dairy_cows", "beef_cattle", "oxen", "pigs", "goats", "ibex", "chamois", "horses", "polar_bear", "camels", "heron", "flamingo", "jaguar", "chimpanzee", "baboon", "oryx", "cheetah"];

/// A palette is large, so it is never carried about by value.
#[inline(never)]
fn coat_of(name: &str) -> Box<Palette> {
    let hex = |s: &str| crate::old::Colour::from_hex(s).expect("a colour written here");
    let mut p = Box::new(palette().clone());
    let f = &mut p.fauna;
    let mut cattle = |back: &str, low: &str| {
        let (back, low) = (hex(back), hex(low));
        (f.gaur, f.gaur_cow, f.gaur_calf, f.gaur_socks, f.gaur_pale, f.gaur_horn) = (back, back, back, low, low, hex("#d8cba6"));
    };
    match name {
        "dairy_cows" => cattle("#e9dfcc", "#8a5a3c"),
        "beef_cattle" => cattle("#9c5434", "#e6d8c0"),
        "oxen" => cattle("#b98a58", "#d9c7a2"),
        "pigs" => (f.boar, f.boar_dark, f.boar_snout, f.boar_piglet, f.boar_stripes) = (hex("#e6b4a0"), hex("#d8a08c"), hex("#d08f80"), hex("#ecc2b0"), hex("#ecc2b0")),
        "goats" => (f.goitered_gazelle, f.goitered_gazelle_winter, f.goitered_gazelle_white, f.goitered_gazelle_tail) = (hex("#d9cbb2"), hex("#e6dcc8"), hex("#f1e9da"), hex("#8b7a64")),
        "ibex" => (f.goitered_gazelle, f.goitered_gazelle_winter) = (hex("#8c7257"), hex("#6f5c49")),
        "chamois" => (f.goitered_gazelle, f.goitered_gazelle_winter) = (hex("#96683f"), hex("#4e3b2e")),
        "horses" => (f.takhi, f.takhi_winter, f.takhi_dark, f.takhi_pale) = (hex("#7d4b2c"), hex("#7d4b2c"), hex("#2f221b"), hex("#8d5936")),
        "polar_bear" => (f.brown_bear, f.brown_bear_pale, f.brown_bear_dark) = (hex("#efe8d6"), hex("#f6f1e4"), hex("#d9cfb8")),
        // Near relations in the shape of another: a heron is no small crane, nor a jaguar a tiger.
        "heron" => (f.crane, f.crane_black, f.crane_white, f.crane_red, f.crane_bill) = (hex("#8f9aa6"), hex("#3a4048"), hex("#eeeae0"), hex("#eeeae0"), hex("#d9a441")),
        "flamingo" => (f.crane, f.crane_black, f.crane_white, f.crane_red, f.crane_bill, f.crane_bill_dark) = (hex("#f0a49c"), hex("#dd6a70"), hex("#f6c3bb"), hex("#f0a49c"), hex("#e8cfc0"), hex("#2b2326")),
        "jaguar" => (f.tiger, f.tiger_stripes) = (hex("#cf9a4a"), hex("#7d5424")),
        "chimpanzee" => (f.macaque, f.macaque_rump, f.macaque_face) = (hex("#2d2826"), hex("#2d2826"), hex("#6a5446")),
        "baboon" => (f.macaque, f.macaque_rump) = (hex("#8c7c56"), hex("#b0605a")),
        "oryx" => (f.impala, f.impala_flank, f.impala_dark) = (hex("#dccdb4"), hex("#cdb898"), hex("#2f2723")),
        "cheetah" => f.puma = hex("#dcb06a"),
        _ => {}
    }
    p
}

fn forms() -> &'static BTreeMap<Key, A> {
    static KNOWN: OnceLock<BTreeMap<Key, A>> = OnceLock::new();
    KNOWN.get_or_init(|| ANIMALS.iter().flat_map(|(names, form)| names.iter().map(|n| (key_of(n), *form))).collect())
}
pub(crate) fn flies(key: Key) -> bool { forms().get(&key).is_some_and(|f| f.flies()) }

/// Metres from the ground to the top of a beast.
pub(crate) fn tall(key: Key) -> f32 {
    static HEIGHTS: OnceLock<BTreeMap<Key, f32>> = OnceLock::new();
    let told = HEIGHTS.get_or_init(|| TALL.iter().map(|(n, m)| (key_of(n), *m)).collect()).get(&key).copied();
    told.unwrap_or_else(|| high(&Plain.make(&Piece { what: PieceWhat::Animal { key, male: false, state: AnimalState::Standing }, turn: 1 }, Detail::Far)))
}

pub(crate) fn beast(key: Key, male: bool, state: AnimalState, turn: u8, detail: Detail) -> Option<Mesh> {
    let known = forms();
    let sheep = key == key_of("sheep") || key == key_of("wild_sheep");
    let form = match known.get(&key) { Some(form) => *form, None if sheep => A::GoiteredGazelle, None => return None };
    let pal: &Palette = coats().get(&key).map_or_else(|| palette(), |p| &**p);
    let site = Site::level(Vec3::ZERO, 0.0);
    let plain = tall(key);
    let build = |a: &Animal| { let mut b = MeshBuf::default(); if sheep { fleece(&mut b, a, key == key_of("sheep")); } else { animal(&mut b, &site, a, pal); } b };
    let usual = build(&Animal::standing(form));
    let high = usual.bounds()?.1.y;
    let a = Animal {
        head: if state == AnimalState::Grazing { 1.0 } else { 0.0 },
        coat: if state == AnimalState::WinterCoat { 1.0 } else { 0.0 },
        male,
        tint: f32::from(turn) / 7.0,
        stride: match state { AnimalState::Walking => if turn % 2 == 0 { 0.8 } else { -0.8 }, AnimalState::Flying => f32::from(turn) / 3.5 - 1.0, _ => 0.0 },
        flying: state == AnimalState::Flying && form.flies(),
        ..Animal::standing(form)
    };
    let taking = Taking::nose().scaled(plain / high / crate::taken::METRE);
    let mut out = Mesh::default();
    taking.plain(&build(&a), &mut out);
    if state == AnimalState::WithYoung {
        // It stands at its mother's side, a little behind.
        let mut young = build(&Animal { size: 0.6, male: false, tint: 0.9, ..Animal::standing(form) });
        for p in &mut young.pos { p[0] -= high * 0.35; p[2] += high * 0.55; }
        taking.plain(&young, &mut out);
    }
    Some(thinned(out, detail))
}

/// A sheep, which nobody had drawn: a round fleece on thin dark legs, built with the hand that
/// built the others.
fn fleece(b: &mut MeshBuf, a: &Animal, kept: bool) {
    let s = a.size * fauna::LARGER;
    let of = |s: &str| *crate::old::Colour::from_hex(s).expect("a colour written here");
    let wool = shade(if kept { of("#efe7d6") } else { of("#a98e6c") }, 0.94 + 0.1 * a.tint);
    let dark = if kept { of("#4a4038") } else { of("#7b6450") };
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * s;
    let swing = 0.0016 * a.stride;
    for (x, z, k) in [(0.0046, 0.0019, 1.0), (0.0046, -0.0019, -1.0), (-0.0046, 0.0019, -1.0), (-0.0046, -0.0019, 1.0)] { b.beam(v(x, 0.0055, z), v(x + swing * k, -0.0004, z), 0.0013 * s, dark); }
    b.ball(v(0.0, 0.0086, 0.0), 0.0046 * s, 0.0040 * s, 7, 4, wool, 0.4);
    b.ball(v(-0.0036, 0.0084, 0.0), 0.0042 * s, 0.0037 * s, 7, 4, wool, 1.1);
    b.ball(v(0.0034, 0.0089, 0.0), 0.0040 * s, 0.0037 * s, 7, 4, wool, 2.0);
    let down = a.head;
    let poll = v(0.0068, 0.0118 - 0.0068 * down, 0.0);
    let nose = v(0.0098, 0.0104 - 0.0088 * down, 0.0);
    b.beam(v(0.0046, 0.0098, 0.0), poll, 0.0031 * s, wool);
    b.beam(poll, nose, 0.0021 * s, dark);
    for side in [-1.0f32, 1.0] {
        b.beam(poll + v(0.0, 0.0006, 0.0008 * side), poll + v(-0.0004, 0.0004, 0.0027 * side), 0.0008 * s, dark);
        if a.male {
            // Horns that curl back round the ears.
            let horn = of("#cdbb92");
            let (p, q) = (poll + v(-0.0016, 0.0013, 0.0021 * side), poll + v(-0.0014, -0.0010, 0.0029 * side));
            b.beam(poll + v(0.0, 0.0010, 0.0006 * side), p, 0.0011 * s, horn);
            b.beam(p, q, 0.0010 * s, horn);
            b.beam(q, q + v(0.0018, 0.0002, 0.0004 * side), 0.0008 * s, horn);
        }
    }
}
