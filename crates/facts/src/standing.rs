//! What of the facts can stand (`TREATIES.md`, 22).
//!
//! The files are written by many hands, and an entry may name something that nobody has
//! written yet. Then the smallest piece that needs it goes. A way that names a tunnel
//! nobody has written loses its tunnels and keeps its bridges; a recipe that can do without
//! the thing does without it (`raw::Recipe::instead`); of several fuels only the missing one
//! goes. An entry goes whole only when nothing is left that can do its work, and then
//! whatever named it lacks it in its turn. So the files are gone through again and again
//! until nothing more falls out.
//!
//! The same is done with an entry that can be read and makes no sense: a recipe that makes
//! nothing, a wall of less than no bricks. Everything that goes is written down with what it
//! lacks. Nothing is lost for good: the files stay as they were written, and an entry stands
//! again on the day when what it names has one of its own.

use crate::load::{Entry, is_free, main_product};
use crate::raw::{self, Bill, File, Instead, Medium, Work};
use std::collections::{BTreeMap, BTreeSet};

/// Facts in which no name leads nowhere.
#[derive(Clone, Debug, Default)]
pub struct Standing {
    pub file: File,
    /// The entry, by its kind and its key, and what it lost or why it went.
    pub set_aside: Vec<(String, String)>,
}

/// Takes out of the facts whatever cannot stand, and says what that was.
pub fn standing(file: &File) -> Standing {
    let mut file = file.clone();
    let mut set_aside = Vec::new();
    loop {
        let before = set_aside.len();
        let names = Names::of(&file);
        sift(&mut file.mineral, &mut set_aside, |m, lost| mineral(m, &names, lost));
        sift(&mut file.ore, &mut set_aside, |o, lost| ore(o, &names, lost));
        sift(&mut file.rock, &mut set_aside, |r, lost| rock(r, &names, lost));
        sift(&mut file.stuff, &mut set_aside, |s, lost| stuff(s, &names, lost));
        sift(&mut file.material, &mut set_aside, |m, _| material(m, &names));
        sift(&mut file.process, &mut set_aside, |p, lost| process(p, &names, lost));
        sift(&mut file.good, &mut set_aside, |g, lost| good(g, &names, lost));
        sift(&mut file.recipe, &mut set_aside, |r, lost| recipe(r, &names, lost));
        sift(&mut file.ask, &mut set_aside, |a, lost| ask(a, &names, lost));
        sift(&mut file.build, &mut set_aside, |b, lost| build(b, &names, lost));
        sift(&mut file.helper, &mut set_aside, |h, _| helper(h, &names));
        sift(&mut file.trade, &mut set_aside, |t, _| trade(t));
        sift(&mut file.want, &mut set_aside, |w, _| want(w));
        sift(&mut file.sickness, &mut set_aside, |s, lost| sickness(s, &names, lost));
        sift(&mut file.idea, &mut set_aside, |i, lost| idea(i, &names, lost));
        sift(&mut file.law, &mut set_aside, law);
        sift(&mut file.way, &mut set_aside, |w, lost| way(w, &names, lost));
        sift(&mut file.crop, &mut set_aside, |c, lost| crop(c, &names, lost));
        sift(&mut file.herd, &mut set_aside, |h, lost| herd(h, &names, lost));
        sift(&mut file.plant, &mut set_aside, |p, lost| plant(p, &names, lost));
        sift(&mut file.food, &mut set_aside, |f, _| food(f, &names));
        sift(&mut file.vessel, &mut set_aside, |v, _| vessel(v, &names));
        sift(&mut file.bench, &mut set_aside, |b, lost| bench(b, &names, lost));
        sift(&mut file.keeping, &mut set_aside, |k, lost| keeping(k, &names, lost));
        no_rings(&mut file, &mut set_aside);
        // Each round that finds anything takes something out, so there is an end to it.
        if set_aside.len() == before {
            return Standing { file, set_aside };
        }
    }
}

/// Whether an entry stands, or why it does not.
type Stands = Result<(), String>;

