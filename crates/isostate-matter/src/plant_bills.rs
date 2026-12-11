//! The kinds of plant behind matter's processes as bills of goods with a life and a least size (a stub
//! of the era's hooks, docs/designs/matter-era.md; its owner fills it with sourced bills). Nothing reads
//! a bill until `p.era.plant` is on.

use crate::menu::Menu;
use crate::principles::Principles;
use crate::Data;

/// One kind of plant's bill. Its unit: everything is for each unit of the row's own good made a year,
/// that is, the works' goods (renewals within its life included) and building hours over its capacity
/// in the row's own unit, so that `plant.rs` converts nothing.
#[derive(Clone, Debug, Default)]
pub struct Bill {
    /// the kind's name (`data/kinds.toml`), or `<kind>:<template>` where a bill is refined below a kind;
    /// matter-plant names its product `prod:plant:<key>`
    pub key: String,
    /// goods by key (as `data/inventions.toml` names them: `mat:KEY`, `prod:KEY`, `el:SYM` ...) and
    /// amount, for each unit of the row's good made a year
    pub goods: Vec<(String, f64)>,
    /// hours to build and erect, for each unit of the row's good made a year
    pub build_hours: f64,
    /// years the works stands
    pub life_years: f64,
    /// the least works at work in its time, units of the row's good a year
    pub least: f64,
    /// true where the bill is estimated rather than read from a source
    pub estimated: bool,
}

/// Every bill there is. The stub: none.
pub fn bills() -> Vec<Bill> {
    Vec::new()
}

/// Row `r`'s bill, by its kind (`kinds.rs`), refined by template or class where one kind holds works
/// of different make. The stub: none.
pub fn bill_for(m: &Menu, d: &Data, pr: &Principles, r: usize) -> Option<Bill> {
    let _ = (m, d, pr, r);
    None
}
