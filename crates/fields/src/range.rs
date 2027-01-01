//! Beyond the last field: herders on open grass, and what the woods give to a hunter (design pages 5
//! and 14).
//!
//! "I can imagine 2 people living off the land [...] if they are like hunting or reindeer herders or
//! ranchers in the wild west" (Stella, 21 Dec). A family that means to live from free ground asks
//! where an hour of work feeds it best ([`crate::held::claim`]). On good soil that is under the spade.
//! On dry, cold or steep grass far from everybody it is behind a herd: a few hours a year for each
//! beast, and a great deal of land. Nobody clears that or fences it, so it is held thinly. The beasts
//! breed, walk to market on their own feet, and so do the hides.
//!
//! What holds a herder back is not land. He has to begin with beasts, which somebody has to part with
//! and he has to pay for. So the first ranches begin with a few heifers, and are years in growing.
//!
//! It lasts until the plough comes. On his own day each year whoever works the tract asks what corn
//! would leave there (`choose`), and when a road or a railway has brought the market near enough the
//! range is broken up, and the herders go farther out.
//!
//! Hunting needs no beasts and no land, only idle mornings. What lives in nobody's wood is anybody's.
//! How far it pays to go for it is asked once a week (`gather::game`), and the hours are the families'
//! own (`held::barn`).

use crate::Fields;
use crate::given::*;
use crate::held::{Held, fields_of};
use crate::lay::*;
use crate::over_sea::Crossing;
use crate::plot::*;
use crate::town::*;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Why};

/// A herd that somebody could live from on a tract: million kilocalories for an hour's work, its
/// kind, and how many of them a hectare feeds the whole year round.
#[derive(Clone, Copy, Debug)]
struct Range { an_hour: f64, kind: u16, heads_ha: f64 }

/// Million kilocalories that a grown one of each kind gives in a year, with its young, as they are bred in the town from which the heifers come.
fn feeds(look: &Look, lay: &Lay, tf: &TownFarm) -> Vec<f64> {
    let food = cost::eaten_at_home(look.facts);
    let live = look.given(&YOUNG_LIVE);
    let of = |list: &[(u16, f32)]| list.iter().map(|(k, n)| food[lay.goods[*k as usize].index()] * *n as f64).sum::<f64>();
    lay.herds.iter().zip(&tf.gives).zip(&tf.meat).map(|((h, gives), meat)| if h.shed { 0.0 } else { *gives as f64 * of(&h.gives) + live * *meat as f64 * (h.young as f64 * of(&h.killed) + (h.born - h.young) as f64 * of(&h.calf)) }).collect()
}

/// The kind that feeds most for an hour on a tract, of those that would live there and have a place: a tract keeps no more than a few kinds, and one that came to be the fourth was paid for
/// and stood nowhere.
fn best(f: &Fields, look: &Look, feeds: &[f64], i: usize) -> Option<Range> {
    let (lay, p) = (&f.lay, &f.lay.place[i]);
    lay.herds
        .iter()
        .enumerate()
        .filter(|(h, k)| feeds[*h] > 0.0 && !k.shed && crate::choose::suits(p, k) && f.lives[i].herds.iter().any(|b| b.kind == NONE || b.kind as usize == *h))
        .map(|(h, k)| {
            // On what grows by itself, and in winter on what is left of it.
            let year = p.grass as f64 * look.given(&GRASS_EATEN) * (1.0 - p.winter as f64 * (1.0 - look.given(&FOGGAGE)));
            Range { an_hour: feeds[h] / k.hours.max(1.0) as f64, kind: h as u16, heads_ha: year / (k.eats * k.grass).max(1e-3) as f64 }
        })
        .filter(|r| r.heads_ha > 0.0)
        .max_by(|a, b| a.an_hour.total_cmp(&b.an_hour).then(b.kind.cmp(&a.kind)))
}

