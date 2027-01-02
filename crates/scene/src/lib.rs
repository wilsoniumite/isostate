//! From what the economy holds to what stands where in the picture (design page 16).
//!
//! Knows: how a street fills with its houses, how a works is laid out along the way its
//! goods take, where hedges run and what month the fields are in.
//! Does not know: why any of it is there; the graphics card.
//! Promises: a day of a history looks the same however one came to it, because
//! everything is worked out from the [`Sight`] and the keys of things, never from what
//! was drawn before. Nothing stands in a road, a river or the air. Nothing is drawn that
//! the economy does not hold.
//!
//! Work is done in patches, on threads of its own. Patches are only a way to load the
//! picture; their edges cut nothing and cannot be seen.
//!
//! # Which way is up
//!
//! The region's sheet is metres east and north of its middle. A patch is drawn in metres
//! from its own [`Patch::from`]: x east, y up, z south. All heights are as tall as life. The
//! drawing makes them taller, everything by the same number of times ([`Stage::hills`]):
//! the ground, and the height at which a thing stands, but never the thing itself.
//!
//! An angle on the ground is 0 toward the east and grows toward the north, as for a
//! [`Spot`]. [`Placed::turn`] is such an angle: a piece turned by the angle of a street has
//! its long side, x, along the street. It is what glam calls a rotation about y.
//!
//! # What stands, and what the year makes of it
//!
//! Most of the work on a patch is finding where everything goes: which field, which tree, which house. So a patch is
//! *laid* when something in it has moved, and knows nothing of the calendar. All else is told for the whole land at once
//! ([`Stage::season`]), and the drawing goes evenly from one to the next:
//!
//! | | |
//! |---|---|
//! | snow, drought, ice, leaves, blossom | one map of the region ([`season::Airs`]), which every dot of the picture looks up |
//! | what stands on a field, and how high | for each patch a short list, which its ground points into ([`Worn`]) |
//! | hands at work, stooks, beasts, boats | a patch of their own over that of the land ([`Stage::doings`]) |

pub mod ball;
mod fields;
mod ground;
mod heard;
mod inner;
mod labels;
pub mod layer;
mod pick;
pub mod season;
mod slice;
mod stage;
mod things;
mod water;
mod wild;
mod woods;

pub use ball::Ball;
pub use drawn::pictures;
pub use layer::*;
pub use season::{Airs, Grain, Season};
pub use things::GIVENS;

use base::*;
use board::Thing;
use kit::{Detail, Ink, Kit, Piece};
use record::Sight;
use std::sync::{Arc, OnceLock};

/// How many times as large as life houses, trees, animals, people and vehicles are drawn
/// beside the land, so that a town can be read from above (design page 16, "What is
/// exaggerated"). One number, so that among themselves they are true.
///
/// From so high that one house can no longer be told from the next, what people have built is
/// drawn fewer and larger still, as the woods are, and always inside the outline that the town has
/// (`things::afar`). Only the picture knows of it: what is drawn answers a click as the thing it
/// stands for.
pub const LARGER: f32 = 2.5;

/// How many times too tall the land is drawn as long as nobody asked for anything else. What stands on it is not, and has to reckon with that
/// where it reaches from one height of the land to another.
pub const HILLS: f32 = 1.6;

/// How many times as wide as life roads and rivers are drawn. A bridge spans the river as
/// it is drawn.
pub const WIDER: f32 = 2.0;

/// Where the player looks from. Metres on the region's sheet; `far` is the distance from
/// the eye to the point looked at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub at: [f64; 2],
    pub far: f64,
    /// Turned from north, and tipped down from level, in radians. Turning goes with the
    /// clock: a quarter turn looks east.
    pub turn: f32,
    pub tip: f32,
    /// Width over height of the window.
    pub shape: f32,
}

impl Eye {
    /// How much of the height of the window the eye takes in, in radians. Whoever draws, and
    /// whoever reckons what is under the pointer, goes by this one number.
    pub const FIELD: f32 = 0.6;
}

