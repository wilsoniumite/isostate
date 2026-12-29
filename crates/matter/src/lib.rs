//! From the elements to the goods (design pages 6 and 7).
//!
//! Knows: physics. Elements, minerals, processes, materials and their properties,
//! the recipes written by hand, and gravity and air where they matter.
//! Does not know: prices, places, years, or who has heard of what.
//! Promises: one [`Catalogue`] in which every recipe has the same form, whatever
//! level it came from, what goes in comes out, and every good can be followed down
//! to ground and hours.
//!
//! All of it runs once, before a game begins.

mod burning;
mod carried;
mod closing;
mod inner;
mod keeping;
mod lacking;
mod leavings;
mod makeup;
mod nature;
mod property;
mod spine;
mod unwritten;

use base::*;
pub use facts::Here;
use facts::{Catalogue, Trouble, raw};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// What matter is and what can be done with it. Has a name, is kept by itself, and
/// is never changed once a planet was made on it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Physics {
    pub name: String,
    /// The physics this one was copied from. None for Earth's.
    pub from: Option<String>,
    pub facts: raw::File,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Worked {
    pub catalogue: Catalogue,
    pub report: Report,
}

/// What the working out found, for the page that shows it and for whoever adds facts.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Report {
    /// Goods that nothing can make here, and what each lacks.
    pub cannot: Vec<(String, String)>,
    /// Goods with a single way, or a single maker of something much depends on.
    pub one_way: Vec<String>,
    /// Goods known in 1750 that cannot be begun with land and hands alone.
    pub no_first_way: Vec<String>,
    /// Recipes whose weights in and out do not agree, and by how much.
    pub unbalanced: Vec<(String, f64)>,
    /// Recipes written by hand that give more of a metal than their ore holds: which, the sign of
    /// the metal, and how many times too much.
    pub from_nowhere: Vec<(String, String, f64)>,
    /// The same laid on the scales of every element that is watched: which recipe, which element, and tonnes
    /// too much for a tonne of what it makes.
    pub out_of_nothing: Vec<(String, String, f64)>,
    /// How many numbers carry each mark.
    pub marks: BTreeMap<Mark, usize>,
    /// How each level contributed: nature, property, hand.
    pub levels: [usize; 3],
    /// Entries that had to be left out, or lost a piece, and what they lack: whatever names a
    /// thing that nobody has written, and what cannot be made of anything here.
    pub left_out: Vec<(String, String)>,
    /// Ideas that no land could ever have, and what each waits for in vain.
    pub never_thought_of: Vec<(String, String)>,
}

/// Earth's own physics, from the facts the game carries inside itself.
pub fn earth() -> Result<Physics, Vec<Trouble>> {
    let facts = facts::load_from(&carried::texts())?;
    Ok(Physics { name: "Earth".to_string(), from: None, facts })
}

/// Elements to goods: applies the processes of nature to every stuff they suit, finds
/// every material that does what is asked, folds the steps that never leave a yard
/// into the next thing, and gives everything its id.
///
/// The facts may name things that nobody has written. What needs them is set aside here and
/// not in the [`Physics`], so that it stands again in a physics that has them.
pub fn work_out(physics: &Physics, here: &Here) -> Result<Worked, Vec<Trouble>> {
    let facts::Standing { file, set_aside } = spine::made_ready(&physics.facts);
    let file = &file;
    let hands = spine::hands::Hands::new(&file.trade, here.gravity);
    let troubles = cannot_begin(physics, here, &hands);
    if !troubles.is_empty() {
        return Err(troubles);
    }
    let (nature, mut property) = rayon::join(|| nature::grow(file, here), || property::grow(file, here));
    property.recipes.extend(keeping::grow(file));
    let mut joined = spine::join(file, here, &hands, nature, property);
    joined.notes.extend(set_aside);
    let stuffs = makeup::work_out(file, &joined.catalogue);
    for ore in &file.ore {
        let Some(id) = joined.catalogue.find.ore.get(&ore.key).copied() else { continue };
        let old = makeup::old_of(ore, joined.catalogue.ores[id].good, &stuffs, &joined.catalogue);
        joined.catalogue.ores[id].old = old;
    }
    joined.catalogue.stuffs = stuffs;
    let report = report(&physics.facts, &joined);
    Ok(Worked { catalogue: joined.catalogue, report })
}

/// How long each fresh food keeps by the rule, beside what stands in the facts; and how long it would if it were dead and lay open or shut, at each of so many degrees.
pub fn keeps(physics: &Physics, degrees: &[f64]) -> (Vec<Kept>, Vec<(String, Vec<[f64; 2]>)>) {
    let file = facts::standing(&physics.facts).file;
    (keeping::fresh(&file), keeping::by_warmth(&file, degrees))
}
pub use keeping::Kept;

/// The same physics as if every good that is named and that nobody has written lay about for
/// the taking, and which those are. For whoever looks for faults in the facts: with this, a
/// ring of things that need each other cannot be taken for a gap. No game is ever made of it.
pub fn as_if_written(physics: &Physics) -> (Physics, Vec<String>) {
    unwritten::supposed(physics)
}

