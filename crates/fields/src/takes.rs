//! What a household has on the land is its own (design page 14, "Ground of one's own").
//!
//! The beasts, the ricks and the standing corn of all the families of a town are fed, threshed and reaped in one sum ([`crate::held::Small`]), for that is quick and nothing is
//! lost by it. But each knows what of that sum is his ([`Held::beasts`], [`Held::ricks`], [`Held::stands`]), and more ground alone gives nobody more of it.
//!
//! * **Beasts** are bought. Once a week whoever has fewer than his grass and his right on the common would feed buys, as far as he has coin beyond his drawer and as they pay him
//!   for waiting; and whoever has more than that sells, or goes hungry and leads his cow to market. What one gives the other gets, purse to purse ([`market`]).
//! * **Corn** is his who sowed it. Whoever takes over a field finds another's corn on it and sows for the next harvest; whoever has given it up comes back once and reaps. (That
//!   was the custom of the country, the *way-going crop*.) The seed in the loft he pays for.
//! * **The great farm** is one more of them. Where a tract goes over to families its beasts are still those of the farm until somebody has paid for them, and what the farm takes
//!   back with a field it owes for ([`crate::held::Small::turned`]).
//! * **Ground** that stands full goes to nobody who cannot pay for what is on it ([`could_stock`]), and what is a family's own it lets when it can no longer work it, and
//!   does not give away. Ground that somebody breaks has nothing on it, and nobody is paid for it. So on new land, where there is no herd yet, the door stands open.
//!
//! It was one pot once, and each had a part of it by the hectares he held, which went by idle hours. Whoever had no work took a strip and had from the first week a part of the others'
//! herd and of their harvest; whoever left got nothing. In a country that had filled up all who were added called themselves farmers.
//!
//! Who comes and who leaves is for `people` to say (`people/farms.rs`): it reads here what a farm asks for and brings ([`board::ToFarm`]), and what somebody has
//! ([`board::HoldLine::worth`]).

use crate::Fields;
use crate::given::*;
use crate::held::{self, Held, Small};
use crate::lay::*;
use crate::plot::*;
use crate::tools::*;
use crate::town::*;
use base::*;
use board::{GroupLine, Look, Tray};
use books::{BookAct, Why};

/// Pounds that a measure of something goes for in the mean of some years: nobody values a cow by the price of one bad week.
pub(crate) fn goes_for(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, k: u16) -> f32 {
    let ware = look.facts.ware(facts::Ware::Good(lay.goods[k as usize]));
    crate::prices::line(look, town, ware).and_then(|l| l.slow.or(l.price)).map_or_else(|| tf.price(k), Price::to_f64) as f32
}

/// Pounds that one beast of a herd goes for: at the market it counts for as many of 1750 as it is better bred ([`TownFarm::meat`]).
pub(crate) fn a_head(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, herd: usize) -> f32 { goes_for(look, lay, town, tf, lay.herds[herd].good) * tf.meat[herd] }

/// What the families' beasts on a tract would go for, when they hold so large a part of its fields.
pub(crate) fn beasts_on(look: &Look, f: &Fields, i: usize, town: TownId, own: f32) -> f32 {
    f.towns.get(town.index()).map_or(0.0, |tf| herd_of(look, &f.lay, town, tf, &f.lives[i], held::part_of_beasts(own, &f.ground[i], held::on_common(look, tf))))
}

/// What so large a part of the herds of a tract would go for.
fn herd_of(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, live: &Live, part: f32) -> f32 {
    if part <= 0.0 { return 0.0; }
    live.herds.iter().filter(|h| h.kind != NONE && h.heads > 0.0).map(|h| h.heads * a_head(look, lay, town, tf, h.kind as usize)).sum::<f32>() * part
}

/// What the families' beasts on all the tracts of a town would go for, when they have so large a part of what grazes on a common.
pub(crate) fn beasts_with(look: &Look, rows: &crate::week::Rows, town: TownId, tf: &TownFarm, list: &[u32], on_common: f32) -> f32 {
    list.iter().map(|i| *i as usize).map(|i| herd_of(look, rows.lay, town, tf, &rows.lives[i], held::part_of_beasts(rows.farms[i].own, &rows.ground[i], on_common))).sum()
}

