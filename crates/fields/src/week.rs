//! What the farms of a town see to once a week, each town on a weekday of its own.
//!
//! They look at prices, count the work that is coming and what each hour of it would earn,
//! see how long the hay will last, send for what they need, and choose which wood to fell.
//! Tracts are only looked at here. What has to be done to them comes back as a list and is
//! done afterwards, in the order of the towns.

use crate::Fields;
use crate::dairy;
use crate::gather;
use crate::given::*;
use crate::grow;
use crate::hands;
use crate::held;
use crate::lay::*;
use crate::owners;
use crate::plot::*;
use crate::prices;
use crate::season;
use crate::seed;
use crate::soil::{self, SoilRules};
use crate::teams::{DEARLY, TEAMS_A_WEEK};
use crate::tools::*;
use crate::town::*;
use crate::winter;
use crate::yards;
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use books::{BookAct, Why};
use cost::roll::Roll;
use facts::Strays;
use rayon::prelude::*;

/// Rows of all tracts, to look at.
pub(crate) struct Rows<'a> {
    pub farms: &'a [Farm],
    pub ground: &'a [Ground],
    pub soils: &'a [Soil],
    pub slots: &'a [[Slot; SLOTS]],
    pub lives: &'a [Live],
    pub woods: &'a [Woods],
    pub lay: &'a Lay,
}

/// The week's look of the towns whose day it is; or of all of them, and the month's, on the evening
/// on which an old country is laid out.
pub(crate) fn rounds(f: &mut Fields, look: &Look, tray: &mut Tray, all: bool) {
    let day = look.day.0;
    // 0 not today, 1 the week's look, 2 the month's as well.
    let turn = |tf: &TownFarm| -> u8 {
        let own = tf.key.0;
        if tf.alive && all { return 2; }
        if !tf.alive || (day + (own % 7) as i32).rem_euclid(7) != 0 { return 0; }
        if (day.div_euclid(7) + ((own >> 16) % 4) as i32).rem_euclid(4) == 0 { 2 } else { 1 }
    };
    let turns: Vec<u8> = f.towns.iter().map(turn).collect();
    let mut lists: Vec<Vec<u32>> = vec![Vec::new(); turns.len()];
    for (i, t) in f.town_of.iter().enumerate() {
        if turns.get(*t as usize).is_some_and(|t| *t > 0) { lists[*t as usize].push(i as u32); }
    }
    let Fields { farms, ground, soils, slots, lives, woods, towns, lay, .. } = &mut *f;
    let rows = Rows { farms: &*farms, ground: &*ground, soils: &*soils, slots: &*slots, lives: &*lives, woods: &*woods, lay: &*lay };
    let rows = &rows;
    let done: Vec<(Tray, Vec<Change>)> = towns
        .par_iter_mut()
        .enumerate()
        .zip(&lists)
        .filter(|((t, _), _)| turns[*t] > 0)
        .map(|((t, tf), list)| week(look, rows, TownId(t as u32), tf, list, turns[t] == 2, all))
        .collect();
    let rules = SoilRules::of(look.givens);
    for (t, changes) in done {
        tray.join(t);
        for c in changes { change(f, &rules, c); }
    }
}

fn change(f: &mut Fields, rules: &SoilRules, c: Change) {
    match c {
        Change::Fell { tract, rows, age, ha } => {
            crate::afield::felled(f, tract, ha);
            let w = &mut f.woods[tract as usize];
            let ages = if rows { &mut w.rows } else { &mut w.ages };
            let ha = ha.min(ages[age]);
            ages[age] -= ha;
            // A wood that is felled comes up again from its stumps and seeds. Whether it is
            // left to do so is decided on the tract's own day.
            ages[0] += ha;
        }
        Change::Hunt { tract, share } => f.lives[tract as usize].wild *= 1.0 - share,
        Change::Fish { tract, tonnes } => {
            let l = &mut f.lives[tract as usize];
            l.fish = (l.fish - tonnes).max(0.0);
        }
        Change::Spread { tract, share } => {
            let i = tract as usize;
            let ha = tilled(&f.ground[i]).max(0.1);
            let farm = &mut f.farms[i];
            let s = &mut f.soils[i];
            for (d, share) in farm.feeds.iter_mut().zip(share) {
                let tonnes = d.tonnes * share;
                d.tonnes -= tonnes;
                let Some(lay) = f.lay.dressings.get(d.what as usize).filter(|_| tonnes > 0.0) else { continue };
                let kg = lay.holds.map(|kg| tonnes * kg / ha);
                match lay.does {
                    Dresses::Sweetens => s.sweet += (1.0 - s.sweet) * share,
                    Dresses::Dungs => soil::dungs(rules, s, kg.map(|x| x as f64)),
                    Dresses::Feeds => for j in 0..3 { s.food[j] += kg[j]; },
                }
            }
        }
    }
}

/// The year's work of a town by job and month, and what is coming in the next four weeks
/// with what an hour of it earns.
#[derive(Default)]
struct Work {
    /// Hand hours on ground level enough for machines, by job and month.
    year: [[f32; 12]; JOBS],
    /// Hours of hands that are left when the machines have done their share, by month.
    hands: [f32; 12],
    coming: Vec<(f32, f32)>,
    /// The same on the ground that families work for themselves, and all their hours of a year.
    small: Vec<(f32, f32)>,
    small_year: f32,
}

const AHEAD: i32 = 28;

/// `first` is the evening on which an old country is laid out.
fn week(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], monthly: bool, first: bool) -> (Tray, Vec<Change>) {
    let mut out = Tray::new();
    let mut changes = Vec::new();
    prices::look_round(look, rows.lay, town, tf, monthly);
    crate::feed::lived(look, rows.lay, town, tf);
    whole(look, rows, tf, list);
    crowds(look, rows, town, tf, list);
    let mut work = count_work(look, rows, town, tf, list);
    for job in 0..JOBS {
        let steady = if matches!(job, BEASTS | CARTING | FELLING | OTHER) { (tf.need[job] + tf.small.need[job]) * DAYS as f32 } else { 0.0 };
        tf.yearly[job] = work.year[job].iter().sum::<f32>() + steady;
    }
    tf.comes = when_it_comes(rows, list);
    tf.stands.fill(0.0);
    for s in list.iter().flat_map(|i| &rows.slots[*i as usize]).filter(|s| !s.is_free()) { tf.stands[s.crop as usize] += s.stands; }
    tf.wants.clear();
    dairy::plan(look, rows, town, tf, list);
    keep_back(look, rows, town, tf, list);
    seed::week(look, rows, town, tf, list, &mut out);
    if first { as_ever(look, rows.lay, town, tf, &work, &mut out); }
    send_for_machines(look, rows.lay, town, tf, &work);
    spread(look, rows, town, tf, list, &mut out, &mut changes);
    gather::woods(look, rows, town, tf, list, &mut changes);
    gather::pay_the_state(look, rows, town, tf, list, &mut out);
    gather::game(look, rows, town, tf, list, &mut changes);
    yards::plan(look, rows, town, tf, list, monthly, &mut out, &mut changes);
    crate::spades::week(look, rows.lay, town, tf);
    hands::pays(look, rows.lay, town, tf, &mut out);
    let mut notary = owners::Notary::of(town);
    held::week(look, rows, town, tf, list, std::mem::take(&mut work.small), work.small_year, monthly, &mut notary, &mut out);
    hire(look, rows, town, tf, work);
    for w in &mut tf.wants { w.day = prices::market_day(look, town, look.facts.ware(facts::Ware::Good(w.good))); }
    tf.wants.sort_by_key(|w| w.good);
    crate::sell::least(look, rows.lay, tf);
    tell(look, rows, town, tf, list, &mut out);
    winter::tell(look, town, tf, &mut out);
    if monthly {
        owners::law_of_commons(look, rows, town, tf, list);
        owners::month(look, rows.lay, town, tf, &mut notary, &mut out);
    }
    // Families let ground to the farms in any week, and it is off their own by now: with the paper of the month alone three in four of them had neither ground nor rent.
    notary.write(look, tf, &mut out);
    (out, changes)
}

