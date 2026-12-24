//! What the herds live on while no grass grows (design page 5: "hay decides how many live through
//! the winter").
//!
//! A pasture feeds a great many beasts in June. In February it feeds what still stands from
//! October, and beyond that a beast eats what was mown and led in for it. So a farmer counts his
//! hay, his straw and his clover before he counts his beasts, and keeps as many as those will carry
//! to the next grass, with what a neighbour can spare. Ground on which more hay is made carries more
//! of them, and that is what a meadow is worth to him, whether or not anybody buys hay
//! (`with_hay` in `choose`).
//!
//! Three things follow in the course of a year, and each has a place here.
//!
//! * As the growth comes to its end, the barn is looked at. If the summer was poor, the beasts that it will not
//!   carry go to the butcher now, while they are fat, and not in March when they are bones
//!   ([`Winters::carries`]). Meat is cheap in November for that reason.
//! * Beasts that find nothing where they stand walk to where something grows: up to the hills in
//!   summer, down to the valley in winter, after the rains in a dry country. All tracts of a town
//!   lie within a day or two of each other, and whose grass is left over lets others have it
//!   ([`walk`]).
//! * What the walking has saved of the winter's hay is remembered, and next year so many more are
//!   kept.

use crate::Fields;
use crate::choose::Verdict;
use crate::given::*;
use crate::grow::Side;
use crate::lay::{Lay, Place};
use crate::plot::*;
use crate::soil::{self, SoilRules};
use crate::town::TownFarm;
use crate::week::Rows;
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// What the farms of a town know of their winters.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Winters {
    /// The part of what some tracts have too little of that others have to spare.
    pub lent: f32,
    /// The part of the herds that the barn will carry to the next grass.
    pub carries: f32,
    /// Months without grass between now and the next hay, on the tract with most beasts.
    pub bare: f32,
    /// Today: the part of what herds do not find where they stand that they find by walking, and the
    /// part of the grass left over elsewhere that this takes.
    pub finds: f32,
    pub visited: f32,
    /// Dry tonnes that they did not find where they stood in months without growth, and those of
    /// them that they found by walking, over about a year.
    pub lacked: f32,
    pub walked: f32,
    /// The part that the barn would carry by last week's count: `carries` is on its way there.
    pub aims: f32,
    /// When it was last told of that beasts were killed for want of hay.
    pub told: Day,
}
impl Default for Winters {
    fn default() -> Self { Self { lent: 0.0, carries: 1.0, bare: 0.0, finds: 0.0, visited: 0.0, lacked: 0.0, walked: 0.0, aims: 1.0, told: Day(i32::MIN / 2) } }
}

impl Winters {
    /// Of what grass does not give where they stand, the part that a year's walking finds elsewhere.
    pub fn moves(&self) -> f64 { if self.lacked > 1.0 { (self.walked / self.lacked).clamp(0.0, 0.9) as f64 } else { 0.0 } }
}

/// Hectares of grass that beasts have on a tract, counted as good pasture. `crowd` says how many
/// times too many stand on a common.
pub fn grazing(g: &Ground, turf: f32, crowd: f64) -> f64 {
    let turf = (0.35 + 0.65 * turf) as f64;
    (g[PASTURE] as f64 + g[COMMON] as f64 * crowd + 0.2 * g[PLOUGH] as f64 + 0.3 * g[MEADOW] as f64) * turf
}

/// Dry tonnes that as many beasts as the summer feeds want from the barn in a usual winter.
pub fn wants(look: &Look, p: &Place, tf: &TownFarm, grazing: f64) -> f64 {
    let winter = (p.winter as f64).min(0.95);
    // In the months of growth they eat what grows in them, and in the others as much a month.
    let a_summer = grazing * p.grass as f64 * look.given(&GRASS_EATEN);
    a_summer * winter / (1.0 - winter) * (1.0 - look.given(&FOGGAGE)) * (1.0 - tf.winters.moves())
}

