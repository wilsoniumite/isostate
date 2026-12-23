//! Metals out of ores by fire. Nobody wrote down here which ore gives which metal with
//! what. For every ore, every metal in it, every furnace and every fuel the same few
//! questions are asked, and what passes all of them is a recipe:
//!
//! 1. **What does the ore turn into in a hot draught?** Sulphur burns away, limestone and
//!    water give up their gas, metals become oxides. Gold and mercury do not even do that.
//! 2. **At what heat does carbon take the oxygen?** Where the free energy of the two sides
//!    crosses (`heat.rs`), and not before the ore stirs, at half its melting point. That comes
//!    out at 350 °C for lead, 500 for copper, 670 for iron, 720 for tin, 990 for zinc, 1,950
//!    for aluminium.
//! 3. **What state is the metal in at that heat?** A liquid is run off. A solid comes as a
//!    lump that has to be hammered: a bloom. One that dissolves carbon melts far earlier
//!    with it, and in a furnace hot enough for that it runs as cast metal. A vapour is lost
//!    unless there is a condenser, and some catch the oxygen back on the way to it.
//! 4. **What else comes along?** Whatever holds its oxygen less firmly than the metal that
//!    is wanted. Silver in lead is welcome, copper in iron is not.
//! 5. **Where does the stone go?** Into the slag, which has to run too. Iron oxide makes one
//!    that runs early, so a bloomery pays for its slag with iron. Lime makes one that wants
//!    another 150 degrees and leaves the iron alone.
//! 6. **Are the fuel and the ore clean enough?** Sulphur spoils a metal whose sulphide melts
//!    before the metal does: it runs between the grains, and the hot bar falls apart under the
//!    hammer. Some comes with the coal, and some is left in the ore by its roast.
//!
//! The heat is what the reactions ask and what warms the metal and the slag, over the
//! share that the furnace puts to use. What goes up the chimney is part of what it loses.

use super::balance::{COLD, Reaction};
use super::book::{Book, Charge};
use super::heat::Stuff;
use super::table::{Fuel, Metal};
use base::maths::exp;
use std::collections::BTreeMap;

/// Kelvin above its melting point at which a metal runs from a tap hole and not just drips.
const RUNS: f64 = 80.0;
/// Kelvin at which slags run: of iron oxide and sand (fayalite, 1,205 °C), and of lime,
/// clay and sand.
const IRON_SLAG: f64 = 1480.0;
const LIME_SLAG: f64 = 1623.0;
/// Hammered at this share of its melting point a metal welds to itself: iron at 1,175 °C.
const WELDS: f64 = 0.8;
/// Degrees over the balance point at which a furnace makes headway.
const BRISK: f64 = 100.0;
/// Kilojoules, for each oxygen, with which a vapour may be drawn back to it on the way to
/// the condenser before nothing arrives. Zinc is drawn with some 20, magnesium with 200.
const DRAWN_BACK: f64 = 40.0;
/// Kilojoules by which these sums may be wrong for each atom of carbon in a carbide.
const UNSURE: f64 = 25.0;
/// Another metal that comes along spoils the one that is wanted from this share on.
const STRANGERS: f64 = 0.1;
/// Below this share of an ore nobody smelts it for a metal, nor below this share of what
/// the richest ore of that metal holds.
const WORTH_IT: f64 = 0.05;
const BESIDE_THE_BEST: f64 = 0.33;
/// Stone up to this share of the metal is skimmed off as dross and needs no slag.
const DROSS: f64 = 0.1;
/// Tonnes of sulphur that a tonne of lime slag holds back from the metal, and the share in
/// a metal that already spoils it.
const LIME_HOLDS: f64 = 0.02;
const HOT_SHORT: f64 = 0.001;
/// Phosphorus in a metal above this share makes it snap in the cold.
const COLD_SHORT: f64 = 0.001;
/// Sulphur or arsenic above this share of an ore has to be roasted out first.
const RAW: f64 = 0.01;
/// And of that sulphur a good roast still leaves this share in it. Pyrite of 48 parts in a hundred
/// came out of the acid makers' kilns weighing seven tenths, with 3 to 4 parts in it (G. Lunge,
/// Sulphuric Acid and Alkali, from memory).
const ROAST_LEAVES: f64 = 0.05;
/// The heat of a roasting hearth, and that of a smelting furnace, at which metals are
/// compared: kelvin.
const ROAST: f64 = 1000.0;
pub(super) const FIRE: f64 = 1500.0;