/// Sums over the town's tracts.
fn whole(look: &Look, rows: &Rows, tf: &mut TownFarm, list: &[u32]) {
    let (mut ha, mut road, mut rent, mut hours, mut km) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let lay = rows.lay;
    let cart = lay.cart_way.and_then(|k| look.board.rates.by_kind.get(k)).map_or(0.0, |r| r.tonne_km);
    for i in list {
        let i = *i as usize;
        let here = farmed(&rows.ground[i]) as f64;
        ha += here;
        let r = rows.farms[i].road;
        road += here * r.tonne as f64;
        km += here * r.km as f64;
        // With a cart all the way; or less, where a better way makes it so much cheaper than a
        // cart on a worn track.
        let by_cart = r.km as f64 * lay.cart_crew + lay.cart_load;
        hours += here * if cart > 0.0 { by_cart.min(r.tonne as f64 / cart * lay.cart_crew) } else { by_cart };
        rent += here * rows.farms[i].rent.max(0.0) as f64;
    }
    tf.farmed_ha = ha as f32;
    tf.road = (road / ha.max(1e-6)) as f32;
    tf.road_km = (km / ha.max(1e-6)) as f32;
    tf.road_h = (hours / ha.max(1e-6)) as f32;
    tf.rent = (rent / ha.max(1e-6)) as f32;
    let earns = |i: u32| farmed(&rows.ground[i as usize]) * rows.farms[i as usize].rent.max(0.0);
    tf.best_ground = list.iter().copied().filter(|i| earns(*i) > 0.0).max_by(|a, b| earns(*a).total_cmp(&earns(*b)).then(b.cmp(a))).map(TractId);
}

/// How much of a hand hour is left of a job when the town's tool has taken its share.
pub(crate) fn by_hand(lay: &Lay, tf: &TownFarm, job: usize, level: f32) -> f32 {
    let one = |tool: Tool| match lay.helpers.get(tool.helper as usize) {
        Some(h) => 1.0 - h.share * level * (1.0 - h.mind / tool.does).max(0.0) * tf.drawn[job],
        None => 1.0,
    };
    tf.using(job).map(|(tool, part)| part * one(tool)).sum()
}

/// What a measure leaves a farmer after the road, at the town's own view of the price. The
/// road is paid for as much of it as goes there.
pub(crate) fn net(look: &Look, lay: &Lay, tf: &TownFarm, k: u16, road: f32) -> f64 { net_of(look, lay, tf, k, road, tf.price(k)) }

/// The same at another price than he believes in today.
pub(crate) fn net_of(look: &Look, lay: &Lay, tf: &TownFarm, k: u16, road: f32, price: f64) -> f64 {
    let g = &look.facts.goods[lay.goods[k as usize]];
    let way = if g.travels == facts::Travels::OnFoot { 0.0 } else { road as f64 * g.weight_t * (1.0 - tf.stays(k as usize)) };
    (price - way).max(0.0)
}

/// The same of what comes off a beast or a field, some of which may be made up at the farm.
fn leaves(look: &Look, lay: &Lay, tf: &TownFarm, k: u16, road: f32) -> f64 {
    let sweet = net(look, lay, tf, k, road);
    match lay.churns.iter().position(|c| c.from == k) {
        Some(n) => maths::lerp(sweet, (tf.made_worth[n] as f64).max(0.0), tf.churned[n] as f64),
        None => sweet,
    }
}

fn count_work(look: &Look, rows: &Rows, town: TownId, tf: &TownFarm, list: &[u32]) -> Work {
    let lay = rows.lay;
    let one_more = crate::feed::one_more(look, lay, town, tf);
    let mut w = Work::default();
    let rules = SoilRules::of(look.givens);
    let today = look.day.of_year();
    let (sow_days, reap_days) = (look.given(&SOW_DAYS) as i32, look.given(&REAP_DAYS) as f32);
    let month = |day: i32| (day.rem_euclid(DAYS) * 12 / DAYS) as usize;
    let ahead = AHEAD as f32;
    let opens_ahead = look.given(&OPENS_AHEAD) as i32;
    let months_ahead = (opens_ahead / 30).max(1);
    let more = 1.0 + look.given(&SMALL_HOURS) as f32;
    let keeps = crate::digs::Keeps::of(look.givens);
    for i in list {
        let i = *i as usize;
        let level = lay.place[i].level;
        let road = rows.farms[i].road.tonne;
        let g = &rows.ground[i];
        // Ploughland on which nothing stands.
        let free = (g[PLOUGH] - rows.slots[i][..FIELDS_KEPT].iter().map(Slot::takes).sum::<f32>()).max(0.0);
        // Pounds that the corn on it is worth, and hectares sown.
        let (mut corn_worth, mut sown) = (0.0f64, 0.0f32);
        for (n, s) in rows.slots[i].iter().enumerate().filter(|(_, s)| !s.is_free() && s.ha > 0.01) {
            let crop = &lay.crops[s.crop as usize];
            let own = if n == COPPICE { 0.0 } else { s.families(n < FIELDS_KEPT, rows.farms[i].own) };
            let ours = 1.0 - own;
            let hand = |job: usize| crop.hours[job] * by_hand(lay, tf, job, level);
            // Of a hectare still to be sown, so much is not opened yet.
            let meant = s.meant(&rows.farms[i], g);
            let open = (1.0 - (s.opened[0] + s.opened[1]) / if s.stage == Stage::Sowing { s.todo } else { meant }.max(0.01)).clamp(0.0, 1.0);
            let sows = hand(PLOUGHING) * open + hand(SOWING);
            let reaps = hand(REAPING) + hand(LIFTING) + hand(PICKING) + hand(HAYING);
            let minds = hand(WEEDING) + hand(WATERING);
            let yearly = crop.cover == PLOUGH;
            let long = days_between(s.sow, s.reap);

            // The whole year, for machines and for steady hands. As it is on this tract.
            let (sow, reap) = (s.sow as i32, s.reap as i32);
            w.year[SOWING][month(sow)] += crop.hours[SOWING] * s.ha * level;
            for job in [REAPING, LIFTING, PICKING, HAYING] { w.year[job][month(reap)] += crop.hours[job] * s.ha * level; }
            w.hands[month(sow)] += hand(SOWING) * s.ha * ours;
            // The ground is opened in the months before.
            for m in 0..months_ahead {
                let at = month(sow - sow_days / 2 - m * 30);
                w.year[PLOUGHING][at] += crop.hours[PLOUGHING] * s.ha * level / months_ahead as f32;
                w.hands[at] += hand(PLOUGHING) * s.ha * ours / months_ahead as f32;
            }
            w.hands[month(reap)] += reaps * s.ha * ours;
            w.small_year += (hand(PLOUGHING) + hand(SOWING) + reaps + minds + hand(THRESHING)) * s.ha * own * more;
            let months = (long / 30).max(1);
            for m in 0..months {
                let at = month(sow + m * 30);
                for job in [WEEDING, WATERING] { w.year[job][at] += crop.hours[job] * s.ha * level / months as f32; }
                w.hands[at] += minds * s.ha / months as f32 * ours;
            }
            for m in 0..4 {
                let at = month(reap + 15 + m * 30);
                w.year[THRESHING][at] += crop.hours[THRESHING] * s.ha / 4.0;
                w.hands[at] += hand(THRESHING) * s.ha / 4.0 * ours;
            }

            // What stands or will stand, and what a tonne of it leaves.
            let works = rows.farms[i].works(tilled(g));
            let share = if yearly { s.ha / g[PLOUGH].max(0.1) } else { 0.0 };
            let tonnes = if s.stage == Stage::Ripe { s.gives as f64 } else { grow::stands_for(&rules, lay, look.day, i, works, &rows.soils[i], s, tf, share).0 };
            // Nobody knows in spring how much will lie there when it is ripe. When it is, he sees it.
            let price = |k: u16| if s.stage == Stage::Ripe { one_more[k as usize] } else { tf.price(k) };
            let worth: f64 = tonnes * crop.gives.iter().map(|(k, n)| net_of(look, lay, tf, *k, road, price(*k)) * *n as f64).sum::<f64>();
            if yearly {
                sown += s.ha;
                if !crop.rests { corn_worth += worth * s.ha as f64; }
            }
            let full = tonnes as f32 / crop.yields.max(1e-6);
            let heavy = 0.4 + 0.6 * full;
            let thresh = hand(THRESHING) * full;

            // Hours in the next four weeks, and all that are still to come before it is sold.
            let to_reap = (reap - today).rem_euclid(DAYS);
            let reap_now = if to_reap < AHEAD { ((AHEAD - to_reap) as f32 / reap_days).min(1.0) } else { 0.0 };
            let opens = s.opening(today, sow_days, opens_ahead).map_or(0.0, |waits| (ahead / waits as f32).min(1.0));
            let whole = sows + minds + reaps * heavy + thresh;
            let (hours, rest) = match s.stage {
                Stage::Bare => {
                    let begins = s.opens_in(today, sow_days);
                    let part = ((AHEAD - begins) as f32 / sow_days as f32).clamp(0.0, 1.0);
                    (s.ha * (hand(SOWING) * part + hand(PLOUGHING) * open * opens.max(part)), whole)
                }
                Stage::Sowing => (s.todo * sows, whole),
                Stage::Growing => {
                    let left = 1.0 - s.season();
                    (s.stands * (minds * ahead.min(long as f32) / long as f32 + reaps * heavy * reap_now), minds * left + reaps * heavy + thresh)
                }
                Stage::Ripe => (s.todo * reaps * heavy, reaps * heavy + thresh),
            };
            // And of winter corn the ground for the next, while the last still stands. What stands is whose seed it was, but the ground is opened by those who hold it today.
            let next = if yearly && matches!(s.stage, Stage::Growing | Stage::Ripe) { meant.min(free) * hand(PLOUGHING) * open * opens } else { 0.0 };
            for (hours, rest, own) in [(hours, rest, own), (next, whole, rows.farms[i].own)].into_iter().filter(|h| h.0 > 0.0) {
                let pays = worth as f32 / rest.max(0.1);
                w.coming.push((pays, hours / ahead * (1.0 - own)));
                if own > 0.0 { w.small.push((pays / more, hours / ahead * own * more)); }
            }
        }
        // Ditches are cleared and water is lifted out of the fens all the year round, before the corn is lost.
        let [scours, lifts] = keeps.hours(&rows.farms[i], lay.place[i].low);
        if scours + lifts > 0.0 {
            let own = rows.farms[i].own;
            let hands = scours + lifts * by_hand(lay, tf, WATERING, 1.0);
            for m in 0..12 {
                w.year[WATERING][m] += lifts / 12.0;
                w.hands[m] += hands / 12.0 * (1.0 - own);
            }
            w.small_year += hands * own * more;
            let pays = corn_worth as f32 / hands.max(1.0);
            w.coming.push((pays, hands / DAYS as f32 * (1.0 - own)));
            if own > 0.0 { w.small.push((pays / more, hands / DAYS as f32 * own * more)); }
        }
        // The ground at rest, in the months in which weeds grow. An hour there is worth what they would
        // take from the corn of the years to come.
        let bare = (g[PLOUGH] - sown).max(0.0);
        let hours = look.given(&FALLOW_HOURS) as f32 * bare;
        if hours < 1.0 { continue; }
        let own = rows.farms[i].own;
        let hand = by_hand(lay, tf, PLOUGHING, level);
        let warm = |m: usize| lay.warmth[i][m] >= grow::STIRS_C;
        let months = (0..12).filter(|m| warm(*m)).count().max(1) as f32;
        for m in (0..12).filter(|m| warm(*m)) {
            w.year[PLOUGHING][m] += hours * level / months;
            w.hands[m] += hours * hand / months * (1.0 - own);
        }
        w.small_year += hours * hand * own * more;
        if warm(look.day.month().0 as usize) {
            let pays = (rules.weeds * corn_worth) as f32 / (hours * hand).max(1.0);
            let a_day = hours * hand / (months * rate::MONTH as f32);
            w.coming.push((pays, a_day * (1.0 - own)));
            if own > 0.0 { w.small.push((pays / more, a_day * own * more)); }
        }
    }
    w
}

