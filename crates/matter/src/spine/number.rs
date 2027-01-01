//! Gives everything its number and turns keys into numbers. Rows stand in the order of
//! their keys, so the same facts always give the same numbers, whatever order the files
//! were read in. (Wants stand in the order in which people want them.)
//!
//! What gravity changes and no recipe says stands here too: what a cart can carry, what
//! the ground bears, how long it takes to dig a cubic metre of clay.

use super::builds::DraftBuild;
use super::draft::{Draft, add_bill, told};
use super::hands::{Crew, Hands, TASKS};
use super::{fold, hands, lodes};
use crate::burning;
use base::*;
use facts::{
    Anchor, Animal, Build, BuildPart, Burns, Carrier, Catalogue, Crop, Cure, Fear, FieldWork, Good, Helper, Herd, Here, Hours, Idea, Law, LawAnswer,
    Material, Medium, Ore, PartWay, Plant, Recipe, Rock, Sickness, Task, Told, Trade, Turns, Want, WayKind, load, raw,
};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Making<'a> {
    pub file: &'a raw::File,
    pub here: &'a Here,
    pub hands: &'a Hands,
    /// Everything that counts as a good, steps among them the first time round.
    pub goods: Vec<raw::Good>,
    pub drafts: Vec<Draft>,
    pub builds: Vec<DraftBuild<'a>>,
}

/// The catalogue, and what had to be left out of it with the reason.
pub(crate) fn number(making: Making<'_>) -> (Catalogue, BTreeSet<(String, String)>) {
    let Making { file, here, hands, goods, drafts, builds } = making;
    let mut notes = BTreeSet::new();
    let builds = that_can_be_built(builds, &goods, &mut notes);
    let ways = that_can_be_laid(&file.way, &builds, &mut notes);
    let mut keys = Keys::of(file, &goods, &builds, &ways, notes);
    let fuels: BTreeMap<String, Burns> = goods.iter().filter_map(|g| Some((g.key.clone(), burning::burns(g)?))).collect();
    let families: BTreeMap<String, String> = goods.iter().map(|g| (g.key.clone(), g.family.clone())).collect();

    let mut all = Catalogue { gravity: here.gravity, air: here.air, ..Default::default() };
    all.goods = sorted(goods, |g| g.key.clone(), |g| good(&g, &keys));
    all.materials = sorted(&file.material, |m| m.key.clone(), |m| material(m, &keys));
    all.sicknesses = file.sickness.iter().map(|s| sickness(s, &keys)).collect();
    all.sicknesses.sort_by(|a, b| a.name.cmp(&b.name));
    all.trades = sorted(&file.trade, |t| t.key.clone(), trade);
    all.wants = sorted(&file.want, |w| (w.order, w.key.clone()), want);
    all.builds = sorted(builds, |b| b.raw.key.clone(), |b| build(&b, &keys));

    let mut recipes: Vec<Recipe> = Vec::with_capacity(drafts.len());
    for draft in in_order(drafts, |d| d.key.clone()) {
        if let Some(one) = recipe(&draft, &mut keys, hands, &fuels, &families) {
            let hired = with_hired_hands(&one, &file.build, &keys, &all);
            for one in std::iter::once(one).chain(hired) {
                keys.recipes.push((one.name.clone(), RecipeId::new(recipes.len())));
                recipes.push(one);
            }
        }
    }
    all.recipes = Table::from_vec(recipes);

    let crafts: BTreeSet<&str> = file.idea.iter().map(craft_of).collect();
    let crafts: BTreeMap<&str, u32> = crafts.into_iter().zip(0..).collect();
    all.ideas = sorted(&file.idea, |i| i.key.clone(), |i| idea(i, &keys, &crafts));
    all.laws = sorted(&file.law, |l| l.key.clone(), law);
    all.way_kinds = sorted(ways, |w| w.key.clone(), |w| way_kind(w, &keys, hands, here));
    all.crops = sorted(&file.crop, |c| c.key.clone(), |c| crop(c, &keys));
    all.herds = sorted(&file.herd, |h| h.key.clone(), |h| herd(h, &keys));
    all.plants = sorted(&file.plant, |p| p.key.clone(), |p| plant(p, &keys));
    all.animals = sorted(&file.animal, |a| a.key.clone(), animal);
    all.rocks = sorted(&file.rock, |r| r.key.clone(), |r| rock(r, &keys, here));
    all.ores = sorted(&file.ore, ore_order, |o| ore(o, &keys));
    all.helpers = helpers(file, &mut keys, hands, &all);
    all.told = keys.told.take().0;
    all.index();
    (all, keys.notes)
}

