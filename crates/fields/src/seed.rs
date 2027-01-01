//! The corn that is not bread: seed (design page 5).
//!
//! A hectare takes as much seed after a bad harvest as after a good one. So with a quarter of the
//! usual wheat half of what is reaped is wanted for the next sowing, and somebody has to go without
//! bread for it, or without next year's. Five things can become of it.
//!
//! * It is **kept back**, by the great farm in its barn and by each family in its own loft, before
//!   anything is sold or fed. A dear month can still tempt it out of the barn, at what it would
//!   bring in the ground.
//! * It is **sought**. Whoever has none two months before the sowing sends for some.
//! * It is **lent**. A family that has none has it of the great farm, where there is any over, and
//!   gives it back at the threshing with something on top.
//! * It is **eaten**, by those who have been hungry for a month ([`eaten`]).
//! * There is too little of it. Then every field gets its part ([`rations`]), the rest is sown with
//!   something else of which there is seed ([`sow_others`]) or lies bare, and whoever ate his seed has
//!   so much less of what is reaped.
//!
//! That is how one bad year can breed the next, on small farms first and where a field gives few
//! grains for one. Seed that weighs next to nothing holds nobody up: a pedlar brings it.

use crate::account::{Account, Way};
use crate::given::*;
use crate::Fields;
use crate::grow::Side;
use crate::held::Small;
use crate::lay::*;
use crate::plot::*;
use crate::tools::*;
use crate::town::*;
use crate::week::{self, Rows};
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use books::{BookAct, Why};

/// Does it come in the sheaf, so that whoever is out of seed can take it from the rick?
fn in_the_ear(crop: &CropLay) -> bool { crop.gives[0].0 == crop.seed.0 }

/// So much of each of them is there, and so much is wanted: what part of its field each crop gets.
fn shares(look: &Look, lay: &Lay, sows: &[f32], there: impl Fn(usize) -> f32, seeded: &mut Vec<f32>) {
    seeded.resize(lay.crops.len(), 1.0);
    let light = look.given(&SEEDSMAN_T) as f32;
    for (c, crop) in lay.crops.iter().enumerate() {
        seeded[c] = if crop.seed.1 <= light || sows[c] <= 1e-6 { 1.0 } else { (there(c) / sows[c]).clamp(0.0, 1.0) };
    }
}

/// Takes the seed that was sown today out of the barn, and shares out what is left among the fields
/// that are to be sown tomorrow. What crops have the same seed share it by what they want.
pub(crate) fn rations(look: &Look, lay: &Lay, tf: &mut TownFarm, store: StoreId, d: &Side, used: &mut Load) {
    for (c, crop) in lay.crops.iter().enumerate().filter(|(c, _)| d.seed[*c] > 0.0) {
        let mut wants = d.seed[c];
        if in_the_ear(crop) {
            let n = wants.min(tf.ricks[c]);
            tf.ricks[c] -= n;
            wants -= n;
            sown_ears(&mut tf.account, crop, n);
        }
        let good = lay.goods[crop.seed.0 as usize];
        let there = (look.books.has(store, good).to_f64() as f32 - used.of(good)).max(0.0);
        used.add(good, wants.min(there));
    }
    tf.sows.clone_from(&d.sows);
    let mut seeded = std::mem::take(&mut tf.seeded);
    let of_good = |k: u16| lay.crops.iter().zip(&tf.sows).filter(|(c, _)| c.seed.0 == k).map(|(_, n)| *n).sum::<f32>();
    shares(look, lay, &tf.sows, |c| {
        let crop = &lay.crops[c];
        let good = lay.goods[crop.seed.0 as usize];
        let barn = (look.books.has(store, good).to_f64() as f32 - used.of(good)).max(0.0);
        barn * tf.sows[c] / of_good(crop.seed.0).max(1e-6) + if in_the_ear(crop) { tf.ricks[c] } else { 0.0 }
    }, &mut seeded);
    tf.seeded = seeded;
}

/// So many tonnes of a crop went from the rick into the ground.
fn sown_ears(account: &mut Account, crop: &CropLay, tonnes: f32) { for (k, n) in &crop.gives { account.add(Way::SownStacks, *k as usize, tonnes * n); } }

