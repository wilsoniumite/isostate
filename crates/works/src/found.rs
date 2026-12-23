//! Somebody in a town looks about for something to found.
//!
//! They see a few goods that sell well over what they cost, know a few ways of making them
//! and a few places, and choose among those. They differ in what catches their eye, in how
//! patient they are and in what they have saved; so of ten who look on ten days no two do
//! the same sum. Now and then one of them looks at something that nobody makes yet.

use crate::Works;
use crate::demand::*;
use crate::given::*;
use crate::mine;
use crate::prospect::*;
use crate::sums::*;
use base::*;
use board::{LivesOn, Look};
use market::Habit;
use rayon::prelude::*;

/// Whose coin it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose { Group(GroupId), Firm(FirmId) }

/// Somebody who looks about today.
#[derive(Clone, Copy, Debug)]
pub struct Founder {
    pub town: TownId,
    pub whose: Whose,
    pub key: Key,
}

/// What somebody has decided on, and the next best that they weighed beside it.
pub struct Found {
    pub founder: Founder,
    pub mind: Habit,
    pub best: Prospect,
    pub next: Option<Prospect>,
}

/// How the mind of somebody works, drawn once: the habits, and the patience apart from them.
pub fn mind(look: &Look, who: Key) -> Habit {
    let luck = look.chance.who(who);
    let mut habit = Habit::draw(look.givens, luck.why("how a maker reckons"), look.given(&WAITING), look.given(&HABIT_SPREAD));
    habit.patience = luck.why("patience").around(look.given(&WAITING), look.given(&PATIENCE_SPREAD));
    habit
}

/// Everybody who looks about today: in every town as many as its people make likely, the
/// thrifty and the rich more often; and firms with coin to spare, each on a day of its own.
pub fn who_looks(all: &Works, look: &Look) -> Vec<Founder> {
    let mut out = Vec::new();
    let rate = look.given(&LOOKS) / 1000.0 / base::calendar::DAYS_IN_YEAR as f64;
    let mut living: Vec<Vec<(GroupId, f64)>> = Vec::new();
    for (town, line) in look.board.towns_alive() {
        let luck = look.luck(line.key, "somebody looks about");
        // Those on the land look about as well as those in the streets.
        let many = luck.how_many((line.people + line.country) as u64 + 1, rate);
        if many == 0 { continue; }
        if living.is_empty() {
            // Only on days on which somebody needs it: who has what, town by town.
            living.resize(look.board.towns.len(), Vec::new());
            for (id, g) in look.board.groups.iter() {
                if g.gone.is_none() && g.town.index() < living.len() { living[g.town.index()].push((id, saved(look, id))); }
            }
        }
        let here = &living[town.index()];
        // One with nothing saved founds nothing, however good the thought.
        let weights: Vec<f64> = here.iter().map(|(id, coin)| maths::sqrt(coin.max(0.0)) * eager(look, &look.board.groups[*id])).collect();
        for n in 0..many {
            if let Some(k) = luck.nth(n as i64).pick(&weights) {
                let group = here[k].0;
                let key = look.board.groups[group].key.and(look.day.0 as i64 as u64).and(n);
                out.push(Founder { town, whose: Whose::Group(group), key });
            }
        }
    }
    let firms: Vec<Founder> = all
        .firms
        .rows()
        .par_iter()
        .enumerate()
        .filter(|(_, f)| f.gone.is_none() && look.turn(f.key, 365, "looks about") && f.free(look) > f.saving)
        .map(|(n, f)| Founder { town: f.home, whose: Whose::Firm(FirmId(n as u32)), key: f.key.and(look.day.0 as i64 as u64) })
        .collect();
    out.extend(firms);
    out
}

/// Whoever lives on a business sees more openings than somebody who has land or a pension, and so
/// does whoever has studied how things are made. Nobody founds anything while he studies.
fn eager(look: &Look, g: &board::GroupLine) -> f64 {
    let studied = g.trade.and_then(|t| look.facts.trades.get(t)).is_some_and(|t| t.study_years > 0.0);
    match g.lives_on {
        LivesOn::Business => 3.0,
        LivesOn::Office if studied => look.given(&STUDIED_SEES),
        LivesOn::Shopwork | LivesOn::Property | LivesOn::Office => 1.0,
        LivesOn::Land | LivesOn::Savings => 0.5,
        LivesOn::Study => 0.0,
    }
}

