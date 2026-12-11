//! Plant as goods with a life (a stub of the era's hooks, docs/designs/matter-era.md; its owner fills it):
//! wear made and taken as a product, interest at r charged as hours, and what is built carried from
//! decade to decade. Asleep behind `p.era.plant`. Its build-time rows, which make `prod:plant:<key>` (the
//! plant of a works able to make one unit of its good a year, worn for a year) from a bill's goods and
//! building hours over its life, carry the template `plant`, whose kind `data/kinds.toml` already gives.

use crate::era::EraCtx;
use crate::history::Solve;
use crate::menu::Menu;
use crate::principles::Ctx;

/// The build part, from `era::build` under `p.era.plant`: a product and its row for each bill. The
/// stub: nothing.
pub fn build(c: &mut Ctx) {
    let _ = c;
}

/// The plant pass of the year's menu, the last of `era::menu_at`'s: each row with a bill takes its plant
/// product for each unit it makes in place of its plant hours, and its interest at `cx.s.r` on the bill's
/// value at the decade before's prices as hours. The stub: nothing.
pub fn year_pass(cx: &EraCtx, m: &mut Menu) {
    let _ = (cx, m);
}

/// Plant's part of the carry: installed plant, by whatever the owner keeps.
#[derive(Clone, Debug, Default)]
pub struct Carry {}

impl Carry {
    /// New plant for growth, as demand by good, or None. The stub: none.
    pub fn extra_demand(&self, cx: &EraCtx, m: &Menu) -> Option<Vec<f64>> {
        let _ = (cx, m);
        None
    }

    /// Told what the year did. The stub: nothing.
    pub fn after_year(&mut self, cx: &EraCtx, m: &Menu, s: &Solve) {
        let _ = (cx, m, s);
    }
}
