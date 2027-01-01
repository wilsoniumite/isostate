//! Taking up a new way (design page 13; `comparison/reading/ideas.md`).
//!
//! That a town knows a thing means that somebody there does. Each works comes to it in its own
//! time: once a year, on the day of its large decisions, it goes over the ways it does not
//! use and gives each a thought with a likelihood that follows from what it would gain and from how
//! many round about use it already (`cost::pace`). What would not pay it at its size it leaves
//! alone, and asks again next year. A machine that stands idle half the day does not pay a small
//! shop, so large works have it before small ones and nobody had to say so.
//!
//! To have taken to a way is not yet to use it. A new plant waits until a run in the old one costs
//! more than everything in the new (`year`), and a machine until it is paid for and has come
//! (`machine`). Whoever has many of a kind puts up a few first. Small shops that are counted
//! together take to it one after another.
//!
//! What is taken up is a *way*: a recipe with its plant, or a kind of machine. It goes by the
//! newest of the ideas in it (`cost::newest`).

use crate::Works;
use crate::given::*;
use crate::machine;
use crate::memory::*;
use crate::sums::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use base::*;
use board::{Look, SIZE_HANDS, UseLine, Users, WhyNot, size_of};
use cost::{Gain, newest};
use facts::Helper;
use serde::{Deserialize, Serialize};

/// Where a works stands with one new way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Took {
    pub idea: IdeaId,
    /// Of its shops, or of what it does itself, the share that is meant to go by it.
    pub share: f32,
    pub since: Day,
    /// How many times over it paid when it was last reckoned, and why it is not used, if it is not.
    pub pays: f32,
    pub why: WhyNot,
}

impl Workplace {
    /// Which share of its work is meant to go by a way that asks for these ideas.
    pub fn takes_to(&self, look: &Look, ideas: &[IdeaId]) -> f64 {
        let Some(idea) = newest(look.facts, ideas) else { return 1.0 };
        self.took.iter().find(|t| t.idea == idea).map_or(0.0, |t| t.share as f64)
    }
    /// From today it goes by a way: it was built for it, or somebody put it there.
    pub fn takes_up(&mut self, look: &Look, idea: IdeaId, share: f64) {
        let t = Took { idea, share: share as f32, since: look.day, pays: 1.0, why: WhyNot::Waits };
        match self.took.iter_mut().find(|t| t.idea == idea) {
            Some(old) if old.share as f64 >= share => {}
            Some(old) => *old = t,
            None => self.took.push(t),
        }
    }
}

/// All ideas in a way of making: its own and those of its plant.
pub fn ideas_of(look: &Look, recipe: RecipeId, build: Option<BuildId>) -> Vec<IdeaId> {
    let r = &look.facts.recipes[recipe];
    let plant = build.or(r.plant).map_or(&[][..], |b| &look.facts.builds[b].knows);
    let mut out = r.knows.clone();
    out.extend(plant.iter().filter(|i| !r.knows.contains(i)));
    out
}