/// Pounds that a group has beyond some months of what it lives on.
pub fn saved(look: &Look, group: GroupId) -> f64 {
    let g = &look.board.groups[group];
    let heads = (g.women + g.men + g.children) as f64;
    let month = g.income.iter().map(|x| x.max(0.0) as f64).sum::<f64>() * heads / 12.0;
    (g.coin.to_f64() - month * look.given(&KEEPS_MONTHS)).max(0.0)
}

/// What a founder supposes could be put up at the very most: a firm its own coin, and anybody
/// else what the town would put in. Whether it does is for the town to say when it is asked.
pub fn could_raise(look: &Look, founder: &Founder, all: &Works) -> f64 {
    match founder.whose {
        Whose::Firm(id) => all.firms[id].free(look),
        Whose::Group(_) => town_puts_in(look, founder.town),
    }
}

/// Pounds that a town would put into one thing that earned without end. Everybody in it hears
/// the call, so everybody counts who has something saved.
pub fn town_puts_in(look: &Look, town: TownId) -> f64 {
    let here = look.board.groups.iter().filter(|(_, g)| g.town == town && g.gone.is_none());
    here.map(|(id, _)| saved(look, id)).sum::<f64>() * look.given(&VENTURE)
}

/// How much of that comes in for a plan that earns so much a year. People weigh what a thing
/// earns against what they ask for waiting: for little more than that they put in next to
/// nothing, and for twice as much half of what they would at most. A founder who forgot it
/// would lay out lists that nobody fills, and the next one the same list again.
pub fn joins(look: &Look, back: f64) -> f64 { (1.0 - look.given(&WAITING) / back.max(1e-9)).clamp(0.0, 1.0) }

/// One founder's day: what catches the eye, a few ways and places for each, the sum for the
/// likeliest, and the best of them if it pays.
pub fn look_about(all: &Works, look: &Look, founder: Founder) -> Option<Found> {
    let mind = mind(look, founder.key);
    let luck = look.chance.who(founder.key).why("looks about");
    let asks = matches!(founder.whose, Whose::Group(_));
    let eye = Eye { all, look, mind, coin: could_raise(look, &founder, all), asks, luck, but: None };
    if eye.coin < 1.0 { return None; }
    let home = Place::town(look, founder.town)?;
    let knows: Vec<GoodId> = match founder.whose {
        // A firm knows its own trade, and those before and after it, better than others.
        Whose::Firm(id) => all.firms[id].works.iter().flat_map(|w| all.works[*w].shelves.iter().map(|s| s.good)).collect(),
        Whose::Group(_) => Vec::new(),
    };

    let mut sums: Vec<Prospect> = Vec::new();
    let mut rough: Vec<(f64, Place, Buyers, RecipeId, BuildId)> = Vec::new();
    for good in catches_the_eye(&eye, &home, &knows) {
        for place in places(&eye, &home, good) {
            let buyers = buyers(all, look, &mind, &place.towns, good, None);
            if buyers.best() <= 0.0 { continue; }
            // An old works that somebody wants to be rid of may be the cheapest way in.
            for id in all.works_in(place.town) {
                let w = &all.works[*id];
                if w.good == good && w.for_sale.is_some() { sums.extend(weigh_old(&eye, &place, &buyers, *id)); }
            }
            first_look(&eye, place, buyers, good, &mut rough);
        }
    }
    if luck.why("curious").happens(look.given(&CURIOUS))
        && let Some((good, price, month)) = something_new(&eye, &home)
    {
        let place = home.clone();
        first_look(&eye, place, new_buyers(look, founder.town, price, month), good, &mut rough);
    }
    // The whole sum takes a long evening. It is done for the few that look best.
    rough.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.3.cmp(&b.3)).then(a.1.town.cmp(&b.1.town)));
    rough.truncate(look.given(&WAYS_SEEN) as usize);
    for (_, place, buyers, recipe, build) in &rough {
        sums.extend(weigh(&eye, place, buyers, *recipe, *build));
        // Walls that stand empty may do as well as new ones.
        sums.extend(crate::refit::weigh(&eye, place, buyers, *recipe, *build));
    }
    sums.sort_by(|a, b| b.worth.total_cmp(&a.worth).then(a.recipe.cmp(&b.recipe)).then(a.town.cmp(&b.town)));

    let mut sums = sums.into_iter();
    while let Some(mut best) = sums.next() {
        // A shop is a house among houses. A pit is where the ore is, and takes ground.
        let seen = best.buys.is_some() || (best.hands < look.given(&SEEN_FROM) && best.lode.is_none()) || {
            let near = best.at;
            stake(&eye, &mut best, near, None)
        };
        if !seen { continue; }
        // Beside it on the card: the same good in another place, or whatever came next.
        let rest: Vec<Prospect> = sums.collect();
        let next = rest.iter().find(|p| p.good == best.good && p.town != best.town).or(rest.first()).cloned();
        return Some(Found { founder, mind, best, next });
    }
    None
}

