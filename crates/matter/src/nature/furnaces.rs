//! Every ore held against every furnace: smelting, retorts, refining, and what becomes of
//! the fumes. The chemistry is in `smelt.rs`; here it is put together into recipes.

use super::book::{Book, Charge};
use super::smelt::{self, Calcine, Hearth, HeatBy, Heat, Taker};
use super::table::{METALS, Metal};
use super::writing::Page;
use facts::raw;
use facts::raw::ProcessKind;

const ZERO_C: f64 = 273.15;
/// Degrees over its melting point at which a metal is melted once more to be refined.
const OVER: f64 = 30.0;
/// A metal that gets purer in the fire can be gathered in a lump from this share of its
/// melting point on. Iron: 1,266 °C.
const PASTY: f64 = 0.85;
/// Volts lost between the plates when a metal goes from one to the other in a bath.
const PLATES: f64 = 0.3;
/// Kilowatt hours for a kilomole of electrons and a volt (Faraday).
const KWH_KMOL_VOLT: f64 = 26.8;
/// Kilojoules with which a metal may hold its oxygen if it is burnt off only to be smelted
/// again. Lead has 82, iron 163.
const EASY_BACK: f64 = 100.0;
/// Of what a bath or a hearth parts from the metal, the share that is sold.
const PARTED: f64 = 0.9;
/// An ore with more sulphur than this, by weight, is dug for its sulphur.
const MOSTLY_SULPHUR: f64 = 0.4;

/// One hearth for each fuel a process may burn.
fn hearths<'a>(book: &Book<'a>, process: &'a raw::Process) -> Vec<(&'a str, Hearth<'a>)> {
    let one = |taker, carbon, heat_by, reaches_c: f64| Hearth {
        taker,
        carbon,
        heat_by,
        reaches: reaches_c + ZERO_C,
        condenser: catches(process),
        uses: process.uses.clamp(0.02, 1.0),
        yields: process.yields.clamp(0.0, 1.0),
    };
    let mut all = Vec::new();
    for fuel in &process.fuels {
        let Some(good) = book.known(fuel) else { continue };
        let hot = process.reaches_c;
        if let Some(coal) = book.fuel(good) {
            all.push((good, one(Taker::Carbon, Some(coal), HeatBy::SameCoal, hot.min(coal.hot_c))));
        } else if book.compound("H2") == Some(good) {
            all.push((good, one(Taker::Hydrogen, None, HeatBy::Beside(good), hot)));
        } else if let Some(coal) = book.coal_beside() {
            let heat_by = if is_current(good) { HeatBy::Current } else { HeatBy::Beside(good) };
            all.push((good, one(Taker::Carbon, Some(coal), heat_by, hot)));
        }
    }
    all
}

/// Has it a cool chamber in which what boils off is caught?
fn catches(process: &raw::Process) -> bool {
    process.kind == ProcessKind::Distilling || process.helped_by.iter().any(|h| h.contains("condenser"))
}

/// The one good that comes by wire.
pub(super) fn is_current(good: &str) -> bool {
    good == "electricity"
}

/// All ways of getting a metal out of one ore by fire.
pub(super) fn smelted(book: &Book, charge: &Charge) -> Vec<raw::Recipe> {
    let Some(calcine) = smelt::calcine(book, charge) else { return Vec::new() };
    let mut recipes = Vec::new();
    for (metal, _) in smelt::sought(book, &calcine) {
        let goods = names(metal);
        let furnaces = book.processes(ProcessKind::Smelting).chain(book.processes(ProcessKind::Distilling));
        for process in furnaces.filter(|p| book.at_home(p, &goods)) {
            for (fuel, hearth) in hearths(book, process) {
                let Some(heat) = smelt::smelt(book, &calcine, metal, &hearth) else { continue };
                // What burns off in the retort itself needs no hearth before it.
                let burns_there = smelt::let_go(book, metal.sign, hearth.taker).is_some_and(|k| k <= super::balance::COLD);
                let roasts: Vec<Option<&raw::Process>> = if calcine.roasted && !burns_there {
                    roasts(book, &calcine, process.plant.is_some()).into_iter().map(Some).collect()
                } else {
                    vec![None]
                };
                for roast in roasts {
                    let job = Job { book, charge, calcine: &calcine, process, fuel, hearth: &hearth, heat: &heat, roast };
                    if !heat.dirty {
                        recipes.extend(job.write(None));
                    }
                    for refining in book.processes(ProcessKind::Refining).filter(|p| book.at_home(p, &goods)) {
                        recipes.extend(job.refine(metal.sign, refining).and_then(|parted| job.write(Some(parted))));
                    }
                }
            }
        }
    }
    recipes
}

