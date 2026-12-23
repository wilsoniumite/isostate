//! A real place's animals walking about the showcase (Lexi, 4 December 2026: "make them move
//! around a bit"). Each grazes a while with its head down, looks up a while, and now and then walks
//! off to another spot not far from where it was set down (`ways`), turning toward it as it goes,
//! its legs in step (fauna.rs `Animal::stride`), or hopping, the kangaroos, the wallabies, the
//! rabbits and the hares (fauna.rs `Form::hops`). The rest of a group keep with its first: when it
//! walks off they follow to where they stood by it. They walk only where the way is land and clear
//! of the trees (wilds.rs `Thicket`), and they lean with the ground under them. A koala, a monkey
//! or a sloth stays in the fork it was set in (wilds.rs `Beast::perched`), drowsing with its head
//! bowed and looking up now and then.
//!
//! The cranes, the storks and the geese fly off now and then over the land they keep (fauna.rs
//! `Form::flies`; Next 2 of Lexi's lists of 17 December: "In the air"): the first of a group, or
//! one alone, turns to face its way and takes off, climbs to a height of its own lengths, flies
//! there level, beating its wings, and glides down to where it meant to go, farther than it ever
//! walks. The rest of its group take off with it and keep behind it in a V, each in its own place
//! by its order (a skein of geese), and come down by it again where they stood by it.
//!
//! The animals of a kind, coat and shade share their meshes, one to each pose (`POSES`): standing,
//! the head halfway down, grazing, four of a step, and, for a bird that flies, three of a wingbeat.
//! Each is moved by its place, turn, lean and size alone, and its mesh is changed only when its
//! pose is. One too small to make out from the
//! camera is left out of the drawing, and its shadow with it (`LEAST_PIXELS`).
//!
//! A game's animals walk about its wild land the same way (wildlife.rs): each set of them keeps to
//! its land (`Bounds`) and is out in its part of the year (`Shown`).

use bevy::prelude::*;
use isostate_gen::fauna::{animal, Animal, Form};
use isostate_gen::{hash2, MeshBuf, Palette, Site as Stand};

use super::wilds::{Beast, Thicket};
use crate::meshkit;

/// The poses an animal is drawn in: standing, its head halfway down, grazing, four of a step, the
/// legs swung `STRIDES` of the way, and three in flight from `FLYING` on, the wings `BEATS` of the
/// way through their beat: down, level and up (the same as standing for those that do not fly).
pub const POSES: usize = 10;
const STANDING: usize = 0;
const HALF: usize = 1;
const GRAZING: usize = 2;
const STRIDES: [f32; 4] = [-1.0, -0.55, 0.55, 1.0];
const FLYING: usize = 7;
const BEATS: [f32; 3] = [-1.0, 0.0, 1.0];

/// How many shades of coat each kind is drawn in.
const SHADES: usize = 3;

/// An animal in one of its poses (`POSES`), at the size of the lab, facing along x.
fn posed(b: &Beast, shade: usize, pose: usize) -> Animal {
    let mut a = Animal { male: b.male, coat: if b.winter { 1.0 } else { 0.0 }, tint: (shade as f32 + 0.5) / SHADES as f32, ..Animal::standing(b.form) };
    match pose {
        STANDING => {}
        HALF => a.head = 0.5,
        GRAZING => a.head = 1.0,
        k if k >= FLYING => {
            a.flying = true;
            a.stride = BEATS[k - FLYING];
        }
        k => a.stride = STRIDES[k - 3],
    }
    a
}

