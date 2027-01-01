//! What a maker reckons with: what is known here, what things fetch and cost here, and what
//! one run comes to. Everything is added up by `cost`; this only asks it the right thing.

use crate::given::*;
use crate::{machine, taking};
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use base::*;
use board::{Board, LivesOn, Look, WareLine};
pub use cost::day_hours;
use cost::{RunAsk, RunCost};
use facts::{BuildKind, Catalogue, Recipe, Task, Travels, TurnsBy};
use market::Habit;

// ---------------------------------------------------------------- the board

/// A line of the board, or an empty one for a town that has none yet.
pub fn ware_line(board: &Board, town: TownId, ware: WareId) -> WareLine {
    if town.index() < board.wares.rows() && ware.index() < board.wares.columns() { board.wares[(town, ware)] } else { WareLine::default() }
}
pub fn good_line(look: &Look, town: TownId, good: GoodId) -> WareLine {
    ware_line(look.board, town, look.facts.find.good_ware[good])
}

/// A good in another town, as whoever lives on a business has heard of it here: the last market of which news has
/// come. The price may have changed since, and whoever builds a mill on it can lose by that. In his own town he sees
/// it for himself, and so does everybody who has gone to a place to found something there.
pub fn heard_line(look: &Look, here: TownId, town: TownId, good: GoodId) -> WareLine { look.board.ware_heard(here, LivesOn::Business, town, look.facts.find.good_ware[good]) }

/// The day up to which he has heard here of whatever was begun there.
pub fn heard_until(look: &Look, here: TownId, town: TownId) -> Day { look.board.knows_until(here, LivesOn::Business, town) }

/// What somebody expects a good to fetch here, in pounds. None where nobody sells it and
/// they have no cost of their own to go by.
pub fn expects(look: &Look, mind: &Habit, town: TownId, good: GoodId, own_cost: Option<f64>) -> Option<f64> {
    let w = good_line(look, town, good);
    mind.expects(&w.seen(), own_cost.map(Price::from_f64)).map(Price::to_f64).filter(|p| *p > 0.0)
}

/// What he reckons a good will cost in a year. What is to lie there is bought by that and not by what it costs these weeks: after a
/// cheap harvest or two it is cheap for whoever remembers the others ([`judging::Ahead`]).
pub fn expects_in_a_year(look: &Look, mind: &Habit, town: TownId, good: GoodId) -> Option<f64> {
    judging::Ahead::of(mind, &good_line(look, town, good).seen(), None).map(|a| a.in_years(look.givens, 1.0)).filter(|p| *p > 0.0)
}

/// Pounds that a measure of what lies there is worth to him if he keeps it ([`cost::if_kept`]). Whoever makes it goes by what the next one costs him, and never asks more than that by this;
/// of all else he sees only what it goes for. Nought where nobody can say.
pub fn if_kept(look: &Look, mind: &Habit, town: TownId, good: GoodId, own_cost: Option<f64>) -> f64 {
    let ahead = own_cost.map(|c| judging::Ahead { now: c, usual: c }).or_else(|| judging::Ahead::of(mind, &good_line(look, town, good).seen(), None));
    let kept = ahead.map_or(0.0, |a| cost::if_kept(look, town, good, a, mind.patience.max(0.0), cost::lies(look, town, good)));
    own_cost.map_or(kept, |c| kept.min(c))
}

/// What a good fetched here at the last market; where nobody sold any, what those would give who
/// went home without. For what is decided for one week.
fn fetched(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let w = good_line(look, town, good);
    w.price.map(Price::to_f64).or_else(|| w.would_pay()).filter(|p| *p > 0.0)
}

/// The trade that carries when nobody else is named.
pub fn hauler(look: &Look) -> Option<TradeId> {
    look.facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map(|(id, _)| id)
}

/// The weekday on which a ware meets its buyers in a town.
pub fn weekday(look: &Look, town: TownId, ware: WareId) -> u8 {
    if look.board.towns.get(town).is_none() { return look.day.of_week() as u8; }
    look.market_day(town, ware) as u8
}

// ---------------------------------------------------------------- what is known

pub fn known(look: &Look, town: TownId, ideas: &[IdeaId]) -> bool {
    ideas.is_empty() || (town.index() < look.board.known.rows() && ideas.iter().all(|i| look.board.knows(town, *i)))
}

