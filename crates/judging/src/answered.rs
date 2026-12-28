//! What somebody has once gone into and does not go into again every time he thinks of it. To walk a line with a chain or to weigh a quay costs days, and he remembers what
//! came of it: he asks again after some years, or as soon as he hopes for a good deal more than he did then.

use base::*;
use serde::{Deserialize, Serialize};

/// The day on which it was gone into, and what was hoped for beforehand, in whatever measure he hopes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Answered { pub day: Day, pub hoped: f32 }

impl Answered {
    /// Does it hold for somebody who hopes for so much today? For so many `years`, and as long as he does not hope for `more` times what he did.
    pub fn holds(&self, today: Day, hopes: f64, years: f64, more: f64) -> bool { today.years_since(self.day) < years && hopes < self.hoped as f64 * more }
}
