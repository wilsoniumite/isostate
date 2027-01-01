//! The list of measures, parted by what they tell of. Add a line to the part it belongs to
//! and a name in `words/en/record.toml`, and it is kept, mapped, graphed and explained.
//!
//! | Part | Tells of |
//! |---|---|
//! | `goods` | every ware in every town, what it costs to make and who buys it |
//! | `ground` | tracts, and the ground under towns |
//! | `folk` | people, how they live and what they earn |
//! | `money` | works, power, banks, what is built |
//! | `roads` | ways and what passes on them, from town to town |
//! | `others` | ore, ideas, councils and the state |
//! | `country` | what an economist looks for: prices, money, debt, saving, how unequal |

mod country;
mod folk;
mod goods;
mod ground;
mod money;
mod others;
mod roads;

pub(crate) use country::hands_of_plants;
pub use others::earned_and_moved;
pub(crate) use others::only_moves;

use crate::{At, Measure, Sight};
use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::TownLine;

pub(crate) const PARTS: [&[Measure]; 7] = [goods::LIST, ground::LIST, folk::LIST, money::LIST, roads::LIST, others::LIST, country::LIST];

/// Square metres in a hectare: rents are told by the hectare.
pub(crate) const HECTARE: f64 = 10_000.0;

type Put<'a, V = f32> = &'a mut dyn FnMut(At, V);

/// What the helpers here take: a figure that stands, or one that passes, by the year.
trait Told: Copy + Default + std::iter::Sum + std::ops::Add<Output = Self> + std::ops::Div<f64, Output = Self> {
    type Kept;
    fn told(self) -> Self::Kept;
}
impl Told for f64 { type Kept = f32; fn told(self) -> f32 { self as f32 } }
impl Told for ByYear<f64> { type Kept = ByYear<f32>; fn told(self) -> ByYear<f32> { self.kept() } }

/// Every town that stands.
fn towns<T: Told>(s: &Sight, put: Put<T::Kept>, of: impl Fn(TownId, &TownLine) -> Option<T>) {
    for (t, line) in s.board.towns_alive() {
        if let Some(v) = of(t, line) { put(At::Town(t), v.told()); }
    }
}

/// So much for each town that stands, from a list with a place for every town; and all of it for the region. Where a
/// market is given up it is two evenings until its people and works are another's, and a country of 350,000 does not
/// lose 23,000 of them for that time.
fn by_town<T: Told>(s: &Sight, put: Put<T::Kept>, sums: &[T]) {
    put(At::Region, sums.iter().copied().sum::<T>().told());
    towns(s, put, |t, _| sums.get(t.index()).copied());
}

/// A mean for each town, from sums and what they were weighed by.
fn mean_by_town<T: Told>(s: &Sight, put: Put<T::Kept>, sums: &[(T, f64)]) {
    towns(s, put, |t, _| sums.get(t.index()).filter(|v| v.1 > 0.0).map(|v| v.0 / v.1));
}

/// Both, or nothing.
fn both(a: Option<f32>, b: Option<f32>) -> Option<(f32, f32)> { a.zip(b) }
