//! A game's wild animals (Pink 4; Lexi, 11 December 2026: "Then work on drawing the trees and
//! animals"). On a planet's land each spot is of a place (conditions.rs `of_land`: its months, and
//! the living things that came to it over the planet's history), and the catalogue says which of
//! its animals live there and how many, by the rule a showcase's real place keeps its animals by
//! (showcase/wilds.rs `set_down`): a group of each at each spot of the land as often as their
//! numbers, their kind of ground there and the climate say, one drawn for every ten that live, in
//! their winter coats in a winter and on their own ground for it, and none of those too rare there
//! to see. Each place keeps its own: where a land runs from a cold north to a dry south, the moose of
//! the north go by its winter and the antelopes of the south by its dry season.
//!
//! They live on the land the game leaves wild in the year, its woods and its heaths
//! (`world::YearLand::at`), off the works' yards, the churchyards and the railway, and away from
//! the rivers (`WildLand`); where the woods are cleared they are gone. They keep out of the year's
//! trees as drawn (scatter.rs `wild`: `wilds::Thicket`), and walk about as a real place's do
//! (showcase/roam.rs), each set of them out in its part of its place's year (`roam::Shown`:
//! `living::Place::lean_steps`). They are set down afresh with each whole year the game puts on
//! screen (year.rs `rebuild_year`), each at the same spot as long as its land is as it was.
//!
//! None of the trees' animals: the game's trees have no forks drawn for them to sit in. The sheep and
//! the cattle of the year's pastures go on screen with them (flocks.rs).

use bevy::prelude::*;
use isostate_gen::hash2;

use crate::conditions::Field;
use crate::flocks::Flocks;
use crate::living::{Animal, Catalogue, Site};
use crate::showcase::roam::{self, AnimalSet, Bounds, Roaming, Shown, STEPS};
use crate::showcase::wilds::{self, Beast, Keeps, Range, Spot, Thicket, SPOT};
use crate::world::Ground;

/// A game's wild land's squares a side to a cell (`WildLand`): 500 m each.
pub const PER_CELL: usize = 4;

/// How far from a river's water its animals keep, in cells (`world::water_dist`): 40 m, as the
/// trees keep 40 to 60.
pub const RIVER: f32 = 0.02;

/// Where a game's wild animals may be in a year: its woods and its heaths, in squares of a quarter
/// of a cell (`PER_CELL`).
#[derive(Clone, Debug, Default)]
pub struct WildLand {
    w: usize,
    h: usize,
    open: Vec<bool>,
}

impl WildLand {
    /// Over a map of `w` by `h` cells, each square wild where `wild` says it is at its middle.
    pub fn of(w: usize, h: usize, wild: &(dyn Fn(f32, f32) -> bool + Sync)) -> WildLand {
        use rayon::prelude::*;
        let (w, h) = (w * PER_CELL, h * PER_CELL);
        let per = PER_CELL as f32;
        let open = (0..w * h).into_par_iter().map(|i| wild(((i % w) as f32 + 0.5) / per, ((i / w) as f32 + 0.5) / per)).collect();
        WildLand { w, h, open }
    }

    /// Whether a spot (in cells) is on it.
    pub fn covers(&self, p: Vec2) -> bool {
        let q = p * PER_CELL as f32;
        q.x >= 0.0 && q.y >= 0.0 && (q.x as usize) < self.w && (q.y as usize) < self.h && self.open[q.y as usize * self.w + q.x as usize]
    }

    /// How many of its squares are wild in one year and not in the other, and how many squares
    /// there are (plan.rs `maybe_bench_land`).
    pub fn changed(&self, o: &WildLand) -> (usize, usize) {
        (self.open.iter().zip(&o.open).filter(|(a, b)| a != b).count(), self.open.len())
    }

    /// How much of it there is, in cells.
    pub fn cells(&self) -> f32 {
        self.open.iter().filter(|&&o| o).count() as f32 / (PER_CELL * PER_CELL) as f32
    }
}

/// A game's animals in a year, set down on its wild land: each set of them, by when it is out.
#[derive(Default)]
pub struct YearAnimals {
    pub sets: Vec<(Shown, Vec<Beast>)>,
    pub land: WildLand,
    pub thicket: Thicket,
    /// and its sheep and cattle on its pastures, in folds of their own (flocks.rs)
    pub flocks: Flocks,
}

