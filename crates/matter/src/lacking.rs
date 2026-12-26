//! What a region can never make, and why. A good can be made if all that some recipe takes
//! can be made, down to the ore in the ground and the crop on the field. What is missing at
//! the bottom is what the card of a region names: no tin.
//!
//! The same question is asked of the facts themselves: is there a good that nothing makes
//! anywhere, one that cannot be begun with hands and land, an idea that waits for itself?

use base::*;
use facts::{Catalogue, Recipe, load};
use std::collections::BTreeSet;

/// Something at the bottom of a chain that is not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Root {
    Ore(OreId),
    Crop(CropId),
    /// A good that no recipe, crop, herd or ore gives at all.
    Good(GoodId),
    /// Nothing gives electricity, or nothing burns so hot.
    Fire(RecipeId),
}

type Roots = BTreeSet<Root>;

/// What there is to begin with.
pub(crate) struct Ground<'a> {
    pub all: &'a Catalogue,
    pub ores: &'a dyn Fn(OreId) -> bool,
    pub crops: &'a dyn Fn(CropId) -> bool,
    pub known: &'a dyn Fn(IdeaId) -> bool,
}

/// What can be had and built so far.
struct Had {
    goods: Table<GoodId, bool>,
    builds: Table<BuildId, bool>,
}

impl Had {
    fn nothing(all: &Catalogue) -> Had {
        Had { goods: Table::filled(all.goods.len(), false), builds: Table::filled(all.builds.len(), false) }
    }
}

/// What can be made, and for what cannot, the least that would have to be there.
pub(crate) struct Reach {
    pub can: Table<GoodId, bool>,
    pub lacks: Table<GoodId, Roots>,
    /// A second way that lacks something else, for "neither pyrite nor sulphur".
    pub or_lacks: Table<GoodId, Roots>,
}

