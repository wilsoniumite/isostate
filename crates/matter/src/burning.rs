//! What burns, how well, and which fuel will do for which fire. How a fuel burns stands with
//! the good itself (`burns` in `facts/goods/`).

use crate::spine::draft::Draft;
use facts::{Burns, raw};
use std::collections::BTreeMap;

base::givens! { pub(crate) GIVENS:
    /// Soot and sulphur that a metal bears from the fire it is smelted in, raw coal being 1.
    /// Above it the metal is spoilt: iron smelted with raw coal cracks under the hammer,
    /// and so coal is baked to coke first (design page 6).
    CLEAN = 0.35, "smoke beside raw coal", Unchecked, "between coke, which serves, and brown coal, which does not";
}

/// How a good burns, if it is a fuel.
pub(crate) fn burns(good: &raw::Good) -> Option<Burns> {
    let fuel = good.burns.filter(|b| b.mj > 0.0)?;
    Some(Burns { mj: fuel.mj, reaches_c: fuel.reaches_c, smoke: fuel.smoke })
}

/// Tonnes in one measure. What is counted in tonnes weighs one, whether that is said or
/// not.
pub(crate) fn weight_t(good: &raw::Good) -> f64 {
    if good.weight_kg <= 0.0 && good.measure == raw::Measure::Tonne { 1.0 } else { good.weight_kg / 1000.0 }
}

/// Fuels hot and clean enough for a recipe.
///
/// A recipe that names its fuels knows its own furnace: it may warm the air first, or keep
/// the smoke from the metal. It is believed as far as the thing named burns at all. Where
/// nobody is named, anything serves that gets hot enough; only a metal freed from its ore
/// lies in the fire itself and asks for a clean one. But no fire is fed with what it is lit to make: that would take more
/// than it gives. Current counts as a fuel, for a furnace with glowing rods, and where it was thought cheaper than coal every power
/// station waited for current to heat its boilers with. Not one of them ran from the first month of 1900 on, and in the
/// fourth 176 works stood still for want of it.
pub(crate) fn serving(draft: &Draft, fuels: &BTreeMap<String, Burns>, families: &BTreeMap<String, String>) -> Vec<String> {
    if draft.heat_mj <= 0.0 {
        return Vec::new();
    }
    if !draft.fuels.is_empty() {
        return draft.fuels.iter().filter(|f| fuels.contains_key(*f)).cloned().collect();
    }
    let is = |key: &str, family: &str| families.get(key).is_some_and(|f| f == family);
    let smelts = is(&draft.main, "metal") && draft.takes.keys().any(|key| is(key, "ore"));
    fuels
        .iter()
        .filter(|(key, b)| **key != draft.main && b.reaches_c >= draft.heat_c && (!smelts || b.smoke <= CLEAN.value))
        .map(|(key, _)| key.clone())
        .collect()
}
