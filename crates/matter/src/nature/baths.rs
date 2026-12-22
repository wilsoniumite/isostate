//! Splitting by electricity. A fixed amount of current goes with every kilomole, so what
//! this costs follows from the formula alone.
//!
//! What an ordinary fire cannot free can be split in a molten salt, as long as the metal is
//! a liquid at the heat of the bath: aluminium, lithium, the rare earths. Titanium melts far
//! above any bath and would come out as a sponge full of salt. In water a metal comes to the
//! plate only if hydrogen does not come in its place, which it does from about 0.7 volts on:
//! zinc and manganese just manage, sodium does not and leaves lye behind.

use super::balance::{COLD, Reaction};
use super::book::{Book, Charge};
use super::furnaces::{is_current, roasts};
use super::smelt::{self, Calcine, Hearth, HeatBy, Taker};
use super::table::{Metal, PURE};
use super::writing::Page;
use facts::raw;
use facts::raw::ProcessKind;

const ZERO_C: f64 = 273.15;
/// Celsius from which on a bath is molten and holds no water.
const NO_WATER: f64 = 300.0;
/// Kelvin that the best lining stands: no fire is hotter for long.
const HOTTEST_FIRE: f64 = 1973.0;
/// Volts by which hydrogen is late on a metal plate.
const HYDROGEN_LATE: f64 = 0.7;
/// Kilojoules a mole for a volt and an electron.
const FARADAY: f64 = 96.485;
/// Tonnes of the molten salt lost with a tonne of metal, in crusts and fumes.
const BATH_LOST: f64 = 0.02;
/// Electrodes burn in the air as well as in the bath.
const BURNS_BESIDE: f64 = 1.2;
/// Megajoules to wash a tonne of oxide clean in hot lye and bake it dry. Bayer's process
/// boils off some three tonnes of water for it.
const WASHING: f64 = 9000.0;
/// Megajoules to boil off a tonne of water.
const DRYING: f64 = 2600.0;
/// Below this share of an ore nobody would split it for a metal.
const WORTH_IT: f64 = 0.02;
/// Of the strangers that go into the lye with the metal, the share that is won.
const FROM_LYE: f64 = 0.5;

fn molten_baths<'a>(book: &Book<'a>) -> impl Iterator<Item = &'a raw::Process> {
    book.processes(ProcessKind::Electrolysis).filter(|p| p.reaches_c > NO_WATER)
}

fn water_baths<'a>(book: &Book<'a>) -> impl Iterator<Item = &'a raw::Process> {
    book.processes(ProcessKind::Electrolysis).filter(|p| p.reaches_c <= NO_WATER)
}

/// Does a metal go from water to a plate, and not hydrogen in its stead?
pub(super) fn plates(book: &Book, sign: &str) -> bool {
    let Some(oxide) = book.in_air(sign, COLD) else { return book.bare(sign, COLD) };
    let freed = book.element(sign).zip(book.gas("H2")).zip(book.gas("H2O")).and_then(|((metal, hydrogen), damp)| {
        Reaction::of_one(&[oxide, hydrogen], &[metal, damp])
    });
    // Two electrons for each oxygen.
    freed.is_some_and(|r| r.free(COLD) / r.given("H2O").max(0.01) / (2.0 * FARADAY) < HYDROGEN_LATE)
}

/// Is there a fire, with the best lining and a condenser, that frees it?
fn fire_frees(book: &Book, calcine: &Calcine, metal: &'static Metal) -> bool {
    let best = Hearth {
        taker: Taker::Carbon,
        carbon: Some(PURE),
        heat_by: HeatBy::Current,
        reaches: HOTTEST_FIRE,
        condenser: true,
        uses: 1.0,
        yields: 1.0,
    };
    smelt::smelt(book, calcine, metal, &best).is_some_and(|heat| !heat.dirty)
}

/// Metals out of a molten bath.
pub(super) fn molten(book: &Book, charge: &Charge) -> Vec<raw::Recipe> {
    let mut recipes = Vec::new();
    for process in molten_baths(book) {
        recipes.extend(from_salt(book, charge, process));
        recipes.extend(from_oxide(book, charge, process));
    }
    recipes
}

