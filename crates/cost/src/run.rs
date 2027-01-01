//! One run of a recipe by somebody in particular: their skill, their size, their river,
//! their patience.
//!
//! Every price asked by a maker and every founder's sum comes from here. An owner looks at
//! the whole run: what everything it makes brings in, against everything it takes (design
//! page 6). What falls off beside the main product counts at the price it has here. What
//! nobody wants counts nothing, until somebody finds a use for it.

use crate::bill::{Raised, crew_grows, ground_for, stands_on};
use crate::given::*;
use crate::hands::Crew;
use crate::packed::{Flat, NO_FIRE, Packed, Work};
use crate::power::{Wheels, fire, pumps, wheels};
use crate::sum::{Patience, Size, Sum};
use crate::town::{Reckon, Shelf, Town};
use crate::{RunAsk, RunCost};
use base::*;
use board::Look;
use facts::{Recipe, Task};

/// `built_for` is the fuel that a plant's grate was built for, where it stands already. `crew_apart` leaves out who minds the plant.
pub(crate) fn run(town: &Town, ask: &RunAsk, built_for: Option<GoodId>, crew_apart: bool) -> Option<RunCost> {
    let facts = town.facts();
    let packed = town.packed;
    let r = facts.recipes.get(ask.recipe)?;
    let flat = packed.recipes.get(ask.recipe.index())?;
    if r.forbidden || r.makes.is_empty() || !crate::may_spare(&town.look, town.id, &r.spares) {
        return None;
    }
    let ideas = flat.knows.of(&packed.ideas);
    let skill = match ask.skill {
        // Whoever says how well they do it knows how it is done, whatever the town knows.
        // Some are better at it than the recipe has it, and most are not.
        Some(skill) => limit::hold("cost: how good somebody is", skill, 0.0, BEST),
        None if town.knows(ideas) => town.skill(ideas),
        None => return None,
    };
    let practice = Practice::of(&town.look, skill);
    let size = Size::new(ask.size);
    let runs = if ask.runs_a_year > 0.0 {
        ask.runs_a_year
    } else if r.plant.is_some() {
        flat.runs * size.one * by_sky(town, ask.recipe)
    } else {
        flat.runs
    };
    let by = Reckon { makes: Some(r.main()), lacks: ask.lacks, has: ask.has, ..town.reckon_but(Patience::new(ask.patience), ask.but) };

    let mut sum = Sum::default();
    let mut takes: Vec<(GoodId, f64)> = Vec::with_capacity(r.takes.len() + r.wears.len() + 6);
    for (good, much) in &r.takes {
        let had = town.had(*good);
        if !had.can() {
            return None;
        }
        let much = much * practice.takes;
        sum.goods += much * (had.each - had.way);
        sum.carriage += much * had.way;
        takes.push((*good, much));
    }
    for (good, much) in &r.wears {
        let had = town.had(*good);
        if !had.can() {
            // Where nobody has a hammer to sell people make do, and ask for one. A thing costs what it costs all the same.
            if facts.is_kit(*good) { takes.push((*good, *much)); continue; }
            return None;
        }
        sum.wear += much * (had.each - had.way);
        sum.carriage += much * had.way;
        takes.push((*good, *much));
    }
    let mut fuel = None;
    if flat.heat_mj > 0.0 {
        let kept = built_for.and_then(|good| fire(town, &[*fuels(town, flat).iter().find(|f| f.0 == good)?]));
        let (good, each, way) = kept.or_else(|| laid(town, flat)).or_else(|| burnt(town, town, flat))?;
        let mj = flat.heat_mj * walls_lose(town, &size);
        sum.fuel += mj * (each - way);
        sum.carriage += mj * way;
        takes.push((good, mj / facts.goods[good].burns?.mj));
        fuel = Some(good);
    }
    if flat.current_kwh > 0.0 {
        let (good, each) = current(town, town)?;
        sum.fuel += flat.current_kwh * each / 1000.0;
        takes.push((good, flat.current_kwh / 1000.0));
    }

    // The hands, and what turns the wheels for them.
    let work = work(town, r, flat, &practice, &size, runs, crew_apart);
    let (mut crew, turned, pumps) = turned(&by, &work, flat, runs, ask.river_kw);
    sum += crew.cost;
    let mut power = None;
    let mut engines = Vec::new();
    if let Some(turned) = turned {
        let apart = if pumps.is_some() { flat.pumps } else { 0.0 };
        let kwh = flat.kwh - apart + crew.kwh;
        sum += turned.cost.times(flat.kwh - apart);
        turned.takes(&by, kwh, &mut crew.goods, &mut crew.hands, None, Some(&mut engines));
        power = Some(turned.by);
        if turned.waits > 1.0 {
            // Those who wait for the wind are paid for the calm.
            sum.wages += (crew.cost.wages + turned.cost.wages * (flat.kwh - apart)) * (turned.waits - 1.0);
            for h in &mut crew.hands { h.1 *= turned.waits; }
        }
    }
    if let Some(pumps) = pumps {
        sum += pumps.cost.times(flat.pumps);
        let turns = engines.len();
        pumps.takes(&by, flat.pumps, &mut crew.goods, &mut crew.hands, None, Some(&mut engines));
        engines[turns..].iter_mut().for_each(|e| e.lifts = true);
        if power.is_none() || flat.pumps > flat.kwh + crew.kwh - flat.pumps { power = Some(pumps.by); }
    }
    if r.plant.is_some_and(|b| is_dam(facts, ask.recipe, b)) { power = Some(board::Power::Water); }

    if ask.only_run {
        // The machines are there and their money is spent. What their work uses up is not.
        sum.waiting = 0.0;
    } else {
        let lies = r.days + if r.plant.is_some() { town.look.given(&LIES) } else { 0.0 };
        sum.waiting += sum.paid() * by.patience.rate * lies / rate::YEAR;
        if let Some(plant) = r.plant {
            let build = &facts.builds[plant];
            let own;
            let raised = if by.patience.rate == town.waiting.rate {
                town.raised(plant)?
            } else {
                own = town.raised_by(plant, &by.patience)?;
                &own
            };
            let (wear, waiting) = plant_a_year(raised, &by, &size, build.months);
            sum.wear += wear / runs;
            sum.waiting += waiting / runs;
            let [floor, yard] = stands_on(build, &size);
            sum.ground += ask.ground.map_or((floor + yard) * town.rent(ground_for(build.kind)), |g| g.0) / runs;
        } else {
            sum.ground += ask.ground.unwrap_or_default().0 / runs;
        }
    }

    let beside: f64 = r.makes[1..].iter().map(|(good, much)| much * town.fetches(*good)).sum();
    let whole = sum.total() - beside;
    let (main, much) = r.makes[0];
    crew.goods.append(&mut takes);
    crew.put_in_order();
    whole.is_finite().then(|| RunCost {
        whole,
        parts: sum.parts(),
        beside,
        // Where everything else pays for the run, the main product still has to be carried
        // off.
        each: (whole / much).max(town.least(main)),
        takes: std::mem::take(&mut crew.goods),
        hands: std::mem::take(&mut crew.hands),
        fuel,
        power,
        engines,
    })
}

