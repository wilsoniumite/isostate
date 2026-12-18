//! The showcase in the game: the fair's things built and drawn, each block at
//! the level of detail the game would draw it at from where the camera is; the
//! labels over everything; and the card where the family's would be, with the
//! seasons, the places to go, the labels and the tour. The game's clock, tabs,
//! side panel, timeline and map views are hidden (`NotInShowcase`).
//!
//! F5 reads the map and the look again: the showcase is opened afresh where
//! the camera stands, reading `showcase.txt` and `look.toml` beside the game,
//! if they are there (`reload`).

#![allow(deprecated)]

use std::sync::Arc;

use bevy::prelude::*;
use bevy::tasks::{block_on, poll_once, AsyncComputeTaskPool, Task};
use isostate_gen::houses::Detail;
use isostate_gen::Model;

use super::fair::{Fair, Mark, SWATCHES, VEHICLES};
use super::find::Found;
use super::NotInShowcase;
use crate::look::{TheLook, ToColor};
use crate::meshkit::{self, Builder};
use crate::ui::{self, card, text, BTN, INK, MUTED};
use crate::{Data, Orbit, UiFont};

/// The showcase's state.
#[derive(Resource)]
pub struct Showcase {
    pub fair: Arc<Fair>,
    /// the places the map names, in cells, and their names
    pub names: Vec<(Vec2, String)>,
    /// where the map was read from
    pub from: String,
    /// labels over everything (L)
    pub labels: bool,
    /// what was clicked last, at the fair: the block and its slot
    pub selected: Option<(usize, usize)>,
    /// the phase of the year shown: 0 midwinter, 0.5 midsummer
    pub season: f32,
    /// the tour: the stop it is at, and how long it has stood there
    pub tour: Option<(usize, f32)>,
    /// a flight of the camera: from, to, and how far along
    fly: Option<(Orbit, Orbit, f32)>,
    /// everything with a name, and where it is (find.rs): set once the towns are placed
    pub found: Vec<Found>,
    /// the card folded to its title (Lexi 118)
    pub folded: bool,
    /// the plant or the animal of a real place clicked last (the animal while it is followed),
    /// and what the card says of it (what.rs)
    pub named: Option<(super::what::Clicked, super::what::Words)>,
}

impl Showcase {
    pub fn new(fair: Arc<Fair>, names: Vec<(Vec2, String)>, from: String) -> Showcase {
        Showcase { fair, names, from, labels: true, selected: None, season: 0.55, tour: None, fly: None, found: Vec::new(), folded: false, named: None }
    }
}

/// The camera on the thing the words name, where `--go` puts it (find.rs `camera_on`): a script's
/// `go:` and a frame recorder's plan's (frames.rs). Its full name, or why there is none.
pub fn aim(world: &mut World, words: &str) -> Result<String, String> {
    let Some(show) = world.get_resource::<Showcase>() else {
        return Err(format!("go:{words}: go is for the showcase (--showcase)"));
    };
    let Some(i) = super::find::find(&show.found, words) else {
        return Err(format!("go:{words}: nothing at the showcase is called that; --showcase --list lists everything there"));
    };
    let ((x, z), d) = super::find::camera_on(&show.found[i]);
    let name = super::find::full_name(&show.found, i);
    let y = crate::world::height_at(&world.resource::<Data>().g, x, z).max(0.0);
    let mut o = world.resource_mut::<Orbit>();
    o.target = Vec3::new(x, y, z);
    o.dist = d;
    Ok(name)
}

impl Clone for Orbit {
    fn clone(&self) -> Orbit {
        Orbit { target: self.target, yaw: self.yaw, pitch: self.pitch, dist: self.dist, floor: self.floor }
    }
}

/// The places the card and the tour go to: a name, where (in cells), and from how far.
fn stops(show: &Showcase) -> Vec<(String, Vec2, f32)> {
    show.found.iter().filter(|f| f.is_stop()).map(|f| (f.name.clone(), f.middle(), f.dist)).collect()
}

/// A block of the fair drawn at a level of detail: the meshes of its sheet's things.
#[derive(Component)]
struct BlockPart(usize);

/// A plinth under a block, or the depot's: the ground its sheet asks for, coloured by the season.
#[derive(Component)]
struct Plinth(isostate_gen::sheets::Land);

/// What each block is drawn at, and what is being made for it.
#[derive(Resource, Default)]
pub(crate) struct Levels {
    shown: Vec<Option<Detail>>,
    making: Vec<Option<(Detail, Task<Model>)>>,
    /// when the levels were last looked at, seconds
    looked: f32,
}

/// A label over the map: where it stands, and what it is.
#[derive(Component)]
struct FairLabel {
    at: Vec3,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    District,
    Title,
    /// a thing of a block, shown while its block is drawn close up
    Thing(usize),
    /// a swatch, a vehicle, a place of the water bay
    Place,
}

/// How many blocks are made at once.
const MAKING_AT_ONCE: usize = 6;

pub fn plugin(app: &mut App) {
    app.init_resource::<Levels>()
        .init_resource::<super::roam::Roaming>()
        .init_resource::<super::what::Stands>()
        // (in a game that is the showcase: the program plays games too, program.rs)
        .add_systems(PostStartup, (spawn_stage, spawn_card).after(ui::setup_hud).run_if(resource_exists::<Showcase>))
        .add_systems(Update, (levels, finish, grow_biomes, grow_wilds, place_leaves, wild_animals_by_season, wild_blossom, super::roam::roam, (card_clicks, season_bar, keys, tour, picks, super::what::names, fly).chain(), season, card_text, place_labels).chain().run_if(resource_exists::<Showcase>))
        .add_systems(PostUpdate, hide_game_parts.run_if(resource_exists::<Showcase>));
}

/// The height of the ground at a spot of the map, as drawn.
fn ground_y(data: &Data, p: Vec2) -> f32 {
    crate::world::height_at(&data.g, p.x, p.y).max(0.0)
}

