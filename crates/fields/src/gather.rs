//! What grew without anybody sowing it: timber, firewood, game (design page 5, "Four
//! things that grow back").
//!
//! One rule for all of them. A town takes first what costs least to fetch, so the woods
//! nearest to it go first, and each year's timber comes from a little further away and is a
//! little dearer. Nothing is taken that costs more to fetch than it brings. What is left
//! alone grows back, day by day (`grow`). Fish follow the same rule from the landings
//! (`yards`).

use crate::given::*;
use crate::plot::*;
use crate::prices;
use crate::tools::*;
use crate::town::TownFarm;
use crate::week::Rows;
use base::*;
use board::Look;

/// Something to be had on a tract: pounds to fetch a measure, and how many there are.
pub struct Source {
    pub cost: f64,
    pub tract: u32,
    pub there: f64,
    /// Which part of the tract's stock it is.
    pub part: u8,
}

/// Takes `want` from the cheapest sources whose cost the price covers. Says how much of each.
pub fn nearest_first(sources: &mut [Source], price: f64, want: f64) -> Vec<(usize, f64)> {
    let mut order: Vec<usize> = (0..sources.len()).filter(|n| sources[*n].cost < price && sources[*n].there > 0.0).collect();
    order.sort_by(|a, b| {
        let (a, b) = (&sources[*a], &sources[*b]);
        a.cost.total_cmp(&b.cost).then(a.tract.cmp(&b.tract)).then(b.part.cmp(&a.part))
    });
    let mut left = want;
    let mut out = Vec::new();
    for n in order {
        if left <= 0.0 { break; }
        let takes = left.min(sources[n].there);
        sources[n].there -= takes;
        left -= takes;
        out.push((n, takes));
    }
    out
}

/// How much of a good a town would take in a day beyond what comes in by itself: what it
/// bought and what it lacked, and enough to keep some weeks' worth lying ready.
pub fn wanted_a_day(look: &Look, town: TownId, tf: &TownFarm, good: GoodId) -> f64 {
    let days = look.given(&STOCK_DAYS);
    let there = tf.store.map_or(0.0, |s| look.books.has(s, good).to_f64());
    let Some(l) = prices::line(look, town, look.facts.ware(facts::Ware::Good(good))) else { return 0.0 };
    // What was lacking at the old cost, before the price climbed. Where nobody sold any there
    // was no price, and what people say they would have given is a guess: a part is believed.
    let sales = (l.sold.to_f64() + l.short.to_f64().max(0.5 * l.unmet.to_f64())) / 30.0;
    (sales + (sales * days - there) / days).max(0.0)
}

pub fn woods(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], changes: &mut Vec<Change>) {
    let lay = rows.lay;
    (tf.felling, tf.cords) = (0.0, 0.0);
    let Some(timber) = lay.ids.timber else { return };
    let good = lay.goods[timber as usize];
    let weight = look.facts.goods[good].weight_t;
    let hour = by_tool(rows, tf);
    // With a price only half believed nobody fells at a loss, nor stops for a penny.
    let price = tf.price(timber);
    let want = wanted_a_day(look, town, tf, good) * 7.0;
    if want <= 0.0 && lay.ids.firewood.is_none() { return; }

    // The village fetches its own from the nearest wood.
    let goes = 1.0 - tf.stays(timber as usize);
    let mut stems: Vec<Source> = Vec::new();
    for i in list {
        let w = &rows.woods[*i as usize];
        let road = rows.farms[*i as usize].road.tonne as f64;
        let steep = 1.0 + 2.0 * rows.lay.place[*i as usize].slope as f64;
        let cost = look.given(&FELL_HOURS) * steep * hour + road * weight * goes;
        for (rows_of, kind, ages) in [(false, w.kind, &w.ages), (true, w.plant, &w.rows)] {
            let Some(Some((m3, _))) = lay.kinds.get(kind as usize) else { continue };
            for a in RIPE..AGES {
                let there = (ages[a] * m3 * GROWN[a]) as f64;
                // Old trees before young ones, planted before wild: they were planted for it.
                if there > 0.5 { stems.push(Source { cost, tract: *i, there, part: a as u8 + if rows_of { 16 } else { 0 } }); }
            }
        }
    }
    let mut got = 0.0;
    // Last week's hands say how much of a plan is really felled.
    let done = tf.got[FELLING].clamp(0.05, 1.0) as f64;
    for (n, takes) in nearest_first(&mut stems, price, want) {
        let s = &stems[n];
        let (planted, age) = (s.part >= 16, (s.part % 16) as usize);
        changes.push(Change::Fell { tract: s.tract, rows: planted, age, ha: (takes * done / per_ha(rows, s.tract, planted, age).max(1e-6)) as f32 });
        got += takes;
    }
    tf.felling = (got / 7.0) as f32;

    // Firewood that coppices and branches do not give is cut in the woods, from trees of
    // any size but the smallest. A hearth does not mind.
    let Some(fire) = lay.ids.firewood else { return };
    let want = (wanted_a_day(look, town, tf, lay.goods[fire as usize]) - tf.felling as f64 * look.given(&BRANCHES_T)).max(0.0) * 7.0;
    if want <= 0.0 { return; }
    let price = tf.price(fire);
    let goes = 1.0 - tf.stays(fire as usize);
    let mut cords: Vec<Source> = Vec::new();
    for i in list {
        let w = &rows.woods[*i as usize];
        let road = rows.farms[*i as usize].road.tonne as f64;
        let steep = 1.0 + 2.0 * rows.lay.place[*i as usize].slope as f64;
        let cost = look.given(&CORD_HOURS) * steep * hour + road * goes;
        for a in 1..RIPE {
            let there = w.ages[a] as f64 * per_ha(rows, *i, false, a) * weight;
            if there > 0.5 { cords.push(Source { cost, tract: *i, there, part: a as u8 }); }
        }
    }
    let mut got = 0.0;
    for (n, takes) in nearest_first(&mut cords, price, want) {
        let s = &cords[n];
        let t_ha = per_ha(rows, s.tract, false, s.part as usize) * weight;
        changes.push(Change::Fell { tract: s.tract, rows: false, age: s.part as usize, ha: (takes * done / t_ha.max(1e-6)) as f32 });
        got += takes;
    }
    tf.cords = (got / 7.0) as f32;
}

