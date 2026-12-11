//! Wells drilled by the methods of their time (a stub of the era's hooks, docs/designs/matter-era.md; its
//! owner fills it). Asleep behind `p.era.drilling`. Its rows, which make `prod:drilling:<method>` (a metre
//! of well by each method), carry the template `drilling`, whose kind `data/kinds.toml` already gives;
//! the well rows it varies stay mine rows, whose kinds go by their deposit's method.

use crate::principles::Ctx;

/// The build part, from `era::build` under `p.era.drilling`. The stub: nothing.
pub fn build(c: &mut Ctx) {
    let _ = c;
}
