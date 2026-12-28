//! What the farms of a town see when they go to market, once a week.
//!
//! A farmer goes by the prices of the town, mixed out of the last one, the mean of three
//! years and this week a year ago, in a mixture of his own. Where a thing has never been
//! sold he goes by what those who wanted it in vain would have given, or by what people pay
//! for something that serves the same want, or by the work in it.

use crate::given::*;
use crate::lay::Lay;
use crate::plot::NONE;
use crate::tools::{self, JOBS};
use crate::town::TownFarm;
use base::*;
use board::{Look, WareLine};
use facts::Ware;
use judging::{Ahead, Costs, Lies};
use market::{Habit, Seen};

/// A ware's line in a town, if the board has one yet.
pub fn line<'a>(look: &Look<'a>, town: TownId, ware: WareId) -> Option<&'a WareLine> {
    let board = look.board;
    (town.index() < board.wares.rows() && ware.index() < board.wares.columns()).then(|| &board.wares[(town, ware)])
}
pub fn seen(look: &Look, town: TownId, ware: WareId) -> Seen {
    line(look, town, ware).map_or(Seen::default(), |w| w.seen())
}
/// Does a town know all of these?
pub fn knows(look: &Look, town: TownId, ideas: &[IdeaId]) -> bool {
    ideas.is_empty() || (town.index() < look.board.known.rows() && ideas.iter().all(|i| look.board.knows(town, *i)))
}
pub fn town_key(look: &Look, town: TownId) -> Option<Key> { look.board.towns.get(town).map(|t| t.key) }

/// Everybody who farms has a patience and a way of reckoning of their own, for life.
pub fn patience(look: &Look, who: Key) -> f64 { look.chance.who(who).why("patience").around(look.given(&cost::WAITING), look.given(&PATIENCE_SPREAD)) }
pub fn habit(look: &Look, who: Key, patience: f64) -> Habit { Habit::draw(look.givens, look.chance.who(who).why("habit"), patience, look.given(&HABIT_SPREAD)) }

/// Nobody changes his mind altogether in a week: so much of the way goes a farmer when he
/// sees something new.
pub const A_WEEK: f32 = 0.35;

/// What a measure would bring this week: what he believes and what the last market said, in
/// equal parts by ratio. For whatever cannot wait a season to see whether a price lasts.
pub fn now(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, k: u16) -> f64 {
    let believes = tf.price(k);
    let last = line(look, town, look.facts.ware(Ware::Good(lay.goods[k as usize]))).and_then(|l| l.told.or(l.price)).map(Price::to_f64);
    match last {
        Some(p) if p > 0.0 && believes > 0.0 => maths::sqrt(p * believes),
        _ => believes,
    }
}

/// What people pay for whatever serves the same want, for as much of the want as one measure of
/// this gives: on the average, over all that they buy of it. The cheapest of them is what the
/// poorest live on; whoever brings something else to the table is paid as the others are.
fn like(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let all = look.facts;
    let mut best: Option<f64> = None;
    for (want, per) in &all.goods[good].serves {
        let (mut paid, mut units) = (0.0f64, 0.0f64);
        for other in &all.find.serves[*want] {
            let o = &all.goods[*other];
            // A thing to keep for years is paid for otherwise.
            if o.lasts_years > 0.0 || *other == good { continue; }
            let Some(l) = line(look, town, all.ware(Ware::Good(*other))) else { continue };
            // What it goes for these weeks and not the last mark: the last basket of last year's apples was sold for thousands a tonne.
            let (Some(price), Some((_, gives))) = (l.going.or(l.price), o.serves.iter().find(|s| s.0 == *want)) else { continue };
            // A little of what has only just come to market counts as well.
            let sold = l.sold.to_f64() + 1e-6;
            paid += price.to_f64() * sold;
            units += gives * sold;
        }
        if units <= 0.0 { continue; }
        let worth = paid / units * per;
        // It is bought for the want in which it is worth most.
        if best.is_none_or(|b| worth > b) { best = Some(worth); }
    }
    best
}

/// The board tells what was sold in a month. In the first weeks of a market most of that month was before anybody sold anything, and it would look
/// as if nothing ever sold: so much of the month there has been. Those that were there on the first day of the game have always been.
pub fn known_for(look: &Look, tf: &TownFarm) -> f64 {
    let began = tf.began.unwrap_or(look.day);
    if began <= look.board.hearing.began() { return 1.0; }
    (1.0 - maths::exp(-(look.day - began) as f64 / 30.0)).max(0.1)
}