/// Goes through all entries of one kind. What a piece was that an entry lost is put down by
/// whoever looks at it; an entry that cannot stand is taken out.
fn sift<T: Entry>(list: &mut Vec<T>, set_aside: &mut Vec<(String, String)>, mut look: impl FnMut(&mut T, &mut Vec<String>) -> Stands) {
    list.retain_mut(|entry| {
        let mut lost: Vec<String> = Vec::new();
        let stands = look(entry, &mut lost);
        let name = format!("{} {}", T::KIND, entry.key());
        set_aside.extend(lost.into_iter().map(|what| (name.clone(), format!("lost {what}"))));
        match stands {
            Ok(()) => true,
            Err(why) => {
                set_aside.push((name, format!("left out: {why}")));
                false
            }
        }
    });
}

/// The keys of everything that there is, by its kind.
struct Names(BTreeMap<&'static str, BTreeSet<String>>);

impl Names {
    fn of(file: &File) -> Names {
        fn keys<T: Entry>(list: &[T]) -> (&'static str, BTreeSet<String>) {
            (T::KIND, list.iter().map(|e| e.key().to_string()).collect())
        }
        Names(BTreeMap::from([
            keys(&file.element),
            keys(&file.mineral),
            keys(&file.rock),
            keys(&file.material),
            keys(&file.good),
            keys(&file.ask),
            keys(&file.build),
            keys(&file.helper),
            keys(&file.trade),
            keys(&file.want),
            keys(&file.idea),
            keys(&file.way),
            keys(&file.food),
            keys(&file.vessel),
            keys(&file.bench),
        ]))
    }

    fn has(&self, kind: &str, key: &str) -> bool {
        self.0.get(kind).is_some_and(|keys| keys.contains(key))
    }

    /// Every one of these is needed.
    fn need<'k>(&self, kind: &str, keys: impl IntoIterator<Item = &'k String>) -> Stands {
        match keys.into_iter().find(|key| !self.has(kind, key)) {
            Some(key) => Err(format!("there is no {kind} \"{key}\"")),
            None => Ok(()),
        }
    }

    /// Those that are there stay, and the entry can do without the others.
    fn keep(&self, kind: &str, keys: &mut Vec<String>, what: &str, lost: &mut Vec<String>) {
        keys.retain(|key| {
            let stands = self.has(kind, key);
            if !stands {
                lost.push(format!("{what} \"{key}\": there is no such {kind}"));
            }
            stands
        });
    }

    /// The same for the lines of a bill.
    fn keep_lines(&self, kind: &str, bill: &mut Bill, what: &str, lost: &mut Vec<String>) {
        bill.retain(|key, _| {
            let stands = self.has(kind, key);
            if !stands {
                lost.push(format!("{what} \"{key}\": there is no such {kind}"));
            }
            stands
        });
    }

    /// Any one of these will do. An empty list says something else and is left alone.
    fn any_of(&self, kind: &str, keys: &mut Vec<String>, what: &str, lost: &mut Vec<String>) -> Stands {
        if keys.is_empty() {
            return Ok(());
        }
        let named = keys.join(", ");
        self.keep(kind, keys, what, lost);
        if keys.is_empty() { Err(format!("it asks for one of {named}, and there is none of them")) } else { Ok(()) }
    }

    /// Whose craft it is. Without that trade it falls to whoever usually does such work.
    fn craft(&self, craft: &mut Option<String>, lost: &mut Vec<String>) {
        if let Some(key) = craft.take_if(|key| !self.has("trade", key)) {
            lost.push(format!("its craft \"{key}\": there is no such trade"));
        }
    }
}

// ---------------------------------------------------------------- numbers

fn none_below(numbers: &[(&str, f64)]) -> Stands {
    match numbers.iter().find(|(_, number)| *number < 0.0) {
        Some((field, _)) => Err(format!("{field} is below nought")),
        None => Ok(()),
    }
}

fn bill(field: &str, bill: &Bill) -> Stands {
    match bill.iter().find(|(_, amount)| **amount < 0.0) {
        Some((key, _)) => Err(format!("{field}: less than nothing of {key}")),
        None => Ok(()),
    }
}

