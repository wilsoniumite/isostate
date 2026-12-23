//! Every way of making in the facts, and by whom it could ever be run.
//!
//! A way that belongs to nobody looks like any other in the lists, and nothing can come of it.
//! So each of the nine parts is asked for the rule it goes by itself (`world::who_could_run`),
//! and nothing is written down here a second time.

use base::*;
use facts::{BuildKind, Catalogue};
use std::collections::{BTreeMap, BTreeSet};

/// The hands there are, in the order in which they are told of.
const HANDS: [&str; 9] = [
    "homes, at a bench",
    "homes, digging",
    "small works, digging",
    "mines, quarries and wells",
    "works, shops and offices",
    "farm yards",
    "councils and the government",
    "waits for ever",
    "nobody",
];
const WAITS: usize = 7;
const NOBODY: usize = 8;

pub(super) struct Count {
    /// Recipes, and the ways they are, by the place in [`HANDS`]. One way of digging is written
    /// out for many depths and richnesses, and counts once.
    recipes: [Vec<RecipeId>; HANDS.len()],
    ways: [BTreeSet<String>; HANDS.len()],
    /// Goods that no way, crop, herd or wood ever gives.
    pub ownerless: Vec<GoodId>,
    /// Builds that nobody ever raises.
    pub unbuilt: Vec<BuildId>,
}

/// The hands that could run one recipe, as places in [`HANDS`]. Never empty.
fn hands(all: &Catalogue, id: RecipeId, never: &BTreeSet<GoodId>) -> Vec<usize> {
    let r = &all.recipes[id];
    let digs = r.digs.is_some();
    let kind = r.plant.map(|b| all.builds[b].kind);
    let by_hand = r.plant.is_some_and(|b| all.builds[b].mine.is_some_and(|m| m.hand_hours > 0.0));
    let mut out: Vec<usize> = world::who_could_run(all, id)
        .into_iter()
        .map(|part| match part {
            "people" if digs => 1,
            "people" => 0,
            "works" if by_hand => 2,
            "works" if kind == Some(BuildKind::Mine) => 3,
            "works" => 4,
            "fields" => 5,
            "state" => 6,
            _ => NOBODY,
        })
        .collect();
    if out.is_empty() { out.push(NOBODY); }
    // Somebody would do it and never can: what goes into it can never be had.
    if out[0] != NOBODY && r.takes.iter().any(|(g, a)| *a > 0.0 && never.contains(g)) { out = vec![WAITS]; }
    out
}

pub(super) fn count(all: &Catalogue) -> Count {
    let (ores, crops): (Vec<OreId>, Vec<CropId>) = (all.ores.ids().collect(), all.crops.ids().collect());
    let never: BTreeSet<GoodId> = matter::never_made(all, &ores, &crops).into_iter().map(|(g, _)| g).collect();
    let mut c = Count { recipes: Default::default(), ways: Default::default(), ownerless: Vec::new(), unbuilt: Vec::new() };
    let mut given: BTreeSet<GoodId> = all.crops.rows().iter().flat_map(|c| c.gives.iter().map(|g| g.0)).collect();
    given.extend(all.herds.rows().iter().flat_map(|h| h.gives.iter().chain(&h.killed).map(|g| g.0).chain([h.good])));
    // Scrap and rags are left when something is worn out, whoever wears it.
    given.extend(all.goods.iter().filter(|(_, g)| g.left_of.is_some()).map(|(id, _)| id));
    // What woods give besides timber is named in `fields`.
    given.extend(["timber", "firewood", "bark", "manure"].iter().filter_map(|k| all.good(k)));
    for id in all.recipes.ids() {
        let r = &all.recipes[id];
        for h in hands(all, id, &never) {
            c.recipes[h].push(id);
            c.ways[h].insert(facts::load::way_name(&r.name).to_string());
            if h != NOBODY && h != WAITS { given.extend(r.makes.iter().map(|m| m.0)); }
        }
    }
    c.ownerless = all.goods.ids().filter(|g| !given.contains(g)).collect();
    c.unbuilt = all.builds.ids().filter(|b| !world::who_could_build(all, *b)).collect();
    c
}

impl Count {
    pub fn nobody(&self) -> usize { self.recipes[NOBODY].len() }
}

pub(super) fn print(all: &Catalogue, full: bool) -> Count {
    let c = count(all);
    println!("By whom each way of making could ever be run, by the rules the parts go by themselves");
    println!("  {:<30}{:>9}{:>7}{:>8}{:>8}", "", "recipes", "ways", "by 1750", "goods");
    let year = |id: &RecipeId| all.recipes[*id].knows.iter().map(|i| all.ideas[*i].year).max().unwrap_or(i32::MIN);
    for (n, name) in HANDS.iter().enumerate() {
        let list = &c.recipes[n];
        let old: BTreeSet<&str> = list.iter().filter(|r| year(r) <= calendar::FIRST_YEAR).map(|r| facts::load::way_name(&all.recipes[*r].name)).collect();
        let goods: BTreeSet<GoodId> = list.iter().map(|r| all.recipes[*r].main()).collect();
        println!("  {name:<30}{:>9}{:>7}{:>8}{:>8}", list.len(), c.ways[n].len(), old.len(), goods.len());
    }
    let both = c.ways.iter().enumerate().filter(|(n, _)| *n < WAITS).flat_map(|(_, w)| w.iter());
    let mut times: BTreeMap<&String, usize> = BTreeMap::new();
    for w in both { *times.entry(w).or_default() += 1; }
    println!("  all in all: {} recipes, {} ways; more than one hand for {}", all.recipes.len(), times.len() + c.ways[WAITS].len() + c.ways[NOBODY].len(), times.values().filter(|n| **n > 1).count());
    for n in [WAITS, NOBODY] {
        if c.ways[n].is_empty() { continue; }
        let list: Vec<&String> = c.ways[n].iter().collect();
        let most = if full { list.len() } else { 24 };
        println!("\n{}:", if n == NOBODY { "Belong to nobody" } else { "Have hands, and wait for ever for something that goes into them" });
        for w in list.iter().take(most) { println!("  {w}"); }
        if list.len() > most { println!("  … and {} more; --all shows them", list.len() - most); }
    }
    let names = |list: Vec<String>| if list.is_empty() { "none".to_string() } else { list.join(", ") };
    println!("\nGoods that no hand, field, herd or wood ever gives: {}", names(c.ownerless.iter().map(|g| all.goods[*g].name.clone()).collect()));
    println!("Builds that nobody ever raises: {}", names(c.unbuilt.iter().map(|b| all.builds[*b].name.clone()).collect()));
    c
}