/// Looks at everything once a week, and at what is known and what the law says once a month.
pub fn look_round(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, monthly: bool) {
    let all = look.facts;
    let own = patience(look, tf.key);
    let habit = habit(look, tf.key, own);
    if let Some(trade) = lay.ids.farmhand {
        let asked = cost::wage(look, town, trade) as f32;
        tf.wage = if tf.wage <= 0.0 { asked } else { tf.wage + (asked - tf.wage) * A_WEEK };
        // Harvest wages are remembered from one summer to the next.
        let busy = [tools::REAPING, tools::LIFTING, tools::PICKING, tools::HAYING].iter().map(|j| tf.need[*j]).sum::<f32>() / tf.need.iter().sum::<f32>().max(1.0);
        if tf.harvest_wage <= 0.0 { tf.harvest_wage = tf.wage; }
        tf.harvest_wage += (tf.wage - tf.harvest_wage) * (0.01 + 0.3 * busy).min(0.3);
    }

    if let Some(t) = look.board.towns.get(town).filter(|t| t.everybody() > 0) { tf.villagers = t.country as f32 / t.everybody() as f32; }

    tf.began.get_or_insert(look.day);
    let known_for = known_for(look, tf);
    let bread = bread_lacks(look, lay, town, tf);
    for k in 0..lay.goods.len() {
        let good = lay.goods[k];
        let ware = all.ware(Ware::Good(good));
        let here = line(look, town, ware);
        let work = lay.hours_in[k] as f64 * tf.wage as f64;
        let what = seen(look, town, ware);
        let known = what.last.is_some() || what.slow.is_some() || what.year_ago.is_some();
        let price = if known { habit.expects(&what, Some(Price::from_f64(work))).map(Price::to_f64) } else { None };
        // Nobody brought any last week, and people stood there and offered so much for it in vain.
        // That says more than a price of two years ago. Otherwise a boat would never put out where
        // fish was once a little cheaper than it costs to catch.
        // But he sells more than the keenest of them would take, and reckons as everybody does who thinks of making a thing
        // ([`judging::would_pay`]). A tyre works that lacked nothing but a crumb of rubber offered 23,000 pounds a tonne for it, and all the
        // farmland round a town of 1,700 people was let, taxed and rated as if it bore rubber at that price.
        // And only what somebody would give who uses it up. In a cool country nobody had ever sold a reindeer, and the farms wished for some to breed from:
        // they took what they had offered themselves last week for the price, thought the more of a calf, and offered more. Within a year one stood
        // at half a million pounds, and a hectare of moor was let for what a town is worth.
        let in_vain = here.filter(|l| l.lacking().is_some()).and_then(|l| judging::would_pay(Some(l.users_offer?.to_f64()), l.was(cost::to_have(look, town, good).or((work > 0.0).then_some(work))))).map(|w| w.0);
        let none_there = in_vain.filter(|_| here.is_some_and(|l| l.price.is_none()));
        let price = price.map(|p| none_there.map_or(p, |v| p.max(v)));
        let price = price.or(in_vain).or_else(|| like(look, town, good)).unwrap_or(work);
        // What lies unsold beside him tells a farmer more than last week's price.
        let free = tf.store.map_or(0.0, |s| look.books.has(s, good).to_f64()) - tf.hold[k] as f64;
        let sold = here.map_or(0.0, |l| l.sold.to_f64()) / 30.0 / known_for;
        let Lasts { all: stock, days } = lasts(look, lay, tf, k, free.max(0.0));
        let full = if stock > 0.0 && known { (stock / (sold * days + 0.02 * stock)).max(1.0) } else { 1.0 };
        // What it is worth to keep it, by what it has cost for years and by all that lies in the town and not in his barn alone.
        let lies = Lies { lacks: if is_bread(lay, tf, k) { bread } else { 0.0 }, ..in_the_town(look, lay, tf, k, here).0 };
        let ahead = Ahead { now: price, usual: Ahead::of(&habit, &what, None).map_or(price, |a| a.usual) };
        let costs = Costs { waits: own, wastes: cost::wastes(look, town, good, ahead.usual) };
        (tf.keeps[k], tf.lies[k]) = (ahead.to_keep(look.givens, costs, lies) as f32, lies);
        let price = price / maths::pow(full, 0.5 * known_for);
        tf.prices[k] = if tf.prices[k] <= 0.0 { price as f32 } else { tf.prices[k] + (price as f32 - tf.prices[k]) * A_WEEK };
    }

    // A town founded today has no market days before it stands on the board.
    if tf.meets.len() != lay.goods.len() && look.board.towns.get(town).is_some() { tf.meets = lay.goods.iter().map(|g| market_day(look, town, all.ware(Ware::Good(*g)))).collect(); }
    if let Some(store) = tf.store {
        for (k, g) in lay.tool_goods.iter().enumerate() { tf.fleet[k] = look.books.has(store, *g).to_f64() as f32; }
    }
    tf.turns = tools::turning(look, lay, town);
    tools::take_up(look, lay, town, tf);
    for job in 0..JOBS { tf.choose_for(look, lay, town, job, own); }
    for (h, herd) in lay.herds.iter().enumerate() {
        let hours = herd.weight as f64 * look.given(&KILL_HOURS) * tf.wage as f64;
        let yard: f64 = herd.killed.iter().map(|(k, n)| tf.price(*k) * *n as f64).sum::<f64>() - hours;
        // On its feet one brings the price, if somebody takes it: when more stand at the market than are sold, fewer are driven there next week and
        // the others are killed at home; and more again when all of them went. Where the knife makes more of it all but a few are killed. But whatever brings so much
        // alive that it pays to wait for the one buyer in ten is not killed for its hide: so it went with nearly every young horse, at a hundred times what the hide brought.
        //
        // Those that stand there are what of this lies unsold in the farmers' own yards, and not all that anybody has on offer: a team can be had out of any yard for what it
        // saves there, and so can a merchant's horse for twice the price. As long as those were counted, one in a hundred of them was sold, and nineteen foals in twenty were
        // killed for the hide in a country that had no horses left and gave a hundred pounds for one.
        let k = herd.good as usize;
        let sold = line(look, town, all.ware(Ware::Good(lay.goods[k]))).map_or(0.0, |l| l.sold.to_f64());
        let unsold = (tf.store.map_or(0.0, |s| look.books.has(s, lay.goods[k]).to_f64()) - tf.hold[k] as f64).max(0.0);
        let goes = if unsold > 0.0 { sold / (sold + unsold) } else { 1.0 };
        let few = look.given(&A_FEW_GO);
        let would = if herd.killed.is_empty() || tf.price(herd.good) * goes > yard { 1.0 } else if yard > tf.price(herd.good) { few } else { (tf.on_foot[h] as f64 * goes / look.given(&MOST_GO)).clamp(few, 1.0) };
        tf.on_foot[h] += (would as f32 - tf.on_foot[h]) * A_WEEK;
    }
    if monthly { learn(look, lay, town, tf); }
}