fn work(field: &str, work: &Work) -> Stands {
    let Work { hauling, tending, clerking, judging, being_there } = *work;
    if [hauling, tending, clerking, judging, being_there].iter().any(|h| *h < 0.0) {
        return Err(format!("{field}: hours below nought"));
    }
    Ok(())
}

// ---------------------------------------------------------------- nature

fn mineral(m: &mut raw::Mineral, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.keep_lines("element", &mut m.traces, "the trace of", lost);
    Ok(())
}

fn ore(o: &mut raw::Ore, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.need("good", [&o.good])?;
    names.keep_lines("mineral", &mut o.made_of, "its part of", lost);
    bill("made_of", &o.made_of)?;
    let before = o.formed.len();
    o.formed.retain(|f| {
        let ranges = [f.depth_m, f.thick_m, f.across_km2];
        f.grade.iter().all(|g| *g > 0.0 && *g <= 1.0) && ranges.iter().all(|r| r[0] <= r[1])
    });
    if o.formed.len() < before {
        lost.push("a way of being formed whose grades are no shares of the rock, or whose ranges run backwards".to_string());
    }
    if o.formed.is_empty() { Err("it never says how it came to lie there".to_string()) } else { Ok(()) }
}

/// A stuff stands without the goods that nobody has written.
fn stuff(s: &mut raw::Stuff, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.keep_lines("element", &mut s.holds, "its share of", lost);
    bill("holds", &s.holds)?;
    if s.holds.values().sum::<f64>() > 1.0 { return Err("it holds more than all of itself".to_string()); }
    // Goods without an entry are no loss: the list only says what those that are there are made of.
    s.goods.retain(|key, share| names.has("good", key) && *share > 0.0);
    if s.back.as_ref().is_some_and(|key| !names.has("good", key)) { lost.push(format!("what comes of it: there is no good \"{}\"", s.back.take().unwrap_or_default())); }
    Ok(())
}

fn rock(r: &mut raw::Rock, names: &Names, lost: &mut Vec<String>) -> Stands {
    if let Some(key) = r.good.take_if(|key| !names.has("good", key)) {
        lost.push(format!("what a quarry in it sells: there is no good \"{key}\""));
    }
    r.also.retain(|key| {
        let there = names.has("good", key);
        if !there { lost.push(format!("what else is dug in it: there is no good \"{key}\"")); }
        there
    });
    none_below(&[("wears", r.wears), ("density", r.density), ("dig_hours_m3", r.dig_hours_m3), ("bears_t_m2", r.bears_t_m2)])
}

fn material(m: &raw::Material, names: &Names) -> Stands {
    names.need("good", [&m.good])?;
    // Brick without mortar is no wall, and rubber without sulphur melts in the sun.
    names.need("good", m.with.keys())?;
    names.need("idea", &m.knows)?;
    bill("with", &m.with)
}

fn process(p: &mut raw::Process, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.any_of("good", &mut p.fuels, "its fuel", lost)?;
    names.need("build", &p.plant)?;
    names.need("idea", &p.knows)?;
    p.helped_by.retain(|key| {
        let stands = key.contains("condenser") || names.has("helper", key) || names.has("good", key);
        if !stands {
            lost.push(format!("the help of \"{key}\", which is neither a helper nor a good"));
        }
        stands
    });
    work("hours", &p.hours)
}

// ---------------------------------------------------------------- made things

