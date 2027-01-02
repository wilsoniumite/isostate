//! The planet as a ball or a flat map, finished or while it is being made.
//!
//! # How a ball is measured
//!
//! Everything here is in kilometres. **The globe** stands round nought with y towards its
//! north pole; x goes through the place where the equator meets longitude nought, and -z
//! through longitude 90 east. Heights stand out from it as many times too tall as was asked.
//! **The flat map** lies in the plane of x, east, and z, south, with its heights up along y
//! and longitude nought in the middle: like the ground of a region, seen from above. It has no
//! end: the card draws it again beyond each edge, so a region that lies across longitude 180 is seen whole.
//!
//! The sea is a surface of its own height, coloured by what lies below it. Colours are red,
//! green and blue from 0 to 1, as they are written on a page (sRGB).
//!
//! # How the eye stands
//!
//! `far_km` over the place it looks at, straight above it, with north up. From the top of
//! the picture to its foot it sees an angle of [`LENS`]. [`stand`] works the camera out from
//! that, so that what is drawn and what is picked are the same.
//!
//! # How much of the net is drawn
//!
//! The finished net has millions of points and a middling card is happy with some hundred
//! thousands. So the globe is drawn on fewer points, and each of them is one of the net's
//! own: its height is true, coasts follow the net, and no pattern shows. A net that is small
//! enough, such as that of the ages, is drawn as it is.

mod aim;
mod layers;
mod shape;
mod state;
mod streams;

use crate::GroundMesh;
use planet::{Glimpse, LatLon, Planet, Region};

pub struct Ball {
    pub mesh: GroundMesh,
    /// One for each point of the mesh.
    pub colours: Vec<[f32; 3]>,
    /// Rivers from their springs down, and how many kilometres wide each is drawn.
    pub rivers: Vec<(Vec<[f32; 3]>, f32)>,
    /// The border of the region, its last point the first again. Empty where none is chosen.
    pub frame: Vec<[f32; 3]>,
    pub radius_km: f32,
    pub flat: bool,
}

/// What the planet screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BallLayer { Ground, Height, Climate, Rock, Ore(base::OreId), Plates, Ice, Swamps, CrustAge, Rivers }

/// `month` runs from 0, the first of January, to 12.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallEye { pub at: LatLon, pub far_km: f64, pub flat: bool, pub month: f32 }

/// The angle seen from the top of the picture to its foot, in radians: about that of a
/// photographer's portrait lens, so that a ball looks round and not swollen. The land is seen
/// through the same one.
pub const LENS: f32 = crate::Eye::FIELD;

/// Where the eye is, what it looks at and which way is up, in the measures of a [`Ball`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand { pub eye: [f32; 3], pub to: [f32; 3], pub up: [f32; 3] }

pub fn stand(eye: &BallEye, radius_km: f64) -> Stand { aim::stand(eye, radius_km) }

/// `age` None is today.
pub fn ball(planet: &Planet, age: Option<usize>, layer: BallLayer, heights: f32, flat: bool, month: f32, region: Option<&Region>) -> Ball {
    let state = state::State::of(planet, age);
    let mut ball = draw(&state, layer, heights, flat, month);
    if let Some(region) = region { ball.frame = aim::frame(&state, region, heights, flat); }
    ball
}

pub fn ball_while_made(glimpse: &Glimpse, layer: BallLayer, heights: f32, flat: bool, radius_km: f64) -> Ball {
    draw(&state::State::made(glimpse, radius_km), layer, heights, flat, 6.0)
}

/// A moment on the way from one ball to another: heights, colours and the sea go evenly from the one to the other, and the rivers of the first run dry
/// before those of the second swell. Only two that stand on the same points can be joined so, as all ages of a planet do. None for any others.
pub fn between(from: &Ball, to: &Ball, share: f32) -> Option<Ball> {
    use rayon::prelude::*;
    let (a, b) = (&from.mesh, &to.mesh);
    if a.points.len() != b.points.len() || a.corners != b.corners || from.flat != to.flat { return None; }
    let t = share.clamp(0.0, 1.0);
    let mix = |p: &[f32; 3], q: &[f32; 3]| [0, 1, 2].map(|i| p[i] + (q[i] - p[i]) * t);
    let all = |p: &Vec<[f32; 3]>, q: &Vec<[f32; 3]>| p.par_iter().zip(q).map(|(p, q)| mix(p, q)).collect::<Vec<_>>();
    let near = if t < 0.5 { (from, 1.0 - 2.0 * t) } else { (to, 2.0 * t - 1.0) };
    Some(Ball {
        mesh: GroundMesh {
            tract: a.tract.clone(),
            points: all(&a.points, &b.points),
            faces: all(&a.faces, &b.faces),
            inks: near.0.mesh.inks.clone(),
            wears: Vec::new(), tone: Vec::new(),
            corners: a.corners.clone(),
        },
        colours: all(&from.colours, &to.colours),
        rivers: near.0.rivers.iter().map(|(line, wide)| (line.clone(), wide * near.1)).collect(),
        frame: Vec::new(),
        radius_km: to.radius_km,
        flat: to.flat,
    })
}

/// The place under the pointer. `screen` runs from 0 to 1, from the left of the picture to
/// its right and from its top to its foot.
pub fn pick(eye: &BallEye, radius_km: f64, shape: f32, screen: [f32; 2]) -> Option<LatLon> { aim::pick(eye, radius_km, shape, screen) }

fn draw(state: &state::State, layer: BallLayer, heights: f32, flat: bool, month: f32) -> Ball {
    let empty = Ball { mesh: GroundMesh::default(), colours: Vec::new(), rivers: Vec::new(), frame: Vec::new(), radius_km: state.radius_km as f32, flat };
    if state.net.is_empty() || state.height.len() < state.net.len() { return empty; }
    let net = shape::spread(state.net, flat);
    let (points, faces) = shape::raise(state, &net, heights, flat);
    let (colours, inks) = layers::paint(state, &net, layer, month);
    let mesh = GroundMesh { tract: vec![u32::MAX; points.len()], points, faces, inks, wears: Vec::new(), tone: Vec::new(), corners: net.corners.clone() };
    Ball { mesh, colours, rivers: streams::rivers(state, layer, heights, flat), ..empty }
}