#[allow(clippy::too_many_arguments)]
fn spawn_stage(
    mut commands: Commands,
    show: Res<Showcase>,
    data: Res<Data>,
    look: Res<TheLook>,
    font: Res<UiFont>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut levels: ResMut<Levels>,
    mut forced: ResMut<crate::SeasonMats>,
) {
    let lk = &look.0;
    let f = &font.0;
    let fair = &show.fair;
    forced.forced = Some(show.season);
    levels.shown = vec![None; fair.blocks.len()];
    levels.making = (0..fair.blocks.len()).map(|_| None).collect();
    // the plinths, a little proud of the ground
    let mut plinth = |commands: &mut Commands, lo: Vec2, hi: Vec2, land: isostate_gen::sheets::Land| {
        let y = ground_y(&data, (lo + hi) * 0.5) + 0.0015;
        let pad = 0.02;
        let mat = materials.add(StandardMaterial { base_color: crate::lab::ground_colour(lk, land, show.season).color(), perceptual_roughness: 1.0, ..default() });
        commands.spawn((Mesh3d(meshes.add(crate::terrain::plane(lo.x - pad, lo.y - pad, hi.x + pad, hi.y + pad, y))), MeshMaterial3d(mat), Plinth(land), bevy::light::NotShadowCaster));
    };
    for b in &fair.blocks {
        plinth(&mut commands, b.lo, b.hi, b.land());
    }
    plinth(&mut commands, fair.depot.0, fair.depot.1, isostate_gen::sheets::Land::Yard);
    // the vehicles at rest on the depot's ground
    let vc = crate::vertex_coloured(&mut materials, lk, lk.surfaces.buildings);
    let mut meshes_of: Vec<Builder> = vec![crate::trains::cart_mesh(lk), crate::boats::boat_mesh(lk)];
    meshes_of.extend(super::fair::STOCK_AT_REST.iter().map(|&k| crate::stock::mesh(k, lk)));
    for (&(name, along), mesh) in VEHICLES.iter().zip(meshes_of) {
        let p = Vec2::new(fair.depot.0.x + along, (fair.depot.0.y + fair.depot.1.y) * 0.5);
        let y = ground_y(&data, p) + 0.002;
        commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(mesh))), MeshMaterial3d(vc.clone()), Transform::from_xyz(p.x, y, p.y).with_rotation(Quat::from_rotation_y(0.5))));
        label(&mut commands, f, name, Vec3::new(p.x, y, p.y + 0.05), Kind::Place, 12.5);
    }
    // the labels: the districts, the sheets, the swatches, the places of the water bay
    for d in &fair.districts {
        let at = Vec2::new((d.lo.x + d.hi.x) * 0.5, d.lo.y - 0.32);
        label(&mut commands, f, &d.name, Vec3::new(at.x, ground_y(&data, at), at.y), Kind::District, 18.0);
    }
    for b in &fair.blocks {
        let at = Vec2::new((b.lo.x + b.hi.x) * 0.5, b.lo.y + 0.02);
        pill(&mut commands, f, &b.source.name(), Vec3::new(at.x, ground_y(&data, at), at.y), Kind::Title, 13.0, b.mark());
    }
    for s in &fair.swatches {
        let at = s.lo + Vec2::splat(super::fair::SWATCH as f32 * 0.5);
        label(&mut commands, f, s.name, Vec3::new(at.x, ground_y(&data, at), at.y), Kind::Place, 13.0);
    }
    for (p, name) in &show.names {
        label(&mut commands, f, name, Vec3::new(p.x, ground_y(&data, *p), p.y), Kind::Place, 13.0);
    }
}

/// The side of the squares the showcase's planted trees go to the card in, in cells: a real
/// place's island is some twenty cells across, so a few dozen squares to an island, and a district
/// of the land of biomes two. The engine leaves a square out of each view it is out of, the sun's
/// shadows too, and `crate::show_trees` one too far off for its trees to be seen (Lexi 110), as a
/// game's trees go by squares (`crate::year::TREE_SQUARE`). Drawn whole, an island's trees went
/// into every view and every shadow while any of them was near, and the showcase's frames took
/// two seconds and more here with no graphics card wherever the camera stood.
pub const TREE_SQUARE: f32 = 4.0;

/// Trees of one kind in squares (`TREE_SQUARE`, cut by `crate::year::cut_squares`), each square a
/// thing of its own with `with`, and under `parent` where there is one. Drawn together they are
/// the same triangles.
fn spawn_squares(commands: &mut Commands, meshes: &mut Assets<Mesh>, trees: Builder, with: impl Bundle + Clone, parent: Option<Entity>) {
    if trees.is_empty() {
        return;
    }
    for piece in crate::year::cut_squares(trees, TREE_SQUARE, usize::MAX) {
        if piece.is_empty() {
            continue;
        }
        let mut e = commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(piece))), with.clone()));
        if let Some(p) = parent {
            e.insert(ChildOf(p));
        }
    }
}