fn good(g: &mut raw::Good, names: &Names, lost: &mut Vec<String>) -> Stands {
    if g.family.is_empty() {
        return Err("it belongs to no family".to_string());
    }
    none_below(&[
        ("weight_kg", g.weight_kg),
        ("bulk_m3", g.bulk_m3),
        ("half_spoiled_days", g.half_spoiled_days),
        ("lasts_years", g.lasts_years),
    ])?;
    names.keep_lines("want", &mut g.serves, "its use for", lost);
    if let Some(cure) = &mut g.cure
        && let Some(key) = cure.by.take_if(|key| !names.has("good", key))
    {
        lost.push(format!("whoever gives it, \"{key}\": there is no such good"));
    }
    // What cannot be used at home without a thing that nobody has serves nobody there. It can
    // still be sold to whoever makes something of it.
    let asks: Vec<String> = g.needs_at_home.iter().chain(g.uses.keys()).filter(|key| !names.has("good", key)).cloned().collect();
    if !asks.is_empty() {
        let served: Vec<String> = std::mem::take(&mut g.serves).into_keys().collect();
        let served = if served.is_empty() { "something it uses".to_string() } else { format!("its use for {}", served.join(", ")) };
        lost.push(format!("{served}, which asks for {}, and there is no such good", asks.join(", ")));
        g.needs_at_home.retain(|key| names.has("good", key));
        g.uses.retain(|key, _| names.has("good", key));
    }
    names.keep_lines("good", &mut g.uses_up, "what it uses up by its work,", lost);
    bill("uses_up", &g.uses_up)?;
    if let Some(build) = g.laid_as.take_if(|b| !names.has("build", b)) {
        lost.push(format!("what it is led through, for there is no build called {build}"));
    }
    if let Some(turns) = &mut g.turns
        && let Err(why) = names.any_of("good", &mut turns.feed, "what turns it", lost)
    {
        lost.push(format!("its work as an engine: {why}"));
        g.turns = None;
    }
    bill("uses", &g.uses)
}

/// Leaves out of a bill, or of what else an entry takes, whatever nobody has written, where
/// it says how to do without. `without` gives the entry as it is then.
fn spare<T>(entry: &mut T, missing: Vec<String>, without: impl Fn(&T, &str) -> Option<T>, what: &str, lost: &mut Vec<String>) {
    for key in missing {
        if let Some(other) = without(entry, &key) {
            *entry = other;
            lost.push(format!("{what} \"{key}\", which nobody has written, and does without it"));
        }
    }
}

/// Of the ways to do without, those go that ask for something nobody has written either.
fn keep_instead(instead: &mut BTreeMap<String, Instead>, names: &Names, lost: &mut Vec<String>) {
    instead.retain(|key, i| {
        let stands = names.need("good", i.takes.keys()).and_then(|()| bill("instead", &i.takes)).and_then(|()| work("instead", &i.hours)).and_then(|()| none_below(&[("years", i.years)]));
        if let Err(why) = &stands {
            lost.push(format!("its way of doing without \"{key}\": {why}"));
        }
        stands.is_ok()
    });
}

fn recipe(r: &mut raw::Recipe, names: &Names, lost: &mut Vec<String>) -> Stands {
    bill("makes", &r.makes)?;
    bill("takes", &r.takes)?;
    bill("wears", &r.wears)?;
    bill("asks", &r.asks)?;
    work("hours", &r.hours)?;
    none_below(&[
        ("heat_mj", r.heat_mj),
        ("power_kwh", r.power_kwh),
        ("electric_kwh", r.electric_kwh),
        ("runs_a_year", r.runs_a_year),
        ("water_m3", r.water_m3),
        ("days", r.days),
    ])?;
    if r.moves.iter().any(|m| m.tonnes < 0.0 || m.along_m < 0.0 || m.up_m < 0.0) {
        return Err("it moves something by less than nothing".to_string());
    }
    if !r.makes.values().any(|n| *n > 0.0) {
        return Err("it makes nothing".to_string());
    }
    let Some(main) = main_product(&r.key, &r.makes).map(str::to_string) else {
        return Err("it makes several things, and its key does not begin with the main one".to_string());
    };
    names.need("good", [&main])?;
    names.keep_lines("good", &mut r.makes, "what falls off beside,", lost);

    for (key, i) in r.instead.iter().filter(|(_, i)| i.years != 0.0) { lost.push(format!("the {} years of its way without \"{key}\": only a part of something built has a life of its own", i.years)); }
    keep_instead(&mut r.instead, names, lost);
    let missing = |key: &&String| !is_free(key) && !names.has("good", key);
    let taken: Vec<String> = r.takes.keys().chain(r.wears.keys()).filter(missing).cloned().collect();
    spare(r, taken, raw::Recipe::without, "what it takes,", lost);
    names.need("good", r.takes.keys().chain(r.wears.keys()).filter(|key| !is_free(key)))?;
    names.need("ask", r.asks.keys())?;
    names.craft(&mut r.craft, lost);
    if r.heat_mj > 0.0 {
        names.any_of("good", &mut r.fuels, "its fuel", lost)?;
    }
    names.need("build", &r.plant)?;
    names.need("idea", &r.knows)?;
    if r.plant.is_some() && r.runs_a_year <= 0.0 {
        return Err("it is done in a plant and never says how many runs that does in a year".to_string());
    }
    Ok(())
}