impl YearAnimals {
    /// How many there are.
    pub fn beasts(&self) -> usize {
        self.sets.iter().map(|(_, b)| b.len()).sum()
    }

    /// How many there are of each kind, the most first (for `ISOSTATE_TIMING`).
    /// The same animals, each set cut into the pieces they are set out by (`pieces`).
    pub fn in_pieces(self) -> YearAnimals {
        YearAnimals { sets: pieces(self.sets), flocks: Flocks { sets: pieces(self.flocks.sets), ..self.flocks }, ..self }
    }

    pub fn kinds(&self) -> String {
        let cat = Catalogue::standard();
        let mut n = vec![0usize; cat.animals.len()];
        self.sets.iter().flat_map(|(_, b)| b).for_each(|b| n[b.kind] += 1);
        let mut of: Vec<(usize, usize)> = n.into_iter().enumerate().filter(|&(_, n)| n > 0).collect();
        of.sort_by(|a, b| b.1.cmp(&a.1));
        of.iter().map(|&(k, n)| format!("{n} {}", cat.animals[k].name)).collect::<Vec<_>>().join(", ")
    }
}

/// The numbers a game's animals' spots are put by (`set_down`), and each animal's, by its place in
/// the catalogue.
const SEED: i32 = 977;

/// How many of its animals a game draws, against a real place's (Lexi, 12 December 2026, 149:
/// "Animals are slightly too common"; and the next day, 156: "maybe weight it so the rarest
/// animals are slightly more common while common ones are moderately rarer? Condensing the range
/// and making them overall fewer"). Each animal's numbers drawn to a km² (its numbers over how many
/// live for each drawn, `Animal::drawn`) are brought toward `PIVOT`, to their power `SPREAD` on its
/// scale: the tundra wolf's hundredth half as many again, the lion's three hundredths a fifth more,
/// the brown hare's one to a km² six tenths of it. On planet 73, seven in ten of what there were.
/// What a place keeps is still judged by the catalogue's own numbers (`Keeps::of_land`): none too
/// rare to see comes in for being drawn more often.
const PIVOT: f32 = 0.08;
const SPREAD: f32 = 0.8;

/// How many of an animal a game sets down for each the catalogue's numbers give (`PIVOT`, `SPREAD`).
pub fn numbers(a: &Animal) -> f32 {
    (a.density / a.drawn / PIVOT).powf(SPREAD - 1.0)
}

/// A game's animals set down on its wild land (`WildLand`), clear of its trees (`Thicket`), each
/// spot of it by its own place (`Field::ragged_place_at`), as a real place's are (`wilds::set_down`):
/// each spot `SPOT` apart and a little out of line, the same for every animal and every year; each
/// place keeping of the catalogue's animals those not too rare on its own wild land
/// (`Catalogue::common_animals`, the land's kinds of ground counted by its spots). Their sets for
/// the rest of each place's year and for its lean part are put together by the steps of the year
/// they are out in (`Place::lean_steps`), and those that keep the same ground the year round go in
/// one set, out the whole year.
pub fn set_down(field: &Field, cat: &Catalogue, g: &Ground, land: WildLand, thicket: Thicket) -> YearAnimals {
    let site = |p: Vec2, place: usize| crate::sites::site_at(g, p.x, p.y, field.places[place].waters());
    let cold = |p: Vec2, s: Site, place: usize| crate::sites::cold_at(g, p.x, p.y, Some(s), field.places[place].station());
    set_down_on(field, cat, land, thicket, &site, &cold)
}