/// The same in the lofts of the families.
pub(crate) fn rations_of_families(look: &Look, lay: &Lay, s: &mut Small, d: &Side, account: &mut Account) {
    for (c, crop) in lay.crops.iter().enumerate().filter(|(c, _)| d.seed[*c] > 0.0) {
        let n = d.seed[c].min(s.seed[c]);
        s.seed[c] -= n;
        account.add(Way::SownStacks, crop.seed.0 as usize, n);
        if in_the_ear(crop) {
            let ears = (d.seed[c] - n).min(s.ricks[c]);
            s.ricks[c] -= ears;
            sown_ears(account, crop, ears);
        }
    }
    s.sows.clone_from(&d.sows);
    let mut seeded = std::mem::take(&mut s.seeded);
    shares(look, lay, &s.sows, |c| s.seed[c] + if in_the_ear(&lay.crops[c]) { s.ricks[c] } else { 0.0 }, &mut seeded);
    s.seeded = seeded;
    // Whoever has eaten his part of the seed has sown so much less than the others.
    let part = if d.sown_all > 0.0 { (3.0 * d.sown_ha / d.sown_all).min(1.0) } else { 0.0 };
    for h in &mut s.held { h.stands += (h.ha * h.seed - h.stands) * part; }
}

/// Of what is threshed on the families' floor so much goes up into the loft.
pub(crate) fn puts_by(lay: &Lay, s: &mut Small, c: usize, comes: f32) -> f32 {
    let keeps = comes.min((s.sows.get(c).copied().unwrap_or(0.0) - s.seed[c]).max(0.0));
    if keeps > 0.0 { gains(lay, s, c, keeps); }
    keeps
}

/// Seed comes into the lofts, to those first who have least.
fn gains(lay: &Lay, s: &mut Small, c: usize, tonnes: f32) {
    let ha = |s: &Small, of: &dyn Fn(usize) -> f32| lay.crops.iter().enumerate().filter(|(c, k)| k.seed.1 > 0.0 && s.sows.get(*c).is_some_and(|n| *n > 0.0)).map(|(c, k)| of(c) / k.seed.1).sum::<f32>();
    let lacks = ha(s, &|c| (s.sows[c] - s.seed[c]).max(0.0));
    s.seed[c] += tonnes;
    if lacks <= 0.0 { return; }
    let fills = (tonnes / lay.crops[c].seed.1.max(1e-6) / lacks).min(1.0);
    for h in &mut s.held { h.seed += (1.0 - h.seed) * fills; }
}

/// Tonnes of a good that the great farm still wants for its fields before there is a new crop of it.
pub fn wanted(lay: &Lay, tf: &TownFarm, k: u16) -> f32 { lay.crops.iter().zip(&tf.sows).filter(|(c, _)| c.seed.0 == k).map(|(_, n)| *n).sum() }
/// Of that, what has to lie in the barn because it does not stand in the ricks.
pub fn in_barn(lay: &Lay, tf: &TownFarm, k: u16) -> f32 {
    lay.crops.iter().enumerate().filter(|(_, c)| c.seed.0 == k).map(|(n, c)| (tf.sows.get(n).copied().unwrap_or(0.0) * c.seed_rots - if in_the_ear(c) { tf.ricks[n] } else { 0.0 }).max(0.0)).sum()
}

/// Is there seed of a crop in the barn, in the rick or in the ground here, or somebody who would sell
/// it? Weightless seed always is. That it was meant to be grown is not enough, or a crop that was once in
/// somebody's plan would stay in it for years and never be sown.
pub(crate) fn to_be_had(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, c: usize) -> bool {
    let crop = &lay.crops[c];
    if crop.seed.1 as f64 <= look.given(&SEEDSMAN_T) || crop.cover != PLOUGH { return true; }
    let good = lay.goods[crop.seed.0 as usize];
    let barn = tf.store.is_none_or(|s| look.books.has(s, good).to_f64() > crop.seed.1 as f64);
    barn || tf.ricks[c] + tf.ripe[c] + tf.small.ricks[c] + tf.small.ripe[c] + tf.small.seed[c] > crop.seed.1 || tf.stands[c] > 1.0 || cost::is_sold_or_made(look, town, good)
}