fn ask(a: &mut raw::PropertyRecipe, names: &Names, lost: &mut Vec<String>) -> Stands {
    if !a.gives.is_empty() && !names.has("good", &a.gives) && !names.has("build", &a.gives) {
        lost.push(format!("what it gives, \"{}\", which is neither a good nor a build", a.gives));
        a.gives.clear();
    }
    work("hours", &a.hours)?;
    if let Some(ideas) = a.knows.get("any") {
        names.need("idea", ideas)?;
    }
    // A material that waits here for an idea nobody has written can never be used here.
    let raw::PropertyRecipe { knows, never, .. } = a;
    knows.retain(|material, ideas| {
        let stands = material == "any" || names.has("material", material) || names.has("good", material);
        if !stands {
            lost.push(format!("a word on \"{material}\": there is no such material"));
            return false;
        }
        match names.need("idea", ideas.iter()) {
            Ok(()) => true,
            Err(why) => {
                lost.push(format!("the way of {material}: {why}"));
                never.push(material.clone());
                false
            }
        }
    });
    Ok(())
}

fn build(b: &mut raw::Build, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.craft(&mut b.craft, lost);
    names.need("idea", &b.knows)?;
    work("hours", &b.hours)?;
    work("crew", &b.crew)?;
    none_below(&[("floor_m2", b.floor_m2), ("yard_m2", b.yard_m2), ("months", b.months), ("rooms", b.rooms)])?;
    if b.sizes[1] < b.sizes[0] {
        return Err("its largest size is less than its least".to_string());
    }
    for part in &mut b.parts {
        let whose = |why: String| format!("nothing serves for its part \"{}\": {why}", part.key);
        let stands = bill("goods", &part.goods).and_then(|()| bill("asks", &part.asks)).and_then(|()| bill("builds", &part.builds));
        stands.and_then(|()| work("hours", &part.hours)).map_err(whose)?;
        keep_instead(&mut part.instead, names, lost);
        let missing: Vec<String> = part.goods.keys().filter(|key| !names.has("good", key)).cloned().collect();
        let what = format!("in its part \"{}\",", part.key);
        spare(part, missing, raw::Part::without, &what, lost);
        let stands = names.need("good", part.goods.keys()).and_then(|()| names.need("ask", part.asks.keys()));
        stands.and_then(|()| names.need("build", part.builds.keys())).map_err(|why| format!("nothing serves for its part \"{}\": {why}", part.key))?;
    }
    Ok(())
}

fn helper(h: &raw::Helper, names: &Names) -> Stands {
    names.need("good", [&h.good])?;
    names.need("good", h.burns.keys())?;
    names.need("idea", &h.knows)?;
    bill("burns", &h.burns)?;
    work("minding", &h.minding)?;
    none_below(&[("power_kwh", h.power_kwh), ("upkeep_share", h.upkeep_share)])?;
    if h.does_hours <= 0.0 || h.life_hours <= 0.0 {
        return Err("it has to do some hours of work, and to last some".to_string());
    }
    if !(0.0..=1.0).contains(&h.share) {
        return Err("it takes a share of the work between nought and 1".to_string());
    }
    Ok(())
}

// ---------------------------------------------------------------- people, ideas, laws