/// The day of the year on which most of each good comes in. Straw comes with its corn.
fn when_it_comes(rows: &Rows, list: &[u32]) -> Vec<u16> {
    let mut most = vec![(0.0f32, NONE); rows.lay.goods.len()];
    for i in list {
        for s in rows.slots[*i as usize].iter().filter(|s| !s.is_free()) {
            let crop = &rows.lay.crops[s.crop as usize];
            for (k, n) in &crop.gives {
                let tonnes = s.ha * crop.yields * n;
                if tonnes > most[*k as usize].0 { most[*k as usize] = (tonnes, s.reap); }
            }
        }
    }
    // Wood is cut all year round, whatever a coppice brings in on its day.
    let ids = &rows.lay.ids;
    for k in [ids.timber, ids.firewood, ids.bark].into_iter().flatten() { most[k as usize].1 = NONE; }
    most.into_iter().map(|m| m.1).collect()
}

/// What a dry tonne of hay and one of corn may cost before the beasts that eat it bring less
/// than their keep, over all herds of the town by what they eat. And for each herd that lives
/// on corn, what part of it is worth its feed at today's prices: a farmer feeds a pig as he
/// would feed anybody, for what it brings.
///
/// `bare` says for how many months of a year no grass grows.
pub(crate) fn what_beasts_bear(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, bare: f32) -> [f64; 2] {
    let wage = tf.wage as f64;
    let mut worth = vec![0.0f64; lay.goods.len()];
    for (k, w) in worth.iter_mut().enumerate() {
        let g = &look.facts.goods[lay.goods[k]];
        let way = if g.travels == facts::Travels::OnFoot { 0.0 } else { tf.road as f64 * g.weight_t * (1.0 - tf.stays(k)) };
        // Corn that will be worth more next year is not given to a pig because nobody gives anything for it this week.
        *w = (prices::now(look, lay, town, tf, k as u16).max(tf.keeps[k] as f64) - way).max(0.0);
    }
    for (n, c) in lay.churns.iter().enumerate() {
        let w = &mut worth[c.from as usize];
        *w = maths::lerp(*w, tf.made_worth[n] as f64, tf.churned[n] as f64);
    }
    let each = |list: &[(u16, f32)]| list.iter().map(|(k, dry)| worth[*k as usize] / *dry as f64).filter(|p| *p > 0.0).fold(f64::INFINITY, f64::min);
    tf.fodder = crate::feed::to_be_had(look, lay, town, tf);
    let costs = [each(&lay.rough), crate::feed::last_of_it(lay, tf, |k| worth[k as usize])].map(|p| if p.is_finite() { p } else { 0.0 });
    let (mut bears, mut eaten) = ([0.0f64; 2], [0.0f64; 2]);
    for (h, herd) in lay.herds.iter().enumerate() {
        let of = |list: &[(u16, f32)]| list.iter().map(|(k, n)| worth[*k as usize] * *n as f64).sum::<f64>();
        let killed = of(&herd.killed) - herd.weight as f64 * look.given(&KILL_HOURS) * wage;
        let rears = tf.rears[h] as f64;
        let born = herd.born as f64 * look.given(&YOUNG_LIVE) * tf.meat[h] as f64;
        let (gives, young) = (of(&herd.gives) * tf.gives[h] as f64, born * (rears * worth[herd.good as usize].max(killed) + (1.0 - rears) * of(&herd.calf)));
        let brings = gives + young - herd.hours as f64 * wage;
        // Dry tonnes a year from the barn: as hay while no grass grows, and as corn.
        let whole = herd.eats_with(tf.rears[h]);
        let eats = [whole * herd.grass * bare / 12.0, whole * (1.0 - herd.grass)].map(f64::from);
        // Whoever keeps a beast on grass gives it corn as well, as long as that costs less than what he would lose without it.
        let on_grass = (!herd.shed && herd.grass < 1.0).then(|| crate::feed::without_corn(look, herd, whole as f64, costs[1], worth[herd.good as usize].max(killed).max(0.0) * tf.meat[h] as f64, gives, young.max(0.0)));
        if let Some([loses, pays]) = on_grass {
            let feeds = if pays > 0.0 { (loses / pays).min(1.0) as f32 } else { 1.0 };
            tf.feeds[h] += (feeds - tf.feeds[h]) * prices::A_WEEK;
        }
        for n in 0..2 {
            if eats[n] <= 1e-3 { continue; }
            // What is left for one when the other is paid. Of corn a beast on grass bears what it saves him, and it costs him no more than that.
            let left = match on_grass {
                Some([loses, _]) if n == 1 => loses / eats[1],
                Some([loses, pays]) => ((brings - pays.min(loses)) / eats[0]).max(0.0),
                None => ((brings - eats[1 - n] * costs[1 - n]) / eats[n]).max(0.0),
            };
            bears[n] += left * eats[n] * tf.heads[h] as f64;
            eaten[n] += eats[n] * tf.heads[h] as f64;
            if n == 1 && herd.shed && costs[1] > 0.0 {
                let pays = (left / costs[1]).min(1.0) as f32;
                let was = tf.pays[h];
                tf.pays[h] = if pays >= 1.0 && was > 0.97 { 1.0 } else { was + (pays - was) * prices::A_WEEK };
            }
        }
    }
    [0, 1].map(|n| if eaten[n] > 0.0 { bears[n] / eaten[n] } else { 0.0 })
}

