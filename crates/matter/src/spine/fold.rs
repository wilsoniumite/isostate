//! Folds steps away. Crushed ore on its way to the furnace is a step: nobody sells it, so
//! it is no good and has no price. Whatever takes a step takes instead all that the step
//! took, so that the sum loses nothing (design page 6).
//!
//! A thing asked for by its property is a step as well: "a boiler", with one way for each
//! material that would do.
//!
//! A recipe with three steps of five ways each would come out as a hundred and twenty-five
//! recipes. Hardly any of them is worth telling apart. Kept are: for each year in which some
//! way of a step first can be had, the cheapest way of every step that can be had by then,
//! and for each material the recipe that uses it wherever it can. (A material may be known
//! and not to be had: the shaft of an engine of 1782 must not wait for rolled steel because
//! that will one day be cheapest.) A step that is a trifle in the whole takes one way and is
//! not told apart at all: nobody founds a steelworks elsewhere for the edge of its saw. What
//! takes no less of anything than another way does, with nothing to show for it, can be the
//! best nowhere, and is left out as well. No number is picked for how many may stay.

use super::Rank;
use super::draft::{Draft, add, add_bill, asked, sooner};
use super::hands::{Hands, add_crew};
use facts::{load, raw};
use std::collections::{BTreeMap, BTreeSet};

base::givens! { pub(crate) GIVENS:
    /// Years a part of a plant lasts when nobody has said.
    UNSAID_YEARS = 40.0, "years", Chosen, "between a machine and a wall";
    /// A step that costs less than this share of the whole is made in one way only.
    TRIFLE = 0.02, "share", Chosen, "less than prices differ from one town to the next";
}

pub(crate) struct Folder<'a> {
    /// Every step there is, and the ways of making it.
    makers: BTreeMap<String, Vec<Draft>>,
    /// Ways finished: with no step left in them, the cheapest first. With them the hours
    /// that one of the step costs by the first.
    done: BTreeMap<String, (f64, Vec<Draft>)>,
    /// Steps being worked out. Meeting one of them again is a ring.
    open: BTreeSet<String>,
    /// What a recipe cost in hours for one of its main product, when everything was
    /// reckoned with the steps still in it, and when everything can first be had. Decides only
    /// which way of a step comes first.
    rank: &'a Rank,
    builds: BTreeMap<&'a str, &'a raw::Build>,
    hands: &'a Hands,
    /// What could not be done, and why.
    pub notes: BTreeSet<(String, String)>,
}

impl<'a> Folder<'a> {
    /// Takes the recipes that make steps. `rest` are those that sell what they make.
    pub fn new(
        drafts: Vec<Draft>,
        steps: &BTreeSet<String>,
        rank: &'a Rank,
        file: &'a raw::File,
        hands: &'a Hands,
    ) -> (Folder<'a>, Vec<Draft>) {
        let mut makers: BTreeMap<String, Vec<Draft>> = steps.iter().map(|s| (s.clone(), Vec::new())).collect();
        let mut rest = Vec::new();
        for draft in drafts {
            match makers.get_mut(&draft.main) {
                Some(ways) => ways.push(draft),
                None => rest.push(draft),
            }
        }
        // Some steps only fall off beside something that is sold: fumes, weak gas. Then
        // whoever wants them has to stand beside that furnace, under one roof.
        for draft in &rest {
            for step in draft.makes.keys() {
                if let Some(ways) = makers.get_mut(step)
                    && ways.iter().all(|w| w.main != *step)
                {
                    ways.push(draft.clone());
                }
            }
        }
        let builds = file.build.iter().map(|b| (b.key.as_str(), b)).collect();
        let folder =
            Folder { makers, done: BTreeMap::new(), open: BTreeSet::new(), rank, builds, hands, notes: BTreeSet::new() };
        (folder, rest)
    }

    fn is_step(&self, key: &str) -> bool {
        self.makers.contains_key(key)
    }

    fn cost(&self, draft: &Draft) -> f64 {
        // A way that cannot be begun anywhere comes last, whatever it says of itself.
        self.rank.cost.get(&draft.key).copied().unwrap_or(f64::INFINITY)
    }