/// How good a town is at a way of making: as good as it is at the least known of the
/// ideas in it. What everybody has always known is known well.
pub fn town_skill(look: &Look, town: TownId, recipe: RecipeId) -> f64 {
    let knows = &look.facts.recipes[recipe].knows;
    if town.index() >= look.board.known.rows() { return 1.0; }
    knows.iter().map(|i| look.board.known[(town, *i)].skill as f64).fold(1.0, f64::min)
}

/// May this way of making be used here at all? Not where the player has forbidden it, nor where a law
/// keeps for people the work that it does without them. A mill that stands already stops then.
pub fn may_run(look: &Look, town: TownId, recipe: RecipeId) -> bool {
    let r = &look.facts.recipes[recipe];
    !r.forbidden && cost::may_spare(look, town, &r.spares)
}

/// The plant a works here would need for a recipe. None where it is no work for a works:
/// not known, forbidden, done at a kitchen table, a farmer's, or the council's.
pub fn plant_for(look: &Look, town: TownId, recipe: RecipeId) -> Option<BuildId> {
    let r = &look.facts.recipes[recipe];
    let plant = plant_of(look, recipe)?;
    (may_run(look, town, recipe) && known(look, town, &r.knows) && known(look, town, &look.facts.builds[plant].knows)).then_some(plant)
}

/// The same, whether or not anybody has heard of it.
pub fn plant_of(look: &Look, recipe: RecipeId) -> Option<BuildId> { plant_in(look.facts, recipe) }

/// The rule itself: what is work for a works at all, by the facts alone.
pub fn plant_in(facts: &Catalogue, recipe: RecipeId) -> Option<BuildId> {
    let r = facts.recipes.get(recipe)?;
    if r.forbidden || r.at_home || r.makes.is_empty() || r.runs_a_year <= 0.0 || r.makes[0].1 <= 0.0 { return None; }
    let plant = r.plant?;
    // Farms are the land's, homes the towns', and schools, hospitals and waterworks the
    // councils'.
    let ours = matches!(
        facts.builds[plant].kind,
        BuildKind::Plant | BuildKind::Mine | BuildKind::Shop | BuildKind::Office | BuildKind::Water | BuildKind::Net
    );
    ours.then_some(plant)
}

/// Do two recipes make one thing in one plant, over the same fires and by the same trades? Then the one may be the other written out for another stuff, as with mines for several depths.
pub fn in_one_plant(a: &Recipe, b: &Recipe) -> bool { a.main() == b.main() && a.plant == b.plant && a.fuels == b.fuels && a.hours.iter().map(|h| h.trade).eq(b.hours.iter().map(|h| h.trade)) }

// ---------------------------------------------------------------- one run

/// The fires of a country in which people have long chosen: of each fuel that a recipe can be fired with, measures for one run, pounds for those, and
/// the part of all runs that burn it. Like ways of making, they are shared out by what they cost. One pays beside the pit and another
/// beside the wood, and the plan has one price for a town: with the cheapest for all of them, a hundredth part of a pound turned
/// every furnace of the country of 1950 from coal to stems and in the next round to gas, and the prices of all three ran after it.
pub fn fires(look: &Look, town: TownId, recipe: RecipeId, size: f64) -> Vec<(GoodId, f64, f64, f64)> {
    let fires = cost::fires(look, town, recipe, size);
    let least = fires.iter().map(|f| f.2).fold(f64::INFINITY, f64::min);
    let part = |pounds: f64| maths::pow(least / pounds.max(1e-12), look.given(&SHARPLY));
    let fires: Vec<_> = fires.into_iter().map(|(g, n, pounds)| (g, n, pounds, part(pounds))).filter(|f| f.3 >= look.given(&HARDLY)).collect();
    let all: f64 = fires.iter().map(|f| f.3).sum();
    fires.into_iter().map(|(g, n, pounds, part)| (g, n, pounds, part / all.max(1e-12))).collect()
}

/// What a run would take and cost here. With `only_run` for whoever has the plant already.
/// A plant burns the fuel its grate was built for. The parts are pounds for one measure of
/// the main product, as on every card; what falls off beside it and is sold pays for a part of
/// the goods.
#[allow(clippy::too_many_arguments)]
pub fn run_of(look: &Look, town: TownId, recipe: RecipeId, size: f64, runs_a_year: f64, skill: Option<f64>, fuel: Option<GoodId>, patience: f64, river_kw: f64, only_run: bool) -> Option<RunCost> {
    run_but(look, &[], town, recipe, size, runs_a_year, skill, fuel, patience, river_kw, only_run, &[], &[])
}