/// A build with a part that nothing serves for can never stand. That every good and every
/// other build it names is there has been seen to; what can still be lacking is a material
/// that bears what is asked of it on this planet.
fn that_can_be_built<'a>(builds: Vec<DraftBuild<'a>>, goods: &[raw::Good], notes: &mut BTreeSet<(String, String)>) -> Vec<DraftBuild<'a>> {
    let sold: BTreeSet<&str> = goods.iter().map(|g| g.key.as_str()).collect();
    let mut standing = Vec::with_capacity(builds.len());
    for mut one in builds {
        for part in &mut one.parts {
            part.ways.retain(|way| {
                let strange = way.uses().into_iter().find(|key| !sold.contains(key));
                if let Some(key) = strange {
                    notes.insert((way.key.clone(), format!("left out: there is no good \"{key}\"")));
                }
                strange.is_none()
            });
        }
        match one.parts.iter().find(|part| part.ways.is_empty()) {
            None => standing.push(one),
            Some(part) => {
                notes.insert((format!("build {}", one.raw.key), format!("left out: nothing serves for its part \"{}\"", part.name)));
            }
        }
    }
    standing
}

/// Nor can a way be laid without what every metre of it is made of. What it crosses by is
/// another matter: it goes round where it has no bridge.
fn that_can_be_laid<'a>(ways: &'a [raw::WayKind], builds: &[DraftBuild<'_>], notes: &mut BTreeSet<(String, String)>) -> Vec<&'a raw::WayKind> {
    let built: BTreeSet<&str> = builds.iter().map(|b| b.raw.key.as_str()).collect();
    let mut standing = Vec::with_capacity(ways.len());
    for way in ways {
        if let Some(key) = way.metre.keys().find(|key| !built.contains(key.as_str())) {
            notes.insert((format!("way {}", way.key), format!("left out: \"{key}\" cannot be built")));
            continue;
        }
        for (what, key) in way.crossings.iter().filter(|(_, key)| !built.contains(key.as_str())) {
            notes.insert((format!("way {}", way.key), format!("lost its {what}: \"{key}\" cannot be built")));
        }
        standing.push(way);
    }
    standing
}

/// What lies in heaps stands behind all that a planet lays down, so that an ore of a planet keeps its number.
fn ore_order(o: &&raw::Ore) -> (bool, String) { (crate::makeup::is_old(o), o.key.clone()) }

fn in_order<R, K: Ord>(rows: impl IntoIterator<Item = R>, key: impl Fn(&R) -> K) -> Vec<R> {
    let mut rows: Vec<R> = rows.into_iter().collect();
    rows.sort_by_cached_key(key);
    rows
}

fn sorted<I: Id, R, K: Ord, T>(rows: impl IntoIterator<Item = R>, key: impl Fn(&R) -> K, make: impl FnMut(R) -> T) -> Table<I, T> {
    Table::from_vec(in_order(rows, key).into_iter().map(make).collect())
}

/// Which number each key has.
struct Keys {
    goods: BTreeMap<String, GoodId>,
    builds: BTreeMap<String, BuildId>,
    materials: BTreeMap<String, MaterialId>,
    trades: BTreeMap<String, TradeId>,
    wants: BTreeMap<String, WantId>,
    /// Kinds of what is only stirred in, and the most of all that is eaten that can come of each.
    stirs_in: Vec<(String, f64)>,
    ideas: BTreeMap<String, IdeaId>,
    ways: BTreeMap<String, WayKindId>,
    rocks: BTreeMap<String, RockId>,
    ores: BTreeMap<String, OreId>,
    /// What one of a good uses up by its work ([`Good::uses_up`]).
    uses_up: BTreeMap<String, raw::Bill>,
    /// In the order of the keys.
    recipes: Vec<(String, RecipeId)>,
    notes: BTreeSet<(String, String)>,
    /// What is told of the numbers, each once, and where it stands in the list.
    told: std::cell::RefCell<(Vec<Told>, BTreeMap<Told, u32>)>,
}

fn counted<I: Id>(keys: impl Iterator<Item = String>) -> BTreeMap<String, I> {
    let keys: BTreeSet<String> = keys.collect();
    keys.into_iter().enumerate().map(|(n, key)| (key, I::new(n))).collect()
}

impl Keys {
    fn of(file: &raw::File, goods: &[raw::Good], builds: &[DraftBuild<'_>], ways: &[&raw::WayKind], notes: BTreeSet<(String, String)>) -> Keys {
        let wants = in_order(&file.want, |w| (w.order, w.key.clone()));
        Keys {
            goods: counted(goods.iter().map(|g| g.key.clone())),
            builds: counted(builds.iter().map(|b| b.raw.key.clone())),
            materials: counted(file.material.iter().map(|m| m.key.clone())),
            trades: counted(file.trade.iter().map(|t| t.key.clone())),
            wants: wants.into_iter().enumerate().map(|(n, w)| (w.key.clone(), WantId::new(n))).collect(),
            stirs_in: file.want.iter().flat_map(|w| &w.stirs_in).map(|(k, most)| (k.clone(), most.clamp(0.0, 1.0))).collect(),
            ideas: counted(file.idea.iter().map(|i| i.key.clone())),
            ways: counted(ways.iter().map(|w| w.key.clone())),
            rocks: counted(file.rock.iter().map(|r| r.key.clone())),
            ores: in_order(&file.ore, |o| ore_order(o)).into_iter().enumerate().map(|(n, o)| (o.key.clone(), OreId::new(n))).collect(),
            uses_up: goods.iter().filter(|g| !g.uses_up.is_empty()).map(|g| (g.key.clone(), g.uses_up.clone())).collect(),
            recipes: Vec::new(),
            notes,
            told: Default::default(),
        }
    }

    fn told(&self, told: &Told) -> u32 {
        let (list, at) = &mut *self.told.borrow_mut();
        *at.entry(told.clone()).or_insert_with(|| {
            list.push(told.clone());
            list.len() as u32 - 1
        })
    }

    fn goods(&self, bill: &raw::Bill) -> Vec<(GoodId, f64)> {
        bill.iter().filter(|(_, n)| **n > 0.0).filter_map(|(key, n)| Some((*self.goods.get(key)?, *n))).collect()
    }

    /// The same with what those of them use up that wear out by it: for so much of a horse so much of its shoes.
    fn worn(&self, bill: &raw::Bill) -> Vec<(GoodId, f64)> {
        let mut all = bill.clone();
        for (key, n) in bill { if let Some(more) = self.uses_up.get(key) { more.iter().filter(|m| !bill.contains_key(m.0)).for_each(|(k, m)| *all.entry(k.clone()).or_default() += n * m); } }
        self.goods(&all)
    }

    fn good_list(&self, list: &[String]) -> Vec<GoodId> {
        list.iter().filter_map(|key| self.goods.get(key).copied()).collect()
    }

    fn idea_list<'k>(&self, list: impl IntoIterator<Item = &'k String>) -> Vec<IdeaId> {
        let ids: BTreeSet<IdeaId> = list.into_iter().filter_map(|key| self.ideas.get(key).copied()).collect();
        ids.into_iter().collect()
    }

    fn trade_list(&self, list: &[String]) -> Vec<TradeId> {
        list.iter().filter_map(|key| self.trades.get(key).copied()).collect()
    }

    fn crew(&self, crew: &Crew) -> Vec<Hours> {
        crew.iter()
            .filter(|(_, hours)| **hours > 0.0)
            .filter_map(|((trade, task), hours)| Some(Hours { trade: *self.trades.get(trade)?, task: *task, hours: *hours }))
            .collect()
    }

    fn note(&mut self, whose: &str, what: String) {
        self.notes.insert((whose.to_string(), what));
    }
}

/// The good first that a crop, a herd or a run is named after, or else the one that counts
/// as one. The rest follow as they stood.
fn main_first(mut bill: Vec<(GoodId, f64)>, named: Option<GoodId>) -> Vec<(GoodId, f64)> {
    let at = bill.iter().position(|(g, _)| Some(*g) == named).or_else(|| bill.iter().position(|(_, n)| *n == 1.0));
    if let Some(at) = at {
        bill[..=at].rotate_right(1);
    }
    bill
}

// ---------------------------------------------------------------- goods and recipes

fn good(g: &raw::Good, keys: &Keys) -> Good {
    // Half is spoiled after so many days, so each day takes the same share of what is left.
    let spoils_a_day = if g.half_spoiled_days > 0.0 { 1.0 - maths::exp(maths::ln(0.5) / g.half_spoiled_days) } else { 0.0 };
    Good {
        key: key_of(&g.key),
        name: g.key.clone(),
        family: g.family.clone(),
        measure: g.measure,
        weight_t: burning::weight_t(g),
        bulk_m3: g.bulk_m3,
        spoils_a_day,
        travels: g.travels,
        serves: g.serves.iter().filter(|(_, n)| **n > 0.0).filter_map(|(w, n)| Some((*keys.wants.get(w)?, *n))).collect(),
        at_most: g.at_most.unwrap_or(1.0).clamp(0.0, 1.0),
        stirred_in: g.stirred_in.as_ref().and_then(|kind| keys.stirs_in.iter().position(|s| s.0 == *kind).map(|n| (n as u8, keys.stirs_in[n].1))),
        bought_for: g.bought_for.as_ref().and_then(|w| keys.wants.get(w).copied()),
        counts_as: g.counts_as.as_ref().and_then(|k| keys.good_list(std::slice::from_ref(k)).first().copied()),
        lasts_years: g.lasts_years,
        needs_at_home: keys.good_list(&g.needs_at_home),
        uses: keys.goods(&g.uses),
        uses_up: keys.goods(&g.uses_up),
        laid_as: g.laid_as.as_ref().and_then(|b| keys.builds.get(b)).copied(),
        novelty: g.novelty,
        km_an_hour: g.km_an_hour,
        burns: burning::burns(g),
        turns: g.turns.as_ref().map(|t| Turns {
            by: t.by,
            kw: t.kw,
            life_hours: t.life_hours,
            year_hours: t.year_hours,
            uses: t.uses,
            feed: keys.good_list(&t.feed),
            minding: t.minding,
            upkeep_share: t.upkeep_share,
            only_pumps: t.only_pumps,
        }),
        fodder: g.fodder,
        plant_food: g.plant_food,
        left_of: g.left_of.as_ref().map(|l| (keys.good_list(&l.of), l.saved.clamp(0.0, 1.0))),
        cure: g.cure.as_ref().map(|c| Cure { a_head: c.a_head, by: c.by.as_ref().and_then(|key| Some((*keys.goods.get(key)?, c.by_a_head))), keeps_years: c.keeps_years }),
        tells: g.tells,
        smoked: g.smoked,
        common: g.common,
        wikipedia: g.wikipedia.clone(),
        mark: load::honest(g.mark, &g.source),
    }
}

/// None when it names something that is no good here. That can only be a recipe that came
/// of nature or of a property, since the loader has looked at the others.
fn recipe(
    d: &Draft,
    keys: &mut Keys,
    hands: &Hands,
    fuels: &BTreeMap<String, Burns>,
    families: &BTreeMap<String, String>,
) -> Option<Recipe> {
    let strange: Vec<String> = d.uses().into_iter().chain([d.main.as_str()]).filter(|k| !keys.goods.contains_key(*k)).map(str::to_string).collect();
    if let Some(first) = strange.first() {
        keys.note(&d.key, format!("left out: there is no good \"{first}\""));
        return None;
    }
    for key in d.makes.keys().filter(|k| !keys.goods.contains_key(*k)).cloned().collect::<Vec<_>>() {
        keys.note(&d.key, format!("gives \"{key}\" beside, which is no good; it is lost"));
    }
    let plant = match &d.plant {
        None => None,
        Some(key) => match keys.builds.get(key).copied() {
            Some(id) if d.runs_a_year > 0.0 => Some(id),
            Some(_) => {
                keys.note(&d.key, "left out: its plant never says how many runs it does in a year".to_string());
                return None;
            }
            None => {
                keys.note(&d.key, format!("left out: there is no plant \"{key}\""));
                return None;
            }
        },
    };
    let serving = burning::serving(d, fuels, families);
    if d.heat_mj > 0.0 && serving.is_empty() {
        keys.note(&d.key, format!("left out: no fuel gives it {} degrees", d.heat_c));
        return None;
    }
    let unknown: Vec<String> = d.knows.iter().filter(|k| !keys.ideas.contains_key(*k)).cloned().collect();
    if let Some(first) = unknown.first() {
        keys.note(&d.key, format!("left out: nobody can ever have the idea \"{first}\""));
        return None;
    }
    let main = keys.goods.get(&d.main).copied();
    // At a kitchen table and in the yard there are only hands to turn and to lift with.
    let (mut hours, mut power_kwh) = (d.hours.clone(), d.power_kwh);
    if d.at_home && plant.is_none() {
        hands.crank(&mut hours, power_kwh);
        power_kwh = 0.0;
    }
    // Whoever works at it has something in his hands, and uses it up by the hour (*What hands use up*, `TREATIES.md`).
    let mut wears = keys.worn(&d.wears);
    let kit = hands.kit(&d.hours, d.craft.as_deref(), d.digs.is_some());
    if let Some(good) = keys.goods.get(load::KIT).copied().filter(|g| !d.kit_told && kit > 0.0 && !wears.iter().any(|w| w.0 == *g)) { wears.push((good, kit)); }
    Some(Recipe {
        key: key_of(&d.key),
        name: d.key.clone(),
        makes: main_first(keys.goods(&d.makes), main),
        waste_t: d.waste_t,
        takes: keys.goods(&d.takes),
        hours: keys.crew(&hours),
        heat_mj: d.heat_mj,
        heat_c: d.heat_c,
        fuels: keys.good_list(&serving),
        power_kwh,
        pumps_kwh: d.pumps_kwh.min(power_kwh),
        electric_kwh: d.electric_kwh,
        plant,
        runs_a_year: d.runs_a_year,
        campaign_months: d.campaign_months,
        wears,
        water_m3: d.water_m3,
        days: d.days,
        knows: keys.idea_list(&d.knows),
        at_home: d.at_home,
        joins: d.joins,
        spares: keys.trade_list(&d.spares),
        tells: d.tells,
        sky: d.sky,
        digs: d.digs.as_ref().and_then(|o| keys.ores.get(o).copied()),
        lies: d.lies,
        mark: d.mark,
        told: keys.told(&d.told),
        forbidden: false,
    })
}

/// Whatever hands can make at home a master can have made by hired hands, with the same stuff and in the same hours, in rooms that have benches and a fire hot
/// enough. So nobody writes that down for each thing. Of the plants that serve the one with the smallest fire is taken. Not so for what is dug, for what is used where it is made, and for
/// what nobody has to bring there: that is picked up outside.
fn with_hired_hands(one: &Recipe, builds: &[raw::Build], keys: &Keys, all: &Catalogue) -> Option<Recipe> {
    let hours: f64 = one.hours.iter().map(|h| h.hours).sum();
    let carted = matches!(all.goods[one.main()].travels, raw::Travels::Loose | raw::Travels::Sacks | raw::Travels::Boxed | raw::Travels::Tank);
    if !one.at_home || one.plant.is_some() || one.digs.is_some() || !carted || one.takes.is_empty() || hours <= 0.0 { return None; }
    let heat = if one.heat_mj > 0.0 { one.heat_c } else { 0.0 };
    let (b, plant) = builds.iter().filter(|b| b.bench_hours > 0.0 && b.fire_c >= heat).filter_map(|b| Some((b, *keys.builds.get(&b.key)?))).min_by(|a, b| a.0.fire_c.total_cmp(&b.0.fire_c).then(a.1.cmp(&b.1)))?;
    let name = format!("{}+hired_hands", one.name);
    Some(Recipe { key: key_of(&name), name, plant: Some(plant), runs_a_year: b.bench_hours / hours, at_home: false, ..one.clone() })
}

fn build(b: &DraftBuild<'_>, keys: &Keys) -> Build {
    let r = b.raw;
    let parts = b
        .parts
        .iter()
        .map(|part| {
            let ways = part.ways.iter().map(|way| {
                let mut goods = way.takes.clone();
                add_bill(&mut goods, &way.wears, 1.0);
                PartWay {
                    material: way.material.as_ref().and_then(|m| keys.materials.get(m).copied()),
                    goods: keys.goods(&goods),
                    hours: keys.crew(&way.hours),
                    power_kwh: way.power_kwh,
                    years: part.lasts(way, r.kind),
                    knows: keys.idea_list(&way.knows),
                }
            });
            BuildPart { name: part.name.clone(), ways: ways.collect(), shell: part.shell, grows: part.grows, years: part.years }
        })
        .collect();
    Build {
        key: key_of(&r.key),
        name: r.key.clone(),
        kind: r.kind,
        parts,
        hours: keys.crew(&b.hours),
        floor_m2: r.floor_m2,
        yard_m2: r.yard_m2,
        // Where nobody said how level the ground must be, any that a cart can climb will do.
        steepest: if r.steepest > 0.0 { r.steepest } else { STEEPEST.value },
        weighs_t_m2: r.weighs_t_m2,
        months: r.months,
        sizes: if r.sizes[1] > 0.0 { r.sizes } else { [1.0, 1.0] },
        crew: keys.crew(&b.crew),
        knows: keys.idea_list(&b.knows),
        mine: r.mine,
        high_m: r.high_m,
        span_m: r.span_m,
        rooms: r.rooms,
        storeys: if r.storeys[1] > 0 { r.storeys } else { [1, 1] },
        leaks_warmth: r.leaks_warmth,
        within: r.within,
        own_hands: r.own_hands,
        for_oneself: r.for_oneself,
        mark: load::honest(r.mark, &r.source),
        told: keys.told(&told(&r.source, &r.marks)),
    }
}

base::givens! { pub(crate) GIVENS:
    /// The steepest ground that is built on where nobody has said anything else.
    STEEPEST = 0.15, "rise over run", Chosen, "about 1 in 7, where a cart gives up (design page 8)";
    /// How well a trade has to mind things, beside its best work, to mind its own machine.
    MINDS = 0.7, "share", Chosen, "between the farmhand, who does, and the labourer, for whom a driver comes";
}

fn material(m: &raw::Material, keys: &Keys) -> Material {
    Material {
        key: key_of(&m.key),
        name: m.key.clone(),
        // It is there, or the material would have been set aside; the first good stands in for
        // nobody. The same goes for herds and ores.
        good: keys.goods.get(&m.good).copied().unwrap_or(GoodId(0)),
        density: m.density,
        crush: m.crush,
        pull: m.pull,
        bend: m.bend,
        stiff: m.stiff,
        hard: m.hard,
        conducts: m.conducts,
        heat: m.heat,
        serves_to_c: m.serves_to_c,
        magnet_kj_m3: m.magnet_kj_m3,
        lasts: m.lasts,
        work_hours: m.work_hours,
        can: m.can.clone(),
        with: keys.goods(&m.with),
        mark: load::honest(m.mark, &m.source),
    }
}

/// All ways of making that go by a name: of a recipe, a good, a plant or a family of goods.
fn work_called(name: &str, who: &str, keys: &mut Keys, all: &Catalogue) -> Vec<RecipeId> {
    let good = keys.goods.get(name).copied();
    let plant = keys.builds.get(name).copied();
    let goes_by = |key: &str, id: RecipeId| {
        let one = &all.recipes[id];
        load::plain_name(key) == name || Some(one.main()) == good || plant.is_some() && one.plant == plant || all.goods[one.main()].family == name
    };
    let found: Vec<RecipeId> = keys.recipes.iter().filter(|(key, id)| goes_by(key, *id)).map(|(_, id)| *id).collect();
    if found.is_empty() { keys.note(who, format!("helps at \"{name}\", and there is no such work")); }
    found
}

/// A machine takes work from those trades and in those recipes that `at` names. It may
/// name a trade, a recipe, a good (every way of making it), a plant (whatever is done in
/// it) or a family of goods. `of` says the same of what those trades make.
fn helpers(file: &raw::File, keys: &mut Keys, hands: &Hands, all: &Catalogue) -> Vec<Helper> {
    let mut helpers = Vec::with_capacity(file.helper.len());
    for h in in_order(&file.helper, |h| h.key.clone()) {
        let mut trades: BTreeSet<TradeId> = BTreeSet::new();
        let mut recipes: BTreeSet<RecipeId> = BTreeSet::new();
        for at in &h.at {
            match keys.trades.get(at) {
                Some(trade) => { trades.insert(*trade); }
                None => recipes.extend(work_called(at, &h.key, keys, all)),
            }
        }
        let of: BTreeSet<RecipeId> = h.of.iter().flat_map(|of| work_called(of, &h.key, keys, all)).collect();
        if !h.of.is_empty() && of.is_empty() { trades.clear(); }
        // Two empty lists mean any work, and that is not what somebody meant who named a
        // place that is not there.
        if !h.at.is_empty() && trades.is_empty() && recipes.is_empty() {
            keys.note(&h.key, "left out: it helps nowhere".to_string());
            continue;
        }
        let Some(good) = keys.goods.get(&h.good).copied() else { continue };
        // The weaver minds the loom and the farmhand walks behind the plough. Where several
        // trades use a machine, or any, or where it spares hands that mind nothing well,
        // minding it falls to whoever usually does such work.
        let minder = match h.at.as_slice() {
            [only] if hands.skill(only, Task::Tending) >= MINDS.value => Some(only.as_str()),
            _ => None,
        };
        helpers.push(Helper {
            key: key_of(&h.key),
            name: h.key.clone(),
            good,
            task: h.task,
            trades: trades.into_iter().collect(),
            recipes: recipes.into_iter().collect(),
            of: of.into_iter().collect(),
            does: h.does.clone(),
            share: h.share,
            does_hours: h.does_hours,
            minding: keys.crew(&hands.hours(&h.minding, &[], minder)),
            life_hours: h.life_hours,
            power_kwh: h.power_kwh,
            burns: keys.worn(&h.burns),
            upkeep_share: h.upkeep_share,
            knows: keys.idea_list(&h.knows),
        });
    }
    helpers
}

// ---------------------------------------------------------------- people, ideas, laws

fn trade(t: &raw::Trade) -> Trade {
    Trade {
        key: key_of(&t.key),
        name: t.key.clone(),
        does: TASKS.iter().filter_map(|task| Some((*task, t.does.get(task).copied().filter(|d| *d > 0.0)?))).collect(),
        usual_for: t.usual_for.clone(),
        school_years: t.school_years,
        work_years: t.work_years,
        study_years: t.study_years,
        strength: t.strength,
        at_home: t.at_home,
        killed: t.killed,
        kit_t_h: t.kit_g_h * 1e-6,
    }
}

fn want(w: &raw::Want) -> Want {
    Want {
        key: key_of(&w.key),
        name: w.key.clone(),
        order: w.order,
        least: w.least,
        enough: w.enough,
        by_work: w.by_work,
        sates: w.sates,
        weight: w.weight,
        by_cold: w.by_cold,
        young: w.young,
        old: w.old,
        swaps: w.swaps,
        hours: w.hours,
    }
}

fn sickness(s: &raw::Sickness, keys: &Keys) -> Sickness {
    let good = |key: &Option<String>| key.as_ref().and_then(|k| keys.goods.get(k).copied());
    Sickness {
        key: key_of(&s.key),
        name: s.key.clone(),
        often: s.often,
        by_water: s.by_water.clamp(0.0, 1.0),
        by_hunger: s.by_hunger.clamp(0.0, 1.0),
        hits: [s.young, s.grown, s.old],
        safe_years: s.safe_years,
        held_by: good(&s.held_by),
        held_from: s.held_from.as_ref().and_then(|k| keys.ideas.get(k).copied()),
        cured_by: good(&s.cured_by),
        wikipedia: s.wikipedia.clone(),
    }
}

/// Ideas that name no craft are of one craft with their branch.
fn craft_of(i: &raw::Idea) -> &str {
    if i.craft.is_empty() { &i.branch } else { &i.craft }
}

fn idea(i: &raw::Idea, keys: &Keys, crafts: &BTreeMap<&str, u32>) -> Idea {
    Idea {
        key: key_of(&i.key),
        name: i.key.clone(),
        branch: i.branch.clone(),
        year: i.year,
        after: keys.idea_list(&i.after),
        in_use: i.in_use.iter().map(|one_of| keys.good_list(one_of)).collect(),
        craft: crafts.get(craft_of(i)).copied().unwrap_or_default(),
        effects: i.effects.clone(),
        wikipedia: i.wikipedia.clone(),
        opens_recipes: Vec::new(),
        opens_builds: Vec::new(),
    }
}

fn law(l: &raw::Law) -> Law {
    let key = key_of(&l.key);
    let answers = l
        .answers
        .iter()
        .map(|a| LawAnswer { key: key.and(key_of(&a.key).0), name: a.key.clone(), year: a.year, effects: a.effects.clone() })
        .collect();
    Law { key, name: l.key.clone(), answers, upheld_by: l.upheld_by, without: l.without.clone(), wikipedia: l.wikipedia.clone() }
}

// ---------------------------------------------------------------- ways and land

fn way_kind(w: &raw::WayKind, keys: &Keys, hands: &Hands, here: &Here) -> WayKind {
    let build = |key: &str| keys.builds.get(key).copied();
    let over = |what: &str| w.crossings.get(what).and_then(|key| build(key));
    WayKind {
        key: key_of(&w.key),
        name: w.key.clone(),
        medium: w.medium,
        wide_m: w.wide_m,
        steepest: w.steepest,
        tightest_m: w.tightest_m,
        metre: w.metre.iter().filter_map(|(key, n)| Some((build(key)?, *n))).collect(),
        bridge: over("bridge"),
        wider: ["wider_bridge", "great_bridge"].into_iter().filter_map(over).collect(),
        viaduct: over("viaduct"),
        tunnel: over("tunnel"),
        lock: over("lock"),
        ferry: over("ferry"),
        rope: over("rope"),
        deepest_cut_m: w.deepest_cut_m,
        carriers: w.carriers.iter().map(|c| carrier(c, w.medium, keys, hands, here)).collect(),
        worn: w.worn,
        fades_years: w.fades_years,
        betters: w.betters.iter().filter_map(|key| keys.ways.get(key).copied()).collect(),
        knows: keys.idea_list(&w.knows),
    }
}

/// At half the gravity a horse draws twice the load on a road, on the flat and uphill
/// alike, and a wing lifts twice as much in the same air. Water holds a boat back as much
/// as before (design page 6). So a vehicle keeps its team, its speed and its feed, and the
/// load is what changes.
fn carrier(c: &raw::Carrier, medium: Medium, keys: &Keys, hands: &Hands, here: &Here) -> Carrier {
    let gravity = here.gravity.max(0.01);
    let more = match medium {
        Medium::Road | Medium::Rail => 1.0 / gravity,
        Medium::Air => here.air / gravity,
        Medium::Canal | Medium::River | Medium::Sea | Medium::Pipe | Medium::Wire => 1.0,
    };
    // Unless somebody is named: whoever has no vehicle carries, and whoever has one drives it.
    let task = if c.vehicle.is_empty() { Task::Hauling } else { Task::Tending };
    let crew = c.craft.as_deref().or_else(|| hands.who(task, None)).and_then(|t| keys.trades.get(t).copied());
    Carrier {
        key: key_of(&c.key),
        name: c.key.clone(),
        vehicle: keys.goods.get(&c.vehicle).copied(),
        life_km: c.life_km,
        carries_t: c.carries_t * more,
        seats: c.seats,
        km_an_hour: c.km_an_hour,
        hours_a_day: c.hours_a_day,
        crew: crew.filter(|_| c.crew > 0.0).map(|t| (t, c.crew)).into_iter().collect(),
        spares: keys.trade_list(&c.spares),
        burns: keys.worn(&c.burns),
        climb: c.climb,
        load_hours_t: c.load_hours_t * gravity,
        fills_t_day: c.fills_t_day * more,
        knows: keys.idea_list(&c.knows),
    }
}

/// The files count months from 1, the calendar from nought.
fn month(from_one: u8) -> Month {
    Month((from_one.max(1) - 1) % 12)
}

fn crop(c: &raw::Crop, keys: &Keys) -> Crop {
    const WORKS: [FieldWork; 7] =
        [FieldWork::Plough, FieldWork::Sow, FieldWork::Weed, FieldWork::Reap, FieldWork::Thresh, FieldWork::Hay, FieldWork::Water];
    Crop {
        key: key_of(&c.key),
        name: c.key.clone(),
        gives: main_first(keys.goods(&c.gives), keys.goods.get(&c.key).copied()),
        limits: c.limits,
        yields_t_ha: c.yields_t_ha,
        seed_t_ha: keys.goods(&c.seed_t_ha),
        fears: c.fears.iter().map(|f| fear(f, c)).collect(),
        hours: WORKS.iter().filter_map(|w| Some((*w, c.hours.get(w).copied().filter(|h| *h > 0.0)?))).collect(),
        lifts: c.lifts,
        sown: month(c.sown),
        reaped: month(c.reaped),
        takes_npk: c.takes_npk,
        waits_years: c.waits_years,
        knows: keys.idea_list(&c.knows),
    }
}

/// The loader has seen to it that the months follow one another.
fn fear(f: &raw::Fear, c: &raw::Crop) -> Fear {
    let after = |from: u8, to: u8| (to + 12 - from) % 12;
    let (first, last) = (f.months.first().copied().unwrap_or(c.reaped), f.months.last().copied().unwrap_or(c.reaped));
    let (since, until) = (after(c.sown, first), after(last, c.reaped));
    Fear { side: f.side, from: if since < until { Anchor::Sown(since) } else { Anchor::Reaped(until) }, months: f.months.len() as u8, costs: f.costs }
}

fn herd(h: &raw::Herd, keys: &Keys) -> Herd {
    Herd {
        key: key_of(&h.key),
        name: h.key.clone(),
        good: keys.goods.get(&h.good).copied().unwrap_or(GoodId(0)),
        gives: keys.goods(&h.gives),
        killed: keys.goods(&h.killed),
        calf: keys.goods(&h.calf),
        reared: if h.reared > 0.0 && !h.calf.is_empty() { h.reared.min(1.0) } else { 1.0 },
        eats_t: h.eats_t,
        grass: h.grass,
        young_a_year: h.young_a_year,
        grown_years: h.grown_years,
        hours_a_year: h.hours_a_year,
        limits: h.limits,
        walks_km: h.walks_km,
        broken_from: keys.goods.get(&h.broken_from).copied(),
        draught: h.draught.filter(|d| d.pull > 0.0 && d.pace > 0.0 && d.hours > 0.0),
        knows: keys.idea_list(&h.knows),
    }
}

fn plant(p: &raw::Plant, keys: &Keys) -> Plant {
    Plant {
        key: key_of(&p.key),
        name: p.key.clone(),
        shape: p.shape,
        limits: p.limits,
        likes: p.likes.iter().filter_map(|key| keys.rocks.get(key).copied()).collect(),
        tall_m: p.tall_m,
        grown_years: p.grown_years,
        timber_m3_ha: p.timber_m3_ha,
        hard: p.hard,
        sheds: p.sheds,
        flowers: p.flowers.map(month),
        home: p.home.clone(),
    }
}

fn animal(a: &raw::Animal) -> Animal {
    Animal {
        key: key_of(&a.key),
        name: a.key.clone(),
        limits: a.limits,
        lives: a.lives.clone(),
        weight_kg: a.weight_kg,
        room_km2: a.room_km2,
        together: a.together,
        bears_people: a.bears_people,
        home: a.home.clone(),
    }
}

fn rock(r: &raw::Rock, keys: &Keys, here: &Here) -> Rock {
    // Of the hours for a cubic metre, those that lift it onto a cart go by its weight; the
    // breaking is the same everywhere.
    let lifting = (r.density / 1000.0 * ONTO_A_CART_M * hands::UP.value).min(r.dig_hours_m3);
    Rock {
        key: key_of(&r.key),
        name: r.key.clone(),
        wears: r.wears,
        density: r.density,
        dig_hours_m3: r.dig_hours_m3 + lifting * (here.gravity - 1.0),
        needs_powder: r.needs_powder,
        // The ground gives way under a weight and not under a mass.
        bears_t_m2: r.bears_t_m2 / here.gravity.max(0.01),
        leaks: r.leaks,
        soil: r.soil,
        good: r.good.as_ref().and_then(|g| keys.goods.get(g).copied()),
        also: r.also.iter().filter_map(|g| keys.goods.get(g).copied()).collect(),
        ink: r.ink.clone(),
    }
}

/// Metres from the ground to the edge of a cart: the size of a person decides it.
const ONTO_A_CART_M: f64 = 1.5;

fn ore(o: &raw::Ore, keys: &Keys) -> Ore {
    Ore {
        key: key_of(&o.key),
        name: o.key.clone(),
        good: keys.goods.get(&o.good).copied().unwrap_or(GoodId(0)),
        wanted_for: Some(o.wanted_for.clone()).filter(|sign| !sign.is_empty()),
        formed: o.formed.clone(),
        hardness: o.hardness,
        density: o.density,
        shows: o.shows,
        key_ground: o.key_ground,
        royalty: Some(o.royalty).filter(|share| *share > 0.0),
        old: None,
    }
}

/// All givens of this folder, for the page that shows them.
pub(crate) fn givens() -> Vec<&'static Given> {
    [hands::GIVENS, lodes::GIVENS, fold::GIVENS, super::weigh::GIVENS, GIVENS].concat()
}
