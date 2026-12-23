//! The generators of the earlier version, as they were (`README.md` beside this crate says what
//! was left behind). A closed box: nobody edits what is in here. One storey is `scale::STOREY`,
//! up is +y, and whatever has a front shows it to +z.
#![allow(dead_code, unused_imports, clippy::all, clippy::disallowed_methods)]

pub mod bridge;
pub mod colour;
pub mod diggings;
pub mod farm;
pub mod farm_ages;
pub mod fauna;
pub mod flora;
pub mod forms;
pub mod hash;
pub mod houses;
pub mod housing;
pub mod kit;
pub mod mesh;
pub mod overbridge;
pub mod palette;
pub mod portal;
pub mod rail;
pub mod scale;
pub mod site;
pub mod town;
pub mod trains;
pub mod trees;
pub mod vehicles;
pub mod works;

pub use colour::{Colour, Rgba};
pub use hash::Seed;
pub use mesh::MeshBuf;
pub use palette::Palette;
pub use site::{Model, Site};
pub use trees::Greenery;