/// What is known here, and what ideas and laws have made of the land.
pub fn learn(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm) {
    let all = look.facts;
    let effects = &look.board.effects;
    let here = Some(town);
    for (c, crop) in lay.crops.iter().enumerate() {
        let facts = &all.crops[crop.id];
        // And nobody means to grow what he has no seed of and can buy none.
        tf.crops[c] = knows(look, town, &facts.knows) && crate::seed::to_be_had(look, lay, town, tf, c);
        tf.yields[c] = effects.times(here, "crop.yield", Some(&facts.name)) as f32;
    }
    for (k, ways) in lay.made_by.iter().enumerate() { tf.made_too[k] = ways.iter().any(|r| knows(look, town, &all.recipes[*r].knows)); }
    for (h, herd) in lay.herds.iter().enumerate() {
        let facts = &all.herds[herd.id];
        tf.herds[h] = knows(look, town, &facts.knows);
        tf.gives[h] = effects.times(here, "herd.gives", Some(&facts.name)) as f32;
        // Of an ox or a horse nobody buys the weight.
        tf.meat[h] = if lay.draws[h] { 1.0 } else { effects.times(here, "herd.meat", Some(&facts.name)) as f32 };
    }
    tf.rest = effects.times(here, "soil.rest", None) as f32;
    tf.back = effects.times(here, "soil.back", None) as f32;
    tf.grows = effects.times(here, "wood.grows", None) as f32;
}

/// The day of the week on which a ware meets in a town, found by asking the calendar.
pub fn market_day(look: &Look, town: TownId, ware: WareId) -> u8 {
    if look.board.towns.get(town).is_none() { return 0; }
    look.market_day(town, ware) as u8
}

/// Corn that is reaped once a year and that people live on.
fn is_bread(lay: &Lay, tf: &TownFarm, k: usize) -> bool { tf.comes[k] != NONE && lay.eaten[k] > 0.0 && lay.corn.iter().any(|c| c.0 as usize == k) }

/// How many times what lies in a town of all bread corn together, with what the carts will bring if they go on as they did, would be used until there is more of
/// each ([`judging::Lies::lacks`]). Of all together, for whoever finds no rye eats barley. 1 while nobody has counted yet.
fn bread_lacks(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm) -> f64 {
    let (mut uses, mut there) = (0.0, 0.0);
    for k in (0..lay.goods.len()).filter(|k| is_bread(lay, tf, *k)) {
        let (lies, lie) = in_the_town(look, lay, tf, k, line(look, town, look.facts.ware(Ware::Good(lay.goods[k]))));
        let years = lies.until * 7.0 / calendar::DAYS_IN_YEAR as f64;
        if tf.goes[k] < 0.0 { return 1.0; }
        uses += tf.goes[k] as f64 * years * lay.eaten[k] as f64;
        there += (lie + tf.carts[k].max(0.0) as f64 * years) * lay.eaten[k] as f64;
    }
    if there > 0.0 { uses / there } else { 1.0 }
}

