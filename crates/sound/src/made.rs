//! Every sound that is put together by rules, by its name.
//!
//! Each stands in [`ALL`] with the pitches where most of it has to lie and why, so that a
//! slip can be found without hearing it: `iso-run sounds` holds every one against that.
//! How each is made is told beside it, with the physics it is taken from.

mod birds;
mod creatures;
mod panels;
mod signals;
mod strokes;
mod towns;
mod weather;
mod works;

use crate::bed::{BED_LOUD, Bed, Ground, Strewn, Thin, Wave};
use crate::judge;
use crate::tape::Tape;
use base::{Chance, key_of};
use std::sync::Arc;

/// Samples a second. A sound is kept as finely as it has something to say: the dull ones
/// have nothing above eight thousand hertz.
pub(crate) const LOW: f32 = 16_000.0;
pub(crate) const MID: f32 = 24_000.0;
pub(crate) const HIGH: f32 = 32_000.0;

/// As loud as single sounds and those of the panels are made, in LUFS over their loudest
/// four tenths of a second.
pub const EVENT_LOUD: f32 = -18.0;
pub const PANEL_LOUD: f32 = -22.0;
/// No made sound swings further than this.
pub const HIGHEST: f32 = 0.85;

/// A sound that has been made.
#[derive(Clone)]
pub enum Made { Bed(Arc<Bed>), Short(Arc<Vec<Wave>>) }

impl Made {
    pub fn bytes(&self) -> usize {
        match self { Made::Bed(bed) => bed.bytes(), Made::Short(takes) => takes.iter().map(Wave::bytes).sum() }
    }
}

pub struct Recipe {
    pub name: &'static str,
    /// Between which pitches nine tenths of its strength should lie, hertz.
    pub lies: [f32; 2],
    /// How one knows that.
    pub why: &'static str,
    make: fn(Chance) -> Made,
}

const fn bed(name: &'static str, lies: [f32; 2], make: fn(Chance) -> Made, why: &'static str) -> Recipe { Recipe { name, lies, why, make } }
use self::bed as short;

