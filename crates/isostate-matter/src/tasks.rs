//! Each row's hours by the five classes of task, and the hand pass of the year's menu (a stub of the
//! era's hooks, docs/designs/matter-era.md; its owner fills it). The classes are the core's, in its order
//! (`data/tasks.toml`): haul, tend, clerk, judge and presence. Haul comes from `hauling::haul_hours`, tend,
//! clerk and judge from `tending::read`, presence from the row's kind (`kinds.rs`). A `schedule` row gets
//! its hand hours; a `keyed` row has its written labour split by class without changing its total.

use crate::era::EraCtx;
use crate::menu::Menu;

/// The five classes, in the core's order.
pub const CLASSES: [&str; 5] = ["haul", "tend", "clerk", "judge", "presence"];

/// A row's hours by class, in `CLASSES`' order.
pub type Split = [f64; 5];

/// Each row's hours by class for one unit of the row's activity (`Row.labour`'s unit: rows are scaled at
/// `Menu::add_row`), a side table beside `m.rows`. The stub: nought for every row.
pub fn split(cx: &EraCtx, m: &Menu) -> Vec<Split> {
    let _ = cx;
    vec![[0.0; 5]; m.rows.len()]
}

/// The hand pass of the year's menu, the first of `era::menu_at`'s, under `p.era.hand` (or `tasks`): a
/// `schedule` row's labour becomes the sum of its classes; `keyed` rows keep theirs. It changes hours
/// only. The stub: nothing.
pub fn hand_pass(cx: &EraCtx, m: &mut Menu) {
    let _ = (cx, m);
}
