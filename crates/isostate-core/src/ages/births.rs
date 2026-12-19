//! Births by cohort (docs/rules/births.md).
//!
//! Each year a town's births are read from its women of 15 to 44, the
//! schooling each of their cohorts carries, and the living each grew up in:
//!
//! - `births = sum over ages 15 to 44 of half the age's people x tfr_a / 30`;
//! - `tfr_a = max(0, [(1 - k_a) x R0 x lift + k_a x low] x (1 + RISE x (1 - raised_a / y)))`,
//!   the children a woman of that age would have over her thirty years at
//!   this year's rates;
//! - `R0` the children a woman that replace a people at a bare living with
//!   nothing known of medicine, computed from the hazards (`r0`);
//! - `low = TFR_LOW x r0(the town's hazards) / r0(a rich country's)`, the
//!   schooled way's children a woman where the town dies as it does: as many
//!   live to have children of their own as `TFR_LOW`'s did where it was read
//!   (`low`);
//! - `y` the town's baskets a head this year, after house rent and the rate
//!   on pay, and `raised_a` the living the women of that age grew up in: the
//!   town's running mean of `y` (`ybar`, a tenth of the way to each year's,
//!   so mostly their childhood) in the year their cohort turned fifteen,
//!   carried for life (`Carried::raised`). A people living as it grew
//!   up has `R0` children a woman in the old way and `TFR_LOW` in the
//!   schooled way; living better, more, by at most `RISE`; living worse, fewer;
//! - `lift = 1 + frontier.births x` the town's share of free land, weighed by
//!   how far it lives off its land (`frontier::year`);
//! - `k_a = ramp(school_a, 3, 9)`, how far the women of that age, by their own
//!   years of school, have gone from the old way of having children to the new.
//!
//! Every number is written with its source in docs/rules/births.md, which
//! says how each was come by: read before any island was played under births,
//! tuned, a judgement, or borrowed from schooling (the ten years of `ybar` and
//! the age of fifteen, which have no source of their own). The study that
//! chose this rule over a comparison with a fixed bare living is
//! docs/designs/births-compare.md at v0.6.0.

use isostate_globe::m;
use std::ops::Range;

use super::{Carried, Cohorts, GROUPS, SCHOOLED_AT};

/// The ages births are read from: 15 to 44.
pub const MOTHERS: Range<usize> = 15..45;

/// How far living better than one grew up lifts births, through earlier and
/// more marriage, and the most it can: England's gross reproduction rate rose
/// from a little over 2.0 to almost 3.0 from 1681 to the 1810s, nearly all of
/// it marriage, 0.9 x 0.44 (Wrigley, "Population growth: England,
/// 1680-1820", ReFRESH 1, 1985), read at the low end of the words. Here it is
/// the slope where the young live as they grew up, and `1 + RISE` the ceiling.
pub const RISE: f64 = 0.40;

/// Children a woman of a schooled people living as it grew up, where it dies
/// as a rich country does: the middle of the rich countries' 1.5 to 1.9 from
/// 1975 to 2020 (OECD; the World Bank's high-income group). Not a floor:
/// births move round it as the young live better or worse than they grew
/// up; and where a town dies sooner, its schooled women have more, so that as
/// many live (`low`).
pub const TFR_LOW: f64 = 1.7;

/// The years of a woman's schooling over which births go from the old way to
/// the new: below about 3 nearly every country has many children, above about
/// 9 every country has few (children a woman against women's mean years of
/// school, the UN's births and Barro and Lee's schooling, about 2010).
pub const RAMP: (f64, f64) = (3.0, 9.0);

/// The families' schooling, a line in the log of income through two points,
/// `(baskets a head, years of school)`: 2 years at 3 baskets and 5 at 8, so
/// 2.1 years more each time income doubles, with no cap (Morrisson and
/// Murtin's long run of years of school against Maddison's income a head,
/// 1870 to 1913, a basket a head about 400 dollars of 1990). Below the first
/// point, the first point's years.
pub const LINE: [(f64, f64); 2] = [(3.0, 2.0), (8.0, 5.0)];

/// The years of school a cohort's families give it at `y` baskets a head
/// (about the last ten years' income), on the log line (`LINE`).
pub fn school_line(y: f64) -> f64 {
    let [(y0, s0), (y1, s1)] = LINE;
    s0 + (s1 - s0) * (m::ln(y.max(1e-9) / y0) / m::ln(y1 / y0)).max(0.0)
}

/// How far a woman with `school` years has gone from the old way of having
/// children to the new, 0 to 1.
pub fn ramp(school: f64) -> f64 {
    ((school - RAMP.0) / (RAMP.1 - RAMP.0)).clamp(0.0, 1.0)
}

/// The children a woman that replace a people at hazards `h` (those of a bare
/// living with nothing known of medicine): with every age holding what one
/// year's births leave of it, the births the women of 15 to 44 must have to
/// make that year's births again. `60 / sum over 15..44 of l_a`, `l_a` the
/// survivors of one birth to age a (a half of the people are women, and a
/// woman's children are spread over thirty years).
pub fn r0(h: &[f64; GROUPS]) -> f64 {
    let n = super::stationary(h);
    60.0 * n[0] / n[MOTHERS].iter().sum::<f64>()
}

