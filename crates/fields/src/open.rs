//! The old country on its first day (design page 15).
//!
//! `towns` says where the towns stand and how many people live in them and round them.
//! Ground lies under the plough as far as corn leaves more there than grass, at the prices
//! that stand on the board: far into good land near a town, hardly at all in poor land a day
//! away. Meadows lie where it is damp, commons and pastures on what is left, and woods where
//! nothing else would grow. Then every farmer thinks about what to sow and what to keep, as on any later
//! evening ([`choose::think`]). This file has no opinion of its own about farming.
//!
//! What those prices have to be is asked before anything is opened ([`Country`]). A country
//! that has fed itself for centuries has long found out what each thing must fetch for enough of it
//! to be grown. The plan once told every farm how many hectares of what the country wanted. At the same prices
//! the farmers would have sown a quarter of the groundnuts, six times the barley and a third of all in clover, and did so within the year: so the second
//! harvest was that of another country, and in some of them people starved for it.

use crate::Fields;
use crate::choose;
use crate::given::*;
use crate::ground;
use crate::plot::*;
use crate::prices;
use crate::lay::{CropLay, Dresses, DressingLay, HerdLay, Lay, Lends, YardLay};
use crate::soil::{self, SoilRules};
use crate::tools::{self, CARTING, JOBS, PLOUGHING, THRESHING};
use crate::town::*;
use crate::winter;
use base::*;
use board::{LandYear, LiesYear, Look, OldField, Opening, Takes, TownYear, Tray, WorkPlace};
use books::BookAct;
use rayon::prelude::*;

pub(crate) fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Fields {
    for t in 0..opening.towns.len() {
        let id = TownId(t as u32);
        tray.book(Party::Farms(id), TAG_OPEN, BookAct::Open { owner: Party::Farms(id), town: id });
    }
    let mut c = Country::draw(look, opening);
    let mut wanted = vec![0.0; look.facts.goods.len()];
    for (g, n) in opening.year.iter().flat_map(|y| &y.land) { wanted[g.index()] += n.0; }
    // Without a plan nobody has found out yet what the old fields hold.
    if opening.holds.is_empty() && !c.new_land { for _ in 0..SOILS_ASKED { c.asked(look, 1, &wanted, |_, _| ()); } }
    c.look_round(look);
    let new_land = c.new_land;
    let lies = if new_land { c.lies(look, 1, 0) } else { c.tracts.iter().map(|i| (*i, c.laid[*i].lies())).collect() };
    let mouths = std::mem::take(&mut c.mouths);
    let mut f = c.f;
    for (i, shares) in &lies { if new_land { breaks(&mut f, look, *i, *shares, tray); } else { settle(&mut f, look, *i, *shares, tray); } }
    for (i, _) in &lies { crate::digs::as_ploughed(&mut f, look, *i); }

    // Everybody thinks, for what to sow and keep and not for changing the ground.
    let farmed_tracts: Vec<usize> = (0..f.farms.len()).filter(|i| farmed(&f.ground[*i]) > 0.0).collect();
    bread_to_find(&mut f, look, &farmed_tracts, 1.0, &mouths);
    let mut thoughts: Vec<choose::Verdict> = {
        let f = &f;
        let none = |i: usize| choose::Verdict { tract: i, town: f.town_of[i] as usize, plan: [(NONE, 0.0); FIELDS_KEPT], herds: [(NONE, 0.0); BEASTS_KEPT], ..Default::default() };
        farmed_tracts.par_iter().map(|i| choose::think(f, look, *i).unwrap_or_else(|| none(*i))).collect()
    };
    sheds(&f, look, &mut thoughts, &wanted, 1.0);
    if new_land { for v in &mut thoughts { (v.would, v.own, v.plan) = (1.0, 1.0, crate::held::eats_first(&f, v.tract)); } }
    for v in thoughts { plant(&mut f, look, v.tract, v); }
    // Let for what has been paid for it, and not for what each farmer thinks he could make of it. In 1900 that was
    // twelve times all that anybody earned, and the farms opened with seven million pounds to pay it.
    for (farm, t) in f.farms.iter_mut().zip(&f.town_of) {
        let pays = opening.year.get(*t as usize).map_or(1.0, |y| y.pays_rent) as f32;
        farm.rent *= pays;
        farm.parts.iter_mut().for_each(|p| *p *= pays);
    }
    f.laid = Some(0);
    for t in 0..f.towns.len() {
        store_up(&mut f, look, t, &opening.towns[t], opening.year.get(t), new_land);
        if !new_land { knows_its_town(&f.lay, &mut f.towns[t], TownId(t as u32), &opening.year); }
    }
    f
}

/// The old country before anybody has ploughed it: for asking whether what its farmers would
/// grow at the prices on the board feeds its people. Nothing of it is kept.
pub struct Country {
    f: Fields,
    /// The tracts that belong to a town.
    tracts: Vec<usize>,
    /// Where the towns stand, and hours of common work to cart a tonne a kilometre as the crow flies.
    stand: Vec<Spot>,
    cart: f64,
    /// Nobody has farmed here before, and every field is in the hands of the family that broke it.
    new_land: bool,
    /// People in the villages of each town, who live from the land, and all people of the country.
    mouths: Vec<f64>,
    people: f64,
    /// Hectares that all of them have broken there since they landed ([`Country::broken`]), and how many times what that bears they would eat.
    broken: f64,
    lacks: f64,
    /// By town: what there was to do on its land when it was last asked. By that it is known which machines pay there.
    work: Vec<LiesYear>,
    /// How often some of them have been asked: the next time it is the turn of others.
    asked: usize,
    /// By tract: how it lay when it was last asked.
    laid: Vec<Laid>,
}

/// How a tract lay when it was last asked: which parts of it had which use ([`choose::USES`]), and how far and which way it had gone then ([`Laid::goes`]).
#[derive(Clone, Copy, Debug)]
struct Laid { parts: [f64; 5], step: f64, went: [f64; 5] }

/// A tract goes half as far each time that it went too far, and a little farther again when it did not go far enough.
const TOO_FAR: f64 = 0.5;
const NOT_YET: f64 = 1.2;

impl Laid {
    fn of(parts: [f64; 5]) -> Laid { Laid { parts, step: 1.0, went: [0.0; 5] } }
    fn lies(&self) -> Lies { std::array::from_fn(|u| (choose::USES[u], self.parts[u])) }
    /// Goes towards how its farmer would have it by what its fields hold now. The more of it is ploughed the thinner the dung lies on it, so ground that rests looks rich, and
    /// what is ploughed for that is poor a few harvests later. By whole steps three tracts in four were ploughed up whenever they had rested and let go again when they
    /// were asked next, so in every round the country was sown on rested ground, most of it with four times the nitrogen that such fields hold: the plan reaped more
    /// than twice what they bear year after year, and corn stood at a third to a seventh of what it has to fetch for that.
    fn goes(&mut self, would: Lies) -> Lies {
        let by: [f64; 5] = std::array::from_fn(|u| would[u].1 - self.parts[u]);
        let back = by.iter().zip(&self.went).map(|(a, b)| a * b).sum::<f64>() < 0.0;
        (self.step, self.went) = ((self.step * if back { TOO_FAR } else { NOT_YET }).min(1.0), by);
        for (part, by) in self.parts.iter_mut().zip(by) { *part += by * self.step; }
        self.lies()
    }
}

/// One tract in so many is asked in a round, the others in the rounds after it, and every one where a few thousand have only just landed.
pub const ASKED: usize = 5;
/// How often every farmer is asked before a country without a plan opens, until what he sows and keeps and
/// what his ground holds agree.
const SOILS_ASKED: usize = 5;

impl Country {
    /// Whose land everything is, and how far it lies from its market.
    pub fn draw(look: &Look, opening: &Opening) -> Country {
        let new_land = opening.beginning.start == board::Start::NewLand;
        let mut f = Fields::default();
        f.wake(look);
        let cart = f.lay.cart_hours * look.given(&cost::given::FIRST_WAGE);
        let mut tracts = Vec::new();
        for (t, first) in opening.towns.iter().enumerate() {
            let key = look.board.towns.get(TownId(t as u32)).map_or_else(|| key_of(&first.name), |l| l.key);
            let mut tf = TownFarm::new(key, &f.lay);
            tf.let_share = if new_land { 0.0 } else { look.given(&LET_SHARE) as f32 };
            // What the villages eat and burn of theirs never goes to town.
            tf.villagers = (first.country_people as f64 / (first.people + first.country_people).max(1) as f64) as f32;
            tf.winters.lent = opening.year.get(t).map_or(0.0, |y| y.lies.lent) as f32;
            f.towns.push(tf);
            for i in first.tracts.iter().map(|t| t.index()) {
                if i >= f.farms.len() || f.farms[i].gone || f.lay.place[i].water { continue; }
                let km = f.lay.place[i].at.far(first.at) / 1000.0 * look.given(&CROW_BENDS);
                f.town_of[i] = t as u32;
                f.farms[i].took = crate::taking::at_first(look, &f.lay, f.farms[i].key, TownId(t as u32));
                f.farms[i].road = Road { tonne: (km * cart) as f32, km: km as f32 };
                // The plan and the first day have to see the same grass, or there is hay for more beasts than it feeds.
                f.lives[i].turf = OLD_TURF;
                tracts.push(i);
            }
        }
        let cart = f.lay.cart_hours * look.given(&CROW_BENDS);
        // What has long been dug is there for whoever asks what the land bears. It goes by the soil as it lies, before
        // anybody says what the fields hold: the plan and the first day set out from other fields, and have to
        // find the same ditches.
        if !new_land { crate::digs::of_old(&mut f, look, &tracts); }
        // Where the search for what old fields hold sets out: from what the plan has found, if there is one. Nobody has taken anything out of new ground yet.
        let mut laid = vec![Laid::of([0.0; 5]); f.farms.len()];
        if !new_land {
            let worn = look.given(&OLD_FIELDS) as f32;
            for i in &tracts { f.soils[*i].food.iter_mut().for_each(|x| *x *= worn); }
            for (t, old) in &opening.holds {
                let i = t.index();
                if i >= f.farms.len() { continue; }
                laid[i] = Laid::of(old.lies);
                (f.soils[i].food, f.soils[i].mould, f.soils[i].sweet, f.farms[i].own) = (old.food, old.mould, old.sweet, old.own);
            }
        }
        Country { stand: opening.towns.iter().map(|t| t.at).collect(), f, tracts, cart, new_land, mouths: opening.towns.iter().map(|t| t.country_people as f64).collect(), people: opening.towns.iter().map(|t| (t.people + t.country_people) as f64).sum(), broken: 0.0, lacks: 1.0, work: opening.year.iter().map(|y| y.lies).collect(), asked: 0, laid }
    }

