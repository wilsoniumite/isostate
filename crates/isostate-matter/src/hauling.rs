//! Hauling by hand from physics (a stub of the era's hooks, docs/designs/matter-era.md; its owner fills it):
//! for each row, the hours a person would spend about 1750 moving, lifting off and breaking by hand the
//! tonnes the row moves for each unit of its main good, read from the masses it takes, gives and throws
//! away, its kind's lead inside the works and its kind's sourced re-handlings. It fills the class `haul`
//! of `tasks::split`. Lifting and pumping stay with the row's work input (energy, bought from muscle or
//! engines), so nothing here counts them. Asleep behind `p.era.hand`: nothing reads it until the hand
//! pass does.

use crate::menu::Menu;
use crate::principles::Principles;
use crate::Data;

/// Each row's hand haul hours for one unit of its main good (not a unit of the row's activity: rows are
/// scaled at `Menu::add_row`, so divide by `Row::out_of(row.main)` to have them per unit of activity), a
/// side table beside `m.rows`. The stub: nought for every row. matter-haul fills it; matter-tend's
/// `tasks::split` builds on this one signature.
pub fn haul_hours(m: &Menu, d: &Data, pr: &Principles) -> Vec<f64> {
    let _ = (d, pr);
    vec![0.0; m.rows.len()]
}