/// A few goods that sell for well over what they cost here, or that are asked for in vain.
/// How likely one is to be noticed goes with the coin there is in it.
fn catches_the_eye(eye: &Eye, home: &Place, knows: &[GoodId]) -> Vec<GoodId> {
    let look = eye.look;
    let few = look.given(&GOODS_SEEN) as usize;
    let costs = (home.town.index() < look.board.costs.rows()).then(|| look.board.costs.row(home.town));
    // One of the towns they have been to, picked for the day.
    let other = (home.towns.len() > 1).then(|| home.towns[1 + eye.luck.why("has been to").below(home.towns.len() as u64 - 1) as usize]);
    let mut weights: Vec<f64> = look
        .facts
        .goods
        .iter()
        .map(|(good, g)| {
            let ways = &look.facts.find.made_by[good];
            if ways.is_empty() { return 0.0; }
            let own_cost = costs.and_then(|c| c[good.index()].cost).map(Price::to_f64);
            let gain = |town: TownId, way: f64| {
                let w = good_line(look, town, good);
                let (Some(price), Some(cost)) = (w.price.or(w.turned_away).map(Price::to_f64), own_cost.or(w.slow.map(Price::to_f64))) else { return 0.0 };
                (price - way - cost).max(0.0) * (w.sold.to_f64() + lacking(look, &w, good))
            };
            let mut coin = gain(home.town, 0.0);
            if let Some(other) = other
                && g.travels != facts::Travels::Never
                && coin <= 0.0
            {
                coin = cost::carriage(look, home.town, other, good).map_or(0.0, |way| gain(other, way)) * 0.5;
            }
            let near = if knows.contains(&good) { 3.0 } else { 1.0 };
            maths::sqrt(coin) * near
        })
        .collect();
    let mut out = Vec::with_capacity(few);
    for n in 0..few {
        let Some(k) = eye.luck.why("catches the eye").nth(n as i64).pick(&weights) else { break };
        weights[k] = 0.0;
        let good = GoodId(k as u32);
        if look.facts.find.made_by[good].iter().any(|r| plant_of(look, *r).is_some()) { out.push(good); }
    }
    out
}

/// Where it might be made: at home, in one or two of the towns around, and for what is dug
/// over the ore.
fn places(eye: &Eye, home: &Place, good: GoodId) -> Vec<Place> {
    let look = eye.look;
    let few = look.given(&PLACES_SEEN) as usize;
    let mut out = Vec::new();
    let luck = eye.luck.why("which place").nth(good.0 as i64);
    if look.facts.find.made_by[good].iter().any(|r| look.facts.recipes[*r].digs.is_some()) {
        let mut lodes = mine::lodes_of(look, good, &home.towns);
        luck.shuffle(&mut lodes, |l| look.land.beds[l.0].bed.key);
        out.extend(lodes.into_iter().take(few + 1).filter_map(|(bed, town, at)| Place::over(eye.all, look, town, bed, at)));
    }
    if look.facts.find.made_by[good].iter().any(|r| look.facts.recipes[*r].digs.is_none() && plant_of(look, *r).is_some()) {
        out.push(home.clone());
        out.extend(villages(look, home.town, luck));
        if look.facts.goods[good].travels != facts::Travels::Never {
            // Where what goes into it is for sale is a likelier place than any other.
            let main = look.facts.find.made_by[good].iter().filter_map(|r| look.facts.recipes[*r].takes.first()).map(|t| t.0).next();
            let mut near: Vec<TownId> = home.towns[1..].to_vec();
            luck.shuffle(&mut near, |t| look.board.towns[*t].key);
            near.sort_by_key(|t| main.is_some_and(|m| good_line(look, *t, m).price.is_none()));
            out.extend(near.into_iter().take(few).filter_map(|t| Place::town(look, t)));
        }
    }
    out
}