/// The land of biomes' plants, grown once the trees' materials are made: each district's by the
/// catalogue's rule from its place's climate (biomes.rs `plants`), and its label with what grows
/// there.
#[allow(clippy::too_many_arguments)]
fn grow_biomes(mut commands: Commands, show: Res<Showcase>, font: Res<UiFont>, data: Res<Data>, look: Res<TheLook>, mats: Option<Res<crate::year::Materials>>, mut meshes: ResMut<Assets<Mesh>>, mut kept: ResMut<crate::canopy::Kept>, mut done: Local<bool>) {
    let Some(mats) = mats else { return };
    if *done {
        return;
    }
    *done = true;
    let land = &show.fair.biomes;
    if land.districts.is_empty() {
        return;
    }
    let cat = crate::living::Catalogue::standard();
    let started = std::time::Instant::now();
    let ground = |x: f32, z: f32| crate::world::height_at(&data.g, x, z).max(0.0);
    let mut grown = 0;
    // (and summed into the canopy the ground paints far off where they have gone, by the island's
    // year as they are drawn: canopy.rs)
    let mut canopy = crate::canopy::Canopy::new(data.g.w, data.g.h);
    for d in &land.districts {
        let (model, counts) = super::biomes::plants(d, cat, &look.0.palette, &ground);
        grown += counts.iter().sum::<usize>();
        let green = model.green;
        canopy.add_green(&green, 0);
        spawn_squares(&mut commands, &mut meshes, green.evergreen, (MeshMaterial3d(mats.evergreen.clone()), crate::Evergreen), None);
        spawn_squares(&mut commands, &mut meshes, green.leaves, (MeshMaterial3d(mats.leaves.clone()), crate::Leaves(0)), None);
        spawn_squares(&mut commands, &mut meshes, green.bare, (MeshMaterial3d(mats.bare.clone()), crate::BareLimbs(0)), None);
        let slots = d.across().pow(2);
        let at = Vec2::new(d.middle().x, d.lo.y + 0.3 * (d.hi.y - d.lo.y));
        let words = format!("{}\n{}", d.name(cat), super::biomes::what_grows(cat, &counts, slots).join("\n"));
        label(&mut commands, &font.0, &words, Vec3::new(at.x, ground_y(&data, at), at.y), Kind::Place, 13.0);
    }
    kept.add_wild(canopy);
    let at = Vec2::new((land.lo.x + land.hi.x) * 0.5, land.lo.y - 1.5);
    label(&mut commands, &font.0, "The land of biomes", Vec3::new(at.x, 0.0, at.y), Kind::District, 18.0);
    eprintln!("showcase: the land of biomes grew {grown} plants in {} districts in {:.2} s", land.districts.len(), started.elapsed().as_secs_f32());
}

/// A real place's land's plants, grown once the trees' materials are made: each on its kind of
/// ground by the catalogue's rule from the place's climate (wilds.rs `plants`), and its label with
/// what its ground is and what grows there.
#[allow(clippy::too_many_arguments)]
fn grow_wilds(mut commands: Commands, show: Res<Showcase>, font: Res<UiFont>, data: Res<Data>, look: Res<TheLook>, mats: Option<Res<crate::year::Materials>>, mut tree_mats: ResMut<Assets<crate::tree_fade::TreeMaterial>>, mut materials: ResMut<Assets<StandardMaterial>>, mut meshes: ResMut<Assets<Mesh>>, mut roaming: ResMut<super::roam::Roaming>, (mut kept, mut years, mut stands): (ResMut<crate::canopy::Kept>, ResMut<crate::canopy::Years>, ResMut<super::what::Stands>), mut done: Local<bool>) {
    let Some(mats) = mats else { return };
    if *done {
        return;
    }
    *done = true;
    let cat = crate::living::Catalogue::standard();
    // each place's plants, and its animals set down among them (drawn below), grown on its own
    // (how long it took kept for the line it is reported in), the places side by side
    let all: Vec<_> = {
        use rayon::prelude::*;
        show.fair.wilds.par_iter().map(|w| {
            let started = std::time::Instant::now();
            let grown = super::wilds::grow(w, cat, &look.0.palette, &data.g);
            let herds = super::wilds::keep(w, cat, &data.g, &grown);
            (grown, herds, started.elapsed())
        }).collect()
    };
    // (each place's trees summed into the canopy the ground paints far off where they have gone,
    // the leaves and the limbs by the place's own year where it has one: canopy.rs)
    let mut canopy = crate::canopy::Canopy::new(data.g.w, data.g.h);
    for (wild, (w, (grown, herds, took))) in show.fair.wilds.iter().zip(all).enumerate() {
        let started = std::time::Instant::now();
        let ground = |x: f32, z: f32| crate::world::height_at(&data.g, x, z).max(0.0);
        let super::wilds::Grown { model, counts, sites, thicket, blossom, years: theirs, stood, .. } = grown;
        // (each plant where it stands, for a click to say what it is)
        stands.add(w.place, theirs.iter().map(|(y, _)| *y).collect(), stood);
        let mut green = model.green;
        // where the place's broadleaves keep their leaves the year round (the tides water the
        // Sundarbans' ground through its dry season: `Place::ever_in_leaf`), they are drawn with
        // the evergreens, and their bare limbs not at all
        if cat.places[w.place].ever_in_leaf() {
            let leaves = std::mem::take(&mut green.leaves);
            green.evergreen.append(leaves);
            green.bare = Default::default();
        }
        let year = cat.places[w.place].leafing();
        canopy.add_green(&green, years.slot(0, year));
        for (y, g) in &theirs {
            canopy.add_green(g, years.slot(0, Some(*y)));
        }
        spawn_squares(&mut commands, &mut meshes, std::mem::take(&mut green.evergreen), (MeshMaterial3d(mats.evergreen.clone()), crate::Evergreen), None);
        // the broadleaves by the place's own year, where it has one, and those that go by one of
        // their own (wilds.rs `Grown::years`, Tadoba's teak): their leaves under a material of
        // their own for each year, tinted for it (`place_leaves`)
        for (year, green) in std::iter::once((year, green)).chain(theirs.into_iter().map(|(y, g)| (Some(y), g))) {
            let leaves_mat = match (year, tree_mats.get(&mats.leaves).cloned()) {
                (Some(_), Some(m)) => tree_mats.add(m),
                _ => mats.leaves.clone(),
            };
            match year {
                Some(y) => {
                    spawn_squares(&mut commands, &mut meshes, green.leaves, (MeshMaterial3d(leaves_mat), crate::Leaves(0), crate::OwnYear(y)), None);
                    spawn_squares(&mut commands, &mut meshes, green.bare, (MeshMaterial3d(mats.bare.clone()), crate::BareLimbs(0), crate::OwnYear(y)), None);
                }
                None => {
                    spawn_squares(&mut commands, &mut meshes, green.leaves, (MeshMaterial3d(leaves_mat), crate::Leaves(0)), None);
                    spawn_squares(&mut commands, &mut meshes, green.bare, (MeshMaterial3d(mats.bare.clone()), crate::BareLimbs(0)), None);
                }
            }
        }
        // the flowers of the trees drawn with them (the wattles' gold) or their fruit (the date
        // palms' dates, the sausage trees' sausages), each plant's on land of each coldness under
        // a set of its own, shown in its weeks (`wild_blossom`); drawn as the evergreens are, near
        // and far (`crate::show_trees`)
        for b in blossom {
            let Some(blooms) = cat.plants[b.plant].blooms else { continue };
            let set = commands.spawn((Transform::default(), Visibility::Hidden, WildBlossom { place: w.place, blooms, cold: b.cold })).id();
            spawn_squares(&mut commands, &mut meshes, b.mesh, (MeshMaterial3d(mats.evergreen.clone()), crate::Evergreen), Some(set));
        }
        // its animals, a set for its summer and one for its winter, or for its low water and its
        // high water, or for the rains and the dry season, shown by its own months
        // (`wild_animals_by_season`), and where it has a dry season one for the whole year of
        // those that keep the same ground through it; in a matt paint of their own, walking about
        // among the trees (roam.rs)
        let [first, lean, year] = herds;
        let (in_first, in_lean, in_year) = (first.counts.clone(), lean.counts.clone(), year.counts.clone());
        let coat = crate::vertex_coloured(&mut materials, &look.0, look.0.surfaces.foliage);
        for (herd, lean) in [(first, Some(false)), (lean, Some(true)), (year, None)] {
            if !herd.beasts.is_empty() {
                let parent = commands.spawn((Transform::default(), Visibility::Hidden, WildAnimals { place: w.place, lean })).id();
                roaming.add(&mut commands, parent, w.place, wild, lean, &herd.beasts, &ground, &coat, &mut meshes, &look.0.palette);
            }
        }
        roaming.keep_out(wild, thicket);
        let land: usize = sites.iter().sum();
        let seasons = cat.places[w.place].seasons();
        let lives = super::wilds::what_lives(cat, &in_first, &in_lean, &in_year, seasons);
        let words = format!("{}\nthe ground: {}\n{}{}", w.name, super::wilds::kinds_of_ground(&sites), super::biomes::what_grows(cat, &counts, land).join("\n"), lives.iter().map(|l| format!("\n{l}")).collect::<String>());
        label(&mut commands, &font.0, &words, Vec3::new(w.mark.x, ground_y(&data, w.mark), w.mark.y), Kind::Place, 13.0);
        let top = Vec2::new((w.lo.x + w.hi.x) * 0.5, w.lo.y - 1.0);
        label(&mut commands, &font.0, &w.name, Vec3::new(top.x, 0.0, top.y), Kind::District, 18.0);
        let [n_first, n_lean, n_year] = [&in_first, &in_lean, &in_year].map(|c| c.iter().sum::<usize>());
        let keeps = match seasons {
            Some([one, two]) if n_first + n_lean > 0 => format!("{n_first} animals {one}, {n_lean} {two}{}", if n_year > 0 { format!(", {n_year} the year round") } else { String::new() }),
            _ => format!("{} animals the year round", n_first + n_year),
        };
        eprintln!("showcase: {} grew {} plants on {land} slots of land ({}) and keeps {keeps}, in {:.2} s", w.name, counts.iter().sum::<usize>(), super::wilds::kinds_of_ground(&sites), (took + started.elapsed()).as_secs_f32());
    }
    kept.add_wild(canopy);
}