/// The same for whoever has not taken to some of the ideas that his town knows (`taking`).
#[allow(clippy::too_many_arguments)]
pub fn run_but(look: &Look, but: &[IdeaId], town: TownId, recipe: RecipeId, size: f64, runs_a_year: f64, skill: Option<f64>, fuel: Option<GoodId>, patience: f64, river_kw: f64, only_run: bool, has: &[(GoodId, f64)], lacks: &[GoodId]) -> Option<RunCost> {
    let ask = RunAsk { recipe, town, runs_a_year: runs_a_year.max(1e-6), size, skill, but, patience, river_kw, ground: None, only_run, has, lacks };
    let mut sum = match fuel {
        Some(fuel) => cost::run_burning(look, &ask, fuel)?,
        None => cost::run(look, &ask)?,
    };
    let out = look.facts.recipes[recipe].makes[0].1 as f32;
    let p = &mut sum.parts;
    p.goods -= sum.beside as f32;
    for part in [&mut p.goods, &mut p.fuel, &mut p.wages, &mut p.ground, &mut p.wear, &mut p.waiting, &mut p.carriage] { *part /= out; }
    sum.whole.is_finite().then_some(sum)
}

/// Of every pound for which a works at this spot sells something, the part that it keeps: whoever holds the ground above a pit has a share of all that is sold from it ([`crate::month`]), and where that is nobody's nobody has. Whoever founds, buys,
/// lights or keeps a pit takes it off what a run brings, and asks as much more for a measure.
pub fn keeps_of_a_pound(look: &Look, lode: Option<&Working>, at: Spot) -> f64 {
    lode.and_then(|l| look.land.beds.get(l.bed)).filter(|_| crate::commons::owner(look, at) != Party::Nobody).map_or(1.0, |bed| 1.0 - cost::royalty(look, bed.bed.ore))
}

/// Tonnes of a list of goods that go through a gate on wheels or on foot. What comes by a
/// pipe or a wire does not.
pub fn load_t(look: &Look, list: &[(GoodId, f64)]) -> f64 {
    let goods = &look.facts.goods;
    list.iter().filter(|x| !matches!(goods[x.0].travels, Travels::Never | Travels::Pipe | Travels::Wire | Travels::Signal)).map(|(g, a)| a * goods[*g].weight_t).sum()
}

/// Tonnes that come and go for one measure of the main product, before anybody knows with
/// what it will be heated, at a gate that stands here or there.
pub fn load_each(look: &Look, town: TownId, at: Spot, recipe: RecipeId) -> f64 {
    let r = &look.facts.recipes[recipe];
    load_by_town(look, town, at, &r.makes, &r.takes) / r.makes[0].1
}

/// Of what goes out of a gate and comes in, the tonnes that have to go by the market of the
/// town. All of it for a works in the town. One that stands among the villages has corn, wood
/// and wool from the barns round it, and sells to the villages as well as to the town, and
/// neither of these ever sees the market place (treaty 59).
pub fn load_by_town(look: &Look, town: TownId, at: Spot, goes: &[(GoodId, f64)], comes: &[(GoodId, f64)]) -> f64 {
    let Some(t) = look.board.towns.get(town).filter(|t| t.is_out(at)) else { return load_t(look, goes) + load_t(look, comes) };
    let facts = look.facts;
    let each = |list: &[(GoodId, f64)], by_town: &dyn Fn(GoodId) -> f64| list.iter().map(|(g, a)| load_t(look, &[(*g, *a)]) * by_town(*g)).sum::<f64>();
    // What nobody makes grows by itself, on somebody's land.
    let bought = each(comes, &|g| if facts.find.made_by[g].is_empty() { 0.0 } else { 1.0 });
    let sold = each(goes, &|g| t.sent_in(&facts.goods[g]));
    bought + sold
}