/// Every name under which a metal is sold.
fn names(metal: &Metal) -> Vec<&'static str> {
    [Some(metal.clean), metal.solid, metal.carbon, metal.carbon_pure].into_iter().flatten().collect()
}

/// The roasts hot enough to set an ore alight. Whoever smelts on a hillside roasts there in
/// a heap; a works with a furnace has a hearth for it.
pub(super) fn roasts<'a>(book: &Book<'a>, calcine: &Calcine, in_works: bool) -> Vec<&'a raw::Process> {
    let all: Vec<&'a raw::Process> =
        book.processes(ProcessKind::Roasting).filter(|p| p.reaches_c + ZERO_C >= calcine.catches).collect();
    let like: Vec<&'a raw::Process> = all.iter().copied().filter(|p| p.plant.is_some() == in_works).collect();
    if like.is_empty() { all } else { like }
}

/// One ore in one furnace, worked out and waiting to be written.
struct Job<'j, 'a> {
    book: &'j Book<'a>,
    charge: &'j Charge<'a>,
    calcine: &'j Calcine,
    process: &'a raw::Process,
    fuel: &'a str,
    hearth: &'j Hearth<'a>,
    heat: &'j Heat,
    roast: Option<&'a raw::Process>,
}

/// What a refining does to the metal of one tonne of ore.
struct Parted<'a> {
    process: &'a raw::Process,
    /// What the metal is sold as now, where that has changed.
    good: Option<&'static str>,
    electric_kwh: f64,
    heat_mj: f64,
    kelvin: f64,
    /// Goods won beside the metal, in tonnes.
    beside: Vec<(&'static str, f64)>,
}