/// A real place's animals for its summer or for its winter, for its low water or its high water,
/// or for the rains or the dry season (`lean`: `super::wilds::animals`); or for the whole year
/// (none), those that keep the same ground through a dry season.
#[derive(Component)]
struct WildAnimals {
    place: usize,
    lean: Option<bool>,
}

/// A real place's animals shown as its own months have them: the winter's set while the place is
/// in its winter, the high water's while its waters are high, or the dry season's while it is in
/// it (`Place::lean_at`), the other the rest of the year; the whole year's always.
fn wild_animals_by_season(clock: Res<crate::SeasonClock>, sm: Option<Res<crate::SeasonMats>>, mut sets: Query<(&WildAnimals, &mut Visibility)>) {
    let ph = crate::season_phase(&clock, sm.and_then(|sm| sm.forced));
    let cat = crate::living::Catalogue::standard();
    for (set, mut vis) in &mut sets {
        let want = if set.lean.is_none_or(|l| cat.places[set.place].lean_at(ph) == l) { Visibility::Inherited } else { Visibility::Hidden };
        vis.set_if_neq(want);
    }
}

/// The flowers of a real place's plants of one kind on its land of one coldness (wilds.rs
/// `Blossom`): when its months warm through `blooms`, `cold` degrees colder than the place's; or
/// its fruit, when they cool through them; or either through its rains (`living::Blooms`).
#[derive(Component)]
struct WildBlossom {
    place: usize,
    blooms: crate::living::Blooms,
    cold: f32,
}