/// Dry tonnes of hay, straw and the like that a tract brings in in a usual year, as it is sown.
#[allow(clippy::too_many_arguments)]
pub fn brings(look: &Look, rules: &SoilRules, lay: &Lay, tf: &TownFarm, i: usize, works: [f64; 3], soil: &Soil, g: &Ground, plan: impl Iterator<Item = (u16, f64)>, hay: Option<u16>) -> f64 {
    let sown = plan.map(|(c, share)| (c, share * g[PLOUGH] as f64));
    let mown = hay.map(|c| (c, g[MEADOW] as f64));
    let mut sum = 0.0;
    for (c, ha) in sown.chain(mown).filter(|x| x.1 > 0.01) {
        let crop = &lay.crops[c as usize];
        let fodder = |list: &[(u16, f32)]| -> f64 {
            list.iter().filter_map(|(k, dry)| crop.gives.iter().enumerate().find(|(_, g)| g.0 == *k).map(|(n, g)| (g.1 * dry) as f64 * if n == 0 { 1.0 } else { look.given(&STRAW_SPARED) })).sum()
        };
        let each = fodder(&lay.rough);
        if each <= 0.0 { continue; }
        sum += ha * each * soil::bears(rules, lay, i, works, soil, c as usize, tf.yields.get(c as usize).copied().unwrap_or(1.0) as f64).tonnes;
    }
    sum
}

/// What a farmer means to sow: crop, and the share of his ploughland.
pub fn sown(farm: &Farm) -> impl Iterator<Item = (u16, f64)> + '_ { farm.plan.iter().filter(|p| p.0 != NONE).map(|p| (p.0, p.1 as f64)) }

/// The part of the beasts that the summer's grass would feed which the winter's barn feeds too.
pub fn carried(wants: f64, has: f64, lent: f64) -> f64 {
    if wants <= 0.0 || has >= wants { return 1.0; }
    ((has + (wants - has) * lent) / wants).clamp(0.0, 1.0)
}

/// The part of the beasts that his summer's grass would feed which each farmer of a country that is
/// being laid out can keep through the winter, by tract. Everybody lends what he has over, as they
/// have always done.
pub(crate) fn first(f: &Fields, look: &Look, rules: &SoilRules, minds: &[Verdict]) -> Vec<f32> {
    let lay = &f.lay;
    let each: Vec<[f64; 2]> = minds
        .par_iter()
        .map(|v| {
            let (i, tf) = (v.tract, &f.towns[v.town]);
            let g = &f.ground[i];
            let plan = v.plan.iter().filter(|p| p.0 != NONE).map(|p| (p.0, p.1 as f64));
            [wants(look, &lay.place[i], tf, grazing(g, f.lives[i].turf, 1.0)), brings(look, rules, lay, tf, i, f.farms[i].works(tilled(g)), &f.soils[i], g, plan, v.hay)]
        })
        .collect();
    let mut sums = vec![[0.0f64; 2]; f.towns.len()];
    for (v, [wants, has]) in minds.iter().zip(&each) { sums[v.town][(has <= wants) as usize] += (has - wants).abs(); }
    let mut out = vec![1.0f32; f.farms.len()];
    for (v, [wants, has]) in minds.iter().zip(&each) {
        let [over, short] = sums[v.town];
        out[v.tract] = carried(*wants, *has, if short > 0.0 { (over / short).min(1.0) } else { 1.0 }) as f32;
    }
    out
}

/// Dry tonnes of what a farmer has to spare and what he is short of, over all tracts of a town.
fn spare(look: &Look, rows: &Rows, tf: &TownFarm, list: &[u32]) -> [f64; 2] {
    let lay = rows.lay;
    let rules = SoilRules::of(look.givens);
    let mut out = [0.0f64; 2];
    for i in list.iter().map(|i| *i as usize) {
        let g = &rows.ground[i];
        if farmed(g) <= 0.05 { continue; }
        // On the waste stand half as many again as one owner would keep there, about; the other rights
        // on a common are counted.
        let crowd = if tf.common_open { 1.0 + look.given(&WASTE) * 0.5 } else { 1.0 };
        let wants = wants(look, &lay.place[i], tf, grazing(g, rows.lives[i].turf, crowd));
        let plan = sown(&rows.farms[i]);
        let hay = Some(rows.slots[i][HAY].crop).filter(|c| *c != NONE);
        let has = brings(look, &rules, lay, tf, i, rows.farms[i].works(tilled(g)), &rows.soils[i], g, plan, hay);
        out[if has > wants { 0 } else { 1 }] += (has - wants).abs();
    }
    out
}