/// Machines that could do some of the hands' work in a recipe.
fn helpers_for<'a>(look: &'a Look, recipe: RecipeId) -> impl Iterator<Item = (usize, &'a Helper)> + 'a {
    let new = |h: &&Helper| !h.knows.is_empty() && h.does_hours > 0.0 && h.life_hours > 0.0;
    look.facts.helpers.iter().enumerate().filter(move |(_, h)| new(h) && machine::work_of(look, recipe, h).is_some())
}

/// Ideas of machines that the town knows and somebody has not taken to: his sums go without them.
fn left_out(look: &Look, town: TownId, taken: impl Fn(IdeaId) -> bool) -> Vec<IdeaId> {
    let mut out: Vec<IdeaId> = look.facts.helpers.iter().filter(|h| known(look, town, &h.knows)).filter_map(|h| newest(look.facts, &h.knows)).filter(|i| !taken(*i)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// What a works does without, though the town knows of it.
pub fn does_without(look: &Look, w: &Workplace) -> Vec<IdeaId> { left_out(look, w.town, |i| w.took.iter().any(|t| t.idea == i && t.share > 0.0)) }

// ---------------------------------------------------------------- old and new under one roof

/// The sums of a works that is half way: which ideas each part of it goes without, and how large
/// a part that is. Whoever has taken to one thing first has taken to the rest first as well.
/// `share` says how far it is with each idea, as meant or as far as the machines have come.
pub fn parts(look: &Look, w: &Workplace, share: impl Fn(&Took) -> f64) -> Vec<(Vec<IdeaId>, f64)> {
    let without = does_without(look, w);
    let known_here = |t: &&Took| look.facts.helpers.iter().any(|h| newest(look.facts, &h.knows) == Some(t.idea) && known(look, w.town, &h.knows));
    let mut half: Vec<(IdeaId, f64)> = w.took.iter().filter(|t| t.share > 0.0).filter(known_here).map(|t| (t.idea, share(t).clamp(0.0, 1.0))).filter(|t| t.1 < 1.0).collect();
    half.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut out = Vec::with_capacity(half.len() + 1);
    let mut before = 1.0;
    for n in 0..=half.len() {
        let next = half.get(n).map_or(0.0, |h| h.1);
        if before - next > 1e-6 {
            // This part has the first `n` of them, and goes without the rest.
            let mut but = without.clone();
            but.extend(half[n..].iter().map(|h| h.0));
            out.push((but, before - next));
        }
        before = next;
    }
    out
}

// ---------------------------------------------------------------- once a year

/// Goes over everything new that could change how a works makes what it makes, and gives some of it
/// a thought. Changes nothing yet. Beside it stand the machines that would pay it and that it has
/// not got, with what one would be worth.
pub fn think(all: &Works, look: &Look, id: WorksId) -> (Vec<Took>, Vec<(GoodId, f64, f64)>) {
    let w = &all.works[id];
    // Where no fire is lit nobody thinks of anything new, and nothing is forgotten.
    if w.is_cold() || w.town.index() >= look.board.known.rows() { return (w.took.clone(), Vec::new()); }
    let mut out: Vec<Took> = Vec::new();
    let mut would_have = Vec::new();
    let owns = all.firms[w.firm].worth.max(w.standing() + w.free(look)).max(1.0);
    for (idea, by) in concerns(look, w) {
        let was = w.took.iter().find(|t| t.idea == idea).copied().unwrap_or(Took { idea, share: 0.0, since: look.day, pays: 0.0, why: WhyNot::NotThought });
        let Would { gain, why, machines, kinds } = would(look, w, idea, &by, owns);
        if gain.pays >= 1.0 {
            // So many times over it pays, so much dearer it could be.
            for (good, many, price) in kinds { board::add_would_have(&mut would_have, good, many * (1.0 - was.share as f64), price * gain.pays); }
        }
        let mut now = Took { pays: gain.pays as f32, why, ..was };
        // Whoever has it goes on with it. What would no longer pay is not bought anew (`machine`),
        // and nobody has to be told so.
        if gain.pays >= 1.0 && was.share < 1.0 {
            let pace = cost::pace(look, Some(w.town), &look.facts.ideas[idea].branch, gain);
            let seen = look.board.known[(w.town, idea)].seen as f64;
            now.share = further(look, w, was.share as f64, cost::takes_to_it(look.givens, pace, seen, 1.0), idea, machines) as f32;
        } else if gain.pays < 1.0 && was.share < 1.0 && !w.small {
            // The few that it tried were not worth it.
            now.share = 0.0;
        }
        if now.share > was.share { now.since = look.day; }
        out.push(now);
    }
    // A plant that stands cold beside others has its machines in it and is lit with them. What only it had taken to was forgotten here once: its looms stood idle while hands wove, and were sold for old iron a year later.
    let cold = |t: &&Took| t.share > 0.0 && w.lines.iter().filter(|l| !l.is_lit()).any(|l| helpers_for(look, l.recipe).any(|(_, h)| newest(look.facts, &h.knows) == Some(t.idea)));
    let kept: Vec<Took> = w.took.iter().filter(|t| !out.iter().any(|o| o.idea == t.idea)).filter(cold).copied().collect();
    out.extend(kept);
    out.sort_by_key(|t| t.idea);
    (out, would_have)
}

/// How far a works is with a way after another year in which it takes to it with this likelihood.
fn further(look: &Look, w: &Workplace, share: f64, likely: f64, idea: IdeaId, machines: f64) -> f64 {
    let luck = look.luck(w.key, "takes to a new way").who(look.facts.ideas[idea].key);
    let shops = shops_in(w);
    if shops > 1 {
        // Each of the small ones thinks for himself.
        let have = (share * shops as f64).round() as u64;
        let more = luck.how_many((shops as u64).saturating_sub(have), likely);
        return ((have + more) as f64 / shops as f64).min(1.0);
    }
    if share > 0.0 { return 1.0; }
    if !luck.happens(likely) { return 0.0; }
    first_try(look, machines)
}

/// Whoever is to have many of a machine puts up a few first.
fn first_try(look: &Look, machines: f64) -> f64 { if machines > 1.0 { look.given(&TRIES_FIRST) } else { 1.0 } }

/// How many think for themselves in it.
fn shops_in(w: &Workplace) -> u32 { if w.small { w.lines.iter().filter(|l| l.is_lit()).map(|l| l.count).sum::<u32>().max(1) } else { 1 } }

/// By which ways an idea would change what a works does.
pub struct By {
    pub recipes: Vec<(RecipeId, BuildId)>,
    pub helpers: Vec<usize>,
}

/// What a works would have of an idea, what stands in the way, and how many new machines a plant
/// of it would want: those of each kind that all its plants would have, and what one costs.
struct Would { gain: Gain, why: WhyNot, machines: f64, kinds: Vec<(GoodId, f64, f64)> }

/// Every new way that somebody in the town knows and this works could go by.
fn concerns(look: &Look, w: &Workplace) -> Vec<(IdeaId, By)> {
    let facts = look.facts;
    let mut out: Vec<(IdeaId, By)> = Vec::new();
    let mut enter = |idea: IdeaId, recipe: Option<(RecipeId, BuildId)>, helper: Option<usize>| {
        let n = out.iter().position(|o| o.0 == idea).unwrap_or_else(|| {
            out.push((idea, By { recipes: Vec::new(), helpers: Vec::new() }));
            out.len() - 1
        });
        let by = &mut out[n].1;
        if let Some(r) = recipe.filter(|r| !by.recipes.contains(r)) { by.recipes.push(r); }
        if let Some(h) = helper.filter(|h| !by.helpers.contains(h)) { by.helpers.push(h); }
    };
    for (recipe, build) in ways_here(look, w) {
        if let Some(idea) = newest(facts, &ideas_of(look, recipe, Some(build))) { enter(idea, Some((recipe, build)), None); }
    }
    for l in w.lines.iter().filter(|l| l.is_lit()) {
        for (n, h) in helpers_for(look, l.recipe) {
            if known(look, w.town, &h.knows)
                && let Some(idea) = newest(facts, &h.knows)
            {
                enter(idea, None, Some(n));
            }
        }
    }
    out.sort_by_key(|o| o.0);
    out
}

/// The ways of making its good that are known in its town, whether it has taken to them or not.
pub fn ways_here(look: &Look, w: &Workplace) -> Vec<(RecipeId, BuildId)> {
    let facts = look.facts;
    match &w.lode {
        Some(lode) => crate::mine::ways_to_dig(look, w.town, lode),
        None => facts.find.made_by[w.good].iter().filter(|r| facts.recipes[**r].digs.is_none() && facts.recipes[**r].main() == w.good).filter_map(|r| plant_for(look, w.town, *r).map(|b| (*r, b))).collect(),
    }
}

fn would(look: &Look, w: &Workplace, idea: IdeaId, by: &By, owns: f64) -> Would {
    let none = |why: WhyNot| Would { gain: Gain { pays: 0.0, weighs: 0.0 }, why, machines: 0.0, kinds: Vec::new() };
    // Beside the old way, where some of the small ones go by the new one already.
    let is_it = |l: &&Line| by.recipes.iter().any(|r| r.0 == l.recipe);
    let main = w.lines.iter().filter(|l| l.is_lit() && l.main(look.facts) == w.good).max_by(|a, b| is_it(b).cmp(&is_it(a)).then(a.runs.total_cmp(&b.runs)));
    let Some(line) = main.or_else(|| w.lines.iter().find(|l| l.is_lit())) else { return none(WhyNot::NotThought) };
    let at = |skill: Option<f64>| {
        let plants = by.recipes.iter().filter_map(|(r, b)| of_a_plant(look, w, line, *r, *b, skill, owns));
        let best = plants.max_by(|a, b| a.0.pays.total_cmp(&b.0.pays)).map(|(g, at_once)| (g, at_once, 1.0, Vec::new()));
        let helps = (!by.helpers.is_empty()).then(|| of_machines(look, w, line, idea, by, skill, owns)).flatten().map(|(g, many, kinds)| (g, true, many, kinds));
        best.into_iter().chain(helps).max_by(|a, b| a.0.pays.total_cmp(&b.0.pays))
    };
    // Everything that brings the idea in may be barred by law.
    let barred = |h: &usize| {
        let h = &look.facts.helpers[*h];
        machine::work_of(look, line.recipe, h).is_some_and(|(trade, _)| cost::kept(look, w.town, trade, h.task))
    };
    if by.recipes.is_empty() && !by.helpers.is_empty() && by.helpers.iter().all(barred) { return none(WhyNot::Law); }
    match at(None) {
        Some((gain, at_once, machines, kinds)) if gain.pays >= 1.0 => {
            let taken = w.took.iter().any(|t| t.idea == idea && t.share > 0.0);
            Would { gain, machines, kinds, why: if !at_once { WhyNot::OldStands } else if taken { WhyNot::Waits } else { WhyNot::NotThought } }
        }
        // It may be the hands that are lacking and not the gain.
        poor => {
            let good_at_it = at(Some(1.0)).is_some_and(|g| g.0.pays >= 1.0);
            let why = if good_at_it { WhyNot::Unskilled } else { WhyNot::TooDear };
            poor.map_or(none(why), |(gain, _, machines, kinds)| Would { gain, why, machines, kinds })
        }
    }
}

/// Of a plant for another way of making the same: what it would bring once the old one is due,
/// and whether it would do so today.
fn of_a_plant(look: &Look, w: &Workplace, line: &Line, recipe: RecipeId, build: BuildId, skill: Option<f64>, owns: f64) -> Option<(Gain, bool)> {
    let facts = look.facts;
    if recipe == line.recipe { return Some((Gain { pays: 1.0, weighs: 0.0 }, true)); }
    let r = &facts.recipes[recipe];
    let b = &facts.builds[build];
    let n = line.count.max(1) as f64;
    let a_year = line.wished.max(line.runs).max(line.most(facts) * 0.25) * rate::WEEKS_IN_YEAR * line.out(facts) / n;
    let size = (a_year / (r.runs_a_year * r.makes[0].1 * look.given(&USE)).max(1e-9)).clamp(b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
    let kw = w.river.map_or(0.0, |r| r.1 as f64) / n;
    let runs = a_year / r.makes[0].1;
    // What a works does without in the old plant it need not do without in a new one.
    let whole = run_of(look, w.town, recipe, size, runs, skill, None, w.mind.patience, kw, false)?;
    let run = run_of(look, w.town, recipe, size, runs, skill, None, w.mind.patience, kw, true)?;
    let laid_out = whole.each - run.each;
    let weighs = cost::build_by(look, w.town, build, size, w.mind.patience)?.coin * n / owns;
    // The landlord has the same from the one as from the other.
    let [full, each] = [line.sum.full, line.sum.each].map(|x| x * keeps_of_a_pound(look, w.lode.as_ref(), w.at));
    let gain = Gain::of(look.givens, full, whole.each, laid_out, weighs);
    Some((gain, whole.each < each || line.left() < 0.1))
}

/// Of machines beside the hands in the plant that stands: a run with them against a run without,
/// for as many whole ones as the plant would want.
fn of_machines(look: &Look, w: &Workplace, line: &Line, idea: IdeaId, by: &By, skill: Option<f64>, owns: f64) -> Option<(Gain, f64, Vec<(GoodId, f64, f64)>)> {
    let facts = look.facts;
    let out = line.out(facts);
    let n = line.count.max(1) as f64;
    let a_year = line.wished.max(line.runs).max(line.most(facts) * 0.25) * rate::WEEKS_IN_YEAR;
    // Where hands are not good at it yet a machine does less in an hour. How it would be if
    // they were is asked of the machine alone.
    if let Some(skill) = skill {
        let work = |h: &usize| machine::work_of(look, line.recipe, &facts.helpers[*h]).map_or(0.0, |x| hours_in(look, line.recipe, &facts.helpers[*h]).min(x.1) * a_year / n);
        return by.helpers.iter().filter_map(|h| cost::machine_pays(look, w.town, *h, skill, work(h))).max_by(f64::total_cmp).map(|pays| (Gain { pays, weighs: 0.0 }, 1.0, Vec::new()));
    }
    let without: Vec<IdeaId> = does_without(look, w).into_iter().chain([idea]).collect();
    let with: Vec<IdeaId> = without.iter().copied().filter(|i| *i != idea).collect();
    let kw = w.river.map_or(0.0, |r| r.1 as f64) / n;
    let has = line.engines(look);
    let one = |but: &[IdeaId]| run_but(look, but, w.town, line.recipe, line.size / n, a_year / n, Some(w.skill_of(line)), line.fuel, w.mind.patience, kw, true, &has, &[]);
    let (old, new) = (one(&without)?, one(&with)?);
    let (olds, helps) = (machine::in_a_run(look, w.town, line.recipe, &old, &without), machine::in_a_run(look, w.town, line.recipe, &new, &with));
    // With what turns them, where nothing does yet: a loom that goes by itself wants an engine beside it.
    let (olds, helps) = (with_engines(look, w.town, &old, &has, olds), with_engines(look, w.town, &new, &has, helps));
    // Where hands, or what stands there, do it for less the machine is of no use to him.
    if new.each >= old.each * (1.0 - 1e-6) { return Some((Gain { pays: 0.0, weighs: 0.0 }, 0.0, Vec::new())); }
    // Those that stand there already, or would be bought anyway, are no reason for or against.
    let more = |h: &&Help| !olds.iter().any(|o| o.good == h.good) || facts.goods[h.good].lasts_years <= 0.0;
    let mut laid_out = 0.0;
    let (mut price, mut machines, mut first) = (0.0, 0.0, 0.0);
    let mut kinds = Vec::new();
    for h in helps.iter().filter(more) {
        let many = machine::many(look, w.town, h.hours * a_year / n);
        let years = (1.0 / (h.wear * a_year / n / many).max(1e-9)).min(look.given(&HORIZON));
        // Its own wear stands in the run already.
        machines += many;
        kinds.push((h.good, many * n, h.price));
        // They come one by one, and the first of them is what it takes to try.
        first += h.price;
        price += many * h.price;
        laid_out += many * h.price * w.mind.patience;
        laid_out += many * h.price / years;
    }
    // Waiting for the coin is no part of a run in a plant that stands.
    let waits = price * w.mind.patience / (a_year / n * out).max(1e-9);
    Some((Gain::of(look.givens, old.each, new.each + waits, laid_out / (a_year / n * out).max(1e-9), first * n / owns), machines, kinds))
}

/// The machines of a run, and beside them the engines that would have to be bought for it.
fn with_engines(look: &Look, town: TownId, run: &cost::RunCost, has: &[(GoodId, f64)], mut helps: Vec<Help>) -> Vec<Help> {
    helps.extend(machine::engines(look, town, run).into_iter().filter(|e| has.iter().all(|h| h.0 != e.good)));
    helps
}

/// Hours in a run of the kind of work that a machine takes.
fn hours_in(look: &Look, recipe: RecipeId, h: &Helper) -> f64 {
    look.facts.recipes[recipe].hours.iter().filter(|x| x.task == h.task).map(|x| x.hours).sum()
}

// ---------------------------------------------------------------- the first in a town

impl Works {
    /// Somebody in a town has heard of something, or thought of it. It is most likely one who
    /// would have work for it, in a large works sooner than in a small one; and he does it if it
    /// pays him. The rest come to it by themselves or by looking over his wall.
    pub(crate) fn first_hears(&mut self, look: &Look, town: TownId, idea: IdeaId) {
        if town.index() >= look.board.known.rows() { return; }
        let here: Vec<WorksId> = self.works_in(town).iter().copied().filter(|id| self.works[*id].stands() && !self.works[*id].is_cold() && !self.works[*id].is_shut()).collect();
        let mut could: Vec<(WorksId, By)> = Vec::new();
        for id in here {
            if let Some((_, by)) = concerns(look, &self.works[id]).into_iter().find(|c| c.0 == idea) { could.push((id, by)); }
        }
        let weights: Vec<f64> = could.iter().map(|c| maths::sqrt(self.works[c.0].hours().max(1.0))).collect();
        let Some(k) = look.luck(look.facts.ideas[idea].key, "who hears of it first").nth(town.0 as i64).pick(&weights) else { return };
        let (id, by) = could.swap_remove(k);
        let w = &self.works[id];
        let owns = self.firms[w.firm].worth.max(w.standing() + w.free(look)).max(1.0);
        let it = would(look, w, idea, &by, owns);
        if it.gain.pays < 1.0 { return; }
        let share = if w.small { 1.0 / shops_in(w) as f64 } else { first_try(look, it.machines) };
        self.works[id].takes_up(look, idea, share);
    }

    /// Who goes by what in a town, for the board: each works enters every idea in the ways that it
    /// uses or could use.
    pub(crate) fn who_uses(&self, look: &Look, town: TownId) -> Vec<UseLine> {
        let facts = look.facts;
        let mut out: Vec<UseLine> = Vec::new();
        for id in self.works_in(town) {
            let w = &self.works[*id];
            if !w.stands() || w.is_cold() || w.is_shut() { continue; }
            let many = if w.small { w.lines.iter().filter(|l| l.is_lit()).map(|l| l.count).sum::<u32>().max(1) as f64 } else { 1.0 };
            let hands = (w.hours() / day_hours(look, town)).max(0.0);
            if hands <= 0.0 { continue; }
            let size = size_of(hands / many, SIZE_HANDS);
            let made: f64 = w.lines.iter().filter(|l| l.is_lit() && l.main(facts) == w.good).map(|l| l.runs * l.out(facts)).sum();
            // Each idea once for each works, by whichever of its ways goes furthest.
            let mut each: Vec<(IdeaId, f64, WhyNot)> = Vec::new();
            let mut enter = |ideas: &[IdeaId], share: &dyn Fn(IdeaId) -> f64, why: WhyNot| {
                for i in ideas {
                    let share = share(*i);
                    match each.iter_mut().find(|e| e.0 == *i) {
                        Some(e) if share > e.1 => (e.1, e.2) = (share, why),
                        Some(_) => {}
                        None => each.push((*i, share, why)),
                    }
                }
            };
            for (idea, by) in concerns(look, w) {
                let took = w.took.iter().find(|t| t.idea == idea);
                let (meant, why) = took.map_or((0.0, WhyNot::NotThought), |t| (t.share as f64, t.why));
                // Of what it makes, the part that is made by any way that has the idea in it.
                let made_by = |i: IdeaId| {
                    let by_it: f64 = w.lines.iter().filter(|l| l.is_lit() && l.main(facts) == w.good && ideas_of(look, l.recipe, Some(l.build)).contains(&i)).map(|l| l.runs * l.out(facts)).sum();
                    if made > 0.0 { by_it / made } else { 0.0 }
                };
                for (r, b) in &by.recipes { enter(&ideas_of(look, *r, Some(*b)), &made_by, why); }
                for h in &by.helpers {
                    let h = &facts.helpers[*h];
                    // Machines that a newer kind has taken the place of are not missed.
                    let there = w.lines.iter().filter(|l| l.is_lit()).filter_map(|l| l.sum.helps.iter().find(|x| x.good == h.good)).map(|x| x.there).fold(0.0, f64::max);
                    // Of the part that is meant to go by it, as much as has come.
                    enter(&h.knows, &|_| meant * there.min(1.0), why);
                }
            }
            for (idea, share, why) in each {
                let n = out.iter().position(|l| l.idea == idea).unwrap_or_else(|| {
                    out.push(UseLine::new(idea, Users::Works));
                    out.len() - 1
                });
                out[n].enter(size, many, hands, share, why);
            }
        }
        out
    }
}

// ---------------------------------------------------------------- the first day

/// Of all who could go by a way when the old country is laid out, the share that does in a town. It has
/// been on its way there since somebody first had all that it takes, sooner where it saves much (`old` and `new`
/// are pounds for a measure by the best plain way and by this one). Everybody, where there is no
/// other way.
pub fn gone_over(look: &Look, town: TownId, ideas: &[IdeaId], old: Option<f64>, new: f64) -> f64 {
    let (Some(old), Some(idea)) = (old, newest(look.facts, ideas)) else { return 1.0 };
    let Some(years) = cost::all_had_for(look, ideas, town) else { return 0.0 };
    // What has to be bought first is in both already.
    let gain = Gain::of(look.givens, old, new, 0.0, 0.0);
    cost::share_after(look.givens, cost::pace(look, Some(town), &look.facts.ideas[idea].branch, gain), years)
}

/// Of some shops of the old country that are counted together, or of a works by itself, the share that
/// has taken to a kind of machine by the first day, when all that it takes has been known there for so many `years`.
pub fn at_first(look: &Look, town: TownId, who: Key, shops: u32, idea: IdeaId, years: f64) -> f64 {
    let i = &look.facts.ideas[idea];
    let share = cost::share_after(look.givens, cost::usual_pace(look, Some(town), &i.branch), years);
    let n = shops.max(1) as f64;
    let luck = look.chance.who(who).why("has a machine on the first day").who(i.key).unit();
    ((share * n + luck).floor() / n).min(1.0)
}

// ---------------------------------------------------------------- founders

/// What a founder has not given a thought, of all that is new in his town. He has no plant that
/// holds him back, so he has had all the time since it was first known to think of it; and he
/// founds with what he has seen and heard of. Nobody is asked about a way without which the
/// thing cannot be made at all: whoever thinks of a telephone thinks of the exchange.
pub fn not_thought_of(look: &Look, town: TownId, luck: Chance) -> Vec<IdeaId> {
    if town.index() >= look.board.known.rows() { return Vec::new(); }
    look.facts.ideas.ids().filter(|i| look.board.knows(town, *i) && !cost::has_thought_of(look, town, *i, luck)).collect()
}

/// Of ways that differ only in what they do without, the one that is fed for least in a town. Whoever
/// knows of a way knows what does in the place of a thing that is not to be had, and does not take that
/// for eight ways.
pub fn one_of_each(look: &Look, town: TownId, ways: &mut Vec<(RecipeId, BuildId)>) {
    let facts = look.facts;
    if !ways.iter().any(|w| facts.recipes[w.0].name.contains("+without_")) { return; }
    let feeds = |id: RecipeId| -> f64 {
        let r = &facts.recipes[id];
        let goods: f64 = r.takes.iter().chain(&r.wears).map(|(g, n)| cost::to_have(look, town, *g).map_or(if facts.is_kit(*g) { 0.0 } else { f64::INFINITY }, |p| p * n)).sum();
        goods + r.hours.iter().map(|h| h.hours * cost::wage(look, town, h.trade)).sum::<f64>()
    };
    let mut best: std::collections::BTreeMap<String, (f64, RecipeId)> = std::collections::BTreeMap::new();
    for (id, _) in ways.iter() {
        let costs = feeds(*id);
        let one = best.entry(facts::load::kind_name(&facts.recipes[*id].name)).or_insert((costs, *id));
        if costs < one.0 { *one = (costs, *id); }
    }
    ways.retain(|w| best.values().any(|b| b.1 == w.0));
}

/// Of some ways to make a good, those that somebody has in mind who has not thought of some ideas.
/// Where nobody could make it otherwise, every one of them.
pub fn in_mind(look: &Look, town: TownId, ways: &mut Vec<(RecipeId, BuildId)>, unheard: &[IdeaId]) {
    one_of_each(look, town, ways);
    if unheard.is_empty() { return; }
    let new = |w: &(RecipeId, BuildId)| newest(look.facts, &ideas_of(look, w.0, Some(w.1))).is_some_and(|i| unheard.contains(&i));
    let hands = |w: &(RecipeId, BuildId)| look.facts.find.made_by[look.facts.recipes[w.0].main()].iter().any(|r| look.facts.recipes[*r].at_home && look.facts.recipes[*r].knows.is_empty());
    if ways.iter().any(|w| !new(w)) || ways.first().is_some_and(hands) { ways.retain(|w| !new(w)); }
}