/// Two parts of one works as one: so much of a run is done by the second way, and the rest as
/// before.
fn joined(all: Option<(RunCost, Vec<Help>)>, one: (RunCost, Vec<Help>), part: f64) -> (RunCost, Vec<Help>) {
    let (mut sum, mut helps) = all.unwrap_or_default();
    let (new, more) = one;
    sum.whole += new.whole * part;
    sum.beside += new.beside * part;
    sum.each += new.each * part;
    let f = part as f32;
    for (a, b) in [
        (&mut sum.parts.goods, new.parts.goods),
        (&mut sum.parts.fuel, new.parts.fuel),
        (&mut sum.parts.wages, new.parts.wages),
        (&mut sum.parts.ground, new.parts.ground),
        (&mut sum.parts.wear, new.parts.wear),
        (&mut sum.parts.waiting, new.parts.waiting),
        (&mut sum.parts.carriage, new.parts.carriage),
    ] {
        *a += b * f;
    }
    for (g, much) in new.takes { put(&mut sum.takes, g, much * part); }
    for (t, hours) in new.hands { put(&mut sum.hands, t, hours * part); }
    sum.fuel = new.fuel.or(sum.fuel);
    sum.power = new.power.or(sum.power);
    for mut h in more {
        h.hours *= part;
        h.wear *= part;
        h.instead.1 *= part;
        h.saves *= part;
        h.by *= part;
        h.part *= part;
        for m in &mut h.minds { m.1 *= part; }
        for b in &mut h.burns { b.1 *= part; }
        match helps.iter_mut().find(|x| x.good == h.good && x.instead.0 == h.instead.0 && (x.must, x.lifts) == (h.must, h.lifts)) {
            Some(x) => {
                x.hours += h.hours;
                x.wear += h.wear;
                x.instead.1 += h.instead.1;
                x.saves += h.saves;
                x.by += h.by;
                x.part += h.part;
                for (t, n) in h.minds { put(&mut x.minds, t, n); }
                for (g, n) in h.burns { put(&mut x.burns, g, n); }
            }
            None => helps.push(h),
        }
    }
    (sum, helps)
}

