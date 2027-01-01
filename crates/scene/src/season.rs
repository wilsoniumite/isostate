//! What the time of the year has made of the land: one map of the whole region, and none of it in the patches.
//!
//! Snow, drought, ice, leaves and blossom are told here for a spot every few hundred metres. The drawing lays the map of the
//! last week or month and that of the next on the card and goes evenly from the one to the other. So the land changes
//! at once wherever one looks, however many patches are in view, and no edge of a patch or a tract shows in it.
//!
//! The economy reckons by the tract. On the ground the weather of one runs into that of the next, and snow lies by height:
//! so the map says how near to snow it is at the mean height of the land round about, and how high that is, and whoever
//! draws a spot knows how much higher it lies.

use crate::When;
use crate::fields::crops::is_today;
use crate::ground::grain::Patches;
use crate::woods::{AWAKE_C, WAVE_M};
use crate::water::by_month;
use base::*;
use land::Tract;
use rayon::prelude::*;
use record::Sight;

/// How far round a spot the land has a say in its weather.
const REACH_M: f64 = 2500.0;
/// Metres from one spot of the map to the next, unless that would be more spots a side than `MOST`.
const STEP_M: f64 = 400.0;
const MOST: f64 = 512.0;
/// So much warmer than where snow begins to lie it is where it lies all over.
const SNOW_IN_C: f32 = 4.5;
/// It grows colder by so much with each metre of height: 6.5 degrees in a thousand.
const COLDER_C_M: f32 = 0.0065;
/// By so much the land is nearer to snow with each metre, in the measure of [`COLD`].
pub const SNOW_A_METRE: f32 = COLDER_C_M / SNOW_IN_C;

/// Places in the rows of the map. In the first: how near to snow it is, 0 where it begins to lie and 1 where it lies all
/// over, further down and further up as well; at which height that holds, metres; how much there can be at the most, for
/// where it is dry it is thin however cold; and how bleached the grass is, 0 to 1.
pub const COLD: usize = 0;
pub const HEIGHT: usize = 1;
pub const MOST_SNOW: usize = 2;
pub const DROUGHT: usize = 3;
/// In the second: how warm the last weeks were over the sea, and over rivers and lakes, °C; which share of the trees that
/// shed their leaves have them; and which share has turned.
pub const SEA_C: usize = 4;
pub const FRESH_C: usize = 5;
pub const LEAVES: usize = 6;
pub const TURNED: usize = 7;
/// In the third: months since it grew warm enough for leaves (below nought before that, and no more than three); and how dusty
/// a dirt road is, 0 to 1.
pub const AWAKE: usize = 8;
pub const DUST: usize = 9;
pub const HOW_MANY: usize = 12;

pub type Air = [f32; HOW_MANY];

/// Far out at sea, where nobody has looked: open water, and no snow.
const NOWHERE: Air = [-1.0, 0.0, 0.0, 0.0, 15.0, 15.0, 1.0, 0.0, 3.0, 0.0, 0.0, 0.0];

/// The map. Spots lie in rows from the north-west, `step_m` apart, the first half a step from the corner.
#[derive(Clone, Debug)]
pub struct Airs { pub from: [f64; 2], pub step_m: f64, pub wide: usize, pub high: usize, pub spots: Vec<Air> }

/// Where trees come first, and where there are any only if woods cover nearly all: a number for every spot of the land, in 255ths. There is
/// wood where the share under trees is more. It is the same that the woods near by are cut out by, and the same for ever. It covers
/// what the map of the weather does.
#[derive(Clone, Debug)]
pub struct Grain { pub wide: usize, pub high: usize, pub spots: Vec<u8> }

impl Grain {
    /// So many spots to one of the map of the weather, each way.
    const FINER: usize = 4;
    pub fn even() -> Grain { Grain { wide: 1, high: 1, spots: vec![255] } }
    /// `like` says where.
    pub fn of(like: &Airs) -> Grain {
        let (wide, high, step) = (like.wide * Grain::FINER, like.high * Grain::FINER, like.step_m / Grain::FINER as f64);
        let order = Patches::over([like.from[0], like.from[1] - high as f64 * step, like.from[0] + wide as f64 * step, like.from[1]], WAVE_M, key_of("woods"));
        let mut spots = vec![0u8; wide * high];
        spots.par_chunks_mut(wide).enumerate().for_each(|(j, row)| for (i, s) in row.iter_mut().enumerate() {
            *s = (order.at([like.from[0] + (i as f64 + 0.5) * step, like.from[1] - (j as f64 + 0.5) * step]) * 255.0).round() as u8;
        });
        Grain { wide, high, spots }
    }
}