pub static ALL: [Recipe; 56] = [
    // Nature
    bed("nature/wind", [40.0, 1000.0], weather::wind, "what blows past an edge is mostly below 1,000 Hz and moves up with each gust"),
    bed("nature/wind_in_trees", [150.0, 7000.0], weather::leaves, "leaves that touch give 2 to 5 kHz, the crowns a sough below 1,000 Hz"),
    bed("nature/rain", [300.0, 10000.0], weather::rain, "drops on leaves and ground, broad, most of it at 1 to 6 kHz"),
    bed("nature/sea", [40.0, 3500.0], weather::sea, "a breaker is a boom below 300 Hz and a hiss that rises to some kHz"),
    bed("nature/river", [250.0, 3500.0], weather::river, "bubbles of 1 to 8 mm ring at 400 to 3,000 Hz (Minnaert)"),
    bed("nature/crickets", [3800.0, 11000.0], weather::crickets, "a field cricket's file rings at 4.5 to 5 kHz, grasshoppers rasp above 7"),
    bed("nature/birds_in_spring", [400.0, 7500.0], birds::spring, "cuckoo 550 to 700 Hz, blackbird 1.6 to 3 kHz, tits and chaffinch 3 to 7"),
    bed("nature/birds_in_summer", [400.0, 8000.0], birds::summer, "wood pigeon 450 to 520 Hz, swallow and yellowhammer 3 to 7 kHz"),
    bed("nature/birds_over_fields", [1400.0, 7500.0], birds::fields, "a skylark's song lies at 2 to 6 kHz, a quail's at 1.5 to 2"),
    bed("nature/birds_in_winter", [700.0, 8000.0], birds::winter, "robin 2.5 to 7 kHz, rooks 700 to 2,000 Hz"),
    bed("nature/birds_in_the_warm", [450.0, 7500.0], birds::warm, "doves 600 Hz, barbet 800 to 1,000, bulbul 1.5 to 3 kHz, cicadas 4 to 6"),
    bed("nature/farmyard", [100.0, 3500.0], creatures::farmyard, "cow 90 to 160 Hz with its overtones, sheep to 2 kHz, hens and cock 500 to 3,500"),
    // Towns
    bed("town/voices_and_hooves", [120.0, 2500.0], towns::voices_and_hooves, "speech lies at 100 to 3,000 Hz, and from across a square little is left above 2,000"),
    bed("town/wheels_on_stone", [90.0, 3000.0], towns::wheels_on_stone, "iron tyres on setts shake the cart at 90 to 400 Hz and ring up to 2,500"),
    bed("town/trams_and_motors", [60.0, 2500.0], towns::trams_and_motors, "early engines fire 20 to 60 times a second, a tram's gears sing at 300 to 900 Hz"),
    bed("town/traffic", [50.0, 2000.0], towns::traffic, "tyres on a road are loudest at 700 to 1,100 Hz, engines at 50 to 200"),
    bed("town/quiet_traffic", [80.0, 2500.0], towns::quiet_traffic, "tyres alone, 700 to 1,100 Hz, and people again"),
    bed("town/harbour", [100.0, 4500.0], towns::harbour, "water slaps at 200 to 900 Hz, timber creaks at 200 to 1,000, tackle rings at 2 to 4 kHz"),
    bed("town/railway", [50.0, 4000.0], towns::railway, "wagons roll below 300 Hz, buffers clank at 300 to 2,500, steam hisses above"),
    bed("town/railway_later", [50.0, 3500.0], towns::railway_later, "wagons roll below 300 Hz, a diesel fires 30 to 60 times a second"),
    bed("town/building", [120.0, 5000.0], towns::building, "timber thuds at 150 to 500 Hz, nails and saws at 1 to 5 kHz"),
    bed("town/smoke_and_steam", [50.0, 2500.0], works::engine, "an exhaust beat is noise at 80 to 900 Hz, twice a turn"),
    // Works
    bed("works/any", [70.0, 4000.0], works::any, "bench work: taps, files and knocks over a low hum of shafts"),
    bed("works/food", [60.0, 2500.0], works::food, "millstones rumble at 60 to 500 Hz, the damsel taps the shoe at 400 to 1,500"),
    bed("works/metal", [70.0, 5000.0], works::metal, "a hearth roars below 500 Hz, an anvil rings at 1 to 5 kHz"),
    bed("works/cloth", [120.0, 4000.0], works::cloth, "a picker strikes the shuttle at 400 to 2,500 Hz, three times a second for each loom"),
    bed("works/wood", [150.0, 5000.0], works::wood, "teeth in timber: noise at 800 to 5,000 Hz, a blade's whine at 600 to 900"),
    bed("works/stone", [70.0, 6000.0], works::stone, "a crusher growls below 300 Hz, chisels ring at 1.8 to 5 kHz"),
    bed("works/chemical", [80.0, 4500.0], works::chemical, "bubbles of 5 to 20 mm ring at 160 to 650 Hz, a valve hisses above 1,500"),
    bed("works/fuel", [50.0, 3000.0], works::fuel, "a row of ovens roars below 500 Hz, coal rattles at 500 to 2,500"),
    bed("works/machine", [80.0, 4500.0], works::machine, "motors hum at 100 Hz and its overtones, files and drills at 1 to 4 kHz"),
    bed("works/vehicle", [80.0, 5000.0], works::vehicle, "plates that are riveted ring at 300 to 3,500 Hz"),
    bed("works/message", [120.0, 5000.0], works::message, "clean air at 200 to 900 Hz, tweezers and small screws at 1.7 to 4.3 kHz"),
    bed("works/press", [90.0, 4500.0], works::press, "a press thuds below 300 Hz, and type and grippers click at 1 to 4 kHz"),
    bed("works/mine", [50.0, 3000.0], works::mine, "pumps and tubs below 400 Hz, picks at 500 to 2,500, all of it in a long echo"),
    bed("works/motors", [80.0, 1500.0], works::motors, "coils hum at twice the current's 50 beats: 100, 200, 300 Hz; fans above"),
    // Single sounds
    short("events/hammer", [150.0, 5500.0], strokes::hammer, "timber thuds at 180 to 450 Hz, a nail rings higher the deeper it sits, 1.4 to 4 kHz"),
    short("events/saw", [300.0, 6000.0], strokes::saw, "noise at 900 to 5,000 Hz, torn 150 to 250 times a second by the teeth"),
    short("events/scaffold_down", [150.0, 2500.0], strokes::scaffold, "poles are free bars: 1, 2.76 and 5.40 times their lowest note"),
    short("events/hooves", [350.0, 3000.0], strokes::hooves, "the hollow under a hoof: 450 to 1,200 Hz, short"),
    short("events/wheels_on_rails", [50.0, 2500.0], strokes::rails, "each joint: a thud at 60 to 200 Hz and a ring of the rail at 700 to 2,000"),
    short("events/quarry_blast", [25.0, 600.0], strokes::blast, "a boom at 30 to 120 Hz that comes back from the hills duller"),
    short("events/train_starting", [70.0, 2500.0], signals::puffing, "each exhaust is noise at 100 to 1,000 Hz, four to a turn of the wheels"),
    short("events/whistle", [500.0, 4000.0], signals::whistle, "three stopped pipes of 11 to 16 cm sound at 523, 659 and 784 Hz and at three and five times that"),
    short("events/train_horn", [280.0, 3000.0], signals::train_horn, "two reeds, 370 and 311 Hz, rich up to 3 kHz"),
    short("events/ship_horn", [90.0, 1200.0], signals::ship_horn, "a large ship's horn lies between 70 and 200 Hz"),
    short("events/ship_bell", [450.0, 6000.0], signals::ship_bell, "a bell of 25 cm strikes at some 1,000 Hz and hums an octave lower"),
    short("events/hooter", [200.0, 2500.0], signals::hooter, "steam through a bell of 25 cm: some 300 Hz, rising as it warms"),
    short("events/bell_of_the_year", [200.0, 3500.0], signals::town_bell, "a tuned bell: 0.5, 1, 1.2, 1.5 and 2 times its strike note"),
    short("events/gulls", [600.0, 5000.0], creatures::gulls, "a herring gull calls at 700 to 1,500 Hz with strong overtones to 5 kHz"),
    short("events/dog", [300.0, 3500.0], creatures::dog, "a bark is torn and lies at 400 to 700 Hz, its throat at 1 to 2 kHz"),
    // Panels
    short("screens/click", [600.0, 5000.0], panels::click, "a small block of hard wood"),
    short("screens/open", [350.0, 3000.0], panels::open, "two tongues of a thumb piano, upward"),
    short("screens/close", [350.0, 3000.0], panels::close, "the same two, downward"),
    short("screens/good_news", [500.0, 5000.0], panels::good_news, "C, E, G and C on small bars"),
    short("screens/bad_news", [180.0, 1500.0], panels::bad_news, "E flat and C on low wood"),
];

