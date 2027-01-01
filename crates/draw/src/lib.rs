//! Drawing (design page 16). The only part that talks to the graphics card.
//!
//! Knows: patches, balls, layers, sheets, light and colour.
//! Does not know: what a town is.
//! Promises: a picture is always ready in time. It draws what it has been given, and
//! never waits for more.
//!
//! # How a picture comes about
//!
//! | File | What it does |
//! |---|---|
//! | `eye` | where the eye is; everything is measured from it, so nothing trembles 300 km out |
//! | `card`, `pipes` | the card, and the programs that run on it (`shaders/`) |
//! | `inks`, `sun` | the one small set of colours by season, drought and snow; light and shadows |
//! | `season` | the weather of the whole land, and how it goes from one week to the next |
//! | `patches`, `making`, `pieces`, `lists` | the land, and all equal pieces of it drawn at once |
//! | `layers`, `above` | what a map view lays over the ground |
//! | `face`, `ball` | the cut through the ground; the planet |
//! | `sheet`, `marks`, `letters`, `hand`, `names` | the flat sheet with the screens, and names on the map |
//! | `inside`, `ready`, `paint`, `shot` | what is kept, what is brought, the order of it all, a picture as a file |
//!
//! Colours that come in are as they are written on a page (sRGB). Heights come in as tall as
//! life and are stretched here, everything by the same number.

// The world may use neither clocks nor sums that differ between machines. Pictures may.
#![allow(clippy::disallowed_methods)]

mod above;
mod ball;
mod card;
mod digest;
mod eye;
mod face;
mod hand;
mod inks;
mod inside;
mod layers;
mod letters;
mod lists;
mod making;
mod marks;
mod names;
mod paint;
mod patches;
mod pieces;
mod pipes;
mod ready;
mod season;
mod shot;
mod sun;
mod told;

pub mod sheet;
pub use sheet::*;
pub use shot::{OnPicture, look_through, small, written};

pub(crate) use inside::Inside;

use scene::{Ball, Eye, Label, Layer, SliceFace, Stage, When, ball::BallEye};
use std::sync::Arc;
use winit::window::Window;

pub struct Painter { pub(crate) inside: Box<Inside> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// Dots along a side of a shadow map: 1024 is plain, 2048 usual, 4096 fine, 0 none.
    pub shadows: u32,
    /// Places looked at in each dot, so that edges are smooth: 4, or 1 for none.
    pub smooth_edges: u32,
    /// The most pictures a second; None follows the screen.
    pub at_most: Option<u32>,
    pub narrow_focus: bool,
    pub grass_and_people: bool,
}

pub struct Frame<'a> {
    pub what: Shown<'a>,
    /// Seconds in which the calendar ran: people, carts and the goods on a map go by it, and stop dead when it does, for they are the economy.
    pub seconds: f32,
    /// Seconds since the program began: water, rain, clouds and smoke go by it, whether the calendar runs or not.
    pub air: f32,
    pub sheet: &'a Sheet,
}

pub enum Shown<'a> {
    Nothing,
    /// `labels` are written by the drawing in a plain hand of its own, and with them the names
    /// on the face of a cut and the figures of a map view. Whoever hands over none writes all
    /// three on the sheet, where they can be clicked.
    Region { stage: &'a Stage, eye: Eye, when: When, sun: Sun, hills: f32, layers: &'a [Layer], labels: &'a [Label], slice: Option<&'a SliceFace>, chosen: Option<board::Thing> },
    /// `next` is the land that will be seen in its place in a moment: the stage, its eye and how many times too tall. Its
    /// patches are laid on the card while the planet is still to be seen ([`Painter::has_land`]).
    Planet { ball: &'a Arc<Ball>, eye: BallEye, next: Option<(&'a Stage, Eye, f32)> },
}

/// Where the sun stands, from the latitude and the time of year, and how the air is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    /// Whence it shines: east, up, south, one long.
    pub from: [f32; 3],
    /// 0 white, 1 the gold of a low sun.
    pub warm: f32,
    /// 0 clear air, 1 a day on which the far hills are gone.
    pub haze: f32,
    /// How hard it rains and how hard it snows just now at the place looked at, 0 to 1, and how much of the sky is overcast: whoever
    /// knows the weather of the month puts it in ([`Sun::weather`]). Snow that lies on the ground is told by the stage.
    pub rain: f32,
    pub snow: f32,
    pub grey: f32,
    /// How low the sun stands by the hour of the day, 0 to 1 from some way over the edge of the land to under it, and where that is, east
    /// and south: the sky is red there.
    pub low: f32,
    pub sets: [f32; 2],
    /// 0 by day and 1 at night, and between them while it dawns. Lamps are lit as it rises.
    pub dark: f32,
    /// How many of those who sit up by a lamp in the evening are still up, 0 to 1.
    pub up: f32,
    /// It moves, and shadows go along with it. Else they stay where they are as the eye moves.
    pub moves: bool,
    /// Degrees north of the line over which the sun stands at the turn of the seasons: the
    /// drawing reads off it how far apart summer and winter are here.
    pub latitude: f32,
}