    /// The first year in which each of some ways can be had.
    fn years(&self, ways: &[Draft]) -> Vec<i32> {
        ways.iter().map(|w| self.rank.when(w)).collect()
    }

    /// When a recipe can be followed by whoever is handed its steps.
    fn when_beside_steps(&self, draft: &Draft) -> i32 {
        let mut bare = draft.clone();
        bare.takes.retain(|key, _| !self.is_step(key));
        bare.wears.retain(|key, _| !self.is_step(key));
        self.rank.when(&bare)
    }

    /// Every way of making a step, with nothing in it but goods.
    fn ways_of(&mut self, step: &str) -> Vec<Draft> {
        if let Some((_, ways)) = self.done.get(step) {
            return ways.clone();
        }
        if !self.open.insert(step.to_string()) {
            self.notes.insert((step.to_string(), "is a step that needs itself, and no way round it was found".to_string()));
            return Vec::new();
        }
        let mut ways = Vec::new();
        for maker in self.told_apart(self.makers.get(step).cloned().unwrap_or_default(), step) {
            // What only falls off beside something else has no cost of its own.
            let cost = if maker.main == step { self.cost(&maker) } else { f64::INFINITY };
            ways.extend(self.complete(maker).into_iter().map(|w| (cost, w)));
        }
        ways.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.key.cmp(&b.1.key)));
        let least = ways.first().map_or(f64::INFINITY, |(cost, _)| *cost);
        let ways = without_the_worse(ways.into_iter().map(|(_, w)| w).collect(), step);
        self.open.remove(step);
        self.done.insert(step.to_string(), (least, ways.clone()));
        ways
    }

    /// Of the many furnaces that a step falls off from, only the best for each metal and
    /// each state of knowledge. Whoever makes acid beside a copper furnace asks which
    /// copper furnace pays, and that is answered already.
    fn told_apart(&self, makers: Vec<Draft>, step: &str) -> Vec<Draft> {
        let mut best: BTreeMap<(String, BTreeSet<String>), Draft> = BTreeMap::new();
        let mut kept = Vec::new();
        for maker in makers {
            if maker.main == step {
                kept.push(maker);
                continue;
            }
            let kind = (maker.main.clone(), maker.knows.clone());
            let better = best.get(&kind).is_none_or(|other| self.cost(&maker) < self.cost(other));
            if better {
                best.insert(kind, maker);
            }
        }
        kept.extend(best.into_values());
        kept
    }

    /// A recipe without steps: one for each choice worth making. None at all if some step
    /// cannot be made.
    pub fn complete(&mut self, draft: Draft) -> Vec<Draft> {
        let steps: Vec<String> =
            draft.uses().into_iter().filter(|key| self.is_step(key) && *key != draft.main).map(str::to_string).collect();
        if steps.is_empty() {
            return vec![itself_taken_off(draft)];
        }
        let mut choices: Vec<Step> = Vec::with_capacity(steps.len());
        let whole = self.cost(&draft) * draft.yields();
        // Without its steps, which have no year of their own.
        let itself = self.when_beside_steps(&draft);
        for step in steps {
            let mut ways = self.ways_of(&step);
            if ways.is_empty() {
                self.notes.insert((draft.key.clone(), format!("wants \"{step}\", which nothing gives")));
                return Vec::new();
            }
            let part = draft.uses_of(&step) * self.done.get(&step).map_or(f64::INFINITY, |(cost, _)| *cost);
            // Not so when either cost is unknown: then nothing is less than anything.
            if part < TRIFLE.value * whole && whole.is_finite() {
                let one = cheapest(&self.years(&ways), itself);
                ways = vec![ways.swap_remove(one)];
            }
            let years = self.years(&ways);
            choices.push(Step { name: step, ways, years });
        }
        let picks = worth_telling_apart(itself, &choices);
        let several = picks.len() > 1;
        let mut made = Vec::with_capacity(picks.len());
        for pick in picks {
            let mut one = draft.clone();
            let mut names: Vec<String> = Vec::new();
            for (Step { name, ways, .. }, way) in choices.iter().zip(&pick) {
                let way = &ways[*way];
                one = self.fold_in(one, name, way);
                // What tells this one from its sisters: the ways of those steps that have
                // more than one. The same material is named once.
                let name = way.material.clone().unwrap_or_else(|| way_of(&way.key));
                if ways.len() > 1 && !names.contains(&name) {
                    names.push(name);
                }
            }
            if several {
                one.key = named(&draft.key, &names);
            }
            made.push(itself_taken_off(one));
        }
        let mut made = without_the_worse(made, &draft.main);
        // Two choices may go by the same names (oak for the shaft and iron for the frame,
        // and the other way about).
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for one in &mut made {
            let times = seen.entry(one.key.clone()).or_default();
            *times += 1;
            if *times > 1 {
                one.key = named(&one.key, &[times.to_string()]);
            }
        }
        made
    }

    /// Puts all that a step took in the place of the step.
    fn fold_in(&mut self, taker: Draft, step: &str, way: &Draft) -> Draft {
        let wanted = taker.uses_of(step);
        let gives = way.makes.get(step).copied().unwrap_or(0.0);
        let mut one = taker;
        one.takes.remove(step);
        one.wears.remove(step);
        if wanted <= 0.0 || gives <= 0.0 {
            return one;
        }
        let times = wanted / gives;
        for (key, amount) in way.makes.iter().filter(|(key, _)| *key != step) {
            add(&mut one.makes, key, amount * times);
        }
        add_bill(&mut one.takes, &way.takes, times);
        add_bill(&mut one.wears, &way.wears, times);
        let craft = one.craft.clone();
        self.hands.give(&mut one.hours, &way.hours, times, craft.as_deref());
        self.one_fire(&mut one, way, times);
        self.one_plant(&mut one, way, times);
        one.power_kwh += way.power_kwh * times;
        one.pumps_kwh += way.pumps_kwh * times;
        one.electric_kwh += way.electric_kwh * times;
        one.water_m3 += way.water_m3 * times;
        one.air_t += way.air_t * times;
        one.waste_t += way.waste_t * times;
        one.days += way.days;
        one.knows.extend(way.knows.iter().cloned());
        // Done at a kitchen table only if every step of it can be.
        one.at_home &= way.at_home || way.plant.is_none();
        one.digs = one.digs.take().or_else(|| way.digs.clone());
        one.lies = one.lies.or(way.lies);
        one.material = one.material.take().or_else(|| way.material.clone());
        one.lasts = sooner(one.lasts, way.lasts);
        one.lasts_bare = sooner(one.lasts_bare, way.lasts_bare);
        one.mark = one.mark.max(way.mark);
        one
    }

    /// Two fires under one roof are fed with one fuel, and it has to serve the hotter.
    fn one_fire(&self, one: &mut Draft, way: &Draft, times: f64) {
        if way.heat_mj <= 0.0 {
            return;
        }
        if one.heat_mj <= 0.0 {
            one.heat_c = way.heat_c;
            one.fuels = way.fuels.clone();
        } else {
            let shared: Vec<String> = match (one.fuels.is_empty(), way.fuels.is_empty()) {
                (true, _) => way.fuels.clone(),
                (_, true) => one.fuels.clone(),
                _ => one.fuels.iter().filter(|f| way.fuels.contains(f)).cloned().collect(),
            };
            let hotter = if way.heat_c > one.heat_c { &way.fuels } else { &one.fuels };
            one.fuels = if shared.is_empty() { hotter.clone() } else { shared };
            one.heat_c = one.heat_c.max(way.heat_c);
        }
        one.heat_mj += way.heat_mj * times;
    }

    /// A recipe is done in one plant. If the step is done in the same one, both take a
    /// share of its year. If in another, a run wears out so much of that other plant and
    /// pays its hands, and those go into the recipe as goods and hours.
    fn one_plant(&mut self, one: &mut Draft, way: &Draft, times: f64) {
        let Some(theirs) = &way.plant else { return };
        if way.runs_a_year <= 0.0 {
            return;
        }
        let share = times / way.runs_a_year;
        match &one.plant {
            None => {
                one.plant = Some(theirs.clone());
                one.runs_a_year = 1.0 / share;
            }
            Some(ours) if ours == theirs => {
                one.runs_a_year = 1.0 / (1.0 / one.runs_a_year + share);
            }
            Some(_) => {
                let key = theirs.clone();
                self.wear_out(one, &key, share, 0);
            }
        }
    }

    /// A part as it is made in some year: without what cannot be had yet, where it says how.
    fn as_built(&self, part: &raw::Part, year: i32) -> raw::Part {
        let mut part = part.clone();
        let there = |key: &str| self.rank.goods.get(key).is_some_and(|y| *y <= year);
        let missing: Vec<String> = part.goods.keys().filter(|key| !there(key)).cloned().collect();
        for key in missing {
            part = part.without(&key).unwrap_or(part);
        }
        part
    }

    fn wear_out(&mut self, one: &mut Draft, plant: &str, share: f64, depth: usize) {
        /// Builds within builds within builds: a hall with an engine house with a chimney.
        const DEEP: usize = 4;
        let Some(build) = self.builds.get(plant).copied() else { return };
        let craft = build.craft.as_deref();
        let year = self.when_beside_steps(one);
        let mut longest: f64 = 1.0;
        for part in &build.parts {
            let part = &self.as_built(part, year);
            let years = if part.years > 0.0 { part.years } else { UNSAID_YEARS.value };
            longest = longest.max(years);
            let a_run = share / years;
            add_bill(&mut one.wears, &part.goods, a_run);
            add_crew(&mut one.hours, &self.hands.building(&part.hours, build), a_run);
            for (ask, amount) in &part.asks {
                let ways = self.ways_of(&asked(ask));
                let first = (!ways.is_empty()).then(|| cheapest(&self.years(&ways), year));
                if let Some(way) = first.map(|n| &ways[n]) {
                    add_bill(&mut one.wears, &way.takes, amount * a_run);
                    self.hands.give(&mut one.hours, &way.hours, amount * a_run, craft);
                    one.power_kwh += way.power_kwh * amount * a_run;
                }
            }
            if depth < DEEP {
                for (inner, amount) in &part.builds {
                    self.wear_out(one, inner, share * amount, depth + 1);
                }
            }
        }
        add_crew(&mut one.hours, &self.hands.building(&build.hours, build), share / longest);
        add_crew(&mut one.hours, &self.hands.hours(&build.crew, &[], craft), share);
        one.knows.extend(build.knows.iter().cloned());
    }
}