/// `set_down`, each spot's kind of ground at a place (by its place in the field) and how much
/// colder it is than the place's months as `site` and `cold` say (sites.rs: `set_down`).
pub fn set_down_on(field: &Field, cat: &Catalogue, land: WildLand, thicket: Thicket, site: &dyn Fn(Vec2, usize) -> Option<Site>, cold: &dyn Fn(Vec2, Site, usize) -> f32) -> YearAnimals {
    let (nx, nz) = ((field.w as f32 / SPOT) as usize, (field.h as f32 / SPOT) as usize);
    let km2 = crate::island_map::CELL_KM2 as f32 * SPOT * SPOT;
    // the spots of the wild land, each with its place and its kind of ground, and each place's
    // land by its kinds of ground
    let mut of_place: std::collections::HashMap<usize, usize> = Default::default();
    let (mut places, mut grounds, mut spots) = (Vec::new(), Vec::<[f32; 6]>::new(), Vec::new());
    for j in 0..nz {
        for i in 0..nx {
            let id = (j * nx + i) as i32;
            let coin = |q: i32| hash2(id, q, SEED);
            let at = Vec2::new((i as f32 + 0.5 + 0.9 * (coin(1) - 0.5)) * SPOT, (j as f32 + 0.5 + 0.9 * (coin(2) - 0.5)) * SPOT);
            if !land.covers(at) {
                continue;
            }
            let Some(place) = field.ragged_place_at(at.x, at.y, (coin(7), coin(8))) else { continue };
            let Some(site) = site(at, place) else { continue };
            let keeps = *of_place.entry(place).or_insert_with(|| {
                places.push(place);
                grounds.push([0.0; 6]);
                places.len() - 1
            });
            grounds[keeps][site.index()] += km2;
            spots.push(Spot { id, at, site: Some(site), keeps });
        }
    }
    // (a few thousand places, each its own: on every core)
    use rayon::prelude::*;
    let keeps: Vec<Keeps> = places.par_iter().zip(&grounds).map(|(&p, km2)| Keeps::of_land(cat, p, &field.places[p], km2)).collect();
    // (a game's places' waters never rise over their land: `Place::of_months`)
    let range = Range { covers: &|p| land.covers(p), site: &|p, k| site(p, keeps[k].place), metres: &|_| 0.0, cold: &|p, s, k| cold(p, s, keeps[k].place), thicket: &thicket, numbers };
    let every: Vec<&[Spot]> = vec![&spots[..]; cat.animals.len()];
    let herds = wilds::set_down(cat, &keeps, &every, &range, &|k| SEED + 31 * k as i32);
    // the steps of the year each place is in its lean part (none where it has none)
    let lean: std::collections::HashMap<usize, u128> = keeps
        .par_iter()
        .filter(|kp| kp.any() && field.places[kp.place].has_lean())
        .map(|kp| (kp.place, steps_bits(&field.places[kp.place].lean_steps(STEPS))))
        .collect();
    // and its coldest months, for the animals that only winter there (`Animal::visits`), each
    // place's the first time one of them is set down there
    let mut coldest: std::collections::HashMap<usize, u128> = std::collections::HashMap::new();
    let mut sets: Vec<(Shown, Vec<Beast>)> = Vec::new();
    for (part, herd) in herds.into_iter().enumerate() {
        // each beast's new place in its set, for the rest of its group to keep with it by
        let mut moved = vec![0; herd.beasts.len()];
        for (n, mut b) in herd.beasts.into_iter().enumerate() {
            let bits = lean.get(&b.place).copied().unwrap_or(0);
            let shown = match part {
                _ if cat.animals[b.kind].visits => Shown::Steps(*coldest.entry(b.place).or_insert_with(|| steps_bits(&field.places[b.place].coldest_steps(STEPS)))),
                0 if bits == 0 => Shown::Always,
                0 => Shown::Steps(!bits),
                1 => Shown::Steps(bits),
                _ => Shown::Always,
            };
            let set = match sets.iter().position(|(s, _)| *s == shown) {
                Some(s) => s,
                None => {
                    sets.push((shown, Vec::new()));
                    sets.len() - 1
                }
            };
            b.leader = b.leader.map(|l| moved[l]);
            moved[n] = sets[set].1.len();
            sets[set].1.push(b);
        }
    }
    YearAnimals { sets, land, thicket, flocks: Flocks::default() }
}

/// The steps of the year a thing is in (`Place::lean_steps`, `Place::coldest_steps`), each a bit,
/// the first the lowest.
pub fn steps_bits(steps: &[bool]) -> u128 {
    steps.iter().enumerate().fold(0u128, |bits, (k, &on)| bits | (on as u128) << k)
}