/// A family with `hours` to spare looks for grass to live from. Tells how many of them the beasts take with which it begins, if it has
/// found some; with the others it goes and clears a field. A few heifers feed nobody for years: when the whole of its hours counted as
/// spoken for, those who had landed last summer sat among three thousand hectares of grass and had sown no bread.
pub(crate) fn take_up(f: &mut Fields, look: &Look, by: GroupId, town: TownId, hours: f32, over: &[Crossing], tray: &mut Tray) -> f32 {
    let Some(tf) = f.towns.get(town.index()) else { return 0.0 };
    let who = Party::Group(by);
    let (Some(farm), Some(purse)) = (tf.purse, look.books.purse_at(who, town)) else { return 0.0 };
    // Whoever comes with coin in his hand has a few heifers out of the largest herd of the country.
    let mut from = vec![(0.0f32, 0usize); f.lay.herds.len()];
    for i in (0..f.farms.len()).filter(|i| f.town_of[*i] == town.0) {
        for b in f.lives[i].herds.iter().filter(|b| b.kind != NONE) {
            let most = &mut from[b.kind as usize];
            if b.heads > most.0 { *most = (b.heads, i); }
        }
    }
    let coin = look.books.can_pay(purse).to_f64() * look.given(&STAKES_ON_BEASTS);
    // By the head: at the market one that is better bred counts for more than one.
    let costs = |h: usize| tf.price(f.lay.herds[h].good) * (tf.meat[h] as f64 * look.given(&HEIFERS_COST));
    let can: Vec<f64> = from.iter().enumerate().map(|(h, (heads, _))| {
        let price = costs(h);
        if price <= 0.0 { 0.0 } else { (*heads as f64 * SPARES).min(coin / price) }
    }).collect();
    if !can.iter().any(|n| *n >= FIRST_BEASTS) { return 0.0; }
    let feeds = feeds(look, &f.lay, tf);
    let near = look.given(&HEARD_OF_KM);
    let mut found: Option<(f64, usize, Range)> = None;
    for i in 0..f.farms.len() {
        let (farm, p, g) = (&f.farms[i], &f.lay.place[i], &f.ground[i]);
        // A wood is no pasture, and among fields there is no room.
        let trees: f32 = f.woods[i].ages.iter().sum();
        if farm.gone || p.water || crate::held::nobodys(f, i) < 40.0 || trees > 0.4 * g[WILD] || farmed(g) > 0.3 * farm.area_ha { continue; }
        if !(f.town_of[i] == town.0 || f.town_of[i] == NOWHERE) { continue; }
        let reach = crate::choose::reach(look, TractId(i as u32));
        let Some(km) = reach.near.filter(|n| n.0 == town).map(|_| reach.km).or((f.town_of[i] == town.0).then_some(farm.road.km)) else { continue };
        let Some(r) = best(f, look, &feeds, i).filter(|r| can[r.kind as usize] >= FIRST_BEASTS) else { continue };
        // It is some years before there are as many as the grass feeds.
        let an_hour = r.an_hour * look.given(&HERD_GROWS_FOR);
        if an_hour <= f.lay.food_hours[i] as f64 { continue; }
        // The way matters little to somebody whose goods walk. But a neighbour is worth something.
        let (km, sails) = match crate::over_sea::to(f, over, i) { Some((_, c)) => ((km - c.km).max(0.0), (c.leaves * c.can) as f64), None => (km, 1.0) };
        if sails <= 0.0 { continue; }
        let worth = an_hour * sails * maths::exp(-(km as f64) / (3.0 * near)) * look.chance.who(farm.key.and(by.0 as u64)).why("likes the look of it").between(0.7, 1.3);
        // However few places there are, one that is worth nothing is none.
        if worth > 0.0 && found.is_none_or(|b| worth > b.0) { found = Some((worth, i, r)); }
    }
    let Some((_, i, r)) = found else { return 0.0 };
    let h = r.kind as usize;
    let n = can[h].min(MOST_AT_FIRST);
    // Over the sea go those who have the fare.
    let sea = crate::over_sea::to(f, over, i).map(|c| c.1);
    let hours = hours * sea.map_or(1.0, |c| c.can);
    // As much land as his hours would ever mind the beasts of, or as there is.
    let ha = (hours as f64 / (r.heads_ha * f.lay.herds[h].hours as f64).max(1e-3)).min(crate::held::nobodys(f, i) as f64 * 0.8) as f32;
    if ha < 20.0 { return 0.0; }
    let price = costs(h);
    let ware = look.facts.ware(facts::Ware::Good(f.lay.goods[f.lay.herds[h].good as usize]));
    tray.book(who, TAG_PAY, BookAct::Pay { from: purse, to: farm, most: Coin::from_f64(price * n), why: Why::Bought(ware) });
    for b in f.lives[from[h].1].herds.iter_mut().filter(|b| b.kind == r.kind) { b.heads = (b.heads - n as f32).max(0.0); }

    // Those who go with the first beasts. The others pay their passage when they have a field over there ([`crate::held::claim`]).
    let minds = (n as f32 * f.lay.herds[h].hours).min(hours);
    if let Some(c) = sea { crate::over_sea::sail(look, c, by, town, minds as f64, tray); }
    crate::held::sells_here(f, look, i, town, tray);
    let (before, own) = (fields_of(&f.ground[i]), f.farms[i].own);
    let grazed = crate::takes::beasts_on(look, f, i, town, own);
    crate::ground::turn(f, look, i, WILD, PASTURE, ha, town, tray);
    let turned = fields_of(&f.ground[i]) - before;
    if turned <= 0.0 { return 0.0; }
    f.farms[i].own = (own * before + turned) / (before + turned);
    let live = &mut f.lives[i];
    if let Some(slot) = live.herds.iter().position(|b| b.kind == r.kind).or_else(|| live.herds.iter().position(|b| b.kind == NONE)) {
        let b = &mut live.herds[slot];
        b.kind = r.kind;
        b.heads += n as f32;
        b.want = b.want.max(r.heads_ha as f32 * turned * 0.5).max(b.heads);
    }
    // What he has paid for is his own. Of the herd that grazed there before he has nothing by coming to its grass.
    let his = n as f32 * crate::takes::a_head(look, &f.lay, town, &f.towns[town.index()], h);
    let shifts = crate::takes::beasts_on(look, f, i, town, f.farms[i].own) - grazed - his;
    let s = &mut f.towns[town.index()].small;
    s.ha += turned;
    s.turned += shifts;
    s.worth[0] += his + shifts;
    let row = Held { group: by, ha: turned, owned: turned, beasts: his, ricks: 0.0, stands: 0.0, care: 1.0, seed: 0.0, clears: 0.0, claims: 0.0, breaks: 0.0, brings: 0.0, gives: 0.0 };
    let waits = s.waits();
    s.comes_in(by, &row, waits);
    minds
}
/// So large a part of his herd a farmer parts with at once.
const SPARES: f64 = 0.2;
/// Nobody goes out with fewer than this, and nobody can mind more in his first year.
const FIRST_BEASTS: f64 = 2.0;
const MOST_AT_FIRST: f64 = 60.0;
