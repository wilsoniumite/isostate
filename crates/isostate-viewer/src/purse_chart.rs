//! The state's purse, at the foot of the island half of the Markets panel
//! (docs/rules/state.md): the rate on pay, and what the schools and the
//! pensions cost over the island's income, year by year from the run's first
//! act, with the treasury in months of its spending in the year on the clock.
//!
//! Read from the core's series (`state_rate`, `state_schools_share`,
//! `state_pensions_share`, `state_months_held`), which a game under the game's
//! rules since 20 November 2026 keeps; a run without them, or a clock before
//! its first act, draws nothing here.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use crate::chart::{self, Lines, INK_U8};
use crate::replay::{self, Replay};
use crate::ui::{text, CHEAPER, GOOD, INK, MUTED};

const CHART_W: f32 = 342.0;
/// The year on the clock the chart begins, counted from the run's first
/// year: the run's first act, the first year the rate on pay is above
/// nothing (under the default book no act is met before 1900, under history's
/// the first is the start's first line; docs/rules/state.md). None before it.
pub fn first_act(r: &Replay) -> Option<usize> {
    // (or the rate on rent's, under the tax on rent: docs/rules/state.md, "The rate on rent")
    let pay = replay::yearly(r, "state_rate").iter().position(|&v| v > 0.0);
    let rent = replay::yearly(r, "state_rent_rate").iter().position(|&v| v > 0.0);
    match (pay, rent) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

fn u8s(c: Color) -> [u8; 3] {
    let a = c.to_srgba().to_u8_array();
    [a[0], a[1], a[2]]
}

/// The four series from the first act, the year on the clock counted from
/// it, and its year: None in a run without them or before its first act.
pub struct Purse {
    pub rate: Vec<f32>,
    /// the rate on rent, empty in a run without it or that never taxed rent
    pub rent: Vec<f32>,
    pub schools: Vec<f32>,
    pub pensions: Vec<f32>,
    pub held: Vec<f32>,
    pub mark: usize,
    pub first_year: i32,
}

pub fn read(r: &Replay, k: usize) -> Option<Purse> {
    let from = first_act(r)?;
    if k < from {
        return None;
    }
    let cut = |name: &str| -> Vec<f32> { replay::yearly(r, name).into_iter().skip(from).collect() };
    let rate = cut("state_rate");
    let rent = cut("state_rent_rate");
    let rent = if rent.iter().any(|&v| v > 0.0) { rent } else { Vec::new() };
    let mark = k - from;
    if mark >= rate.len() {
        return None;
    }
    let schools = cut("state_schools_share");
    let pensions = cut("state_pensions_share");
    let mut held = cut("state_months_held");
    // record_month stores zero both when the treasury runs dry and when
    // there is no spending to divide by. Only the former is zero cover.
    let university = cut("state_university_share");
    for (i, months) in held.iter_mut().enumerate() {
        if *months == 0.0 && ![&schools, &pensions, &university].iter().any(|v| v.get(i).is_some_and(|&x| x > 0.0)) {
            *months = f32::NAN;
        }
    }
    Some(Purse { rate, rent, schools, pensions, held, mark, first_year: r.y0 + from as i32 })
}

/// The figure for a share: per cent to one place.
fn pct(v: f32) -> String {
    format!("{:.1}%", v * 100.0)
}

/// What the print of a script says of the purse in the year on the clock
/// (`purse: YEAR | rate .. | schools .. | pensions .. | held .. months`), or None.
pub fn said(r: &Replay, k: usize) -> Option<String> {
    let p = read(r, k)?;
    let at = |v: &[f32]| v.get(p.mark).filter(|x| x.is_finite()).copied();
    let share = |v: &[f32]| at(v).map_or_else(|| "none".to_string(), |x| format!("{x:.4}"));
    let held = at(&p.held).map_or_else(|| "none".to_string(), |x| format!("{x:.2} months"));
    Some(format!(
        "purse: {} | rate on pay {} | schools {} | pensions {} of income | held {held}",
        p.first_year + p.mark as i32,
        share(&p.rate),
        share(&p.schools),
        share(&p.pensions)
    ))
}

/// What the heading's tooltip says (docs/rules/state.md): the reserve is the rules' own, so no
/// number of months is written in it.
pub const PURSE_SAYS: &str = "Schools and pensions as shares of the region's income, with the tax on wages that pays for them. The rate is set each year to keep a reserve of the year's spending. The reserve is what the treasury holds, in months of spending.";

/// The chart, under the island's others, at the year `k` on the clock.
pub fn spawn(p: &mut ChildSpawnerCommands, f: &Handle<Font>, images: &mut Assets<Image>, r: &Replay, k: usize) {
    let Some(pu) = read(r, k) else { return };
    let at = |v: &[f32]| v.get(pu.mark).copied().unwrap_or(f32::NAN);
    let (c_rate, c_school, c_pens) = (INK_U8, u8s(CHEAPER), u8s(GOOD));
    let c_rent = u8s(crate::sandbox::HAND_INK);
    let ink = |c: [u8; 3]| Color::srgb_u8(c[0], c[1], c[2]);
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), margin: UiRect::top(Val::Px(12.0)), ..default() }).with_children(|col| {
        col.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, padding: UiRect::right(Val::Px(4.0)), ..default() }).with_children(|row| {
            row.spawn((text(f, "The state's purse", 15.0, INK), crate::ages_chart::heading_tip("The state's purse", PURSE_SAYS)));
            let held = at(&pu.held);
            let said = if held.is_finite() { format!("Mean reserve {held:.1} months") } else { "Mean reserve —".to_string() };
            row.spawn(text(f, &said, 13.0, MUTED));
        });
        col.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(12.0), padding: UiRect::left(Val::Px(4.0)), ..default() }).with_children(|keys| {
            let mut keyed = vec![("Tax on wages", at(&pu.rate), c_rate), ("Schools / income", at(&pu.schools), c_school), ("Pensions / income", at(&pu.pensions), c_pens)];
            if !pu.rent.is_empty() {
                keyed.insert(1, ("Tax on rent", at(&pu.rent), c_rent));
            }
            for (words, v, c) in keyed {
                keys.spawn(text(f, &format!("{words} {}", if v.is_finite() { pct(v) } else { "\u{2014}".into() }), 13.0, ink(c)));
            }
        });
        let mut lines: Vec<(&[f32], [u8; 3])> = vec![(&pu.rate[..], c_rate), (&pu.schools[..], c_school), (&pu.pensions[..], c_pens)];
        if !pu.rent.is_empty() {
            lines.push((&pu.rent[..], c_rent));
        }
        let c = Lines { width: CHART_W, height: 70.0, lines: &lines, mark: pu.mark, years: pu.rate.len(), first_year: pu.first_year, from_zero: true };
        chart::spawn_lines(col, f, images, &c, &pct);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The headings' tooltips keep the glossary's rules for a tooltip: three sentences at most,
    /// eighteen words each, none of the words kept out, and no path to a document.
    #[test]
    fn the_headings_tooltips_keep_the_rules() {
        for says in [PURSE_SAYS, crate::ages_chart::AGES_SAYS, crate::ages_chart::WORK_SAYS] {
            let sentences = crate::words::sentences(says);
            assert!(sentences.len() <= 3, "{says}");
            for s in sentences {
                assert!(s.split_whitespace().count() <= 18, "{s}");
            }
            assert_eq!(crate::words::kept_out_in(says), Vec::<&str>::new(), "{says}");
            assert!(!says.contains("docs/") && !says.contains(".md"), "{says}");
        }
    }

    #[test]
    fn zero_months_can_mean_the_last_penny_was_spent() {
        let mut r = replay::tiny(1900);
        r.series_names = ["state_rate", "state_schools_share", "state_pensions_share",
                          "state_months_held", "state_university_share"].map(String::from).to_vec();
        r.series_len = 12;
        r.series = vec![0.0; r.series_names.len() * 12];
        assert!(read(&r, 0).is_none());
        r.series[..12].fill(0.125);
        assert!(read(&r, 0).unwrap().held[0].is_nan());
        assert!(said(&r, 0).unwrap().ends_with("held none"));
        r.series[12..24].fill(0.125);
        assert!(said(&r, 0).unwrap().ends_with("held 0.00 months"));
        r.series[12..24].fill(0.0);
        r.series[48..60].fill(0.125);
        assert_eq!(read(&r, 0).unwrap().held[0], 0.0);
        assert!(read(&r, 1).is_none());
    }
}
