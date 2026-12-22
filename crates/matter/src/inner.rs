//! What passes between the two halves of this crate. `nature` and `property` turn
//! physics into recipes written in the same form as those written by hand; `spine`
//! joins all three, folds, checks and numbers them.

use facts::raw;
use std::collections::BTreeMap;

/// Recipes that came of nature or of properties, still by key.
#[derive(Default)]
pub(crate) struct Grown {
    pub recipes: Vec<raw::Recipe>,
    /// For each thing asked for by property (`raw::PropertyRecipe::key`), every way of
    /// meeting it. A recipe or a build that asks for it takes these as its choices.
    pub choices: BTreeMap<String, Vec<Choice>>,
    /// Goods that are only steps and are never sold: `spine` folds them into whatever
    /// takes them.
    pub steps: Vec<raw::Good>,
}

/// One way to give what was asked for: so much of a material, worked so long.
#[derive(Clone, Default)]
pub(crate) struct Choice {
    pub material: String,
    pub goods: raw::Bill,
    pub hours: raw::Work,
    pub moves: Vec<raw::Shift>,
    pub knows: Vec<String>,
    /// Years it lasts in the weather, if it always stands there: a wall, an arch, a tank.
    /// Nought for what is worn out by use and not by rain.
    pub lasts: f64,
    /// The same for a beam, a post or a roof frame. Counts only where nothing covers it.
    pub lasts_bare: f64,
}
