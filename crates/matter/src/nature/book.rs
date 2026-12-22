//! Every stuff known by its formula: the minerals and compounds of the facts, the plain
//! elements, and the gases of a fire. Answers what a chemist looks up: which oxide does
//! this metal have in a hot draught, what is this ore made of, atom by atom.

use super::formula::Atoms;
use super::heat::{Stuff, entropy_of};
use super::table::{COMPOUNDS, Fuel, GASES, METALS, Metal, NOBLE, SOLIDS};
use facts::raw;
use std::collections::BTreeMap;

const ZERO_C: f64 = 273.15;

pub(super) struct Book<'a> {
    pub facts: &'a raw::File,
    /// Keys of all goods there are. Nothing is made that is not among them.
    pub goods: BTreeMap<&'a str, &'a raw::Good>,
    weights: BTreeMap<String, f64>,
    elements: BTreeMap<String, Stuff>,
    minerals: BTreeMap<&'a str, (&'a raw::Mineral, Stuff)>,
    /// Solids and liquids, the ones with their entropy measured first.
    solids: Vec<Stuff>,
    gases: Vec<Stuff>,
    /// Tonnes of each metal in a tonne of the richest thing that is dug.
    pub richest: BTreeMap<String, f64>,
}

/// One good that a mine sells, as a chemist sees it.
pub(super) struct Charge<'a> {
    pub good: &'a str,
    /// Kilomoles of each mineral in a tonne.
    pub minerals: Vec<(Stuff, f64)>,
    /// Tonnes of strange elements in a tonne, beside the formulas.
    pub traces: BTreeMap<&'a str, f64>,
}

impl Charge<'_> {
    /// Tonnes of an element in a tonne of it, strangers left out.
    pub fn holds(&self, book: &Book, sign: &str) -> f64 {
        self.minerals.iter().map(|(s, n)| n * s.atoms.of(sign)).sum::<f64>() * book.weight_of(sign) / 1000.0
    }
}

impl<'a> Book<'a> {
    pub fn open(facts: &'a raw::File) -> Self {
        let weights: BTreeMap<String, f64> = facts.element.iter().map(|e| (e.key.clone(), e.weight)).collect();
        let mut gases: Vec<Stuff> = Vec::new();
        for (formula, forms, entropy) in GASES {
            if let Some(mut gas) = stuff(formula, *forms, &weights) {
                gas.entropy = *entropy;
                gas.gas = true;
                gases.push(gas);
            }
        }
        let mut solids: Vec<Stuff> = Vec::new();
        for (formula, forms, entropy, melts_c) in SOLIDS {
            if let Some(mut solid) = stuff(formula, *forms, &weights) {
                solid.entropy = if *entropy > 0.0 { *entropy } else { entropy_of(&solid.atoms, 0.0, 0.0, false) };
                solid.melts = melts_c + ZERO_C;
                solids.push(solid);
            }
        }
        let mut minerals = BTreeMap::new();
        for mineral in &facts.mineral {
            let Some(mut one) = stuff(&mineral.formula, mineral.forms_kj, &weights) else { continue };
            one.density = mineral.density;
            // An air is lighter than any solid by a factor of a hundred.
            one.gas = mineral.density > 0.0 && mineral.density < 20.0;
            one.entropy = if mineral.entropy > 0.0 {
                mineral.entropy
            } else if one.gas {
                gases.iter().find(|g| g.atoms == one.atoms).map_or(200.0, |g| g.entropy)
            } else {
                entropy_of(&one.atoms, one.weight, mineral.density, one.atoms.has("H") && one.atoms.has("O"))
            };
            if !one.gas {
                one.melts = mineral.melts_c + ZERO_C;
                match solids.iter_mut().find(|s| s.atoms == one.atoms) {
                    // The facts decide on the heat, the measured entropy stays. Of several
                    // crystals of one make-up the firmest is what a furnace ends with.
                    Some(known) if one.forms > known.forms => known.forms = one.forms,
                    Some(_) => {}
                    None => solids.push(one.clone()),
                }
            }
            minerals.insert(mineral.key.as_str(), (mineral, one));
        }
        let mut elements = BTreeMap::new();
        for element in &facts.element {
            let Some(mut one) = stuff(&element.key, 0.0, &weights) else { continue };
            one.melts = element.melts_c + ZERO_C;
            one.boils = element.boils_c + ZERO_C;
            one.entropy = entropy_of(&one.atoms, one.weight, element.density, false);
            if element.key == "C" {
                one = solids.iter().find(|s| s.formula == "C").cloned().unwrap_or(one);
            }
            elements.insert(element.key.clone(), one);
        }
        let goods = facts.good.iter().map(|g| (g.key.as_str(), g)).collect();
        let mut book = Self { facts, goods, weights, elements, minerals, solids, gases, richest: BTreeMap::new() };
        for charge in book.charges() {
            for metal in METALS {
                let holds = charge.holds(&book, metal.sign);
                let best = book.richest.entry(metal.sign.to_string()).or_default();
                *best = best.max(holds);
            }
        }
        book
    }