/// Reckons a plant's run afresh, at today's prices, at the pace it has and with the machines
/// that are there.
pub fn reckon(line: &Line, w: &Workplace, look: &Look) -> Option<(RunSum, Option<GoodId>)> {
    let facts = look.facts;
    let out = line.out(facts);
    let could = line.full(facts);
    // A plant that does little has its overseers to pay all the same, but nobody would
    // reckon its bread dear on the one week it stood still. And one whose fire is out has no pace: whoever thinks of lighting or buying it reckons as he would with a new
    // one. At the least pace its crew was shared among three and a half times fewer runs than that, so an old power station looked too dear for anybody, for as long as it stood.
    let pace = if line.is_lit() { (line.wished.max(line.runs) * rate::WEEKS_IN_YEAR).clamp(could * 0.25, could.max(1e-6)) } else { (could * look.given(&USE)).max(1e-6) };
    // Small ones are each as large as they are, however many there are, and the one river
    // turns the wheels of all of them.
    let n = line.count.max(1) as f64;
    let kw = w.river.map_or(0.0, |r| r.1 as f64) / n;
    let has = line.engines(look);
    let stands = |g: GoodId| has.iter().any(|h| h.0 == g);
    // Something turns its wheels already, be it hands at a crank.
    let goes = !has.is_empty() || line.runs > 0.0;
    // All that turns a wheel and does not stand there, but for what is for sale here today if he `may_buy` some; and these in any case.
    let without = |these: &[GoodId], may_buy: bool| -> Vec<GoodId> {
        let sold = |g: GoodId| { let l = good_line(look, w.town, g); l.price.is_some() || l.next.is_some() };
        facts.goods.iter().filter(|(id, g)| g.turns.is_some() && (these.contains(id) || !stands(*id) && !(may_buy && sold(*id)))).map(|g| g.0).collect()
    };
    let mixed = |parts: Vec<(Vec<IdeaId>, f64)>| -> Option<(RunCost, Vec<Help>)> {
        let mut all: Option<(RunCost, Vec<Help>)> = None;
        for (but, part) in parts {
            let with = |lacks: &[GoodId]| run_but(look, &but, w.town, line.recipe, line.size / n, pace / n, Some(w.skill_of(line)), line.fuel, w.mind.patience, kw, true, &has, lacks);
            let best = with(&[])?;
            // What he would have to turn his wheels with is one thing and what stands there another. Until the better one has come he goes on as he did, with the old one or by hand; and
            // where nothing goes yet, and he has asked for it for some weeks in vain, with whatever somebody has for sale here: a horse, or hands at a crank.
            let turns = machine::engines(look, w.town, &best);
            let instead = turns.iter().find(|e| !stands(e.good)).and_then(|e| {
                let vain = w.shelf(e.good).is_some_and(|s| w.shelves[s].vain as f64 >= look.given(&ENGINE_IN_VAIN));
                if !goes && !vain { return None; }
                Some((with(&without(&[e.good], !goes))?, e))
            });
            let (sum, sought) = match instead {
                Some((sum, e)) => {
                    // Before its own wear, as with any other machine.
                    let saves = e.wear * e.price + (sum.whole - best.whole) / turns.iter().filter(|e| !stands(e.good)).count().max(1) as f64;
                    (sum, Some(Help { must: false, saves, ..e.clone() }))
                }
                None => (best, None),
            };
            let mut helps = machine::in_a_run(look, w.town, line.recipe, &sum, &but);
            helps.extend(machine::outfit(look, w.town, line.recipe, &sum));
            helps.extend(machine::worth_beside(machine::engines(look, w.town, &sum), &sum, &|these| with(&without(these, true))));
            helps.extend(sought);
            if part >= 1.0 - 1e-9 { return Some((sum, helps)); }
            all = Some(joined(all, (sum, helps), part));
        }
        all
    };
    // Whoever is half way with something new reckons both halves, and so far only what has come of
    // the new machines does any work.
    let meant = mixed(taking::parts(look, w, |t| t.share as f64))?;
    let come = |t: &taking::Took| t.share as f64 * machine::has_come(look, w.town, line, pace, &meant.1, t.idea);
    let waits = w.took.iter().any(|t| t.share > 0.0 && come(t) < t.share as f64);
    let (mut sum, helps, wanted) = if waits {
        let (sum, helps) = mixed(taking::parts(look, w, come))?;
        (sum, helps, Some(meant.1.clone()))
    } else {
        (meant.0, meant.1, None)
    };
    let mut helps = machine::as_it_stands(look, w.town, line, pace, out, &mut sum, helps);
    if let Some(wanted) = wanted { helps = machine::as_meant(look, w.town, line, pace, helps, wanted); }
    let mut hands = std::mem::take(&mut sum.hands);
    let mut gross = sum.whole + sum.beside;
    let mut parts = sum.parts;
    let mut each = sum.each;
    if w.road.tonne > 0.0
        && let Some(carter) = hauler(look)
    {
        // Whoever stands outside the town pays hands to bring the loads in and out. What one
        // plant under this roof hands to the next goes nowhere.
        let made = |g: GoodId| w.lines.iter().any(|l| l.is_lit() && of(&facts.recipes[l.recipe].makes, g) > 0.0);
        let used = |g: GoodId| w.shelf(g).is_some_and(|s| w.shelves[s].need > 0.0);
        let comes: Vec<(GoodId, f64)> = sum.takes.iter().filter(|t| !made(t.0)).copied().collect();
        let goes: Vec<(GoodId, f64)> = facts.recipes[line.recipe].makes.iter().filter(|m| !used(m.0)).copied().collect();
        let load = load_by_town(look, w.town, w.at, &goes, &comes);
        // The toll is paid by the load to whoever owns the way, and the horse to the farmer.
        put(&mut hands, carter, load * w.road.hours);
        let cart = load * (w.road.hours * cost::wage(look, w.town, carter) + w.road.hire + w.road.toll);
        gross += cart;
        each += cart / out;
        parts.carriage += (cart / out) as f32;
    }
    hands.retain(|h| h.1 > 0.0);
    let mut wages: f64 = hands.iter().map(|(t, h)| h * cost::wage(look, w.town, *t)).sum();
    // What a master does himself costs what an hour is worth to him, and if that is more than a wage he hires somebody.
    let mut own = 0.0;
    let hired = wages;
    if w.has_masters() {
        let worth = w.own_worth();
        let mut less = 0.0;
        let (kind, all) = w.jobs.iter().fold((0.0, 0.0), |s, j| (s.0 + j.hours * j.in_kind, s.1 + j.hours * j.wage));
        let in_kind = if all > 0.0 { kind / all } else { 0.0 };
        for (t, h) in &hands {
            let (wage, part) = (cost::wage(look, w.town, *t), w.own_part(*t));
            let his = worth.min(wage);
            // A boy costs what he eats, and so does a part of what a journeyman earns.
            let boys = w.post(*t).map(|p| &w.posts[p]).map_or(0.0, |p| if p.want > 1e-9 { (p.boys / p.want).min(1.0 - part) } else { 0.0 });
            let theirs = (w.keep / (w.boy_does * cost::WORK_DAYS).max(1e-9)).min(wage);
            own += h * (part * his + boys * theirs + (1.0 - part - boys) * wage * in_kind);
            less += h * (part * (wage - his) + boys * (wage - theirs));
        }
        (gross, wages, each) = (gross - less, wages - less, each - less / out);
        parts.wages -= (less / out) as f32;
    }
    let years = look.given(&HORIZON);
    let crew_costs = if hired > 0.0 { wages / hired } else { 1.0 };
    // The crew of the plant, at what its hours cost here: never more than all wages of a run.
    let crew = (cost::crew(look, w.town, line.build, line.size / n).0 * n * crew_costs).min(wages * pace);
    // What it asks for its goods goes by what they cost when the plant does what it was built for. By the pace of the day a works with few buyers
    // put its price up, for its crew stood about, and lost the rest of them.
    let usual = crew * (1.0 / pace.max(could * look.given(&USE)) - 1.0 / pace) / out;
    let of_plant = line.paid * (w.mind.patience + 1.0 / years) / (could * out * look.given(&USE)).max(1e-9);
    // A measure has to fetch what it costs and the landlord's share of its price besides. That goes by what is sold and not by the run, so it stands in no `gross`.
    let keeps = keeps_of_a_pound(look, w.lode.as_ref(), w.at);
    let full = (each + usual + of_plant) / keeps;
    parts.ground += (each / keeps - each) as f32;
    each /= keeps;
    let fuel = line.fuel.or(sum.fuel);
    let power = sum.power.unwrap_or_default();
    let at = sum.takes.iter().map(|(g, _)| (*g, cost::to_have(look, w.town, *g).unwrap_or(0.0))).collect();
    Some((RunSum { on: look.day, takes: sum.takes, at, hands, gross, own, each, full, wages, pace, crew, parts, power, helps }, fuel))
}