/// `steam_engine.beam` and `copper` make `steam_engine.beam+copper`. Where an ore lies
/// stands last, so that it can be read off the end.
fn named(key: &str, names: &[String]) -> String {
    let (written, lies) = match key.split_once('@') {
        Some((written, lies)) => (written, format!("@{lies}")),
        None => (key, String::new()),
    };
    let mut name = written.to_string();
    for added in names {
        name.push('+');
        name.push_str(added);
    }
    name + &lies
}

/// The way in a recipe's key: "coke" of "pig_iron.coke".
fn way_of(key: &str) -> String {
    let plain = load::plain_name(key);
    plain.split_once('.').map_or(plain, |(_, way)| way).to_string()
}

/// Something that goes into itself: a colliery burns its own coal. What a run gives is
/// what is left.
fn itself_taken_off(mut one: Draft) -> Draft {
    let own = one.uses_of(&one.main);
    let gives = one.yields();
    if own > 0.0 && own < gives {
        let main = one.main.clone();
        one.takes.remove(&main);
        one.wears.remove(&main);
        one.makes.insert(main, gives - own);
    }
    one
}

/// A step of a recipe with the ways of making it, the cheapest first, and the first year in
/// which each can be had.
struct Step {
    name: String,
    ways: Vec<Draft>,
    years: Vec<i32>,
}