impl Ground<'_> {
    fn knows(&self, ideas: &[IdeaId]) -> bool {
        ideas.iter().all(|i| (self.known)(*i))
    }

    fn open(&self, r: &Recipe) -> bool {
        // What people left lying is no way of making a thing.
        !r.forbidden && r.digs.is_none_or(|o| !self.all.ores[o].is_old()) && self.knows(&r.knows) && r.plant.is_none_or(|b| self.knows(&self.all.builds[b].knows))
    }

    /// Goods that can be begun with land and hands, and all that can be made of those in
    /// turn. Having a thing already is no help, so a ring of goods that need each other
    /// stays out unless there is another way into it.
    pub fn can(&self) -> Table<GoodId, bool> {
        self.can_given(None)
    }

    /// The same if somebody handed over the first of one good.
    fn can_given(&self, given: Option<GoodId>) -> Table<GoodId, bool> {
        let mut had = Had::nothing(self.all);
        given.into_iter().for_each(|good| had.goods[good] = true);
        self.go_on(&mut had);
        had.goods
    }

    /// Adds to what can be had all that can be made of it, until nothing more comes.
    fn go_on(&self, had: &mut Had) {
        let all = self.all;
        let Had { goods: can, builds: raised } = had;
        for good in self.from_the_land() {
            can[good] = true;
        }
        let current: Vec<GoodId> = current(all);
        loop {
            let mut more = false;
            for (id, b) in all.builds.iter() {
                if !raised[id] && self.knows(&b.knows) {
                    raised[id] = b.parts.iter().all(|part| {
                        part.ways.iter().any(|w| self.knows(&w.knows) && w.goods.iter().all(|(g, _)| can[*g]))
                    });
                    more |= raised[id];
                }
            }
            for (_, r) in all.recipes.iter() {
                if r.makes.iter().all(|(g, _)| can[*g]) || !self.open(r) {
                    continue;
                }
                let done = r.digs.is_none_or(|o| (self.ores)(o))
                    && r.takes.iter().chain(&r.wears).all(|(g, _)| can[*g])
                    && r.plant.is_none_or(|b| raised[b])
                    && (r.heat_mj <= 0.0 || r.fuels.iter().any(|g| can[*g]))
                    && (r.electric_kwh <= 0.0 || current.iter().any(|g| can[*g]));
                if done {
                    r.makes.iter().for_each(|(g, _)| can[*g] = true);
                    more = true;
                }
            }
            // Whatever can be had wears out one day, and somebody picks up what is left of it.
            for (id, g) in all.goods.iter() {
                if !can[id] && g.left_of.as_ref().is_some_and(|(of, _)| of.iter().any(|s| can[*s])) {
                    can[id] = true;
                    more = true;
                }
            }
            if !more {
                return;
            }
        }
    }

    /// What fields, herds and woods give. That beasts and trees will grow is taken for
    /// granted: every land that bears a crop bears some of them.
    fn from_the_land(&self) -> BTreeSet<GoodId> {
        let all = self.all;
        let mut gives: BTreeSet<GoodId> = BTreeSet::new();
        for (id, crop) in all.crops.iter() {
            if (self.crops)(id) && self.knows(&crop.knows) {
                gives.extend(crop.gives.iter().map(|(g, _)| *g));
            }
        }
        for herd in all.herds.rows().iter().filter(|h| self.knows(&h.knows)) {
            gives.insert(herd.good);
            gives.extend(herd.leaves());
        }
        if all.plants.rows().iter().any(|p| p.timber_m3_ha > 0.0) {
            gives.extend(all.good(load::TIMBER));
        }
        gives
    }

    /// Follows every chain that breaks down to where it breaks.
    pub fn reach(&self) -> Reach {
        let all = self.all;
        let can = self.can();
        let current = current(all);
        // Unknown yet is None. A set only ever gives way to a smaller one, so this ends.
        let mut least: Table<GoodId, Option<Roots>> = Table::filled(all.goods.len(), None);
        let mut second: Table<GoodId, Option<Roots>> = Table::filled(all.goods.len(), None);
        for (id, ok) in can.iter() {
            if *ok {
                least[id] = Some(Roots::new());
            }
        }
        for (id, crop) in all.crops.iter().filter(|(id, _)| !(self.crops)(*id)) {
            for (good, _) in &crop.gives {
                offer(&mut least, &mut second, *good, Roots::from([Root::Crop(id)]));
            }
        }
        for id in all.goods.ids() {
            if all.find.made_by[id].is_empty() && least[id].is_none() {
                least[id] = Some(Roots::from([Root::Good(id)]));
            }
        }
        loop {
            let mut better = false;
            'recipes: for (id, r) in all.recipes.iter().filter(|(_, r)| self.open(r)) {
                if r.makes.iter().all(|(g, _)| can[*g]) {
                    continue;
                }
                let Some(mut roots) = together(&least, r.takes.iter().chain(&r.wears).map(|(g, _)| *g)) else { continue };
                if let Some(ore) = r.digs.filter(|o| !(self.ores)(*o)) {
                    roots.insert(Root::Ore(ore));
                }
                for (asked, among) in [(r.heat_mj > 0.0, &r.fuels), (r.electric_kwh > 0.0, &current)] {
                    if asked && among.is_empty() {
                        roots.insert(Root::Fire(id));
                    } else if asked {
                        let Some(easiest) = easiest(&least, among) else { continue 'recipes };
                        roots.extend(easiest);
                    }
                }
                if let Some(build) = r.plant {
                    let Some(plant) = self.plant_lacks(build, &least) else { continue };
                    roots.extend(plant);
                }
                for (good, _) in r.makes.iter().filter(|(g, _)| !can[*g]) {
                    better |= offer(&mut least, &mut second, *good, roots.clone());
                }
            }
            if !better {
                break;
            }
        }
        // Whatever is left stands in a ring with no way in. It lacks itself.
        let lacks = least.iter().map(|(id, roots)| roots.clone().unwrap_or_else(|| Roots::from([Root::Good(id)]))).collect();
        let or_lacks = second.rows().iter().map(|roots| roots.clone().unwrap_or_default()).collect();
        Reach { can, lacks: Table::from_vec(lacks), or_lacks: Table::from_vec(or_lacks) }
    }

    /// What one way of making something waits for, when so much can be had: goods that go in,
    /// a fire, a current, and of each part of its plant what the nearest way of building it
    /// lacks.
    fn wants(&self, r: &Recipe, can: &Table<GoodId, bool>) -> Vec<String> {
        let all = self.all;
        let name = |g: GoodId| all.goods[g].name.clone();
        let mut wants: Vec<String> = r.takes.iter().chain(&r.wears).filter(|(g, _)| !can[*g]).map(|(g, _)| name(*g)).collect();
        for (asked, among) in [(r.heat_mj > 0.0, &r.fuels), (r.electric_kwh > 0.0, &current(all))] {
            if asked && !among.iter().any(|g| can[*g]) {
                wants.push(among.iter().map(|g| name(*g)).collect::<Vec<_>>().join(" or "));
            }
        }
        for part in r.plant.iter().flat_map(|b| &all.builds[*b].parts) {
            let ways = part.ways.iter().filter(|w| self.knows(&w.knows));
            let lacks = ways.map(|w| w.goods.iter().filter(|(g, _)| !can[*g]).map(|(g, _)| name(*g)).collect::<Vec<_>>());
            match lacks.min_by_key(Vec::len) {
                None => wants.push(format!("any way known of building \"{}\"", part.name)),
                Some(lacks) => wants.extend(lacks.into_iter().map(|good| format!("{good} (for {})", part.name))),
            }
        }
        wants
    }

    /// None while some part of it is not known to be made of anything.
    fn plant_lacks(&self, build: BuildId, least: &Table<GoodId, Option<Roots>>) -> Option<Roots> {
        let mut roots = Roots::new();
        for part in &self.all.builds[build].parts {
            let ways = part.ways.iter().filter(|w| self.knows(&w.knows));
            roots.extend(ways.filter_map(|w| together(least, w.goods.iter().map(|(g, _)| *g))).min_by_key(Roots::len)?);
        }
        Some(roots)
    }
}

