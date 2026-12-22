//! Recipes that follow from chemistry alone (design page 6, level one). A short list of
//! processes is held against every ore, and whatever suits comes out as a recipe. No list
//! says which ore gives which metal: that copper, tin and lead come easily, that iron comes
//! as a bloom or, in a hotter furnace, as cast iron, that zinc is lost without a condenser
//! and aluminium waits for a current, all of it follows from heats of forming, melting
//! points and boiling points.
//!
//! **What each number of a `Process` means here,** for whoever writes
//! `facts/nature/processes.toml`:
//!
//! | Name | Meaning |
//! |---|---|
//! | `hours`, `power_kwh` | for each tonne that is put in: ore, flux and fuel together; for refining, the metal put in |
//! | `reaches_c` | the hottest that the charge itself gets, not the flame |
//! | `uses` | share of the heat of the fuel, or of the current, that ends in the charge |
//! | `yields` | share of the wanted metal that is got, of what chemistry would give |
//! | `fuels` | one recipe is written for each. Coal, coke and charcoal also take the oxygen; so does `hydrogen`; `electricity` and gases only heat, and coke or charcoal is put in beside them |
//! | `knows`, `plant` | as in a recipe |
//! | `a_year_t` | tonnes that a plant of size 1 gives in a year; may be left out |
//! | `helped_by` | `condenser` for a furnace that catches what boils off. A process of kind `distilling` has one anyway |
//!
//! | `kind` | What is done with it here |
//! |---|---|
//! | `sorting` | parts two minerals of one ore that are both sold, by their weight in water; with `magnet` in its key, by whether there is iron in them |
//! | `roasting` | burns sulphur and arsenic out of an ore; its fumes can become acid |
//! | `smelting` | frees a metal with carbon or hydrogen |
//! | `distilling` | the same for metals that boil away at that heat: zinc, mercury |
//! | `refining` | with `electricity` among its fuels: parts a metal from all others in a bath. Without: burns out what burns more easily, carbon out of cast iron or lead from round its silver |
//! | `electrolysis` | over 300 degrees: metals out of a molten bath. Below: out of water, which gives chlorine, soda and hydrogen, and metals that hold their oxygen no more firmly than zinc |
//! | `firing` | drives gas and water out of a stone: lime |
//! | `digging` | nothing: `spine/lodes.rs` writes how ore is won, since that hangs on where it lies |
//! | `growing` | nothing: fields, woods and herds have facts and a crate of their own |
//!
//! A recipe is for one tonne of what it makes. How many of those a plant does in a year is
//! taken from the recipes written by hand for the same plant, unless the process says it
//! (`writing.rs`).
//!
//! **Beside the recipes written by hand.** What somebody has written stands. Nature keeps
//! quiet about a good made from the same ore, in the same plant, by people who know no more;
//! and a plant is used for what people have written it is used for. A metal that nobody has
//! written a word about is tried in every furnace there is. So with all of Earth's facts in
//! place nature adds the ways that were overlooked, and with a new element in them it writes
//! everything that is made of it.
//!
//! **Fumes.** The gas of burning sulphur cannot be sold, only used where it rises. So it is
//! a step, `sulphur_fumes`, which `spine` folds into whatever takes it. Any recipe written
//! by hand that burns sulphur gets a sister here that takes fumes, and acid can then come
//! from native sulphur, from pyrites or from beside a smelter, as page 6 asks.

mod balance;
mod baths;
mod book;
mod formula;
mod furnaces;
mod heat;
mod kilns;
mod smelt;
mod table;
mod writing;

use crate::inner::Grown;
use facts::{Here, raw};

/// The gas of burning sulphur, in tonnes of sulphur dioxide.
const FUMES: &str = "sulphur_fumes";
/// Two ways that differ by less than this in everything they take are one way.
const ALIKE: f64 = 1.1;

pub(crate) fn grow(facts: &raw::File, here: &Here) -> Grown {
    let book = book::Book::open(facts);
    let charges = book.charges();
    let mut recipes: Vec<raw::Recipe> = Vec::new();
    for charge in &charges {
        recipes.extend(kilns::sorted(&book, charge, &charges, here));
        recipes.extend(kilns::fired(&book, charge));
        recipes.extend(furnaces::smelted(&book, charge));
        recipes.extend(baths::molten(&book, charge));
        recipes.extend(baths::watery(&book, charge));
    }
    recipes.extend(furnaces::refined(&book));
    recipes.extend(baths::water(&book));
    let mut grown = Grown { recipes: without_the_worse(recipes, facts), ..Grown::default() };
    let fumes = furnaces::fumes(&book, &charges);
    if !fumes.is_empty() {
        grown.recipes.extend(fumes);
        grown.steps.push(raw::Good {
            key: FUMES.to_string(),
            family: "chemical".to_string(),
            measure: raw::Measure::Tonne,
            weight_kg: 1000.0,
            bulk_m3: 350.0,
            travels: raw::Travels::Never,
            mark: base::Mark::WorkedOut,
            source: "sulphur dioxide: 64 grams a mole, 2.9 kilograms a cubic metre".to_string(),
            ..raw::Good::default()
        });
    } else {
        // Nobody can use the gas, so it goes up the chimney and is not spoken of.
        for recipe in &mut grown.recipes {
            recipe.makes.remove(FUMES);
        }
    }
    grown.recipes.sort_by(|a, b| a.key.cmp(&b.key));
    grown
}

/// Leaves out what is better in nothing. Every ore goes into every furnace with every fuel,
/// and most of what comes of that differs from its neighbour only by its name.
fn without_the_worse(mut recipes: Vec<raw::Recipe>, facts: &raw::File) -> Vec<raw::Recipe> {
    recipes.sort_by(|a, b| {
        let known = a.knows.len().cmp(&b.knows.len());
        known.then(hands(a).total_cmp(&hands(b))).then_with(|| a.key.cmp(&b.key))
    });
    let mut kept: Vec<raw::Recipe> = Vec::new();
    for recipe in recipes {
        // Where nobody has written a word about a good, one plant is as good as another. Where
        // somebody has, a dearer plant may be why a recipe takes less, so only ways in the
        // same plant are compared.
        let good = book::made_in(&recipe);
        let new = !facts.recipe.iter().any(|r| book::made_in(r) == good);
        if !kept.iter().any(|k| (new || k.plant == recipe.plant) && does_as_well(k, &recipe)) {
            kept.push(recipe);
        }
    }
    kept
}

/// Does one way give all that another gives, and ask for no more of anything?
fn does_as_well(one: &raw::Recipe, other: &raw::Recipe) -> bool {
    let no_more = |a: f64, b: f64| a <= ALIKE * b + 1e-9;
    let within = |a: &raw::Bill, b: &raw::Bill| a.iter().all(|(good, n)| no_more(*n, b.get(good).copied().unwrap_or(0.0)));
    book::made_in(one) == book::made_in(other)
        && one.knows.iter().all(|idea| other.knows.contains(idea))
        && within(&one.takes, &other.takes)
        && within(&other.makes, &one.makes)
        && no_more(hands(one), hands(other))
        && no_more(one.power_kwh + one.electric_kwh, other.power_kwh + other.electric_kwh)
        && no_more(one.heat_mj, other.heat_mj)
        && (one.heat_mj <= 0.0 || other.fuels.iter().all(|fuel| one.fuels.contains(fuel)))
}

fn hands(recipe: &raw::Recipe) -> f64 {
    let h = &recipe.hours;
    h.hauling + h.tending + h.clerking + h.judging + h.being_there
}