/// Once a week. `need` is what the herds would want from the barn until the next hay if they
/// found nothing outside, and `has` what lies in it and in the ricks, both in dry tonnes. `ends` says
/// that the grass will have stopped growing by the time in which a herd can be brought down.
pub(crate) fn week(look: &Look, rows: &Rows, tf: &mut TownFarm, list: &[u32], need: f32, has: f32, ends: bool) {
    let [over, short] = spare(look, rows, tf, list);
    // The plough teams stand in the same barns and eat there all the year round.
    let over = (over - teams_eat(rows.lay, tf)).max(0.0);
    let lent = if short > 0.0 { (over / short).min(1.0) } else { 1.0 } as f32;
    let mut w = tf.winters;
    w.lent = if tf.began == Some(look.day) { lent } else { w.lent + (lent - w.lent) * 0.1 };
    let outside = look.given(&FOGGAGE).max(w.moves()) as f32;
    let need = need * (1.0 - outside);
    // On its first day a farm has not looked into its barn yet.
    let looked = tf.began.is_some_and(|b| look.day - b >= 7);
    // And while there is grass for them outside nobody kills a beast because of next winter: it is
    // growing fat on what costs nothing.
    let carries = if w.bare < 1.0 || need <= 0.0 || !looked || !ends { 1.0 } else { (has / need).clamp(0.05, 1.0) };
    w.aims = carries;
    w.carries += (carries - w.carries) * if carries < w.carries { 0.5 } else { 0.2 };
    if w.carries > 0.97 { w.carries = 1.0; }
    tf.winters = w;
}

/// Dry tonnes of hay and straw that the teams of a town's farms eat in a year.
fn teams_eat(lay: &Lay, tf: &TownFarm) -> f64 {
    let of = |(job, tool, part): (usize, crate::tools::Tool, f32)| {
        let Some(h) = lay.helpers.get(tool.helper as usize) else { return 0.0 };
        let hours = tf.yearly[job] * part * h.share / tool.does.max(1e-6);
        let dry = |g: GoodId| lay.good(g).and_then(|k| lay.rough.iter().find(|r| r.0 == k)).map_or(0.0, |r| r.1);
        h.burns.iter().map(|(g, n)| (hours * n * dry(*g)) as f64).sum::<f64>()
    };
    (0..crate::tools::JOBS).flat_map(|job| tf.using(job).map(move |(tool, part)| (job, tool, part))).map(of).sum()
}

/// So many beasts killed before a winter that a town talks of it, when it is clear how many, and not
/// twice in one winter.
pub(crate) fn tell(look: &Look, town: TownId, tf: &mut TownFarm, tray: &mut Tray) {
    let w = &mut tf.winters;
    if w.carries > 0.8 || w.aims < w.carries - 0.03 || look.day - w.told < 300 { return; }
    w.told = look.day;
    tray.tell(Happening {
        day: look.day,
        what: What::HarvestPoor,
        of: vec![Thing::Town(town)],
        at: look.board.towns.get(town).map(|t| t.middle),
        said: Said::new("fields.winter.culled").with(Arg::Town(town)).with(Arg::Number((1.0 - w.carries) as f64, Unit::Share)),
        because: Some(Said::new("fields.because.hay")),
        weight: (1.0 - w.carries) * 1.5,
    });
}

/// What the day has told: how much the herds of a town did not find where they stood, and how much
/// grass was left over on other tracts. Tomorrow they walk there.
pub(crate) fn walk(tf: &mut TownFarm, d: &Side) {
    let w = &mut tf.winters;
    w.lacked += d.winter[0] - w.lacked / DAYS as f32;
    w.walked += d.winter[1] - w.walked / DAYS as f32;
    // Whoever has grass to spare lets others onto half of it: he will want it himself.
    let there = 0.5 * d.spare;
    let finds = if d.lacked > 1e-6 { (there / d.lacked).min(1.0) } else { 0.0 };
    // A herd is a week on its way, and does not turn round because of one day.
    w.finds += (finds - w.finds) / 7.0;
    w.visited = if d.spare > 1e-6 { (w.finds * d.lacked / d.spare).min(1.0) } else { 0.0 };
}