    /// Grams a mole.
    pub fn weight_of(&self, sign: &str) -> f64 {
        self.weights.get(sign).copied().unwrap_or(0.0)
    }

    /// Its share of the crust by weight.
    pub fn crust(&self, sign: &str) -> f64 {
        self.facts.element.iter().find(|e| e.key == sign).map_or(0.0, |e| e.crust)
    }

    pub fn element(&self, sign: &str) -> Option<&Stuff> {
        self.elements.get(sign)
    }

    pub fn gas(&self, formula: &str) -> Option<&Stuff> {
        self.gases.iter().find(|g| g.formula == formula)
    }

    pub fn solid(&self, formula: &str) -> Option<&Stuff> {
        let atoms = Atoms::read(formula)?;
        self.solids.iter().find(|s| s.atoms == atoms)
    }

    fn mineral(&self, key: &str) -> Option<&Stuff> {
        self.minerals.get(key).map(|(_, s)| s)
    }

    /// The metal name an element goes by, if one of its goods is among the facts.
    pub fn metal(&self, sign: &str) -> Option<&'static Metal> {
        METALS.iter().find(|m| m.sign == sign && self.goods.contains_key(m.clean))
    }

    /// The good that a plain compound is sold as.
    pub fn compound(&self, formula: &str) -> Option<&'a str> {
        let atoms = Atoms::read(formula)?;
        let named = COMPOUNDS.iter().find(|(f, _)| Atoms::read(f).as_ref() == Some(&atoms));
        named.and_then(|(_, name)| self.known(name)).or_else(|| {
            let own = self.minerals.iter().find(|(key, (_, s))| s.atoms == atoms && self.goods.contains_key(*key));
            own.map(|(key, _)| *key)
        })
    }

    /// Is a good this compound, by its own name or by that of a mineral?
    pub fn is(&self, good: &str, formula: &str) -> bool {
        self.compound(formula) == Some(good)
            || Atoms::read(formula).is_some_and(|atoms| self.mineral(good).is_some_and(|s| s.atoms == atoms))
    }

    pub fn processes(&self, kind: raw::ProcessKind) -> impl Iterator<Item = &'a raw::Process> {
        self.facts.process.iter().filter(move |p| p.kind == kind)
    }

    /// A good's key, if there is such a good.
    pub fn known(&self, good: &str) -> Option<&'a str> {
        self.goods.get_key_value(good).map(|(key, _)| *key)
    }

    /// A fuel that also takes the oxygen from an ore. None for gas and oil, which only heat.
    pub fn fuel(&self, good: &str) -> Option<Fuel<'a>> {
        let (key, sold) = self.goods.get_key_value(good)?;
        let burns = sold.burns.filter(|b| b.mj > 0.0 && b.carbon > 0.0)?;
        let kilograms = crate::burning::weight_t(sold) * 1000.0;
        (kilograms > 0.0).then(|| Fuel {
            good: *key,
            mj: burns.mj / kilograms,
            carbon: burns.carbon,
            ash: burns.ash,
            sulphur: burns.sulphur,
            hot_c: burns.blown_c,
        })
    }

    /// The coal somebody would lay beside a charge that is heated by something else: that with
    /// the most carbon in it, which is coke, or charcoal where there is none.
    pub fn coal_beside(&self) -> Option<Fuel<'a>> {
        self.goods.keys().filter_map(|good| self.fuel(good)).max_by(|a, b| a.carbon.total_cmp(&b.carbon).then(b.good.cmp(a.good)))
    }

    /// Measures of a good that weigh so many tonnes.
    pub fn measures(&self, good: &str, tonnes: f64) -> f64 {
        match self.goods.get(good) {
            Some(g) if g.weight_kg > 0.0 => tonnes * 1000.0 / g.weight_kg,
            _ => tonnes,
        }
    }

    /// The goods that mines sell, each once. Where several ores are sold under one name a
    /// furnace gets a mixture of them, so their make-ups are averaged. Ores without a
    /// make-up (coal, oil, building stone) have no chemistry here and are left out.
    pub fn charges(&self) -> Vec<Charge<'a>> {
        let mut by_good: BTreeMap<&'a str, Vec<&'a raw::Ore>> = BTreeMap::new();
        for ore in self.facts.ore.iter().filter(|o| !o.made_of.is_empty() && self.goods.contains_key(o.good.as_str())) {
            by_good.entry(ore.good.as_str()).or_default().push(ore);
        }
        by_good.into_iter().filter_map(|(good, ores)| self.charge(good, &ores)).collect()
    }

    fn charge(&self, good: &'a str, ores: &[&'a raw::Ore]) -> Option<Charge<'a>> {
        let mut minerals: Vec<(Stuff, f64)> = Vec::new();
        let mut traces: BTreeMap<&'a str, f64> = BTreeMap::new();
        let part = 1.0 / ores.len() as f64;
        for ore in ores {
            let mut add = |stuff: &Stuff, tonnes: f64| {
                let kmol = tonnes * 1000.0 / stuff.weight;
                match minerals.iter_mut().find(|(s, _)| s.atoms == stuff.atoms) {
                    Some((_, n)) => *n += kmol,
                    None => minerals.push((stuff.clone(), kmol)),
                }
            };
            for (key, share) in &ore.made_of {
                let (mineral, stuff) = self.minerals.get(key.as_str())?;
                add(stuff, share * part);
                for (sign, trace) in &mineral.traces {
                    *traces.entry(sign.as_str()).or_default() += trace * share * part;
                }
            }
            // What nobody named is the common stone of the vein.
            let named: f64 = ore.made_of.values().sum();
            if named < 0.999 {
                add(self.solid("SiO2")?, (1.0 - named) * part);
            }
        }
        Some(Charge { good, minerals, traces })
    }

    /// Does it lie bare in a fire, with no oxygen on it? Gold always, mercury above 500
    /// degrees.
    pub fn bare(&self, sign: &str, kelvin: f64) -> bool {
        self.in_air(sign, kelvin).is_none() && (NOBLE.contains(&sign) || self.in_smoke(sign).is_some())
    }

    /// What an element turns into in a hot draught of air: of all its oxides the one that
    /// holds together best there. None if none does, or none is written down.
    pub fn in_air(&self, sign: &str, kelvin: f64) -> Option<&Stuff> {
        let bare = self.element(sign)?;
        let oxygen = self.gas("O2")?;
        self.oxides(sign)
            .map(|oxide| {
                let metal = oxide.atoms.of(sign);
                let drive = (oxide.free(kelvin) - 0.5 * oxide.atoms.of("O") * oxygen.free(kelvin)) / metal - bare.free(kelvin);
                (oxide, drive)
            })
            .filter(|(_, drive)| *drive < 0.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(oxide, _)| oxide)
    }

    /// The oxide with the least oxygen: what a smoky fire leaves of a metal that it does
    /// not free, and what goes into the slag.
    pub fn in_smoke(&self, sign: &str) -> Option<&Stuff> {
        let rich = |s: &Stuff| s.atoms.of("O") / s.atoms.of(sign);
        self.oxides(sign).min_by(|a, b| rich(a).total_cmp(&rich(b)))
    }

    /// Kilojoules with which a metal holds the last of its oxygen in a hot fire, for each
    /// atom of it. Nought for gold and its like. The one that holds it less firmly gives it
    /// up first, and to the metal of the other: copper before iron, iron before manganese.
    pub fn holds_oxygen(&self, sign: &str, kelvin: f64) -> f64 {
        let (Some(low), Some(bare), Some(oxygen)) = (self.in_smoke(sign), self.element(sign), self.gas("O2")) else {
            // Nobody has written down an oxide. Gold has none worth the name; of the rest it
            // is safer to think that they hold on to it.
            return if NOBLE.contains(&sign) { 0.0 } else { f64::INFINITY };
        };
        let (metal, held) = (low.atoms.of(sign), low.atoms.of("O"));
        ((metal * bare.free(kelvin) + 0.5 * held * oxygen.free(kelvin) - low.free(kelvin)) / held).max(0.0)
    }

    /// The carbide with the least carbon in it, if the metal makes one.
    pub fn carbide(&self, sign: &str) -> Option<&Stuff> {
        let rich = |s: &Stuff| s.atoms.of("C") / s.atoms.of(sign);
        self.solids.iter().filter(|s| s.atoms.partner("C") == Some(sign)).min_by(|a, b| rich(a).total_cmp(&rich(b)))
    }

    /// Does a trace of sulphur make it crumble when it is hot? It does if its sulphide,
    /// the one with the least sulphur, melts before the metal.
    pub fn falls_apart(&self, sign: &str) -> bool {
        let rich = |s: &Stuff| s.atoms.of("S") / s.atoms.of(sign);
        let sulphide =
            self.solids.iter().filter(|s| s.atoms.partner("S") == Some(sign)).min_by(|a, b| rich(a).total_cmp(&rich(b)));
        match (sulphide, self.element(sign)) {
            (Some(sulphide), Some(bare)) => sulphide.melts < bare.melts,
            _ => false,
        }
    }

    fn oxides(&self, sign: &str) -> impl Iterator<Item = &Stuff> {
        // The fumes of sulphur and carbon stand among the gases and are found there.
        let gas = matches!(sign, "S" | "C" | "H" | "N" | "Cl" | "F");
        let from = if gas { &self.gases } else { &self.solids };
        from.iter().filter(move |s| s.atoms.partner("O") == Some(sign))
    }

    /// Is this good among what mines sell, and mostly this compound? Limestone for
    /// calcite, sand for quartz: found by what they are, whatever they are called.
    pub fn sold_as_rock(&self, formula: &str) -> Option<(&'a str, f64)> {
        let atoms = Atoms::read(formula)?;
        let mut best: Option<(&'a str, f64)> = None;
        for ore in &self.facts.ore {
            let share: f64 = ore
                .made_of
                .iter()
                .filter(|(key, _)| self.minerals.get(key.as_str()).is_some_and(|(_, s)| s.atoms == atoms))
                .map(|(_, share)| share)
                .sum();
            if let Some(good) = self.known(&ore.good)
                && share > best.map_or(0.5, |(_, s)| s)
            {
                best = Some((good, share));
            }
        }
        best.or_else(|| Some((self.compound(formula)?, 1.0)))
    }

    /// Has somebody written by hand how a good is made from this, in this plant, by people
    /// who know no more than that? Then nature does not write it a second time.
    pub fn by_hand(&self, good: &str, from: &str, plant: Option<&str>, knows: &[String]) -> bool {
        self.facts.recipe.iter().any(|r| {
            made_in(r) == good
                && r.plant.as_deref() == plant
                && (from == good || r.takes.contains_key(from))
                && r.knows.iter().all(|idea| knows.contains(idea))
        })
    }

    /// Is a process done in a plant where any of these goods is made? What people have
    /// written of a plant is what it is used for: nobody smelts tin in a zinc retort. A
    /// good that nobody has written a word about, a metal somebody has just thought of, is
    /// tried in all of them.
    pub fn at_home(&self, process: &raw::Process, goods: &[&str]) -> bool {
        let mut written = self.facts.recipe.iter().filter(|r| goods.contains(&made_in(r))).peekable();
        process.plant.is_none() || written.peek().is_none() || written.any(|r| r.plant == process.plant)
    }
}

/// The good a recipe is for: what stands before the dot.
pub(super) fn made_in(recipe: &raw::Recipe) -> &str {
    recipe.key.split('.').next().unwrap_or_default()
}

fn stuff(formula: &str, forms: f64, weights: &BTreeMap<String, f64>) -> Option<Stuff> {
    let atoms = Atoms::read(formula)?;
    let weight = atoms.weight(weights)?;
    Some(Stuff {
        formula: formula.to_string(),
        atoms,
        weight,
        forms,
        entropy: 0.0,
        melts: f64::INFINITY,
        boils: f64::INFINITY,
        density: 0.0,
        gas: false,
    })
}
