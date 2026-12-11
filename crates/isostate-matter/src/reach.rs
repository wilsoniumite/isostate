//! How deep a shaft, a pit and a well can go in each era (a stub of the era's hooks,
//! docs/designs/matter-era.md; its owner fills it with sourced reaches). Asked by
//! `history::capability_with` for a decade and by `era::step_capability` for a step, under
//! `p.era.reach`. A row's depth is `Req.depth_m` and how it is reached `Req.dug`; the capability's
//! `deepest_m` and `deepest_well_m` are what `Capability::allows` reads.

use crate::capability::Capability;
use crate::era::EraSettings;

/// Lay the deepest reach by year and method on a capability (`year` None: a capability named by no
/// year). The stub: nothing, so both reaches stay infinite.
pub fn limit(cap: &mut Capability, year: Option<i32>, s: &EraSettings) {
    let _ = (cap, year, s);
}