/// A good that cannot be begun, though something makes it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stuck {
    pub good: String,
    /// Of its ways the one that lacks fewest things, and what those are.
    pub way: String,
    pub lacks: Vec<String>,
    /// All that could be begun as well if somebody handed over the first of it. The good with
    /// most of these stands at the head of its ring, and there it has to be broken.
    pub frees: Vec<String>,
}

/// Goods that cannot be begun with land and hands by whoever knows this much, those first on
/// which most of the others hang. It is asked by a command and not at every start: it takes
/// some seconds.
pub fn stuck(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool) -> Vec<Stuck> {
    lacking::stuck(all, known)
}

/// When things could first be had, if every idea came in its own year.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FirstHad {
    /// Each good, the year in which history had it common, and the first year in which it can
    /// be made. A good that comes later here than in history waits for something it never
    /// needed.
    pub goods: Vec<(String, Option<i32>, Option<i32>)>,
    pub ways: Vec<Way>,
}

/// One way of making something.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Way {
    pub name: String,
    /// The year of the last idea that it or its plant asks for.
    pub thought_of: i32,
    /// The first year in which everything that goes into it can be had.
    pub had: Option<i32>,
    /// What it still waited for in the year before that.
    pub waited_for: Vec<String>,
}

/// Goes through history idea by idea. Asked by a command and not at every start.
pub fn first_had(all: &Catalogue) -> FirstHad {
    lacking::first_had(all, calendar::FIRST_YEAR)
}

/// What would make every sum below come out as nonsense.
fn cannot_begin(physics: &Physics, here: &Here, hands: &spine::hands::Hands) -> Vec<Trouble> {
    let trouble = |entry: &str, what: String| Trouble { file: physics.name.clone(), entry: entry.to_string(), what };
    let mut troubles = Vec::new();
    if !(here.gravity.is_finite() && here.gravity > 0.0) {
        troubles.push(trouble("gravity", "has to be more than nothing".to_string()));
    }
    if !(here.air.is_finite() && here.air >= 0.0) {
        troubles.push(trouble("air", "cannot weigh less than nothing".to_string()));
    }
    for (sign, times) in &here.common {
        if !(times.is_finite() && *times >= 0.0) {
            troubles.push(trouble(sign, "cannot be less common than not at all".to_string()));
        }
    }
    for task in hands.undone() {
        troubles.push(trouble("trades", format!("nobody can do {task:?}, and its hours would be lost")));
    }
    troubles
}

/// `facts` as they were written: their numbers are counted whether or not they stand.
fn report(facts: &raw::File, joined: &spine::Joined) -> Report {
    let all = &joined.catalogue;
    let first_year = calendar::FIRST_YEAR;
    let old = |i: IdeaId| all.ideas[i].year <= first_year;

    let everything = lacking::Ground { all, ores: &|_| true, crops: &|_| true, known: &|_| true };
    let reach = everything.reach();
    let cannot = all
        .goods
        .iter()
        .filter(|(id, _)| !reach.can[*id])
        .map(|(id, good)| {
            let roots: Vec<String> = reach.lacks[id].iter().map(|root| lacking::root_name(all, root)).collect();
            let itself = roots.len() == 1 && roots[0] == good.name;
            let what = if itself && all.find.made_by[id].is_empty() {
                "nothing makes it".to_string()
            } else if itself {
                "every way to it needs it first".to_string()
            } else {
                roots.join(", ")
            };
            (good.name.clone(), what)
        })
        .collect();

    // Known on the first day: some way of making it asks for no later idea. If it cannot
    // be begun all the same, its ways lean on one another and none on bare hands.
    let begun = lacking::Ground { all, ores: &|_| true, crops: &|_| true, known: &old }.can();
    let known: BTreeSet<GoodId> = all
        .recipes
        .rows()
        .iter()
        .filter(|r| r.knows.iter().all(|i| old(*i)) && r.digs.is_none_or(|o| !all.ores[o].is_old()))
        .flat_map(|r| r.makes.iter().map(|(g, _)| *g))
        .collect();
    let no_first_way = known.into_iter().filter(|g| !begun[*g]).map(|g| all.goods[g].name.clone()).collect();

    Report {
        cannot,
        one_way: lacking::one_way(all),
        no_first_way,
        unbalanced: joined.unbalanced.clone(),
        from_nowhere: nature::metal_from_nowhere(facts),
        out_of_nothing: makeup::out_of_nothing(all).into_iter().map(|(r, e, x)| (r, e.to_string(), x)).collect(),
        marks: spine::weigh::marks(facts),
        levels: joined.levels,
        left_out: joined.notes.iter().cloned().collect(),
        never_thought_of: lacking::never_thought_of(all, first_year),
    }
}

/// What this part takes as given, for the page that shows all of it. These numbers are
/// used up while the catalogue is made, so a change to one asks for a new catalogue.
pub fn givens() -> Vec<&'static Given> {
    let mut all = facts::GIVENS.to_vec();
    all.extend(spine::number::givens());
    all.extend(burning::GIVENS);
    all.extend(closing::GIVENS);
    all.extend(keeping::GIVENS);
    all.extend(makeup::GIVENS);
    all
}