/// Once a week: what seed is worth in the ground, who lends it to whom, and what is sent for.
pub(crate) fn week(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], out: &mut Tray) {
    let lay = rows.lay;
    tf.seed_at.clear();
    tf.seed_at.resize(lay.goods.len(), 0.0);
    let Some(store) = tf.store else { return };
    let rules = crate::soil::SoilRules::of(look.givens);
    let light = look.given(&SEEDSMAN_T) as f32;
    let (today, ahead) = (look.day.of_year(), look.given(&SEED_SOUGHT_DAYS) as i32);
    // What is wanted within two months, by crop: the great farm's and the families'. And the largest
    // field of each, to say what a hectare of it brings.
    let mut soon = vec![[0.0f32; 2]; lay.crops.len()];
    // And of that what goes into the ground this week or is waiting for it.
    let mut now = vec![0.0f32; lay.crops.len()];
    let sow_days = look.given(&SOW_DAYS) as i32;
    let mut most: Vec<Option<(f32, usize)>> = vec![None; lay.crops.len()];
    for i in list.iter().map(|i| *i as usize) {
        for s in rows.slots[i][..FIELDS_KEPT].iter().filter(|s| !s.is_free() && matches!(s.stage, Stage::Bare | Stage::Sowing)) {
            let c = s.crop as usize;
            let (to_sow, to_reap) = ((s.sow as i32 - today).rem_euclid(DAYS), (s.reap as i32 - today).rem_euclid(DAYS));
            let sowing = s.stage == Stage::Sowing;
            let opens = sowing || s.opens_in(today, sow_days) == 0;
            if !opens && (to_sow > to_reap || to_sow > ahead) { continue; }
            let ha = if sowing { s.todo } else { s.ha };
            let own = rows.farms[i].own;
            soon[c] = [soon[c][0] + ha * (1.0 - own) * lay.crops[c].seed.1, soon[c][1] + ha * own * lay.crops[c].seed.1];
            if opens { now[c] += ha * lay.crops[c].seed.1; }
            if most[c].is_none_or(|m| ha > m.0) { most[c] = Some((ha, i)); }
        }
    }
    // Hectares that ought to be sown now, and those for which nobody here has seed.
    let (mut fields, mut bare) = (0.0f32, 0.0f32);
    // And of which crop most of those would be.
    let mut mostly = (0.0f32, 0);
    for (c, crop) in lay.crops.iter().enumerate() {
        let (seed, k) = (crop.seed.1, crop.seed.0);
        if seed <= 0.0 || k == NONE { continue; }
        let price = tf.prices[k as usize];
        tf.seed_at[k as usize] = tf.seed_at[k as usize].max(price);
        // Of what weighs next to nothing there is always some to be had, for no more than that.
        if seed <= light { continue; }
        // What a tonne of it brings in the ground, when the work that is still to come is paid.
        let i = most[c].map_or_else(|| list.first().map_or(0, |i| *i as usize), |m| m.1);
        let ground = &rows.ground[i];
        let tonnes = crate::soil::bears(&rules, lay, i, rows.farms[i].works(tilled(ground)), &rows.soils[i], c, tf.yields[c] as f64).tonnes;
        // It is the corn of next year that he will have to sell, so he goes by the mean of some years, and
        // by the work in it where nobody has ever sold any. Going by the price of today, seed that was dear
        // in March made next year's corn look dear, and for that he gave more for seed: barley went from 6
        // pounds a tonne to 847 in four weeks. And by what those paid who eat it, there or further on: rye went to a thousand in 1750, when the merchants gave
        // more to one another each week, and the farms, who bought it to sow it, gave most of all, since next year's rye was to bring as much.
        let usual = |k: u16| {
            let ware = look.facts.ware(facts::Ware::Good(lay.goods[k as usize]));
            crate::prices::line(look, town, ware).and_then(|l| Some(l.as_used(l.slow?.to_f64()))).unwrap_or((lay.hours_in[k as usize] * tf.wage) as f64)
        };
        let brings: f64 = crop.gives.iter().map(|(k, n)| tonnes * *n as f64 * week::net_of(look, lay, tf, *k, tf.road, usual(*k))).sum();
        let hours: f32 = (0..JOBS).filter(|j| !matches!(*j, PLOUGHING)).map(|j| crop.hours[j] * week::by_hand(lay, tf, j, lay.place[i].level)).sum();
        let worth = ((brings - (hours * tf.wage) as f64) / seed as f64).max(0.0) as f32;
        tf.seed_at[k as usize] = tf.seed_at[k as usize].max(worth);

        let good = lay.goods[k as usize];
        let there = look.books.has(store, good).to_f64() as f32;
        let mut lacks = soon[c].iter().zip([if in_the_ear(crop) { tf.ricks[c] } else { 0.0 } + there, tf.small.seed[c] + if in_the_ear(crop) { tf.small.ricks[c] } else { 0.0 }]).map(|(wants, has)| (wants - has).max(0.0)).collect::<Vec<f32>>();
        // The great farm lends what it has over, and is paid in sheaves at the threshing.
        if lacks[1] > 0.0 && tf.small.shared {
            let spare = (there - in_barn(lay, tf, k) - tf.hold[k as usize]).max(0.0);
            let lends = lacks[1].min(spare);
            if lends > 1e-3 {
                out.book(Party::Farms(town), TAG_DAILY, BookAct::Run { store, takes: vec![(good, Amount::from_f64(lends as f64))], gives: Vec::new(), why: Why::UsedUp, rest: books::Rest::Usual });
                gains(lay, &mut tf.small, c, lends);
                tf.small.owes += lends * price * (1.0 + look.given(&SEED_LENT) as f32);
                tf.lent += lends;
                tf.account.add(Way::Lent, k as usize, lends);
                tf.small.no_use(lay, k, lends);
                lacks[1] -= lends;
            }
        }
        fields += now[c] / seed;
        let lies = now[c].min(lacks[0] + lacks[1]) / seed;
        bare += lies;
        if lies > mostly.0 { mostly = (lies, c); }
        // The rest is sent for, half of it in a week, for both of them: the families have no cart. What beasts are to eat of the same corn stands beside it, at its own price.
        let wants = (lacks[0] + lacks[1]) * A_WEEK;
        if wants > 1e-3 && worth > 0.0 {
            tf.wants.push(Want { good, amount: there + wants, worth, day: 0, sows: true });
        }
    }
    tell(look, lay, town, tf, fields, bare, mostly.1, out);
}