/// Beyond this nobody is better, however gifted: twice as much in an hour as the recipe has it.
const BEST: f64 = 1.75;

/// How well somebody does a thing: beginners take longer and spoil more. So a way that was
/// only just heard of costs more at first than it will, and gets cheaper by being done.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Practice {
    pub hours: f64,
    pub takes: f64,
}

impl Practice {
    pub fn of(look: &Look, skill: f64) -> Practice {
        if skill == 1.0 {
            return Practice { hours: 1.0, takes: 1.0 };
        }
        let lacks = 1.0 - skill.max(0.0);
        Practice {
            hours: maths::pow(look.given(&NOVICE).max(1.0), lacks),
            // However good somebody is, a loaf still takes its flour.
            takes: 1.0 + look.given(&SPOILT) * lacks.max(0.0),
        }
    }
}

/// The fuels that serve a recipe, with the megajoules in a measure.
fn fuels<'t>(town: &Town<'t>, flat: &Flat) -> &'t [(GoodId, f64)] {
    let packed = town.packed;
    if flat.fire == NO_FIRE { &[] } else { packed.fires[flat.fire as usize].of(&packed.pairs) }
}

/// The cheapest fuel of those that serve a recipe, by the megajoule, and the way it came.
pub(crate) fn burnt<S: Shelf>(town: &Town, shelf: &S, flat: &Flat) -> Option<(GoodId, f64, f64)> {
    fire(shelf, fuels(town, flat))
}