/// What one measure of each good leaves behind when it is worn out, as things are made with
/// what is known: scrap of a plough, rags of a shirt. The pan of 1750 is iron and leaves no
/// aluminium.
pub fn leavings(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool) -> Table<GoodId, Vec<(GoodId, f64)>> { leavings::work_out(all, known) }

/// What everything is made of by whoever knows only so much, for whoever weighs it: a cart of 1750 has no rubber on its wheels.
pub fn made_of(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool) -> facts::Stuffs { makeup::as_known(all, known) }

/// Hours to bring in a tonne of what is worn out, for whoever trades in it.
pub const PICKS_UP: f64 = closing::PICKS_UP;

/// What each good costs in hours of common work, by the cheapest way that `known`
/// allows, when nobody is near or far from anything. The chain is followed round
/// until it closes. None for what cannot be made. The first prices of a region start
/// here, and the encyclopedia shows them.
pub fn costs_in_hours(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms) -> Table<GoodId, Option<f64>> {
    closing::close(all, known, terms, &[]).goods
}

/// The same where what some goods fetch is known already, in hours: everything that is made of
/// them follows, and what comes beside them bears what is left. A cow gives milk, meat, hides
/// and dung, and her keep alone does not say which of them pays for it.
pub fn costs_beside(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms, set: &[(GoodId, f64)]) -> Table<GoodId, Option<f64>> {
    closing::close(all, known, terms, set).goods
}

/// The same where a hectare is let for each of these many hours in turn, and not for what `terms` say. For whoever
/// looks for the rent that belongs to a country: all but the ground is written out once for all of them.
pub fn costs_at_rents(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms, rents: &[f64], set: &[(GoodId, f64)]) -> Vec<Table<GoodId, Option<f64>>> {
    closing::close_at(all, known, terms, rents, set)
}

/// The same for every way of making something: the hours in one of its main product, that way.
/// None for a way that nobody knows, or that takes what cannot be had.
pub fn ways_in_hours(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms) -> Table<RecipeId, Option<f64>> {
    closing::close(all, known, terms, &[]).recipes
}

/// Hours of common work in putting up a build of size 1, everything in it followed back to land
/// and hands, by the cheapest known way of each part, or of one stuff wherever that will do. What
/// it costs to own is another question.
/// None for one that cannot be built with what is known.
pub fn builds_in_hours(all: &Catalogue, known: &dyn Fn(IdeaId) -> bool, terms: &Terms, builds: &[BuildId], of: Option<MaterialId>) -> Vec<Option<Raised>> {
    closing::raised(all, known, terms, builds, of)
}

/// What a build takes to put up, in hours of common work.
#[derive(Clone, Debug, Default)]
pub struct Raised {
    pub hours: f64,
    /// Of them the putting up itself.
    pub work: f64,
    /// Each part, what it is built of where a property asked for it, and its hours.
    pub parts: Vec<(String, Option<MaterialId>, f64)>,
}

/// What `costs_in_hours` has to be told about people and ground. By default, what holds
/// where nobody has said anything else (`givens`).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Terms {
    /// What a year of learning adds to an hour's pay, as a share.
    pub learning: f64,
    /// A year's waiting.
    pub patience: f64,
    /// Hours of work that a hectare's rent is worth.
    pub hectare_hours: f64,
    /// Hours that hands work in a year, and a machine beside them (`cost::YEAR_HOURS`).
    pub year_hours: f64,
}

/// Which goods a region can never make, given the ores under it and the crops that
/// grow on it, and the thing each one lacks. For the card of a region.
pub fn never_made(all: &Catalogue, ores: &[OreId], crops: &[CropId]) -> Vec<(GoodId, Said)> {
    lacking::never_made(all, ores, crops, &|_| true)
}

/// The same as long as no more is known than this. What a land goes without in 1750 is another
/// question than what it goes without for ever: a later way round is no help to the baker of
/// today.
pub fn not_made_yet(all: &Catalogue, ores: &[OreId], crops: &[CropId], known: &dyn Fn(IdeaId) -> bool) -> Vec<(GoodId, Said)> {
    lacking::never_made(all, ores, crops, known)
}

/// A small trial for the physics screen and for checking against real things: how is
/// this built here, of what, how much of it, and what does it cost in hours?
pub fn trial(all: &Catalogue, what: &Trial) -> Vec<TrialAnswer> {
    property::trial(all, what)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trial {
    pub does: facts::Does,
    /// The same names as [`raw::PropertyRecipe::size`]: "high_m", "span_m", "load_t".
    pub size: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrialAnswer {
    pub material: MaterialId,
    /// Tonnes of it. None when no amount would do.
    pub tonnes: Option<f64>,
    pub hours: f64,
    /// How thick, in metres, where it is thickest: for walls and plates.
    pub thick_m: f64,
}