    /// One farmer in so many is asked.
    fn every(&self) -> usize { if self.new_land { 1 } else { ASKED } }

    /// How each tract has come to lie and what its ground holds ([`Opening::holds`]).
    pub fn holds(&self) -> Vec<(TractId, OldField)> {
        let mut out: Vec<(TractId, OldField)> = self.tracts.iter().map(|i| { let s = &self.f.soils[*i]; (TractId(*i as u32), OldField { lies: self.laid[*i].parts, food: s.food, mould: s.mould, sweet: s.sweet, own: self.f.farms[*i].own }) }).collect();
        out.sort_unstable_by_key(|h| h.0);
        out
    }

    /// Every town's farms read the board.
    fn look_round(&mut self, look: &Look) {
        let wage = look.given(&cost::given::FIRST_WAGE) as f32;
        let mut winters = vec![(0.0f32, 0.0f32); self.f.towns.len()];
        for i in &self.tracts { let w = &mut winters[self.f.town_of[*i] as usize]; *w = (w.0 + self.f.lay.place[*i].winter, w.1 + 1.0); }
        let winters: Vec<f32> = winters.into_iter().map(|w| w.0 / w.1.max(1.0)).collect();
        for t in 0..self.f.towns.len() {
            let mut tf = std::mem::take(&mut self.f.towns[t]);
            guess(look, &self.f, TownId(t as u32), &mut tf, wage, winters[t], self.work.get(t));
            self.f.towns[t] = tf;
        }
    }

    /// How every so-manieth tract from one on lies at the prices on the board ([`choose::lies`]).
    fn lies(&self, look: &Look, every: usize, from: usize) -> Vec<(usize, Lies)> {
        if self.new_land { return self.broken(look, every); }
        let f = &self.f;
        self.tracts.par_iter().skip(from).step_by(every).map(|i| (*i, choose::lies(f, look, *i))).collect()
    }

    /// How the ground lies of people who landed there in the summer. Each family has broken what it could and what it needs, on the
    /// ground that feeds it best near the landing, by the weighing of whoever looks for free ground on any other day
    /// ([`crate::held::draws`]); with grass beside it for a cow, as on any claim, of which so much is mown as the winter is long. There is
    /// no common and no orchard: trees that somebody planted in the autumn bear in some years.
    fn broken(&self, look: &Look, every: usize) -> Vec<(usize, Lies)> {
        let f = &self.f;
        let of = |i: &usize| (crate::held::draws(look, f, *i, f.farms[*i].road.km) as f64, f.ground[*i][WILD] as f64, 1.0 - crate::held::grass_of_a_claim(&f.lay, *i) as f64);
        let list: Vec<(f64, f64, f64)> = self.tracts.iter().map(of).collect();
        // The better a place the more of it is taken, and never all.
        let share = |draw: f64, at: f64| (draw * draw * at).min(crate::held::OF_A_TRACT as f64);
        let all = |at: f64| list.iter().map(|(draw, ha, plough)| share(*draw, at) * ha * plough).sum::<f64>();
        let wants = self.wants_broken(look);
        let (mut lo, mut hi) = (-40.0, 40.0);
        for _ in 0..50 { let middle = 0.5 * (lo + hi); if all(maths::exp(middle)) < wants { lo = middle } else { hi = middle } }
        let at = maths::exp(hi);
        self.tracts.iter().zip(&list).step_by(every).map(|(i, (draw, _, plough))| {
            let (takes, winter) = (share(*draw, at), f.lay.place[*i].winter as f64);
            let grass = takes * (1.0 - plough);
            (*i, [(PLOUGH, takes * plough), (MEADOW, grass * winter), (PASTURE, grass * (1.0 - winter)), (ORCHARD, 0.0), (PLANTED, 0.0)])
        }).collect()
    }

    /// Hectares under the plough that they have by the first day: what feeds them all, as far as they had the hands to break it.
    fn wants_broken(&self, look: &Look) -> f64 {
        let f = &self.f;
        // What two people can break in a winter where trees stand, and so many times as much where there are none.
        let (mut hours, mut ha) = (0.0, 0.0);
        for i in &self.tracts {
            let draw = crate::held::draws(look, f, *i, f.farms[*i].road.km) as f64;
            let n = draw * draw * f.ground[*i][WILD] as f64;
            (hours, ha) = (hours + n * crate::held::clears(look, crate::held::thick(f, *i))[0] as f64, ha + n);
        }
        let in_a_wood = crate::held::clears(look, 1.0)[0] as f64;
        let could = self.people / look.given(&A_HOUSEHOLD) * look.given(&A_CLAIM_HA) * in_a_wood / (hours / ha.max(1e-9)).max(1.0);
        let feeds: f64 = self.tracts.iter().filter_map(|i| crate::held::best_food(&f.lay, *i).first().map(|(_, c)| f.lay.feeds[*c as usize] as f64)).fold(0.0, f64::max);
        let first = self.people * look.given(&cost::EATS) / feeds.max(0.1) / crate::held::FED_FROM as f64;
        (if self.broken > 0.0 { self.broken } else { first }).min(could)
    }

    /// By good: does any farm of this country bear it, in this climate and on this ground? On new land nothing that stands for
    /// years before it bears.
    pub fn bears(&mut self, look: &Look) -> Vec<bool> {
        self.look_round(look);
        let (f, lay) = (&self.f, &self.f.lay);
        let rules = SoilRules::of(look.givens);
        let mut out = vec![false; look.facts.goods.len()];
        let some: Vec<usize> = self.tracts.iter().copied().step_by(ASKED).collect();
        for (c, crop) in lay.crops.iter().enumerate() {
            // Under a third of what it bears where it is at home nobody sows it.
            let here = |i: &usize| !(self.new_land && crop.waits > 0.0) && f.towns[f.town_of[*i] as usize].crops[c] && soil::bears(&rules, lay, *i, [0.0; 3], &f.soils[*i], c, f.towns[f.town_of[*i] as usize].yields[c] as f64).tonnes > look.given(&HARDLY_BEARS) * crop.yields as f64;
            if some.par_iter().any(here) { for g in &crop.gives { out[lay.goods[g.0 as usize].index()] = true; } }
        }
        for (h, herd) in lay.herds.iter().enumerate() {
            let here = |i: &usize| f.towns[f.town_of[*i] as usize].herds[h] && choose::suits(&lay.place[*i], herd);
            if some.par_iter().any(here) {
                for g in herd.gives.iter().chain(&herd.killed).chain(&herd.calf) { out[lay.goods[g.0 as usize].index()] = true; }
                out[lay.goods[herd.good as usize].index()] = true;
            }
        }
        out
    }