/// How much of a year's crop the town would take at today's price. A farmer sees what stands in
/// his neighbours' fields. When a rich man has paid a pound for a pound of tea, he does not
/// reckon that the next hundred tonnes will fetch as much: all together get no more for them
/// than the town spends on it now. And where they have all left their corn, and eat what lies in the barns, he sees that as well:
/// the few who sow get as much between them as the town spends on it now. Only the first was looked at once, so in a cool country with
/// two harvests in the barns corn stayed cheap for three years while a fifth less was reaped than eaten, and was gone in the fourth.
///
/// What the carts bring counts as well, for it is brought next year too: a town that has always lived on the corn of its neighbours lacks none.
/// As long as that was left out, every farmer round such a town held tea for five times as dear as it was, and a kept tonne of groundnuts
/// for two and a half times what it fetched, with people hungry beside full barns.
///
/// And of what nobody uses all of them together sell no more than one of them might.
fn crowds(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32]) {
    let lay = rows.lay;
    let mut bears = vec![0.0f64; lay.goods.len()];
    // On how many farms each of them grows.
    let mut grown_by = vec![0u32; lay.goods.len()];
    let live = look.given(&YOUNG_LIVE);
    let (rules, again) = (SoilRules::of(look.givens), look.given(&SAME_AGAIN));
    for i in list.iter().map(|i| *i as usize) {
        let g = &rows.ground[i];
        let works = rows.farms[i].works(tilled(g));
        let sown = rows.farms[i].plan.iter().filter(|p| p.0 != NONE).map(|(c, share)| (*c, (g[PLOUGH] * share) as f64, 1.0 - again * *share as f64));
        let stands = rows.slots[i].iter().filter(|s| !s.is_free() && lay.crops[s.crop as usize].cover != PLOUGH).map(|s| (s.crop, s.ha as f64, 1.0));
        // What his neighbours' fields really bear, and not what such a crop bears in good ground: by that they grew twice the maize that they did, and nobody
        // thought that it would fetch what it cost him.
        for (c, ha, less) in sown.chain(stands) {
            let tonnes = soil::bears(&rules, lay, i, works, &rows.soils[i], c as usize, tf.yields[c as usize] as f64).tonnes * less * ha;
            for (k, n) in lay.crops[c as usize].leaves(tonnes, ha) {
                bears[k as usize] += n;
                grown_by[k as usize] += u32::from(n > 0.0);
            }
        }
        for b in rows.lives[i].herds.iter().filter(|b| b.kind != NONE) {
            let herd = &lay.herds[b.kind as usize];
            // As many as there are to be, not only those that graze there yet.
            let heads = b.heads.max(b.want);
            let all_born = (heads * herd.born * tf.meat[b.kind as usize]) as f64 * live;
            let born = all_born * tf.rears[b.kind as usize] as f64;
            for (k, n) in &herd.gives { bears[*k as usize] += (heads * n * tf.gives[b.kind as usize]) as f64; }
            for (k, n) in &herd.killed { bears[*k as usize] += born * *n as f64; }
            for (k, n) in &herd.calf { bears[*k as usize] += (all_born - born) * *n as f64; }
            bears[herd.good as usize] += born;
        }
    }
    // What is made up at the farm comes to town as something else.
    for (n, c) in lay.churns.iter().enumerate() {
        let made = bears[c.from as usize] * tf.churned[n] as f64;
        bears[c.from as usize] -= made;
        for (k, n) in &c.gives { bears[*k as usize] += made / c.each.max(1e-6) as f64 * *n as f64; }
    }
    let known_for = prices::known_for(look, tf);
    let weeks = tf.began.map_or(0.0, |b| (look.day - b) as f64 / 7.0);
    for (k, bears) in bears.into_iter().enumerate() {
        let line = prices::line(look, town, look.facts.ware(facts::Ware::Good(lay.goods[k])));
        let a_year = |month: ByMonth<f64>| month.0 * (rate::MONTHS_IN_YEAR / known_for);
        // What somebody would have to lie in his store is no use of a year: he wants it once ([`board::WareLine::needed_for_years`]).
        let lacks = line.map_or(0.0, |l| a_year(l.needed_for_years()));
        // And what the beasts of families eat of their own, of which the books know nothing: it is in what the fields bear, and lies in the ricks and the bins. Without the
        // seed, which is in neither.
        let bins = a_year(ByMonth::of(tf.small.bin_of(lay, k as u16)[1] as f64));
        // The books and the bins are not counted on the same hour: of what is only sown a crumb below nought can be left.
        let takes = (line.map_or(0.0, |l| a_year(l.used.to_f64().max((l.used + l.went - l.came).to_f64()))) + lacks + bins).max(0.0);
        let brings = line.map_or(0.0, |l| a_year((l.came - l.went).to_f64()));
        // Hay is eaten in the winter and plums in the week in which they fall, so a month says little of the year, and it is the mean of the
        // last that counts, or of the weeks that there have been. What the plan of the first day has for a year nobody has lived, so it counts for no more
        // than a month beside them.
        let begins = tf.goes[k] < 0.0 || known_for < 0.9;
        let year = |was: f32, now: f64| if begins { now } else { was as f64 + (now - was as f64) / (weeks + 4.0).min(DAYS as f64 / 7.0) };
        let (goes, carts, in_vain) = (year(tf.goes[k], takes), year(tf.carts[k], brings), year(tf.in_vain[k], lacks));
        (tf.goes[k], tf.carts[k], tf.in_vain[k]) = (goes as f32, carts as f32, in_vain as f32);
        // What will still lie there of the last harvest comes to market beside the next.
        let lies = &tf.lies[k];
        let over = if lies.every > 0.0 && lies.weeks.is_finite() { (lies.weeks - lies.until).max(0.0) * 7.0 / DAYS as f64 * goes } else { 0.0 };
        let own = bears + over;
        let share = if goes <= 0.0 && grown_by[k] > 0 {
            // Nobody here has ever used any of it or asked for it. It may find one buyer, and not one for each farm that grows it: as long as each took it that he would sell all of his at the
            // full price, four thousand settlers without a loom had more mulberries than maize, and starved.
            1.0 / grown_by[k] as f64
        } else if !(goes > 0.0 && bears > 0.0) {
            1.0
        } else if own >= goes {
            goes / own
        } else if lies.every > 0.0 && !tf.made_too[k] {
            goes / (own + carts.max(0.0)).min(goes)
        } else {
            // Of wood, milk and fish more comes from elsewhere than from these fields, and of oil and cake from the mills.
            1.0
        };
        // The town spends as much on the little there is as on plenty. But what was lacking at a penny is not lacking at a pound: whoever goes without
        // buys of it only as far as he has offered, and nobody pays more than the keenest of them. As long as all that was asked for
        // in vain counted as sold, cotton at eight pounds a tonne was reckoned at sixty thousand where one rich buyer would have taken
        // any amount at eight, and the field was let for what a town is worth. How long the barns last is another question, and there
        // those who go without count with all that they want: whoever put this figure in the place of that one kept too little corn.
        let fetches = if share <= 1.0 {
            share
        } else {
            let (sold, now) = ((goes - in_vain).max(0.0), line.and_then(|l| l.price.or(l.slow)).map_or(0.0, Price::to_f64));
            let buys = |dearer: f64| sold / dearer + line.map_or(0.0, |l| l.lacking_at(ByYear::of(in_vain).kept(), now * dearer).0);
            let (mut lo, mut hi) = (1.0, share);
            for _ in 0..24 { let mid = maths::sqrt(lo * hi); if buys(mid) > goes / share { lo = mid } else { hi = mid } }
            hi
        };
        tf.crowd[k] += (share as f32 - tf.crowd[k]) * prices::A_WEEK;
        tf.fetches[k] += (fetches as f32 - tf.fetches[k]) * prices::A_WEEK;
    }
}