/// What the whole land wears at a time, and how long it takes to come to that.
#[derive(Clone, Debug)]
pub struct Season {
    /// Another for each.
    pub number: u64,
    /// Months since the first of January as the north has it, 0 to 12: six on in the south.
    pub month: f32,
    /// Is it the south, where the sun shines from the north?
    pub south: bool,
    /// Seconds from the last of them to this one: as long as it is until the next.
    pub over_s: f32,
    pub airs: std::sync::Arc<Airs>,
    pub grain: std::sync::Arc<Grain>,
}

impl Season {
    /// The same everywhere and all the time, for sheets on which single things are judged.
    pub fn even(snow: f32, season: f32) -> Season {
        let air = Air::from(std::array::from_fn(|k| match k { COLD | MOST_SNOW => snow, _ => NOWHERE[k] }));
        Season { number: 1, month: season * 12.0, south: false, over_s: 0.0, airs: std::sync::Arc::new(Airs { from: [-1.0e5, 1.0e5], step_m: 2.0e5, wide: 1, high: 1, spots: vec![air] }), grain: std::sync::Arc::new(Grain::even()) }
    }
}

impl Airs {
    /// `when` holds the season that is shown, which may be held still while the years go on.
    pub fn of(sight: &Sight, when: When) -> Airs {
        let b = sight.land.region.outline.bounds();
        if b.lo.x > b.hi.x { return Airs { from: [0.0; 2], step_m: 1.0e5, wide: 1, high: 1, spots: vec![NOWHERE] }; }
        let ((w, s), (e, n)) = (b.lo.m(), b.hi.m());
        let step = STEP_M.max((e - w).max(n - s) / MOST);
        let (wide, high) = (((e - w) / step).ceil().max(1.0) as usize, ((n - s) / step).ceil().max(1.0) as usize);
        let today = is_today(sight, when);
        let month = when.season * 12.0;
        let all: Vec<([f64; 2], Air, bool)> = sight
            .land
            .tracts
            .iter()
            .filter(|(_, t)| t.into.is_empty())
            .map(|(id, t)| {
                let (x, y) = t.middle.m();
                ([(x - w) / step - 0.5, (n - y) / step - 0.5], air_of(t, month, sight.board.tracts.get(id).filter(|_| today).map(|l| l.snow)), t.is_water())
            })
            .collect();
        // What is at sea has no snow and no leaves, and land no surf: each is the mean of its own kind round about.
        let reach = (REACH_M / step).max(1.0);
        let mut spots = vec![NOWHERE; wide * high];
        const ROWS: usize = 16;
        spots.par_chunks_mut(wide * ROWS).enumerate().for_each(|(k, rows)| {
            let (first, many) = (k * ROWS, rows.len() / wide);
            let mut sums = vec![([0.0f32; HOW_MANY], [0.0f32; 2], 0.0f32, 0.0f32); rows.len()];
            for (at, air, wet) in &all {
                let (j0, j1) = ((at[1] - reach).ceil().max(first as f64), (at[1] + reach).floor().min((first + many) as f64 - 1.0));
                let (i0, i1) = ((at[0] - reach).ceil().max(0.0), (at[0] + reach).floor().min(wide as f64 - 1.0));
                if j0 > j1 || i0 > i1 { continue; }
                for j in j0 as usize..=j1 as usize {
                    for i in i0 as usize..=i1 as usize {
                        let (dx, dy) = ((i as f64 - at[0]) / reach, (j as f64 - at[1]) / reach);
                        let near = (1.0 - dx * dx - dy * dy) as f32;
                        if near <= 0.0 { continue; }
                        let weigh = near * near;
                        let sum = &mut sums[(j - first) * wide + i];
                        if *wet { for (s, v) in sum.1.iter_mut().zip([air[SEA_C], air[FRESH_C]]) { *s += v * weigh; } sum.3 += weigh; }
                        else { for (s, v) in sum.0.iter_mut().zip(air) { *s += v * weigh; } sum.2 += weigh; }
                    }
                }
            }
            for (spot, (land, water, dry, wet)) in rows.iter_mut().zip(sums) {
                if dry > 0.0 { *spot = land.map(|v| v / dry); }
                if wet > 0.0 { spot[SEA_C] = water[0] / wet; spot[FRESH_C] = water[1] / wet; }
            }
        });
        Airs { from: [w, n], step_m: step, wide, high, spots }
    }

