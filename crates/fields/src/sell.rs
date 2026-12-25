//! At the market: what the farms of a town ask for what is in their barn, and what they
//! would give for hands, tools and loans.
//!
//! Hundreds of farmers stand behind this one purse, and no single one of them can move a
//! price. So they do not hold out for one: they bring as much as will let barn and ricks last
//! until there is new corn (`market::pace`) and take what that brings, down to what the corn
//! is worth if it is kept. Some would sooner keep it than others, so the ask is a stair and
//! not a wall.
//!
//! The stair goes on. What should last longer is there too, for whoever gives more. A sack
//! that goes today is missing in the weeks to come and makes those dearer, by what people are
//! known to pay when there is less, and that is what is asked for it. So in a hungry month a
//! barn opens by degrees. The beasts' own corn stands above it on the same stair, at what the
//! beasts are worth.

use crate::Fields;
use crate::given::*;
use crate::lay::{HerdLay, Lay};
use crate::owners;
use crate::prices;
use crate::tools::THRESHING;
use crate::town::*;
use crate::week;
use base::*;
use board::{Look, Tray};
use facts::{LoanKind, Ware};
use market::{Ask, Bid};
use rayon::prelude::*;

/// How farmers differ: shares of what is brought, and how much of its worth when kept each
/// of them asks at least.
const STAIR: [(f64, f64); 4] = [(0.4, 0.6), (0.3, 0.85), (0.2, 1.0), (0.1, 1.2)];
/// Shares of what would be kept back, each dearer than the one before.
const KEPT: [f64; 4] = [0.15, 0.25, 0.3, 0.3];

pub(crate) fn markets(f: &Fields, look: &Look, tray: &mut Tray) {
    let weekday = look.day.of_week() as u8;
    let trays: Vec<Tray> = f
        .towns
        .par_iter()
        .enumerate()
        .map(|(t, tf)| {
            let mut out = Tray::new();
            let town = TownId(t as u32);
            if let (true, Some(purse), Some(store), true) = (tf.alive, tf.purse, tf.store, look.board.towns.get(town).is_some()) {
                sells(look, &f.lay, town, tf, purse, store, weekday, &mut out);
                buys(look, town, tf, purse, store, weekday, &mut out);
                hires(look, &f.lay, town, tf, purse, &mut out);
                borrows(look, town, tf, purse, store, &mut out);
                owners::let_ground(look, town, tf, purse, &mut out);
            }
            out
        })
        .collect();
    for t in trays { tray.join(t); }
}

/// What the farms sell in a usual month, on the evening on which a country is laid out: for whoever writes down who owes them for it.
pub(crate) fn trades(f: &Fields, look: &Look, opening: &board::Opening, tray: &mut Tray) {
    for (t, (tf, year)) in f.towns.iter().zip(&opening.year).enumerate().filter(|(_, (tf, _))| tf.alive) {
        let town = TownId(t as u32);
        let (Some(purse), Some(store)) = (tf.purse, tf.store) else { continue };
        for (good, a_year) in &year.land {
            let ware = look.facts.ware(Ware::Good(*good));
            let Some(price) = look.board.wares[(town, ware)].price else { continue };
            let amount = Amount::from_f64(a_year / 12.0);
            if amount.is_some() { tray.ask(town, ware, Ask { who: Party::Farms(town), purse, store: Some(store), amount, least: price, each: None, what: None }); }
        }
    }
}

/// How the farms of a town stand in trade, once a week: what they have in the purse and in the barn, and what they would buy. They let the tanner have
/// hides and the clothier wool as others do, as long as their own hands and landlords are paid.
pub(crate) fn stand(look: &Look, town: TownId, tf: &mut TownFarm, out: &mut Tray) {
    let Some(purse) = tf.purse else { return };
    let quarter: f64 = tf.wants.iter().map(|w| (w.amount * w.worth) as f64).sum();
    let (line, [_, _, soon, comes]) = cost::stand(look, Party::Farms(town), cost::InHand {
        key: tf.key,
        // There were always farms.
        since: Day(look.day.0.min(0) - 30 * 365),
        town,
        coin: look.books.coin(purse).to_f64(),
        stock: tf.barn_worth as f64,
        plant: 0.0,
        a_month: quarter / 3.0,
        keeps: 0.0,
        patience: prices::patience(look, tf.key),
        slate: 0,
    });
    for act in cost::pays_late(look, Party::Farms(town), look.books.coin(purse).to_f64() / 2.0) { out.book(Party::Farms(town), 0, act); }
    tf.trust = line;
    tf.bound = (soon - comes).max(0.0) as f32;
}