/// A year's animals on their way to the screen (`arrive`), from the build of a whole year
/// (year.rs `rebuild_year`).
#[derive(Resource)]
pub struct Arriving(pub YearAnimals);

/// The lands the game's animals are on now, its wild land and its flocks' folds, by their numbers
/// among the roaming's (`Roaming::land`).
#[derive(Resource, Default)]
pub(crate) struct OnLand(Vec<usize>);

/// How many of a year's animals a frame sets out (`arrive`) near the spot the camera looks at
/// (`NEAR`), the nearest first; the rest wait for the next. All of a year's at once, tens of
/// thousands on a planet's land, held the picture still at each year's turn: planet 7's 44,716 for
/// 0.86 s. Each costs the frame some 5 µs: half a µs in `arrive`, and some 2 µs more after it on the
/// main thread and as many on the render thread, where it is spawned, placed, seen and drawn. So
/// 2 ms of `arrive`'s own clock set out some 4,000 a frame, and the frame's main schedules took
/// 16 ms and the render thread 17 (planet 7, 1751; living-mend, 20 December 2026).
pub const SETTING_OUT: usize = 256;

/// How many a frame sets out once those near the camera are out: those further off trickle in,
/// some 0.13 ms a frame on the render thread. At 256 a frame they cost each frame half a millisecond
/// for the second or so planet 7's took, on top of the year's scenery going to the card
/// (`handover.rs`), and on a screen of 120 Hz more frames went over 16.7 ms than with all of them
/// set out in ten; at 64, planet 7's are out in some 5 s at 120 frames a second (living-mend,
/// 20 December 2026).
pub const SETTING_OUT_FAR: usize = 64;

/// How far round the spot the camera looks at its year's animals are near (`SETTING_OUT`), in the
/// camera's distances from it. At the tilt the game opens at (`shots::PLAY_PITCH`, 52°) the view
/// reaches 0.8 of them from that spot, and 3 at a tilt of some 20°; lower, it reaches the horizon.
pub const NEAR: f32 = 3.0;

/// The most animals of a set spawned under one parent (`pieces`): a frame's share of the setting
/// out ends between two pieces, so that a frame sets out `SETTING_OUT` (or `SETTING_OUT_FAR`) and a
/// piece at most (at 256, a frame at a year's turn took 12 ms).
pub const PIECE: usize = 64;

/// How many of last year's pieces are despawned a frame (`Roaming::put_away`).
pub const PUT_AWAY: usize = 8;

/// A year's animals still to be set out (`arrive`): each set cut into pieces, each with the middle
/// of where its animals stand and the land they are on (`Roaming::land`), those not yet set out; and for `ISOSTATE_TIMING`, what it says of
/// them and how it went.
#[derive(Resource, Default)]
pub(crate) struct Coming {
    pieces: Vec<(Shown, Vec<Beast>, Vec2, usize)>,
    began: Option<std::time::Instant>,
    frames: usize,
    longest_ms: f64,
    said: Option<String>,
}

/// Each set cut into pieces of about `PIECE` animals, each group of them whole (a group's first
/// comes before the rest in its set: `Beast::leader`), its leaders counted from the piece's first.
/// The groups go into the pieces in the order of where their firsts stand along a curve through
/// the land (`along`), so that a piece's animals stand near one another: `roam` passes over a piece
/// too far off to make out whole, and a piece strewn across the land is never that far off.
pub fn pieces(sets: Vec<(Shown, Vec<Beast>)>) -> Vec<(Shown, Vec<Beast>)> {
    let mut out = Vec::new();
    for (shown, beasts) in sets {
        // each group's animals, its first first, in the order the set has them
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut group_of = vec![usize::MAX; beasts.len()];
        for (i, b) in beasts.iter().enumerate() {
            let g = match b.leader.map(|l| group_of[l]) {
                Some(g) if g != usize::MAX => g,
                _ => {
                    groups.push(Vec::new());
                    groups.len() - 1
                }
            };
            group_of[i] = g;
            groups[g].push(i);
        }
        groups.sort_by_key(|g| along(beasts[g[0]].at));
        let (mut piece, mut index) = (Vec::new(), vec![0usize; beasts.len()]);
        for g in &groups {
            for &i in g {
                index[i] = piece.len();
                piece.push(Beast { leader: beasts[i].leader.map(|l| index[l]), ..beasts[i] });
            }
            if piece.len() >= PIECE {
                out.push((shown, std::mem::take(&mut piece)));
            }
        }
        if !piece.is_empty() {
            out.push((shown, piece));
        }
    }
    out
}