/// Once a week: what all that the families have in one sum would go for.
pub(crate) fn reckon(look: &Look, rows: &crate::week::Rows, town: TownId, tf: &TownFarm, list: &[u32], s: &mut Small) {
    let lay = rows.lay;
    let price = |k: u16| if k == NONE { 0.0 } else { goes_for(look, lay, town, tf, k) };
    let hour = if s.hour > 0.0 { s.hour } else { tf.wage } * (1.0 + look.given(&SMALL_HOURS) as f32);
    let beasts = s.heads.iter().enumerate().filter(|(_, n)| **n > 0.0).map(|(h, n)| n * a_head(look, lay, town, tf, h)).sum();
    // A rick is worth its corn less the flail.
    let mut ricks = 0.0;
    let mut loft = 0.0;
    for (c, crop) in lay.crops.iter().enumerate() {
        if s.ricks[c] > 0.0 { ricks += s.ricks[c] * (crop.gives.iter().map(|(k, n)| n * price(*k)).sum::<f32>() - crop.hours[THRESHING] / crop.yields.max(1e-6) * hour).max(0.0); }
        if s.seed[c] > 0.0 { loft += s.seed[c] * price(crop.seed.0); }
    }
    // Nobody knows in May what a field will bear. It is worth the seed that is in it and the work that has gone into it. Looked up once for each crop: there are thousands of fields.
    let sown: Vec<[f32; 2]> = lay.crops.iter().map(|c| { let seed = c.seed.1 * price(c.seed.0); [seed, seed + (c.hours[PLOUGHING] + c.hours[SOWING]) * hour] }).collect();
    let (mut fields, mut seeds) = (0.0f32, 0.0f32);
    for i in list.iter().map(|i| *i as usize) {
        let own = rows.farms[i].own;
        for slot in rows.slots[i][..FIELDS_KEPT].iter().filter(|x| !x.is_free()) {
            let [seed, work] = sown[slot.crop as usize];
            seeds += slot.ha * own * seed;
            if slot.stage != Stage::Bare { fields += slot.stands * slot.theirs * work; }
        }
    }
    s.worth = [beasts, ricks, fields, loft];
    s.seeds = if s.ha > 0.1 { seeds / s.ha } else { 0.0 };
    s.given *= 1.0 - 7.0 / DAYS as f32;
}

impl Small {
    /// Pounds of the beasts among them that are still the great farm's.
    pub fn of_the_farm(&self) -> f32 { self.turned.clamp(0.0, self.worth[0].max(0.0)) }
    /// Pounds for the beasts of a hectare, and for the seed that lies in the loft for it.
    pub fn stock_ha(&self) -> f32 { if self.ha > 0.1 { (self.worth[0] + self.worth[3]) / self.ha } else { 0.0 } }

    /// Pounds of beasts and of ricks that belong to those who have come with their land and whose names here are not known yet.
    pub fn waits(&self) -> [f32; 2] { self.comes.iter().fold([0.0; 2], |s, c| [s[0] + c.1.beasts, s[1] + c.1.ricks]) }

    /// Somebody has come here with his land, and what he has in pounds stands among the sums already ([`held::hand_over`]). Of what belongs to those who are here it is so large a
    /// part from now on. `waits` are the pounds of all others who have come and are not here yet.
    pub fn comes_in(&mut self, group: GroupId, row: &Held, waits: [f32; 2]) {
        let part = |pounds: f32, all: f32, waits: f32| if pounds > 0.0 { pounds / (all - waits).max(pounds) } else { 0.0 };
        let row = Held { beasts: part(row.beasts, self.worth[0] - self.of_the_farm(), waits[0]), ricks: part(row.ricks, self.worth[1], waits[1]), ..*row };
        for h in &mut self.held { (h.beasts, h.ricks) = (h.beasts * (1.0 - row.beasts), h.ricks * (1.0 - row.ricks)); }
        self.enters(group, &row);
    }

