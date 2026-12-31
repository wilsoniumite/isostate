//! What is being done on the land today: which crop stands where in its year, who is at work on it
//! and with what, and what lies in the ricks.
//!
//! It is written for the picture. Nobody who decides anything reads it; whoever farms knows it of
//! himself. `fields` writes it every night, from the same rows by which the hours were counted and
//! the corn was reaped, so a team that is seen on a hillside is one that was paid for. A tract on which
//! nobody sows or reaps is written once a week.

use base::*;
use facts::FarmWork;
use serde::{Deserialize, Serialize};

/// Where a crop is in its year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Growth {
    /// The ground waits for its week, as the last crop left it.
    #[default]
    Bare,
    /// It is being ploughed and sown.
    Sowing,
    Growing,
    /// It is being brought in.
    Ripe,
}

/// One kind of work that was done on one crop today.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AtWork {
    pub kind: FarmWork,
    /// People who were at it for a whole day, and teams or machines, whoever minds them among the
    /// people. Which teams these are stands in [`YardLine::with`].
    pub hands: f32,
    pub teams: f32,
}

/// One crop of a tract, tonight.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub crop: CropId,
    /// Which of the farm's parts of its land it has. Whatever comes after it there has the same, and
    /// it keeps it when another crop goes.
    pub part: u8,
    /// Hectares that are meant for it, and the part of them on which it stands. What is not sown in its
    /// weeks is not sown that year, and a flood takes some; where hands are short that is most of it.
    pub ha: f32,
    pub stands: f32,
    pub growth: Growth,
    /// The part of them that is sown, while it is being sown; the part of what stood that is in, while
    /// it is being brought in.
    pub done: f32,
    /// Its own time, from sown (0) to ripe (1).
    pub season: f32,
    /// The days of the year on which it is sown and ripe in this place.
    pub sow: u16,
    pub reap: u16,
    /// What was done on it today: ploughing and then sowing; hoeing and watering; bringing in.
    pub work: [Option<AtWork>; 2],
}

/// What was last brought in from one part of the ploughland, and has left its stubble there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stubble {
    pub crop: CropId,
    pub part: u8,
    /// As in [`Standing`]: what was meant for it, and the part of that on which it stood.
    pub ha: f32,
    pub stood: f32,
    /// The day of the year from which on it was brought in.
    pub reap: u16,
}

/// The fields and woods of one tract tonight.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AfieldLine {
    pub crops: Vec<Standing>,
    /// The last harvest of each part of the ploughland.
    pub left: Vec<Stubble>,
    /// Hectares of wood that were felled for timber and for the hearth, and hectares of it that were
    /// cleared for fields and grass, in the last thirty days, gliding.
    pub felled: ByMonth<f32>,
    pub cleared: ByMonth<f32>,
    /// Hours that the stumps on its new ground will still take somebody.
    pub stumps: f32,
}

/// The kinds of a farm's work, as [`FarmWork`] has them.
pub const FARM_WORK: usize = FarmWork::Other as usize + 1;

/// What the farms of a town have in their yards tonight.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct YardLine {
    /// With what most of each kind of work was done today: a place among the helpers of the facts.
    /// None where it was done by hand. In the order of [`FarmWork`].
    pub with: [Option<u16>; FARM_WORK],
    /// Ploughs, reapers, tractors and all else of that kind that the farms have between them.
    pub owns: Vec<(GoodId, f32)>,
    /// Tonnes of corn that are reaped and not yet threshed, and of hay in the barns.
    pub ricks_t: f32,
    pub hay_t: f32,
    /// Threshing, what is done with the beasts, and felling: people and machines at it today.
    pub threshing: AtWork,
    pub beasts: AtWork,
    pub felling: AtWork,
    /// Hectares under the plough, and all that the farms of the town work.
    pub tilled_ha: f32,
    pub farmed_ha: f32,
    /// Hectares felled on all tracts of the town in the last thirty days ([`AfieldLine::felled`]).
    pub felled_ha: ByMonth<f32>,
}