/// An ore after a hot draught has gone through it.
pub(super) struct Calcine {
    /// Kilomoles of each element that is left, for a tonne of ore, its oxygen not counted.
    pub left: BTreeMap<String, f64>,
    /// The whole change, balanced. Below nought in heat when the ore burns by itself.
    pub change: Reaction,
    /// Tonnes of sulphur dioxide.
    pub fumes_t: f64,
    /// Tonnes of sulphur that the roast leaves behind.
    pub sour_t: f64,
    /// Sulphur or arsenic were in it: it wants a roast of its own.
    pub roasted: bool,
    /// Kelvin at which its stubbornest sulphide catches.
    pub catches: f64,
}

/// Turns a tonne of ore into what a hot draught leaves of it. None for ores whose
/// strangers do not leave: salts of chlorine and fluorine, nitrates.
pub(super) fn calcine(book: &Book, charge: &Charge) -> Option<Calcine> {
    let mut left: BTreeMap<String, f64> = BTreeMap::new();
    let mut change = Reaction::default();
    let mut catches: f64 = COLD;
    for (stuff, kmol) in &charge.minerals {
        change.take(stuff, *kmol);
        for (sign, n) in stuff.atoms.iter() {
            *left.entry(sign.to_string()).or_default() += n * kmol;
        }
        if stuff.atoms.has("S") && !stuff.atoms.has("O") {
            catches = catches.max(stuff.stirs());
        }
    }
    let mut take_out = |sign: &str| left.remove(sign).unwrap_or(0.0);
    let brought = take_out("O");
    let (sulphur, carbon, hydrogen) = (take_out("S"), take_out("C"), take_out("H"));
    let (fluorine, chlorine, nitrogen) = (take_out("F"), take_out("Cl"), take_out("N"));
    // White arsenic flies off at 465 degrees and lies as dust in the flue.
    let arsenic = take_out("As");
    // A little fluorine holds on to lime and goes with it into the slag. More of it, or
    // any other salt, is no business of a furnace.
    let bound = 0.5 * fluorine;
    if bound > 0.0 {
        let lime = left.get_mut("Ca").filter(|ca| **ca >= bound)?;
        *lime -= bound;
        change.give(book.solid("CaF2")?, bound);
    }
    if chlorine > 0.05 || nitrogen > 0.05 {
        return None;
    }
    change.give(book.gas("SO2")?, sulphur);
    change.give(book.gas("CO2")?, carbon);
    change.give(book.gas("H2O")?, 0.5 * hydrogen);
    if arsenic > 0.0 {
        change.give(book.solid("As2O3")?, 0.5 * arsenic);
    }
    let mut taken_up = 2.0 * sulphur + 2.0 * carbon + 0.5 * hydrogen + 1.5 * arsenic;
    for (sign, kmol) in &left {
        match book.in_air(sign, ROAST) {
            Some(oxide) => {
                let of_it = kmol / oxide.atoms.of(sign);
                change.give(oxide, of_it);
                taken_up += of_it * oxide.atoms.of("O");
            }
            None => change.give(book.element(sign)?, *kmol),
        }
    }
    // Pyrolusite gives off oxygen where a sulphide takes it up.
    let air = 0.5 * (taken_up - brought);
    let oxygen = book.gas("O2")?;
    if air > 0.0 { change.take(oxygen, air) } else { change.give(oxygen, -air) }
    // Bits of salt in the ore were left out of account. An ore where that matters is refused.
    if change.uneven() > 0.02 && chlorine + nitrogen <= 0.0 {
        return None;
    }
    let share = |kmol: f64, sign: &str| kmol * book.weight_of(sign) / 1000.0;
    let roasted = share(sulphur, "S") + share(arsenic, "As") > RAW;
    Some(Calcine {
        fumes_t: sulphur * book.gas("SO2")?.weight / 1000.0,
        sour_t: if roasted { ROAST_LEAVES * share(sulphur, "S") } else { 0.0 },
        roasted,
        catches,
        left,
        change,
    })
}