    /// The goods of the land. Of each there is as much as farmers grow and keep at what it fetches, so it is as dear as makes that enough: the more it
    /// fetches the more ground goes to it ([`choose::think`]). Not among them are beasts that are killed on the farm: they cost what they are
    /// killed for ([`Country::killed_for`]); nor wood, most of which nobody has grown.
    ///
    /// What is sown once had a price of its own making: what a hectare is let for and the work on it. By that a groundnut cost no more where
    /// it is too cold for it on nine fields in ten than where it grows everywhere. A cool country wanted 45,000 tonnes of it and could have 13,000, and
    /// clover stood at a price at which every farmer would have sown it and nobody was to.
    pub fn by_the_ground(&self, look: &Look) -> Vec<GoodId> {
        let lay = &self.f.lay;
        let killed = |k: u16| !draws(look.facts, lay.goods[k as usize]) && lay.herds.iter().any(|h| h.good == k && !h.killed.is_empty());
        let comes = lay.crops.iter().flat_map(|c| &c.gives).chain(lay.herds.iter().flat_map(|h| h.gives.iter().chain(&h.killed).chain(&h.calf))).map(|g| g.0).chain(lay.herds.iter().map(|h| h.good));
        let wood = [lay.ids.timber, lay.ids.firewood];
        let mut out: Vec<GoodId> = comes.filter(|k| !killed(*k) && !wood.contains(&Some(*k))).map(|k| lay.goods[k as usize]).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// What a grown beast of each kind is worth to whoever kills it, when a measure of everything is worth so much
    /// and an hour of work `hour`. For less nobody parts with one, whatever it cost to bring it up: a cow whose
    /// meat and hide came to five times her price emptied the looms into the shambles.
    pub fn killed_for(&self, look: &Look, worth: &dyn Fn(GoodId) -> f64, hour: f64) -> Vec<(GoodId, f64)> {
        let lay = &self.f.lay;
        let mut out: Vec<(GoodId, f64)> = Vec::new();
        for h in lay.herds.iter().filter(|h| !h.killed.is_empty()) {
            let all: f64 = h.killed.iter().map(|(k, n)| *n as f64 * worth(lay.goods[*k as usize])).sum::<f64>() - h.weight as f64 * look.given(&KILL_HOURS) * hour;
            let good = lay.goods[h.good as usize];
            match out.iter_mut().find(|o| o.0 == good) { Some(o) => o.1 = o.1.max(all), None => out.push((good, all)) }
        }
        out.retain(|o| o.1 > 0.0);
        out
    }

    /// The goods of which the water has only so many, and how many a year in the whole country.
    pub fn caught(&self, look: &Look) -> Vec<(GoodId, f64)> {
        let lay = &self.f.lay;
        let all: f64 = self.catch(look).iter().sum();
        let mut out: Vec<(GoodId, f64)> = lay.yards.iter().filter(|y| y.lends == Lends::Fish).map(|y| (lay.goods[y.gives[0].0 as usize], all)).collect();
        out.sort_unstable_by_key(|g| g.0);
        out.dedup_by_key(|g| g.0);
        out
    }

    /// Tonnes a year that the boats of each town can land for ever: what grows again in the waters they
    /// reach where these are fished down to half, shared with the other towns that fish there.
    fn catch(&self, look: &Look) -> Vec<f64> {
        let (f, near) = (&self.f, look.given(&BOATS_KM) * 1000.0);
        let grows = look.given(&FISH_GROWS) / 4.0;
        let mut out = vec![0.0; self.stand.len()];
        for w in &f.lay.waters {
            let p = &f.lay.place[*w as usize];
            let there: Vec<usize> = (0..self.stand.len()).filter(|t| p.at.far(self.stand[*t]) < near).collect();
            for t in &there { out[*t] += p.fish as f64 * grows / there.len() as f64; }
        }
        for (t, p) in f.town_of.iter().zip(&f.lay.place).filter(|(t, p)| **t != NOWHERE && !p.water && p.fish > 0.0) { out[*t as usize] += p.fish as f64 * grows; }
        out
    }

    /// By how many hours a tonne of corn should be dearer in each town than in the middle of them all, when it has been so much dearer there
    /// (`now`) and cost `each` hours in the middle, and so many million kilocalories were `grown` there, and so many are eaten (`eats`).
    ///
    /// Where the land round about does not feed the people corn gets dearer, until worse fields
    /// are sown too, but never dearer than what it costs next door and the way from there. Every
    /// town feels what the others lack and have to spare, and the less the more of its price the
    /// way eats up. So corn is cheap in the good land and dear at the edge, as it was before there
    /// were railways, and the edge begins as a buyer whom somebody has reckoned with.
    ///
    /// `pace` says how far to go at once: at 1 not much more than a third more or less. What the whole country lacks or has too much of all feel alike,
    /// and that makes nothing dearer in one town than in another.
    pub fn dearer(&self, now: &[f64], each: f64, grown: &[f64], eats: &[f64], pace: f64) -> Vec<f64> {
        const MOST: f64 = 1.2;
        // Corn is sent as far as the way takes a tenth of its price, and little of it farther.
        const SENT: f64 = 0.1;
        let towns = now.len();
        let worth: Vec<f64> = now.iter().map(|n| (each + n).max(0.1 * each)).collect();
        let way = |a: usize, b: usize| self.stand[a].far(self.stand[b]) / 1000.0 * self.cart;
        let whole = eats.iter().sum::<f64>() / grown.iter().sum::<f64>().max(1e-9);
        let mut next: Vec<f64> = (0..towns)
            .map(|t| {
                let (mut wants, mut grows) = (0.0, 0.0);
                for u in 0..towns {
                    let feels = maths::exp(-way(u, t) / (SENT * worth[t]).max(1e-9));
                    wants += feels * eats[u];
                    grows += feels * grown[u];
                }
                worth[t] * maths::pow((wants / grows.max(1e-9) / whole).clamp(1.0 / MOST, MOST), pace)
            })
            .collect();
        for _ in 0..3 {
            for t in 0..towns {
                let there = (0..towns).filter(|u| *u != t).map(|u| next[u] + way(u, t)).fold(f64::INFINITY, f64::min);
                next[t] = next[t].min(there);
            }
        }
        let middle = next.iter().sum::<f64>() / towns.max(1) as f64;
        next.into_iter().map(|n| n - middle).collect()
    }

    /// What the land of each town gives in a usual year at the prices on the board, the hours it
    /// takes when the teams have done their part, what those eat and wear out, and its rent.
    /// The farms grow and keep what each of their farmers would by himself, at these prices ([`choose::think`]). What is `wanted` in the whole
    /// country, measures of each good, says only how many pigs and hens there is a market for ([`sheds`]). One farmer in some answers for the others, and in the next round it is the turn of
    /// others; or `all` of them are asked.
    pub fn year(&mut self, look: &Look, wanted: &[f64], all: bool) -> Vec<LandYear> {
        let every = if all { 1 } else { self.every() };
        let rules = SoilRules::of(look.givens);
        let again = look.given(&SAME_AGAIN);
        let farmhand = self.f.lay.ids.farmhand;
        let kill = look.given(&KILL_HOURS);
        let straw = look.facts.good("straw");
        let (sow_days, opens) = (look.given(&SOW_DAYS) as i32, (look.given(&OPENS_AHEAD) as i32 / 30).max(1));
        let draws: Vec<bool> = self.f.lay.goods.iter().map(|g| draws(look.facts, *g)).collect();
        let ha_of = |g: &Ground| crate::held::fields_of(g) as f64;
        let trough = cost::feed(look.facts, look.givens);
        // By town and month: the part of all hoeing for which there is a hand.
        let hoed: Vec<[f64; 12]> = (0..self.stand.len()).map(|t| self.work.get(t).filter(|_| !self.new_land).map_or([1.0; 12], hoes)).collect();
        // What beasts find outside in the months without growth ([`winter::wants`]).
        let outside = 1.0 - look.given(&FOGGAGE);
        // By town: goods in the order of the land's, hours of hands, goods of any kind that are
        // used up, and rent.
        // And the hay that its own beasts eat.
        // Last of all hectares of fields, and those in the hands of families.
        type One = (usize, Vec<f64>, f64, Vec<(GoodId, f64)>, f64, f64, [f64; 2], LiesYear);
        let each: Vec<One> = self.asked(look, every, wanted, |f, v| {
            let (i, lay) = (v.tract, &f.lay);
            let (g, level) = (&f.ground[i], lay.place[i].level);
            let tf = &f.towns[v.town];
            let price = |g: GoodId| lay.good(g).map(|k| tf.price(k));
            let works = f.farms[i].works(tilled(g));
            let mut gives = vec![0.0f64; lay.goods.len()];
            let mut jobs = [0.0f64; JOBS];
            // When each of them is to be done.
            let mut when = [[0.0f64; 12]; JOBS];
            let mut hoeing = [0.0f64; 12];
            let month = |day: i32| (day.rem_euclid(DAYS) * 12 / DAYS) as usize;
            let mut lies = LiesYear { plough: g[PLOUGH] as f64, sown: v.plan.iter().filter(|p| p.0 != NONE).map(|p| (p.1 * g[PLOUGH]) as f64).sum(), meadow: g[MEADOW] as f64, grass: (g[PASTURE] + g[COMMON]) as f64, trees: (g[ORCHARD] + g[PLANTED]) as f64, ..LiesYear::default() };
            // A family with a few strips takes longer over each of them.
            let longer = 1.0 + v.would as f64 * look.given(&SMALL_HOURS);
            let sown = v.plan.iter().filter(|p| p.0 != NONE).map(|(c, share)| (*c, (share * g[PLOUGH]) as f64, 1.0 - again * *share as f64));
            let grass = v.hay.map(|c| (c, g[MEADOW] as f64, 1.0));
            let trees = v.trees.map(|c| (c, g[ORCHARD] as f64, 1.0));
            let coppice = v.coppice.map(|c| (c, g[PLANTED] as f64, 1.0));
            for (c, ha, less) in sown.chain(grass).chain(trees).chain(coppice) {
                let crop = &lay.crops[c as usize];
                let (_, [sow, reap]) = lay.crop_at(i, c as usize);
                let (sow, reap, grows) = (sow as i32, reap as i32, (days_between(sow, reap) / 30).max(1));
                let (care, tended) = tended(&rules, crop, [sow, reap], &hoed[v.town]);
                let tonnes = soil::bears(&rules, lay, i, works, &f.soils[i], c as usize, tf.yields[c as usize] as f64).tonnes * less * tended * ha;
                for (k, n) in crop.leaves(tonnes, ha) { gives[k as usize] += n; }
                // A heavy crop takes longer to bring in than a thin one, and to thresh, as in the weeks of life.
                let full = if ha > 0.0 { tonnes / ha / (crop.yields as f64).max(1e-6) } else { 0.0 };
                for job in 0..JOBS {
                    let heavy = match job { THRESHING => full, tools::REAPING | tools::LIFTING | tools::PICKING | tools::HAYING => 0.4 + 0.6 * full, _ => 1.0 };
                    let hours = crop.hours[job] as f64 * ha * heavy * longer;
                    jobs[job] += if job == tools::WEEDING { hours * care } else { hours };
                    match job {
                        // Ground is opened in the months before its sowing, as in the weeks of the year.
                        PLOUGHING => (0..opens).for_each(|m| when[job][month(sow - sow_days / 2 - m * 30)] += hours / opens as f64),
                        tools::SOWING => when[job][month(sow)] += hours,
                        THRESHING => (0..4).for_each(|m| when[job][month(reap + 15 + m * 30)] += hours / 4.0),
                        tools::WEEDING => (0..grows).map(|m| month(sow + m * 30)).for_each(|m| {
                            hoeing[m] += hours / grows as f64;
                            when[job][m] += hours / grows as f64 * hoed[v.town][m];
                        }),
                        tools::WATERING => (0..grows).for_each(|m| when[job][month(sow + m * 30)] += hours / grows as f64),
                        _ => when[job][month(reap)] += hours,
                    }
                }
            }
            // Marl for the sour fields.
            jobs[tools::OTHER] += v.marl_hours as f64;
            // And what rests is ploughed against its weeds while they grow.
            let stirs = look.given(&FALLOW_HOURS) * longer * g[PLOUGH] as f64 * (1.0 - v.plan.iter().filter(|p| p.0 != NONE).map(|p| p.1 as f64).sum::<f64>()).max(0.0);
            jobs[PLOUGHING] += stirs;
            let warm: Vec<usize> = (0..12).filter(|m| lay.warmth[i][*m] >= crate::grow::STIRS_C).collect();
            for m in &warm { when[PLOUGHING][*m] += stirs / warm.len() as f64; }
            // Corn for the beasts, of whatever costs least here, and hay for the winter.
            let (mut corn, mut at_the_door, mut hay) = (0.0f64, 0.0f64, 0.0f64);
            for (h, heads) in v.herds.iter().filter(|h| h.0 != NONE) {
                let herd = &lay.herds[*h as usize];
                jobs[tools::BEASTS] += (herd.hours * heads) as f64;
                // On grass alone it gives less, and so it is kept where its corn costs more than that ([`crate::feed`]).
                let fed = if herd.shed { 1.0 } else { tf.feeds[*h as usize] };
                let thin = maths::lerp(crate::feed::GIVES_THIN, 1.0, (herd.grass + fed * (1.0 - herd.grass)) as f64);
                for (k, n) in one_gives(look, lay, tf, *h as usize, draws[herd.good as usize], thin) { gives[k] += *heads as f64 * n; }
                if !draws[herd.good as usize] && !herd.killed.is_empty() { jobs[tools::OTHER] += *heads as f64 * young(look, tf, herd, *h as usize)[0] * herd.weight as f64 * kill; }
                *if herd.shed { &mut at_the_door } else { &mut corn } += (heads * herd.eats * (1.0 - herd.grass) * fed) as f64;
                hay += (heads * herd.eats * herd.grass * lay.place[i].winter) as f64 * outside;
            }
            let (mut hands, mut used) = (0.0, Vec::new());
            // In winter they stand in the straw and eat of it, and hay with it.
            let mut eaten = 0.0;
            if let Some(k) = lay.ids.hay {
                // What his own meadows lack he has of a neighbour.
                let wants = hay * (1.0 - look.given(&STRAW_FED));
                eaten = wants.min(gives[k as usize]);
                gives[k as usize] -= eaten;
                if wants > eaten { used.push((lay.goods[k as usize], wants - eaten)); }
                if let Some(s) = straw {
                    let feeds = lay.rough.iter().find(|f| lay.goods[f.0 as usize] == s).map_or(1.0, |f| f.1 as f64);
                    used.push((s, hay * look.given(&STRAW_FED) / feeds));
                }
            }
            // Corn for the beasts, most of what costs least here. Pigs and hens first eat what falls off the farm ([`crate::grow`]).
            let falls = look.given(&SCRAPS_T) * (g[PLOUGH] + 0.3 * g[WOOD]) as f64;
            let corn = corn + (at_the_door - falls).max(0.0);
            if let Some((first, dry)) = trough.corn.first().filter(|_| corn > 0.0) { used.extend(trough.by_price(look.givens, *first, corn / dry, &price)); }
            for (job, hours) in jobs.iter().enumerate().filter(|j| *j.1 > 0.0) {
                lies.jobs[job] = *hours;
                let before = hands;
                let spread = |hands: f64, lies: &mut LiesYear| {
                    let known: f64 = when[job].iter().sum();
                    for m in 0..12 { lies.months[m] += (hands - before) * if known > 0.0 { when[job][m] / known } else { 1.0 / 12.0 }; }
                    if known <= 0.0 { lies.beasts += hands - before; }
                };
                hands += hours;
                // Some of them with the newest machine and the others as before.
                for (tool, part) in tf.using(job) {
                    let Some(h) = lay.helpers.get(tool.helper as usize) else { continue };
                    let by_team = hours * (h.share * level * part) as f64;
                    let runs = by_team / tool.does as f64;
                    hands += runs * h.mind as f64 - by_team;
                    used.push((lay.tool_goods[h.good as usize], runs * (1.0 + h.upkeep as f64) / h.life as f64));
                    for (good, n) in &h.burns { used.extend(trough.by_price(look.givens, *good, runs * *n as f64, &price)); }
                    if let Some((good, n, _)) = tf.turns.filter(|_| h.kwh > 0.0) { used.push((good, runs * (h.kwh * n) as f64)); }
                }
                spread(hands, &mut lies);
                if job == tools::WEEDING { for (m, n) in hoeing.iter().enumerate() { let by_hand = n * (hands - before) / hours; lies.hoes[m] += by_hand; lies.hoed[m] += by_hand * hoed[v.town][m]; } }
            }
            lies.own = v.would as f64 * ha_of(g);
            // And what is bought for the ground out of a sack.
            for (d, tonnes) in dressed(lay, v) {
                match d.does {
                    Dresses::Sweetens => used.push((d.good, tonnes / look.given(&SOURS_YEARS))),
                    Dresses::Feeds => used.push((d.good, tonnes)),
                    // Dung has been counted with the beasts.
                    Dresses::Dungs => {}
                }
            }
            (v.town, gives, hands, used, v.rent.max(0.0) as f64 * farmed(g) as f64, eaten, [ha_of(g), v.would as f64 * ha_of(g)], lies)
        });
        let lay = &self.f.lay;
        let mut out = vec![LandYear::default(); self.stand.len()];
        let mut sums = vec![(vec![0.0f64; lay.goods.len()], vec![0.0f64; look.facts.goods.len()], 0.0f64); out.len()];
        let mut fields = vec![[0.0f64; 2]; out.len()];
        for (town, gives, hands, used, rent, _, [ha, own], lies) in each {
            out[town].lies.add(&lies, every as f64);
            let sum = &mut sums[town];
            fields[town] = [fields[town][0] + ha, fields[town][1] + own];
            for (all, one) in sum.0.iter_mut().zip(gives) { *all += one * every as f64; }
            for (good, n) in used { sum.1[good.index()] += n * every as f64; }
            sum.2 += hands * every as f64;
            out[town].rent += ByYear::of(rent * every as f64);
        }
        // What grows on the waste and in the woods, whether or not anybody fells it, and pounds to cart a tonne of it to town.
        let mut grows = vec![0.0f64; out.len()];
        let mut carts = 0.0;
        for i in &self.tracts {
            let (p, g) = (&lay.place[*i], &self.f.ground[*i]);
            let Some(Some((m3, years))) = lay.kinds.get(p.kind as usize) else { continue };
            // As it is before anything is ploughed; the fields are a small part of it wherever wood is no trouble.
            let here = g[WILD] as f64 * p.trees as f64 * *m3 as f64 / (*years as f64).max(1.0);
            grows[self.f.town_of[*i] as usize] += here;
            carts += here * self.f.farms[*i].road.tonne as f64;
        }
        // It takes the axe, and the cart as well. By the axe alone a cubic metre of timber cost three hours in the plan of 1950, a third of what the
        // same heat cost in coal: so the power stations were laid out for stems, and nobody brought them any at that price.
        let cart = carts / grows.iter().sum::<f64>().max(1e-9) / look.given(&cost::FIRST_WAGE);
        let by_cart = |k: Option<u16>, hours: f64| (k, hours + k.map_or(0.0, |k| cart * look.facts.goods[lay.goods[k as usize]].weight_t));
        let felled = [by_cart(lay.ids.timber, look.given(&FELL_HOURS)), by_cart(lay.ids.firewood, look.given(&CORD_HOURS)), by_cart(lay.ids.bark, look.given(&CORD_HOURS))];
        let catch = self.catch(look);
        let yards: Vec<Vec<(RecipeId, ByYear<f64>)>> = (0..out.len()).map(|t| lay.yards.iter().filter(|y| stands_here(&self.f, look, y, t, self.stand[t])).map(|y| (y.recipe, ByYear::of(catch[t] / (y.gives[0].1 as f64).max(1e-6)))).collect()).collect();
        for (((((year, (gives, mut used, hands)), yards), own), tf), grows) in out.iter_mut().zip(sums).zip(yards).zip(fields).zip(&self.f.towns).zip(grows) {
            year.gives = gives.into_iter().enumerate().filter(|g| g.1 > 0.0).map(|(k, n)| (lay.goods[k], ByYear::of(n))).collect();
            if let Some((kit, worn)) = farmhand.and_then(|t| look.facts.kit_worn(&[(t, hands)])) { used[kit.index()] += worn; }
            year.takes = Takes {
                goods: used.into_iter().enumerate().filter(|g| g.1 > 0.0).map(|(g, n)| (GoodId::new(g), ByYear::of(n))).collect(),
                hours: farmhand.map(|t| (t, ByYear::of(hands))).into_iter().collect(),
            };
            year.yards = yards;
            year.grows_m3 = ByYear::of(grows);
            year.own = own[1] / own[0].max(1e-9);
            // Laid out as in life: of what families hold so large a part is let to them ([`crate::held`]).
            year.owned = year.rent * year.own * (1.0 - tf.let_share as f64);
            year.lies.leaves = year.rent.0 / year.lies.farmed().max(1e-6);
            year.lies.lent = tf.winters.lent as f64;
            year.felled = felled.iter().filter_map(|(k, hours)| Some((lay.goods[(*k)? as usize], *hours))).collect();
            year.wood_m3 = [(lay.ids.timber, 1.0), (lay.ids.firewood, 1.0 / choose::WOOD_T_M3 as f64)].iter().filter_map(|(k, m3)| Some((lay.goods[(*k)? as usize], *m3))).collect();
        }
        self.work = out.iter().map(|y| y.lies).collect();
        out
    }

    /// Lets every so-manieth farmer think at the prices on the board, with his land laid out nearer to how he would then have it ([`Laid::goes`]), and
    /// tells what one would know of each when his ground holds what it does after centuries of that ([`old_ground`]).
    fn asked<T: Send>(&mut self, look: &Look, every: usize, wanted: &[f64], tells: impl Fn(&Fields, &choose::Verdict) -> T + Sync) -> Vec<T> {
        self.look_round(look);
        let lies = self.lies(look, every, self.asked % every);
        self.asked += 1;
        let new_land = self.new_land;
        let lies: Vec<(usize, Lies)> = if new_land { lies } else { lies.into_iter().map(|(i, would)| (i, self.laid[i].goes(would))).collect() };
        let f = &mut self.f;
        let before: Vec<Ground> = lies.iter().map(|(i, _)| f.ground[*i]).collect();
        for (i, shares) in &lies {
            for (cover, ha) in covers(f, *i, *shares) {
                f.ground[*i][cover] += ha;
                f.ground[*i][WILD] -= ha;
            }
        }
        let rules = SoilRules::of(look.givens);
        let mut minds: Vec<choose::Verdict> = lies.par_iter().filter_map(|(i, _)| choose::think(f, look, *i)).collect();
        sheds(f, look, &mut minds, wanted, every as f64);
        if new_land {
            // Whoever has just broken his ground sows what feeds him, as on every claim, and thinks of tobacco when he has bread. New ground holds what it has always held.
            for v in &mut minds { (v.would, v.own, v.plan) = (1.0, 1.0, crate::held::eats_first(f, v.tract)); }
            self.lacks = lacks_food(f, look, &rules, &minds, wanted, every as f64);
        } else {
            let holds: Vec<Soil> = minds.par_iter().map(|v| old_ground(f, look, &rules, v)).collect();
            for (v, soil) in minds.iter().zip(holds) { f.soils[v.tract] = soil; }
        }
        let told: Vec<T> = minds.par_iter().map(|v| tells(f, v)).collect();
        let lent = winter::lent(f, look, &rules, &minds);
        // What the next round knows of this one: what the families hold and have to eat of it, and how much hay a neighbour has over.
        for v in &minds { f.farms[v.tract].own = v.would; }
        for (tf, lent) in f.towns.iter_mut().zip(lent) { tf.winters.lent += (lent - tf.winters.lent) * LENDS; }
        let list: Vec<usize> = minds.iter().map(|v| v.tract).collect();
        bread_to_find(f, look, &list, every as f64, &self.mouths);
        for ((i, _), ground) in lies.iter().zip(before) { f.ground[*i] = ground; }
        if new_land { self.broken = self.wants_broken(look) * maths::sqrt(self.lacks.clamp(0.25, 4.0)); }
        told
    }
}

/// How much bread the ploughland of the families has to bear in each town ([`crate::held::Small::eats`]), when so many live in its villages. `each` says for
/// how many tracts one of these stands.
fn bread_to_find(f: &mut Fields, look: &Look, tracts: &[usize], each: f64, mouths: &[f64]) {
    let mut theirs = vec![0.0f64; f.towns.len()];
    for i in tracts { theirs[f.town_of[*i] as usize] += (f.farms[*i].own * f.ground[*i][PLOUGH]) as f64 * each; }
    for ((tf, ha), n) in f.towns.iter_mut().zip(theirs).zip(mouths) { tf.small.eats = if ha > 0.1 { (n * look.given(&cost::EATS) / ha) as f32 } else { 0.0 }; }
}

/// The part of all hoeing for which there is a hand, by month, after a year that lay like this one. The land keeps as many hands in one month as in another, those
/// who live from it, and hoeing waits until all else is done ([`tools::FIRST`]); at the harvest the towns are asked to help. Thinking every field as clean as a garden the
/// plan sowed too little by a tenth.
fn hoes(lies: &LiesYear) -> [f64; 12] {
    let was = lies.clean();
    let else_done: [f64; 12] = std::array::from_fn(|m| (lies.months[m] - lies.hoed[m]).max(0.0));
    let mut done = lies.hoes;
    for _ in 0..12 {
        let hands = (else_done.iter().sum::<f64>() + done.iter().sum::<f64>()) / 12.0;
        done = std::array::from_fn(|m| lies.hoes[m].min((hands - else_done[m]).max(0.0)));
    }
    std::array::from_fn(|m| if lies.hoes[m] > 0.0 { 0.5 * (was[m] + done[m] / lies.hoes[m]) } else { was[m] })
}

/// How well a crop is kept that stands from the one of these days to the other, when so large a part of all hoeing is done in each month; and what the weeds leave
/// of it, as in the weeks of life ([`crate::grow`]).
fn tended(rules: &SoilRules, crop: &CropLay, [sow, reap]: [i32; 2], hoed: &[f64; 12]) -> (f64, f64) {
    let grows = (days_between(sow as u16, reap as u16) / 30).max(1);
    let care = (0..grows).map(|m| hoed[((sow + m * 30).rem_euclid(DAYS) * 12 / DAYS) as usize]).sum::<f64>() / grows as f64;
    let [weeds, waters] = [tools::WEEDING, tools::WATERING].map(|job| crop.hours[job] as f64);
    (care, 1.0 - rules.weeds * (1.0 - care) * weeds / (weeds + waters).max(1e-9))
}

/// How many times what the fields of new land bear would be eaten there of all that comes off a plough.
fn lacks_food(f: &Fields, look: &Look, rules: &SoilRules, minds: &[choose::Verdict], wanted: &[f64], each: f64) -> f64 {
    let (lay, food) = (&f.lay, cost::eaten_at_home(look.facts));
    let mut mains: Vec<GoodId> = lay.crops.iter().filter(|c| c.cover == PLOUGH).map(|c| lay.goods[c.gives[0].0 as usize]).collect();
    mains.sort_unstable();
    mains.dedup();
    let asked: f64 = mains.iter().map(|g| wanted[g.index()] * food[g.index()]).sum();
    let again = look.given(&SAME_AGAIN);
    let bears = |v: &choose::Verdict| -> f64 {
        let (i, g) = (v.tract, &f.ground[v.tract]);
        v.plan.iter().filter(|p| p.0 != NONE).map(|(c, share)| {
            let (c, share, ha) = (*c as usize, *share as f64, (share * g[PLOUGH]) as f64);
            let tonnes = soil::bears(rules, lay, i, f.farms[i].works(tilled(g)), &f.soils[i], c, f.towns[v.town].yields[c] as f64).tonnes * (1.0 - again * share) * ha;
            lay.crops[c].leaves_main(tonnes, ha) * food[lay.goods[lay.crops[c].gives[0].0 as usize].index()]
        }).sum()
    };
    asked / (minds.iter().map(bears).sum::<f64>() * each).max(1e-9)
}

/// The young of a grown beast of a kind in a usual year that are brought up and those that are not, in beasts of 1750: as many more as they are better bred ([`TownFarm::meat`]).
fn young(look: &Look, tf: &TownFarm, herd: &HerdLay, h: usize) -> [f64; 2] { [herd.young, herd.born - herd.young].map(|n| n as f64 * look.given(&YOUNG_LIVE) * tf.meat[h] as f64) }

/// What a grown beast of a kind gives in a usual year, as they are bred in a town: good and measures. `pulls`: it is kept to draw or to be ridden ([`draws`]). Of its milk and
/// wool it gives so large a part as it is `fed` for.
fn one_gives(look: &Look, lay: &Lay, tf: &TownFarm, h: usize, pulls: bool, fed: f64) -> Vec<(usize, f64)> {
    let herd = &lay.herds[h];
    let [grown, small] = young(look, tf, herd, h);
    let of = |list: &[(u16, f32)], times: f64| -> Vec<(usize, f64)> { list.iter().map(|g| (g.0 as usize, times * g.1 as f64)).collect() };
    let mut out = of(&herd.gives, tf.gives[h] as f64 * fed);
    // Those that are not brought up are veal.
    out.extend(of(&herd.calf, small));
    // What is bred to draw or to be ridden goes to whoever wants it, but for those that take the place of the old mares, whom nobody puts before a cart any more. The
    // others are killed in the yard when they are grown.
    if pulls {
        let old = (tf.meat[h] / herd.life) as f64;
        out.push((herd.good as usize, (grown - old).max(0.0)));
        out.extend(of(&herd.killed, old.min(grown)));
    } else if herd.killed.is_empty() { out.push((herd.good as usize, grown)); } else { out.extend(of(&herd.killed, grown)); }
    out
}

/// Sties and hen houses have long grown to what there is a market for. A farmer puts up a few more in a year in which they pay, and fewer in another
/// ([`choose::think`]): so in the course of centuries there are as many as make up what the grass does not give of meat and of eggs, on as many
/// farms as feed them without a loss. `each` says for how many farms one of these answers.
fn sheds(f: &Fields, look: &Look, minds: &mut [choose::Verdict], wanted: &[f64], each: f64) {
    let lay = &f.lay;
    let ha = |v: &choose::Verdict| f.ground[v.tract][PLOUGH] as f64;
    // What a beast is kept for is what most can be lived on of it, and not the lard when lard is dear.
    let food = cost::eaten_at_home(look.facts);
    // By town, since they are not as well bred in one as in another.
    let gives: Vec<Vec<Vec<(usize, f64)>>> = f.towns.iter().map(|tf| lay.herds.iter().enumerate().map(|(h, k)| one_gives(look, lay, tf, h, draws(look.facts, lay.goods[k.good as usize]), 1.0)).collect()).collect();
    for (h, _) in lay.herds.iter().enumerate().filter(|h| h.1.shed) {
        let feeds = |g: &(usize, f64)| g.1 * food[lay.goods[g.0].index()];
        let Some(&(main, _)) = gives.first().and_then(|g| g[h].iter().max_by(|a, b| feeds(a).total_cmp(&feeds(b)).then(b.0.cmp(&a.0)))) else { continue };
        let of_it = |town: usize, h: usize| gives[town][h].iter().filter(|g| g.0 == main).map(|g| g.1).sum::<f64>();
        let here = |v: &choose::Verdict| v.herds.iter().any(|x| x.0 as usize == h);
        let (mut there, mut corn) = (0.0f64, 0.0f64);
        for v in minds.iter() {
            for (o, heads) in v.herds.iter().filter(|x| x.0 != NONE) { there += of_it(v.town, *o as usize) * *heads as f64; }
            if here(v) { corn += ha(v); }
        }
        let lacks = wanted[lay.goods[main].index()] / each - there;
        if lacks <= 0.0 || corn <= 0.0 { continue; }
        let more = lacks * pays_in_sheds(f, look, minds, h);
        for v in minds.iter_mut().filter(|v| here(v)) {
            let one = of_it(v.town, h);
            if one <= 0.0 { continue; }
            let n = (more / one * ha(v) / corn) as f32;
            if let Some(slot) = v.herds.iter_mut().find(|x| x.0 as usize == h) { slot.1 += n; }
        }
    }
}

/// Of all farmers with corn of their own, the part to whom it pays to feed a kind of beast on it at the prices
/// on the board, beyond those that live on what falls off a farm. They would no more do it at a loss in
/// the plan than they do in life: a country that was thought to live on such beasts fed them five
/// pounds' worth of corn a head and year, had one pound's worth of meat and eggs of it, and stopped
/// within weeks.
fn pays_in_sheds(f: &Fields, look: &Look, minds: &[choose::Verdict], herd: usize) -> f64 {
    const SOME: usize = 12;
    let step = (minds.len() / SOME).max(1);
    let one = |v: &choose::Verdict| choose::beasts(f, look, v.tract).into_iter().find(|b| b.0 == herd).map(|b| b.1.all.gross / b.1.all.cost.max(1e-12));
    let some: Vec<f64> = minds.iter().step_by(step).filter_map(one).collect();
    // No two have the same corn in the bin.
    let differ = look.given(&SHEDS_DIFFER);
    some.iter().map(|x| maths::ease(1.0 - differ, 1.0 + differ, *x)).sum::<f64>() / some.len().max(1) as f64
}

/// How much hay his neighbours will have over a farmer learns by degrees: where they have plenty nobody makes any himself, and in the next year all are short of it.
const LENDS: f32 = 0.3;

/// How sound the turf of a country is that has been grazed for centuries.
const OLD_TURF: f32 = 0.75;

/// Hectares of a field that a family begins with.
const SMALL_FIELD: f64 = 1.0;

/// What a farmer means to spread on his tract, in tonnes.
fn dressed<'a>(lay: &'a Lay, v: &'a choose::Verdict) -> impl Iterator<Item = (&'a DressingLay, f64)> {
    v.feeds.iter().filter(|d| d.tonnes > 0.0).filter_map(|d| Some((lay.dressings.get(d.what as usize)?, d.tonnes as f64)))
}