    /// All parts together are the whole. What somebody has left behind who has no heir here belongs to all who are left.
    pub fn evens(&mut self) {
        let (beasts, ricks): (f32, f32) = self.held.iter().fold((0.0, 0.0), |s, h| (s.0 + h.beasts, s.1 + h.ricks));
        let ha = self.held.iter().map(|h| h.ha).sum::<f32>().max(1e-6);
        for h in &mut self.held {
            h.beasts = if beasts > 1e-6 { h.beasts / beasts } else { h.ha / ha };
            h.ricks = if ricks > 1e-6 { h.ricks / ricks } else { h.ha / ha };
        }
    }

    /// So large a part of what lies in the ricks tonight has come from the fields today: it is theirs who sowed it, as far as they have looked after it.
    pub fn reaps(&mut self, part: f32) {
        let all: f32 = self.held.iter().map(|h| h.stands * h.care).sum();
        if part <= 0.0 || all <= 0.0 { return; }
        for h in &mut self.held { h.ricks += (h.stands * h.care / all - h.ricks) * part.min(1.0); }
    }
}

/// Those of a town who have something on its land, or a right to have it.
pub(crate) type Here<'a> = [(GroupId, &'a GroupLine)];

/// The part of the families' beasts that the grass of each would feed: with a holding goes a right to so many on the common, and the waste is open to all who live beside it, as
/// many as each has mouths.
pub(crate) fn room_for(look: &Look, town: TownId, s: &Small, here: &Here) -> Vec<f32> {
    let out = look.board.towns.get(town).map_or([1.0; board::LIVINGS.len()], |t| t.out);
    let heads = |g: &GroupLine| (g.women + g.men + g.children) as f32 * out[g.lives_on as usize];
    let live_out: f32 = here.iter().map(|(_, g)| heads(g)).sum();
    let waste = if live_out > 0.0 { s.common.max(0.0) * look.given(&WASTE) as f32 } else { 0.0 };
    let holds = s.held.iter().map(|h| h.ha).sum::<f32>().max(1e-6);
    here.iter()
        .map(|(id, g)| {
            let ha = s.held.binary_search_by_key(id, |h| h.group).map_or(0.0, |n| s.held[n].ha);
            waste * if heads(g) >= 1.0 { heads(g) / live_out.max(1.0) } else { 0.0 } + (1.0 - waste) * ha / holds
        })
        .collect()
}

/// Would somebody have more beasts at what they go for? When an hour with them brings so much more than he has for it otherwise that it pays him for waiting.
fn would_buy(tf: &TownFarm, lay: &Lay, s: &Small, g: &GroupLine) -> bool {
    if s.worth[0] <= 0.0 { return true; }
    let hours: f32 = lay.herds.iter().zip(&s.heads).map(|(h, n)| h.hours * n).sum();
    let hour = if g.hour > 0.0 { g.hour } else { tf.wage };
    ((s.work[4].0 - hour) * hours / s.worth[0]) as f64 > g.temper.patience()
}

/// Hectares that stand full of beasts and seed which each of them could pay for, out of what he has beyond his drawer. What he has more than his grass would feed he
/// brings along.
pub(crate) fn could_stock(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, s: &Small, here: &Here) -> Vec<f32> {
    let (each, ours) = (s.stock_ha(), (s.worth[0] - s.of_the_farm()).max(0.0));
    let room = room_for(look, town, s, here);
    here.iter()
        .zip(room)
        .map(|((id, g), room)| {
            if each <= 1e-4 { return f32::INFINITY; }
            let has = s.held.binary_search_by_key(id, |h| h.group).map_or(0.0, |n| s.held[n].beasts) * ours;
            let coin = if would_buy(tf, lay, s, g) { g.to_spare[0] } else { 0.0 };
            ((coin + has - room * s.worth[0]) / each).max(0.0)
        })
        .collect()
}

/// Who pays whom this week for what goes from one to the other.
#[derive(Default)]
pub(crate) struct Dues { pays: Vec<(Party, PurseId, f64)>, gets: Vec<(PurseId, f64)> }

