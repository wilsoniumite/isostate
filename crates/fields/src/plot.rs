//! What is remembered of each tract, in dense rows of small numbers, so that a whole day of
//! sixty thousand tracts is a walk along five lists.
//!
//! Areas are hectares, weights tonnes, plant food kilograms a hectare.

use base::*;
use land::Use;
use serde::{Deserialize, Serialize};

/// No crop, no herd, no kind of tree.
pub const NONE: u16 = u16::MAX;
/// No town.
pub const NOWHERE: u32 = u32::MAX;

// How the farms and the wild use a tract. A place in `Ground`.
pub const PLOUGH: usize = 0;
pub const MEADOW: usize = 1;
pub const PASTURE: usize = 2;
pub const ORCHARD: usize = 3;
pub const PLANTED: usize = 4;
pub const WOOD: usize = 5;
pub const COMMON: usize = 6;
pub const IDLE: usize = 7;
/// Nobody's, whether it was used once or not.
pub const WILD: usize = 8;
pub const COVERS: usize = 9;

/// Under which name the land's own book has each of them.
pub const USES: [Use; COVERS] =
    [Use::Plough, Use::Meadow, Use::Pasture, Use::Orchard, Use::Planted, Use::Wood, Use::Common, Use::Idle, Use::Wild];

/// Hectares of each cover.
pub type Ground = [f32; COVERS];

/// Everything somebody farms, without woods and idle ground.
pub fn farmed(g: &Ground) -> f32 { g[PLOUGH] + g[MEADOW] + g[PASTURE] + g[ORCHARD] + g[PLANTED] + g[COMMON] }
/// The ground that harvests are taken from and that is fed.
pub fn tilled(g: &Ground) -> f32 { g[PLOUGH] + g[MEADOW] + g[ORCHARD] }

/// Crops of the plough on one tract at a time. Neighbours grow others.
pub const FIELDS_KEPT: usize = 4;
/// Beside them a place for hay, one for what stands for years, one for coppice.
pub const HAY: usize = FIELDS_KEPT;
pub const TREES: usize = FIELDS_KEPT + 1;
pub const COPPICE: usize = FIELDS_KEPT + 2;
pub const SLOTS: usize = FIELDS_KEPT + 3;

/// How far a crop is in its year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    /// Waiting for its season.
    #[default]
    Bare,
    /// The ground is being made ready and sown.
    Sowing,
    Growing,
    /// Ready, and shedding with every day it waits.
    Ripe,
}

/// One crop on one tract.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Slot {
    pub crop: u16,
    pub stage: Stage,
    /// Days of the year on which it is sown and ripe in this place.
    pub sow: u16,
    pub reap: u16,
    /// Days that it has stood; and while it is sown, those since its ground was begun.
    pub days: u16,
    /// Hectares meant for it, still to be sown or reaped, and standing.
    pub ha: f32,
    pub todo: f32,
    pub stands: f32,
    /// Hectares ploughed ahead for it and not sown yet: by the farm that hires, and by the families.
    pub opened: [f32; 2],
    /// What the season has made of it beside the mean of many years, once it is ripe.
    pub sky: f32,
    /// The part of what is sown and stands that is the families' own. It is reaped by whoever sowed
    /// it, whatever becomes of the leases in between.
    pub theirs: f32,
    /// Share of the hoeing and watering that was done, summed over its days ([`Slot::minded`]).
    pub care: f32,
    /// For what stands for years: the share that is old enough to bear.
    pub bears: f32,
    /// Tonnes a hectare, once it is ripe.
    pub gives: f32,
}

impl Default for Slot {
    fn default() -> Self {
        Self { crop: NONE, stage: Stage::Bare, sow: 0, reap: 0, days: 0, ha: 0.0, todo: 0.0, stands: 0.0, opened: [0.0; 2], sky: 1.0, theirs: 0.0, care: 0.0, bears: 1.0, gives: 0.0 }
    }
}