/// Kilograms of plant food in a hectare of fields that have been sown and dunged like this for
/// centuries: as much as lets every year take out what comes in, from the rock and the air, from
/// clover and from the byre. Fields that began with more would bear well for a year or two and
/// then half as much, and a country that was laid out for the first harvest would starve on the
/// third.
fn old_ground(f: &Fields, look: &Look, rules: &SoilRules, v: &choose::Verdict) -> Soil {
    let (i, lay) = (v.tract, &f.lay);
    let g = &f.ground[i];
    let mut soil = f.soils[i].clone();
    // Where nothing is ploughed he asks what a first small field would hold after so long. As long as such ground kept what the search had
    // begun with, or what it held when it was last ploughed, whoever had once let a field go never took it up again, and whether a country
    // had 142,000 hectares under the plough or 359,000 hung on which way the search had come.
    let ha = (tilled(g) as f64).max(SMALL_FIELD);
    let back = f.towns.get(f.town_of[i] as usize).map_or(1.0, |t| t.back as f64);
    let good = 0.35 + 1.1 * lay.place[i].good as f64;
    let dung: f64 = v.herds.iter().filter(|h| h.0 != NONE).map(|(h, heads)| (heads * lay.herds[*h as usize].dung) as f64).sum::<f64>() * look.given(&DUNG_KEPT) / ha;
    let mut holds = soil::dung(look);
    let mut sacks = [0.0f64; 3];
    for (d, tonnes) in dressed(lay, v).filter(|(d, _)| d.does == Dresses::Feeds) { for j in 0..3 { sacks[j] += tonnes / ha * d.holds[j] as f64; } }
    let yields = f.towns.get(f.town_of[i] as usize).map(|t| &t.yields);
    // The mould has long held as much as lets it give back in a year what goes into it.
    soil.mould = (dung * holds[0] * (1.0 - rules.quick) / rules.frees.max(1e-3)) as f32;
    holds[0] *= 1.0 - rules.gone;
    let comes = [0, 1, 2].map(|j| {
        let clover = if j == 0 { look.given(&GRASS_FIXES) * g[MEADOW] as f64 / ha } else { 0.0 };
        rules.back[j] * good * back + clover + dung * holds[j] + sacks[j]
    });
    let works = f.farms[i].works(tilled(g));
    let again = look.given(&SAME_AGAIN);
    let sown = v.plan.iter().filter(|p| p.0 != NONE).map(|(c, share)| (*c as usize, *share as f64 * g[PLOUGH] as f64, 1.0 - again * *share as f64));
    let mown = v.hay.map(|c| (c as usize, g[MEADOW] as f64, 1.0));
    let borne = v.trees.map(|c| (c as usize, g[ORCHARD] as f64, 1.0));
    let fields: Vec<(usize, f64, f64)> = sown.chain(mown).chain(borne).collect();
    for _ in 0..24 {
        let mut takes = [0.0f64; 3];
        for (c, field, less) in &fields {
            let tonnes = soil::bears(rules, lay, i, works, &soil, *c, yields.map_or(1.0, |y| y[*c] as f64)).tonnes * less;
            for j in 0..3 { takes[j] += tonnes * lay.crops[*c].npk[j] as f64 * field / ha; }
        }
        for j in 0..3 {
            let pool = (soil.food[j] as f64).max(0.5);
            let rests = comes[j] / (rules.lost[j] + takes[j] / pool).max(0.01);
            soil.food[j] = (0.5 * (pool + rests)) as f32;
        }
    }
    // They have marled or limed for as long as anybody remembers, wherever it pays, and it has washed out again.
    if !lay.place[i].limy {
        let limes = dressed(lay, v).any(|(d, _)| d.does == Dresses::Sweetens);
        let (gets, loses) = ((v.marl + if limes { 1.0 / look.given(&COURSE_YEARS) as f32 } else { 0.0 }), 1.0 / look.given(&SOURS_YEARS) as f32);
        for _ in 0..4 { soil.sweet += (1.0 - soil.sweet) * gets - soil.sweet * loses; }
    }
    soil
}