    /// From what was shown `days` ago the land comes no faster to this than snow melts and leaves fall. The books know of a tract that it was
    /// white last week and is bare this week, and in a second of the picture that would be a blow. True if it has come to it everywhere.
    pub(crate) fn comes_from(&mut self, before: &Airs, days: f32) -> bool {
        /// By so much a day, in the measure of each.
        const A_DAY: [(usize, f32); 5] = [(COLD, 0.05), (LEAVES, 0.04), (TURNED, 0.04), (SEA_C, 0.5), (FRESH_C, 0.5)];
        if (self.wide, self.high, self.from) != (before.wide, before.high, before.from) { return true; }
        let mut there = true;
        for (now, was) in self.spots.iter_mut().zip(&before.spots) {
            for (k, by) in A_DAY {
                let off = now[k] - was[k];
                if off.abs() > by * days { now[k] = was[k] + (by * days).copysign(off); there = false; }
            }
        }
        there
    }

    /// Metres east and north on the region's sheet.
    pub fn at(&self, p: [f64; 2]) -> Air {
        let (x, y) = (((p[0] - self.from[0]) / self.step_m - 0.5) as f32, ((self.from[1] - p[1]) / self.step_m - 0.5) as f32);
        let (x, y) = (x.clamp(0.0, (self.wide - 1) as f32), y.clamp(0.0, (self.high - 1) as f32));
        let (i, j) = ((x as usize).min(self.wide.saturating_sub(2)), (y as usize).min(self.high.saturating_sub(2)));
        let (u, v) = (x - i as f32, y - j as f32);
        let of = |i: usize, j: usize| &self.spots[j.min(self.high - 1) * self.wide + i.min(self.wide - 1)];
        let (a, b, c, d) = (of(i, j), of(i + 1, j), of(i, j + 1), of(i + 1, j + 1));
        std::array::from_fn(|k| (a[k] * (1.0 - u) + b[k] * u) * (1.0 - v) + (c[k] * (1.0 - u) + d[k] * u) * v)
    }
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What the month makes of a tract. `snow` is the land's own figure on its own day; in a season held still it is what a usual
/// year has then.
fn air_of(t: &Tract, month: f32, snow: Option<f32>) -> Air {
    let (cold, most) = cold(t, month, snow);
    let (leaves, turned) = leaves(t, month);
    // Water follows the air by some weeks.
    let water = by_month(&t.warmth_c, month - 0.6);
    let mut air = NOWHERE;
    air[COLD] = cold;
    air[HEIGHT] = t.height_m;
    air[MOST_SNOW] = most;
    air[DROUGHT] = drought(t, month);
    air[SEA_C] = water;
    air[FRESH_C] = water;
    air[LEAVES] = leaves;
    air[TURNED] = turned;
    air[AWAKE] = awake(t, month);
    air[DUST] = dust(t, month);
    air
}

/// Snow on a tract, 0 to 1: the land's own figure on its own day, and else what a usual year has at that time.
pub(crate) fn snow(sight: &Sight, id: TractId, t: &Tract, when: When) -> f32 {
    let own = if is_today(sight, when) { sight.board.tracts.get(id).map(|l| l.snow) } else { None };
    let (cold, most) = cold(t, when.season * 12.0, own);
    cold.clamp(0.0, 1.0) * most
}

/// How near to snow a tract is, and how much there can be at the most.
fn cold(t: &Tract, month: f32, snow: Option<f32>) -> (f32, f32) {
    let (warm, wet) = (by_month(&t.warmth_c, month - 0.6), by_month(&t.rain_mm, month - 0.6));
    let (cold, wet) = ((1.0 - warm) / SNOW_IN_C, (wet / 25.0).clamp(0.0, 1.0));
    match snow.map(|s| s.clamp(0.0, 1.0)) {
        None => (cold.clamp(-1.0, 1.5), wet),
        // It tells no more of a tract without any snow than that it has none. Whether the hills above it are white goes by how warm it is.
        Some(s) if s <= 0.0 => (cold.clamp(-1.0, 0.0), wet),
        Some(s) if s >= 1.0 => (cold.clamp(1.0, 1.5), 1.0),
        Some(s) => (s / wet.max(s), wet.max(s)),
    }
}

/// How bleached the grass is, 0 to 1: rain of the last two months beside what the sun takes. It bleaches
/// and greens over weeks, and where one sees it rain it is green.
fn drought(t: &Tract, month: f32) -> f32 {
    let warm = by_month(&t.warmth_c, month - 0.3);
    let wet = [0.2, 0.8, 1.4, 2.0].map(|ago| by_month(&t.rain_mm, month - ago)).iter().sum::<f32>() / 4.0;
    let dry = (1.25 - (wet + 30.0 * t.wet) / (2.2 * warm.max(1.0))).clamp(0.0, 1.0) * (1.0 - 4.0 * crate::falls(by_month(&t.rain_mm, month))).max(0.0);
    dry * smooth(4.0, 8.0, warm)
}

/// How dusty a dirt road is, 0 to 1: what the sun takes in a month beside the rain that fell in it. Where the
/// two are even there is a shower every few days, and the road never dries. And where one sees it rain nobody
/// raises any.
fn dust(t: &Tract, month: f32) -> f32 {
    let (warm, wet) = (by_month(&t.warmth_c, month), by_month(&t.rain_mm, month - 0.2));
    if warm < 5.0 { return 0.0; }
    ((4.4 * warm - wet) / 60.0).clamp(0.0, 1.0) * (1.0 - 10.0 * crate::falls(wet)).max(0.0)
}

/// Which share of the trees that shed their leaves have them, and which share of the leaves has turned. Leaves come when the
/// days grow warm and go when they grow cold, and in a country without winter they fall in the dry months.
fn leaves(t: &Tract, month: f32) -> (f32, f32) {
    let now = by_month(&t.warmth_c, month - 0.4);
    let (coldest, warmest) = t.warmth_c.iter().fold((f32::MAX, f32::MIN), |(lo, hi), c| (lo.min(*c), hi.max(*c)));
    if coldest > 9.0 {
        // By the rain of four months, or a wet fortnight in the dry time would bring the leaves back. One bears less of it than the next.
        let rain = [3.0, 2.0, 1.0, 0.0].map(|ago| by_month(&t.rain_mm, month - ago)).iter().sum::<f32>() / 4.0;
        return ((rain / 12.0 - 1.0).clamp(0.0, 1.0).max(1.0 - smooth(11.0, 13.0, now)), 0.0);
    }
    // They turn on the last part of the way from summer down to the cold, which is short where the
    // summer is cool: there eleven degrees are as warm as it ever gets.
    let turns = (AWAKE_C + 0.4 * (warmest - AWAKE_C)).min(11.0);
    let falls_by = by_month(&t.warmth_c, month - 0.6) - by_month(&t.warmth_c, month + 0.6);
    (smooth(AWAKE_C - 1.3, AWAKE_C + 1.3, now), smooth(0.0, 1.5, falls_by) * smooth(turns + 1.6, turns - 0.8, now))
}

/// Months since it grew warm enough here for leaves, no more than three, and below nought before that. Nothing flowers sooner. The year of a
/// plant begins in the coldest month, for then nothing is in flower and the count may begin anew without anybody seeing it.
fn awake(t: &Tract, month: f32) -> f32 {
    const A_DAY: f32 = 1.0 / 30.0;
    let warm = |m: f32| by_month(&t.warmth_c, m) >= AWAKE_C;
    let coldest = (0..12).min_by(|a, b| t.warmth_c[*a].total_cmp(&t.warmth_c[*b])).unwrap_or(0) as f32 + 0.5;
    if warm(coldest) { return 3.0; }
    (0..360).map(|d| d as f32 * A_DAY).find(|d| warm(coldest + d)).map_or(-4.0, |d| ((month - coldest).rem_euclid(12.0) - d).clamp(-4.0, 3.0))
}

/// Is something in flower whose flowers open in the middle of this month? 0 to 1. The drawing asks the same (`in_flower` in
/// `common.wgsl`, where half of its weeks is half a month).
#[cfg(test)]
fn in_flower(month: f32, awake: f32, blooms: f32, half: f32) -> f32 {
    let off = ((month - blooms + 6.0).rem_euclid(12.0) - 6.0).min(awake - half - 0.4);
    1.0 - smooth(half * 0.7, half * 1.3, off.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn under(warmth_c: [f32; 12], rain_mm: [f32; 12]) -> Tract {
        Tract {
            key: Key(0), edge: Ring(Vec::new()), area_m2: 0, middle: Spot::default(), beside: Vec::new(), rock: RockId(0), soil: 0.5, slope: 0.0, height_m: 0.0, wet: 0.0, warmth_c, rain_mm,
            river: None, by_sea: false, old_land: 0, held: Vec::new(), homes: Vec::new(), from: None, since: Day(0), into: Vec::new(),
        }
    }
    const COLD_HILLS: [f32; 12] = [-9.0, -8.0, -4.0, 0.0, 4.0, 8.0, 10.0, 9.5, 6.0, 1.0, -4.0, -8.0];
    fn year() -> impl Iterator<Item = f32> { (0..360).map(|d| d as f32 / 30.0) }

    /// In cold high country the warmest month has ten degrees. The woods turned orange in July.
    #[test]
    fn leaves_turn_in_the_last_weeks_before_the_cold() {
        let cold = under(COLD_HILLS, [50.0; 12]);
        let days = |is: &dyn Fn((f32, f32)) -> bool| year().filter(|m| is(leaves(&cold, *m))).count();
        let (green, orange) = (days(&|(l, t)| l > 0.5 && t < 0.5), days(&|(l, t)| l > 0.5 && t >= 0.5));
        assert!(green > 2 * orange && orange > 7, "{green} days green, {orange} orange");
        assert!(leaves(&cold, 6.5).1 < 0.05 && leaves(&cold, 0.5).0 < 0.01);
    }

    /// Months that lie close to one another about what a tree can bear brought its leaves back between them.
    #[test]
    fn leaves_fall_once_in_a_dry_time() {
        let dry = under([22.0; 12], [90.0, 80.0, 60.0, 40.0, 21.0, 15.0, 20.0, 16.0, 19.0, 14.0, 35.0, 70.0]);
        for share in [0.3, 0.5, 0.8] {
            let has: Vec<bool> = year().map(|m| leaves(&dry, m).0 > share).collect();
            assert!((0..360).filter(|d| has[*d] != has[(d + 1) % 360]).count() <= 2, "{share}");
        }
    }

    /// An apple tree flowers in April, and where there is still snow then it waits for the warmth that brings its leaves.
    #[test]
    fn nothing_flowers_in_the_snow() {
        let (cold, mild) = (under(COLD_HILLS, [50.0; 12]), under([6.0, 7.0, 9.0, 11.0, 14.0, 17.0, 19.0, 19.0, 16.0, 13.0, 9.0, 7.0], [50.0; 12]));
        let out = |t: &Tract, m: f32| in_flower(m, awake(t, m), 3.5, 0.5) > 0.5;
        let first = |t: &Tract| year().position(|m| out(t, m)).expect("it flowers");
        for m in year() { assert!(!out(&cold, m) || leaves(&cold, m + 0.1).0 > 0.0, "{m}"); }
        // The first of April is the ninetieth day.
        assert!(first(&cold) > 120 && (80..104).contains(&first(&mild)), "{} {}", first(&cold), first(&mild));
        let icy = under([1.0; 12], [50.0; 12]);
        assert!(year().all(|m| !out(&icy, m)));
    }

    /// What was white last week and is bare in the books thaws for some weeks, and gets there.
    #[test]
    fn snow_takes_its_time() {
        let map = |cold: f32| { let mut a = (*Season::even(0.0, 0.5).airs).clone(); a.spots[0][COLD] = cold; a };
        let mut shown = map(1.0);
        let mut weeks = 0;
        loop {
            let mut next = map(-0.5);
            let there = next.comes_from(&shown, 7.0);
            assert!(next.spots[0][COLD] < shown.spots[0][COLD]);
            shown = next;
            weeks += 1;
            if there { break; }
        }
        assert!((4..8).contains(&weeks) && shown.spots[0][COLD] == -0.5, "{weeks}");
    }

    /// The hills over a valley without snow are white as soon as it is cold enough up there, and never in summer.
    #[test]
    fn snow_lies_by_height() {
        let t = under(COLD_HILLS, [50.0; 12]);
        let at = |month: f32, up: f32, own: Option<f32>| { let (c, most) = cold(&t, month, own); (c + up * SNOW_A_METRE).clamp(0.0, 1.0) * most };
        assert!(at(4.6, 0.0, Some(0.0)) == 0.0 && at(4.6, 900.0, Some(0.0)) > 0.3);
        assert!(at(7.6, 900.0, Some(0.0)) == 0.0);
        assert!((at(1.0, 0.0, Some(0.4)) - 0.4).abs() < 1e-5);
    }
}