/// How far along a curve through the land's half cells a spot is (the Z-order: each bit of its
/// row and its column in turn), so that spots near one another along it stand near one another.
pub fn along(at: Vec2) -> u64 {
    let spread = |v: f32| {
        let mut v = (v * 2.0).clamp(0.0, u16::MAX as f32) as u64;
        v = (v | (v << 16)) & 0x0000_ffff_0000_ffff;
        v = (v | (v << 8)) & 0x00ff_00ff_00ff_00ff;
        v = (v | (v << 4)) & 0x0f0f_0f0f_0f0f_0f0f;
        v = (v | (v << 2)) & 0x3333_3333_3333_3333;
        (v | (v << 1)) & 0x5555_5555_5555_5555
    };
    spread(at.x) | spread(at.y) << 1
}

/// A year's animals put on screen: last year's taken off at once and despawned a few a frame
/// (`Roaming::put_away`), and this year's set out a piece at a time, the piece nearest the spot the
/// camera looks at first (the year cuts its sets into them as it is built,
/// `YearAnimals::in_pieces`): `SETTING_OUT` a frame of those near it, so that those in sight come in
/// the first frames, and `SETTING_OUT_FAR` of those beyond; each spawned under one of its own, shown
/// while it is out (`roam::animals_by_season`) and walking about (`roam::roam`), in a matt paint of
/// their own.
#[allow(clippy::too_many_arguments)]
fn arrive(mut commands: Commands, arriving: Option<ResMut<Arriving>>, mut coming: ResMut<Coming>, mut on: ResMut<OnLand>, mut roaming: ResMut<Roaming>, data: Res<crate::Data>, look: Res<crate::TheLook>, orbit: Option<Res<crate::Orbit>>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut coat: Local<Option<Handle<StandardMaterial>>>) {
    let _t = crate::frames::span(crate::frames::Sys::Animals);
    let began = std::time::Instant::now();
    if let Some(mut arriving) = arriving {
        let year = std::mem::take(&mut arriving.0);
        commands.remove_resource::<Arriving>();
        for was in on.0.drain(..) {
            roaming.take_off(&mut commands, was);
        }
        let said = std::env::var_os("ISOSTATE_TIMING").is_some().then(|| format!("{} animals in {} sets on {:.0} cells of wild land; {}; and {}", year.beasts(), year.sets.len(), year.land.cells(), year.kinds(), year.flocks.said()));
        let thicket = std::sync::Arc::new(year.thicket);
        let wild = roaming.land(Bounds::Land(year.land), thicket.clone());
        let folds = roaming.land(Bounds::Folds(year.flocks.folds), thicket);
        on.0 = vec![wild, folds];
        let on_land = |sets: Vec<(Shown, Vec<Beast>)>, range: usize| {
            sets.into_iter().map(move |(shown, herd)| {
                let mid = herd.iter().map(|b| b.at).sum::<Vec2>() / herd.len().max(1) as f32;
                (shown, herd, mid, range)
            })
        };
        let pieces = on_land(year.sets, wild).chain(on_land(year.flocks.sets, folds)).collect();
        *coming = Coming { pieces, began: Some(began), frames: 0, longest_ms: 0.0, said };
    }
    roaming.put_away(&mut commands, PUT_AWAY);
    if coming.pieces.is_empty() {
        return;
    }
    let coat = coat.get_or_insert_with(|| crate::vertex_coloured(&mut materials, &look.0, look.0.surfaces.foliage)).clone();
    let g = &data.g;
    let ground = |x: f32, z: f32| crate::world::height_at(g, x, z).max(0.0);
    // (the spot the camera looks at, for the nearest first, and how far round it they are near)
    let seen = orbit.map(|o| (Vec2::new(o.target.x, o.target.z), NEAR * o.dist));
    let mut sent = 0;
    while !coming.pieces.is_empty() {
        let k = seen.map_or(0, |(c, _)| (0..coming.pieces.len()).min_by(|&a, &b| coming.pieces[a].2.distance_squared(c).total_cmp(&coming.pieces[b].2.distance_squared(c))).unwrap_or(0));
        let near = seen.is_none_or(|(c, reach)| coming.pieces[k].2.distance(c) <= reach);
        if sent >= if near { SETTING_OUT } else { SETTING_OUT_FAR } {
            break;
        }
        let (shown, herd, _, range) = coming.pieces.swap_remove(k);
        let parent = commands.spawn((Transform::default(), Visibility::Hidden, AnimalSet(shown))).id();
        roaming.add(&mut commands, parent, range, shown, None, &herd, &ground, &coat, &mut meshes, &look.0.palette);
        sent += herd.len();
    }
    coming.frames += 1;
    coming.longest_ms = coming.longest_ms.max(began.elapsed().as_secs_f64() * 1e3);
    if coming.pieces.is_empty() {
        if let Some(said) = coming.said.take() {
            eprintln!("timing year animals: {said}; set out over {} frames, the longest {:.1} ms, {:.0} ms from first to last", coming.frames, coming.longest_ms, coming.began.map_or(0.0, |b| b.elapsed().as_secs_f64() * 1e3));
        }
    }
}

