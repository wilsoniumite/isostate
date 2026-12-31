//! Going to market. On the market day of each good the groups whose turn it is say how
//! much they would take of it at each of four prices.
//!
//! Nobody carries an order from last month: a bid is made of the worth of a coin, of what
//! else serves the same want today, and of what is still in the larder. If the price has
//! moved since anybody last looked, what is bought moves with it.
//!
//! What keeps this calm: a household comes for bread every week and for a kettle twice a
//! year, each good and each group in weeks of its own; half of what a larder lacks is made
//! up at a time; and what lasts is replaced as it wears out, while those who would like
//! more of it come round to buying over a year or two.

use crate::given::*;
use crate::group::Group;
use crate::lying::Lying;
use crate::kit::{comes, haggles};
use crate::making;
use crate::shelf::{Steps, UP_TO, cube};
use crate::stores;
use crate::town::{Ctx, Town};
use base::*;
use board::Tray;
use market::Bid;


pub(crate) fn goods(ctx: &Ctx, town: &Town, groups: &[Group], lying: &Lying, tray: &mut Tray) {
    let (kit, shelf) = (ctx.kit, &town.shelf);
    let books = ctx.look.books;
    let week = ctx.day.0.div_euclid(7);
    let out = ctx.look.board.towns.get(town.id).map_or([0.0; board::LIVINGS.len()], |t| t.out);
    // What each purse can still spend today, with what lies at the bank, looked up when it is first opened.
    let mut purses: Vec<Option<f64>> = vec![None; groups.len()];
    // And what of it each keeps for the bread and the rent of the next weeks.
    let mut backs: Vec<Option<f64>> = vec![None; groups.len()];
    // One of a house goes to market, and it is the house that has a stove or a clock.
    let homes: Vec<f64> = groups.iter().map(|g| g.hearths()).collect();
    for &h in &shelf.meets[ctx.day.of_week() as usize] {
        let h = h as usize;
        let k = &kit.goods[h];
        let Some(steps) = shelf.steps(ctx, town.id, h) else { continue };
        let offer = shelf.offers[h];
        // Of what they lack, how much they come round to buying before the next trip.
        let every = offer.every as f64 * rate::WEEK_IN_YEARS;
        let round = crate::taking::comes_round(ctx, town.id, h, every).unwrap_or((every / ctx.given(&COMES_ROUND_YEARS)).min(1.0));
        let far_off = town.fair.as_ref().is_some_and(|f| f.sells(h));
        // Food and fire come before the rest when the purse is thin.
        let first = shelf.main(kit, h).is_some_and(|(w, _)| kit.wants[w].least > 0.0);
        for (((n, g), left), back) in groups.iter().enumerate().zip(&mut purses).zip(&mut backs) {
            if k.eaten && g.means.body < 1.0 && offer.sure > 0.0 { base::toll::note("stalls", g.id.0, || vec![g.heads() as f64, f64::from(u8::from(comes(g.phase, k.phase, week, offer.every))), offer.every as f64, f64::from(u8::from(k.fresh))]); }
            // Of a street some come this week and some another. A house or two come all together, once in so many weeks.
            let some = offer.every > 1 && homes[n] >= 2.0 * offer.every as f64;
            let part = if some { 1.0 / offer.every as f64 } else if comes(g.phase, k.phase, week, offer.every) { 1.0 } else { continue };
            let (Some(purse), Some(store)) = (g.purse, g.store) else { continue };
            // It has not sat down over its purse yet.
            if g.habits.ln_worth == 0.0 {
                continue;
            }
            // Some of them buy it in another town ([`crate::journeys`]).
            let stay = if far_off && g.habits.goes > 0.0 { 1.0 - g.habits.goes as f64 } else { 1.0 };
            let left = left.get_or_insert_with(|| books.can_pay(purse).to_f64());
            let back = *back.get_or_insert_with(|| keeps_back(ctx, town, g));
            // Some weeks of bread and rent are kept back from everything else, and what the bench has to pay for its stuff.
            let starves = k.eaten && g.starves_for(kit) > 0.0;
            let first = first || starves;
            let keep = if first { 0.0 } else { back };
            let can = (*left - keep).max(0.0);
            // Whoever has nothing for it, and whom nobody would let have it on the slate, need not reckon how much he would like.
            const SMALLEST: Coin = Coin(1);
            let slate = first && g.holds.trust.a_month.is_some();
            if can < SMALLEST.to_f64() && !slate { continue; }
            let have = if k.fresh {
                0.0
            } else {
                // Where nothing lies there is nothing to part between the kitchen and the bench, and most goods lie in few houses.
                let there = lying.has(n, k.good);
                if there > 0.0 { lying.at_home(n, g, k.good, there).max(0.0) } else { 0.0 }
            };
            // For what is to lie in the house there is what need not be kept, be it in the drawer or at the bank: that is
            // as good.
            let over = (*left - (g.sums.drawer as f64).max(back)).max(0.0);
            let (take, lays) = wanted(ctx, town, (g, homes[n]), h, &steps, have, round, over > 0.0, some);
            if take[3] <= 0.0 && lays[3] <= 0.0 {
                continue;
            }
            let price = offer.price + offer.haul;
            // Whoever lives in a village bids so much less in town as the way home costs.
            let far = offer.far * out[g.kind.lives as usize] as f64;
            let lays: [f64; 4] = std::array::from_fn(|n| lays[n].min(over / steps.price[n].max(1e-12)) * stay * part);
            let take = take.map(|t| t * stay * part);
            // At a dearer price a household spends more on what it needs, but not without end.
            let plan = take[2] * price;
            let stair = UP_TO * haggles(g.phase, k.phase, ctx.day);
            // Whoever starves takes more home when it is cheap as well.
            let steps_to_pay = if starves { 4 } else { 3 };
            let dearest = (0..steps_to_pay).map(|n| take[n] * steps.price[n] * stair).fold(plan, f64::max);
            // A place that the law pays for costs its student less than the smallest coin there is.
            // Whoever has one can have it.
            let spend = if can >= SMALLEST.to_f64() && dearest > 0.0 { Coin::from_f64(can.min(dearest)).max(SMALLEST) } else { Coin::NONE };
            // What nobody can do without, and the purse does not reach for, goes on the slate.
            let how = if slate && can < plan { market::COIN_FIRST } else { market::NO_TRUST };
            if !spend.is_some() && how == market::NO_TRUST && (lays[3] <= 0.0 || can < SMALLEST.to_f64()) {
                continue;
            }
            *left -= plan.min(can);
            let rungs = |much: &[f64; 4]| {
                let mut rungs = [(Price::default(), Amount::NONE); 4];
                let mut asked = 0.0;
                for n in 0..4 {
                    let bid = steps.price[n] * stair - far;
                    if bid <= 0.0 { break; }
                    rungs[n] = (Price::from_f64(bid), Amount::from_f64((much[n] - asked).max(0.0)));
                    asked = f64::max(asked, much[n]);
                }
                rungs
            };
            let mut bids = |steps: [(Price, Amount); 4], spend: Coin, days: i32| tray.bid(town.id, k.ware, Bid { who: g.party(), purse, store: Some(store), steps, spend, days, pledge: None });
            if take[3] > 0.0 { bids(rungs(&take), spend, how); }
            // And what is to lie in the house, on a slip of its own: nobody goes hungry this week for want of that.
            let can = (can - plan.min(can)).min((0..4).map(|n| lays[n] * steps.price[n] * stair).fold(0.0, f64::max));
            if lays[3] > 0.0 && can >= SMALLEST.to_f64() {
                *left -= (lays[2] * price).min(can);
                bids(rungs(&lays), Coin::from_f64(can), market::NO_TRUST | market::TO_KEEP);
            }
        }
    }
    making::stuff(ctx, town, groups, lying, &mut purses, tray);
}