/// Which way of each step to take, for every combination that may be the best somewhere.
/// `itself` is the year from which the recipe can be followed by whoever has its steps.
fn worth_telling_apart(itself: i32, choices: &[Step]) -> Vec<Vec<usize>> {
    if let [only] = choices {
        return (0..only.ways.len()).map(|n| vec![n]).collect();
    }
    let mut picks: Vec<Vec<usize>> = Vec::new();
    let mut take = |pick: Vec<usize>| {
        if !picks.contains(&pick) {
            picks.push(pick);
        }
    };
    // For each year that brings something new, everything by the cheapest way that can be had.
    let years: BTreeSet<i32> = choices.iter().flat_map(|step| &step.years).map(|y| itself.max(*y)).chain([itself]).collect();
    for year in &years {
        take(choices.iter().map(|step| cheapest(&step.years, *year)).collect());
    }
    // For each material, that one wherever it serves.
    let of = |step: &Step, material: &String| step.ways.iter().position(|w| w.material.as_ref() == Some(material));
    let materials: BTreeSet<&String> = choices.iter().flat_map(|step| &step.ways).filter_map(|w| w.material.as_ref()).collect();
    for material in materials {
        let year = choices.iter().filter_map(|step| of(step, material).map(|n| step.years[n])).fold(itself, i32::max);
        take(choices.iter().map(|step| of(step, material).unwrap_or_else(|| cheapest(&step.years, year))).collect());
    }
    picks
}