/// The day and season to draw. The season can be held still while the years go on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct When {
    pub day: Day,
    /// Share of the year gone, 0 to 1: nought is the first of January.
    pub season: f32,
    /// The same for the crops. It is another where the years go by too fast for anybody to follow the work in the
    /// fields: these stand in early summer then, while snow and leaves still come and go.
    pub fields: f32,
    /// The season is held still or is another than the day's, though it may fall upon it: then the land wears what a usual year has at
    /// that time and not what it has today.
    pub held: bool,
    /// The hour of the day the light is of, 0 to 24. None is the light of an afternoon, as it
    /// is as long as nobody asks for another: a day is too short to be seen at the speed of the
    /// calendar (design page 16).
    pub hour: Option<f32>,
}

/// Everything standing in one patch.
pub struct Patch {
    pub key: PatchKey,
    /// Metres; what is in the patch is measured from here. Its north-west corner.
    pub from: [f64; 2],
    pub ground: GroundMesh,
    pub water: GroundMesh,
    pub placed: Vec<Placed>,
    pub movers: Vec<Mover>,
    pub smoke: Vec<Smoke>,
    /// Metres a side, and the lowest and highest ground in it: to leave out what is not
    /// in view.
    pub wide_m: f32,
    pub tall_m: [f32; 2],
}

/// What part of the ground wears just now: a field, or a river that may be dry or under ice. How high it stands, in
/// metres as drawn on hills of the usual height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Worn { pub ink: GroundInk, pub high: f32 }

/// A square of the ground, and the patch that is seen in it: all of that patch, or, where a finer one is not
/// ready yet, a part of a larger one. Such a square is never smaller than an eighth of the side of its patch,
/// and it begins at one of them.
#[derive(Clone)]
pub struct Part {
    pub patch: Arc<Patch>,
    /// Its north-west corner, like [`Patch::from`], and metres a side.
    pub from: [f64; 2],
    pub wide_m: f64,
}

impl Part {
    /// All of a patch.
    pub fn whole(patch: &Arc<Patch>) -> Part { Part { patch: patch.clone(), from: patch.from, wide_m: patch.wide_m as f64 } }
    /// Does a spot lie in it? Metres east and north on the region's sheet.
    pub fn holds(&self, at: [f64; 2]) -> bool { (0.0..self.wide_m).contains(&(at[0] - self.from[0])) && (0.0..self.wide_m).contains(&(self.from[1] - at[1])) }
}

/// A patch covers `512 m * 2^size` each way, from `x` and `y` times that, east and north.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PatchKey { pub x: i32, pub y: i32, pub detail: Detail, pub size: u8 }

/// Ground, with an ink at each corner of its triangles. `tract` tells the map views
/// which figure colours it. The corners of a triangle turn left as seen from outside.
#[derive(Clone, Debug, Default)]
pub struct GroundMesh {
    pub points: Vec<[f32; 3]>,
    pub faces: Vec<[f32; 3]>,
    pub inks: Vec<GroundInk>,
    /// Of a patch of the land, in the place of the inks: the number of an ink, or where that goes by the calendar
    /// [`GroundMesh::WORN`] and the place in the list of what the patch wears ([`Stage::worn`]). With
    /// [`GroundMesh::LIFTED`] the point stands as high over the ground as that is.
    pub wears: Vec<u16>,
    /// By point; `u32::MAX` where no tract lies.
    pub tract: Vec<u32>,
    /// By point, what an ink alone does not say; empty where there is nothing more to say.
    /// Of land seen from so far that no wood has an edge, how much of it is wood ([`GroundMesh::WOODED`]), and its shade.
    /// Of a field: which way its rows run, from east round to west in 255 steps, and its own
    /// shade among its neighbours, 1 to 255 (nought is no field). Of the foot of a hedge one more than the number of
    /// the ink beside it, in which it is lost from afar, and nought. Of water: how deep it is, by
    /// [`GroundMesh::deep`]; of the sea or a lake how far off its shore is as well, by
    /// [`GroundMesh::off_shore`]; and of a river how far it has become the sea or the lake that it
    /// runs into, by [`GroundMesh::joins`].
    pub tone: Vec<[u8; 2]>,
    pub corners: Vec<u32>,
}