/// How an animal of a kind goes about: how far from where it was set down it walks, in its own
/// lengths, and how fast, in a grown one's lengths a second.
fn ways(form: Form) -> (f32, f32) {
    match form {
        Form::Moose => (5.0, 0.45),
        Form::RoeDeer => (6.0, 0.6),
        Form::Fox => (9.0, 0.8),
        // along the water's edge
        Form::Otter => (8.0, 0.7),
        // a group grazing slowly together by the water
        Form::Capybara => (4.0, 0.4),
        Form::WhiteTailedDeer => (6.0, 0.55),
        // along the banks, feeling in the water as it goes
        Form::Raccoon => (7.0, 0.6),
        // a herd browsing along the forest's edges and the banks
        Form::Chital => (6.0, 0.6),
        // a sow and her piglets rooting about, or a boar alone
        Form::WildBoar => (6.0, 0.5),
        // a troop foraging over the ground under the trees
        Form::Macaque => (5.0, 0.7),
        // a tiger walking its ground, far and slowly
        Form::Tiger => (12.0, 0.45),
        // along the creeks' banks
        Form::FishingCat => (8.0, 0.6),
        // out on the mud, slowly, and still for long whiles
        Form::WaterMonitor => (5.0, 0.3),
        // a mob grazing over the open ground, hopping from one patch to the next
        Form::Kangaroo => (8.0, 1.0),
        // browsing alone along the edge of the thick ground
        Form::SwampWallaby => (6.0, 0.9),
        // never: it stays in its fork (`Beast::perched`)
        Form::Koala => (0.0, 0.1),
        // trundling to its next patch of grass
        Form::Wombat => (5.0, 0.4),
        // nosing along for ants, slowly
        Form::Echidna => (4.0, 0.3),
        // a few hops at a time, out from the cover and back
        Form::Rabbit => (4.0, 1.2),
        // a family trotting the fields' edges and the desert's, far and steadily
        Form::GoldenWolf => (10.0, 0.8),
        // along the canals' banks, quick and low, the young in a file behind
        Form::Mongoose => (7.0, 0.9),
        // a few long hops from one patch of scrub to the next
        Form::CapeHare => (6.0, 1.3),
        // never: the monkeys and the sloth stay in their forks, as the koala does
        Form::Tamarin | Form::Howler | Form::SquirrelMonkey | Form::Sloth => (0.0, 0.1),
        // trotting from one fallen fruit to the next, and still between
        Form::Agouti => (7.0, 0.9),
        // a herd rooting through the litter together
        Form::Peccary => (6.0, 0.5),
        // still at the water's edge for long whiles, and a slow few lengths now and then
        Form::Caiman => (3.0, 0.2),
        // the Serengeti's: a herd grazing on as it goes, in files over the plains
        Form::Wildebeest => (8.0, 0.6),
        // a family grazing among the wildebeest
        Form::Zebra => (7.0, 0.6),
        // grazing the short grass, quick between bites
        Form::ThomsonsGazelle => (6.0, 0.8),
        // a herd grazing and browsing along the woods' edges
        Form::Impala => (6.0, 0.7),
        // a herd grazing slowly, never far from the water
        Form::Buffalo => (5.0, 0.45),
        // unhurried, from one thorn tree to the next
        Form::Giraffe => (6.0, 0.4),
        // a family browsing slowly through the woods
        Form::Elephant => (6.0, 0.35),
        // trotting from one patch of short grass to the next
        Form::Warthog => (6.0, 0.7),
        // still in and by the water for long whiles; it grazes far only at night
        Form::Hippo => (3.0, 0.25),
        // lying up for most of the day, and a slow few lengths now and then
        Form::Lion => (4.0, 0.35),
        // loping far over the plains
        Form::Hyena => (10.0, 0.8),
        // striding over the open grass, pecking as it goes
        Form::Ostrich => (8.0, 0.8),
        // Doñana's: a herd of hinds grazing along the vera's edge, out of the cover and back
        Form::RedDeer => (7.0, 0.55),
        // a herd grazing the vera's lawns and the scrub's clearings
        Form::FallowDeer => (6.0, 0.6),
        // a lynx stalking along the scrub's edge, slowly, and still for long whiles
        Form::Lynx => (8.0, 0.45),
        // nosing along the sands for rabbits' nests, slowly
        Form::Badger => (5.0, 0.35),
        // Hustai's: a harem grazing on over the valleys' floors and the steppe, the stallion behind
        Form::Takhi => (7.0, 0.55),
        // a band wandering the open desert and steppe, grazing as they go
        Form::Khulan | Form::Kiang => (8.0, 0.6),
        // hinds and their calves browsing along the birch woods' edges, out and back into them
        Form::Maral => (7.0, 0.5),
        // never far from its burrow: a few lengths out to graze and back, still for long whiles
        Form::Marmot => (2.5, 0.35),
        // a herd grazing as it goes over the flats, quick between bites
        Form::MongolianGazelle => (8.0, 0.8),
        // trotting over the steppe from one marmot burrow to the next
        Form::Corsac => (9.0, 0.6),
        // the Tarim's: hinds and their calves browsing along the poplar forest's edges and the
        // reeds', out and back into them
        Form::YarkandDeer => (7.0, 0.5),
        // a few together browsing the scrub and grazing the flats, far between the bushes
        Form::GoiteredGazelle => (9.0, 0.8),
        // Svalbard's: a few grazing slowly over the valley's meadows and the ridges, sparing
        // themselves, and still for long whiles
        Form::Reindeer => (5.0, 0.4),
        // trotting along the shore and over the tundra, nosing for nests and carcasses
        Form::ArcticFox => (9.0, 0.65),
        // walking a few lengths over the heath, pecking at its buds, and still for long whiles
        // (and so the grouse of the woods, over their floor)
        Form::Ptarmigan => (2.5, 0.4),
        Form::Capercaillie | Form::BlackGrouse | Form::HazelGrouse | Form::RuffedGrouse | Form::SpruceGrouse => (2.5, 0.4),
        // a flock grazing slowly over the marsh, a step and a bite
        Form::BarnacleGoose => (3.0, 0.6),
        // Tadoba's: hinds and their fawns browsing along the forest's edges and the lake's, out
        // and back into the cover, and still for long whiles
        Form::Sambar => (6.0, 0.45),
        // a herd grazing slowly over the meadows and up the slopes, never far from the cover
        Form::Gaur => (5.0, 0.4),
        // shambling from one termite mound to the next, nosing as it goes
        Form::SlothBear => (7.0, 0.5),
        // a troop foraging over the ground, quick between bites, never far from the trees
        Form::Langur => (5.0, 0.8),
        // the missing biota's grazers of the cold and the dry: a few camels browsing far apart
        // over the desert's shrubs, slow and steady
        Form::BactrianCamel | Form::Dromedary => (8.0, 0.45),
        // a herd grazing slowly on over the grass, the bulls about it
        Form::Bison | Form::Wisent => (6.0, 0.45),
        // a herd grazing slowly together over the tundra, never far apart
        Form::MuskOx => (4.0, 0.35),
        // a few grazing over the open slopes, quick between bites
        Form::Guanaco | Form::Vicuna => (8.0, 0.7),
        // the missing biota's big hunters of the north: a pack trotting far over its ground
        Form::Wolf => (10.0, 0.7),
        // a bear foraging slowly from one patch of berries or roots to the next, its cubs behind
        Form::BrownBear | Form::BlackBear => (6.0, 0.45),
        // a puma stalking along the cover's edge, slowly, and still for long whiles
        Form::Puma => (7.0, 0.45),
        // the missing biota's hares of the north: a few long hops from one willow or birch to
        // the next, browsing its twigs, and still for long whiles
        Form::MountainHare | Form::SnowshoeHare => (5.0, 1.2),
        // a lemming scurrying a few of its lengths through the sedge and the moss, and still
        Form::Lemming | Form::NorwayLemming | Form::CollaredLemming => (4.0, 1.0),
        // the missing biota's birds: the cranes and the storks stalking slowly over the wet
        // ground and the fields, feeding as they go; the bustards walking their grassland
        // steadily, the ratites striding further and faster; the fowl pecking a few steps at a
        // time along the woods' edges
        Form::Crane | Form::SandhillCrane | Form::Sarus | Form::DemoiselleCrane | Form::CrownedCrane | Form::RedCrownedCrane | Form::BlueCrane => (6.0, 0.4),
        Form::WhiteStork | Form::Marabou | Form::Jabiru => (6.0, 0.4),
        Form::GreatBustard | Form::KoriBustard | Form::Houbara => (6.0, 0.45),
        Form::Rhea | Form::LesserRhea | Form::Emu => (8.0, 0.7),
        Form::Turkey | Form::Pheasant | Form::Peafowl | Form::Junglefowl => (4.0, 0.5),
        // the missing biota's rest: the beaver never far from its water, slow on land; the
        // lemurs a troop foraging over the ground, the ring-tails' tails up; the huemul walking
        // its slopes steadily, and the pudú slipping a few steps at a time through the thickets
        Form::Beaver => (3.0, 0.4),
        Form::RingTailedLemur => (5.0, 0.8),
        Form::BrownLemur => (4.0, 0.7),
        Form::Huemul => (5.0, 0.45),
        Form::Pudu => (4.0, 0.5),
        // a flock grazing slowly over the meadows and the fields by the water, a step and a bite
        Form::Greylag | Form::CanadaGoose | Form::SwanGoose => (3.0, 0.6),
        // the farm's: a flock grazing across its field, and a herd more slowly
        Form::Sheep => (5.0, 0.45),
        Form::Cattle => (3.5, 0.35),
    }
}

/// How fast an animal turns, radians a second, and how fast it lowers and lifts its head, the
/// whole way a second.
const TURNING: f32 = 1.8;
const NODDING: f32 = 2.5;

/// How far an animal goes in one step of each foot, in its own lengths.
const STEP: f32 = 0.45;

/// How far an animal leans with the ground, at most, radians.
const LEAN: f32 = 0.4;

/// How a bird flies (fauna.rs `Form::flies`): how fast, in its lengths a second; how high over the
/// ground, in its lengths; how fast it climbs and comes down, in its lengths a second; and how far
/// from where it comes down it begins to come down, in its lengths, gliding.
const FLIGHT: f32 = 5.0;
const HEIGHT: f32 = 8.0;
const CLIMB: f32 = 3.0;
const DESCENT: f32 = 14.0;

/// How far a bird flies off, at most from where it was set down and at least from where it is, in
/// its lengths; and how often it flies, of the times the first of its group (or one alone) goes off
/// somewhere.
const FLIGHT_RANGE: f32 = 40.0;
const FLIGHT_LEAST: f32 = 15.0;
const TAKING_OFF: f32 = 0.2;

/// What an animal is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Grazing,
    Looking,
    /// walking to a spot
    Walking(Vec2),
    /// flying to a spot: turning to face it on the ground, taking off, flying and coming down
    Flying(Vec2),
    /// in the air behind the first of its group, in its place in their V
    Flocking,
}

/// Where the first of a group means to be, for the rest of it to keep with: where it walks or
/// flies to, or where it stands (`to`); whether it is off there (`off`); and while it flies, where
/// it is, its heading and its height (`flight`).
#[derive(Clone, Copy, Debug)]
struct Aim {
    to: Vec2,
    off: bool,
    flight: Option<(Vec2, f32, f32)>,
}