impl<'a> Job<'_, 'a> {
    fn write(&self, parted: Option<Parted<'a>>) -> Option<raw::Recipe> {
        let (book, heat) = (self.book, self.heat);
        let mut way = format!("{}_{}_{}", self.charge.good, self.process.key, self.fuel);
        let got = heat.metal_t * parted.as_ref().map_or(1.0, |p| p.process.yields);
        if got <= 0.0 {
            return None;
        }
        for more in [self.roast.map(|r| &r.key), parted.as_ref().map(|p| &p.process.key)].into_iter().flatten() {
            way = format!("{way}_{more}");
        }
        let saved = self.roast.map_or(1.0, |r| r.yields.clamp(0.1, 1.0));
        // Tonnes that go into the furnace, and tonnes of raw ore, for a tonne of metal.
        let each = 1.0 / got;
        let ore = each / saved;
        // What comes to a plate has left its carbon behind.
        let good = parted.as_ref().and_then(|p| p.good).unwrap_or(heat.good);
        let mut page = Page::new(book, good, &way, self.process);

        let coal = self.hearth.carbon.map_or(0.0, |fuel| smelt::coal_for(self.hearth, &fuel, heat)) * each;
        if let Some(fuel) = &self.hearth.carbon {
            page.take(fuel.good, coal);
        }
        let need_mj = heat.heat_mj / self.hearth.uses * each;
        match self.hearth.heat_by {
            HeatBy::SameCoal => {}
            HeatBy::Beside(good) => page.heat(need_mj, heat.kelvin, &[good.to_string()]),
            HeatBy::Current => page.recipe.electric_kwh += need_mj / 3.6,
        }
        if heat.hydrogen > 0.0 {
            // A third more than the balance asks for has to stream past to carry the damp off.
            page.take(book.compound("H2")?, heat.hydrogen * 2.016 / 1000.0 * 1.33 * each);
        }
        page.take(self.charge.good, ore);
        if heat.limestone_t > 0.0 {
            let (good, share) = book.sold_as_rock("CaCO3")?;
            page.take(good, heat.limestone_t / share * each);
        }
        if heat.sand_t > 0.0 {
            let (good, share) = book.sold_as_rock("SiO2")?;
            page.take(good, heat.sand_t / share * each);
        }

        if let Some(roast) = self.roast {
            page.work(roast, ore);
            // Most of these ores burn by themselves once they are lit.
            let asks = self.calcine.change.heat(self.calcine.catches).max(0.0);
            page.heat(asks / roast.uses.max(0.02) * ore, self.calcine.catches, &roast.fuels);
        }
        page.work(self.process, each * (1.0 + heat.limestone_t + heat.sand_t) + coal);
        page.give("slag", heat.slag_t * each);
        // A heap in the open has no flue that could lead the fumes anywhere.
        if self.roast.is_some_and(|r| r.plant.is_some()) {
            page.give_fumes(self.calcine.fumes_t * ore);
        }
        if let Some(parted) = parted {
            page.work(parted.process, heat.metal_t * each);
            page.recipe.electric_kwh += parted.electric_kwh * each;
            page.heat(parted.heat_mj * each, parted.kelvin, &parted.process.fuels);
            for (good, tonnes) in parted.beside {
                page.give(good, tonnes * each);
            }
        }
        page.done(self.charge.good)
    }

    /// Parts the metal from the others that came with it. None when this way of refining
    /// cannot, or when there is nothing in it worth parting.
    fn refine(&self, sign: &str, process: &'a raw::Process) -> Option<Parted<'a>> {
        let (book, heat) = (self.book, self.heat);
        let metal = book.element(sign)?;
        let own = book.holds_oxygen(sign, smelt::FIRE);
        // What came along by formula and by trace. A trace goes where its metal goes.
        let mut others: Vec<(&str, f64)> = heat.along.iter().map(|(sign, t)| (sign.as_str(), *t)).collect();
        for (trace, tonnes) in &self.charge.traces {
            if *trace != sign && book.holds_oxygen(trace, smelt::FIRE) <= own {
                others.push((*trace, *tonnes));
            }
        }
        let bare = |sign: &str| book.bare(sign, metal.melts + OVER);
        let mut beside: Vec<(&'static str, f64)> = Vec::new();
        let by_current = process.fuels.iter().any(|f| is_current(f));
        if by_current {
            // From plate to plate goes only what water does not hold back, and the plate has
            // to be mostly that metal, or it crumbles.
            let strangers: f64 = heat.along.iter().map(|(_, t)| t).sum();
            if !super::baths::plates(book, sign) || strangers > 0.5 * heat.metal_t {
                return None;
            }
            for (other, tonnes) in &others {
                if let Some(named) = book.metal(other).filter(|m| m.clean != heat.good) {
                    beside.push((named.clean, tonnes * PARTED));
                }
            }
            if beside.is_empty() && !heat.dirty {
                return None;
            }
            let oxide = book.in_air(sign, ZERO_C + 25.0);
            let electrons = oxide.map_or(1.0, |o| 2.0 * o.atoms.of("O") / o.atoms.of(sign));
            let kmol = heat.metal_t * 1000.0 / metal.weight;
            return Some(Parted {
                process,
                good: book.metal(sign).map(|m| m.clean),
                electric_kwh: kmol * electrons * PLATES * KWH_KMOL_VOLT / process.uses.max(0.05),
                heat_mj: 0.0,
                kelvin: 0.0,
                beside,
            });
        }
        // By fire: whatever burns is blown away from what does not. The metal that burns
        // has to run off as a molten oxide, which lead does and copper does not.
        let reaches = process.reaches_c + ZERO_C;
        let runs_off = |sign: &str| book.in_air(sign, reaches).is_some_and(|o| o.melts + OVER <= reaches);
        if bare(sign) {
            // Silver ore smelted with its lead: the lead is burnt off, and smelted again.
            if metal.melts + OVER > reaches || others.iter().any(|(o, _)| !bare(o) && !runs_off(o)) {
                return None;
            }
            for (other, tonnes) in others.iter().filter(|(o, _)| !bare(o)) {
                if let Some(named) = book.metal(other) {
                    beside.push((named.clean, tonnes * PARTED));
                }
            }
        } else {
            // Lead with a little silver: all the lead is burnt for the silver's sake. Nobody
            // does that to a metal that is hard to win back.
            if heat.dirty || !runs_off(sign) || own > EASY_BACK {
                return None;
            }
            for (other, tonnes) in others.iter().filter(|(o, _)| bare(o)) {
                let named = book.metal(other).filter(|_| book.element(other).is_some_and(|e| e.melts + OVER <= reaches));
                if let Some(named) = named {
                    beside.push((named.clean, tonnes * PARTED));
                }
            }
        }
        if beside.is_empty() {
            return None;
        }
        // The metal is melted once to be burnt and once more to be got back. Burning gives
        // what getting back takes, though never in the same fire.
        let kmol = heat.metal_t * 1000.0 / metal.weight;
        let oxide = book.in_air(sign, reaches);
        let back = oxide.map_or(0.0, |o| o.forms / o.atoms.of(sign));
        Some(Parted {
            process,
            good: None,
            electric_kwh: 0.0,
            heat_mj: kmol * (2.0 * metal.warmed(metal.melts + OVER) + back) / process.uses.max(0.02),
            kelvin: metal.melts.max(ZERO_C + 900.0) + OVER,
            beside,
        })
    }
}

/// Burning the carbon out of a cast metal. Below its own melting point it stiffens as it
/// gets purer and is gathered in a lump: wrought iron. Above it, it stays liquid: steel.
pub(super) fn refined(book: &Book) -> Vec<raw::Recipe> {
    let mut recipes = Vec::new();
    for metal in METALS {
        let (Some(solid), Some((_, fill))) = (metal.solid, metal.eutectic) else { continue };
        let pure = metal.carbon_pure.filter(|good| book.goods.contains_key(good));
        let (Some(bare), Some(carbon), Some(gas)) = (book.element(metal.sign), book.element("C"), book.gas("CO")) else {
            continue;
        };
        // Where carbon never mattered there is nothing to refine.
        let casts = [metal.carbon, pure].into_iter().flatten().filter(|c| *c != metal.clean && book.goods.contains_key(c));
        for (cast, process) in casts.flat_map(|c| book.processes(ProcessKind::Refining).map(move |p| (c, p))) {
            let reaches = process.reaches_c + ZERO_C;
            let (good, kelvin) = if reaches >= bare.melts + OVER {
                (metal.clean, bare.melts + OVER)
            } else if reaches >= PASTY * bare.melts {
                (solid, reaches)
            } else {
                continue;
            };
            // Puddling sweats most of the phosphorus out with the slag. A converter does not.
            if good == metal.clean && pure.is_some_and(|pure| pure != cast) {
                continue;
            }
            if !book.goods.contains_key(good) || process.yields <= 0.0 || !book.at_home(process, &[good]) {
                continue;
            }
            let put_in = 1.0 / process.yields / (1.0 - fill);
            let burnt = put_in * fill * 1000.0 / carbon.weight * gas.forms;
            let warm = put_in * (1.0 - fill) * 1000.0 / bare.weight * bare.warmed(kelvin);
            let mut page = Page::new(book, good, &format!("{cast}_{}", process.key), process);
            page.take(cast, put_in);
            page.work(process, put_in);
            // The metal's own carbon burns in the same open hearth as the fuel, and no more of its
            // heat gets into the metal than of the fuel's: in a finery hardly any, in a converter
            // nearly all, and there it needs no other.
            let need_mj = (warm / process.uses.max(0.01) - burnt).max(0.0);
            if process.fuels.iter().any(|f| is_current(f)) {
                page.recipe.electric_kwh += need_mj / 3.6;
            } else {
                page.heat(need_mj, kelvin, &process.fuels);
            }
            // What the fire takes of the metal itself runs off as slag, with its oxygen.
            page.give("slag", (put_in * (1.0 - fill) - 1.0).max(0.0) * 1.3);
            page.take_air((put_in * (1.0 - fill) - 1.0).max(0.0) * 0.3);
            recipes.extend(page.done(cast));
        }
    }
    recipes
}

/// Fumes made on purpose, from ores that are mostly sulphur, and a sister for every
/// recipe by hand that burns sulphur for its acid.
pub(super) fn fumes(book: &Book, charges: &[Charge]) -> Vec<raw::Recipe> {
    let Some(acid) = book.compound("H2SO4") else { return Vec::new() };
    let (sulphur, fume) = (book.weight_of("S"), book.gas("SO2").map_or(64.06, |g| g.weight));
    let mut recipes = Vec::new();
    for by_hand in book.facts.recipe.iter().filter(|r| r.makes.contains_key(acid) && r.key.starts_with(acid)) {
        let Some((burnt, amount)) = by_hand.takes.iter().find(|(good, _)| book.is(good, "S")) else { continue };
        let tonnes = amount * book.goods.get(burnt.as_str()).map_or(1.0, |g| g.weight_kg / 1000.0);
        let mut sister = by_hand.clone();
        sister.key = format!("{}_fumes", by_hand.key);
        sister.takes.remove(burnt);
        sister.takes.insert(super::FUMES.to_string(), tonnes * fume / sulphur);
        sister.mark = base::Mark::WorkedOut;
        sister.source = format!("{} with the gas of a roast in place of burnt sulphur, by weight of sulphur", by_hand.key);
        recipes.push(sister);
    }
    // With nobody to take them there is no point in making them.
    if recipes.is_empty() {
        return recipes;
    }
    for charge in charges {
        if charge.holds(book, "S") < MOSTLY_SULPHUR || book.is(charge.good, "S") {
            continue;
        }
        let Some(calcine) = smelt::calcine(book, charge) else { continue };
        for roast in roasts(book, &calcine, true).into_iter().filter(|p| p.plant.is_some()) {
            let ore = 1.0 / (calcine.fumes_t * roast.yields.clamp(0.1, 1.0));
            let mut recipe = Page::new(book, super::FUMES, &format!("{}_{}", charge.good, roast.key), roast);
            recipe.take(charge.good, ore);
            recipe.take_air(0.5);
            recipe.work(roast, ore);
            let asks = calcine.change.heat(calcine.catches).max(0.0);
            recipe.heat(asks / roast.uses.max(0.02) * ore, calcine.catches, &roast.fuels);
            recipes.extend(recipe.done(charge.good));
        }
    }
    recipes
}
