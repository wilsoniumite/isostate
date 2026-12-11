//! Machines take tasks as they come, by the game's copied tasks rule at the decade before's prices (a
//! stub of the era's hooks, docs/designs/matter-era.md; its owner fills it). Asleep behind `p.era.tasks`,
//! which turns `p.era.hand` on too.

use crate::era::EraCtx;
use crate::history::Solve;
use crate::menu::Menu;

/// The tasks pass of the year's menu, after the hand pass and before plant's: in each `schedule` row the
/// classes machines take leave its labour, and the machines' run, wear and minders join it. It changes
/// hours and inputs only. The stub: nothing.
pub fn tasks_pass(cx: &EraCtx, m: &mut Menu) {
    let _ = (cx, m);
}

/// Labour's part of the carry: machines bought as mechanisation grows, by whatever the owner keeps.
#[derive(Clone, Debug, Default)]
pub struct Carry {}

impl Carry {
    /// New machines for growth, as demand by good, or None. The stub: none.
    pub fn extra_demand(&self, cx: &EraCtx, m: &Menu) -> Option<Vec<f64>> {
        let _ = (cx, m);
        None
    }

    /// Told what the year did. The stub: nothing.
    pub fn after_year(&mut self, cx: &EraCtx, m: &Menu, s: &Solve) {
        let _ = (cx, m, s);
    }
}