/// Kelvin at which a mineral lets go of its carbon dioxide or its water. None for those that
/// have neither.
pub(super) fn gives_up_gas(book: &Book, stone: &Stuff) -> Option<f64> {
    let metals: Vec<&str> = stone.atoms.iter().map(|(sign, _)| sign).filter(|s| !matches!(*s, "O" | "C" | "H")).collect();
    // Clays and other stones of several metals let go somewhere below limestone, and are
    // never what a kiln waits for.
    let [metal] = metals[..] else { return None };
    let oxide = book.in_smoke(metal)?;
    let gas = match (stone.atoms.has("C"), stone.atoms.has("H")) {
        (true, false) => book.gas("CO2")?,
        (false, true) => book.gas("H2O")?,
        _ => return None,
    };
    Reaction::of_one(&[stone], &[oxide, gas])?.runs_from()
}

/// What takes the oxygen away.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Taker {
    Carbon,
    Hydrogen,
}

/// The state in which a furnace gives a metal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum State {
    Clean,
    WithCarbon,
    Solid,
    Vapour,
}

/// Where the heat comes from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum HeatBy<'a> {
    /// The coal that takes the oxygen burns in the same heap.
    SameCoal,
    /// Another fuel beside it, a good.
    Beside(&'a str),
    Current,
}

/// One furnace with one fuel.
pub(super) struct Hearth<'a> {
    pub taker: Taker,
    /// The good that takes the oxygen, and what is in it. None for hydrogen.
    pub carbon: Option<Fuel<'a>>,
    pub heat_by: HeatBy<'a>,
    /// The kelvin it reaches.
    pub reaches: f64,
    pub condenser: bool,
    /// Shares, as in the process.
    pub uses: f64,
    pub yields: f64,
}

/// What comes out of one tonne of ore.
#[derive(Default)]
pub(super) struct Heat {
    /// Tonnes sold under the metal's name.
    pub metal_t: f64,
    pub good: &'static str,
    /// Kilomoles of carbon used up by the ore, and dissolved in the metal; of hydrogen.
    pub carbon: f64,
    pub hydrogen: f64,
    pub limestone_t: f64,
    pub sand_t: f64,
    pub slag_t: f64,
    /// Megajoules that have to reach the charge.
    pub heat_mj: f64,
    pub kelvin: f64,
    /// Other metals that came along, by sign, in tonnes.
    pub along: Vec<(String, f64)>,
    /// They are too many to leave in: this metal is worth nothing before it is refined.
    pub dirty: bool,
}

/// The least heat at which a taker frees a metal from the oxide it has in air. A bare metal
/// is free already.
pub(super) fn let_go(book: &Book, sign: &str, taker: Taker) -> Option<f64> {
    if book.bare(sign, ROAST) {
        return Some(COLD);
    }
    let oxide = book.in_air(sign, ROAST)?;
    let metal = book.element(sign)?;
    let change = match taker {
        Taker::Carbon => Reaction::of_one(&[oxide, book.element("C")?], &[metal, book.gas("CO")?]),
        Taker::Hydrogen => Reaction::of_one(&[oxide, book.gas("H2")?], &[metal, book.gas("H2O")?]),
    }?;
    Some(change.runs_from()?.max(oxide.stirs()))
}

