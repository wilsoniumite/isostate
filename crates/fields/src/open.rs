//! The old country on its first day (design page 15).
//!
//! `towns` says where the towns stand and how many people live in them and round them.
//! From that follows how much has to be ploughed. The best ground near a town goes to the
//! plough first; meadows lie where it is damp, commons and pastures on what is left, and
//! woods where nothing else would grow. Then every farmer thinks once, on guessed prices,
//! about what to sow and what to keep, and the years before the first day put right what
//! was guessed badly.

use crate::Fields;
use crate::choose;
use crate::given::*;
use crate::ground;
use crate::plot::*;
use crate::soil::{self, SoilRules};
use crate::tools::{JOBS, PLOUGHING, Tool};
use crate::town::*;
use base::*;
use board::{Look, Opening, Tray};
use books::BookAct;
use rayon::prelude::*;

pub(crate) fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Fields {
    let mut f = Fields::default();
    f.wake(look);
    let wage = look.given(&cost::given::FIRST_WAGE) as f32;
    for (t, first) in opening.towns.iter().enumerate() {
        let id = TownId(t as u32);
        let key = look.board.towns.get(id).map_or_else(|| key_of(&first.name), |l| l.key);
        let mut tf = TownFarm::new(key, &f.lay);
        guess(look, &f, &mut tf, wage);
        tf.let_share = look.given(&LET_SHARE) as f32;
        tf.villagers = (first.country_people as f64 / (first.people + first.country_people).max(1) as f64) as f32;
        tray.book(Party::Farms(id), TAG_OPEN, BookAct::Open { owner: Party::Farms(id), town: id });
        f.towns.push(tf);
    }
    for (t, first) in opening.towns.iter().enumerate() {
        settle_country(&mut f, look, t, first.at, &first.tracts, first.people + first.country_people, tray);
    }

    // Everybody thinks once, for what to sow and keep and not for changing the ground.
    let farmed_tracts: Vec<usize> = (0..f.farms.len()).filter(|i| farmed(&f.ground[*i]) > 0.0).collect();
    let thoughts: Vec<Option<choose::Verdict>> = {
        let f = &f;
        farmed_tracts.par_iter().map(|i| choose::think(f, look, *i)).collect()
    };
    for (i, v) in farmed_tracts.into_iter().zip(thoughts) {
        let v = v.unwrap_or_else(|| choose::Verdict { plan: [(NONE, 0.0); FIELDS_KEPT], herds: [(NONE, 0.0); BEASTS_KEPT], ..Default::default() });
        plant(&mut f, look, i, v);
    }
    for t in 0..f.towns.len() { store_up(&mut f, look, t, opening.towns[t].people + opening.towns[t].country_people); }
    f
}

/// What a town's farms believe before anybody has met at a market.
fn guess(look: &Look, f: &Fields, tf: &mut TownFarm, wage: f32) {
    let lay = &f.lay;
    (tf.wage, tf.harvest_wage) = (wage, wage * 1.3);
    tf.prices = lay.hours_in.iter().map(|h| h * wage * 1.4).collect();
    for (c, crop) in lay.crops.iter().enumerate() { tf.crops[c] = look.facts.crops[crop.id].knows.is_empty(); }
    for (h, herd) in lay.herds.iter().enumerate() { tf.herds[h] = look.facts.herds[herd.id].knows.is_empty(); }
    // Nobody in an old country digs his fields with a spade.
    let team = lay.tools_for[PLOUGHING].iter().find(|k| look.facts.helpers[lay.helpers[**k as usize].helper].knows.is_empty());
    if let Some(k) = team { tf.tools[PLOUGHING] = Tool { helper: *k, does: lay.helpers[*k as usize].does, cost: wage * look.given(&TEAM_LEAVES) as f32, worth: 0.0 }; }
}

/// How well the best corn of a tract does beside its best anywhere.
fn corn_does(f: &Fields, rules: &SoilRules, i: usize) -> f64 {
    let works = f.farms[i].works(0.0);
    (0..f.lay.crops.len())
        .filter(|c| f.lay.crops[*c].cover == PLOUGH)
        .map(|c| soil::bears(rules, &f.lay, i, works, &f.soils[i], c, 1.0).tonnes / f.lay.crops[c].yields.max(1e-6) as f64)
        .fold(0.0, f64::max)
}