impl Slot {
    pub fn is_free(&self) -> bool { self.crop == NONE }
    /// The part of it that is the families', where they hold `own` of the tract. Hay and trees are not
    /// sown, and go with the ground.
    pub fn families(&self, yearly: bool, own: f32) -> f32 { if yearly && self.stage != Stage::Bare { self.theirs } else { own } }
    /// Days from `today` until its ground may be made ready and sown, and nought as long as that may still be begun: from some weeks before its day to some weeks
    /// after, `sow_days` in all.
    pub fn opens_in(&self, today: i32, sow_days: i32) -> i32 {
        let since = (today - self.sow as i32 + sow_days * 2 / 3).rem_euclid(DAYS);
        if since < sow_days { 0 } else { DAYS - since }
    }
    /// Days that are left to open the ground for its next sowing, little by little in the `ahead` days before it. None while it is too soon for that; nor as long as it may still be
    /// sown, for then the ground is opened as the seed asks for it, or all of it has been sown already.
    pub fn opening(&self, today: i32, sow_days: i32, ahead: i32) -> Option<i32> {
        if self.stage == Stage::Sowing { return None; }
        Some(self.opens_in(today, sow_days)).filter(|waits| (1..=ahead).contains(waits))
    }
    /// Hectares on which it is to be sown next: what stands now was sown by the plan of last year.
    pub fn meant(&self, farm: &Farm, g: &Ground) -> f32 { if self.stage == Stage::Bare { self.ha } else { farm.plan.iter().find(|p| p.0 == self.crop).map_or(0.0, |p| p.1) * g[PLOUGH] } }
    /// The part of its hoeing and watering that is done: on a mean of its days so far, of the last crop as long as the new one is not sown, and all of it where there was
    /// none before.
    pub fn minded(&self) -> f32 { if self.days == 0 { 1.0 } else { (self.care / self.days as f32).clamp(0.0, 1.0) } }
    /// Of so many hectares sown by either side, those that have to be ploughed first.
    pub fn to_open(&self, sown: [f32; 2]) -> [f32; 2] { [0, 1].map(|n| (sown[n] - self.opened[n]).max(0.0)) }
    /// Ground it keeps others from using now.
    pub fn takes(&self) -> f32 {
        if self.is_free() { return 0.0; }
        match self.stage {
            Stage::Bare => 0.0,
            Stage::Sowing => self.stands + self.todo,
            Stage::Growing => self.stands,
            Stage::Ripe => self.stands,
        }
    }
    /// How far it has come from sown to reaped, 0 to 1.
    pub fn season(&self) -> f32 {
        match self.stage {
            Stage::Bare => 0.0,
            Stage::Sowing => 0.02,
            Stage::Growing => (self.days as f32 / days_between(self.sow, self.reap).max(1) as f32).clamp(0.02, 0.98),
            Stage::Ripe => 1.0,
        }
    }
}

/// Days from one day of the year on to the next time it is another.
pub fn days_between(from: u16, to: u16) -> i32 {
    let d = (to as i32 - from as i32).rem_euclid(DAYS);
    if d == 0 { DAYS } else { d }
}
pub const DAYS: i32 = calendar::DAYS_IN_YEAR;

/// Plant food that roots can reach, and how sweet the ground is: 1 limed, 0 sour.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Soil {
    pub food: [f32; 3],
    /// Nitrogen that dung has left in the ground and that no root can reach yet. It is a savings bank:
    /// a little of it comes free each year, for decades.
    pub mould: f32,
    /// How foul with weeds the ploughland is, 0 clean to 1, and the part of the ploughing against them
    /// that the ground at rest has had of late.
    pub foul: f32,
    pub stirred: f32,
    pub sweet: f32,
}

/// Kinds of beast on one tract at a time.
pub const BEASTS_KEPT: usize = 3;

/// Things that are spread on one tract at a time: lime, dung, and three kinds of sack. Crops can lack three foods, so nobody
/// has a use for a fourth.
pub const DRESSINGS_KEPT: usize = 5;

/// So much of something that a farmer means to spread on a tract.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Dressing {
    /// Its place in [`crate::lay::Lay::dressings`], or [`NONE`].
    pub what: u16,
    /// Tonnes wanted and not yet spread.
    pub tonnes: f32,
    /// Pounds that a tonne of it was worth in his town when he made up his mind: what it adds to the
    /// harvests, less the way home and the spreading. Dearer than that he goes without.
    pub worth: f32,
}

impl Default for Dressing { fn default() -> Self { Self { what: NONE, tonnes: 0.0, worth: 0.0 } } }

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Beasts {
    pub kind: u16,
    /// Grown animals there are, and how many the farmer wants.
    pub heads: f32,
    pub want: f32,
    /// How many there were, on the mean, when those were born that are now in the first third of their growing up, in the second and in the last. A herd that
    /// was bought last month has calves in spring and hardly a young cow for sale for two years. One mean for all of it had a fifth of the
    /// young of a new herd grown after a single year.
    pub bred: [f32; 3],
}
impl Default for Beasts {
    fn default() -> Self { Self { kind: NONE, heads: 0.0, want: 0.0, bred: [0.0; 3] } }
}

/// What moves about or comes and goes with the seasons.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Live {
    pub herds: [Beasts; BEASTS_KEPT],
    /// Dry tonnes of grass standing on a hectare, and how sound the turf is, 0 to 1.
    pub sward: f32,
    pub turf: f32,
    /// Wild animals beside as many as the tract had when nobody lived there.
    pub wild: f32,
    /// Tonnes.
    pub fish: f32,
    /// 0 bare to 1 covered.
    pub snow: f32,
    /// Share of its herds' grass that they find elsewhere now, and dry tonnes a day that herds from
    /// elsewhere find here.
    pub away: f32,
    pub guests: f32,
}

/// A living beast weighs about so many times what a butcher sells of it.
pub const DEAD_WEIGHT: f64 = 2.0;