/// Which part of the young is brought up. A calf costs its keep for three years before it is a cow
/// or an ox, and fetches something at the butcher's in five weeks. So the more a grown beast brings
/// beside its keep, the more of them are kept; and never fewer than take the place of the old ones.
fn rear(look: &Look, lay: &Lay, tf: &mut TownFarm, winter: f32, hay: f64) {
    let (wage, own) = (tf.wage as f64, prices::patience(look, tf.key));
    let live = look.given(&YOUNG_LIVE);
    for (h, herd) in lay.herds.iter().enumerate() {
        if herd.calf.is_empty() || tf.heads[h] <= 0.0 { continue; }
        let dead = |list: &[(u16, f32)]| list.iter().map(|(k, n)| tf.price(*k) * *n as f64).sum::<f64>();
        let years = look.facts.herds[herd.id].grown_years;
        // By what one will bring that is born today, and not by what one brings today ([`crate::breed`]).
        let grown = (tf.breed[h].hopes as f64).max(dead(&herd.killed)) * tf.meat[h] as f64 * maths::exp(-own * years);
        // Hay at no more than the herds would give for it, and grass at what it leaves on the ground.
        let hay_t = lay.ids.hay.map_or(0.0, |k| tf.price(k)).min(hay.max(0.0));
        let eats = (herd.brood / herd.born.max(1e-6) * herd.own) as f64;
        let keep = eats * (winter as f64 * hay_t + (1.0 - winter as f64) * look.given(&GRASS_IS_HAY) * hay_t) + herd.hours as f64 * look.given(&REAR_HOURS) * years * wage;
        let gains = (grown - keep - dead(&herd.calf) * tf.meat[h] as f64) / grown.max(1e-9);
        let least = herd.least_reared(live as f32);
        // No two farmers have the same grass: not all of them rear at the first penny.
        let want = least + (1.0 - least) * (gains / 0.5).clamp(0.0, 1.0) as f32;
        tf.rears[h] += (want - tf.rears[h]) * 7.0 / DAYS as f32;
    }
}

/// Hay for the winter, corn for the horses, a month of whatever the machines burn. What is
/// short is sent for.
fn keep_back(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32]) {
    let lay = rows.lay;
    let store = tf.store;
    let has = |g: GoodId| store.map_or(0.0, |s| look.books.has(s, g).to_f64() as f32);
    tf.hold.iter_mut().chain(&mut tf.held_at).for_each(|h| *h = 0.0);

    // Months without grass between now and the next hay, on the tract that has most beasts; and will
    // it have stopped growing before a herd that is too large could be brought down?
    let hay_in = lay.ids.hay.map_or(NONE, |k| tf.comes[k as usize]);
    let until = if hay_in == NONE { 365 } else { (hay_in as i32 - look.day.of_year()).rem_euclid(DAYS).max(14) };
    let heads = |i: usize| rows.lives[i].herds.iter().filter(|h| h.kind != NONE).map(|h| h.heads * lay.herds[h.kind as usize].eats_with(tf.rears[h.kind as usize])).sum::<f32>();
    let typical = list.iter().map(|i| *i as usize).max_by(|a, b| heads(*a).total_cmp(&heads(*b)).then(b.cmp(a)));
    let months = until as f32 / rate::MONTH as f32;
    let rests = |i: usize, m: usize| {
        let m = (look.day.month().0 as usize + m) % 12;
        (grass_grows(lay.warmth[i][m], lay.rain[i][m], lay.place[i].wet) as f64) < look.given(&GRASS_STOPS)
    };
    let bare: f32 = typical.map_or(0.0, |i| (0..months.ceil() as usize).filter(|m| rests(i, *m)).count() as f32);
    let ends = typical.is_some_and(|i| (0..=(look.given(&KILLED_OFF_DAYS) / rate::MONTH) as usize).any(|m| rests(i, m)));
    let bears = what_beasts_bear(look, lay, town, tf, typical.map_or(0.0, |i| lay.place[i].winter * 12.0));
    let (mut grass, mut paid, mut all) = (0.0f32, 0.0f32, 0.0f32);
    for (h, herd) in lay.herds.iter().enumerate() {
        let eats = tf.heads[h] * herd.eats_with(tf.rears[h]);
        // Sties and hen houses have their own bins, and no hay.
        if !herd.shed { grass += eats * herd.grass / 12.0; }
        let corn = eats * (1.0 - herd.grass);
        all += corn * if herd.shed { 1.0 } else { tf.feeds[h] };
        paid += corn * if herd.shed { tf.pays[h] } else { tf.feeds[h] };
    }
    // Will the barn carry them to the next grass?
    let ready: f32 = lay.rough.iter().map(|(k, dry)| (has(lay.goods[*k as usize]) + tf.to_come(lay, *k)[0] as f32) * dry).sum();
    tf.winters.bare = bare;
    winter::week(look, rows, tf, list, grass * bare, ready, ends);
    let grass = grass * tf.winters.carries;
    let winter = typical.map_or(0.0, |i| lay.place[i].winter);
    crate::breed::week(look, lay, town, tf, winter as f64, bears[0]);
    rear(look, lay, tf, winter, bears[0]);
    // Corn for as many of them as are worth it.
    let corn = tf.corn_a_day * rate::MONTH as f32 * if all > 0.0 { paid / all } else { 1.0 };
    // And for those of the families whose own bin does not last.
    let corn = corn + tf.small.lacks * rate::MONTH as f32;
    let bin = look.given(&THRESHED_WEEKS) as f32 * 7.0 / rate::MONTH as f32;
    let fodder = |tf: &mut TownFarm, list: &[(u16, f32)], a_month: f32, months: f32, bears: f64| {
        // What lies in the ricks will be there when it is wanted. Threshed there has to be
        // some weeks of it.
        let ricks: f32 = list.iter().map(|(k, dry)| tf.to_come(lay, *k)[0] as f32 * dry).sum();
        let mut wanted = (a_month * months - ricks).max(a_month * bin.min(months));
        if wanted <= 0.0 { return; }
        // The cheapest is fed first, so that is what is kept. It would be sold for what the
        // beasts are worth, and for no less than whoever has no beasts would keep his own for ([`judging::Ahead`]). It was once let go at so many times the price
        // of the day. Then every load that somebody had to have made the next one so many times dearer, and the price of hay ran away by the cartload.
        let mut order = list.to_vec();
        order.sort_by(|a, b| (tf.worth(a.0) / a.1 as f64).total_cmp(&(tf.worth(b.0) / b.1 as f64)).then(a.0.cmp(&b.0)));
        for (k, dry) in &order {
            let there = has(lay.goods[*k as usize]);
            let keeps = there.min(wanted / dry);
            tf.hold[*k as usize] += keeps;
            tf.held_at[*k as usize] = ((bears * *dry as f64) as f32).max(tf.keeps[*k as usize]);
            wanted -= keeps * dry;
            if wanted <= 0.0 { return; }
        }
        // Beasts are worth more than what they eat for a few months, so the last of it is
        // paid for dearly, as far as they are.
        if let Some((k, dry)) = order.iter().find(|(k, _)| tf.prices[*k as usize] > 0.0) {
            let good = lay.goods[*k as usize];
            let worth = (tf.prices[*k as usize] * DEARLY).min((bears * *dry as f64) as f32);
            if worth > 0.0 { tf.wants.push(Want { good, amount: has(good) + wanted / dry * 0.25, worth, day: 0, sows: false }); }
        }
    };
    fodder(tf, &lay.rough, grass, bare, bears[0]);
    // Hay is mown once. Corn is to be had all the year, so of that lies there what the sum says, and no more than until the
    // next harvest.
    let ahead = crate::feed::for_beasts(look, lay, town, tf, bears[1]) as f32 * 7.0 / rate::MONTH as f32;
    fodder(tf, &lay.corn, corn, ahead.min(months.max(1.0)), bears[1]);

    // What teams and machines burn at today's pace in the week that comes, and in those for which it is kept: on the families' fields as on those of the farm, for they go to both.
    let mut burns = Load::default();
    // What a measure of each saves in hands.
    let mut saved = vec![0.0f32; lay.goods.len()];
    for (job, (tool, part)) in (0..JOBS).flat_map(|job| tf.using(job).map(move |t| (job, t))).collect::<Vec<_>>() {
        let Some(h) = lay.helpers.get(tool.helper as usize) else { continue };
        let hours = (tf.level[job] + tf.small.level[job]).max((tf.need[job] + tf.small.need[job]) * 0.3) * part * h.share / tool.does * 7.0;
        // A team's oats go to somebody else only for more than the hands' work it saves.
        let turns = tf.turns.filter(|_| h.kwh > 0.0).map(|(g, n, _)| (g, n * h.kwh));
        let bill: f32 = h.burns.iter().copied().chain(turns).map(|(g, n)| lay.good(g).map_or(0.0, |k| tf.prices[k as usize]) * n).sum();
        let times = if bill > 0.0 { (tool.does - h.mind).max(0.0) * tf.wage / bill } else { 0.0 };
        // The beasts themselves have a sum of their own ([`crate::teams`]): against the spade alone each was held at many times what a yoke of oxen costs.
        for k in h.burns.iter().copied().chain(turns).filter(|b| cost::works_years(look, b.0).is_none()).filter_map(|(g, _)| lay.good(g)).map(|k| k as usize) {
            saved[k] = saved[k].max(tf.prices[k] * times);
            tf.held_at[k] = tf.held_at[k].max(saved[k]);
        }
        // A day without oats is a day on which hands do all of it.
        let weeks = |g: GoodId| crate::feed::weeks(look, town, tf, g, times as f64) as f32;
        for (g, n) in h.burns.iter().filter(|b| cost::works_years(look, b.0).is_none()) { burns.add(*g, hours * n * weeks(*g)); }
        if let Some((g, n, _)) = tf.turns.filter(|_| h.kwh > 0.0) { burns.add(g, hours * n * h.kwh * weeks(g)); }
    }
    for (good, n) in burns.0 {
        let saves = lay.good(good).map_or(0.0, |k| saved[k as usize]);
        let feeds = cheapest_feed(lay, tf, good);
        // What lies there, of the cheapest first, and is kept for nobody else. By the first name on the list alone farms bid five pounds for a tonne of hay while fifteen
        // thousand tonnes of straw rotted beside it, which the teams ate as soon as the hay was gone.
        let mut lacks = n;
        for (g, times) in &feeds {
            // What does not grow here, twine and horseshoes, is bought as it is wanted.
            let Some(k) = lay.good(*g).map(|k| k as usize) else { lacks = (lacks - has(*g) / times).max(0.0); continue };
            let free = (has(*g) - tf.hold[k] - seed::in_barn(lay, tf, k as u16)).max(0.0);
            let keeps = free.min(lacks * times);
            if keeps <= 0.0 { continue; }
            tf.hold[k] += keeps;
            tf.held_at[k] = tf.held_at[k].max(saves / times).max(tf.keeps[k]);
            lacks -= keeps / times;
        }
        if lacks <= n * 1.0e-3 { continue; }
        let price = |g: GoodId| lay.good(g).map_or(0.0, |k| tf.price(k));
        let (buys, times) = feeds.into_iter().find(|f| price(f.0) > 0.0 && cost::is_to_be_had(look, town, f.0)).unwrap_or((good, 1.0));
        // A team that stands still costs a day's ploughing, so its feed may cost more than
        // usual, up to the hands' work that it saves.
        let price = price(buys);
        let worth = if price > 0.0 { (price * DEARLY as f64).min((saves / times) as f64) } else { asks_for(look, tf, buys) };
        if worth > 0.0 { tf.wants.push(Want { good: buys, amount: has(buys) + lacks * times, worth: worth as f32, day: 0, sows: false }); }
    }
    keep_teams(look, lay, tf);
    stock_up(look, lay, tf);
    crate::breed::yokes(look, lay, town, tf);
}