fn settle_country(f: &mut Fields, look: &Look, town: usize, at: Spot, tracts: &[TractId], people: u32, tray: &mut Tray) {
    let rules = SoilRules::of(look.givens);
    let id = TownId(town as u32);
    let cart = f.lay.cart_hours * look.given(&cost::given::FIRST_WAGE);
    let mut list: Vec<(usize, f64)> = Vec::new();
    for t in tracts {
        let i = t.index();
        if i >= f.farms.len() || f.farms[i].gone || f.lay.place[i].water { continue; }
        let km = f.lay.place[i].at.far(at) / 1000.0 * look.given(&CROW_BENDS);
        f.town_of[i] = town as u32;
        f.farms[i].road = Road { tonne: (km * cart) as f32, km: km as f32 };
        let does = corn_does(&*f, &rules, i);
        // Twice as good is four times as likely to be under the plough. Far is less so, as far
        // as its corn goes to town.
        list.push((i, does * does / (1.0 + km / 12.0 * (1.0 - f.towns[town].villagers as f64))));
    }
    // Hectares under the plough, of which a part feeds horses and a part rests.
    let wants = people as f64 * look.given(&PLOUGH_HA_HEAD);
    let most = look.given(&PLOUGH_MOST);
    let share = |k: f64, w: f64| (k * w).min(most);
    let area = |f: &Fields, i: usize| f.ground[i][WILD] as f64;
    let whole = |f: &Fields, k: f64| list.iter().map(|(i, w)| share(k, *w) * area(f, *i)).sum::<f64>();
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..40 {
        if whole(&*f, hi) >= wants { break; }
        lo = hi;
        hi *= 2.0;
    }
    for _ in 0..30 {
        let mid = (lo + hi) / 2.0;
        if whole(&*f, mid) < wants { lo = mid; } else { hi = mid; }
    }
    for (i, w) in &list {
        let i = *i;
        let ha = area(&*f, i);
        let p = f.lay.place[i];
        let plough = share(hi, *w);
        let rest = 1.0 - plough;
        // Settled close by the plough, thinly far out.
        let near = (plough / most).clamp(0.05, 1.0);
        let grass = (p.grass as f64 / 3.0).min(1.0);
        let meadow = rest * near * grass * maths::ease(0.15, 0.6, p.wet as f64) * 0.45;
        let common = rest * near * 0.30;
        let pasture = rest * near * grass * 0.30;
        let wood = (rest - meadow - common - pasture).max(0.0) * p.trees as f64 * near * 0.5;
        // Fields are cleared ground: woods stay on what is wood or wild.
        let before = f.ground[i][WILD];
        for (cover, share) in [(PLOUGH, plough), (MEADOW, meadow), (PASTURE, pasture), (COMMON, common), (WOOD, wood)] {
            let part = (share * ha) as f32;
            if part > 0.05 { ground::turn(f, look, i, WILD, cover, part, id, tray); }
        }
        let g = f.ground[i];
        let trees = (g[WILD] + g[WOOD]) / before.max(0.01);
        // Cut over for centuries, so there are more young trees than old ones.
        let young = near as f32;
        let stand: f32 = f.woods[i].ages.iter().sum::<f32>() * trees;
        let old = f.woods[i].ages.map(|a| a * trees);
        let cut = [0.35, 0.28, 0.2, 0.1, 0.07].map(|a| a * stand);
        for a in 0..AGES { f.woods[i].ages[a] = old[a] + (cut[a] - old[a]) * young; }
        // And ground that has borne corn for a thousand years is not what it was.
        let worn = look.given(&OLD_FIELDS) as f32;
        for x in &mut f.soils[i].food { *x *= 1.0 - (1.0 - worn) * near as f32; }
        f.lives[i].wild = 1.0 - 0.8 * near as f32;
        f.lives[i].turf = 0.75;
    }
}

/// Puts a farmer's first plan into the ground as it stands on this day of the year.
fn plant(f: &mut Fields, look: &Look, i: usize, mut v: choose::Verdict) {
    if v.plan.iter().all(|p| p.0 == NONE) {
        // Nothing seemed to pay at guessed prices. People eat all the same: the crops that
        // do best here.
        let mut best: Vec<(u8, u16)> = (0..f.lay.crops.len())
            .filter(|c| f.lay.crops[*c].cover == PLOUGH && look.facts.crops[f.lay.crops[*c].id].knows.is_empty())
            .map(|c| (f.lay.crop_at(i, c).0[0], c as u16))
            .filter(|c| c.0 > 100)
            .collect();
        best.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        for (n, (_, c)) in best.into_iter().take(FIELDS_KEPT).enumerate() { v.plan[n] = (c, 0.17); }
    }
    f.farms[i].plan = v.plan;
    f.farms[i].rent = v.rent.max(0.0);
    f.farms[i].parts = v.parts;
    let g = f.ground[i];
    let today = look.day.of_year();
    // As it would stand if last year's plan had been the same.
    let grown = |sow: u16, reap: u16| -> Option<i32> {
        let since = (today - sow as i32).rem_euclid(DAYS);
        (since < days_between(sow, reap)).then_some(since)
    };
    let slot = |f: &mut Fields, n: usize, crop: u16, ha: f32, yearly: bool| {
        if ha <= 0.05 { return; }
        let (_, [sow, reap]) = f.lay.crop_at(i, crop as usize);
        let mut s = Slot { crop, sow, reap, ha, ..Slot::default() };
        if let Some(days) = if yearly { grown(sow, reap) } else { Some((today - reap as i32).rem_euclid(DAYS)) } {
            (s.stage, s.stands, s.days) = (Stage::Growing, ha, days as u16);
            (s.rain, s.care) = (days as f32, days as f32);
        }
        f.slots[i][n] = s;
    };
    for (n, (crop, share)) in v.plan.iter().enumerate() {
        if *crop != NONE { slot(f, n, *crop, share * g[PLOUGH], true); }
    }
    let first_of = |f: &Fields, cover: usize| f.lay.crops.iter().position(|c| c.cover == cover).map(|c| c as u16);
    if let Some(hay) = v.hay.or_else(|| first_of(&*f, MEADOW)) { slot(f, HAY, hay, g[MEADOW], false); }
    let live = &mut f.lives[i];
    for (n, (kind, heads)) in v.herds.iter().enumerate() {
        if *kind == NONE || *heads <= 0.05 { continue; }
        live.herds[n] = Beasts { kind: *kind, heads: *heads, want: *heads };
    }
    live.sward = 0.8;
}