/// Goods that cannot be begun, those first on which most others hang.
pub(crate) fn stuck(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool) -> Vec<crate::Stuck> {
    let ground = Ground { all, ores: &|_| true, crops: &|_| true, known };
    let can = ground.can();
    let name = |g: GoodId| all.goods[g].name.clone();
    let mut found: Vec<crate::Stuck> = Vec::new();
    for (id, _) in can.iter().filter(|(_, can)| !**can) {
        let ways = all.find.made_by[id].iter().map(|r| (&all.recipes[*r], ground.wants(&all.recipes[*r], &can)));
        let Some((way, lacks)) = ways.filter(|(r, _)| ground.open(r)).min_by_key(|(_, lacks)| lacks.len()) else { continue };
        let then = ground.can_given(Some(id));
        let frees = then.iter().filter(|(g, now)| **now && !can[*g] && *g != id).map(|(g, _)| name(g)).collect();
        found.push(crate::Stuck { good: name(id), way: way.name.clone(), lacks, frees });
    }
    found.sort_by(|a, b| b.frees.len().cmp(&a.frees.len()).then_with(|| a.good.cmp(&b.good)));
    found
}

/// The first year in which each good can be had and each build put up, if every idea came in
/// its own year. [`NEVER`] for what no idea brings.
pub(crate) struct Dawn {
    pub goods: Table<GoodId, i32>,
    pub builds: Table<BuildId, i32>,
}

pub(crate) const NEVER: i32 = i32::MAX;

/// Goes through history idea by idea. What could be had once can be had from then on, so each
/// year only adds to the one before.
pub(crate) fn dawn(all: &Catalogue, first_year: i32) -> Dawn {
    let mut years: BTreeSet<i32> = all.ideas.rows().iter().map(|i| i.year.max(first_year)).collect();
    years.insert(first_year);
    let mut dawn = Dawn { goods: Table::filled(all.goods.len(), NEVER), builds: Table::filled(all.builds.len(), NEVER) };
    let mut had = Had::nothing(all);
    for year in years {
        Ground { all, ores: &|_| true, crops: &|_| true, known: &|i| all.ideas[i].year <= year }.go_on(&mut had);
        for (good, _) in had.goods.iter().filter(|(_, had)| **had) {
            dawn.goods[good] = dawn.goods[good].min(year);
        }
        for (build, _) in had.builds.iter().filter(|(_, had)| **had) {
            dawn.builds[build] = dawn.builds[build].min(year);
        }
    }
    dawn
}

/// The same for whoever looks for faults: with each way of making something, and what that
/// waited for longest.
pub(crate) fn first_had(all: &Catalogue, first_year: i32) -> crate::FirstHad {
    let dawn = dawn(all, first_year);
    let current = current(all);
    let found = |year: i32| Some(year).filter(|y| *y != NEVER);
    let ways = all.recipes.rows().iter().map(|r| {
        let plant = r.plant.map_or(&[][..], |b| &all.builds[b].knows);
        let thought_of = r.knows.iter().chain(plant).map(|i| all.ideas[*i].year).fold(first_year, i32::max);
        let one_of = |asked: bool, among: &[GoodId]| if asked { among.iter().map(|g| dawn.goods[*g]).min().unwrap_or(NEVER) } else { first_year };
        let goes_in = r.takes.iter().chain(&r.wears).map(|(g, _)| dawn.goods[*g]);
        let had = goes_in
            .chain(r.plant.map(|b| dawn.builds[b]))
            .chain([one_of(r.heat_mj > 0.0, &r.fuels), one_of(r.electric_kwh > 0.0, &current)])
            .fold(thought_of, i32::max);
        // What was still lacking on the day before.
        let before = Ground { all, ores: &|_| true, crops: &|_| true, known: &|i| all.ideas[i].year < had.max(thought_of + 1) };
        let can: Table<GoodId, bool> = Table::from_vec(dawn.goods.rows().iter().map(|y| *y < had).collect());
        let waited_for = if had > thought_of { before.wants(r, &can) } else { Vec::new() };
        crate::Way { name: r.name.clone(), thought_of, had: found(had), waited_for }
    });
    let ways = ways.collect();
    crate::FirstHad { goods: all.goods.iter().map(|(g, good)| (good.name.clone(), good.common, found(dawn.goods[g]))).collect(), ways }
}