/// Did an old town have such a yard: a landing, where there is water that a boat reaches? What else a
/// farm can build (ice houses, ponds) comes when it pays.
fn stands_here(f: &Fields, look: &Look, yard: &YardLay, town: usize, at: Spot) -> bool {
    let near = look.given(&BOATS_KM) * 1000.0;
    let sea = || f.lay.waters.iter().any(|w| f.lay.place[*w as usize].at.far(at) < near);
    let pond = || f.town_of.iter().zip(&f.lay.place).any(|(t, p)| *t == town as u32 && p.fish > 0.0);
    yard.lends == Lends::Fish && prices::knows(look, TownId(town as u32), &look.facts.recipes[yard.recipe].knows) && (sea() || pond())
}

/// Is a beast bred for what it does alive: before the plough or a cart, or under a saddle?
fn draws(all: &facts::Catalogue, good: GoodId) -> bool {
    let used = |list: &[(GoodId, f64)]| list.iter().any(|b| b.0 == good);
    !all.goods[good].serves.is_empty() || all.helpers.iter().any(|h| used(&h.burns)) || all.way_kinds.rows().iter().flat_map(|k| &k.carriers).any(|c| used(&c.burns) || c.vehicle == Some(good))
}

/// So many weeks and hardly anything of a first guess is left ([`prices::A_WEEK`]).
const OFTEN: usize = 8;