/// The metals somebody could smelt an ore for: enough of it, sold under a name, and not
/// far poorer than the richest ore of the same metal. There is iron in bauxite.
pub(super) fn sought(book: &Book, calcine: &Calcine) -> Vec<(&'static Metal, f64)> {
    let mut metals: Vec<(&'static Metal, f64)> = calcine
        .left
        .iter()
        .filter_map(|(sign, kmol)| Some((book.metal(sign)?, kmol * book.weight_of(sign) / 1000.0)))
        .filter(|(metal, tonnes)| {
            let richest = book.richest.get(metal.sign).copied().unwrap_or(0.0);
            *tonnes >= WORTH_IT && *tonnes >= BESIDE_THE_BEST * richest
        })
        .collect();
    metals.sort_by(|a, b| b.1.total_cmp(&a.1));
    metals
}

/// Does carbon take a firmer hold of the metal than the metal can be freed from? Then a
/// furnace gives a carbide and no metal, as with titanium and aluminium.
fn turns_to_carbide(book: &Book, sign: &str, kelvin: f64) -> bool {
    let (Some(bare), Some(carbon)) = (book.element(sign), book.element("C")) else { return false };
    book.carbide(sign).is_some_and(|carbide| {
        Reaction::of_one(&[bare, carbon], &[carbide])
            .is_some_and(|r| r.free(kelvin) / r.taken("C").max(0.01) < UNSURE)
    })
}

/// How the metal comes out of this hearth, and how hot it has to be for that.
fn state(book: &Book, calcine: &Calcine, metal: &Metal, hearth: &Hearth, slag_runs: f64) -> Option<(State, f64)> {
    let bare = book.element(metal.sign)?;
    let from = let_go(book, metal.sign, hearth.taker)?;
    let reaches = |kelvin: f64| kelvin <= hearth.reaches;
    let native = from <= COLD;
    // Mercury comes free while its sulphur burns, and that is hotter than it boils. No
    // oxygen draws it back.
    if native && calcine.roasted && bare.boils <= ROAST {
        return (hearth.condenser && reaches(ROAST)).then_some((State::Vapour, ROAST));
    }
    if bare.boils <= from {
        // On the way to the condenser it meets the gas that let it go. How hard that pulls
        // it back is the free energy at the point where it turns liquid.
        let oxide = book.in_air(metal.sign, ROAST)?;
        let back = Reaction::of_one(&[oxide, book.element("C")?], &[bare, book.gas("CO")?])?;
        let drawn = back.free(bare.boils - 1.0) / back.given("CO").max(0.01);
        let hot = from + BRISK;
        return (hearth.condenser && drawn <= DRAWN_BACK && reaches(hot)).then_some((State::Vapour, hot));
    }
    // At the balance point nothing happens yet.
    let briskly = if native { from } else { from + BRISK };
    let melted = briskly.max(bare.melts + RUNS).max(slag_runs);
    if hearth.taker == Taker::Carbon && !native {
        if metal.carbon.is_none() {
            return (reaches(melted) && !turns_to_carbide(book, metal.sign, melted)).then_some((State::Clean, melted));
        }
        // Where carbon does no harm it is taken up as soon as the furnace is hot enough
        // for the two to melt together, and that is long before the metal would by itself.
        if let Some((with_carbon, _)) = metal.eutectic {
            let hot = briskly.max(with_carbon + RUNS).max(LIME_SLAG);
            if reaches(hot) {
                return Some((State::WithCarbon, hot));
            }
        }
    } else if reaches(melted) {
        return Some((State::Clean, melted));
    }
    // It never melts. What only goes into steel may stay a powder. The rest is hammered
    // together, and for that the slag has to run out of it.
    metal.solid?;
    let for_steel = metal.solid == Some(metal.clean) && metal.carbon.is_some();
    let hot = if for_steel { briskly } else { briskly.max(WELDS * bare.melts).max(slag_runs) };
    reaches(hot).then_some((State::Solid, hot))
}

/// Smelts a tonne of ore for one metal in one hearth. None when that cannot be done.
pub(super) fn smelt(book: &Book, calcine: &Calcine, metal: &'static Metal, hearth: &Hearth) -> Option<Heat> {
    let sign = metal.sign;
    let wanted = *calcine.left.get(sign)?;
    let bare = book.element(sign)?;
    // A first look, without slag, tells what will be stone and what will be metal.
    let least = let_go(book, sign, hearth.taker)?;
    let mut change = Reaction::default();
    let mut along: Vec<(String, f64)> = Vec::new();
    let (mut acid, mut base, mut iron, mut stone_t) = (0.0, 0.0, 0.0, 0.0);
    let mut stays: Vec<(String, f64)> = Vec::new();
    let own_hold = book.holds_oxygen(sign, FIRE);
    for (other, kmol) in &calcine.left {
        if other == sign {
            continue;
        }
        // Just enough coal is laid in for the metal that is wanted. So whatever holds its
        // oxygen less firmly comes along, and nothing else does. Where bare metal is only
        // melted, nothing takes oxygen from anything.
        let bare_already = book.bare(other, ROAST);
        if bare_already || (least > COLD && book.holds_oxygen(other, FIRE) < own_hold) {
            along.push((other.clone(), *kmol));
            continue;
        }
        stays.push((other.clone(), *kmol));
        let Some(oxide) = book.in_smoke(other) else { continue };
        let of_it = kmol / oxide.atoms.of(other);
        stone_t += of_it * oxide.weight / 1000.0;
        match other.as_str() {
            "Si" | "Ti" | "Al" | "P" | "B" => acid += of_it,
            "Fe" => iron += of_it,
            _ => base += of_it,
        }
    }
    let metal_guess = wanted * bare.weight / 1000.0;
    let running_slag = stone_t > DROSS * metal_guess;
    // Iron oxide of the ore itself is the cheapest flux there is. It takes two of it for
    // one of sand.
    let own_iron = if sign == "Fe" { f64::INFINITY } else { iron };
    let iron_does = own_iron >= acid;
    let slag_runs = match (running_slag, iron_does) {
        (false, _) => COLD,
        (true, true) => IRON_SLAG,
        (true, false) => LIME_SLAG,
    };
    let (state, kelvin) = state(book, calcine, metal, hearth, slag_runs)?;
    let phosphorus: f64 =
        along.iter().filter(|(other, _)| other == "P").map(|(_, kmol)| kmol * book.weight_of("P") / 1000.0).sum();
    let good = match state {
        State::Clean | State::Vapour => metal.clean,
        State::WithCarbon => match metal.carbon_pure.filter(|good| book.goods.contains_key(good)) {
            Some(pure) if phosphorus < COLD_SHORT * metal_guess => pure,
            _ => metal.carbon?,
        },
        State::Solid => metal.solid?,
    };
    // In a retort nothing has to run: the ash is raked out.
    let slagged = running_slag && state != State::Vapour;
    let limed = slagged && (state == State::WithCarbon || !iron_does);

    // Iron that the slag of a bloomery keeps for itself.
    let eaten = if sign == "Fe" && slagged && !limed { (2.0 * acid - iron - base).max(0.0) } else { 0.0 };
    let fumes = bare.fumes(kelvin).min(0.95);
    let blown = if state == State::Vapour { 0.0 } else { (fumes / (1.0 - fumes)).min(1.0) };
    let got = (wanted - eaten) * hearth.yields * (1.0 - blown);
    if got <= 0.1 * wanted {
        return None;
    }

    // Oxygen that has to be carried off is what the calcine holds and the slag does not.
    let mut oxygen = 0.0;
    let mut put_in = |change: &mut Reaction, other: &str, kmol: f64, freed: f64| -> Option<f64> {
        let bare = book.element(other)?;
        let (Some(oxide), kept) = (book.in_air(other, ROAST), kmol - freed) else {
            change.take(bare, kmol);
            change.give(bare, kmol);
            return Some(0.0);
        };
        let of_it = kmol / oxide.atoms.of(other);
        change.take(oxide, of_it);
        change.give(bare, freed);
        // Where nothing takes oxygen, the oxides stay as the air made them.
        let low = if least > COLD { book.in_smoke(other).unwrap_or(oxide) } else { oxide };
        let still = kept / low.atoms.of(other);
        change.give(low, still);
        oxygen += of_it * oxide.atoms.of("O") - still * low.atoms.of("O");
        Some(still * low.weight / 1000.0)
    };
    let mut slag_t = put_in(&mut change, sign, wanted, got)?;
    for (other, kmol) in &along {
        put_in(&mut change, other, *kmol, *kmol)?;
    }
    for (other, kmol) in &stays {
        slag_t += put_in(&mut change, other, *kmol, 0.0)?;
    }

    let carbon = book.element("C")?;
    let mut heat = Heat { good, kelvin, ..Heat::default() };
    let taken_up = match (state, metal.eutectic) {
        (State::WithCarbon, Some((_, fill))) => fill / (1.0 - fill) * got * bare.weight / carbon.weight,
        _ => 0.0,
    };
    heat.metal_t = (got * bare.weight + taken_up * carbon.weight) / 1000.0;
    match hearth.taker {
        Taker::Carbon => {
            let full = share_burnt_through(book, sign, kelvin);
            let used = oxygen / (1.0 + full);
            change.take(carbon, used + taken_up);
            change.give(carbon, taken_up);
            change.give(book.gas("CO")?, used * (1.0 - full));
            change.give(book.gas("CO2")?, used * full);
            heat.carbon = used + taken_up;
        }
        Taker::Hydrogen => {
            change.take(book.gas("H2")?, oxygen);
            change.give(book.gas("H2O")?, oxygen);
            heat.hydrogen = oxygen;
        }
    }

    // Without a roast of its own the ore gives off its water and its gas in the furnace.
    let driven_off = if calcine.roasted { 0.0 } else { calcine.change.heat(COLD) };

    // The ash of the fuel is stone too and wants its own flux, and the flux wants fuel. It
    // settles in a few rounds.
    if slagged {
        let quartz = book.solid("SiO2")?;
        let lime = book.solid("CaO")?;
        let rock = book.solid("CaCO3")?;
        let mut ash = 0.0;
        for _ in 0..4 {
            let sour = acid + ash / quartz.weight * 1000.0;
            let (limestone, sand) = if limed {
                ((sour - base - iron).max(0.0), (base - sour).max(0.0))
            } else {
                (0.0, (0.5 * (iron + base) - sour).max(0.0))
            };
            let mut whole = change.clone();
            whole.take(rock, limestone);
            whole.give(lime, limestone);
            whole.give(book.gas("CO2")?, limestone);
            whole.take(quartz, sand);
            whole.give(quartz, sand);
            heat.limestone_t = limestone * rock.weight / 1000.0;
            heat.sand_t = sand * quartz.weight / 1000.0;
            heat.slag_t = slag_t + ash + limestone * lime.weight / 1000.0 + heat.sand_t;
            heat.heat_mj = (whole.heat(kelvin) + driven_off).max(0.0);
            ash = hearth.carbon.map_or(0.0, |fuel| fuel.ash * coal_for(hearth, &fuel, &heat));
        }
    } else {
        heat.slag_t = slag_t;
        heat.heat_mj = (change.heat(kelvin) + driven_off).max(0.0);
    }

    // Sulphur of the fuel and of the ore, against what the slag and the metal can bear.
    if metal.solid.is_some() && least > COLD && book.falls_apart(sign) {
        let brought = calcine.sour_t + hearth.carbon.map_or(0.0, |fuel| fuel.sulphur * coal_for(hearth, &fuel, &heat));
        let held = if limed { LIME_HOLDS * heat.slag_t } else { 0.0 };
        if brought - held > HOT_SHORT * heat.metal_t {
            return None;
        }
    }

    // What is made to be put into steel may bring iron along, and others of its kind.
    let for_steel = metal.carbon == Some(metal.clean);
    let spoilt: f64 = along
        .iter()
        .filter(|(other, _)| !(for_steel && book.metal(other).is_some_and(|m| m.carbon.is_some())))
        .map(|(other, kmol)| kmol * book.weight_of(other) / 1000.0)
        .sum();
    // Only what is a vapour itself gets as far as the condenser.
    heat.dirty = state != State::Vapour && spoilt > STRANGERS * heat.metal_t;
    for (other, kmol) in along {
        let tonnes = kmol * book.weight_of(&other) / 1000.0;
        heat.along.push((other, tonnes));
    }
    Some(heat)
}

/// Tonnes of a coal that one tonne of ore uses up: the carbon that takes the oxygen, and
/// what burns for heat if nothing else does.
pub(super) fn coal_for(hearth: &Hearth, fuel: &Fuel, heat: &Heat) -> f64 {
    let burnt = if hearth.heat_by == HeatBy::SameCoal { heat.heat_mj / hearth.uses / (fuel.mj * 1000.0) } else { 0.0 };
    heat.carbon * 12.011 / 1000.0 / fuel.carbon + burnt
}

/// Carbon first leaves with one oxygen. That gas can take a second from an oxide that does
/// not hold it firmly, and then half the coal does the work. How far it goes is the balance
/// of MO + CO = M + CO2: to the end with copper and lead, a third of the way with iron, not
/// at all with zinc.
fn share_burnt_through(book: &Book, sign: &str, kelvin: f64) -> f64 {
    const GAS: f64 = 0.008314;
    let change = book.in_smoke(sign).and_then(|low| {
        Reaction::of_one(&[low, book.gas("CO")?], &[book.element(sign)?, book.gas("CO2")?])
    });
    let Some(change) = change else { return 1.0 };
    let each = change.free(kelvin) / change.taken("CO").max(0.01);
    let ratio = exp((-each / (GAS * kelvin)).clamp(-30.0, 30.0));
    ratio / (1.0 + ratio)
}