/// A game's animals: put on screen with each whole year, shown by their places' years and walking
/// about. (The showcase's real places' have theirs: showcase/stage.rs; in a game that is the
/// showcase these do not run, the program playing games of both kinds, program.rs.)
pub fn plugin(app: &mut App) {
    app.init_resource::<Roaming>()
        .init_resource::<OnLand>()
        .init_resource::<Coming>()
        .add_systems(Update, (arrive, roam::animals_by_season, roam::roam).chain().after(crate::year::rebuild_year).after(crate::season_clock).run_if(not(resource_exists::<crate::showcase::stage::Showcase>)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A land of two of the catalogue's places side by side, each 8 cells across and 8 down: the
    /// High Coast's to the west and the Serengeti's to the east, all of it wild and of fresh
    /// ground but for a strip of the west's from 3 to 4 cells across, and a line of trees in the
    /// west's woods.
    fn two_places() -> (Field, YearAnimals) {
        let cat = Catalogue::standard();
        let mut field = Field::new(16, 8);
        for z in 0..8 {
            for x in 0..16 {
                field.lay(x, z, cat.place(if x < 8 { "Örnsköldsvik" } else { "Serengeti" }).unwrap(), 1.0);
            }
        }
        let land = WildLand::of(16, 8, &|x, _| !(3.0..4.0).contains(&x));
        let mut thicket = Thicket::over(Vec2::ZERO, Vec2::new(16.0, 8.0));
        for i in 0..20 {
            thicket.add(Vec2::new(1.0 + 0.3 * i as f32, 5.5), 0.05);
        }
        let year = set_down_on(&field, cat, land, thicket, &|_, _| Some(Site::Fresh), &|_, _, _| 0.0);
        (field, year)
    }

    fn name(b: &Beast) -> &'static str {
        Catalogue::standard().animals[b.kind].name.as_str()
    }

    /// Each place of a game's land keeps its own animals, as a real place does: the High Coast's
    /// moose on its side of the line and the Serengeti's wildebeest on theirs. None stands on
    /// land that is not wild, nor in a tree.
    #[test]
    fn a_game_s_land_keeps_each_place_s_own_animals() {
        let (field, year) = two_places();
        let west = field.place_at(0.5, 0.5).unwrap();
        let all: Vec<&Beast> = year.sets.iter().flat_map(|(_, b)| b).collect();
        for b in &all {
            assert!(if b.place == west { b.at.x < 8.1 } else { b.at.x > 7.9 }, "a {} of the {} side at {}", name(b), if b.place == west { "west" } else { "east" }, b.at);
            assert!(!(3.0..4.0).contains(&b.at.x) && year.land.covers(b.at), "a {} at {} off the wild land", name(b), b.at);
            assert!(year.thicket.clear(b.at, b.round()), "a {} at {} in a tree", name(b), b.at);
        }
        let of = |n: &str| all.iter().filter(|b| name(b) == n).collect::<Vec<_>>();
        let (moose, wildebeest) = (of("moose"), of("wildebeest"));
        eprintln!("{} animals: {} moose, {} wildebeest; {}", year.beasts(), moose.len(), wildebeest.len(), year.kinds());
        assert!(!moose.is_empty() && moose.iter().all(|b| b.place == west));
        assert!(!wildebeest.is_empty() && wildebeest.iter().all(|b| b.place != west));
    }

    /// A year's animals go out a few pieces a frame (`pieces`), each group whole in its piece:
    /// every animal of its set in one of the set's pieces, once, keeping with the same first, the
    /// pieces cut only between groups, about `PIECE` animals each; and a piece's animals stand near
    /// one another, though the set's groups were set down in no order across the land.
    #[test]
    fn a_year_s_animals_go_out_in_pieces_each_group_whole_and_near() {
        let (_, year) = two_places();
        let one = year.sets.iter().flat_map(|(_, b)| b).next().copied().unwrap();
        // four hundred groups of one to seven, the first of each first, as `set_down_on` sets them
        // down, strewn over a land a hundred cells across
        let mut set = Vec::new();
        for g in 0..400u32 {
            let first = set.len();
            let at = Vec2::new((g * 37 % 100) as f32 + 0.3, (g * 53 % 100) as f32 + 0.6);
            for k in 0..1 + g % 7 {
                set.push(Beast { leader: (k > 0).then_some(first), heading: g as f32, at: at + Vec2::splat(0.01 * k as f32), ..one });
            }
        }
        // each animal told by its shade of coat, its place in its set
        let mut sets = vec![(Shown::Always, set), year.sets[0].clone()];
        for (_, set) in &mut sets {
            for (i, b) in set.iter_mut().enumerate() {
                b.tint = i as f32;
            }
        }
        let ps = pieces(sets.clone());
        for (shown, set) in &sets {
            let mine: Vec<&Vec<Beast>> = ps.iter().filter(|(s, _)| s == shown).map(|(_, p)| p).collect();
            let mut seen = vec![false; set.len()];
            for (k, p) in mine.iter().enumerate() {
                assert!(p.len() <= PIECE + 6 && (p.len() >= PIECE || k + 1 == mine.len()), "a piece of {}", p.len());
                for (i, b) in p.iter().enumerate() {
                    // itself, once, and the one it keeps with in the same piece, before it
                    let w = b.tint as usize;
                    assert!(!seen[w]);
                    seen[w] = true;
                    assert_eq!((b.kind, b.at, b.heading), (set[w].kind, set[w].at, set[w].heading));
                    assert_eq!(b.leader.map(|l| (l < i, p[l].tint as usize)), set[w].leader.map(|l| (true, l)));
                }
            }
            assert!(seen.iter().all(|&s| s));
        }
        let set = &sets[0].1;
        // the strewn set's pieces each over a small part of its land, where as many cut in the order
        // it was set down in would each lie over most of it
        let area = |p: &[Beast]| {
            let (lo, hi) = p.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(lo, hi), b| (lo.min(b.at), hi.max(b.at)));
            (hi - lo).x * (hi - lo).y
        };
        let strewn: Vec<&Vec<Beast>> = ps.iter().filter(|(s, _)| *s == Shown::Always).map(|(_, p)| p).collect();
        let near = strewn.iter().map(|p| area(p)).sum::<f32>() / strewn.len() as f32;
        let as_set = set.chunks(set.len().div_ceil(strewn.len())).map(area).sum::<f32>() / strewn.len() as f32;
        assert!(strewn.len() >= 5 && near < 0.3 * as_set && as_set > 0.5 * 100.0 * 100.0, "{near} against {as_set}");
    }

    /// A game's animals are out in their own place's part of the year (`Shown`): the High Coast's
    /// in their winter coats in its winter and the rest of the year in their summer's, the
    /// Serengeti's wildebeest in the rains or in the dry season, and those of its animals that
    /// keep the same ground through it the year round.
    /// The rest of a group keep with its first, which comes before them in their set.
    #[test]
    fn a_game_s_animals_are_out_in_their_own_place_s_year() {
        let (field, year) = two_places();
        let cat = Catalogue::standard();
        let west = field.place_at(0.5, 0.5).unwrap();
        let (mut winter, mut summer, mut year_round) = (0, 0, 0);
        for (shown, set) in &year.sets {
            for (i, b) in set.iter().enumerate() {
                let p = &field.places[b.place];
                match shown {
                    Shown::Always => assert!(!p.has_lean() || p.has_dry_season() && cat.animals[b.kind].dry.is_none(), "a {} out the whole year", name(b)),
                    Shown::Steps(_) => {
                        // out at every step of its place's lean part, or at every other one; a
                        // visitor of the coldest months in them alone
                        let lean = if cat.animals[b.kind].visits { p.coldest_steps(STEPS) } else { p.lean_steps(STEPS) };
                        let mid = |k: usize| (k as f32 + 0.5) / STEPS as f32;
                        let ways = [true, false].map(|l| (0..STEPS).all(|k| shown.at(mid(k), cat) == (lean[k] == l)));
                        assert!(ways[0] || ways[1], "a {}'s set is out in no part of its place's year", name(b));
                    }
                    Shown::Part { .. } | Shown::Coldest { .. } => panic!("a game's set by a real place's year"),
                }
                if b.place == west && name(b) == "moose" {
                    // the High Coast's winter is in the year's first weeks
                    assert_eq!(shown.at(0.02, cat), b.winter);
                    if b.winter { winter += 1 } else { summer += 1 }
                }
                year_round += (b.place != west && *shown == Shown::Always) as usize;
                if let Some(l) = b.leader {
                    assert!(l < i && set[l].leader.is_none() && set[l].kind == b.kind && set[l].place == b.place, "a {} keeping with another's group", name(b));
                }
            }
        }
        assert!(winter > 0 && summer > 0, "{winter} moose in winter and {summer} in summer");
        assert!(year_round > 0);
    }

    /// A game draws its rarest animals a little more often than the catalogue's numbers would,
    /// its commonest rather less, and so fewer in all (Lexi 149 and 156); the rarer is never drawn
    /// more often than the commoner.
    #[test]
    fn a_game_draws_its_rare_animals_a_little_more_often_and_its_common_ones_less() {
        let cat = Catalogue::standard();
        let of = |n: &str| numbers(cat.animals.iter().find(|a| a.name == n).unwrap());
        for (n, lo, hi) in [("tundra wolf", 1.4, 1.6), ("lion", 1.15, 1.3), ("roe deer", 0.85, 0.95), ("brown hare", 0.55, 0.65), ("squirrel monkey", 0.45, 0.55)] {
            assert!((lo..hi).contains(&of(n)), "the {n} drawn {:.2} times as often", of(n));
        }
        let mut drawn: Vec<(f32, f32)> = cat.animals.iter().map(|a| (a.density / a.drawn, a.density / a.drawn * numbers(a))).collect();
        drawn.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(drawn.windows(2).all(|w| w[1].1 >= w[0].1), "the order of the catalogue's numbers kept");
        let (first, last) = (drawn[0], drawn[drawn.len() - 1]);
        assert!(last.1 / first.1 < 0.4 * last.0 / first.0, "their range condensed: {first:?} to {last:?}");
        // most are drawn less often: the catalogue's middle animal is more common than the pivot
        assert!(drawn[drawn.len() / 2].1 < drawn[drawn.len() / 2].0);
    }

    /// A game's place keeps the same animals as a real place of its months would on the same
    /// land, its homes read once (`Keeps::of_land`).
    #[test]
    fn a_place_keeps_the_same_animals_read_from_its_land() {
        let cat = Catalogue::standard();
        let km2 = [2.0, 8.0, 20.0, 6.0, 3.0, 1.0];
        for (i, p) in cat.places.iter().enumerate() {
            let one = Keeps::of_land(cat, i, p, &km2);
            let other = Keeps::of(cat, i, p, &cat.common_animals(p, &km2));
            assert_eq!(format!("{one:?}"), format!("{other:?}"), "{}", p.name);
        }
    }
}