/// A real place's trees' flowers shown while they are out by its own months (`Place::shows`):
/// Ballarat's wattles gold from late July to the middle of October, a few weeks later on its hills;
/// and their fruit while it hangs, Cairo's dates from the middle of August to the middle of October,
/// a week or two later in its marsh, and the Serengeti's sausages through its rains, from about
/// the 12th of October to the end of May.
fn wild_blossom(clock: Res<crate::SeasonClock>, sm: Option<Res<crate::SeasonMats>>, mut sets: Query<(&WildBlossom, &mut Visibility)>) {
    let ph = crate::season_phase(&clock, sm.and_then(|sm| sm.forced));
    let cat = crate::living::Catalogue::standard();
    for (set, mut vis) in &mut sets {
        let out = cat.places[set.place].shows(set.blooms, ph, set.cold) >= 0.5;
        vis.set_if_neq(if out { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The leaves of a real place's broadleaves tinted for its own year (`crate::OwnYear`): gold when
/// its trees are, not when the island's are. Their showing and hiding is `crate::show_trees`'s.
fn place_leaves(clock: Res<crate::SeasonClock>, sm: Option<Res<crate::SeasonMats>>, look: Res<TheLook>, own: Query<(&crate::OwnYear, &MeshMaterial3d<crate::tree_fade::TreeMaterial>), With<crate::Leaves>>, mut tree_mats: ResMut<Assets<crate::tree_fade::TreeMaterial>>, mut last: Local<Option<i32>>) {
    let ph = crate::season_phase(&clock, sm.and_then(|sm| sm.forced));
    // only when the season moves, as `crate::seasons` does
    let step = (ph * 192.0).floor() as i32;
    if *last == Some(step) || own.is_empty() {
        return;
    }
    *last = Some(step);
    for (year, m) in &own {
        if let Some(mut mat) = tree_mats.get_mut(&m.0) {
            mat.base.base_color = crate::leaf_tint(&look.0, year.0.island_phase(ph));
        }
    }
}

/// A label over the map, placed every frame (`place_labels`).
fn label(commands: &mut Commands, f: &Handle<Font>, words: &str, at: Vec3, kind: Kind, size: f32) {
    pill(commands, f, words, at, kind, size, Mark::Built);
}

/// The bubble of a thing (or a block) that shows a kind of building no game of the census built
/// (Lexi, 4 December 2026: "mark the buildings (on the test island) that never show up once,
/// maybe by making their bubble red?"), and its words.
pub const NEVER: Color = Color::srgba(0.80, 0.20, 0.17, 0.92);
pub const NEVER_INK: Color = Color::srgb(1.0, 0.97, 0.94);
/// The bubble of a thing drawn the way the game no longer draws (the works generator before the
/// works were laid out on their plots): grey, so that it does not read as never built (Lexi, 5
/// December 2026, note 121: "Figure out why essentially none of the works actually show up in
/// the actual simulation").
pub const RETIRED: Color = Color::srgba(0.42, 0.44, 0.47, 0.90);

/// A label, its bubble red if it is of a thing no game built, grey if the game no longer draws it so.
#[allow(clippy::too_many_arguments)]
fn pill(commands: &mut Commands, f: &Handle<Font>, words: &str, at: Vec3, kind: Kind, size: f32, mark: Mark) {
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(LABEL_W), justify_content: JustifyContent::Center, ..default() },
            Visibility::Hidden,
            GlobalZIndex(2),
            FairLabel { at, kind },
            bevy::ui::FocusPolicy::Pass,
        ))
        .with_children(|slot| {
            let strong = kind == Kind::District;
            slot.spawn((
                Node { padding: UiRect::axes(Val::Px(if strong { 10.0 } else { 7.0 }), Val::Px(if strong { 3.0 } else { 1.0 }) ), border_radius: BorderRadius::all(Val::Px(9.0)), ..default() },
                BackgroundColor(match mark {
                    Mark::Never => NEVER,
                    Mark::Retired => RETIRED,
                    Mark::Built => Color::srgba(0.99, 0.97, 0.92, if strong { 0.92 } else { 0.85 }),
                }),
                bevy::ui::FocusPolicy::Pass,
            ))
            .with_children(|pill| {
                pill.spawn((text(f, words, size, if mark == Mark::Built { INK } else { NEVER_INK }), TextLayout { justify: Justify::Center, ..default() }));
            });
        });
}

const LABEL_W: f32 = 320.0;

/// Which level each block should be drawn at, from where the camera stands, and the making of
/// those that are not.
fn levels(time: Res<Time>, show: Res<Showcase>, orbit: Res<Orbit>, look: Res<TheLook>, data: Res<Data>, mut levels: ResMut<Levels>) {
    let now = time.elapsed_secs();
    if now - levels.looked < 0.25 && levels.shown.iter().all(Option::is_some) {
        return;
    }
    levels.looked = now;
    let lod = crate::scatter::Lod::of_camera((orbit.target.x, orbit.target.z), orbit.dist);
    let focus = Vec2::new(orbit.target.x, orbit.target.z);
    // the nearest blocks first
    let mut order: Vec<usize> = (0..show.fair.blocks.len()).collect();
    order.sort_by(|&a, &b| show.fair.blocks[a].middle().distance(focus).total_cmp(&show.fair.blocks[b].middle().distance(focus)));
    let mut busy = levels.making.iter().filter(|m| m.is_some()).count();
    for b in order {
        let block = &show.fair.blocks[b];
        let want = lod.at(block.middle().x, block.middle().y);
        if levels.shown[b] == Some(want) || levels.making[b].as_ref().is_some_and(|(d, _)| *d == want) || busy >= MAKING_AT_ONCE {
            continue;
        }
        let (source, slots) = (block.source.clone(), block.slots.clone());
        let y = ground_y(&data, block.middle());
        let lk = look.0.clone();
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let cells = source.cells(&lk.palette, want);
            let mut all = Model::default();
            for s in &slots {
                all.merge_at(&cells[s.row][s.col].model, Vec3::new(s.origin.x, y, s.origin.y));
            }
            all
        });
        levels.making[b] = Some((want, task));
        busy += 1;
    }
}

/// A block made: its old meshes go and the new ones are drawn in the game's own materials, the
/// trees turning with the seasons as the island's do; close up, its things' labels with it.
#[allow(clippy::too_many_arguments)]
fn finish(mut commands: Commands, show: Res<Showcase>, font: Res<UiFont>, data: Res<Data>, mats: Option<Res<crate::year::Materials>>, mut meshes: ResMut<Assets<Mesh>>, mut levels: ResMut<Levels>, parts: Query<(Entity, &BlockPart)>, things: Query<(Entity, &FairLabel)>) {
    let Some(mats) = mats else { return };
    for b in 0..levels.making.len() {
        let Some((detail, task)) = levels.making[b].as_mut() else { continue };
        let Some(model) = block_on(poll_once(task)) else { continue };
        let detail = *detail;
        levels.making[b] = None;
        levels.shown[b] = Some(detail);
        for (e, p) in &parts {
            if p.0 == b {
                commands.entity(e).despawn();
            }
        }
        for (e, l) in &things {
            if l.kind == Kind::Thing(b) {
                commands.entity(e).despawn();
            }
        }
        let Model { solid, smoke, green, flat } = model;
        if !solid.is_empty() {
            commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(solid))), MeshMaterial3d(mats.built.clone()), BlockPart(b)));
        }
        if !flat.is_empty() {
            commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(flat))), MeshMaterial3d(mats.flat.clone()), BlockPart(b), bevy::light::NotShadowCaster));
        }
        if !smoke.is_empty() {
            commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(smoke))), MeshMaterial3d(mats.smoke.clone()), BlockPart(b), bevy::light::NotShadowCaster));
        }
        if !green.evergreen.is_empty() {
            commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(green.evergreen))), MeshMaterial3d(mats.evergreen.clone()), BlockPart(b), crate::Evergreen));
        }
        if !green.leaves.is_empty() {
            commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(green.leaves))), MeshMaterial3d(mats.leaves.clone()), BlockPart(b), crate::Leaves(0)));
        }
        if !green.bare.is_empty() {
            commands.spawn((Mesh3d(meshes.add(meshkit::into_mesh(green.bare))), MeshMaterial3d(mats.bare.clone()), BlockPart(b), crate::BareLimbs(0)));
        }
        if detail == Detail::Near {
            for s in &show.fair.blocks[b].slots {
                pill(&mut commands, &font.0, &s.label, Vec3::new(s.label_at.x, ground_y(&data, s.label_at), s.label_at.y), Kind::Thing(b), 11.5, s.mark());
            }
        }
    }
}