/// The same of those that can be had here: whoever lays a fire, or a new grate, goes by that. Where nobody has any of them he goes
/// by what they would cost.
fn laid(town: &Town, flat: &Flat) -> Option<(GoodId, f64, f64)> {
    let there: Vec<(GoodId, f64)> = fuels(town, flat).iter().copied().filter(|f| town.can_burn(f.0)).collect();
    fire(town, &there)
}

/// Every fuel that a run of a recipe could be fired with and that has a price here: measures of it for a run, and pounds for those.
pub(crate) fn fires(town: &Town, recipe: RecipeId, size: f64) -> Vec<(GoodId, f64, f64)> {
    let Some(flat) = town.packed.recipes.get(recipe.index()).filter(|f| f.heat_mj > 0.0) else { return Vec::new() };
    let heat = flat.heat_mj * walls_lose(town, &Size::new(size));
    fuels(town, flat).iter().filter_map(|(good, mj)| {
        let had = town.had(*good);
        had.can().then(|| (*good, heat / mj, heat / mj * had.each))
    }).collect()
}

/// What only a wire can give, by the megawatt hour. Whoever wants it for more than wheels
/// may make it themselves, so it need not be sold here.
pub(crate) fn current<S: Shelf>(town: &Town, shelf: &S) -> Option<(GoodId, f64)> {
    let all = town.packed.current.iter().map(|g| (*g, shelf.had(*g).each));
    all.reduce(|best, one| if one.1 < best.1 { one } else { best }).filter(|c| c.1.is_finite())
}

/// Heat beside that of a furnace of size 1. What goes into the stuff is the same for each
/// tonne; what goes through the walls is shared by all that is in it.
fn walls_lose(town: &Town, size: &Size) -> f64 {
    let walls = town.look.given(&THROUGH_WALLS).clamp(0.0, 1.0);
    1.0 - walls + walls / size.edge
}

/// A plant for a year: wear and waiting.
fn plant_a_year(raised: &Raised, by: &Reckon, size: &Size, months: f64) -> (f64, f64) {
    raised.a_year(size, &by.patience, months * size.edge)
}

/// The hours of a run: those of the recipe, those who mind the plant whatever it makes,
/// those who mind the hands, and those who write it all down. Where the crew is hired apart its own hours are not among them.
fn work(town: &Town, r: &Recipe, flat: &Flat, practice: &Practice, size: &Size, runs: f64, crew_apart: bool) -> Vec<(u32, f64)> {
    let packed = town.packed;
    let mut work: Vec<(u32, f64)> = Vec::with_capacity(r.hours.len() + 5);
    let mut add = |kind: u32, hours: f64| {
        let office = if packed.kinds[kind as usize].task == Task::Clerking { town.sheet.office } else { 1.0 };
        work.push((kind, hours * office));
    };
    let mut hours = 0.0;
    for w in flat.work.of(&packed.work) {
        add(w.kind, w.hours * practice.hours);
        hours += w.hours * practice.hours;
    }
    let Some(plant) = r.plant else { return work };
    let build = &town.facts().builds[plant];
    let grows = crew_grows(build.kind, size);
    let crew = packed.builds[plant.index()].crew.of(&packed.work);
    for w in crew {
        if !crew_apart { add(w.kind, w.hours * grows / runs); }
        hours += w.hours * grows / runs;
    }
    let year = town.year;
    let hands = hours * runs / year;
    let [judging, clerking] = office(town, hands, flat.moves_t * practice.takes * runs, has_office(packed, crew, grows));
    if let Some(manager) = packed.usual[Task::Judging as usize] {
        add(packed.general(manager, Task::Judging), judging / runs);
    }
    if let Some(clerk) = packed.usual[Task::Clerking as usize] {
        add(packed.general(clerk, Task::Clerking), clerking / runs);
    }
    work
}