/// Cubic metres on a hectare of trees of one age.
fn per_ha(rows: &Rows, tract: u32, planted: bool, age: usize) -> f64 {
    let w = &rows.woods[tract as usize];
    let kind = if planted { w.plant } else { w.kind };
    rows.lay.kinds.get(kind as usize).copied().flatten().map_or(0.0, |k| (k.0 * GROWN[age]) as f64)
}

/// Pounds for an hour of felling with what the town fells with.
fn by_tool(rows: &Rows, tf: &TownFarm) -> f64 { hour(rows.lay, &tf.tools[FELLING], tf.wage.max(1e-5) as f64, 0.8) }

/// Hunting for meat and hides, where wild animals are many and hands cost little beside
/// meat. It pays at the edge of the settled country and ends as the animals do.
pub fn game(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], changes: &mut Vec<Change>) {
    tf.game = 0.0;
    let ids = &rows.lay.ids;
    let Some(meat) = ids.meat else { return };
    let hides = ids.hides.map_or(0.0, |k| tf.price(k) * look.given(&GAME_HIDES));
    let price = tf.price(meat) + hides;
    let wage = tf.wage.max(1e-5) as f64;
    let goes = 1.0 - tf.stays(meat as usize);
    let mut herds: Vec<Source> = Vec::new();
    for i in list {
        let k = *i as usize;
        let wild = rows.lives[k].wild as f64;
        let road = rows.farms[k].road.tonne as f64 * goes;
        if wild <= 0.0 || price <= road { continue; }
        // The fewer there are the longer one looks for them. So nobody hunts the last ones:
        // it ends where the next would cost more than it brings.
        let look_for = look.given(&GAME_HOURS) * wage;
        let left = look_for / (price - road);
        let there = rows.farms[k].area_ha as f64 / 100.0 * look.given(&GAME_T_KM2) * (wild - left);
        herds.push(Source { cost: look_for / wild + road, tract: *i, there, part: 0 });
    }
    let want = wanted_a_day(look, town, tf, rows.lay.goods[meat as usize]) * 7.0;
    let done = tf.got[OTHER].clamp(0.05, 1.0) as f64;
    let mut got = 0.0;
    for (n, takes) in nearest_first(&mut herds, price, want) {
        let s = &herds[n];
        let k = s.tract as usize;
        let all = rows.farms[k].area_ha as f64 / 100.0 * look.given(&GAME_T_KM2) * rows.lives[k].wild as f64;
        changes.push(Change::Hunt { tract: s.tract, share: (takes * done / all.max(1e-9)) as f32 });
        got += takes;
    }
    tf.game = (got / 7.0) as f32;
}