fn current(all: &Catalogue) -> Vec<GoodId> {
    all.goods.iter().filter(|(_, g)| g.is_current()).map(|(id, _)| id).collect()
}

/// What is lacking for all of several goods. None while nothing is known of one of them.
fn together(least: &Table<GoodId, Option<Roots>>, goods: impl Iterator<Item = GoodId>) -> Option<Roots> {
    let mut roots = Roots::new();
    for good in goods {
        roots.extend(least[good].as_ref()?);
    }
    Some(roots)
}

/// What is lacking for the easiest of several.
fn easiest(least: &Table<GoodId, Option<Roots>>, among: &[GoodId]) -> Option<Roots> {
    among.iter().filter_map(|g| least[*g].as_ref()).min_by_key(|r| r.len()).cloned()
}

/// Keeps the way that lacks fewest things, and beside it the next that lacks something
/// altogether different. True if the first got shorter.
fn offer(least: &mut Table<GoodId, Option<Roots>>, second: &mut Table<GoodId, Option<Roots>>, good: GoodId, roots: Roots) -> bool {
    let shorter = |than: &Option<Roots>| than.as_ref().is_none_or(|t| roots.len() < t.len());
    if shorter(&least[good]) {
        let before = least[good].replace(roots);
        if let (Some(before), Some(now)) = (before, &least[good])
            && before.is_disjoint(now)
        {
            second[good] = Some(before);
        }
        return true;
    }
    let apart = least[good].as_ref().is_some_and(|l| !l.is_empty() && l.is_disjoint(&roots));
    if apart && shorter(&second[good]) {
        second[good] = Some(roots);
    }
    false
}

/// Goods a region can never make although another that knows as much could, each with what it lacks.
pub(crate) fn never_made(all: &Catalogue, ores: &[OreId], crops: &[CropId], known: &dyn Fn(IdeaId) -> bool) -> Vec<(GoodId, Said)> {
    let (ores, crops): (BTreeSet<OreId>, BTreeSet<CropId>) = (ores.iter().copied().collect(), crops.iter().copied().collect());
    // An ore that no recipe digs here (salt from the sea) is never asked for.
    let here = Ground { all, ores: &|o| ores.contains(&o), crops: &|c| crops.contains(&c), known };
    let anywhere = Ground { all, ores: &|_| true, crops: &|_| true, known }.can();
    let reach = here.reach();
    all.goods
        .ids()
        .filter(|g| anywhere[*g] && !reach.can[*g])
        .map(|g| (g, said(all, g, &reach.lacks[g], &reach.or_lacks[g])))
        .collect()
}

/// "No cassiterite", "Neither pyrite nor sulphur", "Wants both tin and copper".
fn said(all: &Catalogue, good: GoodId, lacks: &Roots, or_lacks: &Roots) -> Said {
    let name = |root: &Root| match root {
        Root::Ore(o) => Arg::Ore(*o),
        // A crop has no name of its own among the things that can be said; what it gives has.
        Root::Crop(c) => Arg::Good(all.crops[*c].gives.first().map_or(good, |(g, _)| *g)),
        Root::Good(g) => Arg::Good(*g),
        Root::Fire(r) => Arg::Recipe(*r),
    };
    let first: Vec<Root> = lacks.iter().copied().collect();
    let other: Vec<Root> = or_lacks.iter().copied().collect();
    match (first.as_slice(), other.as_slice()) {
        ([one], [two]) => Said::new("matter.lacks.neither").with(name(one)).with(name(two)),
        ([Root::Ore(ore)], _) => Said::new("matter.lacks.ore").with(Arg::Ore(*ore)),
        ([Root::Crop(_)], _) => Said::new("matter.lacks.crop").with(name(&first[0])),
        ([Root::Good(itself)], _) if *itself == good => Said::new("matter.lacks.way"),
        ([Root::Fire(recipe)], _) => Said::new("matter.lacks.fire").with(Arg::Recipe(*recipe)),
        ([one], _) => Said::new("matter.lacks.good").with(name(one)),
        ([one, two], _) => Said::new("matter.lacks.both").with(name(one)).with(name(two)),
        ([one, two, rest @ ..], _) => Said::new("matter.lacks.several")
            .with(name(one))
            .with(name(two))
            .with(Arg::Number(rest.len() as f64, Unit::Count)),
        ([], _) => Said::new("matter.lacks.way"),
    }
}