/// One animal walking about.
struct Roamer {
    /// as it was set down: where it is at home is `b.at`
    b: Beast,
    entity: Entity,
    /// its meshes, by their place in `Roaming::looks`
    looks: usize,
    at: Vec2,
    heading: f32,
    /// its head, 0 up and 1 grazing
    head: f32,
    doing: Doing,
    /// the seconds left of its grazing or looking
    left: f32,
    /// how far along its step it is, 0 to 1 for a step of each foot; or in flight, along its
    /// wingbeat
    gait: f32,
    /// how high it flies over the ground, in cells: nought on the ground
    alt: f32,
    /// its place in its group, counted on from the first's 0: its place in their V in flight
    rank: usize,
    pose: usize,
    /// its own numbers, counted on
    id: i32,
    dice: i32,
    /// left out of the drawing: under its place's risen waters, or too small to make out from the
    /// camera (`roam`)
    hidden: bool,
    /// how high it is drawn, for how far it is from the camera
    y: f32,
}

impl Roamer {
    fn roll(&mut self) -> f32 {
        self.dice += 1;
        hash2(self.id, self.dice, 6151)
    }

    fn length(&self) -> f32 {
        self.b.form.length() * self.b.size
    }

    /// Where it means to be: where it walks or flies to, or where it stands (`Aim`).
    fn aim(&self) -> Aim {
        match self.doing {
            Doing::Walking(to) => Aim { to, off: true, flight: None },
            Doing::Flying(to) => Aim { to, off: true, flight: Some((self.at, self.heading, self.alt)) },
            _ => Aim { to: self.at, off: false, flight: None },
        }
    }

    fn rest(&mut self) {
        let grazing = self.roll() < 0.65;
        self.doing = if grazing { Doing::Grazing } else { Doing::Looking };
        self.left = if grazing { 4.0 + 8.0 * self.roll() } else { 1.5 + 3.5 * self.roll() };
    }

    /// The pose it is in now: one that hops goes through its hop's four poses in turn, pushing off,
    /// in the air rising and falling, and landing (fauna.rs `Animal::stride`); a bird in the air
    /// beats its wings down, level, up and level again, or holds them level as it glides.
    fn pose(&self) -> usize {
        if self.alt > 0.0 {
            match (self.gait * std::f32::consts::TAU).sin() {
                s if s < -0.5 => FLYING,
                s if s < 0.5 => FLYING + 1,
                _ => FLYING + 2,
            }
        } else if self.head > 0.75 {
            GRAZING
        } else if self.head > 0.25 {
            HALF
        } else if matches!(self.doing, Doing::Walking(_)) && self.b.form.hops() {
            3 + ((self.gait * 4.0) as usize).min(3)
        } else if matches!(self.doing, Doing::Walking(_)) {
            let s = (self.gait * std::f32::consts::TAU).sin();
            match s {
                s if s < -0.78 => 3,
                s if s < -0.25 => 4,
                s if s < 0.25 => STANDING,
                s if s < 0.78 => 5,
                _ => 6,
            }
        } else {
            STANDING
        }
    }
}

/// The steps of the year a game's set of animals is out in, or not (`Shown::Steps`): a step is
/// under three days.
pub const STEPS: usize = 128;

/// The step of the year a phase of it is in (`STEPS`).
pub fn step_of(phase: f32) -> usize {
    ((phase.rem_euclid(1.0) * STEPS as f32) as usize).min(STEPS - 1)
}

/// When a set of animals is out (`animals_by_season`, `roam`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shown {
    /// the whole year: those that keep the same ground through a dry season
    Always,
    /// one part of a real place's year, by the catalogue's place: its lean part, or the rest of
    /// it (`living::Place::lean_at`)
    Part { place: usize, lean: bool },
    /// a real place's coldest months, by the catalogue's place, for the animals that only winter
    /// there (`living::Place::coldest_at`, `living::Animal::visits`)
    Coldest { place: usize },
    /// the steps of the year it is out in, a bit to each (`STEPS`): a game's, whose places'
    /// years are read once, when their animals are set down (wildlife.rs)
    Steps(u128),
}

impl Shown {
    /// Whether the set is out at a phase of the year.
    pub fn at(&self, phase: f32, cat: &crate::living::Catalogue) -> bool {
        match *self {
            Shown::Always => true,
            Shown::Part { place, lean } => cat.places[place].lean_at(phase) == lean,
            Shown::Coldest { place } => cat.places[place].coldest_at(phase),
            Shown::Steps(bits) => bits >> step_of(phase) & 1 == 1,
        }
    }
}

/// A set of animals, spawned together and shown while they are out (`animals_by_season`).
#[derive(Component)]
pub struct AnimalSet(pub Shown);

