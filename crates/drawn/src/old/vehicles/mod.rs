//! The road vehicles with engines, and the bicycle: what goes on the roads
//! beside the cart and after it.
//!
//! What each looks like follows what the simulation holds, not the calendar:
//!
//! - **a lorry** (`lorry`) is of the rung of its ladder the town knows (the
//!   use `lorry` of the tasks' table; the record keeps the rungs known by
//!   year, town and use as `use_rungs`), and carries a good that went over the
//!   road. How much of the road's hauling lorries do, and carts the rest, is
//!   the series `lorry_share` (docs/rules/tasks.md, "The lorry");
//! - **a car** (`car`) is one of the four the content sells to households, and
//!   the bicycle the fifth such good. What a town's households bought in a
//!   year is in the books; how many they own, and where they drive, nobody
//!   holds;
//! - **a farm tractor** (`tractor`) is of the rung of its ladder the town
//!   knows (the use `tractor`, on the land).
//!
//! There is no bus, no van and no steam wagon: the simulation has none of them.
//!
//! **Size.** The widest is as wide as lets two pass on a main road's ribbon
//! (0.034 across) with each keeping `KEEP_LEFT` from the middle. They are to
//! the scale of the houses, whose storey a lorry is about as high as, and
//! shorter for their height than the real ones, as toys are.
//!
//! **Placing.** A vehicle is built as the cart is, heading along +x, its
//! middle over the site and the foot of its wheels at the site's height, on
//! level ground: build each once at the origin and stand copies about.
//! `Measures` gives where its axles are, for tipping it to a slope.

pub(crate) mod car;
pub(crate) mod load;
pub(crate) mod lorry;
pub(crate) mod rig;
pub(crate) mod tractor;

pub use car::{car, Car, CarGood};
pub use load::{Load, Stuff};
pub use lorry::{lorry, Lorry, LorryRung};
pub use tractor::{tractor, Tractor, TractorRung};

/// How far from the middle of a main road a vehicle keeps so that any two
/// pass clear of one another and stay on the road.
pub const KEEP_LEFT: f32 = 0.0083;

/// How much room a vehicle takes, in map units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measures {
    /// from end to end, the middle of it over the site
    pub length: f32,
    /// over the wheels
    pub width: f32,
    /// at most, with any load
    pub height: f32,
    /// where along the vehicle its back wheels and its front wheels stand
    /// (the middle of each group), from its middle: the points to lay on the
    /// road where it slopes
    pub back: f32,
    pub front: f32,
}

impl Measures {
    pub(crate) fn of(length: f32, width: f32, height: f32, back: f32, front: f32) -> Measures {
        let [length, width, height, back, front] = [length, width, height, back, front].map(|v| v * 0.001);
        Measures { length, width, height, back, front }
    }
}
