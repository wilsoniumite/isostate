//! Tending, clerking and judging read from the process (a stub of the era's hooks,
//! docs/designs/matter-era.md; its owner fills it): for each row, the hours a person would spend about
//! 1750, or in its process's first years, minding the plant kept running and the charge held (tend),
//! weighing, entering and paying for the lots in and out (clerk), and assaying the inputs and drawing
//! what a template builds (judge). It fills those three classes of `tasks::split`. Asleep behind
//! `p.era.hand`.

use crate::era::EraCtx;
use crate::menu::Menu;

/// A row's hours in three of the five classes, for one unit of its main good (as `hauling::haul_hours`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tend {
    pub tend: f64,
    pub clerk: f64,
    pub judge: f64,
}

/// Each row's tend, clerk and judge hours for one unit of its main good, a side table beside `m.rows`.
/// A charge that needs a price (a fee as a share of a work's cost) reads the decade before's prices,
/// `cx.before.p`. The stub: nought for every row.
pub fn read(cx: &EraCtx, m: &Menu) -> Vec<Tend> {
    let _ = cx;
    vec![Tend::default(); m.rows.len()]
}