/// Each set of animals shown while it is out (`Shown`): a real place's for its summer or its
/// winter, for its low water or its high water, or for the rains or the dry season, by its own
/// months, and a game's by each of its places'; and none in a map's view, as the trees are not
/// (`crate::show_trees`).
pub fn animals_by_season(clock: Res<crate::SeasonClock>, sm: Option<Res<crate::SeasonMats>>, ov: Option<Res<crate::overlay::MapOverlay>>, mut sets: Query<(&AnimalSet, &mut Visibility)>) {
    let _t = crate::frames::span(crate::frames::Sys::Animals);
    let ph = crate::living::phase_of(crate::season_phase(&clock, sm.and_then(|sm| sm.forced)));
    let cat = crate::living::Catalogue::standard();
    let aside = ov.is_some_and(|o| o.on());
    for (set, mut vis) in &mut sets {
        vis.set_if_neq(if set.0.at(ph, cat) && !aside { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The land a set of animals walks on: a real place's on the showcase, by its place among the
/// fair's (`Fair::wilds`), or a game's wild land (wildlife.rs `WildLand`) or its flocks' folds
/// (flocks.rs `Folds`).
pub enum Bounds {
    Wild(usize),
    Land(crate::wildlife::WildLand),
    Folds(crate::flocks::Folds),
}

/// A land animals walk on and the plants on it they keep out of.
struct Range {
    bounds: Bounds,
    thicket: std::sync::Arc<Thicket>,
}

/// A set of animals walking about: a real place's at one time of year, its summer or its winter,
/// its low water or its high water, or the rains or the dry season; or the whole year, those that
/// keep the same ground through a dry season; or a game's of the places out at the same steps of
/// the year (`Shown`).
struct Roamers {
    shown: Shown,
    /// its land, by its place among `Roaming::ranges`
    range: usize,
    /// the catalogue's place whose waters rise over its land in a season, if any
    /// (`living::Place::water_at`)
    rises: Option<usize>,
    /// the set's own entity, which they are spawned under
    parent: Entity,
    beasts: Vec<Roamer>,
    /// the corners of the ground they stand on, as far as any of them has walked, and the longest
    /// of them, and how many are drawn: a set all of whose animals are left out and that lies too
    /// far off for its longest to be made out is passed over whole (`roam`)
    lo: Vec2,
    hi: Vec2,
    longest: f32,
    drawn: usize,
}

/// Every set of animals walking about, and the meshes they are drawn by.
#[derive(Resource, Default)]
pub struct Roaming {
    herds: Vec<Roamers>,
    ranges: Vec<Option<Range>>,
    looks: Vec<[Handle<Mesh>; POSES]>,
    keys: Vec<(Form, bool, bool, usize)>,
    /// the sets taken off a land, out of sight, to be despawned a few a frame (`put_away`)
    going: Vec<Entity>,
}

/// One of the animals, drawn.
#[derive(Component)]
pub struct Walker;

/// One of the animals as a click on it says (what.rs): as it was set down, the catalogue's place
/// it is at, the part of the year its set is shown in (as `Roamers`), whether its kind is at the
/// place the rest of the year too (in the set of the other part, or in the whole year's), and
/// what it is doing.
pub struct Seen {
    pub b: Beast,
    pub place: usize,
    pub lean: Option<bool>,
    pub year_round: bool,
    pub now: Now,
}

/// What an animal is doing (`Seen`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Now {
    Feeding,
    Looking,
    Walking,
    Hopping,
    TakingWing,
    Flying,
    Sitting,
}

impl Now {
    pub fn word(self) -> &'static str {
        match self {
            Now::Feeding => "feeding",
            Now::Looking => "looking about",
            Now::Walking => "walking",
            Now::Hopping => "hopping",
            Now::TakingWing => "taking wing",
            Now::Flying => "flying",
            Now::Sitting => "sitting in a tree",
        }
    }
}

impl Roaming {
    /// The animal drawn as `e`, as a click on it says (`Seen`).
    pub fn seen(&self, e: Entity) -> Option<Seen> {
        let (h, r) = self.herds.iter().find_map(|h| h.beasts.iter().find(|r| r.entity == e).map(|r| (h, r)))?;
        // the part of the year its set is out in (a winter's visitor's in its place's lean part),
        // and whether its kind is at its place the rest of it too: in the set of the other part,
        // or in the whole year's
        let (lean, year_round) = match h.shown {
            Shown::Part { place, lean } => (Some(lean), self.herds.iter().any(|o| (o.shown == Shown::Always || o.shown == Shown::Part { place, lean: !lean }) && o.beasts.iter().any(|x| x.b.kind == r.b.kind && x.b.place == place))),
            Shown::Coldest { .. } => (Some(true), false),
            Shown::Always | Shown::Steps(_) => (None, true),
        };
        let now = match r.doing {
            _ if r.b.perched.is_some() => Now::Sitting,
            _ if r.alt > 0.0 => Now::Flying,
            Doing::Flying(_) | Doing::Flocking => Now::TakingWing,
            Doing::Grazing => Now::Feeding,
            Doing::Looking => Now::Looking,
            Doing::Walking(_) if r.b.form.hops() => Now::Hopping,
            Doing::Walking(_) => Now::Walking,
        };
        Some(Seen { b: r.b, place: r.b.place, lean, year_round, now })
    }

    /// A real place's land's plants, for its animals to keep out of (by the place's land's
    /// place among the fair's, `Fair::wilds`).
    pub fn keep_out(&mut self, wild: usize, thicket: Thicket) {
        if self.ranges.len() <= wild {
            self.ranges.resize_with(wild + 1, || None);
        }
        self.ranges[wild] = Some(Range { bounds: Bounds::Wild(wild), thicket: thicket.into() });
    }

    /// A land of its own for animals to walk on, keeping out of its plants, which two lands may
    /// share (a game's wild land and its folds): its number, for `add`.
    pub fn land(&mut self, bounds: Bounds, thicket: std::sync::Arc<Thicket>) -> usize {
        self.ranges.push(Some(Range { bounds, thicket }));
        self.ranges.len() - 1
    }

    /// Every set of animals on a land (`land`) put out of sight, to be despawned a few a frame
    /// (`put_away`), and the land let go of on a thread of its own: a game's land's thicket is
    /// hundreds of thousands of small lists, and letting them go on the main thread held a year's
    /// turn up 8 to 11 ms (planet 7; living-mend, 20 December 2026).
    pub fn take_off(&mut self, commands: &mut Commands, range: usize) {
        self.herds.retain(|h| {
            if h.range == range {
                commands.entity(h.parent).remove::<AnimalSet>().insert(Visibility::Hidden);
                self.going.push(h.parent);
            }
            h.range != range
        });
        if let Some(old) = self.ranges.get_mut(range).and_then(Option::take) {
            std::thread::spawn(move || drop(old));
        }
    }

    /// Up to `most` of the sets taken off (`take_off`) despawned: a game's year has tens of
    /// thousands of animals, and all of them despawned at once held up the frame they went in.
    pub fn put_away(&mut self, commands: &mut Commands, most: usize) {
        let n = self.going.len().min(most);
        for e in self.going.drain(..n) {
            commands.entity(e).despawn();
        }
    }

    /// A set of animals (`Roamers`) on a land (`range`) out at `shown`, spawned under `parent`,
    /// each standing where it was set down.
    #[allow(clippy::too_many_arguments)]
    pub fn add(&mut self, commands: &mut Commands, parent: Entity, range: usize, shown: Shown, rises: Option<usize>, herd: &[Beast], ground: &dyn Fn(f32, f32) -> f32, coat: &Handle<StandardMaterial>, meshes: &mut Assets<Mesh>, pal: &Palette) {
        let mut beasts = Vec::with_capacity(herd.len());
        for b in herd {
            let shade = ((b.tint * SHADES as f32) as usize).min(SHADES - 1);
            let key = (b.form, b.winter, b.male, shade);
            let looks = match self.keys.iter().position(|k| *k == key) {
                Some(i) => i,
                None => {
                    let mut build = |pose: usize| {
                        let mut m = MeshBuf::default();
                        animal(&mut m, &Stand::level(Vec3::ZERO, 0.0), &posed(b, shade, pose), pal);
                        meshes.add(meshkit::into_mesh(m))
                    };
                    // the poses in flight drawn only for a bird that flies: the rest are never in them
                    let standing = build(STANDING);
                    let made = std::array::from_fn(|pose| if pose == STANDING || (pose >= FLYING && !b.form.flies()) { standing.clone() } else { build(pose) });
                    self.keys.push(key);
                    self.looks.push(made);
                    self.looks.len() - 1
                }
            };
            let id = (self.herds.len() * 10_000 + beasts.len()) as i32;
            let rank = b.leader.map_or(0, |l| herd[..beasts.len()].iter().filter(|o| o.leader == Some(l)).count() + 1);
            let mut r = Roamer { b: *b, entity: Entity::PLACEHOLDER, looks, at: b.at, heading: b.heading, head: 0.0, doing: Doing::Looking, left: 0.0, gait: 0.0, alt: 0.0, rank, pose: STANDING, id, dice: 0, hidden: false, y: 0.0 };
            r.rest();
            if b.grazing {
                r.doing = Doing::Grazing;
            }
            r.head = if r.doing == Doing::Grazing { 1.0 } else { 0.0 };
            // not all of them making up their minds at once
            r.left *= r.roll();
            r.pose = r.pose();
            let place = placed(&r, ground);
            r.y = place.translation.y;
            let called = crate::follow::Called(b.name(crate::living::Catalogue::standard()));
            r.entity = commands.spawn((Mesh3d(self.looks[looks][r.pose].clone()), MeshMaterial3d(coat.clone()), place, Walker, crate::follow::Followable { what: crate::follow::Kind::Animal, size: r.length() }, called, ChildOf(parent))).id();
            beasts.push(r);
        }
        let (lo, hi) = beasts.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(lo, hi), r| (lo.min(r.at), hi.max(r.at)));
        let longest = beasts.iter().map(|r| r.length()).fold(0.0, f32::max);
        let drawn = beasts.len();
        self.herds.push(Roamers { shown, range, rises, parent, beasts, lo, hi, longest, drawn });
    }
}

/// Where an animal is drawn: on the ground under its middle, leaning with it from its hind feet
/// to its fore, turned its way, at its size; one in a tree, level in its fork; and a bird in the
/// air, level at its height over the ground under it.
fn placed(r: &Roamer, ground: &dyn Fn(f32, f32) -> f32) -> Transform {
    if let Some(y) = r.b.perched {
        return Transform { translation: Vec3::new(r.at.x, y, r.at.y), rotation: Quat::from_rotation_y(-r.heading), scale: Vec3::splat(r.b.size) };
    }
    if r.alt > 0.0 {
        return Transform { translation: Vec3::new(r.at.x, ground(r.at.x, r.at.y) + r.alt, r.at.y), rotation: Quat::from_rotation_y(-r.heading), scale: Vec3::splat(r.b.size) };
    }
    let fore = Vec2::from_angle(r.heading);
    let half = 0.4 * r.length();
    let (front, back) = (r.at + fore * half, r.at - fore * half);
    let (hf, hb, mid) = (ground(front.x, front.y), ground(back.x, back.y), ground(r.at.x, r.at.y));
    let lean = ((hf - hb) / (2.0 * half)).atan().clamp(-LEAN, LEAN);
    Transform {
        translation: Vec3::new(r.at.x, mid.max(0.5 * (hf + hb)), r.at.y),
        rotation: Quat::from_rotation_y(-r.heading) * Quat::from_rotation_z(lean),
        scale: Vec3::splat(r.b.size),
    }
}

/// Whether an animal of `round` may stand at a spot of its land (`covers`): land of any kind
/// (`sites::on_ground`), out of its waters where they have risen over it (`water`, how many metres
/// over its lowest land they stand now: nought where they do not rise), and clear of the trees.
fn may_stand(p: Vec2, round: f32, water: f32, covers: &dyn Fn(Vec2) -> bool, g: &crate::world::Ground, thicket: &Thicket) -> bool {
    covers(p) && crate::sites::on_ground(g, p.x, p.y).is_some() && !under_water(p, water, g) && thicket.clear(p, round)
}

/// Whether a spot of a real place's land is under its waters, which stand `water` metres over its
/// lowest land now (`living::Place::water_at`).
fn under_water(p: Vec2, water: f32, g: &crate::world::Ground) -> bool {
    water > 0.0 && crate::sites::metres_at(g, p.x, p.y) < water
}

/// Whether an animal may walk straight from one spot to another: clear of the trees all the way,
/// and land out of the waters at every length of it.
#[allow(clippy::too_many_arguments)]
fn may_walk(from: Vec2, to: Vec2, round: f32, length: f32, water: f32, covers: &dyn Fn(Vec2) -> bool, g: &crate::world::Ground, thicket: &Thicket) -> bool {
    let n = (from.distance(to) / length.max(1e-4)).ceil().max(1.0) as usize;
    thicket.clear_way(from, to, round) && (1..=n).all(|k| may_stand(from.lerp(to, k as f32 / n as f32), 0.0, water, covers, g, thicket))
}

/// How few pixels long an animal may be drawn before it is left out of the drawing, in every pass:
/// shorter, it is a speck the camera cannot make out. Drawn all the same, every place's animals went
/// into every view and into the sun's shadows over the whole showcase wherever the camera stood
/// (`crate::look`'s `[shadows]`): a tenth to a fifth of the showcase's frames' time here with no
/// graphics card, most of it their shadows (the fifty-seventh round). On a picture 750 pixels high an elephant is
/// left out from some 100 cells off, a wildebeest from 70 and a hare from 16, as the trees have all
/// faded out from 56 (`crate::tree_fade::gone_beyond`).
pub const LEAST_PIXELS: f32 = 1.0;

/// How many pixels long an animal is drawn before it walks about (`roam`): one shorter is drawn
/// standing where it is, or a bird holding in the air, as one too small to make out stands. Its
/// steps would be a fraction of a pixel a frame, and the walking of all a game's land's animals in
/// sight, some thousands of specks from a camera near the ground, took most of a frame's time spent
/// on them (20 December 2026). An elephant walks from some 25 cells off, a hare from 4.
pub const WALK_PIXELS: f32 = 4.0;

/// Whether an animal standing at `at` is too small to make out (`LEAST_PIXELS`) from a camera at
/// `cam` whose pixels are `per` cells wide for each cell of distance
/// (`crate::tree_fade::pixel_per_cell`).
fn out_of_sight(r: &Roamer, at: Vec3, cam: Vec3, per: f32) -> bool {
    at.distance(cam) * per * LEAST_PIXELS > r.length()
}

/// The animals walking about: those of the time of year their place is in (`animals_by_season`
/// shows them), each a step of its own each frame. Where a real place's waters rise over its land
/// in a season (`living::Place::rises`), none walks into them, and one they have risen over is
/// hidden until they go down off it again: never drawn standing in the water (one up a tree stays
/// there over it, and a bird flies over it). One too small to make out from the camera is left out
/// of the drawing until it is near enough (`LEAST_PIXELS`), and stands where it is meanwhile, or a
/// bird holds in the air where it is, and one too small to see it walk is drawn standing
/// (`WALK_PIXELS`): a game's land has tens of thousands of animals, most of them far off
/// (wildlife.rs), and they cost a frame little but the reckoning of how far off they are; a set
/// all of whose animals are left out and too far off is passed over whole.
#[allow(clippy::too_many_arguments)]
pub fn roam(time: Res<Time>, clock: Res<crate::SeasonClock>, sm: Option<Res<crate::SeasonMats>>, data: Res<crate::Data>, show: Option<Res<super::stage::Showcase>>, roaming: Option<ResMut<Roaming>>, cams: Query<(&GlobalTransform, &Projection, &Camera), With<crate::MainCam>>, mut drawn: Query<(&mut Transform, &mut Mesh3d, &mut Visibility), With<Walker>>) {
    let _t = crate::frames::span(crate::frames::Sys::Animals);
    let Some(mut roaming) = roaming else { return };
    let dt = time.delta_secs().min(0.1);
    if dt <= 0.0 || roaming.herds.is_empty() {
        return;
    }
    // where the camera is, and how wide its pixels are for each cell of distance
    let sight = cams.iter().next().and_then(|(tf, proj, cam)| match proj {
        Projection::Perspective(p) => Some((tf.translation(), crate::tree_fade::pixel_per_cell(p.fov, cam.physical_viewport_size().map_or(1000.0, |s| s.y as f32)))),
        _ => None,
    });
    let ph = crate::living::phase_of(crate::season_phase(&clock, sm.and_then(|sm| sm.forced)));
    let cat = crate::living::Catalogue::standard();
    let g = &data.g;
    let ground = |x: f32, z: f32| crate::world::height_at(g, x, z).max(0.0);
    let Roaming { herds, ranges, looks, .. } = &mut *roaming;
    for herd in herds.iter_mut() {
        if !herd.shown.at(ph, cat) {
            continue;
        }
        // a set all left out, too far off for any of it to be made out: as each of them would
        // stand where it is, passed over whole (the ground's height left out, which only makes
        // the camera nearer than it is)
        if let Some((cam, per)) = sight {
            let flat = Vec2::new(cam.x, cam.z);
            if herd.drawn == 0 && flat.clamp(herd.lo, herd.hi).distance(flat) * per * LEAST_PIXELS > herd.longest {
                continue;
            }
        }
        let Some(Some(Range { bounds, thicket })) = ranges.get(herd.range) else { continue };
        let wild = match bounds {
            Bounds::Wild(i) => match show.as_ref().and_then(|s| s.fair.wilds.get(*i)) {
                Some(w) => Some(w),
                None => continue,
            },
            Bounds::Land(_) | Bounds::Folds(_) => None,
        };
        let covers = |p: Vec2| match (bounds, wild) {
            (Bounds::Land(land), _) => land.covers(p),
            (Bounds::Folds(folds), _) => folds.covers(p),
            (_, w) => w.is_some_and(|w| w.covers(p.x, p.y)),
        };
        let covers: &dyn Fn(Vec2) -> bool = &covers;
        let water = herd.rises.map_or(0.0, |p| cat.places[p].water_at(ph));
        // where the first of each group means to be, before any of them moves
        let aims: Vec<Aim> = herd.beasts.iter().map(|r| r.aim()).collect();
        let stand = |p: Vec2, round: f32| may_stand(p, round, water, covers, g, thicket);
        let walk = |from: Vec2, to: Vec2, round: f32, length: f32| may_walk(from, to, round, length, water, covers, g, thicket);
        for r in herd.beasts.iter_mut() {
            // hidden while the waters stand over it, shown again when they have gone down; and
            // while it is too small to make out from the camera, standing where it is; drawn
            // standing while it is too small to see it walk (`WALK_PIXELS`)
            let far = sight.is_some_and(|(cam, per)| out_of_sight(r, Vec3::new(r.at.x, r.y, r.at.y), cam, per));
            if far && r.hidden {
                continue;
            }
            let small = far || sight.is_some_and(|(cam, per)| Vec3::new(r.at.x, r.y, r.at.y).distance(cam) * per * WALK_PIXELS > r.length());
            let under = r.b.perched.is_none() && r.alt <= 0.0 && under_water(r.at, water, g);
            let Ok((mut t, mut mesh, mut vis)) = drawn.get_mut(r.entity) else { continue };
            if (under || far) != r.hidden {
                r.hidden = under || far;
                *vis = if r.hidden { Visibility::Hidden } else { Visibility::Inherited };
                if r.hidden {
                    herd.drawn -= 1;
                } else {
                    herd.drawn += 1;
                }
            }
            if under || small {
                continue;
            }
            let before = (r.at, r.heading, r.head, r.alt);
            step(r, r.b.leader.map(|l| aims[l]), dt, &stand, &walk);
            let pose = r.pose();
            if (r.at, r.heading, r.head, r.alt) == before && pose == r.pose {
                continue;
            }
            *t = placed(r, &ground);
            r.y = t.translation.y;
            (herd.lo, herd.hi) = (herd.lo.min(r.at), herd.hi.max(r.at));
            if pose != r.pose {
                r.pose = pose;
                mesh.0 = looks[r.looks][pose].clone();
            }
        }
    }
}

/// An animal's doings for a frame: where it may stand (a spot, how far round it is) and walk (from,
/// to, how far round it is, its length) as `may_stand` and `may_walk` say; a bird flies over
/// anything, to where it may stand.
fn step(r: &mut Roamer, leader: Option<Aim>, dt: f32, stand: &dyn Fn(Vec2, f32) -> bool, walk: &dyn Fn(Vec2, Vec2, f32, f32) -> bool) {
    let length = r.length();
    let round = r.b.round();
    let (roam, speed) = ways(r.b.form);
    // one of a group, off after its first when it walks off, to where it stood by it (or by
    // another side of it, where that is in the trees); into the air with it when it flies off, and
    // down by it again when it has come down
    if let Some(lead) = leader {
        let o = r.b.offset;
        let by = [o, o.perp(), -o.perp(), -o, 0.5 * o].map(|o| lead.to + o);
        if lead.flight.is_some() && r.b.form.flies() {
            if r.doing != Doing::Flocking {
                r.doing = Doing::Flocking;
                r.head = 0.0;
            }
        } else if r.doing == Doing::Flocking {
            r.doing = Doing::Flying(by.into_iter().find(|&to| stand(to, round)).unwrap_or(lead.to));
        } else if lead.off && !matches!(r.doing, Doing::Walking(_) | Doing::Flying(_)) && r.at.distance(lead.to + o) > 0.8 * length {
            if let Some(to) = by.into_iter().find(|&to| stand(to, round) && walk(r.at, to, round, length)) {
                r.doing = Doing::Walking(to);
            }
        }
    }
    let nod = |head: f32, to: f32| head + (to - head).clamp(-NODDING * dt, NODDING * dt);
    // up or down toward a height, as fast as a bird climbs
    let climb = |alt: f32, to: f32| (alt + (to - alt).clamp(-CLIMB * length * dt, CLIMB * length * dt)).max(0.0);
    let toward = |heading: f32, way: f32| (way - heading + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    match r.doing {
        Doing::Grazing | Doing::Looking => {
            r.head = nod(r.head, if r.doing == Doing::Grazing { 1.0 } else { 0.0 });
            r.left -= dt;
            if r.left > 0.0 {
                return;
            }
            // off somewhere now and then: the first of a group or one alone anywhere near where
            // it was set down, the rest of a group a little way about (but never one in a tree)
            let off = if r.b.perched.is_some() {
                0.0
            } else if r.b.leader.is_none() {
                0.5
            } else {
                0.12
            };
            if r.roll() < off {
                // a bird flies off now and then, farther than it walks, over anything in its way
                if r.b.form.flies() && r.b.leader.is_none() && r.roll() < TAKING_OFF {
                    for _ in 0..6 {
                        let to = r.b.at + FLIGHT_RANGE * length * r.roll().sqrt() * Vec2::from_angle(r.roll() * std::f32::consts::TAU);
                        if to.distance(r.at) > FLIGHT_LEAST * length && stand(to, round) {
                            r.doing = Doing::Flying(to);
                            r.gait = 0.0;
                            return;
                        }
                    }
                }
                let (home, far) = if r.b.leader.is_none() { (r.b.at, roam * length) } else { (r.at, 1.5 * length) };
                for _ in 0..6 {
                    let to = home + far * r.roll().sqrt() * Vec2::from_angle(r.roll() * std::f32::consts::TAU);
                    if to.distance(r.at) > length && stand(to, round) && walk(r.at, to, round, length) {
                        r.doing = Doing::Walking(to);
                        return;
                    }
                }
            }
            r.rest();
        }
        Doing::Walking(to) => {
            // its head up first
            r.head = nod(r.head, 0.0);
            if r.head > 0.25 {
                return;
            }
            let way = to - r.at;
            let turn = toward(r.heading, way.y.atan2(way.x));
            r.heading += turn.clamp(-TURNING * dt, TURNING * dt);
            // as fast as a grown one, the young with quicker steps, and the rest of a group a little
            // faster, to keep up; slower while it turns, and none while it is turned well away
            let pace = speed * r.b.form.length() * if r.b.leader.is_some() { 1.15 } else { 1.0 };
            let go = (pace * dt * turn.cos().max(0.0).powi(2)).min(way.length());
            r.at += Vec2::from_angle(r.heading) * go;
            r.gait = (r.gait + go / (2.0 * STEP * length)).fract();
            if r.at.distance(to) < 0.1 * length {
                r.gait = 0.0;
                r.rest();
            }
        }
        Doing::Flying(to) => {
            // its head up first, and on the ground turned to face its way before it takes off
            r.head = nod(r.head, 0.0);
            let way = to - r.at;
            let turn = toward(r.heading, way.y.atan2(way.x));
            if way.length() > 0.1 * length {
                r.heading += turn.clamp(-TURNING * dt, TURNING * dt);
            }
            if r.alt <= 0.0 && (r.head > 0.25 || (turn.abs() > 0.3 && way.length() > length)) {
                return;
            }
            // straight to its spot, high over the ground until it is near it and then gliding down
            // to it, and the last of the way straight down if it is not down yet
            let pace = FLIGHT * r.b.form.length() * if r.b.leader.is_some() { 1.15 } else { 1.0 };
            r.at += way.clamp_length_max(pace * dt);
            let height = HEIGHT * length * (r.at.distance(to) / (DESCENT * length)).min(1.0);
            let gliding = height < r.alt - 0.05 * length;
            r.alt = climb(r.alt, height);
            r.gait = if gliding { 0.0 } else { (r.gait + r.b.form.wingbeats() * dt).fract() };
            if r.at.distance(to) < 0.1 * length && r.alt <= 0.0 {
                r.gait = 0.0;
                r.rest();
            }
        }
        Doing::Flocking => {
            // in its place in the V behind the first of its group (and on the ground with it
            // until it takes off): to its right and its left by turns, a row back for each two,
            // catching up a little faster than it flies, and facing its way once it is there
            let Some((at, heading, alt)) = leader.and_then(|l| l.flight) else { return };
            let fore = Vec2::from_angle(heading);
            let (row, side) = (r.rank.div_ceil(2) as f32, if r.rank % 2 == 1 { -1.0 } else { 1.0 });
            let gap = r.b.form.length();
            let slot = at - fore * (0.9 * row * gap) + fore.perp() * (side * 1.1 * row * gap);
            let way = slot - r.at;
            let face = if alt <= 0.0 || way.length() < 0.5 * length { heading } else { way.y.atan2(way.x) };
            r.heading += toward(r.heading, face).clamp(-2.0 * TURNING * dt, 2.0 * TURNING * dt);
            if alt <= 0.0 {
                return;
            }
            r.at += way.clamp_length_max(1.5 * FLIGHT * r.b.form.length() * dt);
            r.alt = climb(r.alt, alt);
            r.gait = (r.gait + r.b.form.wingbeats() * dt).fract();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walker(form: Form) -> Roamer {
        let b = Beast { kind: 0, place: 0, form, at: Vec2::ZERO, heading: 0.0, size: 1.0, male: false, winter: false, tint: 0.5, grazing: false, leader: None, offset: Vec2::ZERO, perched: None };
        Roamer { b, entity: Entity::PLACEHOLDER, looks: 0, at: Vec2::ZERO, heading: 0.0, head: 0.0, doing: Doing::Looking, left: 1.0, gait: 0.0, alt: 0.0, rank: 0, pose: STANDING, id: 1, dice: 0, hidden: false, y: 0.0 }
    }

    /// An animal too small to make out from the camera is left out of the drawing (`LEAST_PIXELS`):
    /// on a picture 750 pixels high an elephant from some 100 cells off, a hare from 16; a calf
    /// sooner than its mother.
    #[test]
    fn an_animal_too_small_to_make_out_is_left_out() {
        let per = crate::tree_fade::pixel_per_cell(30f32.to_radians(), 750.0);
        let far = |r: &Roamer, d: f32| out_of_sight(r, Vec3::ZERO, Vec3::new(0.0, d, 0.0), per);
        let elephant = walker(Form::Elephant);
        assert!(!far(&elephant, 90.0) && far(&elephant, 105.0));
        let hare = walker(Form::CapeHare);
        assert!(!far(&hare, 14.0) && far(&hare, 18.0));
        let mut calf = walker(Form::Elephant);
        calf.b.size = 0.5;
        assert!(far(&calf, 60.0) && !far(&elephant, 60.0));
    }

    /// An animal walking turns toward where it walks, steps its legs through the poses of a step
    /// (or hops through them), gets there at about its pace, and grazes or looks about once there;
    /// with its head down it lifts it before it sets off.
    #[test]
    fn an_animal_walks_to_its_spot_in_step_and_rests_there() {
        for form in Form::ALL.into_iter().filter(|f| !f.perches()) {
            let mut r = walker(form);
            let length = r.length();
            let to = Vec2::new(0.0, 3.0 * length);
            r.doing = Doing::Walking(to);
            r.head = 1.0;
            let mut poses = std::collections::HashSet::new();
            let mut t = 0.0;
            let mut first_move = None;
            while matches!(r.doing, Doing::Walking(_)) && t < 60.0 {
                let before = r.at;
                step(&mut r, None, 1.0 / 30.0, &|_, _| true, &|_, _, _, _| true);
                if first_move.is_none() && r.at != before {
                    first_move = Some(t);
                }
                poses.insert(r.pose());
                t += 1.0 / 30.0;
            }
            assert!(r.at.distance(to) < 0.11 * length, "{form:?} at {:?}", r.at);
            assert!(first_move.unwrap() > 0.2, "{form:?} set off with its head down");
            assert!((r.heading - std::f32::consts::FRAC_PI_2).abs() < 0.2, "{form:?} faces {}", r.heading);
            for p in [3, 4, 5, 6, HALF] {
                assert!(poses.contains(&p), "{form:?} never in pose {p}: {poses:?}");
            }
            let (_, speed) = ways(form);
            assert!(t > 3.0 / speed && t < 3.0 / speed + 4.0, "{form:?} took {t} s");
            assert!(matches!(r.doing, Doing::Grazing | Doing::Looking));
        }
    }

    /// A koala stays in its fork: it never walks off, whatever its dice say, but bows its head to
    /// drowse and lifts it to look about, and it is drawn level at the fork's height, not on the
    /// ground. One that hops goes through its hop's poses in their order: pushing off, rising,
    /// falling, landing.
    #[test]
    fn a_koala_stays_in_its_fork_and_a_kangaroo_hops() {
        let mut r = walker(Form::Koala);
        r.b.perched = Some(0.07);
        r.b.at = Vec2::new(1.0, 2.0);
        r.at = r.b.at;
        let (mut drowsing, mut looking) = (0, 0);
        for _ in 0..(30 * 600) {
            step(&mut r, None, 1.0 / 30.0, &|_, _| true, &|_, _, _, _| true);
            assert!(!matches!(r.doing, Doing::Walking(_)) && r.at == r.b.at);
            drowsing += usize::from(r.pose() == GRAZING);
            looking += usize::from(r.pose() == STANDING);
        }
        assert!(drowsing > 30 * 100 && looking > 30 * 30, "{drowsing} frames drowsing, {looking} looking about");
        let t = placed(&r, &|_, _| 0.0);
        assert_eq!(t.translation, Vec3::new(1.0, 0.07, 2.0));
        assert!(t.rotation.angle_between(Quat::from_rotation_y(-r.heading)) < 1e-5);
        let mut roo = walker(Form::Kangaroo);
        roo.doing = Doing::Walking(Vec2::new(10.0, 0.0));
        let hop: Vec<usize> = (0..8)
            .map(|k| {
                roo.gait = (k as f32 + 0.5) / 8.0;
                roo.pose()
            })
            .collect();
        assert_eq!(hop, [3, 3, 4, 4, 5, 5, 6, 6]);
    }

    /// A mother walks off and her young follows to where it stood by her; neither walks where it
    /// may not stand, nor goes far from where it was set down.
    #[test]
    fn the_rest_of_a_group_follow_its_first_and_keep_to_where_they_may_go() {
        let mut mother = walker(Form::RoeDeer);
        let length = mother.length();
        let mut young = walker(Form::RoeDeer);
        young.id = 2;
        young.b.size = 0.6;
        young.b.leader = Some(0);
        young.b.offset = Vec2::new(-1.2 * length, 0.4 * length);
        young.at = young.b.offset;
        // a wall of trees along x = 2 lengths
        let stand = |p: Vec2, _: f32| p.x < 2.0 * length;
        let walk = |from: Vec2, to: Vec2, r: f32, _: f32| (0..=10).all(|k| stand(from.lerp(to, k as f32 / 10.0), r));
        let (mut walked, mut resting, mut by_her) = (0, 0, 0);
        for _ in 0..(30 * 600) {
            let aim = mother.aim();
            step(&mut mother, None, 1.0 / 30.0, &stand, &walk);
            step(&mut young, Some(aim), 1.0 / 30.0, &stand, &walk);
            assert!(mother.at.x < 2.0 * length && young.at.x < 2.0 * length + 0.05 * length);
            assert!(mother.at.distance(mother.b.at) < 6.05 * length, "{:?}", mother.at);
            walked += usize::from(matches!(mother.doing, Doing::Walking(_)));
            if !matches!(mother.doing, Doing::Walking(_)) && !matches!(young.doing, Doing::Walking(_)) {
                resting += 1;
                by_her += usize::from(young.at.distance(mother.at) < 2.5 * length);
            }
        }
        // she walked a good part of ten minutes, and while they rested her young was by her
        assert!(walked > 30 * 20 && walked < 30 * 400, "walked {walked} frames");
        assert!(by_her as f32 > 0.85 * resting as f32, "by her {by_her} of {resting} frames at rest");
    }

    /// A crane, a stork and a goose flying off: each turns to face its way on the ground, takes
    /// off, climbs to its height (`HEIGHT`) and flies there level, its wings through the three
    /// poses of their beat, glides down and comes down where it meant to, its wings level as it
    /// glides; it is drawn at its height over the ground, level, and it grazes or looks about once
    /// it is down.
    #[test]
    fn a_bird_flies_off_and_comes_down_where_it_meant_to() {
        for form in [Form::Crane, Form::WhiteStork, Form::BarnacleGoose, Form::Greylag] {
            let mut r = walker(form);
            let length = r.length();
            let to = Vec2::new(0.0, 30.0 * length);
            r.doing = Doing::Flying(to);
            let (mut poses, mut high, mut t, mut down_at) = (std::collections::HashSet::new(), 0f32, 0.0, None);
            while r.doing == Doing::Flying(to) && t < 60.0 {
                let before = r.at;
                step(&mut r, None, 1.0 / 30.0, &|_, _| true, &|_, _, _, _| false);
                // it never moves on the ground: up first, and down last
                assert!(r.alt > 0.0 || r.at == before || r.at.distance(to) < 0.11 * length, "{form:?} moved on the ground at {:?}", r.at);
                if r.alt > 0.0 {
                    poses.insert(r.pose());
                    let tf = placed(&r, &|_, _| 0.5);
                    assert!((tf.translation.y - 0.5 - r.alt).abs() < 1e-6 && tf.rotation.abs_diff_eq(Quat::from_rotation_y(-r.heading), 1e-6));
                }
                if r.alt > 0.0 && r.at.distance(to) < 1.5 * length && down_at.is_none() {
                    down_at = Some(r.pose());
                }
                high = high.max(r.alt);
                t += 1.0 / 30.0;
            }
            assert!(r.at.distance(to) < 0.11 * length && r.alt == 0.0, "{form:?} came down at {:?}, {} up", r.at, r.alt);
            assert!(matches!(r.doing, Doing::Grazing | Doing::Looking) && r.pose() == STANDING);
            assert!((high - HEIGHT * length).abs() < 0.02 * length, "{form:?} flew {} lengths high", high / length);
            for p in FLYING..FLYING + 3 {
                assert!(poses.contains(&p), "{form:?} never in pose {p}: {poses:?}");
            }
            assert_eq!(down_at, Some(FLYING + 1), "{form:?} beat its wings as it came down");
            assert!(t > 30.0 / FLIGHT && t < 30.0 / FLIGHT + 6.0, "{form:?} took {t} s");
        }
    }

    /// A skein: the first of a flock of geese flies off and the four with it take off after it,
    /// keep in their places in a V behind it (two to its right and two to its left, a row back for
    /// each two) at its height, and come down by it again where they stood by it.
    #[test]
    fn a_flock_takes_off_with_its_first_and_flies_behind_it_in_a_v() {
        let mut flock: Vec<Roamer> = (0..5).map(|_| walker(Form::Greylag)).collect();
        let length = flock[0].length();
        for (k, r) in flock.iter_mut().enumerate().skip(1) {
            r.id = k as i32 + 1;
            r.rank = k;
            r.b.leader = Some(0);
            r.b.offset = Vec2::from_angle(k as f32 * 1.3) * 1.5 * length;
            r.at = r.b.offset;
        }
        let to = Vec2::new(40.0 * length, 10.0 * length);
        flock[0].doing = Doing::Flying(to);
        let (mut in_v, mut flew, mut landed) = (0, [false; 5], [None; 5]);
        for _ in 0..(30 * 60) {
            let aim = flock[0].aim();
            for (k, r) in flock.iter_mut().enumerate() {
                let lead = r.b.leader.map(|_| aim);
                let was = r.alt > 0.0;
                step(r, lead, 1.0 / 30.0, &|_, _| true, &|_, _, _, _| true);
                flew[k] |= r.alt > 0.0;
                if was && r.alt == 0.0 && landed[k].is_none() {
                    landed[k] = Some((r.at, r.doing));
                }
            }
            let first = &flock[0];
            if first.alt > 0.5 * HEIGHT * length {
                // high over the land: each behind it, on its own side, at its height (as it was at
                // the frame's start, a frame's climb behind it)
                let fore = Vec2::from_angle(first.heading);
                let near = flock[1..].iter().all(|r| {
                    let off = r.at - first.at;
                    let side = off.dot(fore.perp()).signum();
                    off.dot(fore) < -0.5 * length && side == if r.rank % 2 == 1 { -1.0 } else { 1.0 } && (r.alt - first.alt).abs() < 0.15 * length
                });
                in_v += usize::from(near);
            }
        }
        assert!(in_v > 30 * 5, "in their V only {in_v} frames");
        assert!(flew.iter().all(|&f| f), "{flew:?}");
        let (first, _) = landed[0].expect("the first came down");
        assert!(first.distance(to) < 0.11 * length);
        for (r, down) in flock.iter().zip(landed).skip(1) {
            let (at, doing) = down.expect("each came down");
            assert!(at.distance(first + r.b.offset) < 0.2 * length && matches!(doing, Doing::Grazing | Doing::Looking), "rank {} came down at {:?}, {doing:?}", r.rank, at - first);
        }
    }

    /// Over ten minutes a crane flies off now and then, as far as it may from where it was set
    /// down; a roe deer never leaves the ground, nor a goose that keeps with another.
    #[test]
    fn only_the_birds_that_fly_take_off_now_and_then() {
        let (mut crane, mut deer) = (walker(Form::Crane), walker(Form::RoeDeer));
        let mut goose = walker(Form::Greylag);
        goose.b.leader = Some(0);
        let length = crane.length();
        let mut flights = 0;
        for _ in 0..(30 * 600) {
            let was = crane.alt > 0.0;
            for r in [&mut crane, &mut deer, &mut goose] {
                let lead = r.b.leader.map(|_| Aim { to: Vec2::ZERO, off: false, flight: None });
                step(r, lead, 1.0 / 30.0, &|_, _| true, &|_, _, _, _| true);
            }
            flights += usize::from(!was && crane.alt > 0.0);
            assert!(crane.at.length() < (FLIGHT_RANGE + 0.1) * length);
            assert!(deer.alt == 0.0 && goose.alt == 0.0);
        }
        assert!((2..30).contains(&flights), "the crane flew off {flights} times");
    }
}