/// Sends for beasts to breed from where the farmers have grass for more than their neighbours part
/// with, a few each week. One is worth what it will leave while it lives, its young among it, and the butcher's price when
/// it is old ([`crate::breed`]).
fn stock_up(look: &Look, lay: &Lay, tf: &mut TownFarm) {
    let Some(store) = tf.store else { return };
    for (h, herd) in lay.herds.iter().enumerate() {
        let lacks = tf.short[h] * (1.0 - tf.breed[h].sells) - tf.pens[h];
        // While most of them sell their own the few who would buy have them from their neighbours.
        if lacks < 1.0 || !tf.breed[h].buys() { continue; }
        let price = tf.price(herd.good);
        // No more than one is worth to breed from, by the same sum by which the neighbours sell or keep theirs.
        let worth = (tf.breed[h].worth as f64).min(price * DEARLY as f64);
        let good = lay.goods[herd.good as usize];
        if worth <= 0.0 || tf.wants.iter().any(|w| w.good == good) { continue; }
        tf.wants.push(Want { good, amount: look.books.has(store, good).to_f64() as f32 + lacks * tf.meat[h] * TEAMS_A_WEEK, worth: worth as f32, day: 0, sows: true });
    }
}

/// Keeps the beasts that work, and sends for those that are missing, a part of them each week. How many that is, and what one is worth to them, was settled when they chose
/// what to work with ([`crate::teams`]). Until those have come that they mean to have, others that do the work for less than hands stay in the yard.
fn keep_teams(look: &Look, lay: &Lay, tf: &mut TownFarm) {
    let Some(store) = tf.store else { return };
    for t in std::mem::take(&mut tf.beasts) {
        let Some(k) = lay.good(t.good).map(|k| k as usize) else { continue };
        let has = look.books.has(store, t.good).to_f64() as f32;
        // Those that come this week as well: they are for the plough, and not to breed from or to be sold again.
        let sent_for = t.lacks * TEAMS_A_WEEK;
        tf.hold[k] += t.works.min(has) + sent_for;
        // For no less than what is asked for one that does no work.
        if t.works > 0.0 { tf.held_at[k] = tf.held_at[k].max(t.parts_at()).max(tf.keeps[k]); }
        let worth = t.gives(t.lacks_worth);
        if t.lacks > 0.0 && worth > 0.0 { tf.wants.push(Want { good: t.good, amount: has + sent_for, worth, day: 0, sows: false }); }
    }
}

/// The most the farms would pay for a good that does not grow here: a third more than
/// what it costs to have.
fn asks_for(look: &Look, tf: &TownFarm, good: GoodId) -> f64 {
    let town = tf.purse.map(|p| look.books.purse(p).home);
    town.and_then(|t| cost::to_have(look, t, good)).map_or(0.0, |p| p * 1.35)
}

/// By place in the list of tools: how many machines and ploughs the busiest month asks for, and what one
/// is worth.
fn machines(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, w: &Work) -> Vec<(f32, f32)> {
    let day_hours = cost::day_hours(look, town) as f32;
    let mut months = vec![[0.0f32; 12]; lay.tool_goods.len()];
    let mut worth = vec![0.0f32; lay.tool_goods.len()];
    let steady = [BEASTS, CARTING, FELLING, OTHER].map(|job| (job, tf.need[job] + tf.small.need[job]));
    for (job, (tool, part)) in (0..JOBS).flat_map(|job| tf.using(job).map(move |t| (job, t))).collect::<Vec<_>>() {
        let Some(h) = lay.helpers.get(tool.helper as usize) else { continue };
        let all_year = steady.iter().find(|s| s.0 == job).map_or(0.0, |s| s.1 * rate::MONTH as f32);
        for m in 0..12 { months[h.good as usize][m] += (w.year[job][m] + all_year) * part * h.share / tool.does; }
        worth[h.good as usize] = worth[h.good as usize].max(tool.worth);
    }
    // Work of a month's weight can be spread a little over the months beside it.
    months.iter().zip(worth).map(|(m, worth)| (m.iter().copied().fold(0.0, f32::max) / (40.0 * WORKING * day_hours), worth)).collect()
}

