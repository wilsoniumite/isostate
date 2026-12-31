//! A recipe on its way from the files to the catalogue. All three levels are written in
//! this one form, and from here on nobody asks which level one came from, except the
//! report that counts them.

use super::hands::{Crew, Hands};
use crate::inner::Choice;
use base::Mark;
use facts::{Told, load, raw};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const NATURE: usize = 0;
pub(crate) const PROPERTY: usize = 1;
pub(crate) const HAND: usize = 2;

#[derive(Clone, Debug, Default)]
pub(crate) struct Draft {
    /// As it was written, with what was added after a `+` for each material chosen and
    /// after an `@` for where an ore lies.
    pub key: String,
    /// Which of the three levels it came from.
    pub level: usize,
    pub main: String,
    pub makes: raw::Bill,
    pub takes: raw::Bill,
    pub wears: raw::Bill,
    /// Whoever wrote it said himself what it takes of hand tools, and be it nought: then nobody works that out by its hours.
    pub kit_told: bool,
    pub hours: Crew,
    /// Who makes what it asks for by property.
    pub craft: Option<String>,
    pub heat_mj: f64,
    pub heat_c: f64,
    pub fuels: Vec<String>,
    pub power_kwh: f64,
    pub pumps_kwh: f64,
    pub electric_kwh: f64,
    pub plant: Option<String>,
    pub runs_a_year: f64,
    pub campaign_months: f64,
    pub water_m3: f64,
    /// Tonnes of air that go into what is made.
    pub air_t: f64,
    pub days: f64,
    pub knows: BTreeSet<String>,
    pub at_home: bool,
    pub joins: bool,
    pub spares: Vec<String>,
    pub tells: Option<raw::Tells>,
    pub sky: Option<raw::BySky>,
    /// The ore it wants under it, where that lies, and the tonnes of barren rock it brings up.
    pub digs: Option<String>,
    pub lies: Option<load::Lies>,
    pub waste_t: f64,
    /// The material that was chosen, for a thing asked for by property.
    pub material: Option<String>,
    /// Years in the weather of the shortest lived of all that was asked for by property.
    /// Nought where nothing was. What always stands in the weather is told apart from beams,
    /// posts and roof frames, which mostly have something over them.
    pub lasts: f64,
    pub lasts_bare: f64,
    /// Of a part of something built: years until use has worn it out, whatever the weather does.
    pub in_use: f64,
    pub mark: Mark,
    /// What whoever wrote it says of its numbers.
    pub told: Told,
}

/// The name under which a thing asked for by its property is a step like any other.
pub(crate) fn asked(key: &str) -> String {
    format!("ask {key}")
}

impl Draft {
    pub fn of(r: &raw::Recipe, level: usize, hands: &Hands) -> Draft {
        let mut takes = raw::Bill::new();
        let (mut water_m3, mut air_t) = (r.water_m3, 0.0);
        for (key, amount) in &r.takes {
            match key.as_str() {
                "water" => water_m3 += amount,
                "air" => air_t += amount,
                _ => add(&mut takes, key, *amount),
            }
        }
        for (key, amount) in &r.asks {
            add(&mut takes, &asked(key), *amount);
        }
        let main = load::main_product(&r.key, &r.makes).unwrap_or_default().to_string();
        Draft {
            key: r.key.clone(),
            level,
            main,
            makes: some(&r.makes),
            takes,
            wears: some(&r.wears),
            kit_told: r.wears.contains_key(load::KIT),
            hours: hands.hours(&r.hours, &r.moves, r.craft.as_deref()),
            craft: r.craft.clone(),
            heat_mj: r.heat_mj,
            heat_c: r.heat_c,
            fuels: r.fuels.clone(),
            power_kwh: r.power_kwh + hands.lifts(&r.moves),
            pumps_kwh: r.pumps_kwh,
            electric_kwh: r.electric_kwh,
            plant: r.plant.clone(),
            runs_a_year: if r.plant.is_some() { r.runs_a_year } else { 0.0 },
            campaign_months: r.campaign_months.clamp(0.0, 12.0),
            water_m3,
            air_t,
            days: r.days,
            knows: r.knows.iter().cloned().collect(),
            at_home: r.at_home,
            joins: r.joins,
            spares: r.spares.clone(),
            tells: r.tells,
            sky: r.sky,
            mark: load::honest(r.mark, &r.source),
            told: told(&r.source, &r.marks),
            ..Default::default()
        }
    }

    /// One way to give what was asked for by property.
    pub fn of_choice(ask: &str, mark: Mark, choice: &Choice, hands: &Hands) -> Draft {
        let main = asked(ask);
        Draft {
            key: format!("{main}.{}", choice.material),
            level: PROPERTY,
            makes: raw::Bill::from([(main.clone(), 1.0)]),
            main,
            takes: some(&choice.goods),
            hours: hands.unnamed_hours(&choice.hours, &choice.moves),
            power_kwh: hands.lifts(&choice.moves),
            knows: choice.knows.iter().cloned().collect(),
            at_home: true,
            material: Some(choice.material.clone()),
            lasts: choice.lasts,
            lasts_bare: choice.lasts_bare,
            mark,
            ..Default::default()
        }
    }

    /// How much of the main product one run gives.
    pub fn yields(&self) -> f64 {
        self.makes.get(&self.main).copied().unwrap_or(0.0)
    }

    /// Everything it uses, whether that goes in or wears out.
    pub fn uses(&self) -> BTreeSet<&str> {
        self.takes.keys().chain(self.wears.keys()).map(String::as_str).collect()
    }

    /// What of one good goes in or wears out in a run.
    pub fn uses_of(&self, key: &str) -> f64 {
        self.takes.get(key).copied().unwrap_or(0.0) + self.wears.get(key).copied().unwrap_or(0.0)
    }
}

/// Where the numbers of an entry come from, as its page tells it.
pub(crate) fn told(source: &str, marks: &BTreeMap<String, Mark>) -> Told {
    Told { source: source.to_string(), surer: marks.iter().map(|(field, mark)| (field.clone(), load::honest(*mark, source))).collect() }
}

pub(crate) fn add(bill: &mut raw::Bill, key: &str, amount: f64) {
    if amount != 0.0 {
        *bill.entry(key.to_string()).or_default() += amount;
    }
}

pub(crate) fn add_bill(to: &mut raw::Bill, from: &raw::Bill, times: f64) {
    for (key, amount) in from {
        add(to, key, amount * times);
    }
}

/// The shorter of two lives, where nought says nothing of either.
pub(crate) fn sooner(a: f64, b: f64) -> f64 {
    if a <= 0.0 { b } else if b <= 0.0 { a } else { a.min(b) }
}

/// A bill without the lines that say nought.
fn some(bill: &raw::Bill) -> raw::Bill {
    bill.iter().filter(|(_, n)| **n > 0.0).map(|(k, n)| (k.clone(), *n)).collect()
}
