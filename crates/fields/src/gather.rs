//! What grew without anybody sowing it: timber, firewood, game (design page 5, "Four
//! things that grow back").
//!
//! One rule for all of them. A town takes first what costs least to fetch, so the woods
//! nearest to it go first, and each year's timber comes from a little further away and is a
//! little dearer. Nothing is taken that costs more to fetch than it brings. What is left
//! alone grows back, day by day (`grow`). Fish follow the same rule from the landings
//! (`yards`). In a wood that somebody holds he has a say in what is ready to be felled
//! (`forest`).

use crate::forest;
use crate::given::*;
use crate::plot::*;
use crate::prices;
use crate::tools::*;
use crate::town::{TAG_PAY, TownFarm};
use crate::week::Rows;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Why};

/// Something to be had on a tract: pounds to fetch a measure, and how many there are.
#[derive(Clone, Copy)]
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

/// How much of a good is bought in a town in a day, with what was lacking, as far as it would still be bought at such a price ([`board::WareLine::lacking_at`]).
pub fn bought_a_day(look: &Look, town: TownId, good: GoodId, price: f64) -> ByDay<f64> {
    prices::line(look, town, look.facts.ware(facts::Ware::Good(good))).map_or(ByDay::NONE, |l| (l.sold.to_f64() + l.lacking_at(l.short, price)).a_day())
}

/// How much of a good a town would take in a day of these weeks beyond what comes in by itself: what is bought there, and enough to have some weeks' worth lying ready.
pub fn wanted_a_day(look: &Look, town: TownId, tf: &TownFarm, good: GoodId, price: f64) -> ByDay<f64> {
    let days = look.given(&STOCK_DAYS);
    let there = tf.store.map_or(0.0, |s| look.books.has(s, good).to_f64());
    let sales = bought_a_day(look, town, good, price);
    (sales + ByDay::of((sales.over(days) - there) / days)).at_least_none()
}