fn trade(t: &raw::Trade) -> Stands {
    if !t.does.values().any(|d| *d > 0.0) {
        return Err("it can do nothing".to_string());
    }
    none_below(&[("school_years", t.school_years), ("work_years", t.work_years), ("study_years", t.study_years), ("killed", t.killed.unwrap_or(0.0)), ("kit_g_h", t.kit_g_h)])?;
    if t.study_years > t.school_years { Err("it studies for longer than it is at school".to_string()) } else { Ok(()) }
}

fn sickness(s: &mut raw::Sickness, names: &Names, lost: &mut Vec<String>) -> Stands {
    for (what, good) in [("what keeps from it", &mut s.held_by), ("what cures it", &mut s.cured_by)] {
        if let Some(key) = good.take_if(|key| !names.has("good", key)) {
            lost.push(format!("{what}, \"{key}\": there is no such good"));
        }
    }
    // Without the idea the good would work from the first day.
    if s.held_from.as_ref().is_some_and(|key| !names.has("idea", key)) { s.held_by = None; }
    none_below(&[("often", s.often), ("by_water", s.by_water), ("by_hunger", s.by_hunger), ("young", s.young), ("grown", s.grown), ("old", s.old), ("safe_years", s.safe_years)])
}

fn want(w: &raw::Want) -> Stands {
    if w.enough < w.least {
        return Err("enough of it is less than the least".to_string());
    }
    none_below(&[("least", w.least), ("enough", w.enough), ("weight", w.weight), ("sates", w.sates), ("by_work", w.by_work)])
}

fn idea(i: &mut raw::Idea, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.need("idea", &i.after)?;
    for one_of in &mut i.in_use {
        if one_of.is_empty() {
            return Err("it waits for one good of an empty list, and so for ever".to_string());
        }
        names.any_of("good", one_of, "in what it waits for", lost)?;
    }
    effects(&mut i.effects, lost);
    Ok(())
}

fn effects(effects: &mut Vec<raw::Effect>, lost: &mut Vec<String>) {
    effects.retain(|e| {
        let stands = !e.what.is_empty() && (e.times.is_some() || e.to.is_some());
        if !stands {
            lost.push(format!("the effect \"{}\", which changes nothing", e.what));
        }
        stands
    });
}

fn law(l: &mut raw::Law, lost: &mut Vec<String>) -> Stands {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut last = i32::MIN;
    l.answers.retain_mut(|a| {
        if !seen.insert(a.key.clone()) {
            lost.push(format!("the answer \"{}\", which stands there twice", a.key));
            return false;
        }
        if let Some(year) = a.year {
            if year < last {
                lost.push(format!("the answer \"{}\", which stands out of the order of history", a.key));
                return false;
            }
            last = year;
        }
        effects(&mut a.effects, lost);
        true
    });
    effects(&mut l.without, lost);
    if l.answers.is_empty() { return Err("it has no answer".to_string()); }
    // Whoever says that it has to be upheld says what becomes of it where nobody does.
    if l.upheld_by.is_some() == l.without.is_empty() { return Err("who upholds it and how things are without them go together".to_string()); }
    Ok(())
}

// ---------------------------------------------------------------- ways and land

/// What can carry a way over and through.
const CROSSINGS: [&str; 8] = ["bridge", "wider_bridge", "great_bridge", "viaduct", "tunnel", "lock", "ferry", "rope"];

/// What a herd gives beside goods: its pull. It is no good, because nobody buys it apart
/// from the animal; whoever ploughs or carts reckons with the animal.
const PULL: &str = "pull";

fn way(w: &mut raw::WayKind, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.need("build", w.metre.keys())?;
    bill("metre", &w.metre)?;
    names.need("idea", &w.knows)?;
    w.crossings.retain(|what, build| {
        if !CROSSINGS.contains(&what.as_str()) {
            lost.push(format!("its crossing \"{what}\", which is none of {}", CROSSINGS.join(", ")));
            return false;
        }
        let stands = names.has("build", build);
        if !stands {
            lost.push(format!("its {what}: there is no build \"{build}\""));
        }
        stands
    });
    names.keep("way", &mut w.betters, "the line of", lost);
    let had = !w.carriers.is_empty();
    let medium = w.medium;
    w.carriers.retain_mut(|c| {
        let stands = carrier(c, medium, names, lost);
        if let Err(why) = &stands {
            lost.push(format!("its carrier \"{}\": {why}", c.key));
        }
        stands.is_ok()
    });
    if had && w.carriers.is_empty() { Err("nothing is left that could move on it".to_string()) } else { Ok(()) }
}

