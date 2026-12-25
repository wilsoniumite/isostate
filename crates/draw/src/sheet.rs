//! The flat sheet over the picture on which `ui` draws: boxes, lines, letters, pictures.

use std::sync::Arc;

/// Points from the top left of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
impl Rect {
    pub fn holds(&self, p: [f32; 2]) -> bool { p[0] >= self.x && p[0] < self.x + self.w && p[1] >= self.y && p[1] < self.y + self.h }
}

/// Red, green, blue and how solid, 0 to 1, as they are written on a page (sRGB).
pub type Rgba = [f32; 4];

/// The dots of a small picture are handed over like those of a letter, in
/// [`Sheet::new_letters`], under this number and its own together: `ICON | id`. It is one ink,
/// and takes its colour from its tint. Until it comes a quiet square stands in its place.
pub const ICON: u32 = 1 << 31;

#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub shapes: Vec<Shape>,
    /// Letters seen for the first time, to be put on the card.
    pub new_letters: Vec<Letter>,
    /// Pictures in many colours seen for the first time, or changed since.
    pub new_pictures: Vec<Picture>,
    /// Small pictures of things seen for the first time.
    pub new_painted: Vec<Painted>,
    /// Points to dots of the screen.
    pub scale: f32,
}

#[derive(Clone, Debug)]
pub enum Shape {
    Box { at: Rect, fill: Rgba, round: f32, edge: Option<(f32, Rgba)>, shadow: f32 },
    /// A line of joined points; dashed if `dash` is above nought.
    Line { points: Vec<[f32; 2]>, wide: f32, colour: Rgba, dash: f32 },
    /// The space between two lines of points, for shares and shades.
    Band { upper: Vec<[f32; 2]>, lower: Vec<[f32; 2]>, fill: Rgba },
    /// A disc, or the slice of one: `from` and `to` are shares of the whole round, begun at
    /// the top and going with the clock. 0 to 1 is all of it.
    Disc { at: [f32; 2], across: f32, fill: Rgba, edge: Option<(f32, Rgba)>, from: f32, to: f32 },
    /// Its top left corner. Letters stand on whole dots and are as large as their own dots.
    Letter { id: u32, at: [f32; 2], colour: Rgba },
    /// A small picture, by its place among the icons.
    Icon { id: u32, at: Rect, tint: Rgba },
    /// One of [`Sheet::new_pictures`], this one's or an earlier sheet's, with round corners. It
    /// fills the box, and what is too long or too high for it is left out at both sides alike.
    Picture { id: u32, at: Rect, round: f32 },
    /// A small picture of a thing in its own colours, handed over in [`Sheet::new_painted`]; `solid`
    /// below 1 lets the page show through. It is as large as its own dots.
    Painted { id: u32, at: [f32; 2], solid: f32 },
    /// Everything until the matching `Unclip` is cut off at this box.
    Clip(Rect),
    Unclip,
}

impl Shape {
    /// The same, but so thin that this share of it is left, for what comes or goes by degrees. A picture
    /// that was taken stays as it is.
    pub fn thin(&mut self, share: f32) {
        let less = |c: &mut Rgba| c[3] *= share;
        match self {
            Shape::Box { fill, edge, shadow, .. } => {
                less(fill);
                if let Some(e) = edge { less(&mut e.1); }
                // Its shadow is as wide as it is dark.
                *shadow *= share;
            }
            Shape::Disc { fill, edge, .. } => {
                less(fill);
                if let Some(e) = edge { less(&mut e.1); }
            }
            Shape::Line { colour, .. } | Shape::Letter { colour, .. } => less(colour),
            Shape::Band { fill, .. } => less(fill),
            Shape::Icon { tint, .. } => less(tint),
            Shape::Painted { solid, .. } => *solid *= share,
            Shape::Picture { .. } | Shape::Clip(_) | Shape::Unclip => {}
        }
    }
}

/// A picture in many colours that was taken and not drawn: a kept game as it was left, a planet.
#[derive(Clone, Debug)]
pub struct Picture { pub id: u32, pub wide: u32, pub high: u32, /** Red, green and blue of each dot. */ pub dots: Arc<Vec<u8>> }

#[derive(Clone, Debug)]
pub struct Letter { pub id: u32, pub wide: u32, pub high: u32, /** One byte a dot: how much ink. */ pub dots: Vec<u8> }

/// Four bytes a dot, row by row: red, green, blue as they are written on a page, and how solid.
#[derive(Clone, Debug)]
pub struct Painted { pub id: u32, pub wide: u32, pub high: u32, pub dots: Vec<u8> }
