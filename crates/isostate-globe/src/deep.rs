//! Deep time: a study, not a stage (4 December 2026; its notes are in the
//! night's report folder, not in docs). A prototype to answer what changes if
//! the rivers wear the land in every era of the plates, not only in the last
//! 16 Myr, and the wear goes into the crust: rock worn off a column of
//! floating crust thins it, so the plates' own rule for height lowers the
//! ground by 150 m for each km taken (85 per cent comes back as rebound), and
//! what the rivers carry is laid where they drop it.
//!
//! The plates keep no height: each era's heights are worked out afresh from
//! the crust. So the worn surface's departure from what the plates' rule gives
//! is kept as `relief`, carried with the crust from cell to cell as its
//! thickness is. Each era's wear and fill go into the cell's past (`Deep`'s
//! record, two numbers an era), and the rock is laid from them in place of
//! stage 3's rules for how much sediment an era lays on land and on the shelf
//! and how much it wears away.
//!
//! Off by default (`Deep::on`): with it off the planet is the one before, to
//! the bit.

use serde::{Deserialize, Serialize};

/// The settings of deep time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Deep {
    pub on: bool,
    /// Stretches an era is cut into: the plates move for one stretch's
    /// steps, then the rivers wear for its share of the era, in turn.
    pub stretches: usize,
    /// Steps of wear in an era of 50 Myr (each stretch takes its share).
    pub steps: usize,
    /// How soft the world's rock is: erodibility against sandstone's 1,
    /// before the belts' hard cores (crust over 45 km, times 0.6) and the loose
    /// cover (times 2).
    pub soft: f64,
    /// Share of the mass taken off (or laid on) that the ground rebounds by
    /// (or sinks), and the width it is spread over, km: 0.85 is the plates'
    /// own rule (150 m of height for each km of crust).
    pub rebound: f64,
    pub flex_km: f64,
    /// Whether the land's unloading and the shelf's loading are each spread
    /// over their own side of the coast only (the shelf's load does not pull
    /// the land down).
    pub apart: bool,
    /// The rivers' load is spread over the sea about each mouth over this
    /// width, km, and laid up to this depth below the sea, m.
    pub shelf_km: f64,
    pub shelf_top_m: f64,
    /// Whether thickened land still settles back by `relax_myr` (the plates'
    /// stand-in for the wear) when the wear is done for real.
    pub relax: bool,
    /// Whether the sea keeps the water it had at the start, rather than
    /// being set each era so that `land_share` is land: worn land may then
    /// drown, and land thickened may rise out of it.
    pub water: bool,
}

impl Default for Deep {
    fn default() -> Deep {
        Deep { on: false, stretches: 1, steps: 20, soft: 1.0, rebound: 0.85, flex_km: 40.0, apart: true, shelf_km: 30.0, shelf_top_m: 20.0, relax: false, water: false }
    }
}

/// One stretch of deep time's wear, for the report.
#[derive(Clone, Debug, Default)]
pub struct Stretch {
    pub era: usize,
    /// s on the clock: the climate, the wear, the heights worked out again.
    pub climate_s: f64,
    pub wear_s: f64,
    pub heights_s: f64,
    /// km³ worn off the land, laid on the shelf, lost to the deep.
    pub worn_km3: f64,
    pub shelf_km3: f64,
    pub deep_km3: f64,
    /// The land's mean and median height before and after the stretch's wear, m.
    pub mean_before: f64,
    pub mean_after: f64,
    pub median_before: f64,
    pub median_after: f64,
    /// The share of the land in closed hollows deeper than 1 m before the wear
    /// (what the plates' carrying of the relief left) and after it.
    pub hollow_before: f64,
    pub hollow_after: f64,
    /// The share of the land the era's climate holds under ice.
    pub ice: f64,
}