#[allow(clippy::too_many_arguments)]
fn sells(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, purse: PurseId, store: StoreId, weekday: u8, out: &mut Tray) {
    let who = Party::Farms(town);
    let patience = prices::patience(look, tf.key);
    for (good, there) in &look.books.store(store).goods {
        let Some(k) = lay.good(*good).map(|k| k as usize) else { continue };
        if tf.meets.get(k) != Some(&weekday) { continue; }
        let facts = &look.facts.goods[*good];
        let ware = look.facts.ware(Ware::Good(*good));
        let mut offer = |amount: Amount, least: f64| {
            if amount.is_some() { out.ask(town, ware, Ask { who, purse, store: Some(store), amount, least: Price::from_f64(least).max(Price(1)), each: None, what: None }); }
        };
        // The seed first, then the beasts.
        let seed = Amount::from_f64(crate::seed::in_barn(lay, tf, k as u16) as f64).min(*there);
        let there = &(*there - seed);
        let held = Amount::from_f64(tf.hold[k] as f64).min(*there);
        // What the farms would buy themselves they do not sell, but for what the beasts have.
        let buys = tf.wants.iter().find(|w| w.good == *good).map(|w| w.worth);
        let spare = if buys.is_some() { Amount::NONE } else { *there - held };
        if spare.is_some() {
            let lasts = prices::lasts(look, lay, tf, k, (spare + seed).to_f64());
            let brings = market::pace(Amount::from_f64(lasts.all), lasts.days, 7.0).min(spare);
            // Kept until half of the wait is over: less for what spoils and for the wait.
            let kept = tf.prices[k] as f64 * maths::exp(-(facts.spoils_a_day + patience / 365.0) * lasts.days * 0.5);
            // And less for the chance that everybody else has kept theirs too.
            let worth = kept * look.given(&KEPT_WORTH);
            // And never less than the work that brings it here, nor than it is worth at home, in the churn
            // or in the trough. Each farmer asks a part of what he expects, so where there was more of
            // something than anybody wanted it went for less each week than the week before, without an
            // end: milk for some pence a tonne, and a tonne of maize for what a man earned in a day.
            let at_home = tf.least.get(k).map_or(0.0, |x| *x as f64);
            let mut left = brings;
            for (n, (share, least)) in STAIR.iter().enumerate() {
                let amount = if n + 1 == STAIR.len() { left } else { brings.share(*share).min(left) };
                left -= amount;
                offer(amount, (worth * least).max(at_home));
            }

            // The rest of the barn. With so much of it gone each week to come has as much
            // less, and corn is dearer by that.
            let rest = spare - brings;
            let bends = 1.0 / look.given(&DO_WITHOUT).max(0.05);
            let (mut left, mut gone) = (rest, 0.0);
            for (n, share) in KEPT.iter().enumerate() {
                let amount = if n + 1 == KEPT.len() { left } else { rest.share(*share).min(left) };
                left -= amount;
                let missing = (gone + 0.5 * amount.to_f64()) / lasts.all.max(1e-9);
                gone += amount.to_f64();
                offer(amount, kept * maths::pow((1.0 - missing).max(1e-3), -bends));
            }
        }
        // And that not for less than they would give for more of it.
        if buys.is_none_or(|w| w < tf.held_at[k]) { offer(held, tf.held_at[k] as f64); }
        // For more than it would bring in the ground a farmer lets even the seed go. Not while he looks
        // for more of it himself, or he would sell it to himself for whatever he would give; and not
        // before he has reckoned what it is worth to him, in his first week.
        if buys.is_none() && tf.seed_at[k] > 0.0 { offer(seed, tf.seed_at[k] as f64); }
    }
}

/// What each good has to fetch before the farms of a town would bring it, once a week.
pub(crate) fn least(look: &Look, lay: &Lay, tf: &mut TownFarm) { tf.least = (0..lay.goods.len() as u16).map(|k| otherwise(lay, tf, k).max(brought_for(look, lay, tf, k)).max(crate::breed::under_the_knife(look, lay, tf, k)) as f32).collect(); }