pub fn woods(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], changes: &mut Vec<Change>) {
    let lay = rows.lay;
    (tf.felling, tf.cords, tf.cord_hours) = (0.0, 0.0, 0.0);
    // Pounds that what is felled brings when the way to town is paid, and hours that it takes.
    let mut pays = [0.0f64; 2];
    let Some(timber) = lay.ids.timber else { return };
    let good = lay.goods[timber as usize];
    let weight = look.facts.goods[good].weight_t;
    let hour = by_tool(rows, tf);
    // What is felled this week is sold next week, so he goes by what is paid now as much as by what it has cost for years. By the second alone nobody
    // took an axe to a wood while timber fetched thirty times what it used to, for he waited three years to believe it.
    let price = prices::now(look, lay, town, tf, timber);
    let want = wanted_a_day(look, town, tf, good, price).a_week().0;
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
            let Some(Some((m3, years))) = lay.kinds.get(kind as usize) else { continue };
            for a in RIPE..AGES {
                // What whoever holds the wood is ready to part with.
                let there = (ages[a] * m3 * GROWN[a]) as f64 * forest::may_fell(w, &rows.ground[*i as usize], rows_of, a, *years as f64)[0];
                // Old trees before young ones, planted before wild: they were planted for it.
                if there > 0.5 { stems.push(Source { cost, tract: *i, there, part: a as u8 + if rows_of { 16 } else { 0 } }); }
            }
        }
    }
    let mut got = 0.0;
    // Pounds that this week's felling leaves in the state's forests.
    let mut stumpage = 0.0;
    // Last week's hands say how much of a plan is really felled.
    let [ours, theirs] = felled(tf).map(f64::from);
    let done = (ours + theirs).max(0.05);
    // What the farms hold back of it for whoever's wood it is.
    let paid = ours.max(0.05) + theirs * look.given(&STUMPAGE);
    for (n, takes) in nearest_first(&mut stems, price, want) {
        let s = &stems[n];
        let (planted, age) = (s.part >= 16, (s.part % 16) as usize);
        changes.push(Change::Fell { tract: s.tract, rows: planted, age, ha: (takes * done / per_ha(rows, s.tract, planted, age).max(1e-6)) as f32 });
        got += takes;
        pays = [pays[0] + takes * (price - s.cost), pays[1] + takes * look.given(&FELL_HOURS)];
        if of_state(rows, s.tract, planted) { stumpage += takes * paid * (price - s.cost).max(0.0); }
    }
    tf.felling = (got / 7.0) as f32;

    // Firewood that coppices and branches do not give is cut in the woods, from trees of
    // any size but the smallest. A hearth does not mind. A grown tree is as good for it, if nobody wants it for timber this week, but it has to be
    // felled and then cut up and split, so the small ones go first. Nobody burned them once: round a town of planet 3 the last of
    // 160,000 tonnes of small trees was gone after fifteen months, a tonne of firewood then cost as much as one of wheat, farmers planted
    // coppices on their cornland, and 600,000 tonnes of grown trees stood there at two pence the cubic metre.
    tf.stumpage = stumpage as f32;
    // An hour in the woods brings its wage and what is left over. Whoever hires for it goes by the same sum by which the trees were chosen.
    let an_hour = |pays: [f64; 2]| if pays[1] > 0.0 { (hour + pays[0] / pays[1]) as f32 } else { 0.0 };
    tf.fell_pays = an_hour(pays);
    let Some(fire) = lay.ids.firewood else { return };
    let price = prices::now(look, lay, town, tf, fire);
    let want = (wanted_a_day(look, town, tf, lay.goods[fire as usize], price) - ByDay::of(tf.felling as f64 * look.given(&BRANCHES_T))).at_least_none().a_week().0;
    if want <= 0.0 { return; }
    let goes = 1.0 - tf.stays(fire as usize);
    // Hours to a tonne, of small trees and of grown ones.
    let hours = [look.given(&CORD_HOURS), look.given(&CORD_HOURS) + look.given(&FELL_HOURS) / weight];
    let costs = |i: usize, hours: f64| hours * (1.0 + 2.0 * rows.lay.place[i].slope as f64) * hour + rows.farms[i].road.tonne as f64 * goes;
    let mut cords: Vec<Source> = stems.iter().filter(|s| s.there > 0.5).map(|s| Source { cost: costs(s.tract as usize, hours[1]), there: s.there * weight, ..*s }).collect();
    for i in list {
        let w = &rows.woods[*i as usize];
        let cost = costs(*i as usize, hours[0]);
        for (planted, kind, ages) in [(false, w.kind, &w.ages), (true, w.plant, &w.rows)] {
            let Some(Some((_, years))) = lay.kinds.get(kind as usize) else { continue };
            for a in 1..RIPE {
                let [felled, thinned] = forest::may_fell(w, &rows.ground[*i as usize], planted, a, *years as f64);
                let there = ages[a] as f64 * per_ha(rows, *i, planted, a) * weight;
                let part = a as u8 + if planted { 16 } else { 0 };
                if there * felled > 0.5 { cords.push(Source { cost, tract: *i, there: there * felled, part }); }
                // From a stand that is to grow old only what is in the way of the others is taken.
                let thins = there * thinned * look.given(&THINNED) / rate::WEEKS_IN_YEAR;
                if thins > 0.01 { cords.push(Source { cost, tract: *i, there: thins, part: part + THINS }); }
            }
        }
    }
    let (mut got, mut works) = (0.0, 0.0);
    for (n, takes) in nearest_first(&mut cords, price, want) {
        let s = &cords[n];
        let (planted, age) = (s.part & 16 > 0, (s.part & 15) as usize);
        let takes_h = takes * hours[(age >= RIPE) as usize];
        (got, works) = (got + takes, works + takes_h);
        pays = [pays[0] + takes * (price - s.cost), pays[1] + takes_h];
        if of_state(rows, s.tract, planted) { stumpage += takes * paid * (price - s.cost).max(0.0); }
        if s.part >= THINS { continue; }
        let t_ha = per_ha(rows, s.tract, planted, age) * weight;
        changes.push(Change::Fell { tract: s.tract, rows: planted, age, ha: (takes * done / t_ha.max(1e-6)) as f32 });
    }
    (tf.cords, tf.cord_hours) = ((got / 7.0) as f32, (works / 7.0) as f32);
    tf.fell_pays = an_hour(pays);
    tf.stumpage = stumpage as f32;
}
/// Which part of what was marked in the woods the farms' own hands have felled, and which the families, who take what is left standing: whoever has
/// no work on a morning goes to the wood with his axe, sells what he fells and owes a part of it to whoever holds the wood.
///
/// Only hired hands felled once. When the farms had no coin for wages, from the first autumn on, not a tree fell in a town of forty thousand with a quarter of its
/// hours idle; timber cost a hundred times what it used to, and with it went charcoal, iron, and every cart.
pub fn felled(tf: &TownFarm) -> [f32; 2] {
    let ours = tf.got[FELLING].clamp(0.0, 1.0);
    [ours, if tf.small.shared { (1.0 - ours) * tf.small.got[FELLING].clamp(0.0, 1.0) } else { 0.0 }]
}