/// What a town's farms believe before anybody has met at a market: what stands on the board, as everybody else does. What has no price there
/// is not to be had in this country, and nobody grows it or feeds his beasts on it. For as long as it was reckoned at the work in it a country too warm for
/// oats kept three million hens on them.
fn guess(look: &Look, f: &Fields, town: TownId, tf: &mut TownFarm, wage: f32, winter: f32, work: Option<&LiesYear>) {
    let lay = &f.lay;
    (tf.wage, tf.harvest_wage) = (wage, wage * 1.3);
    let on_board = |good: GoodId| prices::line(look, town, look.facts.ware(facts::Ware::Good(good))).and_then(|l| l.price.or(l.slow)).map(|p| p.to_f64() as f32);
    tf.prices = lay.goods.iter().map(|g| on_board(*g).unwrap_or(0.0)).collect();
    prices::learn(look, lay, town, tf);
    // They have weighed it every week for years.
    for _ in 0..OFTEN { crate::week::what_beasts_bear(look, lay, town, tf, winter * 12.0); }
    // Nobody in an old country digs his fields with a spade or carries his corn home. The teams
    // are there already, so only their feed and their wear count. In a later year there are machines for
    // the other work as well, wherever one that is known does it for less.
    tf.turns = tools::turning(look, lay, town);
    if let Some(w) = work.filter(|w| look.day.year() > calendar::FIRST_YEAR && w.farmed() > 0.0) {
        tf.of_their_year(look, lay, town, w.jobs.map(|h| h as f32), w.farmed(), w.own, w.leaves);
        return;
    }
    let fleet = vec![1.0; lay.tool_goods.len()];
    for job in with_teams(look) {
        tf.tools[*job] = crate::teams::with_all_to_buy(look, lay, town, *job, wage as f64, look.given(&cost::WAITING), tf.turns, &fleet, &|_| false);
        tf.olds[*job] = tf.tools[*job];
    }
}

/// The work that is done with a team or a machine on the first day.
fn with_teams(look: &Look) -> &'static [usize] {
    const ALL: [usize; JOBS] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    if look.day.year() > calendar::FIRST_YEAR { &ALL } else { &[PLOUGHING, CARTING] }
}

/// The parts of a tract that are ploughed, mown, grazed, planted with trees that bear, and kept as coppice.
type Lies = [(usize, f64); 5];

/// Hectares of a tract that are something else than wild, when so large parts of it are ploughed, mown, grazed
/// and planted. Half of the grass is common, and of the rest some is wood that the villages cut: settled
/// close by the plough, thinly far out.
fn covers(f: &Fields, i: usize, lies: Lies) -> [(usize, f32); 7] {
    let p = f.lay.place[i];
    let ha = f.ground[i][WILD] as f64;
    let [plough, meadow, grazed, orchard, coppice] = lies.map(|l| l.1);
    let rest = (1.0 - plough - meadow - grazed - orchard - coppice).max(0.0);
    let wood = rest * p.trees as f64 * close(f, i, plough) * 0.5;
    [(PLOUGH, plough), (MEADOW, meadow), (PASTURE, grazed * 0.5), (ORCHARD, orchard), (COMMON, grazed * 0.5), (WOOD, wood), (PLANTED, coppice)].map(|(cover, share)| {
        let part = (share * ha) as f32;
        (cover, if part > 0.05 { part } else { 0.0 })
    })
}

/// How closely settled a tract is, 1 being as close as can be. Within an hour's walk of a town
/// nothing is left wild, however poor the ground: people fetch their firewood there and graze a
/// cow.
fn close(f: &Fields, i: usize, plough: f64) -> f64 {
    let walk = 1.0 - maths::ease(2.5, 7.5, f.farms[i].road.km as f64);
    (plough / PLOUGH_MOST.value).max(walk).clamp(0.05, 1.0)
}

