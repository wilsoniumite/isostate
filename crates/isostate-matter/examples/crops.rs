//! The wheat rows the game could read from Matter. Read the menu once. A date
//! asks which rows meet the knowledge requirements, without choosing a crop,
//! assuming its inputs can be bought or running the historical economy.
//!
//!     cargo run -p isostate-matter --example crops

use isostate_matter::capability::Capability;
use isostate_matter::menu::{Menu, Row};
use isostate_matter::{compile, draught, history, worlds};

fn wheat(m: &Menu) -> impl Iterator<Item = &Row> {
    let grain = m.index["nat:grain"];
    m.rows.iter().filter(move |r| r.class == "crop" && r.main == grain)
}

fn available(m: &Menu, cap: &Capability) -> usize {
    wheat(m).filter(|r| cap.allows(&r.req)).count()
}

/// The field's own bill. Reserve seed from gross output before reckoning what
/// it can sell. Draught and engine work are distinct inputs, both in MJ.
fn per_hectare(m: &Menu, r: &Row) -> [f64; 10] {
    let take = |key: &str| r.in_of(m.index[key]);
    let gross = r.out_of(r.main);
    let seed = r.in_of(r.main);
    let ha = take("nat:land");
    assert!(ha > 0.0 && gross > seed);
    [gross, seed, gross - seed, r.labour, r.plant, take("draught"), take("prod:work:ic"), take("nat:N"), take("nat:P"), take("nat:K")].map(|x| x / ha)
}

fn main() {
    // Crop rows are keyed in kinds.toml. The hand pass keeps their written hours.
    let e = worlds::setup(&compile::earth(), None);
    println!("Wheat rows meeting their own requirements, out of {}", wheat(&e.m).count());
    for y in [1750, 1828, 1831, 1842, 1915, 1917, 1960] {
        let cap = history::capability(y, &e.top);
        println!("{y}  {}", available(&e.m, &cap));
    }
    let (labour, plant, ha) = draught::harness();
    println!("If a horse supplies the draught, each MJ also takes {labour:.6} hours, {plant:.6} plant hours and {ha:.8} hectare-years of feed.");
    println!("Direct quantities per hectare-year");
    println!("gross_kg seed_kg net_kg labour_h plant_h draught_MJ engine_MJ N_kg P_kg K_kg   requirements   row");
    for r in wheat(&e.m) {
        for x in per_hectare(&e.m, r) {
            // An absent input sums to negative zero.
            print!("{:.2} ", if x == 0.0 { 0.0 } else { x });
        }
        let needs = if r.req.keys.is_empty() { "none".into() } else { r.req.keys.join("+") };
        println!("  {needs}   {}", r.name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaping_and_raising_the_yield_are_independent() {
        let e = worlds::setup(&compile::earth(), None);
        let mut cap = history::capability(1750, &e.top);
        assert_eq!(available(&e.m, &cap), 3);
        cap.keys.insert("inv:reaper".into());
        assert_eq!(available(&e.m, &cap), 3);
        cap.keys.insert("reaper".into());
        assert_eq!(available(&e.m, &cap), 6);
        cap.keys.remove("reaper");
        cap.keys.insert("superphosphate".into());
        assert_eq!(available(&e.m, &cap), 7);
        cap.keys.insert("dwarf_wheat".into());
        assert_eq!(available(&e.m, &cap), 11);
        cap.keys.remove("superphosphate");
        assert_eq!(available(&e.m, &cap), 3);
        for key in ["superphosphate", "reaper", "tractor"] {
            cap.keys.insert(key.into());
        }
        assert_eq!(available(&e.m, &cap), 33);
    }

    #[test]
    fn the_reaper_changes_work_and_draught_but_keeps_seed_and_nutrients() {
        let e = worlds::setup(&compile::earth(), None);
        let bill = |keys: &[&str]| {
            // The menu rescales each row, so test its output per hectare.
            wheat(&e.m).filter(|r| r.req.keys == keys).map(|r| per_hectare(&e.m, r)).find(|x| (x[0] - 1500.0).abs() < 1e-8).unwrap()
        };
        for (keys, labour, draught, engine) in [(&[][..], 165.0, 300.0, 0.0), (&["reaper"][..], 59.0, 400.0, 0.0), (&["tractor"][..], 11.5, 0.0, 800.0)] {
            let expected = [1500.0, 120.0, 1380.0, labour, 0.2 * labour, draught, engine, 7.5, 0.75, 0.0];
            for (have, want) in bill(keys).into_iter().zip(expected) {
                assert!((have - want).abs() < 1e-8, "{keys:?} gave {have} where {want} was expected");
            }
        }
    }
}