impl GroundMesh {
    pub const WORN: u16 = 64;
    pub const LIFTED: u16 = 1 << 15;
    /// The first number of the tone of the point is which share of the land there is wood, in 255ths: it lies where [`season::Grain`] is
    /// less than that.
    pub const WOODED: u16 = 1 << 14;
    /// The tone of water so many metres deep: fine steps in the shallows, where one sees them.
    /// It lies far from any shore.
    pub fn deep(m: f64) -> [u8; 2] { [((m.max(0.0) / 40.0).sqrt().min(1.0) * 255.0) as u8, 255] }
    /// The same of the sea or a lake, so many metres off its shore: there the rim of foam lies, as wide
    /// everywhere. Told from how the depth falls it had teeth, for each triangle fell in its own way.
    pub fn off_shore(m: f64, off_m: f64) -> [u8; 2] { [GroundMesh::deep(m)[0], off_m.clamp(0.0, 255.0).round() as u8] }
    /// The same of a river near its mouth: which share of it, 0 to 1, is sea or lake already.
    pub fn joins(m: f64, share: f64, lake: bool) -> [u8; 2] {
        let n = (share.clamp(0.0, 1.0) * 127.0) as u8;
        [GroundMesh::deep(m)[0], if lake { 128 + n } else { n }]
    }
}

/// What ground is made of. What it looks like in a month, under snow or in a drought is
/// decided when it is drawn. The seven rocks are families of the facts' own by colour:
/// 1 pale and speckled (granite, gneiss), 2 dark (basalt), 3 grey and muddy (schist,
/// shale), 4 blue-grey (slate), 5 white (limestone, chalk, marble), 6 yellow (sandstone and
/// what is loose), 7 red. The ores and the coal are those on the face of a cut. Masonry is
/// what walls, quays and footings are laid of, and spoil is a tip that has grown over.
///
/// `Shallow` is the sea round the land that was cut out, of which nobody knows the weather.
///
/// New ones go at the end: the drawing knows water, ice and what it blends from afar by their numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum GroundInk {
    #[default] Grass, DryGrass, Heath, ForestFloor, Tundra, Sand, RedEarth, Mud, Scree, Salt, Ploughed, Sown, Green, Ripe, Stubble, Meadow, Garden, Yard, Paving,
    Dirt, Gravel, Tar, Ballast, Rock1, Rock2, Rock3, Rock4, Rock5, Rock6, Rock7, Beach, SeaBed, Shallow, Deep, River, Lake, Ice,
    HedgeFoot, Masonry, Concrete, Spoil, Coal, OreRust, OreGold, OreGreen, OreGrey, Marsh,
    /// A town from so high up that no house can be told from the next.
    Roofs,
    /// Streets, yards and all else between the roofs of a town, seen from afar; and a wood seen from
    /// so high that no ground shows between its trees: the drawing itself turns the floor of a wood into it.
    Town, Woods,
    /// The gardens and greens of a town, seen from so high that yards and paths lie in one colour with them.
    TownGreen,
    /// A field in more of its weeks. Fresh behind the plough; at rest, with weeds that sheep graze;
    /// the first blades of corn; corn that begins to turn; potatoes and turnips; flax in flower;
    /// clover; rice under water; cotton when it is ripe. Hay before it is mown, in rows, and the
    /// meadow after it.
    Furrow, Fallow, Blades, Turning, Roots, Bloom, Clover, Paddy, Cotton, HayGrass, Swath, Mown,
    /// Ice that has lain for ages and flows down its valley.
    Glacier,
}

/// How hard it rains in the picture of a month with so many millimetres, 0 to 1. Below 25 it is fair whenever one looks;
/// at 175 it is as wet as a picture gets. In the cold it comes down as snow.
pub fn falls(rain_mm: f32) -> f32 { ((rain_mm - 25.0) / 150.0).clamp(0.0, 1.0) }