/// A rich country's hazards, those `TFR_LOW` was read at: fed full,
/// uncrowded, and every idea of medicine in `cures` (each idea's strengths)
/// known whole. Life at birth about 80, England and Wales's of 2017 to 2019
/// (docs/rules/people.md).
pub fn rich(ap: &super::AgesParams, y_still: f64, cures: &[[f64; 3]]) -> [f64; GROUPS] {
    let known: super::Known = cures.iter().map(|&k| (k, 1.0)).collect();
    super::hazards(ap, y_still, y_still * ap.food_full, 0.0, &known)
}

/// The schooled way's children a woman at hazards `h` (a town's this year):
/// `TFR_LOW` times the births that replace a people at `h` over those that
/// replace one at a rich country's (`rich`). A schooled family plans the
/// children it raises, not its births: where more die before they are grown
/// it has more, so that as many live to have their own as `TFR_LOW`'s did
/// (about 0.82 of what replaces a people, wherever it lives). The old way does
/// not answer to deaths: its `R0` is read at a bare living's whatever the
/// town knows, so medicine raises the old way's people, as it did in Europe
/// before births fell (R. Lee, "The demographic transition: three centuries
/// of fundamental change", Journal of Economic Perspectives 17, 2003: deaths
/// fell first, then births; from memory).
pub fn low(h: &[f64; GROUPS], rich: &[f64; GROUPS]) -> f64 {
    TFR_LOW * r0(h) / r0(rich)
}

/// What a town's births are read with this year, but its women.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fertility {
    /// The children a woman that replace a people at a bare living (`r0`).
    pub r0: f64,
    /// The schooled way's children a woman at the town's hazards this year (`low`).
    pub low: f64,
    /// The town's baskets a head this year, after house rent and the rate on
    /// pay: the living the young have now.
    pub y: f64,
    /// `1 + frontier.births x` the town's lifted share of free land.
    pub lift: f64,
}

impl Fertility {
    /// The children a woman of a cohort carrying `c` (its years of school and
    /// the living it grew up in) would have over her thirty years at this
    /// year's rates: `R0` in the old way and `low` in the schooled way
    /// where she lives as she grew up, both raised or lowered by `RISE` times
    /// how far she lives better or worse than that; never below nothing.
    pub fn children(&self, c: Carried) -> f64 {
        let k = ramp(c.school);
        // a cohort with no living carried (none should be) reads as living as it grew up
        let raised = if c.raised > 0.0 { c.raised } else { self.y };
        (((1.0 - k) * self.r0 * self.lift + k * self.low) * (1.0 + RISE * (1.0 - raised / self.y.max(1e-3)))).max(0.0)
    }
}

/// The year's births of a town's people `c`, and its women of 15 to 44 (half
/// the people of those ages): each age's women times its children a woman
/// over thirty.
pub fn births(c: &Cohorts, f: &Fertility) -> (f64, f64) {
    let (mut b, mut women) = (0.0, 0.0);
    for (age, _, n, carried) in c.each() {
        if MOTHERS.contains(&age) {
            b += 0.5 * n * f.children(carried) / MOTHERS.len() as f64;
            women += 0.5 * n;
        }
    }
    (b, women)
}

/// The women of 15 to 44 of a town's people `c`, and what they hold between
/// them of `y / raised` (the living now over the living each grew up in): a
/// watcher, read by nothing.
pub fn women_raised(c: &Cohorts, y: f64) -> (f64, f64) {
    let (mut women, mut held) = (0.0, 0.0);
    for (age, _, n, carried) in c.each() {
        if MOTHERS.contains(&age) && carried.raised > 0.0 {
            women += 0.5 * n;
            held += 0.5 * n * y / carried.raised;
        }
    }
    (women, held)
}

/// The watcher of births, read by nothing, after every other series: the
/// island's women's mean `y / raised`.
pub fn add_series(reg: &mut crate::observer::Series, _P: &crate::params::Params, n_months: usize) {
    reg.add("births_y_raised", "Living over upbringing", "ages", "ratio", n_months);
}

/// The watcher written into the year's twelve months.
pub fn write_series(st: &mut crate::state::State, C: &crate::content::Content, year: i64, s: &super::YearSums) {
    if !st.series.index.contains_key("births_y_raised") {
        return;
    }
    let n_months = st.series.data.first().map_or(0, |d| d.len());
    let first = ((year - C.start_year) * 12).max(0) as usize;
    let v = if s.raised_women > 0.0 { s.raised_held / s.raised_women } else { f64::NAN };
    for t in first..(first + 12).min(n_months) {
        st.series.set("births_y_raised", t, v);
    }
}