/// Lays a tract out as those have left it who broke the first of it last summer: what they ploughed they have cleared, its stumps still
/// stand in it, and all that is beside it is as nobody has ever touched it.
fn breaks(f: &mut Fields, look: &Look, i: usize, lies: Lies, tray: &mut Tray) {
    let id = TownId(f.town_of[i]);
    let (ha, thick) = (f.ground[i][WILD], crate::held::thick(f, i));
    let mut cleared = 0.0;
    for (cover, share) in lies {
        let part = (share * ha as f64) as f32;
        if part <= 0.05 { continue; }
        ground::turn(f, look, i, WILD, cover, part, id, tray);
        cleared += part;
    }
    crate::held::burns(f, look, i, cleared * thick);
    f.lives[i].turf = OLD_TURF;
}

/// Lays a tract out as it has come to lie in the course of centuries.
fn settle(f: &mut Fields, look: &Look, i: usize, lies: Lies, tray: &mut Tray) {
    let plough = lies[0].1;
    let id = TownId(f.town_of[i]);
    // Fields are cleared ground: woods stay on what is wood or wild.
    let before = f.ground[i][WILD];
    for (cover, part) in covers(&*f, i, lies) {
        if part > 0.0 { ground::turn(f, look, i, WILD, cover, part, id, tray); }
    }
    let g = f.ground[i];
    let trees = (g[WILD] + g[WOOD]) / before.max(0.01);
    // Cut over for centuries, so there are more young trees than old ones.
    let young = close(f, i, plough) as f32;
    let stand: f32 = f.woods[i].ages.iter().sum::<f32>() * trees;
    let old = f.woods[i].ages.map(|a| a * trees);
    let cut = [0.35, 0.28, 0.2, 0.1, 0.07].map(|a| a * stand);
    for a in 0..AGES { f.woods[i].ages[a] = old[a] + (cut[a] - old[a]) * young; }
    f.lives[i].wild = 1.0 - 0.8 * young;
    f.lives[i].turf = OLD_TURF;
}

/// Puts a farmer's first plan into the ground as it stands on this day of the year.
fn plant(f: &mut Fields, look: &Look, i: usize, v: choose::Verdict) {
    f.farms[i].plan = v.plan;
    // Leases have run out often enough since anybody can remember.
    f.farms[i].own = v.would;
    f.farms[i].rent = v.rent.max(0.0);
    f.farms[i].parts = v.parts;
    let g = f.ground[i];
    let today = look.day.of_year();
    let (sow_days, opens_ahead) = (look.given(&SOW_DAYS) as i32, look.given(&OPENS_AHEAD) as f32);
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
            (s.stage, s.stands, s.days, s.care) = (Stage::Growing, ha, days as u16, days as f32);
            s.theirs = f.farms[i].own;
        } else if yearly && f.lay.crops[crop as usize].hours[PLOUGHING] > 0.0 {
            // The ground for spring corn has been open since the autumn, as far as it is by this day.
            let open = ha * (1.0 - s.opens_in(today, sow_days) as f32 / opens_ahead).clamp(0.0, 1.0);
            s.opened = [open * (1.0 - f.farms[i].own), open * f.farms[i].own];
        }
        f.slots[i][n] = s;
    };
    for (n, (crop, share)) in v.plan.iter().enumerate() {
        if *crop != NONE { slot(f, n, *crop, share * g[PLOUGH], true); }
    }
    let first_of = |f: &Fields, cover: usize| f.lay.crops.iter().position(|c| c.cover == cover).map(|c| c as u16);
    if let Some(hay) = v.hay.or_else(|| first_of(&*f, MEADOW)) { slot(f, HAY, hay, g[MEADOW], false); }
    // Old trees, which have long borne.
    if let Some(trees) = v.trees { slot(f, TREES, trees, g[ORCHARD], false); }
    // And a wood that has been cut to the stool for as long as anybody remembers, whatever he would plant there now.
    if let Some(wood) = v.coppice.or_else(|| first_of(&*f, PLANTED)) { slot(f, COPPICE, wood, g[PLANTED], false); }
    let live = &mut f.lives[i];
    for (n, (kind, heads)) in v.herds.iter().enumerate() {
        if *kind == NONE || *heads <= 0.05 { continue; }
        live.herds[n] = Beasts { kind: *kind, heads: *heads, want: *heads, bred: [*heads; 3] };
    }
    live.sward = 0.8;
}

/// What a crop that stands on a tract has given there every year, as the plan has it, when so large a part of all hoeing is done in each month.
fn gives<'a>(f: &'a Fields, look: &Look, rules: &SoilRules, i: usize, s: &Slot, hoed: &[f64; 12]) -> impl Iterator<Item = (u16, f64)> + 'a {
    let (crop, g) = (&f.lay.crops[s.crop as usize], &f.ground[i]);
    let part = if crop.cover == PLOUGH { s.ha / g[PLOUGH].max(0.1) } else { 0.0 };
    let gave = s.ha * soil::bears(rules, &f.lay, i, f.farms[i].works(tilled(g)), &f.soils[i], s.crop as usize, f.towns[f.town_of[i] as usize].yields[s.crop as usize] as f64).tonnes as f32 * (1.0 - look.given(&SAME_AGAIN) as f32 * part) * tended(rules, crop, [s.sow as i32, s.reap as i32], hoed).1 as f32;
    crop.leaves(gave as f64, s.ha as f64)
}

/// What a town uses of everything in a year, and what the carts bring and take, its farmers have long known ([`crate::week`]). As long as they had to find it out they
/// went by the first weeks, in which everybody has a full larder and no mill has orders yet, held the barns for half as full again as they need be, and
/// let the corn go for a third of what they had sown it for.
fn knows_its_town(lay: &Lay, tf: &mut TownFarm, town: TownId, years: &[TownYear]) {
    let Some(year) = years.get(town.index()) else { return };
    let mut brings = vec![0.0f64; lay.goods.len()];
    for (y, sign) in years.iter().enumerate().map(|(t, y)| (y, if t == town.index() { 1.0 } else { -1.0 })) {
        for (good, _, much) in y.comes.iter().filter(|c| sign > 0.0 || c.1 == town) {
            if let Some(k) = lay.good(*good) { brings[k as usize] += sign * much.0; }
        }
    }
    for (good, much) in &year.uses {
        let Some(k) = lay.good(*good).map(|k| k as usize) else { continue };
        (tf.goes[k], tf.carts[k]) = (much.0.max(much.0 - brings[k]) as f32, brings[k] as f32);
    }
}