/// One piece standing somewhere.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    /// A row of the [`Stage::pieces`].
    pub piece: u32,
    pub at: [f32; 3],
    pub turn: f32,
    pub size: [f32; 3],
    pub of: Thing,
    /// 0 to 1: how far a thing has risen, or fallen in.
    pub risen: f32,
    /// What its rooms are lit with after dark, if it has any.
    pub lit: Lit,
    /// How many metres it goes up in one, as tall as life: wires toward their front, which follow a line up a
    /// valley, a bridge along itself and a fence toward its right-hand end. Masts, piers and posts stand upright for all that.
    /// Nought for nearly everything, which stands upright on any slope.
    pub climbs: f32,
}

/// What people have to see by where a thing stands. A town that has only candles is dark at
/// night, and one with electric light is seen from the hills.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Lit { #[default] Candles, Oil, Gas, Electric }

/// Something that goes along a line for ever: a cart, a train, a grazing herd. Where it
/// is follows from the seconds that have passed, so nothing jumps when a month turns.
#[derive(Clone, Debug)]
pub struct Mover {
    pub pieces: Vec<u32>,
    pub line: Arc<Vec<[f32; 3]>>,
    pub metres_a_second: f32,
    /// Where on the line it starts, 0 to 1, and whether it turns round at the end: then 1 to 2 is its way back.
    pub begins: f32,
    pub back: bool,
    /// Where its line begins and where it ends: has the way an end there, so that nobody else comes from there or goes on?
    /// Then it grows out of nothing over half its own length, and is gone in the same way, and does not vanish as it stands.
    pub fades: [bool; 2],
    /// How many times as large as from near by: a train seen from afar stands for several.
    pub larger: f32,
    /// What it is on its way back, where that is something else: a wagon that went out loaded comes
    /// home empty. As many as `pieces`, or none.
    pub home: Vec<u32>,
    /// How much dust it raises, 0 to 1: a cart on a dirt road in a dry month.
    pub dust: f32,
    pub of: Thing,
}

#[derive(Clone, Copy, Debug)]
/// `larger` is how many times as large as from near by: seen from afar one chimney stands for several.
/// Of [`Ink::Dust`] it is no smoke but what is raised at a dig: it stays low, and there is none in the wet.
pub struct Smoke { pub at: [f32; 3], pub ink: Ink, pub much: f32, pub larger: f32 }

/// A name on the map. `at` is metres east and north on the region's sheet, and up, as tall
/// as life. The heaviest come first.
#[derive(Clone, Debug)]
pub struct Label {
    pub at: [f64; 3],
    pub text: String,
    pub of: Thing,
    pub weight: f32,
    pub under: Option<String>,
    /// A river, a range, a bay: written on the land itself, and not on paper over it.
    pub lie: Option<land::name::LieKind>,
}

/// Keeps the patches round the eye and makes new ones as things change.
pub struct Stage {
    pub(crate) kit: Arc<dyn Kit>,
    pub(crate) pieces: Vec<Piece>,
    pub(crate) patches: Vec<Arc<Patch>>,
    pub(crate) parts: Vec<Part>,
    pub(crate) under: Vec<Arc<Patch>>,
    pub(crate) doings: Vec<Part>,
    pub(crate) season: Arc<Season>,
    pub(crate) fields: (u64, f32),
    pub(crate) inside: stage::Inside,
}