/// Hours a year of overseeing and of clerking for so many hands and so many tonnes in and
/// out.
///
/// One overseer minds a dozen, and somebody minds a dozen overseers. Whoever works alone
/// minds themselves. So overseers are few in a workshop and close to one in eleven in a
/// great works: the one thing here that makes being large dear.
///
/// `has` is what the plant's own crew does of both, as some entries say. Nobody is paid
/// twice for that.
pub(crate) fn office(town: &Town, hands: f64, moves_t: f64, has: [f64; 2]) -> [f64; 2] {
    let look = &town.look;
    let span = look.given(&SPAN).max(1.5);
    let overseers = (hands - 1.0).max(0.0) / (span - 1.0);
    let lots = moves_t / look.given(&LOAD_T).max(1e-3);
    let clerking = lots * look.given(&LOT) + (hands - 1.0).max(0.0) * look.given(&PAYROLL);
    [(overseers * town.year - has[0]).max(0.0), (clerking - has[1]).max(0.0)]
}

/// Hours a year of overseeing and of clerking in the crew of a plant.
pub(crate) fn has_office(packed: &Packed, crew: &[Work], grows: f64) -> [f64; 2] {
    let of = |task: Task| crew.iter().filter(|w| packed.kinds[w.kind as usize].task == task).map(|w| w.hours).sum::<f64>() * grows;
    [of(Task::Judging), of(Task::Clerking)]
}

/// Is this current out of falling water behind a wall? Its turbines stand in the bill of the plant, and whoever has one asks nobody for something to
/// turn it with. As long as it was reckoned like a mill, every kilowatt hour of a river was charged with waterwheels of eight kilowatts and
/// those who mind them, 125 of them and six hours of work for a megawatt hour, or it was cheaper to turn the turbines with a diesel engine.
pub fn is_dam(all: &facts::Catalogue, recipe: RecipeId, build: BuildId) -> bool {
    all.builds[build].kind == facts::BuildKind::Water && all.goods[all.recipes[recipe].main()].is_current()
}

/// The hands of a run with whatever turns their machines, and what lifts the water apart from that, where another engine
/// does it for less. How much power there is to pay
/// for depends on the machines, and which machines pay depends on what power costs. It is
/// asked with an engine that is never idle first; if that would mostly stand still, once
/// more with what it would really cost.
fn turned(by: &Reckon, work: &[(u32, f64)], flat: &Flat, runs: f64, river_kw: f64) -> (Crew, Option<Wheels>, Option<Wheels>) {
    let kwh = flat.kwh;
    // Whether they would wait for the wind goes by what those are paid who stand there. Before anybody knows what machines help them it is the pay of all of it.
    let by_hand: f64 = work.iter().map(|(kind, hours)| by.town.wage(by.town.packed.kinds[*kind as usize].trade) * hours).sum();
    let first = if kwh > 0.0 { wheels(by, kwh * runs, river_kw, by_hand / kwh) } else { wheels(by, f64::INFINITY, river_kw, f64::INFINITY) };
    let crew = Crew::set(by, work, runs, first.as_ref());
    let all = kwh + crew.kwh;
    if all <= 0.0 {
        return (crew, None, None);
    }
    let pay = |kwh: f64| crew.cost.wages / kwh.max(1e-9);
    let (one, pumps) = if flat.pumps <= 0.0 {
        (if crew.kwh <= 0.0 { first } else { wheels(by, all * runs, river_kw, pay(all)) }, None)
    } else {
        // The water comes in whether or not there is wind, and a pit that waits for it drowns. So one engine does all of it at any hour, or one lifts the water
        // and another does the rest, for which those who hew may wait.
        let rest = (all - flat.pumps).max(0.0);
        let river = |part: f64| river_kw * part / all;
        let one = wheels(by, all * runs, river_kw, f64::INFINITY);
        let lifts = [pumps(by, flat.pumps * runs), wheels(by, flat.pumps * runs, river(flat.pumps), f64::INFINITY)];
        let lifts = lifts.into_iter().flatten().reduce(|a, b| if b.again(0.0) < a.again(0.0) { b } else { a });
        let apart = if rest > 1e-9 * all { wheels(by, rest * runs, river(rest), pay(rest)) } else { None };
        let two = lifts.map_or(f64::INFINITY, |p| p.again(0.0) * flat.pumps + apart.map_or(0.0, |w| w.again(pay(rest)) * rest));
        if one.is_some_and(|w| w.again(0.0) * all <= two) { (one, None) } else { (apart, lifts) }
    };
    let crew = if crew.kwh > 0.0 { Crew::set(by, work, runs, one.as_ref()) } else { crew };
    if kwh + crew.kwh > 0.0 { (crew, one, pumps) } else { (crew, None, None) }
}

