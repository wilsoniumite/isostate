//! The two programs, and what they share (design pages 18 and 21).
//!
//! * `isolated-state` (`main.rs`) is the game: a window, and [`window::Program`] that hands
//!   the screens what the player does and the painter what the screens want painted.
//! * `iso-run` (`bin/run.rs`) is the same game without a person: everything under
//!   [`alone`], one file for each thing it can do.
//!
//! Knows: the window, the clock, the disc, and when a picture is due.
//! Does not know: what is on the screen, or anything about a region.

pub mod alone;
pub mod behind;
pub mod carried;
pub mod fault;
pub mod kept;
pub mod keys;
pub mod memory;
pub mod pace;
pub mod trades;
pub mod window;