impl Stage {
    pub fn new(kit: Arc<dyn Kit>) -> Stage {
        Stage { kit, pieces: Vec::new(), patches: Vec::new(), parts: Vec::new(), under: Vec::new(), doings: Vec::new(), season: Arc::new(Season::even(0.0, 0.5)), fields: (0, 0.0), inside: stage::Inside::new() }
    }
    /// A stage with the kit the game comes with, for whoever knows nothing of kits. All of
    /// them share one, so that a shape that lies on the card for one serves the next.
    pub fn usual() -> Stage {
        static KIT: OnceLock<Arc<dyn Kit>> = OnceLock::new();
        Stage::new(KIT.get_or_init(|| Arc::new(drawn::Drawn)).clone())
    }
    /// A stage on which just these patches stand, for sheets that show pieces and no land.
    pub fn showing(kit: Arc<dyn Kit>, pieces: Vec<Piece>, patches: Vec<Arc<Patch>>, season: Season) -> Stage { Stage { pieces, season: Arc::new(season), parts: patches.iter().map(Part::whole).collect(), patches, ..Stage::new(kit) } }
    /// How many times too tall the land is drawn. What is under the pointer and which names
    /// hide each other depend on it, so tell it whenever the player changes it.
    pub fn hills(&mut self, times: f32) { self.inside.hills = times.clamp(0.1, 20.0); }
    /// Is the land cut open across the spot looked at ([`slice`])? What lies before the cut is then taken away: it has no
    /// names, and no eye stands within a hill there. Tell it whenever that changes.
    pub fn cut_open(&mut self, is: bool) { self.inside.cut = is; }
    /// Where the eye is on its way to, if it is on its way: say it before each [`Stage::look`], and what is
    /// wanted there is made first.
    pub fn heads_for(&mut self, eye: &Eye) { self.inside.goal = Some(*eye); }
    /// Call for every picture. Starts what has to be made on other threads, takes in what
    /// has become ready, and never waits. Only patches in which something changed are
    /// made again. True if anything new is to be drawn.
    pub fn look(&mut self, sight: &Arc<Sight>, eye: &Eye, when: When) -> bool { stage::look(self, sight, eye, when) }
    /// The height from which the eye is reckoned, in metres as tall as life: the surface at the point it looks at, be
    /// it land or water. The ground goes up and down under an eye that moves, and it follows softly: with every wall
    /// of a valley and every cliff the whole picture leaped. But never so softly that the eye would be within a hill on
    /// its way. For whoever reckons where something is on the window.
    pub fn stands_on(&self, sight: &Sight, eye: &Eye) -> f64 { pick::looked_at_m(&sight.land, eye.at) + self.inside.stands.lag() }
    /// The same for the eye of the last [`Stage::look`].
    pub fn stands_at(&self) -> f64 { self.inside.stands.at() }
    /// How steeply the eye has to look down at the least where it comes to rest, in radians, so as not to stand within a hill.
    pub fn least_tip(&self, sight: &Sight, eye: &Eye) -> f32 { if self.inside.cut { 0.0 } else { pick::least_tip(&sight.land, eye, self.inside.hills as f64) } }
    /// Waits until everything in view stands. For pictures taken by command.
    pub fn finish(&mut self) { stage::finish(self) }
    /// Patches still being made, for whoever tells the player what is going on.
    pub fn waiting(&self) -> usize { stage::waiting(self) }
    /// Is there a newer day than the one that is drawn, which comes as soon as that one is whole?
    pub fn holds_back(&self) -> bool { stage::holds_back(self) }
    /// Is there land by now, however coarse, wherever the eye looks?
    pub fn has_land(&self) -> bool { stage::has_land(self) }
    /// Patches that could not be laid because of a fault in this program: where they belong there is a hole in the land. For
    /// pictures and checks that are taken by command.
    pub fn given_up(&self) -> usize { stage::given_up(self) }
    /// All patches of which anything is seen, each once.
    pub fn patches(&self) -> &[Arc<Patch>] { &self.patches }
    /// Which of them is seen where. No two of these squares lie over one another.
    pub fn parts(&self) -> &[Part] { &self.parts }
    /// The largest patches of all, of wherever something finer is still being made. [`Stage::parts`] says nothing
    /// of a spot for which there is nothing yet, or only what is too coarse to be told by an eighth, as long as it is
    /// out of view. An eye that turns there sees these until something better lies ready, and never a hole.
    pub fn under(&self) -> &[Arc<Patch>] { &self.under }
    /// All patches of which anything is seen, the land and what goes on upon it, for whoever looks for a thing.
    pub fn with_doings(&self) -> impl Iterator<Item = &Arc<Patch>> { self.patches.iter().chain(self.doings.iter().map(|d| &d.patch)) }
    /// What goes on upon the land in this week and is gone in another, in patches without ground: hands at work, stooks, beasts
    /// at grass, boats. They come and go by themselves and never make the land anew.
    pub fn doings(&self) -> &[Part] { &self.doings }
    /// The weather of the whole land, and how long it takes to come to that from the last.
    pub fn season(&self) -> &Arc<Season> { &self.season }
    /// A number that is another when what is worn in the fields is, and how many seconds it takes to come to that.
    pub fn fields(&self) -> (u64, f32) { self.fields }
    /// What the fields and rivers of a patch wear. None if nobody knows the patch any more.
    pub fn worn(&self, patch: &Patch) -> Option<&Arc<Vec<Worn>>> { stage::worn(self, patch) }
    /// Every piece in use. A row never changes, and new ones are added at the end.
    pub fn pieces(&self) -> &[Piece] { &self.pieces }
    pub fn kit(&self) -> &Arc<dyn Kit> { &self.kit }
    pub fn labels(&self, sight: &Sight, eye: &Eye) -> Vec<Label> { labels::labels(self, sight, eye) }
    /// What a click hits: the thing itself, before the ground it stands on. `screen` runs
    /// from 0 to 1, from the left of the window to its right and from its top to its foot.
    pub fn pick(&self, sight: &Sight, eye: &Eye, screen: [f32; 2]) -> Option<(Thing, Spot)> { pick::pick(self, sight, eye, screen) }
    /// How much of what is in view, for the sounds.
    pub fn heard(&self, sight: &Sight, eye: &Eye) -> Heard { heard::heard(self, sight, eye) }
}