/// How many weeks' use of a good lies in a town, in all its stores and ricks and ripe on the fields, and how many weeks it is until there
/// is more; and how many measures that is.
fn in_the_town(look: &Look, lay: &Lay, tf: &TownFarm, k: usize, here: Option<&WareLine>) -> (Lies, f64) {
    let until = wait(look, lay, tf, k, 0.0) / 7.0;
    let every = if tf.comes[k] == NONE { 0.0 } else { calendar::DAYS_IN_YEAR as f64 / 7.0 };
    let grows = 1.0 / tf.crowd.get(k).map_or(1.0, |x| *x as f64).max(1e-3);
    let Some(line) = here else { return (Lies { weeks: 0.0, until, every, grows, lacks: 0.0 }, 0.0) };
    let [ricks, ripe] = tf.to_come(lay, k as u16);
    let theirs: f64 = lay.crops.iter().enumerate().filter_map(|(c, crop)| crop.gives.iter().find(|g| g.0 as usize == k).map(|g| ((tf.small.ricks[c] + tf.small.ripe[c]) * g.1) as f64)).sum();
    let seed = crate::seed::wanted(lay, tf, k as u16) as f64;
    let lies = (line.stored.to_f64() + ricks + ripe + theirs - seed).max(0.0);
    // What is used here and what is carried away in a week. In the first week of a town's farms nobody has counted that yet, and they take it that there is
    // just enough: that is not the same as corn that nobody eats.
    let goes = tf.goes.get(k).map_or(-1.0, |x| *x as f64) * 7.0 / calendar::DAYS_IN_YEAR as f64;
    (Lies { weeks: if lies <= 0.0 { 0.0 } else if goes > 0.0 { lies / goes } else if goes < 0.0 { until } else { f64::INFINITY }, until, every, grows, lacks: 0.0 }, lies)
}

/// All there is of a good, and for how many days it should last.
#[derive(Clone, Copy, Debug)]
pub struct Lasts {
    pub all: f64,
    pub days: f64,
}

/// `free` lies in the barn and is not kept for the beasts; the seed for the next sowing is still in it. The ricks are stock as well, and so
/// is what stands ripe: all of it together has to last until there is new corn again.
///
/// New corn is there when it is reaped, threshed and carted and not on the day it turns ripe.
/// So the old lasts through the reaping. From the first ripe field on, the harvest of this
/// year is seen to be good or bad and is reckoned with to the next.
///
/// What comes in all year should last about a month, and what spoils cannot wait so long.
pub fn lasts(look: &Look, lay: &Lay, tf: &TownFarm, k: usize, free: f64) -> Lasts {
    let [ricks, ripe] = tf.to_come(lay, k as u16);
    // What is to go into the ground again is no stock.
    let seed = crate::seed::wanted(lay, tf, k as u16) as f64;
    let wait = wait(look, lay, tf, k, free);
    let spoils = look.facts.goods[lay.goods[k]].spoils_a_day;
    let days = if spoils > 0.0 { wait.min((0.4 / spoils).max(1.0)) } else { wait };
    Lasts { all: (free + ricks + ripe - seed).max(0.0), days: days.max(1.0) }
}

/// Years until what is sown or reared now is sold: a good half of a year after most of it comes in.
pub fn sold_in(look: &Look, tf: &TownFarm, k: usize) -> f64 {
    let comes = match tf.comes.get(k) { None | Some(&NONE) => 0, Some(comes) => (*comes as i32 - look.day.of_year()).rem_euclid(calendar::DAYS_IN_YEAR) };
    comes as f64 / calendar::DAYS_IN_YEAR as f64 + 0.5
}

/// Days until new corn is threshed, or for which a stock should last of what comes in all the year.
fn wait(look: &Look, lay: &Lay, tf: &TownFarm, k: usize, free: f64) -> f64 {
    let [ricks, ripe] = tf.to_come(lay, k as u16);
    match tf.comes[k] {
        NONE => look.given(&STOCK_DAYS),
        comes => {
            let threshed = lay.crops.iter().any(|c| c.hours[tools::THRESHING] > 0.0 && c.gives.iter().any(|g| g.0 as usize == k));
            let lead = look.given(&REAP_DAYS) + if threshed { look.given(&FIRST_FLOUR_DAYS) } else { 0.0 };
            let since = (look.day.of_year() - comes as i32).rem_euclid(calendar::DAYS_IN_YEAR) as f64;
            // Old ricks are nearly gone by then: whatever is more than the barn holds is new.
            let is_in = ripe > 0.0 || ricks > free;
            if since < lead && !is_in { lead - since } else { calendar::DAYS_IN_YEAR as f64 - since + lead }
        }
    }
}