/// Marks what is thinned out of a stand and not felled with it.
const THINS: u8 = 32;

/// Does the state's purse get what is left of the price? Of the trees that came by themselves only
/// if most of the wood here is the state's.
fn of_state(rows: &Rows, tract: u32, planted: bool) -> bool {
    let i = tract as usize;
    rows.woods[i].keeper == forest::Keeper::State && (planted || forest::held(&rows.ground[i]) > 0.5)
}

/// Every week the farms, whose carts and axes are hired for it, pay the state for what stood in its
/// forests, less the wages of its foresters.
pub fn pay_the_state(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], out: &mut Tray) {
    let ha: f32 = list.iter().map(|i| *i as usize).filter(|i| rows.woods[*i].keeper == forest::Keeper::State).map(|i| rows.ground[i][WOOD] + rows.ground[i][PLANTED]).sum();
    tf.forest_ha = ha;
    if ha <= 0.0 { return; }
    let hours = ha as f64 * look.given(&FORESTER_HOURS) / rate::WEEKS_IN_YEAR;
    tf.cleared_at = (tf.cleared_at * tf.backlog + tf.wage * hours as f32) / (tf.backlog + hours as f32).max(1e-6);
    tf.backlog += hours as f32;
    let owes = tf.stumpage as f64 - hours * tf.wage as f64;
    let (Some(from), Some(to)) = (tf.purse, look.books.purses_of(Party::State).first().copied()) else { return };
    let most = Coin::from_f64(owes.max(0.0));
    if most.is_some() { out.book(Party::Farms(town), TAG_PAY, BookAct::Pay { from, to, most, why: Why::Rent }); }
}

/// Cubic metres on a hectare of trees of one age.
fn per_ha(rows: &Rows, tract: u32, planted: bool, age: usize) -> f64 {
    let w = &rows.woods[tract as usize];
    let kind = if planted { w.plant } else { w.kind };
    rows.lay.kinds.get(kind as usize).copied().flatten().map_or(0.0, |k| (k.0 * GROWN[age]) as f64)
}

/// Pounds for an hour of felling with what the town fells with.
fn by_tool(rows: &Rows, tf: &TownFarm) -> f64 { tf.hour(rows.lay, FELLING, tf.wage.max(1e-5) as f64, 0.8) }

/// Hunting for meat and hides, where wild animals are many and hands cost little beside
/// meat. It pays at the edge of the settled country and beyond the last field, and ends as the
/// animals do, when the plough has come.
pub fn game(look: &Look, rows: &Rows, town: TownId, tf: &mut TownFarm, list: &[u32], changes: &mut Vec<Change>) {
    tf.game = 0.0;
    let ids = &rows.lay.ids;
    let Some(meat) = ids.meat else { return };
    let hides = ids.hides.map_or(0.0, |k| tf.price(k) * look.given(&GAME_HIDES));
    let price = tf.price(meat) + hides;
    // An hour in the woods has to bring what one brings elsewhere: next to nothing where many hands
    // are idle, so there the hunters go far and long, and the game is soon thin.
    let wage = (if tf.small.shared && tf.small.hour > 0.0 { tf.small.hour } else { tf.wage }).max(1e-5) as f64;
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
    let want = wanted_a_day(look, town, tf, rows.lay.goods[meat as usize], tf.price(meat)).a_week().0;
    let done = if tf.small.shared { tf.small.got[OTHER] } else { tf.got[OTHER] }.clamp(0.05, 1.0) as f64;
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