/// A few of those that are missing are sent for each week.
fn send_for_machines(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, w: &Work) {
    for (k, (needs, worth)) in machines(look, lay, town, tf, w).into_iter().enumerate() {
        tf.needs[k] = needs;
        let lacks = needs - tf.fleet[k];
        if lacks > 0.01 && worth > 0.0 {
            tf.wants.push(Want { good: lay.tool_goods[k], amount: tf.fleet[k] + (lacks * 0.12).max(lacks.min(0.2)), worth, day: 0, sows: false });
        }
    }
}

/// The ploughs, carts and beasts of draught of a country that has long been worked in this way stand in its
/// yards: as many as its own year asks for. Otherwise every town would send for all of them in the first
/// week, and bid what each of them saves.
fn as_ever(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, w: &Work, out: &mut Tray) {
    let Some(store) = tf.store else { return };
    let mut gives = Load::default();
    for (k, (needs, _)) in machines(look, lay, town, tf, w).into_iter().enumerate() {
        if needs > tf.fleet[k] { gives.add(lay.tool_goods[k], needs - tf.fleet[k]); }
        tf.fleet[k] = tf.fleet[k].max(needs);
    }
    let mut yards = Load::default();
    for (job, (tool, part)) in (0..JOBS).flat_map(|job| tf.using(job).map(move |t| (job, t))) {
        let Some(h) = lay.helpers.get(tool.helper as usize) else { continue };
        for (g, n) in stands(look, h, tool.does, tf.yearly[job] * part) { yards.add(g, n); }
    }
    for (g, n) in yards.0 { gives.add(g, (n - look.books.has(store, g).to_f64() as f32).max(0.0)); }
    let whole = gives.whole();
    if !whole.is_empty() { out.book(Party::Farms(town), TAG_DAILY, BookAct::Run { store, takes: Vec::new(), gives: whole, why: Why::ByHand, rest: books::Rest::Usual }); }
}

/// Lime, dung and sacks: what lies in the barn goes out to the tracts that wanted it,
/// and what is still wanted is sent for, by those to whom it is worth what it costs today.
fn spread(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], out: &mut Tray, changes: &mut Vec<Change>) {
    let all = &rows.lay.dressings;
    let prices: Vec<Option<f32>> = all.iter().map(|d| prices::line(look, town, look.facts.ware(facts::Ware::Good(d.good)))?.price.map(|p| p.to_f64() as f32)).collect();
    let takes_it = |d: &Dressing| d.tonnes > 0.0 && prices.get(d.what as usize).is_some_and(|p| p.is_none_or(|p| p <= d.worth));
    let (mut wish, mut theirs, mut worth) = (vec![0.0f32; all.len()], vec![0.0f32; all.len()], vec![0.0f32; all.len()]);
    for farm in list.iter().map(|i| &rows.farms[*i as usize]) {
        for d in farm.feeds.iter().filter(|d| takes_it(d)) {
            let n = d.what as usize;
            wish[n] += d.tonnes;
            theirs[n] += d.tonnes * farm.own;
            worth[n] += d.tonnes * d.worth;
        }
    }
    let mut share = vec![0.0f32; all.len()];
    let mut takes = Load::default();
    for n in 0..all.len() {
        let (good, Some(store)) = (all[n].good, tf.store) else { continue };
        if wish[n] <= 1e-3 { continue; }
        let there = look.books.has(store, good).to_f64() as f32;
        share[n] = (there / wish[n]).min(1.0);
        takes.add(good, there.min(wish[n]));
        // The farms buy it for all of a tract. Families spread it on their own fields and owe for it.
        let goes = there.min(wish[n]);
        let own = theirs[n] / wish[n];
        tf.small.owes += goes * own * prices[n].unwrap_or(0.0);
        tf.small.falls_to(goes * own * look.given(&SPREAD_HOURS) as f32);
        let hours = goes * (1.0 - own) * look.given(&SPREAD_HOURS) as f32;
        tf.cleared_at = (tf.cleared_at * tf.backlog + tf.wage * hours) / (tf.backlog + hours).max(1e-6);
        tf.backlog += hours;
        let left = wish[n] - there;
        // What it adds to their harvests, and not a share more than it cost last week: that climbed without an end.
        if prices[n].is_some() && left > 0.0 { tf.wants.push(Want { good, amount: left * 0.25, worth: worth[n] / wish[n], day: 0, sows: false }); }
    }
    if takes.whole().is_empty() { return; }
    if let Some(store) = tf.store {
        use_up(&takes, town, store, out);
        for i in list {
            let farm = &rows.farms[*i as usize];
            let share = farm.feeds.map(|d| if takes_it(&d) { share[d.what as usize] } else { 0.0 });
            if share.iter().any(|x| *x > 0.0) { changes.push(Change::Spread { tract: *i, share }); }
        }
    }
}