/// Pounds that one run brings in at the prices its owner expects in the long run, without what the landlord has of them. For the
/// decisions that are made once a year.
pub fn brings(line: &Line, w: &Workplace, look: &Look) -> f64 { comes_in(line, w, look, |good| expects(look, &w.mind, w.town, good, None)) }

/// The same at the prices of the last market, for what is made, bought and paid this week. A
/// run is reckoned at the prices of today, and what it brings in has to be seen with the
/// same eyes: when flour and bread have both doubled the baker is no worse off. What stands on his
/// shelf at a price of his own brings that price, for as long as people take it.
pub fn brings_now(line: &Line, w: &Workplace, look: &Look) -> f64 {
    let own = |good: GoodId| w.shelf(good).map(|s| &w.shelves[s]).filter(|s| s.made && s.tag.0 > 0 && look.day - s.last <= TAKEN_LATELY && !look.facts.find.raw[good]).map(|s| s.tag.to_f64());
    comes_in(line, w, look, |good| own(good).or_else(|| fetched(look, w.town, good)).or_else(|| expects(look, &w.mind, w.town, good, None)))
}

fn comes_in(line: &Line, w: &Workplace, look: &Look, price: impl Fn(GoodId) -> Option<f64>) -> f64 {
    let unsold = is_unsold(line, w, look);
    let all: f64 = look.facts.recipes[line.recipe]
        .makes
        .iter()
        .enumerate()
        .map(|(n, (good, amount))| {
            if n == 0 && unsold { return 0.0; }
            // A main product that nobody sells here yet is reckoned at its own cost; a
            // by-product that nobody buys is worth nothing.
            let own = (n == 0 && line.sum.full > 0.0).then_some(line.sum.full);
            amount * price(*good).or(own).unwrap_or(0.0)
        })
        .sum();
    all * keeps_of_a_pound(look, w.lode.as_ref(), w.at)
}

/// Has a running plant sold nothing of what it makes for half a year in which it had some for sale, though none of it is
/// used under this roof? Then it reckons with nothing, whatever the good should fetch.
pub fn is_unsold(line: &Line, w: &Workplace, look: &Look) -> bool {
    line.is_lit()
        && !w.is_half_done()
        && !machine::waits_for_all(line)
        && w.shelf(line.main(look.facts)).is_some_and(|s| {
            let shelf = &w.shelves[s];
            shelf.need <= 0.0 && look.day - shelf.last > SILENT_DAYS
        })
}