#[derive(Debug)]
pub struct NoCard(pub String);

/// One picture of a film, and from where it was seen, for whoever holds it against the next one.
pub struct OfAFilm {
    /// Red, green and blue of every dot, row by row.
    pub dots: Vec<u8>,
    /// Where the eye stands: metres east, up as drawn, and south. How high the ground lies that it looks at.
    pub stands: [f64; 3],
    pub level: f32,
    /// From a place measured from the eye to the window, column by column.
    pub to_window: [f32; 16],
    /// What is seen where: east, south and side of a square in metres, a number that belongs to its patch
    /// alone, and the side of that patch.
    pub patches: Vec<[f64; 5]>,
}

/// What a corner of a piece looks like on level ground in the full sun of summer, as it is
/// written on a page (sRGB): for whoever shows the pieces without a card.
pub fn colour_of(dye: kit::Dye) -> [f32; 3] { inks::on_a_page(dye) }

impl Painter {
    pub fn new(window: Arc<Window>, quality: Quality) -> Result<Painter, NoCard> { Ok(Painter { inside: Box::new(Inside::open(Some(window), quality)?) }) }
    /// For pictures by command, with no window.
    pub fn without_window(quality: Quality) -> Result<Painter, NoCard> { Ok(Painter { inside: Box::new(Inside::open(None, quality)?) }) }
    pub fn resize(&mut self, wide: u32, high: u32) { self.inside.resize(wide, high) }
    pub fn quality(&mut self, quality: Quality) { self.inside.change(quality) }
    /// How many dots of the screen a point has: 1 on an ordinary screen and without a window, 2
    /// on a fine one. `ui` cuts its letters for it and hands it back as [`Sheet::scale`].
    pub fn dots(&self) -> f32 { self.inside.card.window.as_ref().map_or(1.0, |w| w.scale_factor() as f32) }
    /// Paints the window, or leaves it as it is where the picture would be the same.
    pub fn paint(&mut self, frame: &Frame) { self.inside.paint(frame) }
    /// The same picture as bytes of a png file. This one waits until everything in view is
    /// there.
    pub fn picture(&mut self, frame: &Frame, wide: u32, high: u32) -> Vec<u8> { self.inside.picture(frame, wide, high) }
    /// Milliseconds that one picture of this frame takes once everything lies on the card, from
    /// the first sum until the card is done, with all shadows drawn anew; and how many triangles
    /// of pieces are in it, and in its shadows.
    pub fn pace(&mut self, frame: &Frame, wide: u32, high: u32) -> (f32, [u64; 2]) { self.inside.pace(frame, wide, high) }
    /// Paints one picture as a window would show it, without one, and says how many thousandths of a
    /// second it took to hand the card what is new, to tell it what to draw, and to draw it.
    pub fn one(&mut self, frame: &Frame, wide: u32, high: u32) -> [f32; 3] { self.inside.one(frame, wide, high) }
    /// Paints the next picture as a window would show it, without one, and hands it over: with nothing in
    /// it that is still on its way. For films, on which one can see what jumps.
    pub fn film(&mut self, frame: &Frame, wide: u32, high: u32) -> OfAFilm { self.inside.film(frame, wide, high) }
    /// Does the land of a stage lie on the card wherever it has some? For whoever waits for it: where nothing is painted it is
    /// never laid, and the answer is yes.
    pub fn has_land(&self, stage: &Stage) -> bool { self.inside.patches.is_laid(stage) }
    /// Is there anything in the last picture that moves by itself or is still on its way?
    /// If not, the next one is wanted only when something else has changed.
    pub fn wants_more(&self) -> bool { self.inside.is_waiting() || self.inside.moves() }
    /// Is there smoke, rain or water in the last picture, which go on while the calendar stands?
    pub fn blows(&self) -> bool { self.inside.blows() }
}