fn carrier(c: &mut raw::Carrier, medium: Medium, names: &Names, lost: &mut Vec<String>) -> Stands {
    if !c.vehicle.is_empty() {
        names.need("good", [&c.vehicle])?;
    }
    names.need("good", c.burns.keys())?;
    names.need("idea", &c.knows)?;
    names.craft(&mut c.craft, lost);
    bill("burns", &c.burns)?;
    if medium != Medium::Pipe && medium != Medium::Wire && c.km_an_hour <= 0.0 {
        return Err("it stands still".to_string());
    }
    if c.carries_t <= 0.0 && c.seats <= 0.0 {
        return Err("it carries nothing and nobody".to_string());
    }
    Ok(())
}

fn crop(c: &mut raw::Crop, names: &Names, lost: &mut Vec<String>) -> Stands {
    bill("gives", &c.gives)?;
    if !c.gives.values().any(|n| *n > 0.0) || c.yields_t_ha <= 0.0 {
        return Err("it gives nothing".to_string());
    }
    // The good it is grown for has its name, or is the one counted as one.
    let main = c.gives.get_key_value(&c.key).or_else(|| c.gives.iter().find(|(_, n)| **n == 1.0)).map(|(key, _)| key.clone());
    names.need("good", &main)?;
    names.keep_lines("good", &mut c.gives, "what comes with it,", lost);
    if c.gives.is_empty() {
        return Err("nothing that it gives is a good".to_string());
    }
    names.need("idea", &c.knows)?;
    if !(1..=12).contains(&c.sown) || !(1..=12).contains(&c.reaped) {
        return Err("it is sown and reaped in months from 1 to 12".to_string());
    }
    names.keep_lines("good", &mut c.seed_t_ha, "its seed,", lost);
    c.fears.retain(|f| {
        let runs = f.months.iter().all(|m| (1..=12).contains(m)) && f.months.windows(2).all(|w| w[1] == w[0] % 12 + 1);
        let stands = !f.months.is_empty() && f.months.len() <= 12 && runs && (0.0..1.0).contains(&f.costs);
        if !stands {
            lost.push("one of its fears: it wants months from 1 to 12 that follow one another, and a share of the crop".to_string());
        }
        stands
    });
    Ok(())
}

fn herd(h: &mut raw::Herd, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.need("good", [&h.good])?;
    names.need("idea", &h.knows)?;
    for gives in [&mut h.gives, &mut h.killed, &mut h.calf] {
        gives.retain(|key, _| {
            let stands = key == PULL || names.has("good", key);
            if !stands {
                lost.push(format!("what it gives, \"{key}\": there is no such good"));
            }
            stands
        });
        bill("gives", gives)?;
    }
    if (0.0..=1.0).contains(&h.grass) && h.draught.is_none_or(|d| (0.0..=1.0).contains(&d.grass)) { Ok(()) } else { Err("grass is a share of its feed".to_string()) }
}

fn plant(p: &mut raw::Plant, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.keep("rock", &mut p.likes, "its liking for", lost);
    if let Some(month) = p.flowers.take_if(|m| !(1..=12).contains(&*m)) {
        lost.push(format!("its flowers in month {month}: there are twelve"));
    }
    Ok(())
}

// ---------------------------------------------------------------- food that keeps

fn food(f: &raw::Food, names: &Names) -> Stands {
    names.need("good", [&f.key])?;
    none_below(&[("lives_days", f.lives_days), ("ready_hours", f.ready_hours)])?;
    let shares = [f.water, f.sugar, f.salt, f.dry, f.trims];
    if shares.iter().any(|x| !(0.0..1.0).contains(x)) || f.water <= 0.0 || f.water + f.sugar + f.salt + f.dry > 1.0 { return Err("what is in it are no shares of it".to_string()); }
    Ok(())
}