/// Two of the town's villages: the one with the best stream to turn a wheel, and any other,
/// the larger the likelier. There the ground costs what a field does, and corn, wood and wool
/// lie in the barns next door.
fn villages(look: &Look, town: TownId, luck: Chance) -> Vec<Place> {
    let mut best: Option<(f64, VillageId)> = None;
    let mut some: Vec<(VillageId, f64)> = Vec::new();
    for (id, v) in look.board.villages_alive().filter(|(_, v)| v.town == Some(town) && v.people > 0) {
        some.push((id, v.people as f64));
        let kw = look.land.tracts.get(v.tract).and_then(|t| t.river).map_or(0.0, |r| crate::water::one_more(look, r));
        if kw > 0.0 && best.is_none_or(|b| kw > b.0) { best = Some((kw, id)); }
    }
    let weights: Vec<f64> = some.iter().map(|s| s.1).collect();
    let other = luck.why("which village").pick(&weights).map(|n| some[n].0).filter(|v| best.is_none_or(|b| b.1 != *v));
    best.map(|b| b.1).into_iter().chain(other).filter_map(|v| Place::village(look, v)).collect()
}

/// A quick look at a few ways: the cost of a measure in a plant of ordinary size, against
/// what it fetches.
fn first_look(eye: &Eye, place: Place, buyers: Buyers, good: GoodId, out: &mut Vec<(f64, Place, Buyers, RecipeId, BuildId)>) {
    let look = eye.look;
    let mut ways: Vec<(RecipeId, BuildId)> = match &place.lode {
        Some(lode) => mine::ways_to_dig(look, place.town, lode),
        None => look.facts.find.made_by[good]
            .iter()
            .filter(|r| look.facts.recipes[**r].digs.is_none() && look.facts.recipes[**r].main() == good)
            .filter_map(|r| plant_for(look, place.town, *r).map(|b| (*r, b)))
            .collect(),
    };
    // The cheapest one everybody talks about, and some others that this one has heard of.
    let talked_of = (place.town.index() < look.board.costs.rows()).then(|| look.board.costs[(place.town, good)].recipe).flatten();
    eye.luck.why("which way").shuffle(&mut ways, |w| look.facts.recipes[w.0].key);
    ways.sort_by_key(|w| Some(w.0) != talked_of);
    ways.truncate(look.given(&WAYS_SEEN) as usize + 1);
    let best = buyers.best();
    for (recipe, build) in ways {
        let r = &look.facts.recipes[recipe];
        let b = &look.facts.builds[build];
        let room = buyers.room(best * 0.9).max(0.0) * 12.0;
        let size = (room / (r.runs_a_year * r.makes[0].1)).clamp(b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
        let Some(run) = run_of(look, place.town, recipe, size, r.runs_a_year * size * look.given(&USE), None, None, eye.mind.patience, place.river_kw, false) else { continue };
        let each = run.each + place.cart * load_each(look, place.town, place.at, recipe);
        let gain = (best - each) * room.min(r.runs_a_year * r.makes[0].1 * size);
        if gain > 0.0 { out.push((gain, place.clone(), buyers.clone(), recipe, build)); }
    }
}

/// Something that could be made here and that nobody within reach sells: picked at random,
/// as things come into people's heads, and thought through for what it would stand in for.
fn something_new(eye: &Eye, home: &Place) -> Option<(GoodId, f64, f64)> {
    let look = eye.look;
    let could: Vec<GoodId> = look
        .facts
        .goods
        .ids()
        .filter(|good| {
            look.facts.find.made_by[*good].iter().any(|r| look.facts.recipes[*r].main() == *good && look.facts.recipes[*r].digs.is_none() && plant_for(look, home.town, *r).is_some())
                && !to_be_had(look, &home.towns, *good)
        })
        .collect();
    if could.is_empty() { return None; }
    let good = could[eye.luck.why("something new").below(could.len() as u64) as usize];
    let (price, month) = instead_of(look, &eye.mind, &home.towns, good, 2)?;
    Some((good, price, month))
}
