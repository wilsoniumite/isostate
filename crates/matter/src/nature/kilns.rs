//! Two plain things that are done to stones: parting heavy from light, and driving gas and
//! water out by heat.

use super::book::{Book, Charge};
use super::heat::Stuff;
use super::smelt;
use super::writing::Page;
use base::maths::{ease, sqrt};
use facts::raw::ProcessKind;
use facts::{Here, raw};

/// Kilograms a cubic metre of water.
const WATER: f64 = 1000.0;
/// Below this share nobody sorts an ore for a second one.
const WORTH_IT: f64 = 0.01;
/// Share of the crust below which an element is rare.
const RARE: f64 = 0.001;
/// Degrees over the balance point at which a stone gives off its gas within a day or two.
const BRISK: f64 = 100.0;
/// A stone that loses less than this share of its weight has nothing driven out of it.
const LIGHTER: f64 = 0.05;

/// How well two minerals part in water: from their weights there, that of the heavy one over
/// that of the light one. Over 2.5 they part at any size of grain, at 1.25 only as pebbles,
/// and below that not at all (Taggart, *Handbook of Mineral Dressing*).
fn parts_in_water(a: f64, b: f64) -> f64 {
    let (heavy, light) = (a.max(b) - WATER, a.min(b) - WATER);
    if light <= 0.0 { 1.0 } else { ease(1.25, 2.5, heavy / light) }
}

/// A magnet takes the minerals with iron in their make-up from those without. Sulphides of
/// iron hardly heed it.
fn parts_by_magnet(a: &Stuff, b: &Stuff) -> f64 {
    let heeds = |s: &Stuff| s.atoms.has("Fe") && !s.atoms.has("S");
    if heeds(a) == heeds(b) { 0.0 } else { 1.0 }
}

/// Some ores hold a little of another that is sold as well: tin with tungsten, lead with
/// zinc, monazite in black sand. Washing and picking parts them.
///
/// (The first washing, ore from barren rock, belongs to the mine and is done in
/// `spine/lodes.rs`.)
pub(super) fn sorted(book: &Book, charge: &Charge, charges: &[Charge], here: &Here) -> Vec<raw::Recipe> {
    let mut recipes = Vec::new();
    let Some((own, _)) = mainly(charge) else { return recipes };
    for other in charges.iter().filter(|c| c.good != charge.good) {
        let Some((sought, share)) = mainly(other) else { continue };
        // What is sorted out has to hold a metal that is rare. There is sand in everything.
        if !sought.atoms.iter().any(|(sign, _)| book.metal(sign).is_some() && book.crust(sign) < RARE) {
            continue;
        }
        let there: f64 =
            charge.minerals.iter().filter(|(s, _)| s.atoms == sought.atoms).map(|(s, n)| n * s.weight / 1000.0).sum();
        if there < WORTH_IT || sought.atoms == own.atoms {
            continue;
        }
        for process in book.processes(ProcessKind::Sorting) {
            let magnet = process.key.contains("magnet");
            let parts =
                if magnet { parts_by_magnet(own, sought) } else { parts_in_water(own.density, sought.density) };
            let saved = parts * process.yields;
            if saved < 0.1 {
                continue;
            }
            // Tonnes that go over the table for one tonne of what is sought. The rest is
            // still what it was, and is sold as that.
            let through = share / (there * saved);
            // Grains sink more slowly where they weigh less. A magnet does not care.
            let slower = if magnet { 1.0 } else { 1.0 / sqrt(here.gravity.max(0.01)) };
            let mut page = Page::new(book, other.good, &format!("{}_{}", charge.good, process.key), process);
            page.take(charge.good, 1.0);
            page.work(process, through * slower);
            if !magnet {
                page.recipe.water_m3 += 3.0 * through;
            }
            recipes.extend(page.done(charge.good));
        }
    }
    recipes
}

/// The mineral an ore mostly is, and its share by weight.
fn mainly<'c>(charge: &'c Charge) -> Option<(&'c Stuff, f64)> {
    charge
        .minerals
        .iter()
        .map(|(s, n)| (s, n * s.weight / 1000.0))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|(_, share)| *share >= 0.3)
}

/// Stones that lose their gas in a kiln and leave something else that is sold: lime out of
/// limestone.
pub(super) fn fired(book: &Book, charge: &Charge) -> Vec<raw::Recipe> {
    let mut recipes = Vec::new();
    let Some(calcine) = smelt::calcine(book, charge) else { return recipes };
    let left: Vec<(&Stuff, f64)> =
        calcine.change.gives.iter().filter(|(s, _)| !s.gas).map(|(s, n)| (s, n * s.weight / 1000.0)).collect();
    let whole: f64 = left.iter().map(|(_, t)| t).sum();
    let Some((most, share)) = left.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { return recipes };
    let Some(good) = book.compound(&most.formula) else { return recipes };
    if good == charge.good || share < 0.8 * whole || whole > 1.0 - LIGHTER || calcine.roasted {
        return recipes;
    }
    // The stubbornest of its minerals decides on the heat.
    let runs_from = charge.minerals.iter().filter_map(|(s, _)| smelt::gives_up_gas(book, s)).fold(0.0, f64::max);
    if runs_from <= 0.0 {
        return recipes;
    }
    let kelvin = runs_from + BRISK;
    for process in book.processes(ProcessKind::Firing).filter(|p| p.reaches_c + 273.15 >= kelvin) {
        let stone = 1.0 / (whole * process.yields.clamp(0.1, 1.0));
        let mut page = Page::new(book, good, &format!("{}_{}", charge.good, process.key), process);
        page.take(charge.good, stone);
        page.work(process, stone);
        page.heat(calcine.change.heat(kelvin).max(0.0) / process.uses.max(0.02) * stone, kelvin, &process.fuels);
        recipes.extend(page.done(charge.good));
    }
    recipes
}