fn vessel(v: &raw::Vessel, names: &Names) -> Stands {
    names.need("good", v.takes.keys().chain(v.wears.keys()))?;
    names.need("idea", &v.knows)?;
    bill("takes", &v.takes)?;
    bill("wears", &v.wears)?;
    none_below(&[("hours", v.hours), ("shut_days", v.shut_days), ("mice", v.mice)])?;
    if v.mice < 1.0 { Ok(()) } else { Err("mice cannot have more than all of it".to_string()) }
}

fn bench(b: &mut raw::Bench, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.craft(&mut b.craft, lost);
    names.need("build", &b.plant)?;
    names.need("good", b.wears.keys())?;
    names.need("idea", &b.knows)?;
    names.keep("vessel", &mut b.fills, "what it fills,", lost);
    none_below(&[("hands", b.hands), ("judging", b.judging), ("boils_mj", b.boils_mj), ("stirs_hours", b.stirs_hours), ("bath_mj", b.bath_mj), ("power_kwh", b.power_kwh), ("days", b.days)])?;
    if b.plant.is_some() && b.plant_hours <= 0.0 { Err("it never says how many hours are worked in its plant".to_string()) } else { Ok(()) }
}

/// What goes in without an entry under `food` is taken for something that keeps by itself: sugar, oil.
fn keeping(k: &mut raw::Keeping, names: &Names, lost: &mut Vec<String>) -> Stands {
    names.need("good", [&k.key])?;
    k.of.retain(|of| {
        let stands = !of.is_empty() && of.values().all(|n| *n > 0.0) && of.keys().all(|key| names.has("good", key));
        if !stands { lost.push(format!("one of what it is made of, {}: not all of that is a good", of.keys().cloned().collect::<Vec<_>>().join(" and "))); }
        stands
    });
    for way in &mut k.ways { names.keep("vessel", &mut way.vessels, "its vessel", lost); }
    k.ways.retain(|way| !way.by.is_empty() && !way.vessels.is_empty());
    names.keep("bench", &mut k.benches, "its bench", lost);
    names.need("idea", &k.knows)?;
    if k.of.is_empty() || k.ways.is_empty() || k.benches.is_empty() || k.liked <= 0.0 { Err("nothing is left of it".to_string()) } else { Ok(()) }
}

// ---------------------------------------------------------------- rings

/// A house that goes into itself by way of its parts could be built by nobody, and an idea
/// that waits for itself comes to nobody.
fn no_rings(file: &mut File, set_aside: &mut Vec<(String, String)>) {
    let inside: BTreeMap<&str, Vec<&str>> = file
        .build
        .iter()
        .map(|b| (b.key.as_str(), b.parts.iter().flat_map(|p| p.builds.keys().map(String::as_str)).collect()))
        .collect();
    let builds = in_rings(&inside);
    file.build.retain(|b| {
        let stands = !builds.contains(&b.key);
        if !stands {
            set_aside.push((format!("build {}", b.key), "left out: it goes into itself, by way of its parts".to_string()));
        }
        stands
    });
    let after: BTreeMap<&str, Vec<&str>> =
        file.idea.iter().map(|i| (i.key.as_str(), i.after.iter().map(String::as_str).collect())).collect();
    let ideas = in_rings(&after);
    file.idea.retain(|i| {
        let stands = !ideas.contains(&i.key);
        if !stands {
            set_aside.push((format!("idea {}", i.key), "left out: it waits for itself, round a ring of forerunners".to_string()));
        }
        stands
    });
}

/// Whoever stands in a ring: from there, following the names, one comes back.
fn in_rings(leads_to: &BTreeMap<&str, Vec<&str>>) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for start in leads_to.keys() {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut next: Vec<&str> = leads_to[start].clone();
        while let Some(key) = next.pop() {
            if key == *start {
                found.insert(start.to_string());
                break;
            }
            if seen.insert(key) {
                next.extend(leads_to.get(key).into_iter().flatten().copied());
            }
        }
    }
    found
}
