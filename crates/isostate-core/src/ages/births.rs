//! Births by cohort (docs/rules/births.md).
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
//! - `lift = 1 + frontier.births x` the town's share of free land, weighed by
//!   how far it lives off its land (`frontier::year`);
//! - `k_a = ramp(school_a, 3, 9)`, how far the women of that age, by their own
//!   years of school, have gone from the old way of having children to the new
//!   (`people.school_cut`; off, `k_a` is nought).
//!
//! Every number is written with its source in docs/rules/births.md, each read
//! once before any island was played under it.
//!
//! A study's setting, `births.compare`, plays two other rules beside this one
//! (docs/designs/births-compare.md): `relative`, births comparing how the town
//! lives with how each age's women lived as they grew up, and `needs`, births
//! comparing what a child costs in wages with what it cost at a bare living.
//! With `today`, the default, nothing here moves.

use std::ops::Range;

use serde::{Deserialize, Serialize};

use super::{Carried, Cohorts, GROUPS, SCHOOLED_AT};

/// The ages births are read from: 15 to 44.
pub const MOTHERS: Range<usize> = 15..45;

/// How far living well lifts births at plenty, through earlier and more
/// marriage: England's children a woman rose about a third from the 1740s to
/// the 1810s as the age at marriage fell, and marriage carried about three
/// quarters of the rise (Wrigley and Schofield 1981; Wrigley, Davies, Oeppen
/// and Schofield 1997; docs/rules/births.md). Read with the bare living of the
/// 1740s (people-1's reading, which the game keeps: docs/rules/played.md).
pub const RISE: f64 = 0.25;

/// Children a woman where limiting births is complete: the middle of the rich
/// countries' 1.5 to 1.9 from 1975 to 2020 (OECD; the World Bank's high-income
/// group).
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

/// What births compare a wage to (docs/designs/births-compare.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Compare {
    /// Today's rule: income against a fixed bare living, `1 - (y_still / y)^ease`.
    #[default]
    Today,
    /// The young's living against the living they grew up in: `y` over the
    /// `raised` each cohort carries from fifteen.
    Relative,
    /// What a child costs in wages (its basket, its room, its mother's time)
    /// against what it cost at a bare living.
    Needs,
}

/// The study's setting: which rule births are read by, and today's `RISE`
/// made readable so that today's rule can be played on another reading of
/// the bare living (`still.toml`). The default is the game's rule, to the bit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BirthsParams {
    pub compare: Compare,
    /// Today's `RISE`, read only under `today`: 0.25 on the 1740s' reading,
    /// 0.40 on the still people's.
    pub rise: f64,
}

impl Default for BirthsParams {
    /// Today's rule, at today's `RISE`.
    fn default() -> BirthsParams {
        BirthsParams { compare: Compare::Today, rise: RISE }
    }
}

/// `relative`: the most that living better than one grew up can raise births,
/// through earlier and more marriage, on both readings: England's GRR rose
/// from 2.05 to 2.95 from 1681 to the 1810s, nine tenths of it marriage, 0.9 x
/// 0.44 (Wrigley, "Population growth: England, 1680-1820", ReFRESH 1, 1985).
pub const RISE_R: f64 = 0.40;

/// `needs`: the share of its mother's working time a child takes, priced at
/// the wage: British mothers' long-run child penalty of 44 per cent (the mean
/// of years 5 to 10 after a first child; Kleven, Landais, Posch, Steinhauer and
/// Zweimuller, AEA Papers and Proceedings 109, 2019) over about two children,
/// read as a fifth.
pub const TAU: f64 = 0.2;

/// `needs`: how far births answer a child's cost, a judgement inside the
/// elasticities of English births to the real wage (0.03 to 0.54, Crafts and
/// Mills 2020, Table 1; 0.44, Boyer 1989).
pub const E: f64 = 0.5;

/// `needs`: a child's cost in wages in the rich countries of 1975 to 2020,
/// where `TFR_LOW` was read: bread 0.02, home 0.07, time 0.2 (docs/designs/births-compare.md).
pub const C_REF: f64 = 0.30;