/// A metal bound to chlorine is dried, melted as it is and split.
fn from_salt<'a>(book: &Book<'a>, charge: &Charge, process: &'a raw::Process) -> Vec<raw::Recipe> {
    let mut recipes = Vec::new();
    let reaches = process.reaches_c + ZERO_C;
    let water: f64 = charge.minerals.iter().filter(|(s, _)| s.formula == "H2O").map(|(s, n)| n * s.weight / 1000.0).sum();
    for (salt, kmol) in &charge.minerals {
        let Some(sign) = salt.atoms.partner("Cl") else { continue };
        let (Some(metal), Some(bare), Some(chlorine)) = (book.metal(sign), book.element(sign), book.gas("Cl2")) else {
            continue;
        };
        let tonnes = kmol * salt.atoms.of(sign) * bare.weight / 1000.0 * process.yields;
        if tonnes < WORTH_IT || bare.melts > reaches || !book.at_home(process, &[metal.clean]) {
            continue;
        }
        let Some(split) = Reaction::of_one(&[salt], &[bare, chlorine]) else { continue };
        let ore = 1.0 / tonnes;
        let mut page = Page::new(book, metal.clean, &format!("{}_{}", charge.good, process.key), process);
        page.take(charge.good, ore);
        page.work(process, ore * (1.0 - water));
        page.recipe.electric_kwh += split.heat(reaches) * kmol * ore / 3.6 / process.uses.max(0.05);
        page.heat(water * ore * DRYING / 0.6, 400.0, &[]);
        if let Some(good) = book.compound("Cl2") {
            page.give(good, split.given("Cl2") * kmol * chlorine.weight / 1000.0 * ore * process.yields);
        }
        recipes.extend(page.done(charge.good));
    }
    recipes
}

/// An oxide that no fire splits is washed clean, dissolved in a molten salt of fluorine and
/// split between plates of carbon, which burn with its oxygen.
fn from_oxide<'a>(book: &Book<'a>, charge: &Charge, process: &'a raw::Process) -> Vec<raw::Recipe> {
    let mut recipes = Vec::new();
    let Some(calcine) = smelt::calcine(book, charge) else { return recipes };
    let reaches = process.reaches_c + ZERO_C;
    for (sign, kmol) in &calcine.left {
        let (Some(metal), Some(bare)) = (book.metal(sign), book.element(sign)) else { continue };
        if kmol * bare.weight / 1000.0 < WORTH_IT
            || bare.melts > reaches
            || !book.at_home(process, &[metal.clean])
            || fire_frees(book, &calcine, metal)
        {
            continue;
        }
        recipes.extend(split_oxide(book, charge, &calcine, metal, process));
    }
    recipes
}

fn split_oxide<'a>(
    book: &Book<'a>,
    charge: &Charge,
    calcine: &Calcine,
    metal: &'static Metal,
    process: &'a raw::Process,
) -> Option<raw::Recipe> {
    let bare = book.element(metal.sign)?;
    let oxide = book.in_air(metal.sign, COLD)?;
    let left = |sign: &str| calcine.left.get(sign).copied().unwrap_or(0.0);
    // Sand binds soda, and with aluminium also some of the metal: Na2O · Al2O3 · 2 SiO2.
    // Phosphorus leaves as sodium phosphate. Iron and titanium stay behind as red mud.
    let (silicon, phosphorus) = (left("Si"), left("P"));
    let soda_kmol = 0.5 * silicon + 1.5 * phosphorus;
    let lost = if metal.sign == "Al" { silicon } else { 0.0 };
    let kmol = (left(metal.sign) - lost).max(0.0) * process.yields;
    let tonnes = kmol * bare.weight / 1000.0;
    if tonnes < WORTH_IT {
        return None;
    }
    let split = Reaction::of_one(&[oxide, book.element("C")?], &[bare, book.gas("CO2")?])?;
    let moles = kmol / split.gives.iter().find(|(s, _)| s.formula == bare.formula)?.1;
    let each = 1.0 / tonnes;
    let oxide_t = moles * oxide.weight / 1000.0 * each;

    let mut page = Page::new(book, metal.clean, &format!("{}_{}", charge.good, process.key), process);
    page.take(charge.good, each);
    page.work(process, oxide_t);
    page.recipe.electric_kwh += split.heat(process.reaches_c + ZERO_C) * moles * each / 3.6 / process.uses.max(0.05);
    if let Some(soda) = book.compound("Na2CO3") {
        let weight = book.solid("Na2CO3")?.weight;
        page.take(soda, soda_kmol * weight / 1000.0 * each);
    }
    let coal = split.taken("C") * moles * 12.011 / 1000.0 * each * BURNS_BESIDE;
    let plates = ["carbon_electrodes", "coke", "charcoal"].iter().find_map(|good| book.known(good))?;
    page.take(plates, coal / book.fuel(plates).map_or(1.0, |f| f.carbon));
    page.take(bath_salt(book, metal.sign)?, BATH_LOST);
    page.heat(WASHING * oxide_t, 1300.0, &[]);
    for (sign, trace) in &charge.traces {
        if let Some(other) = book.metal(sign).filter(|m| m.clean != metal.clean && m.solid.is_none()) {
            page.give(other.clean, trace * FROM_LYE * each);
        }
    }
    page.done(charge.good)
}