/// What the sky over the middle of a town does for a way of making.
pub(crate) fn by_sky(town: &Town, recipe: RecipeId) -> f64 {
    if town.facts().recipes[recipe].sky.is_none() { return 1.0; }
    town.look.board.towns.get(town.id).map_or(1.0, |t| crate::by_sky(&town.look, t.middle, recipe)).max(1e-3)
}

/// Gone by the next morning: an hour's service, a kilowatt hour.
pub fn fleeting(good: &facts::Good) -> bool { good.spoils_a_day > 0.5 }

/// Is this something a run cannot go without? What only wears out can be put off for a while
/// ([`PUT_OFF`]): an old saw still cuts, and an old net still fishes. And what only helps by the hour is done
/// by hands where there is none ([`helps`]).
pub fn needed(all: &facts::Catalogue, recipe: RecipeId, good: GoodId) -> bool {
    let (r, g) = (&all.recipes[recipe], &all.goods[good]);
    !helps(all, recipe, good) && (g.burns.is_some() || fleeting(g) || r.fuels.contains(&good) || r.takes.iter().any(|t| t.0 == good))
}

/// How much of a day's work gets done by whoever has put off new ones of this for longer than the old ones hold ([`PUT_OFF`]).
pub fn blunt(look: &Look, good: GoodId) -> f64 { look.given(if look.facts.is_kit(good) { &MAKES_DO } else { &BLUNT }) }

/// Does this do nothing in a run but the work of hands, by the hour and over a line: programs that somebody rents, a model,
/// a clerk in another town? The recipe itself asks for none of it. Whoever gets none writes his letters himself, as he
/// did the year before. In a country of 2020 power stations and data halls had stood still for want of a clerk's program.
pub fn helps(all: &facts::Catalogue, recipe: RecipeId, good: GoodId) -> bool {
    let (r, g) = (&all.recipes[recipe], &all.goods[good]);
    fleeting(g) && !g.is_current() && !r.fuels.contains(&good) && !r.takes.iter().chain(&r.wears).any(|t| t.0 == good) && all.helpers.iter().any(|h| h.good == good)
}

/// Hours of hands that so many measures of such a thing stand in for in a town, less those who mind it.
pub(crate) fn stands_in_for(town: &Town, good: GoodId, much: f64) -> f64 {
    let helpers = town.facts().helpers.iter().zip(&town.sheet.does);
    let known = helpers.filter(|(h, does)| h.good == good && **does > 0.0 && h.life_hours > 0.0);
    let Some((h, does)) = known.max_by(|a, b| a.0.share.total_cmp(&b.0.share)) else { return 0.0 };
    let minding: f64 = h.minding.iter().map(|m| m.hours).sum();
    much * h.life_hours / (1.0 + h.upkeep_share) * (does - minding).max(0.0)
}