/// Once a week, a tract a day of it: whoever is about to sow and has not got the seed for all of a field
/// sows something else there of which he has. Without oats he sows barley, and without wheat in autumn
/// more of both in spring. Only what no other crop of his can take lies bare.
pub(crate) fn sow_others(f: &mut Fields, look: &Look) {
    let sow_days = look.given(&SOW_DAYS) as i32;
    let today = look.day.of_year();
    let Fields { farms, slots, towns, town_of, lay, .. } = f;
    for i in (look.day.of_week() as usize..farms.len()).step_by(7) {
        let Some(tf) = towns.get(town_of[i] as usize).filter(|t| t.alive) else { continue };
        let farm = &mut farms[i];
        let has = |c: u16| {
            let [great, own] = [tf.seeded.get(c as usize), tf.small.seeded.get(c as usize)].map(|x| x.copied().unwrap_or(1.0));
            great + (own - great) * farm.own
        };
        // How long until the ground is opened for it. None if it stands already, or was sown.
        let waits = |c: u16| slots[i][..FIELDS_KEPT].iter().find(|s| s.crop == c && s.stage == Stage::Bare).map(|s| s.opens_in(today, sow_days));
        let mut plan = farm.plan;
        let mut free = 0.0;
        for p in plan.iter_mut().filter(|p| p.0 != NONE && p.1 > 0.0) {
            if !waits(p.0).is_some_and(|d| d < 10) || lay.crops[p.0 as usize].seed.1 <= 0.0 { continue; }
            let lacks = p.1 * (1.0 - has(p.0));
            if lacks < 0.01 { continue; }
            (p.1, free) = (p.1 - lacks, free + lacks);
        }
        if free <= 0.0 { continue; }
        let takes = |p: &(u16, f32)| p.0 != NONE && p.1 > 0.0 && waits(p.0).is_some_and(|d| d < 200) && has(p.0) > 0.99;
        let all: f32 = plan.iter().filter(|p| takes(p)).map(|p| p.1).sum();
        if all <= 0.0 { continue; }
        for p in plan.iter_mut() { if takes(p) { p.1 += free * p.1 / all; } }
        farm.plan = plan;
    }
}