/// The outline of a thing that is ground or a line and no piece: a yard, a road, a river, a
/// lake, a town. The drawing puts a line round chosen pieces by itself; for these, lay the
/// outline over the land as [`Layer::Borders`]. Empty for whatever lies nowhere, and for a
/// tract, whose edge nobody is to see.
pub fn outline(sight: &Sight, of: Thing) -> Vec<Ring> { pick::outline(sight, of) }
/// The works that answers for a yard, if it is one of a works.
pub fn works_of(sight: &Sight, yard: SiteId) -> Option<WorksId> { pick::works_of(sight, yard) }

/// Shares of the view, 0 to 1, and events near enough to hear.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    /// 0 down in the street, 1 with the whole region in view.
    pub height: f32,
    pub woods: f32, pub fields: f32, pub town: f32, pub sea: f32, pub river: f32, pub rain: f32, pub wind: f32,
    /// What the works in view make, and how loud each trade is.
    pub works: Vec<(GoodId, f32)>,
    pub trains: f32, pub harbour: f32, pub building: f32, pub year: i32,
    /// Share of it that has no winter: other birds live there.
    pub warm: f32,
    /// Share of the year gone as the north has it: south of the equator it is turned round by
    /// half a year, so that spring is spring.
    pub season: f32,
}

/// The face of a cut through the land (design page 19).
///
/// Points are metres from the first end, x east, y up and z south, like those of a patch
/// that begins there. The drawing stretches these heights like all others, so a depth on the
/// face is `times` and the hills together too large.
pub struct SliceFace {
    /// The two ends of the cut, metres.
    pub ends: [[f64; 2]; 2],
    pub ground: GroundMesh,
    /// Names of layers and ores, and where they stand. The text of a layer or an ore is its
    /// key in the words files, `rock.granite`, and what stands under it is ready to read.
    pub labels: Vec<Label>,
    /// Shafts, galleries and tunnels, a hand before the face. Dark: they are air.
    pub tunnels: Vec<GroundMesh>,
    /// How high its foot lies, which is straight, as the heights of the land are; and how many times too deep it is drawn. So
    /// under ground of a height one sees `(height - foot_m) / times` metres down.
    pub foot_m: f64,
    pub times: f64,
}
/// Cuts the land along a line, so deep, drawn so many times too deep. `from` is at the left
/// hand of whoever looks at the face.
pub fn slice(sight: &Sight, from: Spot, to: Spot, deep_m: f32, times: f32, unknown_too: bool) -> SliceFace {
    slice::slice(sight, from, to, deep_m, times, unknown_too)
}