/// Every label over the map put where its spot is on the screen, or hidden: by what it is and
/// how far off the camera stands, and all of them with L.
fn place_labels(show: Res<Showcase>, orbit: Res<Orbit>, levels: Res<Levels>, cams: Query<(&Camera, &GlobalTransform), With<crate::MainCam>>, mut q: Query<(&FairLabel, &mut Node, &mut Visibility)>) {
    let Ok((cam, cam_t)) = cams.single() else { return };
    let focus = Vec2::new(orbit.target.x, orbit.target.z);
    let d = orbit.dist;
    for (l, mut node, mut vis) in &mut q {
        let near = Vec2::new(l.at.x, l.at.z).distance(focus);
        let wanted = show.labels
            && match l.kind {
                Kind::District => d >= 4.0,
                Kind::Title => d < 14.0 && near < d * 1.8 + 1.0,
                Kind::Thing(b) => levels.shown.get(b).copied().flatten() == Some(Detail::Near) && d < 4.0 && near < d * 2.0,
                Kind::Place => d < 40.0,
            };
        let shown = wanted
            && match cam.world_to_viewport(cam_t, l.at) {
                Ok(v) => {
                    // (only where they differ: while the camera stands still they do not, ui::put)
                    crate::ui::put(&mut node, |n| &mut n.left, Val::Px(v.x - LABEL_W * 0.5));
                    crate::ui::put(&mut node, |n| &mut n.top, Val::Px(v.y + 2.0));
                    true
                }
                Err(_) => false,
            };
        vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The game's own clock, tabs, side panel, timeline and map views kept out of sight.
fn hide_game_parts(mut q: Query<&mut Visibility, With<NotInShowcase>>) {
    for mut v in &mut q {
        v.set_if_neq(Visibility::Hidden);
    }
}

// ------------------------------------------------------------------ the card

#[derive(Component)]
struct SeasonButton(f32);
#[derive(Component)]
struct SeasonBar;
#[derive(Component)]
struct SeasonKnob;
#[derive(Component)]
struct GoTo(usize);
#[derive(Component)]
struct LabelsButton;
#[derive(Component)]
struct TourButton;
#[derive(Component)]
struct ReloadButton;
#[derive(Component)]
struct ButtonWords;
#[derive(Component)]
struct Said;
/// The name of what was clicked at a real place, over the card's words on it (`Said`).
#[derive(Component)]
struct NameLine;
/// The card's button in its top left that folds it to its title and opens it again (Lexi 118).
#[derive(Component)]
struct FoldButton;
/// All of the card but its title, folded away with the button.
#[derive(Component)]
struct CardBody;

/// The words on the labels' button: whether they show, and the key (Lexi 118).
fn labels_words(on: bool) -> &'static str {
    if on { "Labels: on (L)" } else { "Labels: off (L)" }
}

fn spawn_card(mut commands: Commands, show: Res<Showcase>, font: Res<UiFont>) {
    let f = &font.0;
    let stops = stops(&show);
    commands
        .spawn(card(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(14.0),
            top: Val::Px(12.0),
            width: Val::Px(340.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(7.0),
            padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(12.0), Val::Px(14.0)),
            border_radius: BorderRadius::all(Val::Px(16.0)),
            ..default()
        }))
        .with_children(|card| {
            // the title, with the button in the top left that folds the card away to it (Lexi 118)
            card.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|top| {
                top.spawn((Node { width: Val::Px(26.0), height: Val::Px(26.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(Val::Px(13.0)), ..default() }, BackgroundColor(BTN), Interaction::default(), bevy::ui::FocusPolicy::Block, ui::Hoverable, FoldButton))
                    .with_children(|b| {
                        b.spawn((text(f, "\u{2212}", 16.0, INK), ButtonWords));
                    });
                top.spawn(text(f, "Showcase island", 22.0, INK));
            });
            card.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(7.0), ..default() }, CardBody)).with_children(|c| {
                c.spawn(text(f, &format!("Everything the game draws, and no game. The map is {}.", show.from), 12.5, MUTED));
                c.spawn((text(f, "Season", 13.0, MUTED), Node { margin: UiRect::top(Val::Px(4.0)), ..default() }));
                c.spawn(Node { column_gap: Val::Px(6.0), ..default() }).with_children(|row| {
                    for (name, phase) in [("Winter", 0.0), ("Spring", 0.27), ("Summer", 0.55), ("Autumn", 0.8)] {
                        ui::small_button(row, f, name, SeasonButton(phase));
                    }
                });
                // the year as a bar, midwinter at each end: a press or a drag sets the season
                c.spawn((
                    Node { height: Val::Px(14.0), border_radius: BorderRadius::all(Val::Px(7.0)), ..default() },
                    BackgroundColor(BTN),
                    Interaction::default(),
                    bevy::ui::RelativeCursorPosition::default(),
                    SeasonBar,
                ))
                .with_children(|bar| {
                    bar.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(55.0), top: Val::Px(-2.0), width: Val::Px(8.0), height: Val::Px(18.0), margin: UiRect::left(Val::Px(-4.0)), border_radius: BorderRadius::all(Val::Px(4.0)), ..default() }, BackgroundColor(INK), SeasonKnob));
                });
                c.spawn((text(f, "Go to", 13.0, MUTED), Node { margin: UiRect::top(Val::Px(4.0)), ..default() }));
                c.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(5.0), row_gap: Val::Px(5.0), ..default() }).with_children(|row| {
                    for (i, (name, _, _)) in stops.iter().enumerate() {
                        ui::small_button(row, f, name, GoTo(i));
                    }
                });
                c.spawn(Node { column_gap: Val::Px(6.0), margin: UiRect::top(Val::Px(4.0)), ..default() }).with_children(|row| {
                    row.spawn((ui::button_node(10.0, 4.0), BackgroundColor(BTN), Interaction::default(), bevy::ui::FocusPolicy::Block, ui::Hoverable, LabelsButton)).with_children(|b| {
                        b.spawn((text(f, labels_words(true), 13.0, INK), ButtonWords));
                    });
                    row.spawn((ui::button_node(10.0, 4.0), BackgroundColor(BTN), Interaction::default(), bevy::ui::FocusPolicy::Block, ui::Hoverable, TourButton)).with_children(|b| {
                        b.spawn((text(f, "Tour", 13.0, INK), ButtonWords));
                    });
                    ui::small_button(row, f, "Read again (F5)", ReloadButton);
                });
                // what was clicked at a real place: its name, standing out over the rest (what.rs)
                c.spawn((text(f, "", 20.0, INK), Node { display: Display::None, margin: UiRect::top(Val::Px(4.0)), ..default() }, NameLine));
                c.spawn((text(f, HINT, 12.5, MUTED), Said));
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn card_clicks(
    mut show: ResMut<Showcase>,
    data: Res<Data>,
    orbit: Res<Orbit>,
    seasons: Query<(&Interaction, &SeasonButton), Changed<Interaction>>,
    gotos: Query<(&Interaction, &GoTo), Changed<Interaction>>,
    labels: Query<&Interaction, (Changed<Interaction>, With<LabelsButton>)>,
    tours: Query<&Interaction, (Changed<Interaction>, With<TourButton>)>,
    reloads: Query<&Interaction, (Changed<Interaction>, With<ReloadButton>)>,
    folds: Query<&Interaction, (Changed<Interaction>, With<FoldButton>)>,
    mut again: Again,
) {
    if folds.iter().any(|i| *i == Interaction::Pressed) {
        show.folded = !show.folded;
    }
    for (i, s) in &seasons {
        if *i == Interaction::Pressed {
            show.season = s.0;
        }
    }
    for (i, g) in &gotos {
        if *i == Interaction::Pressed {
            show.tour = None;
            go(&mut show, &data, &orbit, g.0);
        }
    }
    if labels.iter().any(|i| *i == Interaction::Pressed) {
        show.labels = !show.labels;
    }
    if tours.iter().any(|i| *i == Interaction::Pressed) {
        if show.tour.is_some() {
            show.tour = None;
        } else {
            show.tour = Some((0, 0.0));
            go(&mut show, &data, &orbit, 0);
        }
    }
    if reloads.iter().any(|i| *i == Interaction::Pressed) {
        reload(&show, &orbit, &mut again);
    }
}