/// Barns as full as they are on this day, tools, and a purse for some months of wages. They
/// serve everybody who buys there, in the town and in its villages.
fn store_up(f: &mut Fields, look: &Look, town: usize, people: u32) {
    let lay = &f.lay;
    let mut stores = Load::default();
    let mut heads = vec![0.0f32; lay.herds.len()];
    let (mut ha, mut plough) = (0.0f32, 0.0f32);
    for i in (0..f.farms.len()).filter(|i| f.town_of[*i] == town as u32) {
        let g = &f.ground[i];
        ha += farmed(g);
        plough += g[PLOUGH];
        for s in f.slots[i].iter().filter(|s| !s.is_free()) {
            let crop = &lay.crops[s.crop as usize];
            // The share of the last harvest that has not been eaten yet.
            let left = days_between(look.day.of_year() as u16, s.reap) as f32 / DAYS as f32;
            for (k, n) in &crop.gives { stores.add(lay.goods[*k as usize], s.ha * crop.yields * (1.0 - crop.seed) * n * left * 0.8); }
        }
        for h in f.lives[i].herds.iter().filter(|h| h.kind != NONE) { heads[h.kind as usize] += h.heads; }
    }
    // Hay beyond what the meadows gave: aftermath, and what was cut by the roadside.
    let hungry: f32 = lay.herds.iter().enumerate().map(|(h, k)| heads[h] * k.eats * k.grass).sum();
    if let Some(k) = lay.ids.hay { stores.add(lay.goods[k as usize], hungry * 0.12); }
    if let Some(k) = lay.ids.timber { stores.add(lay.goods[k as usize], people as f32 * 0.1); }
    if let Some(k) = lay.ids.firewood { stores.add(lay.goods[k as usize], people as f32 * 0.3); }
    // The teams of a country that is ploughed every year, by the machine known to all.
    let known = |k: &u16| look.facts.helpers[lay.helpers[*k as usize].helper].knows.is_empty();
    for job in 0..JOBS {
        for k in lay.tools_for[job].iter().filter(|k| known(*k)) {
            let h = &lay.helpers[*k as usize];
            let needs = if job == PLOUGHING { plough / look.given(&HA_A_PLOUGH) as f32 } else { 0.0 };
            let kinds = lay.tools_for[job].iter().filter(|k| known(*k)).count().max(1) as f32;
            stores.add(lay.tool_goods[h.good as usize], needs / kinds);
            for (g, n) in &h.burns { stores.add(*g, needs / kinds * n * 500.0); }
        }
    }
    let yards: Vec<crate::yards::Yard> = lay
        .yards
        .iter()
        .enumerate()
        .filter(|(_, y)| {
            let near = look.given(&BOATS_KM) * 1000.0;
            let at = f.farms.iter().enumerate().find(|(i, _)| f.town_of[*i] == town as u32).map(|(i, _)| lay.place[i].at);
            y.lends == crate::lay::Lends::Fish
                && look.facts.recipes[y.recipe].knows.is_empty()
                && at.is_some_and(|at| lay.waters.iter().any(|w| lay.place[*w as usize].at.far(at) < near))
        })
        .map(|(kind, y)| {
            let a_year = look.facts.recipes[y.recipe].runs_a_year.max(1.0) as f32;
            crate::yards::Yard { kind: kind as u16, size: people as f32 * look.given(&FISH_A_HEAD) as f32 / a_year, ..Default::default() }
        })
        .collect();

    let tf = &mut f.towns[town];
    tf.heads = heads;
    tf.farmed_ha = ha;
    tf.barns = ha / look.given(&BARN_HA) as f32;
    tf.yards = yards;
    tf.first = Some(First { coin: ha * look.given(&FIRST_COIN) as f32, stores: stores.0 });
}