impl Dues {
    /// Coin goes from purse to purse, and every pound that somebody pays another has.
    pub fn settle(self, out: &mut Tray) {
        let (paid, got): (f64, f64) = (self.pays.iter().map(|p| p.2).sum(), self.gets.iter().map(|g| g.1).sum());
        if paid <= 0.0 || got <= 0.0 { return; }
        let mut to = self.gets.into_iter().map(|g| (g.0, g.1 * paid / got));
        let mut next = to.next();
        for (who, from, mut coin) in self.pays {
            while coin > 1e-3 && let Some((purse, left)) = &mut next {
                let n = coin.min(*left);
                let most = Coin::from_f64(n);
                if *purse != from && most.is_some() { out.book(who, TAG_PAY, BookAct::Pay { from, to: *purse, most, why: Why::Moved }); }
                (coin, *left) = (coin - n, *left - n);
                if *left <= 1e-3 { next = to.next(); }
            }
        }
    }
}

/// Whoever takes over ground that was sown buys the seed that lies in the loft for it from those whose corn that is, as far as he has coin. `new` are the hectares, by
/// place in `here`.
pub(crate) fn buys_seed(look: &Look, town: TownId, s: &mut Small, here: &Here, new: &[f32], dues: &mut Dues) -> Vec<f64> {
    let mut spent = vec![0.0f64; here.len()];
    let each = if s.ha > 0.1 { (s.worth[3] / s.ha) as f64 } else { 0.0 };
    let lies = { let all: f32 = s.held.iter().map(|h| h.ha).sum(); if all > 0.0 { s.held.iter().map(|h| h.ha * h.seed).sum::<f32>() / all } else { 1.0 } };
    let mut all = 0.0;
    for (n, (id, g)) in here.iter().enumerate().filter(|(n, _)| new[*n] > 0.0) {
        let (wants, purse) = (each * new[n] as f64, look.books.purse_at(Party::Group(*id), town));
        let can = purse.map_or(0.0, |p| look.books.can_pay(p).to_f64().min(g.to_spare[0] as f64)).max(0.0);
        spent[n] = wants.min(can);
        let part = if wants > 0.0 { (spent[n] / wants) as f32 } else { 1.0 };
        let h = s.row(*id);
        // It is among his hectares already.
        h.seed = (h.seed * (h.ha - new[n]).max(0.0) + lies * part * new[n]) / h.ha.max(1e-6);
        if let Some(purse) = purse.filter(|_| spent[n] > 0.0) { dues.pays.push((Party::Group(*id), purse, spent[n])); }
        all += spent[n];
    }
    if all > 0.0 { dues.gets.extend(s.held.iter().filter_map(|h| Some((look.books.purse_at(Party::Group(h.group), town)?, all * h.ricks as f64)))); }
    spent
}