/// Fly the camera to a stop.
fn go(show: &mut Showcase, data: &Data, orbit: &Orbit, stop: usize) {
    let stops = stops(show);
    let Some((_, at, dist)) = stops.get(stop) else { return };
    let to = Orbit { target: Vec3::new(at.x, ground_y(data, *at), at.y + dist * 0.08), yaw: orbit.yaw, pitch: orbit.pitch.max(0.55), dist: *dist, floor: 0.0 };
    show.fly = Some((orbit.clone(), to, 0.0));
}

fn fly(time: Res<Time>, mut show: ResMut<Showcase>, mut orbit: ResMut<Orbit>, buttons: Res<ButtonInput<MouseButton>>) {
    // a press on the map takes the camera back
    if buttons.get_just_pressed().next().is_some() && show.fly.as_ref().is_some_and(|f| f.2 > 0.05) {
        show.fly = None;
    }
    let Some((from, to, t)) = show.fly.as_mut() else { return };
    *t = (*t + time.delta_secs() / 1.2).min(1.0);
    let k = *t * *t * (3.0 - 2.0 * *t);
    // out and back in: the distance through a rise between, so that a long flight is seen from above
    let span = Vec2::new(from.target.x - to.target.x, from.target.z - to.target.z).length();
    let lift = (span * 0.6 - from.dist.min(to.dist)).max(0.0) * 4.0 * k * (1.0 - k);
    orbit.target = from.target.lerp(to.target, k);
    orbit.dist = from.dist + (to.dist - from.dist) * k + lift;
    orbit.pitch = from.pitch + (to.pitch - from.pitch) * k;
    orbit.yaw = from.yaw + (to.yaw - from.yaw) * k;
    if *t >= 1.0 {
        show.fly = None;
    }
}

/// The tour: the camera goes from stop to stop, standing at each a while, until anything is
/// pressed or the button is pressed again.
fn tour(time: Res<Time>, mut show: ResMut<Showcase>, data: Res<Data>, orbit: Res<Orbit>, keys: Res<ButtonInput<KeyCode>>, buttons: Res<ButtonInput<MouseButton>>, ui_state: Res<crate::ui::UiState>) {
    let Some((stop, stood)) = show.tour else { return };
    if keys.get_just_pressed().next().is_some() || (buttons.get_just_pressed().next().is_some() && !ui_state.hover) {
        show.tour = None;
        return;
    }
    let stood = stood + time.delta_secs();
    if stood > 7.0 {
        let next = (stop + 1) % stops(&show).len().max(1);
        show.tour = Some((next, 0.0));
        go(&mut show, &data, &orbit, next);
    } else {
        show.tour = Some((stop, stood));
    }
}

