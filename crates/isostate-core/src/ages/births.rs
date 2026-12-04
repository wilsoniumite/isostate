//! Births by cohort, while the people are played (`people.played`;
//! docs/rules/births.md).
//!
//! Each year a town's births are read from its women of 15 to 44 and the
//! schooling each of their cohorts carries:
//!
//! - `births = sum over ages 15 to 44 of half the age's people x tfr_a / 30`;
//! - `tfr_a = max(0, (1 - k_a) x R0 x (1 + RISE x inc) x lift + k_a x TFR_LOW)`,
//!   the children a woman of that age would have over her thirty years at
//!   this year's rates;
//! - `R0` the children a woman that replace a people at a bare living with
//!   nothing known of medicine, computed from the hazards (`r0`);
//! - `inc = 1 - (y_still / y)^ease`, nought at a bare living, toward one at
//!   plenty, below nought under a bare living (fewer marry in hard years);
//! - `lift = 1 + FRONTIER x` the town's share of free land, weighed by how far
//!   it lives off its land (`frontier::year`);
//! - `k_a = ramp(school_a, 3, 9)`, how far the women of that age, by their own
//!   years of school, have gone from the old way of having children to the new
//!   (`people.school_cut`; off, `k_a` is nought).
//!
//! Every number is written with its source in docs/rules/births.md, each read
//! once (piece people-1, 3 December 2026) before any island was played under
//! it. They are constants, not settings, while the rows are not the game's:
//! a setting would change the game's parameters file with the switch off.

use std::ops::Range;

use super::{Cohorts, GROUPS, SCHOOLED_AT};

/// The ages births are read from: 15 to 44.
pub const MOTHERS: Range<usize> = 15..45;

/// How far living well lifts births at plenty, through earlier and more
/// marriage: from the people that stood still about 1681 (the bare living,
/// `R0`) to the 1810s England's GRR rose from slightly over 2.0 to almost 3.0
/// (2.05 to 2.95, 0.44), and marriage would have carried almost all of it,
/// births out of wedlock the small rest (nine tenths): 0.9 x 0.44 (Wrigley,
/// ReFRESH 1, 1985, on Wrigley and Schofield 1981; docs/rules/births.md).
pub const RISE: f64 = 0.40;

/// Children a woman where limiting births is complete: the middle of the rich
/// countries' 1.5 to 1.9 from 1975 to 2020 (OECD; the World Bank's high-income
/// group).
pub const TFR_LOW: f64 = 1.7;

/// The years of a woman's schooling over which births go from the old way to
/// the new: below about 3 nearly every country has many children, above about
/// 9 every country has few (children a woman against women's mean years of
/// school, the UN's births and Barro and Lee's schooling, about 2010).
pub const RAMP: (f64, f64) = (3.0, 9.0);

/// How far free land lifts births: about seven children a woman in the
/// colonies against about five in an old country (Franklin 1751; Yasuba 1962;
/// Easterlin 1976; colonial births of 45 to 55 a thousand; frontier.md).
pub const FRONTIER: f64 = 0.4;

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
    s0 + (s1 - s0) * ((y.max(1e-9) / y0).ln() / (y1 / y0).ln()).max(0.0)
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

/// What a town's births are read with this year, but its women.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fertility {
    /// The children a woman that replace a people at a bare living (`r0`).
    pub r0: f64,
    /// `1 - (y_still / y)^ease`.
    pub inc: f64,
    /// `1 + FRONTIER x` the town's lifted share of free land.
    pub lift: f64,
    /// Whether births fall with the women's schooling (`people.school_cut`).
    pub cut: bool,
}

impl Fertility {
    /// The children a woman with `school` years would have over her thirty
    /// years at this year's rates; never below nothing.
    pub fn children(&self, school: f64) -> f64 {
        let k = if self.cut { ramp(school) } else { 0.0 };
        ((1.0 - k) * self.r0 * (1.0 + RISE * self.inc) * self.lift + k * TFR_LOW).max(0.0)
    }
}

/// `1 - (y_still / y)^ease`: how far income lifts births, nought at a bare living.
pub fn inc(y_still: f64, ease: f64, y: f64) -> f64 {
    1.0 - (y_still / y.max(1e-3)).powf(ease)
}

/// The year's births of a town's people `c`, and its women of 15 to 44 (half
/// the people of those ages): each age's women times its children a woman
/// over thirty.
pub fn births(c: &Cohorts, f: &Fertility) -> (f64, f64) {
    let (mut b, mut women) = (0.0, 0.0);
    for (age, _, n, carried) in c.each() {
        if MOTHERS.contains(&age) {
            b += 0.5 * n * f.children(carried.school) / MOTHERS.len() as f64;
            women += 0.5 * n;
        }
    }
    (b, women)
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
    use crate::ages::{hazards, AgesParams, Carried, READ_FOOD, READ_HAZARD};

    #[test]
    fn the_line_passes_through_its_two_points_and_gains_about_two_years_a_doubling() {
        assert!((school_line(3.0) - 2.0).abs() < 1e-12 && (school_line(8.0) - 5.0).abs() < 1e-12);
        assert_eq!(school_line(1.3), 2.0);
        let a_doubling = school_line(20.0) - school_line(10.0);
        assert!((a_doubling - 2.12).abs() < 0.01, "{a_doubling}");
        assert!((school_line(20.0) - 7.8).abs() < 0.05 && (school_line(50.0) - 10.6).abs() < 0.05);
    }

    #[test]
    fn r0_is_the_replacement_at_a_bare_living_and_holds_the_stationary_people() {
        let ap = AgesParams { hazard: READ_HAZARD, food: READ_FOOD, ..AgesParams::game() };
        let h = hazards(&ap, 1.3, 1.3, 0.0, crate::ages::NOTHING);
        let r = r0(&h);
        // 4.15 on single years; the stationarity test: within the still
        // people's own children a woman, a GRR of 2.0 to 2.1 at 105 boys to
        // 100 girls, 4.10 to 4.31 (England about 1681; docs/rules/births.md)
        assert!((r - 4.15).abs() < 0.01, "{r}");
        assert!((4.10..=4.31).contains(&r), "{r}");
        // the stationary people's births by the rule at a bare living are its deaths
        let n = crate::ages::stationary(&h);
        let c = Cohorts::from_groups(1, n.clone(), vec![Carried { school: 2.0 }; n.len()]);
        let f = Fertility { r0: r, inc: 0.0, lift: 1.0, cut: true };
        let (b, _) = births(&c, &f);
        let deaths: f64 = c.deaths(&h).iter().sum();
        assert!((b - deaths).abs() < 1e-14, "{b} {deaths}");
    }

    #[test]
    fn children_a_woman_fall_with_schooling_only_with_the_cut() {
        let on = Fertility { r0: 3.82, inc: 0.8, lift: 1.0, cut: true };
        let off = Fertility { cut: false, ..on };
        assert_eq!(on.children(2.0), off.children(2.0));
        assert!((on.children(9.0) - TFR_LOW).abs() < 1e-12);
        assert!(on.children(6.0) < on.children(4.0));
        for s in [0.0, 3.0, 6.0, 12.0] {
            assert!(off.children(s) >= 3.82, "{s}");
        }
        // and never below nothing, however poor
        let poor = Fertility { inc: inc(1.3, 2.1, 0.2), ..on };
        assert_eq!(poor.children(2.0), 0.0);
    }
}