/// Pounds that a group does not touch for anything that can wait: some weeks of bread and rent, and what the bench
/// has to pay for its stuff.
pub(crate) fn keeps_back(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    g.holds.bound.max(g.holds.turns) as f64 + (town.shelf.bare * crate::purse::mouths(g) + g.sums.rent as f64) * rate::WEEK_IN_YEARS * ctx.given(&KEEPS_BACK_WEEKS)
}

/// How much a group would carry home of one good at each of the four prices, in measures; and how much more of it to have
/// it lying in the house ([`crate::stores`]). `some` says that only those of the group come today whose week it is, and `round` is the part of what it lacks that it comes round to buying this
/// time, of what lasts, and `lays_in` says that there is coin for more than it eats until the next journey.
#[allow(clippy::too_many_arguments)]
pub(crate) fn wanted(ctx: &Ctx, town: &Town, (g, homes): (&Group, f64), h: usize, steps: &Steps, have: f64, round: f64, lays_in: bool, some: bool) -> ([f64; 4], [f64; 4]) {
    let (kit, shelf) = (ctx.kit, &town.shelf);
    let (k, offer) = (&kit.goods[h], &shelf.offers[h]);
    let every = offer.every as f64 * rate::WEEK_IN_YEARS;
    if k.cure.is_some() { return (crate::cures::wanted(ctx, g, h, steps, every, have), [0.0; 4]); }
    let (mut take, mut lays) = ([0.0; 4], [0.0; 4]);

    // For its want.
    if steps.serves && let Some((w, gives)) = shelf.main(kit, h) {
        let (want, now, aisle) = (&kit.wants[w], &g.sums.wants[w], &shelf.aisles[w]);
        let open = g.open_for(&k.gates);
        // What spoils within days nobody lays in, and of what lasts one has as many as one uses.
        let usual = if k.fresh || k.lasts > 0.0 || !lays_in && have <= 0.0 { None } else { stores::usual(ctx, town.id, g, k.good).map(|p| p + offer.haul) };
        let how = usual.map(|p| (stores::in_the_house(ctx, town, g, w, h, p), p));
        // Whoever has had less than the least it planned for reaches for whatever there is.
        let short = if want.least > 0.0 && now.plan > 0.0 { (1.0 - (now.had / now.plan) as f64).clamp(0.0, 1.0) } else { 0.0 };
        // What lies in the larder from their own ground they need not buy, nor what comes along with
        // something else.
        let bought = now.to_buy(kit) * if Some(w) == kit.food { 1.0 - g.sums.own.food as f64 } else { 1.0 };
        let ln_dear = now.ln_dear();
        for n in 0..4 {
            let a_year = shelf.a_year(kit, g, (w, gives), &steps.at[n], open, ln_dear).0 * (1.0 + short) * bought;
            let much = if k.lasts > 0.0 {
                // What lasts: as many as it would like to have, less those it has. A stove
                // is wanted by every home whose fires it would make so much cheaper.
                let pays = offer.gain / steps.yearly[n].max(1e-12);
                let homes = if pays > 0.0 { homes * (cube(pays) / (1.0 + cube(pays))) } else { 0.0 };
                let wish = a_year.max(homes);
                let worn = have * every / k.lasts;
                let gap = wish - have;
                if gap > 0.0 { worn + gap * round } else { (worn + gap).max(0.0) }
            } else {
                // What is used up: until the next trip, and half of what the larder lacks at this price. Whoever has
                // more there than he would keep at it eats from that first.
                let whole = if a_year > 0.0 && k.piece > 0.0 { shelf.takes_whole(ctx, g, h, w, (steps.price[n], &steps.at[n], ln_dear), every) } else { 1.0 };
                let rate = a_year * aisle.season * whole;
                // Of a street those come this week whose shelf is as low as it gets, and not those who came last week: with the mean of all of them before
                // its eyes a group bought half of what it used up, until it had none left for the way to the next market. All of 1950 ate up its sugar in ten
                // weeks and wore out its shirts, and the works that had made both stood still.
                let have = if some { (have - rate * rate::WEEK_IN_YEARS * 0.5 * (offer.every as f64 - 1.0)).max(0.0) } else { have };
                let gap = rate * rate::WEEK_IN_YEARS * how.as_ref().map_or(0.0, |(how, usual)| how.weeks(steps.price[n] / usual)) - have;
                lays[n] = gap.max(0.0) * 0.5 * steps.memory;
                (rate * every + gap.min(0.0)).max(0.0)
            };
            take[n] = much * steps.memory;
        }
    }

    // The hungry take whatever fills them, and do not ask what it is liked for.
    let lacks = if k.eaten { g.starves_for(kit) } else { 0.0 };
    if lacks > 0.0 {
        let coin = kit.food.filter(|_| g.habits.poor).map(|f| g.sums.wants[f].coin as f64);
        for (t, price) in take.iter_mut().zip(steps.price) {
            let a_year = shelf.to_fill(ctx, h, price, lacks, coin);
            *t += (a_year * every - have).max(0.0) * steps.memory;
        }
    }

    // For what the things at home use up, and for school. Nobody lets a horse starve because
    // hay is a little dear, so this hardly moves with the price, up to what the horse is worth:
    // where the line costs more than the telephone gives, the telephone falls silent, and a child stays at
    // home whose lessons cost more than the family can spare for them.
    let (need, bears) = match k.slot {
        Some(slot) => (g.sums.slots[slot as usize].need as f64, g.sums.slots[slot as usize].bears as f64),
        None => kit.level(h).map_or((0.0, 0.0), |level| (g.sums.school_need[level] as f64, crate::learning::would_give(ctx, g, level))),
    };
    if need > 0.0 {
        let spare = if k.fresh { 0.0 } else { (have - need * rate::WEEK_IN_YEARS * 2.0).max(0.0) };
        let much = (need * every - spare).max(0.0);
        for ((t, bends), price) in take.iter_mut().zip([0.6, 0.9, 1.0, 1.1]).zip(steps.price) {
            // Homes differ in what they get out of a thing, so they give it up one after another.
            let keep = if price > bears { cube(bears / price) } else { 1.0 };
            *t += much * bends * keep;
        }
    }
    // Whoever starves does not wait for a better price. What he means to carry home he takes at a dearer one too, for as
    // much as he has coin. Old people once starved for a whole spring with fourteen pounds in their purse beside
    // full stalls, because the maize of the week cost a little more than that of the week before.
    if lacks > 0.0 { for n in 0..2 { take[n] = f64::max(take[n], take[2]); } }
    // More at a lower price, always.
    for n in 1..4 {
        take[n] = f64::max(take[n], take[n - 1]);
        lays[n] = f64::max(lays[n], lays[n - 1]);
    }
    (take, lays)
}
