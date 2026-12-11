//! Carting from the pit or the face to the works or to water, pipelines, and carriage's journey back (a
//! stub of the era's hooks, docs/designs/matter-era.md; its owner fills it). Asleep behind `p.era.carting`
//! and `p.era.back`. The rows it writes (a lead's carriage by each mode, a pipeline's) carry the class
//! `carriage`, so they take carriage's own kind in `data/kinds.toml`.

use crate::principles::Ctx;

/// The build part, from `era::build` under `p.era.carting` or `p.era.back` (read them as
/// `c.s().era.carting` and `c.s().era.back`): leads, pipelines and the journey back. The stub: nothing.
pub fn build(c: &mut Ctx) {
    let _ = c;
}