/// Pounds for the work without which a measure of something would not be at the market: the flail, the
/// milking, the knife, and the cart. Whoever is paid less for it leaves it in the rick, or the calf
/// with the cow.
fn brought_for(look: &Look, lay: &Lay, tf: &TownFarm, k: u16) -> f64 {
    let wage = tf.wage as f64;
    let g = &look.facts.goods[lay.goods[k as usize]];
    let cart = if g.travels == facts::Travels::OnFoot { 0.0 } else { tf.road as f64 * g.weight_t * (1.0 - tf.stays(k as usize)) };
    let flail = lay.crops.iter().filter(|c| c.gives[0].0 == k).map(|c| (c.hours[THRESHING] / c.yields.max(1e-6) * week::by_hand(lay, tf, THRESHING, 1.0)) as f64);
    // The commonest beast that gives it. The pail is for the milk: a goat is not milked for the handful of wool
    // that she leaves on the hedge, which nobody could buy while it was to pay for that.
    let milk = |h: &HerdLay| h.gives.iter().filter(|x| Some(x.0) != lay.ids.manure).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
    let milked = lay.herds.iter().enumerate().filter(|(_, h)| h.milked && milk(h) == Some(k)).flat_map(|(n, h)| h.gives.iter().filter(|x| x.0 == k).map(move |x| (tf.heads[n], (h.hours / (x.1 * tf.gives[n]).max(1e-6)) as f64)));
    let pail = milked.filter(|m| m.0 > 0.0).max_by(|a, b| a.0.total_cmp(&b.0)).map(|m| m.1 * look.given(&MILKING));
    let knife = (Some(k) == lay.ids.meat).then(|| look.given(&KILL_HOURS) * crate::plot::DEAD_WEIGHT);
    let hours = flail.fold(f64::INFINITY, f64::min);
    let hours = if hours.is_finite() { hours } else { pail.or(knife).unwrap_or(0.0) };
    hours * wage + cart
}

/// Pounds that a measure of something leaves on the farm that does not keep: made up into what does,
/// or fed in place of the cheapest corn.
fn otherwise(lay: &Lay, tf: &TownFarm, k: u16) -> f64 {
    let churned = lay.churns.iter().zip(&tf.made_worth).filter(|(c, _)| c.from == k).map(|(_, w)| *w as f64).fold(0.0, f64::max);
    let corn = lay.corn.iter().map(|(c, dry)| tf.price(*c) / *dry as f64).filter(|p| *p > 0.0).fold(f64::INFINITY, f64::min);
    let fed = lay.slops.iter().find(|s| s.0 == k).map_or(0.0, |s| if corn.is_finite() { corn * s.1 as f64 } else { 0.0 });
    churned.max(fed)
}

fn buys(look: &Look, town: TownId, tf: &TownFarm, purse: PurseId, store: StoreId, weekday: u8, out: &mut Tray) {
    let coin = (look.books.coin(purse) - Coin::from_f64(tf.bound as f64)).at_least_none();
    // A farm has its plough of the smith and pays when the corn is sold.
    let how = if !tf.trust.a_month.is_some() { market::NO_TRUST } else if coin.to_f64() > tf.outlay as f64 * look.given(&KEEP_WEEKS) { market::COIN_FIRST } else { market::TRUST_FIRST };
    for w in tf.wants.iter().filter(|w| w.day == weekday && w.worth > 0.0) {
        let lacks = w.amount as f64 - look.books.has(store, w.good).to_f64();
        if lacks <= 1e-6 { continue; }
        // The first of it is worth most: the plough that is missing, before the third spare.
        let step = |worth: f64, share: f64| (Price::from_f64(w.worth as f64 * worth), Amount::from_f64(lacks * share));
        let bid = Bid {
            who: Party::Farms(town),
            purse,
            store: Some(store),
            steps: [step(1.0, 0.4), step(0.8, 0.3), step(0.62, 0.2), step(0.45, 0.1)],
            spend: coin.share(look.given(&SPEND_SHARE)),
            days: how,
            pledge: None,
        };
        out.bid(town, look.facts.ware(Ware::Good(w.good)), bid);
    }
}