/// The key of the thing at the bottom that is not there, for the report.
pub(crate) fn root_name(all: &Catalogue, root: &Root) -> String {
    match root {
        Root::Ore(o) => all.ores[*o].name.clone(),
        Root::Crop(c) => all.crops[*c].name.clone(),
        Root::Good(g) => all.goods[*g].name.clone(),
        Root::Fire(r) => format!("a fire for {}", all.recipes[*r].name),
    }
}

/// Ideas that can never be had, even in a land with everything in it, and what each waits
/// for: a good that only the idea itself would open, or an idea that never comes. The
/// earlier version of the game had nine such rings and did not know it (design page 20).
pub(crate) fn never_thought_of(all: &Catalogue, first_year: i32) -> Vec<(String, String)> {
    let mut had: Table<IdeaId, bool> = Table::from_vec(all.ideas.rows().iter().map(|i| i.year <= first_year).collect());
    let mut can;
    loop {
        can = Ground { all, ores: &|_| true, crops: &|_| true, known: &|i| had[i] }.can();
        let next: Vec<IdeaId> = all
            .ideas
            .iter()
            .filter(|(id, i)| {
                !had[*id] && i.after.iter().all(|a| had[*a]) && i.in_use.iter().all(|one_of| one_of.iter().any(|g| can[*g]))
            })
            .map(|(id, _)| id)
            .collect();
        if next.is_empty() {
            break;
        }
        next.into_iter().for_each(|id| had[id] = true);
    }
    all.ideas
        .iter()
        .filter(|(id, _)| !had[*id])
        .map(|(_, i)| {
            let mut waits: Vec<String> = i.after.iter().filter(|a| !had[**a]).map(|a| all.ideas[*a].name.clone()).collect();
            for one_of in i.in_use.iter().filter(|one_of| !one_of.iter().any(|g| can[*g])) {
                let names: Vec<&str> = one_of.iter().map(|g| all.goods[*g].name.as_str()).collect();
                waits.push(names.join(" or "));
            }
            (i.name.clone(), waits.join(", "))
        })
        .collect()
}

/// Goods that are made in one way only, those that most depends on first. What lies in the
/// ground at several depths is still one way, and so is an engine of several metals.
pub(crate) fn one_way(all: &Catalogue) -> Vec<String> {
    let mut found: Vec<(usize, String)> = Vec::new();
    for (id, good) in all.goods.iter() {
        let mut ways: BTreeSet<&str> = all.find.made_by[id].iter().map(|r| load::plain_name(&all.recipes[*r].name)).collect();
        ways.extend(all.crops.rows().iter().filter(|c| c.gives.iter().any(|(g, _)| *g == id)).map(|c| c.name.as_str()));
        ways.extend(
            all.herds
                .rows()
                .iter()
                .filter(|h| h.good == id || h.gives.iter().chain(&h.killed).any(|(g, _)| *g == id))
                .map(|h| h.name.as_str()),
        );
        if good.left_of.is_some() { ways.insert("what is worn out"); }
        if good.name == load::TIMBER {
            ways.extend(all.plants.rows().iter().filter(|p| p.timber_m3_ha > 0.0).map(|p| p.name.as_str()));
        }
        if ways.len() == 1 {
            let users: BTreeSet<&str> = all.find.used_by[id].iter().map(|r| load::plain_name(&all.recipes[*r].name)).collect();
            let goes_in = |b: &&facts::Build| b.parts.iter().flat_map(|p| &p.ways).flat_map(|w| &w.goods).any(|(g, _)| *g == id);
            let built = all.builds.rows().iter().filter(goes_in).count();
            found.push((users.len() + built, good.name.clone()));
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    found.into_iter().map(|(_, name)| name).collect()
}
