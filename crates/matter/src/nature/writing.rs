//! Writes down what the chemistry found, in the form in which a person would have written
//! the recipe: for one tonne of what it makes.

use super::book::{Book, made_in};
use crate::closing::AT_WORK;
use base::Mark;
use facts::raw;

/// Metres that a charge is wheeled across a yard, and lifted to the mouth of a furnace.
const YARD: f64 = 40.0;
const MOUTH: f64 = 5.0;
/// People in a plant of size 1 when nothing at all says how much it makes: as many as page 10
/// sees a works begin with.
const PEOPLE: f64 = 20.0;

pub(super) struct Page<'b, 'a> {
    book: &'b Book<'a>,
    pub recipe: raw::Recipe,
    /// The process whose plant it is done in.
    main: &'a raw::Process,
}

impl<'b, 'a> Page<'b, 'a> {
    /// `way` is what stands behind the dot: the ore, the process, the fuel.
    pub fn new(book: &'b Book<'a>, good: &str, way: &str, main: &'a raw::Process) -> Self {
        let recipe = raw::Recipe {
            key: format!("{good}.{way}"),
            makes: raw::Bill::from([(good.to_string(), book.measures(good, 1.0))]),
            plant: main.plant.clone(),
            // It may stand under one roof with whoever digs the ore or uses the metal.
            joins: true,
            mark: Mark::WorkedOut,
            source: format!("worked out by crates/matter/src/nature.rs from heats of forming and the process {}", main.key),
            ..raw::Recipe::default()
        };
        Self { book, recipe, main }
    }

    /// Hours, power and ideas of one process, for so many tonnes put in.
    pub fn work(&mut self, process: &raw::Process, tonnes: f64) {
        let (to, by) = (&mut self.recipe.hours, &process.hours);
        to.hauling += by.hauling * tonnes;
        to.tending += by.tending * tonnes;
        to.clerking += by.clerking * tonnes;
        to.judging += by.judging * tonnes;
        to.being_there += by.being_there * tonnes;
        self.recipe.power_kwh += process.power_kwh * tonnes;
        self.recipe.moves.push(raw::Shift { tonnes, along_m: YARD, up_m: MOUTH });
        for idea in &process.knows {
            if !self.recipe.knows.contains(idea) {
                self.recipe.knows.push(idea.clone());
            }
        }
    }

    /// So many tonnes of a good go in.
    pub fn take(&mut self, good: &str, tonnes: f64) {
        put(&mut self.recipe.takes, good, self.book.measures(good, tonnes));
    }

    /// So many tonnes of air end in what is made.
    pub fn take_air(&mut self, tonnes: f64) {
        put(&mut self.recipe.takes, "air", tonnes);
    }

    /// So many tonnes come out beside, if that is a good at all.
    pub fn give(&mut self, good: &str, tonnes: f64) {
        if self.book.goods.contains_key(good) {
            put(&mut self.recipe.makes, good, self.book.measures(good, tonnes));
        }
    }

    /// Fumes are no good but a step, so they are not looked up.
    pub fn give_fumes(&mut self, tonnes: f64) {
        put(&mut self.recipe.makes, super::FUMES, tonnes);
        // Half the weight of sulphur dioxide is oxygen that came out of the air.
        self.take_air(0.5 * tonnes);
    }

    /// Heat from a fire that burns beside the charge. Of two such fires the hotter one
    /// decides on the fuel.
    pub fn heat(&mut self, mj: f64, kelvin: f64, fuels: &[String]) {
        if mj <= 0.0 {
            return;
        }
        self.recipe.heat_mj += mj;
        let celsius = kelvin - 273.15;
        if celsius > self.recipe.heat_c {
            self.recipe.heat_c = celsius;
            self.recipe.fuels = fuels.iter().filter(|f| self.book.goods.contains_key(f.as_str())).cloned().collect();
        }
    }

    /// Finished, unless somebody has written the same by hand.
    pub fn done(mut self, from: &str) -> Option<raw::Recipe> {
        let r = &mut self.recipe;
        r.knows.sort();
        let good = made_in(r).to_string();
        if self.book.by_hand(&good, from, r.plant.as_deref(), &r.knows) {
            return None;
        }
        if r.plant.is_some() {
            r.runs_a_year = runs(self.book, self.main, &good, &r.hours);
        } else {
            r.at_home = r.knows.is_empty();
        }
        Some(self.recipe)
    }
}

fn put(bill: &mut raw::Bill, key: &str, amount: f64) {
    if amount > 1e-9 {
        *bill.entry(key.to_string()).or_default() += amount;
    }
}

/// How many tonnes of a good a plant of size 1 makes in a year. Where the process does not
/// say, whoever wrote recipes by hand for the same plant is asked: first those that make the
/// same thing, then all of them. If nobody did, it is reckoned from the hours.
fn runs(book: &Book, process: &raw::Process, good: &str, hours: &raw::Work) -> f64 {
    if process.a_year_t > 0.0 {
        return process.a_year_t;
    }
    let tonnes_a_year = |r: &raw::Recipe| -> f64 {
        let main = made_in(r);
        let weight = book.goods.get(main).map_or(0.0, |g| g.weight_kg / 1000.0);
        r.runs_a_year * r.makes.get(main).copied().unwrap_or(0.0) * weight
    };
    let same_plant =
        || book.facts.recipe.iter().filter(move |r| r.plant.is_some() && r.plant == process.plant && r.runs_a_year > 0.0);
    let of = |list: Vec<f64>| -> Option<f64> {
        let list: Vec<f64> = list.into_iter().filter(|t| *t > 0.0).collect();
        if list.is_empty() { None } else { Some(list.iter().sum::<f64>() / list.len() as f64) }
    };
    of(same_plant().filter(|r| r.makes.contains_key(good)).map(tonnes_a_year).collect())
        .or_else(|| of(same_plant().map(tonnes_a_year).collect()))
        .unwrap_or_else(|| {
            let all = hours.hauling + hours.tending + hours.clerking + hours.judging + hours.being_there;
            PEOPLE * AT_WORK.value / all.max(1.0)
        })
}