/// Hands for the whole year as far as there is work in the slackest month, and hands for
/// some weeks for the rest. At harvest those come from the town.
fn hires(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, purse: PurseId, out: &mut Tray) {
    // No more hands than can be paid until the coin of the next weeks is in; in corn, if there is
    // more of that than of coin ([`crate::hands`]).
    let has = look.books.coin(purse).to_f64() + crate::hands::corn_for_wages(look, lay, tf);
    let a_day = Coin::from_f64(has / look.given(&PAID_AHEAD_DAYS));
    for h in &tf.hire {
        let ware = look.facts.ware(Ware::Hours(h.trade));
        if !look.meets(town, ware) { continue; }
        // Those who are hired already do the best paid work. Whoever goes before the trade
        // meets again is asked for today, or his place would stand empty for a week.
        let stays = week::held(look, town, h.trade, look.day + 7);
        let mut held = stays;
        let mut open = h.steps;
        for s in &mut open {
            let n = held.min(s.1);
            s.1 -= n;
            held -= n;
        }
        let mut steady = (h.steady - stays).max(0.0);
        let mut long = [(Price::default(), Amount::NONE); 4];
        let mut short = long;
        for (n, s) in open.iter().enumerate() {
            let year = steady.min(s.1);
            steady -= year;
            long[n] = (Price::from_f64(s.0 as f64), Amount::from_f64(year as f64));
            short[n] = (Price::from_f64(s.0 as f64), Amount::from_f64((s.1 - year) as f64));
        }
        // No two promises run for the same time, or all of a country's hands would be free in
        // one week and again a year later.
        let luck = look.luck(tf.key, "hired for").nth(h.trade.0 as i64);
        let year = calendar::DAYS_IN_YEAR as f64 * luck.nth(0).between(0.7, 1.3);
        let season = look.given(&SEASON_JOB_DAYS) * luck.nth(1).between(0.7, 1.3);
        for (steps, days) in [(long, year), (short, season)] {
            if steps.iter().all(|s| s.1.is_none()) { continue; }
            out.bid(town, ware, Bid { who: Party::Farms(town), purse, store: None, steps, spend: a_day, days: days as i32, pledge: None });
        }
    }
}

/// The hands of a farm in an old country, on the evening on which it is laid out: as many as there is
/// work for in these weeks at the wage that is paid, those with work all the year round hired by the
/// year. The families' own hands are not among them.
pub(crate) fn keeps(f: &Fields, look: &Look, out: &mut Tray) {
    for (t, tf) in f.towns.iter().enumerate() {
        let town = TownId(t as u32);
        let Some(purse) = tf.purse.filter(|_| tf.alive) else { continue };
        for h in &tf.hire {
            let wage = cost::wage(look, town, h.trade) as f32;
            let whole: f32 = h.steps.iter().filter(|s| s.0 >= wage * 0.98).map(|s| s.1).sum();
            let steady = h.steady.min(whole);
            for (hours, days) in [(steady, calendar::DAYS_IN_YEAR as f64), (whole - steady, look.given(&SEASON_JOB_DAYS))] {
                let (hours, none) = (Amount::from_f64(hours as f64), (Price::default(), Amount::NONE));
                if hours.is_none() { continue; }
                let steps = [(Price::from_f64(wage as f64), hours), none, none, none];
                out.bid(town, look.facts.ware(Ware::Hours(h.trade)), Bid { who: Party::Farms(town), purse, store: None, steps, spend: look.books.coin(purse), days: days as i32, pledge: None });
            }
        }
    }
}

fn borrows(look: &Look, town: TownId, tf: &TownFarm, purse: PurseId, store: StoreId, out: &mut Tray) {
    if tf.borrow < 1.0 { return; }
    let ware = look.facts.ware(Ware::Loan(LoanKind::Safe));
    if !look.meets(town, ware) { return; }
    let patience = prices::patience(look, tf.key);
    let step = |rate: f64, share: f64| (Price::from_f64(patience * rate), Amount::from_f64(tf.borrow as f64 * share));
    // Corn if there is enough of it in the barn, or else the best of the ground.
    let pledge = match tf.best_ground {
        Some(tract) if tf.borrow > tf.barn_worth => books::Pledge::Ground(tract),
        _ => books::Pledge::Goods(store),
    };
    out.bid(town, ware, Bid {
        who: Party::Farms(town),
        purse,
        store: None,
        steps: [step(1.3, 0.4), step(1.0, 0.3), step(0.7, 0.2), step(0.5, 0.1)],
        spend: Coin::from_f64(tf.borrow as f64),
        // From one harvest to the next, and not from the same day for all.
        days: (300.0 * look.luck(tf.key, "borrowed for").between(0.8, 1.2)) as i32,
        pledge: Some(pledge),
    });
}