/// Beasts go from those who have more than they can feed, or nothing to eat, to those who have grass for more and the coin. `spent` is what each has laid out already this week.
pub(crate) fn market(look: &Look, lay: &Lay, town: TownId, tf: &TownFarm, s: &mut Small, here: &Here, spent: &[f64], dues: &mut Dues) {
    let worth = s.worth[0] as f64;
    if worth <= 1.0 { return; }
    let farms = s.of_the_farm() as f64;
    let ours = worth - farms;
    let room = room_for(look, town, s, here);
    let purse = |id: GroupId| look.books.purse_at(Party::Group(id), town);
    let mut has: Vec<f64> = here.iter().map(|(id, _)| s.held.binary_search_by_key(id, |h| h.group).map_or(0.0, |n| s.held[n].beasts as f64) * ours).collect();
    let mut buys = vec![0.0f64; here.len()];
    let mut sells = vec![0.0f64; here.len()];
    for (n, (id, g)) in here.iter().enumerate() {
        let lacks = room[n] as f64 * worth - has[n];
        // Whoever has eaten too little for a month parts with a beast, though he has grass for it.
        let hungry = if g.hungry_months > 1.0 { has[n] * look.given(&SOLD_IN_NEED) } else { 0.0 };
        if lacks > 0.0 && hungry <= 0.0 && would_buy(tf, lay, s, g) {
            buys[n] = purse(*id).map_or(0.0, |p| lacks.min(g.to_spare[0] as f64 - spent[n]).min(look.books.can_pay(p).to_f64() - spent[n])).max(0.0);
        } else if purse(*id).is_some() {
            sells[n] = (-lacks).max(hungry).max(0.0);
        }
    }
    let (want, there) = (buys.iter().sum::<f64>(), sells.iter().sum::<f64>() + farms);
    let goes = want.min(there);
    if goes > 0.0 {
        let (of_buyers, of_sellers) = (goes / want, goes / there);
        for (n, (id, _)) in here.iter().enumerate() {
            let Some(p) = purse(*id) else { continue };
            let (bought, sold) = (buys[n] * of_buyers, sells[n] * of_sellers);
            has[n] += bought - sold;
            if bought > 0.0 { dues.pays.push((Party::Group(*id), p, bought)); }
            if sold > 0.0 { dues.gets.push((p, sold)); }
        }
        if let Some(p) = tf.purse.filter(|_| farms > 0.0) { dues.gets.push((p, farms * of_sellers)); }
        s.turned -= (farms * of_sellers) as f32;
    }
    // What the farm has taken back with a field it pays for as it has the coin, like any other debt of its own (`owners::month`), to all, for it was a part of what each had.
    let owes = (-s.turned).max(0.0) as f64;
    if owes > 1.0 && let Some(p) = tf.purse {
        let pays = owes.min((look.books.can_pay(p).to_f64() - tf.outlay as f64 * look.given(&KEEP_WEEKS) * 0.7).max(0.0));
        if pays > 0.0 {
            dues.pays.push((Party::Farms(town), p, pays));
            dues.gets.extend(here.iter().enumerate().filter(|(n, _)| has[*n] > 0.0).filter_map(|(n, (id, _))| Some((purse(*id)?, pays * has[n] / ours.max(1.0)))));
            s.turned += pays as f32;
        }
    }
    let all: f64 = has.iter().sum::<f64>().max(1e-9);
    for ((id, _), has) in here.iter().zip(&has) {
        let part = (has / all) as f32;
        if part > 1e-6 || s.held.binary_search_by_key(id, |h| h.group).is_ok() { s.row(*id).beasts = part; }
    }
}

/// What all that somebody has on the land would go for.
pub(crate) fn worth(s: &Small, h: &Held, ground_ha: f64) -> f32 {
    let (stands, loft): (f32, f32) = s.held.iter().fold((0.0, 0.0), |a, h| (a.0 + h.stands, a.1 + h.ha * h.seed));
    let part = |mine: f32, all: f32| if all > 1e-6 { mine / all } else { 0.0 };
    (s.worth[0] - s.of_the_farm()) * h.beasts + s.worth[1] * h.ricks + s.worth[2] * part(h.stands, stands) + s.worth[3] * part(h.ha * h.seed, loft) + (h.owned as f64 * ground_ha) as f32
}

/// What a town tells whoever thinks of beginning on a farm there.
pub(crate) fn to_farm(tf: &TownFarm) -> board::ToFarm {
    let s = &tf.small;
    if !tf.alive || s.ha <= 0.1 { return board::ToFarm::default(); }
    let holds: f32 = s.held.iter().map(|h| h.ha).sum::<f32>().max(0.1);
    // Of those who asked within the year some have it and some are asking still.
    let still = (s.wish - s.open[0]).max(0.0);
    board::ToFarm {
        stock: s.worth[0] / s.ha + s.seeds,
        brings: ByYear::of(s.held.iter().map(|h| h.brings).sum::<f32>() / holds),
        rent: ByYear::of(crate::owners::leaves_m2(tf) * 10_000.0).kept(),
        // As many as they have given it for that. Few come to all that it asks for.
        hours: ByYear::of(s.a_hectare * s.held.iter().map(|h| h.ha * h.care).sum::<f32>() / holds),
        place: if s.given > 0.0 { s.given / (s.given + still) } else { 0.0 },
    }
}