/// The years of school of the parents of the cohort turning fifteen: those
/// whose ages, fifteen years ago, were the ages births are read from. Not a
/// number if there is nobody of those ages.
pub fn parents(c: &Cohorts) -> f64 {
    c.school_of(MOTHERS.start + SCHOOLED_AT..MOTHERS.end + SCHOOLED_AT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ages::{hazards, AgesParams, Carried};

    /// A cohort with `school` years, living as it grew up at `y`.
    fn as_raised(school: f64, y: f64) -> Carried {
        Carried { school, raised: y }
    }

    #[test]
    fn the_line_passes_through_its_two_points_and_gains_about_two_years_a_doubling() {
        assert!((school_line(3.0) - 2.0).abs() < 1e-12 && (school_line(8.0) - 5.0).abs() < 1e-12);
        assert_eq!(school_line(1.3), 2.0);
        let a_doubling = school_line(20.0) - school_line(10.0);
        assert!((a_doubling - 2.12).abs() < 0.01, "{a_doubling}");
        assert!((school_line(20.0) - 7.8).abs() < 0.05 && (school_line(50.0) - 10.6).abs() < 0.05);
    }

    #[test]
    fn r0_computes_to_4_15_on_the_still_peoples_hazards() {
        // the West tables at life 32, England about 1681, a people that stood
        // still; inside England's own 4.10 to 4.31 then (Wrigley 1985)
        let r = r0(&hazards(&AgesParams::game(), 1.3, 1.3, 0.0, crate::ages::NOTHING));
        assert!((r - 4.15).abs() < 0.005, "{r}");
    }

    #[test]
    fn a_still_people_at_a_bare_living_living_as_it_grew_up_holds_still() {
        // the stationary people of the bare living's hazards, every woman
        // carrying a living raised in equal to the living now: births are its deaths
        let ap = AgesParams::game();
        let h = hazards(&ap, 1.3, 1.3, 0.0, crate::ages::NOTHING);
        let n = crate::ages::stationary(&h);
        for y in [1.3, 4.0, 20.0] {
            let c = Cohorts::from_groups(1, n.clone(), vec![as_raised(2.0, y); n.len()]);
            let (b, _) = births(&c, &Fertility { r0: r0(&h), low: TFR_LOW, y, lift: 1.0 });
            let deaths: f64 = c.deaths(&h).iter().sum();
            assert!((b - deaths).abs() < 1e-14, "at {y}: {b} {deaths}");
        }
    }

    #[test]
    fn a_worse_living_lowers_births_and_a_better_one_raises_them_schooled_or_not() {
        for school in [2.0, 6.0, 10.0] {
            let at = |y: f64| Fertility { r0: 4.15, low: TFR_LOW, y, lift: 1.0 }.children(as_raised(school, 5.0));
            assert!(at(4.0) < at(5.0) && at(5.0) < at(6.5), "{school} years: {} {} {}", at(4.0), at(5.0), at(6.5));
        }
        // the schooled answer too: TFR_LOW is no floor
        let at = |y: f64| Fertility { r0: 4.15, low: TFR_LOW, y, lift: 1.0 }.children(as_raised(12.0, 10.0));
        assert!((at(10.0) - TFR_LOW).abs() < 1e-12);
        assert!(at(8.0) < TFR_LOW && at(12.0) > TFR_LOW);
        // the most living better can do is 1 + RISE; and never below nothing, however poor
        assert!((at(1e9) - TFR_LOW * (1.0 + RISE)).abs() < 1e-6);
        assert_eq!(at(0.5), 0.0);
    }

    #[test]
    fn the_schooled_way_keeps_as_many_living_however_a_town_dies() {
        let ap = AgesParams::game();
        // the content's three ideas of medicine (docs/rules/people.md)
        let cures = [[0.74, 0.43, 0.15], [1.04, 0.34, 0.08], [2.05, 1.01, 0.67]];
        let rich = rich(&ap, 1.3, &cures);
        let life = crate::ages::life_at_birth(&rich);
        assert!((life - 80.2).abs() < 0.3, "a rich country lives {life}");
        // where TFR_LOW was read, it is TFR_LOW; where more die, more are born
        assert!((low(&rich, &rich) - TFR_LOW).abs() < 1e-12);
        let fed = hazards(&ap, 1.3, 1.3 * ap.food_full, 0.0, crate::ages::NOTHING);
        let bare = hazards(&ap, 1.3, 1.3, 0.0, crate::ages::NOTHING);
        assert!(TFR_LOW < low(&fed, &rich) && low(&fed, &rich) < low(&bare, &rich));
        // and as many live to bear their own: low over the births that replace a people
        // is the same at every hazard, about 0.82
        for h in [rich, fed, bare] {
            let kept = low(&h, &rich) / r0(&h);
            assert!((kept - TFR_LOW / r0(&rich)).abs() < 1e-12 && (kept - 0.82).abs() < 0.02, "{kept}");
        }
    }

    #[test]
    fn children_a_woman_fall_with_schooling() {
        let on = Fertility { r0: 4.15, low: TFR_LOW, y: 6.0, lift: 1.0 };
        assert!(on.children(as_raised(6.0, 5.0)) < on.children(as_raised(4.0, 5.0)));
        // a cohort carrying no living reads as living as it grew up
        assert_eq!(on.children(Carried { school: 2.0, raised: 0.0 }), on.children(as_raised(2.0, 6.0)));
    }
}