/// The salt that dissolves the oxide: of all that is dug, the one with the most fluorine
/// that brings no other metal into the bath.
fn bath_salt<'a>(book: &Book<'a>, sign: &str) -> Option<&'a str> {
    let mut best: Option<(&'a str, f64)> = None;
    for salt in book.charges() {
        let other = salt.minerals.iter().any(|(s, n)| {
            *n * s.weight / 1000.0 > 0.5 && s.atoms.iter().any(|(in_it, _)| in_it != sign && book.metal(in_it).is_some())
        });
        let fluorine = salt.holds(book, "F");
        if !other && fluorine > best.map_or(0.1, |(_, f)| f) {
            best = Some((salt.good, fluorine));
        }
    }
    best.map(|(good, _)| good)
}

/// What a current does to an ore in water: salt gives chlorine, lye and hydrogen, and the
/// oxides of the less greedy metals are dissolved in acid and come to the plate.
pub(super) fn watery(book: &Book, charge: &Charge) -> Vec<raw::Recipe> {
    let mut recipes = Vec::new();
    for process in water_baths(book) {
        recipes.extend(chlorine(book, charge, process));
        recipes.extend(won(book, charge, process));
    }
    recipes
}

fn chlorine<'a>(book: &Book<'a>, charge: &Charge, process: &'a raw::Process) -> Option<raw::Recipe> {
    let good = book.compound("Cl2").filter(|good| book.at_home(process, &[*good]))?;
    // The ore has to be mostly one salt whose metal stays in the water.
    let (salt, kmol) = charge.minerals.iter().find(|(s, n)| {
        n * s.weight / 1000.0 > 0.7 && s.atoms.partner("Cl").is_some_and(|sign| matches!(sign, "Na" | "K"))
    })?;
    let sign = salt.atoms.partner("Cl")?;
    let lye = book.solid(&format!("{sign}OH"))?;
    let (gas, hydrogen, water) = (book.gas("Cl2")?, book.gas("H2")?, book.solid("H2O")?);
    let split = Reaction::of_one(&[salt, water], &[lye, gas, hydrogen])?;
    let tonnes = split.given("Cl2") * kmol * gas.weight / 1000.0 * process.yields;
    let ore = 1.0 / tonnes;
    let runs = kmol * ore;
    let mut page = Page::new(book, good, &format!("{}_{}", charge.good, process.key), process);
    page.take(charge.good, ore);
    page.work(process, ore);
    page.recipe.electric_kwh += split.heat(COLD) * runs / 3.6 / process.uses.max(0.05);
    // Enough water to dissolve it, of which the lye keeps its part.
    page.recipe.water_m3 += 3.0 * ore;
    // Lye is sold by what it does, reckoned as soda. The gas that would make it soda is
    // counted as if it came out of the air.
    let formula = format!("{sign}2CO3");
    if let (Some(soda), Some(weight)) = (book.compound(&formula), book.solid(&formula).map(|s| s.weight)) {
        page.give(soda, 0.5 * runs * weight / 1000.0 * process.yields);
        page.take_air(0.5 * runs * 44.01 / 1000.0);
    }
    if let Some(good) = book.compound("H2") {
        page.give(good, split.given("H2") * runs * hydrogen.weight / 1000.0 * process.yields);
    }
    page.done(charge.good)
}