pub fn recipe(name: &str) -> Option<&'static Recipe> { ALL.iter().find(|r| r.name == name) }

/// Makes a sound. The same every time and on every start.
pub fn make(name: &str) -> Option<Made> { recipe(name).map(|r| (r.make)(crate::lots().who(key_of(name)))) }

// -------------------------------------------------------------------- how takes are kept

/// Brings a tape to a loudness, holds it under the highest swing, and lets nothing begin or
/// end with a jump. The few tops of a hard blow are rounded rather than all of it being
/// made quieter.
///
/// `how_loud` measures it: one way for what goes on, another for what is over at once.
/// `floor` is the lowest pitch that is kept. A toy has no deep notes, and most computers have
/// a loudspeaker of the size of a coin, which would only rattle with them.
pub(crate) fn settled(tape: Tape, loud: f32, floor: f32, how_loud: fn(&[f32], f32) -> f32) -> Tape {
    let tape = tape.high(floor);
    let is = how_loud(&tape.s, tape.rate);
    let tape = tape.times(10f32.powf((loud - is) / 20.0));
    let over = tape.peak() / HIGHEST;
    if over <= 1.0 { return tape; }
    // As much as two and a half times too high is rounded off, and what is more than that is
    // made quieter.
    let much = over.min(2.5);
    let tape = tape.times(much / over).driven(1.0).to_peak(HIGHEST);
    // What was quiet has come up with it, so it is measured again.
    let is = how_loud(&tape.s, tape.rate);
    if is > loud { tape.times(10f32.powf((loud - is) / 20.0)) } else { tape }
}

/// The lowest pitch of what is strewn over a bed, hertz. Single sounds may go a little deeper.
const FLOOR: f32 = 75.0;
/// And of what a bed lies on. Six or eight beds sound at once, and what each has at the foot
/// would run into one rumble that hides what is on top.
const GROUND_FLOOR: f32 = 130.0;

/// One that begins and ends by itself.
fn single(tape: Tape, loud: f32, floor: f32) -> Tape { settled(tape, loud, floor, judge::loudest).faded(0.0004, 0.006) }

pub(crate) fn short_of(luck: Chance, takes: i64, loud: f32, make: impl Fn(Chance) -> Tape) -> Made {
    Made::Short(Arc::new((0..takes).map(|n| Wave::of(&single(make(luck.why("take").nth(n)), loud, FLOOR * 0.6))).collect()))
}

/// What a bed lies on. The takes must be long enough to grow into each other, and what
/// keeps time has to hold a whole number of beats beside that ([`GROWS`]).
pub(crate) fn ground(luck: Chance, name: &str, takes: i64, loud: f32, wide: f32, make: impl Fn(Chance) -> Tape) -> Ground {
    let takes = (0..takes).map(|n| Thin::of(&settled(make(luck.why(name).nth(n)), BED_LOUD, GROUND_FLOOR, judge::loudness))).collect();
    Ground { takes, loud, wide, alike: false, sways: None }
}

/// How often and how loud the single sounds of a bed come.
#[derive(Clone, Copy)]
pub(crate) struct Comes { pub takes: i64, pub many: usize, pub every: f32, pub loud: [f32; 2], pub differ: f32 }

pub(crate) fn strewn(luck: Chance, name: &str, c: Comes, make: impl Fn(Chance) -> Tape) -> Strewn {
    let takes = (0..c.takes).map(|n| Thin::of(&single(make(luck.why(name).nth(n)), BED_LOUD, FLOOR))).collect();
    Strewn { takes, many: c.many, every: c.every, loud: c.loud, differ: c.differ }
}

pub(crate) fn laid(luck: Chance, grounds: Vec<Ground>, strewn: Vec<Strewn>) -> Made { Made::Bed(Arc::new(Bed::of(luck, grounds, strewn))) }