/// Barns as full as they are on this day, tools, and a purse for some months of wages. They
/// serve everybody who buys there, in the town and in its villages.
///
/// What is left of the harvest on this day lies in two places: some weeks of it in the larders,
/// where `people` puts it, and the rest here.
///
/// Whoever landed last summer has mown some hay and reaped nothing yet. What he sows he has brought, as he has his food
/// (`people`, `opening::larder`).
fn store_up(f: &mut Fields, look: &Look, town: usize, first: &board::FirstTown, year: Option<&TownYear>, new_land: bool) {
    let (at, people) = (first.at, first.people + first.country_people);
    let lay = &f.lay;
    let rules = SoilRules::of(look.givens);
    let hoed = year.filter(|_| !new_land).map_or([1.0; 12], |y| y.lies.clean());
    let mut stores = Load::default();
    // What is to be sown nobody takes into his larder.
    let mut seeds = Load::default();
    let mut sows = vec![0.0f32; lay.crops.len()];
    let mut heads = vec![0.0f32; lay.herds.len()];
    // What families have reaped lies in their own houses and stacks.
    let mut small = crate::held::Small { broken: new_land, ..crate::held::Small::new(lay) };
    let on_common = crate::held::on_common(look, &f.towns[town]);
    let (mut theirs, mut mouths) = (0.0f32, 0.0f32);
    // Of the corn that families have sown for the next harvest: what it will feed, and that many times the days until it stands ripe.
    let mut next = [0.0f32; 2];
    let (mut ha, mut plough) = (0.0f32, 0.0f32);
    // Threshing is the work of the winter: as much of the last harvest still lies in the ricks as the
    // pace of the flails has left there. It is as good as corn in the barn, and somebody has to do it.
    let mut ricks = vec![0.0f32; lay.crops.len()];
    let threshes = look.given(&THRESH_DAYS) as f32 / 2.0;
    let mut yearly = [0.0f32; JOBS];
    for i in (0..f.farms.len()).filter(|i| f.town_of[*i] == town as u32) {
        let g = &f.ground[i];
        ha += farmed(g);
        plough += g[PLOUGH];
        let mut rests = g[PLOUGH];
        for s in f.slots[i].iter().filter(|s| !s.is_free()) {
            let crop = &lay.crops[s.crop as usize];
            // The share of the last harvest that has not been eaten yet: what is wanted until the next. The weeks
            // until that is threshed too are covered by what lies in shops and larders.
            let to_come = days_between(look.day.of_year() as u16, s.reap);
            let left = to_come as f32 / DAYS as f32;
            for job in with_teams(look) { yearly[*job] += s.ha * crop.hours[*job] * lay.place[i].level; }
            if crop.cover == PLOUGH { rests -= s.ha; }
            let feeds = s.ha * f.farms[i].own * lay.feeds[s.crop as usize] * crop.yields;
            next = [next[0] + feeds, next[1] + feeds * to_come as f32];
            small.usual += gives(f, look, &rules, i, s, &hoed).map(|(k, n)| n * f.towns[town].price(k)).sum::<f64>() as f32 * f.farms[i].own;
            for (k, n) in gives(f, look, &rules, i, s, &hoed).filter(|_| !new_land || crop.cover == MEADOW) {
                // Nor has it gone bad since.
                let good = lay.goods[k as usize];
                let sound = maths::exp(-look.facts.goods[good].spoils_a_day * (DAYS - to_come) as f64) as f32;
                let there = n as f32 * left * sound;
                // Of that so much is threshed.
                let in_ricks = if crop.hours[THRESHING] > 0.0 { (maths::exp(-((DAYS - to_come) as f32 / threshes) as f64) as f32 / (left * sound)).min(1.0) } else { 0.0 };
                if k == crop.gives[0].0 && in_ricks > 0.0 {
                    // Ricks are counted in tonnes of the crop, whatever part of it the corn is.
                    let lies = there / crop.gives[0].1 * in_ricks;
                    ricks[s.crop as usize] += lies * (1.0 - f.farms[i].own);
                    small.ricks[s.crop as usize] += lies * f.farms[i].own;
                }
                let there = there * (1.0 - in_ricks);
                let own = there * f.farms[i].own;
                stores.add(good, there - own);
                match lay.rough.iter().find(|r| r.0 == k) {
                    Some((_, dry)) => small.rough += own * dry,
                    None => small.barn[0][k as usize] += own,
                }
            }
            // And for whatever is still to be sown the seed is put by.
            if s.stage == Stage::Bare && crop.seed.1 > 0.0 {
                let seed = s.ha * crop.seed.1;
                seeds.add(lay.goods[crop.seed.0 as usize], seed * crop.seed_rots * (1.0 - f.farms[i].own));
                small.seed[s.crop as usize] += seed * f.farms[i].own;
                // Whoever sits down over his week on this evening knows what it is for.
                small.sows[s.crop as usize] += seed * f.farms[i].own;
                sows[s.crop as usize] += seed * (1.0 - f.farms[i].own);
            }
        }
        yearly[PLOUGHING] += rests.max(0.0) * look.given(&FALLOW_HOURS) as f32 * lay.place[i].level;
        let cows = crate::held::part_of_beasts(f.farms[i].own, g, on_common);
        for h in f.lives[i].herds.iter().filter(|h| h.kind != NONE) {
            heads[h.kind as usize] += h.heads * (1.0 - cows);
            let k = &lay.herds[h.kind as usize];
            theirs += h.heads * cows * k.eats * k.grass;
            mouths += h.heads * cows * k.eats * (1.0 - k.grass);
        }
    }
    // Somebody has bought what is in the larders, as it is or ground.
    let mut taken = Load::default();
    // Of what others send to this town the larders were filled out of their barns.
    let ours = |good: GoodId| year.map_or(1.0, |y| {
        let of = |list: &[(GoodId, ByYear<f64>)]| list.iter().find(|x| x.0 == good).map_or(0.0, |x| x.1.0);
        (of(&y.makes) / of(&y.uses).max(1e-9)).min(1.0)
    });
    for (good, each) in year.into_iter().flat_map(|y| &y.larder) {
        let kept = year.and_then(|y| y.kept.iter().find(|k| k.0 == *good)).map_or(0.0, |k| k.1);
        let much = (each - kept).max(0.0) * people as f64 * ours(*good);
        if lay.good(*good).is_some() {
            taken.add(*good, much as f32);
            continue;
        }
        let ground = look.facts.find.made_by[*good].iter().map(|r| &look.facts.recipes[*r]).filter(|r| r.at_home && r.takes.len() == 1 && lay.good(r.takes[0].0).is_some());
        // Of the corn of which there is most.
        if let Some(r) = ground.max_by(|a, b| stores.of(a.takes[0].0).total_cmp(&stores.of(b.takes[0].0))) { taken.add(r.takes[0].0, (much * r.takes[0].1 / r.makes[0].1) as f32); }
    }
    // First from the great barns, and where they had too little from the stacks of the families.
    for (good, much) in taken.0 {
        let from = stores.0.iter_mut().find(|x| x.0 == good).map_or(0.0, |x| { let n = x.1.min(much); x.1 -= n; n });
        if let Some(k) = lay.good(good) { let b = &mut small.barn[0][k as usize]; *b = (*b - (much - from)).max(0.0); }
    }
    for (good, n) in seeds.0 { stores.add(good, n); }
    // Hay beyond what the meadows gave: aftermath, and what was cut by the roadside.
    let hungry: f32 = lay.herds.iter().enumerate().map(|(h, k)| heads[h] * k.eats * k.grass).sum();
    if let Some(k) = lay.ids.hay { stores.add(lay.goods[k as usize], hungry * 0.12); }
    small.rough += theirs * 0.12;
    // And of their corn some is put by for the pig, for as long as there is no new; but only of what is over when the house has its
    // bread until then, beside what is in the larder already.
    let days = next[1] / next[0].max(1e-6) + 30.0;
    let food = cost::eaten_at_home(look.facts);
    let larder: f64 = year.into_iter().flat_map(|y| &y.larder).map(|(good, n)| n * food[good.index()]).sum();
    let lies: f32 = lay.corn.iter().map(|(k, _)| small.barn[0][*k as usize] * lay.eaten[*k as usize]).sum::<f32>() + crate::held::in_ricks(lay, &small);
    small.over = lies - first.country_people as f32 * (look.given(&cost::EATS) as f32 * days / DAYS as f32 - larder as f32);
    for (at, (k, dry)) in lay.corn.iter().enumerate().filter(|(_, c)| c.1 > 0.0) {
        let feeds = lay.eaten[*k as usize];
        let spare = if feeds > 0.0 { small.over.max(0.0) / feeds } else { f32::INFINITY };
        let n = (small.barn[0][*k as usize] * look.given(&TAIL_CORN) as f32).min((mouths * 0.6 - small.in_bin(lay)).max(0.0) / dry).min(spare);
        small.barn[0][*k as usize] -= n;
        small.bin[at][0] += n;
        small.over -= n * feeds;
    }
    if let Some(k) = lay.ids.timber { stores.add(lay.goods[k as usize], people as f32 * 0.1); }
    if let Some(k) = lay.ids.firewood { stores.add(lay.goods[k as usize], people as f32 * 0.3); }
    // The teams of a country that is ploughed every year, by the machine known to all.
    let known = |k: &u16| prices::knows(look, TownId(town as u32), &look.facts.helpers[lay.helpers[*k as usize].helper].knows);
    for job in 0..JOBS {
        for k in lay.tools_for[job].iter().filter(|k| known(*k)) {
            let h = &lay.helpers[*k as usize];
            if look.day.year() > calendar::FIRST_YEAR {
                // In a later year as many machines of the kinds in use as get the work done in its season.
                for (tool, part) in f.towns[town].using(job).filter(|t| t.0.helper == *k) { stores.add(lay.tool_goods[h.good as usize], yearly[job] * part * h.share / tool.does.max(0.01) / tools::season_hours(look, job) as f32); }
            } else {
                let needs = if job == PLOUGHING { plough / look.given(&HA_A_PLOUGH) as f32 } else { 0.0 };
                let kinds = lay.tools_for[job].iter().filter(|k| known(*k)).count().max(1) as f32;
                stores.add(lay.tool_goods[h.good as usize], needs / kinds);
            }
            // The team that is in use: feed for a third of a year, and the beasts themselves.
            let Some((_, part)) = f.towns[town].using(job).find(|t| t.0.helper == *k) else { continue };
            let hours = yearly[job] * part * h.share / h.does / 3.0;
            for (g, n) in h.burns.iter().filter(|b| cost::works_years(look, b.0).is_none()) { stores.add(*g, hours * n); }
            for (g, n) in tools::stands(look, h, h.does, yearly[job] * part) { stores.add(g, n); }
        }
    }
    let yards: Vec<crate::yards::Yard> = lay
        .yards
        .iter()
        .enumerate()
        .filter(|(_, y)| stands_here(f, look, y, town, at))
        .map(|(kind, y)| {
            let a_year = look.facts.recipes[y.recipe].runs_a_year.max(1.0) as f32;
            // As many boats as the plan has, and where it has none a few of the village's own.
            let planned: f64 = year.into_iter().flat_map(|t| &t.work).filter(|w| w.recipe == y.recipe).map(|w| if let WorkPlace::Yard { size, .. } = w.place { size } else { 0.0 }).sum();
            let few = people as f32 * look.given(&FISH_A_HEAD) as f32 / a_year;
            crate::yards::Yard { kind: kind as u16, size: if planned > 0.0 { planned as f32 } else { few }, ..Default::default() }
        })
        .collect();
    // They have nets, ropes and salt for a month, as they always buy them.
    for y in &yards {
        let r = &look.facts.recipes[lay.yards[y.kind as usize].recipe];
        for (g, n) in r.takes.iter().chain(&r.wears) { stores.add(*g, (n * r.runs_a_year) as f32 * y.size / 12.0); }
    }

    // What is in the hands of those who work here, and what lies in the shed. Whoever has just landed has brought what will serve him for some years.
    let on_land = year.into_iter().flat_map(|y| &y.folk).filter(|w| w.lives == board::LivesOn::Land).map(|w| w.hours.land * w.share).sum::<f64>() * people as f64;
    let kit = lay.ids.farmhand.and_then(|t| look.facts.kit_worn(&[(t, on_land / rate::YEAR)]));
    if let Some((good, a_day)) = kit {
        stores.add(good, if new_land { on_land / look.given(&cost::YEAR_HOURS) * look.given(&BROUGHT) } else { a_day * look.given(&SHED_DAYS) } as f32);
    }
    let tf = &mut f.towns[town];
    tf.spades = crate::spades::Spades { a_day: kit.map_or(0.0, |k| k.1 as f32), owed: 0.0, each: kit.and_then(|k| cost::to_have(look, TownId(town as u32), k.0)).unwrap_or(0.0) as f32 };
    tf.yearly = yearly;
    tf.ricks = ricks;
    tf.sows = sows;
    // They have sold here for as long as anybody remembers, and know what a month brings.
    tf.began = Some(look.day - DAYS);
    tf.heads = heads;
    tf.small = small;
    tf.farmed_ha = ha;
    tf.barns = ha / look.given(&BARN_HA) as f32;
    tf.yards = yards;
    // The coin for its hands and for the next quarter day. By the hectare it was three pounds a head where
    // cattle graze on wide land, more than half of all coin, and by March it lay with the landlords.
    let hired: f64 = year.into_iter().flat_map(|y| &y.folk).filter(|w| w.lives == board::LivesOn::Land && w.trade.is_some()).map(|w| w.hours.land * w.share).sum::<f64>() * people as f64;
    let wages = hired * tf.wage as f64 * look.given(&FIRST_COIN);
    // Where nobody holds of a landlord there is no quarter day.
    let rents = if new_land { 0.0 } else { year.map_or(0.0, |y| y.rent.0) / 4.0 };
    tf.first = Some(First { coin: (wages + rents) as f32, stores: stores.0 });
}