/// How many hands the farms would hire at which wage.
///
/// Every field, herd and rick asks for so many hours in the weeks to come, and brings in so
/// much for each. Put in order from the best paid down, that is the list of what the town's
/// farms would pay: nobody sets it, and when wages rise the poorest fields fall off its end.
fn hire(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, mut w: Work) {
    let lay = rows.lay;
    let Some(trade) = lay.ids.farmhand else { return };
    for (h, herd) in lay.herds.iter().enumerate() {
        if tf.heads[h] <= 0.0 { continue; }
        let gives: f64 = herd.gives.iter().map(|(k, n)| *n as f64 * tf.gives[h] as f64 * leaves(look, lay, tf, *k, tf.road)).sum::<f64>()
            + (herd.born * tf.rears[h] * tf.meat[h] * look.given(&YOUNG_LIVE) as f32) as f64 * net(look, lay, tf, herd.good, tf.road);
        w.coming.push((gives as f32 / herd.hours.max(0.1), tf.heads[h] * herd.hours / DAYS as f32));
        // The dairymaid's hours pay as the milking does: `leaves` has them taken off already.
        let milk: f32 = lay.churns.iter().enumerate().map(|(n, c)| herd.gives.iter().filter(|g| g.0 == c.from).map(|g| g.1).sum::<f32>() * tf.churned[n] / c.each.max(1e-6) * c.hours).sum();
        if milk > 0.0 { w.coming.push(((gives as f32 / herd.hours.max(0.1)).max(tf.wage), tf.heads[h] * tf.gives[h] * milk / DAYS as f32)); }
    }
    for (c, crop) in lay.crops.iter().enumerate() {
        let hours = crop.hours[THRESHING] / crop.yields.max(1e-6) * by_hand(lay, tf, THRESHING, 1.0);
        if tf.ricks[c] <= 0.0 || hours <= 0.0 { continue; }
        w.coming.push((net(look, lay, tf, crop.gives[0].0, tf.road) as f32 / hours, tf.ricks[c] * hours / look.given(&THRESH_DAYS) as f32 * 2.0));
    }
    // By what the trees bring that were chosen for this week (`gather::woods`). It went by the mean way to town and by the price of three years
    // once: a town cried out for timber at thirty times its old price, six thousand trees a day were marked, and nobody was hired to fell one.
    if tf.fell_pays > 0.0 {
        let hours = tf.felling * look.given(&FELL_HOURS) as f32 + tf.cord_hours;
        w.coming.push((tf.fell_pays, hours * by_hand(lay, tf, FELLING, 0.8)));
    }
    if let Some(k) = lay.ids.meat.filter(|_| !tf.small.shared) { w.coming.push((net(look, lay, tf, k, tf.road) as f32 / look.given(&GAME_HOURS) as f32, tf.game * look.given(&GAME_HOURS) as f32)); }
    // What is carted, and what the yards make, is worth about what other work is. These must
    // not be bid for at so many times the wage: then a dear hour would make itself dearer.
    let (sum, hours) = w.coming.iter().filter(|c| c.0.is_finite() && c.1 > 0.0).fold((0.0f32, 0.0f32), |a, c| (a.0 + c.0 * c.1, a.1 + c.1));
    let mean = if hours > 0.0 { sum / hours } else { tf.wage };
    for y in &tf.yards {
        for (_, h) in y.hours.iter().filter(|h| h.0 == trade) { w.coming.push((mean, h * y.runs)); }
    }
    w.coming.push((mean, tf.need[CARTING] * by_hand(lay, tf, CARTING, 0.9)));
    // Clearing and hedging were found to pay at the wage of the day they were decided on.
    // If hands have become dearer since, they wait. They wait as well for coin that is not wanted
    // for the hands of the coming harvest: a farm that spends its purse on new hedges in spring
    // stands before ripe corn in August and can hire nobody.
    let harvest = hours / WORKING * tf.wage * books::WORKING_DAYS as f32 * look.given(&KEEP_WEEKS) as f32;
    let coin = tf.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64() as f32);
    let paid = (coin - harvest).max(0.0) / (tf.wage.max(1e-6) * crate::breaks::SEASON);
    let waits = [tf.backlog, tf.breaks[0]].map(|hours| hours / crate::breaks::SEASON);
    w.coming.push((tf.cleared_at * 1.15, (waits[0] + waits[1]).min(paid)));
    // It breaks as much new ground as it could have broken for the coin that is over when its other work is paid, or with hands that it pays and has
    // nothing else for. And what its fields have asked for in vain of late comes first.
    let idle = tf.idle * tf.hands * WORKING * DAYS as f32;
    let lacks = (held::WELL_KEPT - tf.kept).max(0.0) * w.hands.iter().sum::<f32>();
    tf.could[0] = ((paid - waits[0]).max(0.0) * crate::breaks::SEASON + idle - lacks - tf.breaks[0]).max(0.0);

    w.coming.retain(|c| c.1 > 0.0 && c.0.is_finite() && c.0 > 0.0);
    let whole: f32 = w.coming.iter().map(|c| c.1).sum();
    // A little is kept for whoever lays out the wage before the crop is sold.
    let steps = in_four(w.coming.iter().map(|(pays, hours)| (pays * 0.92, hours / WORKING)).collect());

    // Work there is in the slackest season is work for the whole year.
    let slack = w.hands.iter().copied().fold(f32::INFINITY, f32::min) / rate::MONTH as f32;
    let herds: f32 = lay.herds.iter().enumerate().map(|(h, k)| tf.heads[h] * k.hours / DAYS as f32).sum();
    let steady = (slack + herds + (tf.need[FELLING] + tf.need[CARTING]) * 0.7) / WORKING;

    let mine = held(look, town, trade, look.day);
    tf.hands = mine;
    let mut hires = vec![Hire { trade, held: mine, steps, steady }];

    // In the weeks when everything is ripe at once the towns are asked too. An hour of
    // theirs does less, so it is worth less, and they are asked only for what farm hands
    // have left open.
    if let Some((other, skill)) = lay.ids.harvesters {
        let theirs = yards::leaves(tf, other, held(look, town, other, look.day));
        tf.hands += theirs * skill;
        let ripe: f32 = [REAPING, LIFTING, PICKING, HAYING].iter().map(|j| tf.need[*j]).sum();
        let all: f32 = tf.need.iter().sum::<f32>().max(1.0);
        let lacks = (whole / WORKING - tf.hands).max(0.0) * (ripe / all).min(1.0) / skill;
        // Those they hold already do the best paid part of it.
        let steps = steps.map(|(pays, hours)| (pays * skill, (theirs + lacks) * hours * WORKING / whole.max(1e-6)));
        if lacks > 0.0 { hires.push(Hire { trade: other, held: theirs, steps, steady: 0.0 }); }
    }
    for h in hires {
        match tf.hire.iter_mut().find(|o| o.trade == h.trade) {
            Some(o) if h.trade == trade => *o = h,
            // Boats and ice houses have asked for the same people this week. It is one bid for both, and who is hired is shared out by `yards::leaves`.
            Some(o) => o.steps = in_four([o.steps, h.steps].concat()),
            None => tf.hire.push(h),
        }
    }
}

/// Hours a day and up to what wage each of them is wanted, as the four steps of one bid, the best paid first.
fn in_four(mut asks: Vec<(f32, f32)>) -> [(f32, f32); 4] {
    asks.retain(|a| a.1 > 0.0);
    asks.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
    let whole: f32 = asks.iter().map(|a| a.1).sum();
    let mut steps = [(0.0f32, 0.0f32); 4];
    let mut n = 0;
    for (pays, hours) in asks {
        steps[n].0 = if steps[n].1 == 0.0 { pays } else { steps[n].0.min(pays) };
        steps[n].1 += hours;
        if steps[n].1 >= whole / 4.0 && n < 3 { n += 1; }
    }
    steps
}

/// Hours a day of a trade that are promised to the farms of a town for longer than until
/// `after`.
pub fn held(look: &Look, town: TownId, trade: TradeId, after: Day) -> f32 {
    Roll::of(look.books, Party::Farms(town)).iter().filter(|p| p.trade == trade && p.stays(after)).map(|p| p.hours as f32).sum()
}

/// After the harvest a town knows what kind of year it was, and so does the news.
fn tell(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], out: &mut Tray) {
    let [got, usual] = tf.harvest;
    // Four weeks after the largest crop of the year was ripe.
    let main = list.iter().flat_map(|i| rows.slots[*i as usize][..FIELDS_KEPT].iter().map(move |s| (*i as usize, s))).filter(|s| !s.1.is_free()).max_by(|a, b| a.1.ha.total_cmp(&b.1.ha).then(b.1.crop.cmp(&a.1.crop)));
    let Some((at, main)) = main else { return };
    let since = (look.day.of_year() - main.reap as i32 - 28).rem_euclid(DAYS);
    if since > 30 || look.day - tf.told < 200 { return; }
    tf.told = look.day;
    tf.harvest = [0.0; 2];
    if usual <= 0.0 { return; }
    let share = (got / usual) as f64;
    let (what, word, weight) = if share < look.given(&HARVEST_POOR) {
        (What::HarvestPoor, "fields.harvest.poor", (1.0 - share) * 4.0)
    } else if share > look.given(&HARVEST_GOOD) {
        (What::HarvestGood, "fields.harvest.good", (share - 1.0) * 4.0)
    } else {
        return;
    };
    // What the season did to the crop of which there was most, on the largest field of it.
    let served = season::served(rows.lay, at, main.crop as usize, season::reaping(look.day, &Slot { stage: Stage::Bare, ..*main }), season::known(look.day), 0.0);
    let hands = [REAPING, LIFTING, HAYING].iter().map(|j| tf.got[*j]).fold(1.0f32, f32::min);
    let because = if main.days < 30 {
        None
    } else if what == What::HarvestPoor {
        match served.worst {
            _ if hands < 0.6 => Some("fields.because.hands"),
            // Not what did a little harm in a year that rust or the fly has spoilt.
            Some((side, left)) if left < 1.0 - (1.0 - served.sky) * 0.4 => Some(match side {
                Strays::Dry => "fields.because.dry",
                Strays::Wet => "fields.because.wet",
                Strays::Cold => "fields.because.cold",
                Strays::Warm => "fields.because.hot",
            }),
            _ => Some("fields.because.blighted"),
        }
    } else if served.worst.is_none() {
        Some("fields.because.fair")
    } else {
        None
    };
    out.tell(Happening {
        day: look.day,
        what,
        of: vec![Thing::Town(town)],
        at: look.board.towns.get(town).map(|t| t.middle),
        said: Said::new(word).with(Arg::Town(town)).with(Arg::Number(share, Unit::Share)),
        because: because.map(Said::new),
        weight: weight as f32,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bid for the boats and the harvest together asks for all the hours that both want, and for none at a better wage than either would pay.
    #[test]
    fn one_bid_for_two() {
        let boats = [(0.04, 9.0), (0.03, 6.0), (0.02, 5.0), (0.015, 7.0)];
        let harvest = [(0.035, 20.0), (0.025, 20.0), (0.0, 0.0), (0.0, 0.0)];
        assert_eq!(in_four([boats, harvest].concat()), [(0.035, 29.0), (0.025, 26.0), (0.015, 12.0), (0.0, 0.0)]);
    }
}