/// `needs`: a child's cost at a bare living, in wages: a head's basket over a
/// hand's wage there, plus its mother's time. `old_hands` is the old country's
/// hands a head (`who_works::old_country`), so the wage at a bare living is
/// `y_still / old_hands` baskets. No rent: the bare living has no towns.
pub fn c_still(y_still: f64, old_hands: f64) -> f64 {
    old_hands / y_still + TAU
}

/// `needs`: a child's cost in the town's wage, its three parts, all a month:
/// the bundle a head at the town's prices `p`, house rent a head `r`, and the
/// wage after the rate on pay `w`. `(bread, home, time)`.
pub fn cost(p: f64, r: f64, w: f64) -> (f64, f64, f64) {
    let w = w.max(1e-9);
    (p.max(0.0) / w, r.max(0.0) / w, TAU)
}

/// How a town's births are read this year, by the study's setting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    /// Today's: `R0 x (1 + rise x inc)` for the old way, `TFR_LOW` for the new.
    Today,
    /// `relative`, with the town's baskets a head this year.
    Relative { y: f64 },
    /// `needs`, with `(C_still / C)^e` for the old way and `(C_ref / C)^e` for the new.
    Needs { old: f64, new: f64 },
}

/// What a town's births are read with this year, but its women.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fertility {
    /// The children a woman that replace a people at a bare living (`r0`).
    pub r0: f64,
    /// `1 - (y_still / y)^ease`.
    pub inc: f64,
    /// `1 + frontier.births x` the town's lifted share of free land.
    pub lift: f64,
    /// Whether births fall with the women's schooling (`people.school_cut`).
    pub cut: bool,
    /// Today's `RISE` (`births.rise`).
    pub rise: f64,
    /// Which rule (`births.compare`).
    pub rule: Rule,
}

impl Fertility {
    /// Today's rule, at today's `RISE`.
    pub fn today(r0: f64, inc: f64, lift: f64, cut: bool) -> Fertility {
        Fertility { r0, inc, lift, cut, rise: RISE, rule: Rule::Today }
    }

    /// The children a woman of a cohort carrying `c` (its years of school, and
    /// under `relative` the living it grew up in) would have over her thirty
    /// years at this year's rates; never below nothing.
    pub fn children(&self, c: Carried) -> f64 {
        let k = if self.cut { ramp(c.school) } else { 0.0 };
        match self.rule {
            Rule::Today => ((1.0 - k) * self.r0 * (1.0 + self.rise * self.inc) * self.lift + k * TFR_LOW).max(0.0),
            Rule::Relative { y } => {
                // a cohort with no living carried (none should be) reads as living as it grew up
                let raised = if c.raised > 0.0 { c.raised } else { y };
                (((1.0 - k) * self.r0 * self.lift + k * TFR_LOW) * (1.0 + RISE_R * (1.0 - raised / y.max(1e-3)))).max(0.0)
            }
            Rule::Needs { old, new } => ((1.0 - k) * self.r0 * old + k * TFR_LOW * new) * self.lift,
        }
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
            b += 0.5 * n * f.children(carried) / MOTHERS.len() as f64;
            women += 0.5 * n;
        }
    }
    (b, women)
}

/// The women of 15 to 44 of a town's people `c`, and what they hold between
/// them of `y / raised` (the living now over the living each grew up in): the
/// study's watcher of `relative`, read by nothing.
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

/// The study's watchers, read by nothing, after every other series and only
/// under one of its two rules: under `relative` the island's women's mean `y /
/// raised`; under `needs` a child's cost in wages and its three parts, the
/// island's mean weighed by people.
pub fn add_series(reg: &mut crate::observer::Series, P: &crate::params::Params, n_months: usize) {
    if !super::played(P) {
        return;
    }
    match P.births.compare {
        Compare::Today => {}
        Compare::Relative => reg.add("births_y_raised", "Living over upbringing", "ages", "ratio", n_months),
        Compare::Needs => {
            reg.add("births_cost", "Child cost", "ages", "wages", n_months);
            reg.add("births_cost_bread", "Child cost, bread", "ages", "wages", n_months);
            reg.add("births_cost_home", "Child cost, home", "ages", "wages", n_months);
            reg.add("births_cost_time", "Child cost, time", "ages", "wages", n_months);
        }
    }
}

