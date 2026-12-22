//! What a map view lays over the land. `views` fills these; `draw` draws them; neither
//! knows the other.

use base::*;
use board::Thing;

/// Red, green, blue and how solid, 0 to 1.
pub type Colour = [f32; 4];

#[derive(Clone, Debug)]
pub enum Layer {
    /// The land pale, or as relief only, so that what is laid over it can be read.
    Pale { much: f32, relief: bool },
    /// A colour for every tract, soft across the borders between them.
    Ground { by_tract: Vec<Colour>, soft_m: f32 },
    /// Lines of equal value over the net of tract middles.
    Contours { by_tract: Vec<f32>, steps: Vec<f32>, colour: Colour },
    /// Slanting lines inside outlines, closer where there is more.
    Hatch { areas: Vec<(Ring, f32, Colour)> },
    Borders { rings: Vec<(Ring, Colour)> },
    /// Streams of something, wide where much passes, with marks that move.
    Flows { lines: Vec<FlowLine> },
    Discs { discs: Vec<Disc> },
    /// A number under each name.
    Figures { figures: Vec<(TownId, String)> },
    /// Two layers side by side, parted by a line across the window.
    Parted { at: f32, left: Vec<Layer>, right: Vec<Layer> },
}

#[derive(Clone, Debug)]
pub struct FlowLine {
    pub line: Vec<Spot>,
    /// Points wide on the screen at either end.
    pub wide: [f32; 2],
    pub colour: Colour,
    /// Marks move along it; an arc leaves the ground.
    pub moving: bool,
    pub arc: bool,
    pub of: Option<Thing>,
}

#[derive(Clone, Copy, Debug)]
pub struct Disc { pub at: Spot, pub across: f32, pub square: bool, pub ring: bool, pub colour: Colour, pub of: Option<Thing> }