/// Winning a metal from its roasted ore through acid and a bath. The acid comes back at the
/// other plate; what lime and magnesia bind of it is lost.
fn won<'a>(book: &Book<'a>, charge: &Charge, process: &'a raw::Process) -> Vec<raw::Recipe> {
    let mut recipes = Vec::new();
    let Some(calcine) = smelt::calcine(book, charge) else { return recipes };
    for (metal, tonnes) in smelt::sought(book, &calcine) {
        if !book.at_home(process, &[metal.clean]) || !plates(book, metal.sign) {
            continue;
        }
        let roasts: Vec<Option<&raw::Process>> =
            if calcine.roasted { roasts(book, &calcine, true).into_iter().map(Some).collect() } else { vec![None] };
        let one = |roast: Option<&raw::Process>| -> Option<raw::Recipe> {
            let oxide = book.in_air(metal.sign, COLD)?;
            let bare = book.element(metal.sign)?;
            let split = Reaction::of_one(&[oxide], &[bare, book.gas("O2")?])?;
            let got = tonnes * process.yields;
            let ore = 1.0 / got;
            let moles = tonnes * 1000.0 / bare.weight / oxide.atoms.of(metal.sign);
            let mut way = format!("{}_{}", charge.good, process.key);
            if let Some(roast) = roast {
                way = format!("{way}_{}", roast.key);
            }
            let mut page = Page::new(book, metal.clean, &way, process);
            page.take(charge.good, ore);
            if let Some(roast) = roast {
                page.work(roast, ore);
                if roast.plant.is_some() {
                    page.give_fumes(calcine.fumes_t * ore);
                }
            }
            page.work(process, ore);
            page.recipe.electric_kwh += split.heat(COLD) * moles * ore / 3.6 / process.uses.max(0.05);
            page.recipe.water_m3 += 5.0 * ore;
            if let Some(acid) = book.compound("H2SO4") {
                let bound: f64 = ["Ca", "Mg", "Ba"].iter().filter_map(|sign| calcine.left.get(*sign)).sum();
                page.take(acid, (bound * 98.08 / 1000.0 + 0.02) * ore);
            }
            // The liquor is cleaned of what would come to the plate first, and that is won.
            for (sign, trace) in &charge.traces {
                if let Some(other) = book.metal(sign).filter(|m| m.clean != metal.clean && plates(book, m.sign)) {
                    page.give(other.clean, trace * FROM_LYE * ore);
                }
            }
            page.done(charge.good)
        };
        recipes.extend(roasts.into_iter().filter_map(one));
    }
    recipes
}

/// Water itself: hydrogen, and oxygen that is let go.
pub(super) fn water(book: &Book) -> Vec<raw::Recipe> {
    let mut recipes = Vec::new();
    for process in water_baths(book).filter(|p| p.fuels.iter().any(|f| is_current(f))) {
        let one = || -> Option<raw::Recipe> {
            let good = book.compound("H2").filter(|good| book.at_home(process, &[*good]))?;
            let (water, hydrogen) = (book.solid("H2O")?, book.gas("H2")?);
            let split = Reaction::of_one(&[water], &[hydrogen, book.gas("O2")?])?;
            let kmol = 1000.0 / hydrogen.weight / process.yields.max(0.1);
            let tonnes = kmol * water.weight / 1000.0;
            let mut page = Page::new(book, good, &format!("water_{}", process.key), process);
            page.work(process, tonnes);
            page.recipe.water_m3 += tonnes;
            page.recipe.electric_kwh += split.heat(COLD) * kmol / 3.6 / process.uses.max(0.05);
            page.done(good)
        };
        recipes.extend(one());
    }
    recipes
}