/// The first way that can be had by that year; if there is none, the one that can be had
/// soonest. The ways stand with the cheapest first.
fn cheapest(years: &[i32], year: i32) -> usize {
    (0..years.len()).min_by_key(|n| years[*n].max(year)).unwrap_or(0)
}

/// Leaves out every way that another one beats or equals in everything. Of two that are
/// the same in all, the first stays.
fn without_the_worse(ways: Vec<Draft>, of: &str) -> Vec<Draft> {
    let beaten: Vec<bool> = (0..ways.len())
        .map(|n| (0..ways.len()).any(|m| m != n && beats(&ways[m], &ways[n], of) && (m < n || !beats(&ways[n], &ways[m], of))))
        .collect();
    ways.into_iter().zip(beaten).filter(|(_, beaten)| !beaten).map(|(w, _)| w).collect()
}

/// Whether `a` takes no more of anything than `b` does, asks for no other knowledge, lasts as
/// long, and gives at least as much beside. Then nobody anywhere has a reason to take `b`.
fn beats(a: &Draft, b: &Draft, of: &str) -> bool {
    let (gives_a, gives_b) = (a.makes.get(of).copied().unwrap_or(0.0), b.makes.get(of).copied().unwrap_or(0.0));
    if gives_a <= 0.0 || gives_b <= 0.0 {
        return false;
    }
    // Rounding must not make two equal recipes differ.
    let no_more = |x: f64, y: f64| x / gives_a <= y / gives_b * (1.0 + 1e-9) + 1e-12;
    let bill = |x: &raw::Bill, y: &raw::Bill| x.iter().all(|(key, n)| no_more(*n, y.get(key).copied().unwrap_or(0.0)));
    let plant = match (&a.plant, &b.plant) {
        (None, _) => true,
        (Some(x), Some(y)) if x == y => no_more(1.0 / a.runs_a_year, 1.0 / b.runs_a_year),
        _ => false,
    };
    let fire = a.heat_mj <= 0.0
        || (no_more(a.heat_mj, b.heat_mj)
            && a.heat_c <= b.heat_c
            && (a.fuels.is_empty() || (!b.fuels.is_empty() && b.fuels.iter().all(|f| a.fuels.contains(f)))));
    // What falls off beside has to be no less, and that is the same question turned round.
    let beside = b.makes.iter().all(|(key, n)| key == of || n / gives_b <= a.makes.get(key).copied().unwrap_or(0.0) / gives_a * (1.0 + 1e-9));
    // What says nothing of rain is not spoilt by it.
    let outlasts = |x: f64, y: f64| x <= 0.0 || (y > 0.0 && x >= y);
    a.digs == b.digs
        && a.lies == b.lies
        && a.material.is_none() == b.material.is_none()
        && outlasts(a.lasts, b.lasts)
        && outlasts(a.lasts_bare, b.lasts_bare)
        && a.knows.is_subset(&b.knows)
        && (a.at_home || !b.at_home)
        && plant
        && fire
        && beside
        && bill(&a.takes, &b.takes)
        && bill(&a.wears, &b.wears)
        && a.hours.iter().all(|(who, h)| no_more(*h, b.hours.get(who).copied().unwrap_or(0.0)))
        && no_more(a.power_kwh, b.power_kwh)
        && no_more(a.electric_kwh, b.electric_kwh)
        && no_more(a.water_m3, b.water_m3)
        && a.days <= b.days
}