/// Trees by age: fifths, of which the first four are quarters of the time a kind needs to
/// grow up and the last is everything older.
pub const AGES: usize = 5;
/// What stands on a hectare of each age beside a grown wood. Slow, quick, slow.
pub const GROWN: [f32; AGES] = [0.03, 0.24, 0.56, 0.84, 1.0];
/// From here on a wood is worth felling.
pub const RIPE: usize = 3;

/// Standing timber.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Woods {
    /// What came by itself, and hectares of it by age. It stands on wild and idle ground,
    /// in woods that somebody holds, and on commons.
    pub kind: u16,
    pub ages: [f32; AGES],
    /// What was planted in rows.
    pub plant: u16,
    pub rows: [f32; AGES],
    /// Who holds the wood, and from which age on he fells it: what came by itself, and the rows.
    /// Nought while he has not thought about it, or sees no use in it.
    pub keeper: crate::forest::Keeper,
    pub fells: [u8; 2],
}
impl Default for Woods {
    fn default() -> Self { Self { kind: NONE, ages: [0.0; AGES], plant: NONE, rows: [0.0; AGES], keeper: Default::default(), fells: [0; 2] } }
}

/// The way to market: pounds for a tonne, and kilometres.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Road {
    pub tonne: f32,
    pub km: f32,
}

/// What a farmer thinks of once a year.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Farm {
    pub key: Key,
    /// Cut into others. Its row stays empty for ever.
    pub gone: bool,
    pub area_ha: f32,
    pub road: Road,
    /// Which crop on which share of the ploughland. The rest lies fallow.
    pub plan: [(u16, f32); FIELDS_KEPT],
    /// Hectares with drains, with water led to them, and laid out in terraces.
    pub drained: f32,
    pub watered: f32,
    pub stepped: f32,
    /// Of the drained, those with pipes, and those from which something has to lift the water.
    pub piped: f32,
    pub pumped: f32,
    /// Ground works that were asked for and are not finished.
    pub digging: bool,
    /// Pounds a hectare a year, and its parts: sales, work, carriage, all else.
    pub rent: f32,
    pub parts: [f32; 4],
    /// What he means to spread: lime, bought dung, and what comes in sacks.
    pub feeds: [Dressing; DRESSINGS_KEPT],
    /// Since when it has sold where it sells.
    pub sells_since: Day,
    /// The next best market, and what a farmed hectare would leave there in pounds a year at the prices of ordinary years, for its card beside the rent.
    pub beside: Option<(TownId, f32)>,
    /// Which of the new things on the land ([`crate::taking`]) are done here, one bit for each, and
    /// which would not have paid when they were last thought of.
    pub took: u32,
    pub dear: u32,
    /// Hours that the stumps on it will take, when they have rotted.
    pub stumps: f32,
    /// The part of its fields and grass that families hold and work for themselves
    /// ([`crate::held`]).
    pub own: f32,
}

/// Something found out about a town's tracts that has to be done to them afterwards.
#[derive(Clone, Copy, Debug)]
pub enum Change {
    /// Hectares felled of one age, of the natural wood or of planted rows.
    Fell { tract: u32, rows: bool, age: usize, ha: f32 },
    /// Share of the wild animals taken.
    Hunt { tract: u32, share: f32 },
    Fish { tract: u32, tonnes: f32 },
    /// Shares of what was to be spread that came, in the order of [`Farm::feeds`].
    Spread { tract: u32, share: [f32; DRESSINGS_KEPT] },
}

impl Farm {
    /// Shares of the tilled ground with drains, ditches and terraces.
    pub fn works(&self, tilled: f32) -> [f64; 3] {
        let of = |ha: f32| if ha <= 0.0 { 0.0 } else { (ha / tilled.max(ha)) as f64 };
        [of(self.drained), of(self.watered), of(self.stepped)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rye is reaped a month before it is sown again. Its ground may be begun until two weeks after its day, so a slow harvest does not cost the next one.
    #[test]
    fn rye_behind_rye() {
        let rye = Slot { crop: 0, sow: 257, reap: 226, ..Slot::default() };
        assert_eq!([230, 231, 251, 270, 271].map(|day| rye.opens_in(day, 40)), [1, 0, 0, 0, 325]);
    }

    /// Ground for the next rye is opened from May on, while the last still stands. What was sown sooner than it had to be is not ploughed for again in the same autumn.
    #[test]
    fn opened_once() {
        let rye = |stage| Slot { crop: 0, sow: 257, reap: 226, stage, ..Slot::default() };
        for stage in [Stage::Growing, Stage::Ripe, Stage::Bare] { assert_eq!([110, 111, 230, 231, 264, 271].map(|day| rye(stage).opening(day, 40, 120)), [None, Some(120), Some(1), None, None, None]); }
        assert_eq!(rye(Stage::Sowing).opening(229, 40, 120), None);
    }

    /// What nobody could hoe yet is not badly hoed.
    #[test]
    fn not_hoed_yet() {
        assert_eq!(Slot::default().minded(), 1.0);
        assert_eq!(Slot { days: 10, care: 5.0, ..Slot::default() }.minded(), 0.5);
    }
}