/// Is this something a run cannot go without ([`cost::needed`])? Whole things that the work is done with
/// stand apart, among the machines ([`crate::machine::kept`]).
pub fn needed(look: &Look, recipe: RecipeId, good: GoodId) -> bool { cost::needed(look.facts, recipe, good) }

/// Is this only fodder for whatever beast turns the windlass here? A day without hay does not
/// stop a pit: hands go to the crank (design page 10: "When only the current fails, its machines
/// stop and its hands go on with what hands can do").
pub fn is_feed(look: &Look, recipe: RecipeId, good: GoodId) -> bool {
    let r = &look.facts.recipes[recipe];
    r.power_kwh > 0.0
        && !r.fuels.contains(&good)
        && !r.takes.iter().any(|t| t.0 == good)
        && look.facts.goods.rows().iter().any(|g| g.turns.as_ref().is_some_and(|t| t.by == TurnsBy::Beast) && g.uses.iter().any(|u| u.0 == good))
}

/// Does this do nothing here but turn wheels and feed machines? Then a week without it does not stop
/// the works: "when only the current fails, its machines stop and its hands go on with what hands can
/// do" (design page 10). Not so where the work itself is done by current, as in a bath of aluminium or
/// a picture house, or where the same coal is under the kiln.
///
/// Nor for want of what only does the work of hands over a line, a clerk's program ([`cost::helps`]).
pub fn only_drives(look: &Look, recipe: RecipeId, good: GoodId) -> bool {
    if is_feed(look, recipe, good) || cost::helps(look.facts, recipe, good) { return true; }
    let (r, g) = (&look.facts.recipes[recipe], &look.facts.goods[good]);
    let current = g.travels == Travels::Wire;
    (current && r.electric_kwh <= 0.0 || !current && g.burns.is_some()) && !r.fuels.contains(&good) && !r.takes.iter().chain(&r.wears).any(|t| t.0 == good)
}

/// Hours that hands have to put into a run for a part of what a good should have driven: the turning of
/// the wheels, and the work of the machines that stand still.
pub fn by_hand(look: &Look, town: TownId, line: &Line, good: GoodId, share: f64) -> f64 {
    if cost::helps(look.facts, line.recipe, good) { return cost::stands_in_for(look, town, good, of(&line.sum.takes, good)) * share.clamp(0.0, 1.0); }
    let current = look.facts.goods[good].travels == Travels::Wire;
    let turns = is_feed(look, line.recipe, good) || match line.sum.power {
        board::Power::Wire => current,
        board::Power::Water | board::Power::Wind => false,
        _ => !current && look.facts.goods[good].burns.is_some(),
    };
    let crank = if turns { look.facts.recipes[line.recipe].power_kwh / look.given(&facts::HAND_KW) } else { 0.0 };
    let machines: f64 = line.sum.helps.iter().filter(|h| !h.must && of(&h.burns, good) > 0.0).map(|h| h.instead.1 * h.there).sum();
    (crank + machines) * share.clamp(0.0, 1.0)
}

/// How much of the pace is left when the same hands have so many hours more to do in each run.
pub fn slower(line: &Line, more: f64) -> f64 {
    let hours: f64 = line.sum.hands.iter().map(|h| h.1).sum();
    if hours + more > 0.0 { hours / (hours + more) } else { 1.0 }
}

/// What a buyer would give, as a list that falls ([`market::steps`]): so much at the usual
/// price, a part of it even at `most`, and more when it is cheap. Goods, hours of work and
/// coin are asked for by the same list. Where `most` is under the usual price the whole list
/// lies under it.
pub fn list(look: &Look, most: f64, usual: f64, amount: f64) -> [(Price, Amount); 4] {
    if most <= 0.0 || usual <= 0.0 || amount <= 0.0 { return [(Price(0), Amount::NONE); 4]; }
    let worth = usual.min(most / (1.0 + look.given(&HAGGLES).max(0.01)));
    // The first step of a list that bends by 1 stands so many times over the middle, and the
    // steps close up as it bends more.
    let first = market::steps(Price(ONE), Amount(ONE), 1.0)[0].0.to_f64().max(1.01);
    let bends = maths::ln(first) / maths::ln(most / worth);
    market::steps(Price::from_f64(worth), Amount::from_f64(amount), bends)
}