fn season_bar(mut show: ResMut<Showcase>, bar: Query<(&Interaction, &bevy::ui::RelativeCursorPosition), With<SeasonBar>>) {
    for (i, at) in &bar {
        if *i == Interaction::Pressed {
            if let Some(p) = at.normalized {
                show.season = (p.x + 0.5).clamp(0.0, 0.999);
            }
        }
    }
}

fn keys(keys: Res<ButtonInput<KeyCode>>, mut show: ResMut<Showcase>, orbit: Res<Orbit>, mut again: Again) {
    // (a note being typed takes the keys before this sees them: note.rs)
    if keys.just_pressed(KeyCode::KeyL) {
        show.labels = !show.labels;
    }
    if keys.just_pressed(KeyCode::F5) {
        reload(&show, &orbit, &mut again);
    }
}

/// The showcase opened again where the camera stands, reading the map and the look afresh.
/// What opening the showcase again takes: the Loading's (loading.rs).
#[derive(bevy::ecs::system::SystemParam)]
struct Again<'w> {
    loading: ResMut<'w, crate::loading::Loading>,
    next: ResMut<'w, NextState<crate::program::Program>>,
}

fn reload(show: &Showcase, orbit: &Orbit, again: &mut Again) {
    let mut args: Vec<String> = vec!["--showcase".into(), "--season".into(), format!("{:.3}", show.season)];
    args.extend(["--at".into(), format!("{:.3},{:.3}", orbit.target.x, orbit.target.z)]);
    args.extend(["--dist".into(), format!("{:.3}", orbit.dist)]);
    args.extend(["--yaw".into(), format!("{:.2}", orbit.yaw.to_degrees())]);
    args.extend(["--pitch".into(), format!("{:.2}", orbit.tilt().to_degrees())]);
    if let Some(look) = super::look_file() {
        args.extend(["--look".into(), look]);
    }
    eprintln!("opening the showcase again: {}", args.join(" "));
    crate::loading::begin(&mut again.loading, &mut again.next, args, false);
}

/// The season shown: the island's materials and trees follow it (`SeasonMats::forced`), and the
/// plinths take the ground's colour for it.
fn season(show: Res<Showcase>, look: Res<TheLook>, mut sm: ResMut<crate::SeasonMats>, plinths: Query<(&Plinth, &MeshMaterial3d<StandardMaterial>)>, mut materials: ResMut<Assets<StandardMaterial>>, mut knob: Query<&mut Node, With<SeasonKnob>>, mut last: Local<Option<f32>>) {
    if *last == Some(show.season) {
        return;
    }
    *last = Some(show.season);
    sm.forced = Some(show.season);
    for (p, m) in &plinths {
        if let Some(mut mat) = materials.get_mut(&m.0) {
            mat.base_color = crate::lab::ground_colour(&look.0, p.0, show.season).color();
        }
    }
    for mut n in &mut knob {
        n.left = Val::Percent(show.season * 100.0);
    }
}

/// What the card says when nothing is clicked.
const HINT: &str = "Click a thing at the fair, or a plant, a flower or an animal of the real places, to see what it is. L shows and hides the labels.";

/// A click at the fair says what was clicked (and puts the game's own note away); elsewhere the
/// game's note says what it would.
fn picks(mut show: ResMut<Showcase>, mut picked: ResMut<crate::Picked>, mut last: Local<u32>) {
    if picked.stamp == *last {
        return;
    }
    *last = picked.stamp;
    let Some((x, z)) = picked.at else { return };
    show.selected = show.fair.slot_at(x, z);
    if show.selected.is_some() {
        picked.what = None;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn card_text(show: Res<Showcase>, mut said: Query<&mut Text, With<Said>>, mut words: Query<(&mut Text, &ChildOf), (With<ButtonWords>, Without<Said>)>, mut name: Query<(&mut Text, &mut Node), (With<NameLine>, Without<Said>, Without<ButtonWords>, Without<CardBody>)>, labels: Query<(), With<LabelsButton>>, tours: Query<(), With<TourButton>>, folds: Query<(), With<FoldButton>>, mut body: Query<&mut Node, With<CardBody>>, mut last: Local<Option<(Option<(usize, usize)>, Option<super::what::Words>, bool, bool, bool)>>) {
    if last.is_some() && !show.is_changed() {
        return;
    }
    let now = (show.selected, show.named.as_ref().map(|n| n.1.clone()), show.labels, show.tour.is_some(), show.folded);
    if last.as_ref() == Some(&now) {
        return;
    }
    *last = Some(now);
    for mut n in &mut body {
        n.display = if show.folded { Display::None } else { Display::Flex };
    }
    for (mut t, mut n) in &mut name {
        t.0 = show.named.as_ref().map_or(String::new(), |(_, w)| w.name.clone());
        n.display = if show.named.is_some() { Display::Flex } else { Display::None };
    }
    for mut t in &mut said {
        if let Some((_, w)) = &show.named {
            t.0 = w.about.clone();
            continue;
        }
        t.0 = match show.selected {
            Some((b, s)) => {
                let block = &show.fair.blocks[b];
                let mut said = format!("{}\n{}: {}", block.slots[s].label.replace('\n', ", "), block.source.name(), block.source.about());
                let never = block.slots[s].never();
                if !never.is_empty() {
                    said.push_str(&format!("\n{}", crate::census::never_said(&never)));
                }
                let retired = block.slots[s].retired();
                if !retired.is_empty() {
                    said.push_str(&format!("\n{}", crate::census::retired_said(&retired)));
                }
                said
            }
            None => HINT.into(),
        };
    }
    for (mut t, parent) in &mut words {
        if labels.get(parent.parent()).is_ok() {
            t.0 = labels_words(show.labels).into();
        } else if folds.get(parent.parent()).is_ok() {
            t.0 = if show.folded { "+".into() } else { "\u{2212}".into() };
        } else if tours.get(parent.parent()).is_ok() {
            t.0 = if show.tour.is_some() { "Stop the tour".into() } else { "Tour".into() };
        }
    }
}

/// The swatches' names, for the tests.
#[allow(dead_code)]
pub fn swatch_names() -> Vec<&'static str> {
    SWATCHES.iter().map(|s| s.2).collect()
}
