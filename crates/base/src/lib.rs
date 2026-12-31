//! The floor everything stands on: numbers that add up, names for things, days,
//! chance that comes out the same on every machine, and shapes on the ground.
//!
//! Two rules start here and hold everywhere above:
//!
//! 1. **Fractions may decide; only whole numbers may change hands.** A baker may
//!    reckon with `f64`. The coin and the flour that move are [`Coin`] and [`Amount`].
//! 2. **Chance is asked for by name.** There is no shared run of random numbers.
//!    Whoever needs one says who they are, what day it is and what it is for
//!    ([`Chance`]), so one more good or one more works disturbs nobody else's luck.

pub mod amount;
pub mod calendar;
pub mod chance;
pub mod geo;
pub mod given;
pub mod ids;
pub mod keep;
pub mod leaves;
pub mod life;
pub mod limit;
pub mod maths;
pub mod rate;
pub mod said;
pub mod table;
pub mod toll;
pub mod watch;

pub use amount::{Amount, Coin, ONE, Price, share_out};
pub use calendar::{Date, Day, Month, Season};
pub use chance::{Chance, Key, Turns, key_of};
pub use geo::{Line, Ring, Spot};
pub use given::{Given, Givens, Mark};
pub use ids::*;
pub use life::Life;
pub use rate::{ByDay, ByMonth, ByWeek, ByYear, Per};
pub use said::{Arg, Counted, Said, Unit, Word};
pub use table::{Cross, Table, rows_by};