/// So many fields without seed, when they should be sown, that a town talks of it. Not twice in a year.
#[allow(clippy::too_many_arguments)]
fn tell(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, fields: f32, bare: f32, mostly: usize, out: &mut Tray) {
    let share = bare / fields.max(1.0);
    // In its first week nobody has looked into the barn yet.
    let settled = tf.began.is_some_and(|b| look.day - b > 7);
    if !settled || fields < 100.0 || share < look.given(&SEED_TOLD) as f32 || look.day - tf.told_seed < 300 { return; }
    tf.told_seed = look.day;
    let eaten = tf.small.eaten - std::mem::replace(&mut tf.small.eaten_told, tf.small.eaten);
    // Told with the reason that weighs most, in food: too little put by, or those who could not wait.
    let lacks: f32 = (0..lay.crops.len()).map(|c| (tf.small.sows[c] - tf.small.seed[c]).max(0.0) * lay.feeds[c]).sum();
    let because = if eaten > 0.5 * lacks { "fields.because.seed_eaten" } else { "fields.because.seed_scarce" };
    out.tell(Happening {
        day: look.day,
        what: What::HarvestPoor,
        of: vec![Thing::Town(town)],
        at: look.board.towns.get(town).map(|t| t.middle),
        said: Said::new("fields.seed.short").with(Arg::Town(town)).with(Arg::Number(share as f64, Unit::Share)).with(Arg::Phrase(crate::show::named("crop", &look.facts.crops[lay.crops[mostly].id].name).word)),
        because: Some(Said::new(because)),
        weight: share * 2.0,
    });
}

/// Of the seed that is over, the part that comes down from the loft in a week.
const OVER_A_WEEK: f32 = 0.25;
/// The part of the seed still lacking that is sent for in a week.
const A_WEEK: f32 = 0.5;

/// Once a week: what is over when a crop is sown, or was put by for one that nobody means to sow any more,
/// is carried down again to be eaten or sold, a part of it each week. And families who have been hungry for
/// a month eat the seed. They know what they do.
pub(crate) fn eaten(look: &Look, lay: &Lay, town: TownId, s: &mut Small, out: &mut Tray) {
    for (c, crop) in lay.crops.iter().enumerate().filter(|(_, c)| c.seed.0 != NONE) {
        let over = (s.seed[c] - s.sows[c]).max(0.0) * OVER_A_WEEK;
        s.seed[c] -= over;
        s.barn[0][crop.seed.0 as usize] += over;
    }
    let feeds: f32 = s.seed.iter().zip(&lay.feeds).map(|(t, x)| t * x).sum();
    let all: f32 = s.held.iter().map(|h| h.ha * h.seed).sum();
    if feeds <= 0.0 || all <= 0.0 { return; }
    let after = look.given(&SEED_EATEN_MONTHS) as f32;
    let mut goes = vec![0.0f32; lay.crops.len()];
    for h in s.held.iter_mut().filter(|h| h.ha * h.seed > 0.01) {
        let Some(g) = look.board.groups.get(h.group).filter(|g| g.hungry_months > after) else { continue };
        let Some(store) = look.books.store_at(Party::Group(h.group), town) else { continue };
        let part = h.ha * h.seed / all;
        let wants = (g.women + g.men + g.children) as f32 * (look.given(&cost::EATS) / rate::WEEKS_IN_YEAR * look.given(&SEED_EATEN)) as f32;
        let share = (wants / (feeds * part)).min(1.0);
        let gives: Vec<(GoodId, Amount)> = lay.crops.iter().enumerate().filter(|(c, _)| s.seed[*c] > 0.0 && lay.feeds[*c] > 0.0).map(|(c, crop)| {
            let n = s.seed[c] * part * share;
            goes[c] += n;
            (lay.goods[crop.seed.0 as usize], Amount::from_f64(n as f64))
        }).filter(|g| g.1.is_some()).collect();
        h.seed *= 1.0 - share;
        s.eaten += wants.min(feeds * part);
        if !gives.is_empty() { out.book(Party::Group(h.group), TAG_DAILY, BookAct::Run { store, takes: Vec::new(), gives, why: Why::Grown, rest: books::Rest::Usual }); }
    }
    for (seed, n) in s.seed.iter_mut().zip(goes) { *seed = (*seed - n).max(0.0); }
}
