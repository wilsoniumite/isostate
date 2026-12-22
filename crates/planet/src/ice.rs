//! Ice, in the cold ages and in the cold spells that close the making (design page 3).
//!
//! [`sheet`] says where it lies and how it moves, [`scour`] what it digs and drops, and
//! [`dust`] what the wind makes of the ground it leaves bare.
//!
//! While ice stands on the land, the water it is made of is missing from the sea. The
//! rivers then run on across the dry shelf to a lower shore and cut their last stretch
//! down to it. When the ice melts the sea comes back into those valleys, and a river that
//! met the sea on an open beach ends in a long sheltered inlet. Nothing here makes a
//! harbour; the fall and the return of the sea do.

pub(crate) mod dust;
pub(crate) mod scour;
pub(crate) mod sheet;

use crate::wear;
use crate::work::Work;

base::givens! { pub(crate) GIVENS:
    /// How much colder the whole ball was in the last cold spell.
    LAST_SPELL_C = 6.0, "°C", Unchecked, "Tierney and others 2020";
    /// How long rivers and ice are at work in one cold spell.
    SPELL_MY = 0.08, "million years", Unchecked, "the last cold spell lasted 100,000 years";
    /// How long, all together, ice lies on the land in a cold age.
    AGE_ICE_YEARS = 400000.0, "years", Chosen, "part of the cold spells of an age, the later ones wiping out the earlier";
}

/// The ice of a cold age, on whichever net the work has. `colder_c` is how much colder the
/// planet was at its coldest than the sky of the age says; the settings are already in it.
/// Leaves in `ice_m` the ice at its greatest, to be looked at.
pub(crate) fn round(work: &mut Work, colder_c: f64) {
    if work.net.is_empty() || work.height.len() != work.net.len() {
        return;
    }
    let colder_c = colder_c.max(0.0);
    let share = (colder_c / LAST_SPELL_C.value).min(1.5);
    let sea_low = work.sea_m - work.settings.sea_fall_m * share;
    ready(work);
    // What an earlier age left is half worn away by now.
    for mark in work.iced.iter_mut() {
        *mark *= 0.5;
    }
    let sheet = sheet::grow(work, colder_c, sea_low);
    scour::scour(work, &sheet, colder_c, AGE_ICE_YEARS.value, sea_low);
    work.ice_m = sheet.ice_m.iter().map(|m| *m as f64).collect();
}

/// The cold spells that close the making, as many as the settings say. In each the ice
/// grows, the sea falls, rivers cut down to the lower shore and ice digs; at the end the
/// sea is back, and `ice_m` is the ice of today.
pub(crate) fn last_spells(work: &mut Work) {
    if work.net.is_empty() || work.height.len() != work.net.len() {
        return;
    }
    ready(work);
    let strength = work.settings.ice_ages;
    if strength > 0.0 {
        for spell in 0..work.settings.ice_cycles {
            // No two were alike.
            let share = work.chance.why("how cold a spell is").nth(spell as i64).between(0.75, 1.2);
            let colder_c = LAST_SPELL_C.value * strength * share;
            let sea_low = work.sea_m - work.settings.sea_fall_m * share;
            let sheet = sheet::grow(work, colder_c, sea_low);
            let lies: Vec<bool> = sheet.ice_m.iter().map(|m| *m > 0.0).collect();
            wear::while_cold(work, SPELL_MY.value, sea_low, &lies);
            // The ice digs last, so that its hollows are not filled again at once. Those
            // of the spells before mostly are.
            scour::scour(work, &sheet, colder_c, SPELL_MY.value * 1.0e6, sea_low);
        }
        if work.settings.ice_cycles > 0 {
            let dust = dust::loess(work);
            for (p, metres) in dust.iter().enumerate() {
                work.height[p] += *metres as f64;
                work.loose_m[p] += *metres as f64;
            }
        }
    }
    work.ice_m = sheet::grow(work, 0.0, work.sea_m).ice_m.iter().map(|m| *m as f64).collect();
}

/// Whoever moved the work to another net may have left these empty.
fn ready(work: &mut Work) {
    let n = work.net.len();
    work.loose_m.resize(n, 0.0);
    work.wears.resize(n, 1.0);
    work.iced.resize(n, 0.0);
    work.ice_m.resize(n, 0.0);
}
