//! What goes in comes out: every recipe is laid on the scales. Air and water count where a
//! recipe names them. What is lost on the way goes up the chimney or onto the heap.
//!
//! Also counts how sure the numbers are.

use super::draft::Draft;
use base::Mark;
use facts::{load, raw};
use serde::Serialize;
use std::collections::BTreeMap;

base::givens! { pub(crate) GIVENS:
    /// Weights in and out may differ by so much before anybody is told. Recipes are
    /// written with two or three figures.
    ROUGHLY = 0.03, "share", Chosen, "the rounding of the files";
}

/// What the scales have to know of a good.
#[derive(Clone, Copy, Default)]
pub(crate) struct Stuff {
    pub weight_t: f64,
    /// Lived once, or burns: what is lost of it goes off as smoke and damp. What is lost
    /// of a stone or a metal lies on the heap.
    pub goes_up: bool,
}

/// Finds for each recipe what is left over, and names those that make more than they
/// take: the recipe, and tonnes too many in a run. Largest first.
pub(crate) fn weigh(drafts: &mut [Draft], stuff: &BTreeMap<String, Stuff>) -> Vec<(String, f64)> {
    let of = |key: &str| stuff.get(key).copied().unwrap_or_default();
    let mut unbalanced = Vec::new();
    // What is dug, caught or gathered came out of the land, and the land keeps its own books.
    for draft in drafts.iter_mut().filter(|d| d.digs.is_none()) {
        let goods: f64 = draft.takes.iter().map(|(key, n)| n * of(key).weight_t).sum();
        let out: f64 = draft.makes.iter().map(|(key, n)| n * of(key).weight_t).sum();
        // A service weighs nothing. Its soap and its bread are used up.
        if goods <= 0.0 || out <= 0.0 {
            continue;
        }
        let too_much = out - (goods + draft.water_m3 + draft.air_t);
        if too_much > ROUGHLY.value * out {
            unbalanced.push((draft.key.clone(), too_much));
        }
        let stays: f64 = draft.takes.iter().filter(|(key, _)| !of(key).goes_up).map(|(key, n)| n * of(key).weight_t).sum();
        draft.waste_t += (goods - out).max(0.0) * stays / goods;
    }
    unbalanced.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    unbalanced
}

/// How many numbers among the facts carry each mark. Nought is no number that anybody
/// wrote down.
pub(crate) fn marks(file: &raw::File) -> BTreeMap<Mark, usize> {
    let mut all: BTreeMap<Mark, usize> = BTreeMap::new();
    fn count<T: Serialize>(list: &[T], of: impl Fn(&T) -> (Mark, &str), all: &mut BTreeMap<Mark, usize>) {
        for entry in list {
            let (mark, source) = of(entry);
            let Ok(value) = toml::Value::try_from(entry) else { continue };
            let mut rest = numbers_in(&value);
            // Some fields are surer than the entry they stand in, and say so.
            for (field, surer) in value.get("marks").and_then(|m| m.as_table()).into_iter().flatten() {
                let Ok(surer) = surer.clone().try_into::<Mark>() else { continue };
                let there = load::at_path(&value, field).map_or(0, numbers_in);
                *all.entry(load::honest(surer, source)).or_default() += there;
                rest -= there;
            }
            *all.entry(load::honest(mark, source)).or_default() += rest;
        }
    }
    macro_rules! count {
        ($($list:ident),*) => { $( count(&file.$list, |e| (e.mark, e.source.as_str()), &mut all); )* };
    }
    count!(
        element, mineral, ore, rock, stuff, material, process, good, recipe, ask, build, helper, trade, want, idea, way, crop, herd, plant, animal,
        rot, food, vessel, bench, keeping
    );
    for law in &file.law {
        count(&law.answers, |a| (a.mark, a.source.as_str()), &mut all);
    }
    all
}

fn numbers_in(value: &toml::Value) -> usize {
    match value {
        toml::Value::Float(x) => usize::from(*x != 0.0),
        toml::Value::Integer(n) => usize::from(*n != 0),
        toml::Value::Array(list) => list.iter().map(numbers_in).sum(),
        toml::Value::Table(table) => table.iter().map(|(_, v)| numbers_in(v)).sum(),
        _ => 0,
    }
}