/// The study's watchers written into the year's twelve months.
pub fn write_series(st: &mut crate::state::State, C: &crate::content::Content, year: i64, s: &super::YearSums) {
    let n_months = st.series.data.first().map_or(0, |d| d.len());
    let first = ((year - C.start_year) * 12).max(0) as usize;
    let ratio = |a: f64, b: f64| if b > 0.0 { a / b } else { f64::NAN };
    let mut vals: Vec<(&str, f64)> = Vec::new();
    if st.series.index.contains_key("births_y_raised") {
        vals.push(("births_y_raised", ratio(s.raised_held, s.raised_women)));
    }
    if st.series.index.contains_key("births_cost") {
        let (bread, home) = (ratio(s.cost_bread, s.cost_people), ratio(s.cost_home, s.cost_people));
        vals.extend([("births_cost", bread + home + TAU), ("births_cost_bread", bread), ("births_cost_home", home), ("births_cost_time", TAU)]);
    }
    for (name, v) in vals {
        for t in first..(first + 12).min(n_months) {
            st.series.set(name, t, v);
        }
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

    /// A cohort with `school` years and nothing else carried.
    fn sch(school: f64) -> Carried {
        Carried { school, ..Carried::default() }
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
    fn r0_is_the_replacement_at_a_bare_living_and_holds_the_stationary_people() {
        let ap = AgesParams::game();
        let h = hazards(&ap, 1.3, 1.3, 0.0, crate::ages::NOTHING);
        let r = r0(&h);
        // 3.82 on single years at England's hazards of the 1740s (people-1's
        // reading; a growing people's own births stood 6 to 13 per cent above
        // it, docs/rules/played.md, "The bare living")
        assert!((r - 3.82).abs() < 0.01, "{r}");
        // the stationary people's births by the rule at a bare living are its deaths
        let n = crate::ages::stationary(&h);
        let c = Cohorts::from_groups(1, n.clone(), vec![sch(2.0); n.len()]);
        let f = Fertility::today(r, 0.0, 1.0, true);
        let (b, _) = births(&c, &f);
        let deaths: f64 = c.deaths(&h).iter().sum();
        assert!((b - deaths).abs() < 1e-14, "{b} {deaths}");
    }

    #[test]
    fn children_a_woman_fall_with_schooling_only_with_the_cut() {
        let on = Fertility::today(3.82, 0.8, 1.0, true);
        let off = Fertility { cut: false, ..on };
        assert_eq!(on.children(sch(2.0)), off.children(sch(2.0)));
        assert!((on.children(sch(9.0)) - TFR_LOW).abs() < 1e-12);
        assert!(on.children(sch(6.0)) < on.children(sch(4.0)));
        for s in [0.0, 3.0, 6.0, 12.0] {
            assert!(off.children(sch(s)) >= 3.82, "{s}");
        }
        // and never below nothing, however poor
        let poor = Fertility { inc: inc(1.3, 2.1, 0.2), ..on };
        assert_eq!(poor.children(sch(2.0)), 0.0);
    }

    /// The stationary people at a bare living under hazards `ap`, its births
    /// under `f` (given `R0`) with every woman carrying `carried`, and its deaths.
    fn still(ap: &AgesParams, f: impl Fn(f64) -> Fertility, carried: Carried) -> (f64, f64) {
        let h = hazards(ap, 1.3, 1.3, 0.0, crate::ages::NOTHING);
        let n = crate::ages::stationary(&h);
        let c = Cohorts::from_groups(1, n.clone(), vec![carried; n.len()]);
        let (b, _) = births(&c, &f(r0(&h)));
        (b, c.deaths(&h).iter().sum())
    }

    /// The still people's reading (docs/designs/still.toml).
    fn still_ages() -> AgesParams {
        AgesParams { hazard: [0.0349, 0.0222, 0.1095], food: [0.77, 0.57, 0.32], ..AgesParams::game() }
    }

    /// `needs`' rule at a child's cost `c`.
    fn needs_at(c: f64) -> Rule {
        Rule::Needs { old: (c_still(1.3, 0.498) / c).powf(E), new: (C_REF / c).powf(E) }
    }

    #[test]
    fn under_each_rule_a_still_people_at_a_bare_living_holds_still() {
        for ap in [AgesParams::game(), still_ages()] {
            let carried = Carried { school: 2.0, raised: 1.3 };
            // relative, with the young living as they grew up (raised = y)
            let (b, d) = still(&ap, |r| Fertility { rule: Rule::Relative { y: 1.3 }, ..Fertility::today(r, 0.0, 1.0, true) }, carried);
            assert!((b - d).abs() < 1e-14, "relative: {b} {d}");
            // needs, with the wage at the bare living's (x_still baskets a hand) and no rent: C is C_still
            let x_still = 1.3 / 0.498;
            let (bread, home, time) = cost(1.0, 0.0, x_still);
            let c = bread + home + time;
            assert!((c - c_still(1.3, 0.498)).abs() < 1e-12, "{c}");
            let (b, d) = still(&ap, |r| Fertility { rule: needs_at(c), ..Fertility::today(r, 0.0, 1.0, true) }, carried);
            assert!((b - d).abs() < 1e-14, "needs: {b} {d}");
        }
    }

    #[test]
    fn r0_is_4_15_on_the_still_peoples_reading_and_3_82_on_the_1740s() {
        let r = |ap: &AgesParams| r0(&hazards(ap, 1.3, 1.3, 0.0, crate::ages::NOTHING));
        assert!((r(&still_ages()) - 4.15).abs() < 0.005, "{}", r(&still_ages()));
        assert!((r(&AgesParams::game()) - 3.82).abs() < 0.005, "{}", r(&AgesParams::game()));
    }

    #[test]
    fn under_each_rule_a_worse_living_lowers_births_and_a_better_one_raises_them() {
        for school in [2.0, 6.0, 10.0] {
            // relative: the same upbringing, a worse and a better living now
            let rel = |y: f64| Fertility { rule: Rule::Relative { y }, ..Fertility::today(4.15, 0.0, 1.0, true) }.children(Carried { school, raised: 5.0 });
            assert!(rel(4.0) < rel(5.0) && rel(5.0) < rel(6.5), "relative, {school} years: {} {} {}", rel(4.0), rel(5.0), rel(6.5));
            // needs: the same prices and rent, a lower and a higher wage; and dearer rent
            let need = |w: f64, r: f64| {
                let (b, h, t) = cost(1.0, r, w);
                Fertility { rule: needs_at(b + h + t), ..Fertility::today(4.15, 0.0, 1.0, true) }.children(sch(school))
            };
            assert!(need(2.0, 0.3) < need(4.0, 0.3) && need(4.0, 0.3) < need(8.0, 0.3), "needs, {school} years");
            assert!(need(4.0, 0.8) < need(4.0, 0.2), "needs, {school} years, rent");
        }
        // the schooled answer too under both: no floor at TFR_LOW
        let rel = |y: f64| Fertility { rule: Rule::Relative { y }, ..Fertility::today(4.15, 0.0, 1.0, true) }.children(Carried { school: 12.0, raised: 10.0 });
        assert!(rel(8.0) < TFR_LOW && rel(12.0) > TFR_LOW);
    }

    #[test]
    fn today_reads_its_rise_and_at_the_default_is_the_game_to_the_bit() {
        let f = Fertility::today(3.82, 0.6, 1.2, true);
        let with = Fertility { rise: BirthsParams::default().rise, ..f };
        for s in [0.0, 2.0, 5.0, 9.0] {
            assert_eq!(f.children(sch(s)).to_bits(), with.children(sch(s)).to_bits());
            let by_hand = ((1.0 - ramp(s)) * 3.82 * (1.0 + 0.25 * 0.6) * 1.2 + ramp(s) * TFR_LOW).max(0.0);
            assert_eq!(f.children(sch(s)).to_bits(), by_hand.to_bits());
        }
        assert!(Fertility { rise: 0.40, ..f }.children(sch(2.0)) > f.children(sch(2.0)));
    }
}
