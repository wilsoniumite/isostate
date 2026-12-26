//! The old country on its first day (design page 15).
//!
//! `towns` says where the towns stand and how many people live in them and round them.
//! Ground lies under the plough as far as corn leaves more there than grass, at the prices
//! that stand on the board: far into good land near a town, hardly at all in poor land a day
//! away. Meadows lie where it is damp, commons and pastures on what is left, and woods where
//! nothing else would grow. Then every farmer thinks once about what to sow and what to keep.
//!
//! What those prices have to be is asked before anything is opened ([`Country`]), town by town. A country
//! that has fed itself for centuries has long found out what corn must fetch for enough of it
//! to be sown. If it began with less, half of the ploughland would lie bare in the first
//! spring, and people would starve before the price had told anybody.

use crate::Fields;
use crate::choose;
use crate::given::*;
use crate::ground;
use crate::plot::*;
use crate::prices;
use crate::lay::{HerdLay, Lay, Lends, YardLay};
use crate::soil::{self, SoilRules};
use crate::tools::{self, CARTING, JOBS, PLOUGHING, THRESHING};
use crate::town::*;
use crate::winter;
use base::*;
use board::{LandYear, LiesYear, Look, Opening, Takes, TownYear, Tray, WorkPlace};
use books::BookAct;
use rayon::prelude::*;

pub(crate) fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Fields {
    for t in 0..opening.towns.len() {
        let id = TownId(t as u32);
        tray.book(Party::Farms(id), TAG_OPEN, BookAct::Open { owner: Party::Farms(id), town: id });
    }
    let mut c = Country::draw(look, opening);
    let mut wanted = vec![0.0; look.facts.goods.len()];
    for (g, n) in opening.year.iter().flat_map(|y| &y.land) { wanted[g.index()] += n; }
    // The plan has found what the old fields hold. Without one it is looked for here.
    if opening.holds.is_empty() { for _ in 0..SOILS_ASKED { c.asked(look, 1, &wanted, |_, _| ()); } } else { c.look_round(look); }
    let lies = c.lies(look, 1);
    let (new_land, mouths, people) = (c.new_land, c.mouths, c.people);
    let mut f = c.f;
    for (i, shares) in &lies { if new_land { breaks(&mut f, look, *i, *shares, tray); } else { settle(&mut f, look, *i, *shares, tray); } }
    for (i, _) in &lies { crate::digs::as_ploughed(&mut f, look, *i); }

    // Everybody thinks once, for what to sow and keep and not for changing the ground.
    let farmed_tracts: Vec<usize> = (0..f.farms.len()).filter(|i| farmed(&f.ground[*i]) > 0.0).collect();
    let mut thoughts: Vec<choose::Verdict> = {
        let f = &f;
        let none = |i: usize| choose::Verdict { tract: i, town: f.town_of[i] as usize, plan: [(NONE, 0.0); FIELDS_KEPT], herds: [(NONE, 0.0); BEASTS_KEPT], ..Default::default() };
        farmed_tracts.par_iter().map(|i| choose::think(f, look, *i).unwrap_or_else(|| none(*i))).collect()
    };
    if new_land { for v in &mut thoughts { (v.would, v.own) = (1.0, 1.0); } }
    // And all of them together grow what is wanted, when each house has sown its bread. Without a plan that is all there is to go by.
    if !opening.year.is_empty() { as_wanted(&f, look, &SoilRules::of(look.givens), &mut thoughts, (&mouths, people), &wanted, 1.0); } else {
        let eats = eats_a_hectare(&f, look, &thoughts, &mouths, 1.0);
        for v in &mut thoughts { crate::held::bread_first(&f, v.tract, v.would, eats[v.town] as f32, &mut v.plan); }
    }
    if new_land { for v in &mut thoughts { v.plan = crate::held::eats_first(&f, v.tract); } }
    for v in thoughts { plant(&mut f, look, v.tract, v); }
    // Let for what has been paid for it, and not for what each farmer thinks he could make of it. In 1900 that was
    // twelve times all that anybody earned, and the farms opened with seven million pounds to pay it.
    for (farm, t) in f.farms.iter_mut().zip(&f.town_of) {
        let pays = opening.year.get(*t as usize).map_or(1.0, |y| y.pays_rent) as f32;
        farm.rent *= pays;
        farm.parts.iter_mut().for_each(|p| *p *= pays);
    }
    f.laid = Some(0);
    let eaten = eaten_of_a_harvest(&f, look, people);
    for t in 0..f.towns.len() { store_up(&mut f, look, t, &opening.towns[t], opening.year.get(t), if new_land { None } else { Some(eaten) }); }
    f
}

/// The old country before anybody has ploughed it: for asking whether what its farmers would
/// grow at the prices on the board feeds its people. Nothing of it is kept.
pub struct Country {
    f: Fields,
    /// The tracts that belong to a town.
    tracts: Vec<usize>,
    /// Where the towns stand, and hours of common work to cart a million kilocalories of corn
    /// a kilometre as the crow flies.
    stand: Vec<Spot>,
    cart: f64,
    ground: Taken,
    yields: Vec<(CropId, f64)>,
    /// Nobody has farmed here before, and every field is in the hands of the family that broke it.
    new_land: bool,
    /// People in the villages of each town, who live from the land, and all people of the country.
    mouths: Vec<f64>,
    people: f64,
    /// Hectares that all of them have broken there since they landed ([`Country::broken`]).
    broken: f64,
    /// By town: what there was to do on its land when it was last asked. By that it is known which machines pay there.
    work: Vec<LiesYear>,
}

/// Hectares of ploughland that may be sown, and those that would have to be for all that is wanted.
#[derive(Clone, Copy, Debug, Default)]
struct Taken { may: f64, fields: f64 }

/// One tract in so many is asked when a whole country is, and every one where a few thousand have only just landed.
const ASKED: usize = 5;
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
            f.towns.push(tf);
            for i in first.tracts.iter().map(|t| t.index()) {
                if i >= f.farms.len() || f.farms[i].gone || f.lay.place[i].water { continue; }
                let km = f.lay.place[i].at.far(first.at) / 1000.0 * look.given(&CROW_BENDS);
                f.town_of[i] = t as u32;
                f.farms[i].took = crate::taking::at_first(look, &f.lay, f.farms[i].key, TownId(t as u32));
                f.farms[i].road = Road { tonne: (km * cart) as f32, km: km as f32 };
                tracts.push(i);
            }
        }
        let on_table = cost::eaten_at_home(look.facts);
        let food: Vec<f64> = f.lay.goods.iter().map(|g| on_table[g.index()]).collect();
        // The middle one of all kinds of corn, as for the rent.
        let mut holds: Vec<f64> = corn(&f, look).map(|c| food[f.lay.crops[c].gives[0].0 as usize]).collect();
        holds.sort_by(|a, b| a.total_cmp(b));
        let holds = holds.get(holds.len() / 2).map_or(1.0, |x| x.max(0.1));
        let cart = f.lay.cart_hours * look.given(&CROW_BENDS) / holds;
        // What has long been dug is there for whoever asks what the land bears. It goes by the soil as it lies, before
        // anybody says what the fields hold: the plan and the first day set out from other fields, and have to
        // find the same ditches.
        if !new_land { crate::digs::of_old(&mut f, look, &tracts); }
        // Nobody has taken anything out of new ground yet.
        if new_land { return Country { stand: opening.towns.iter().map(|t| t.at).collect(), f, tracts, cart, ground: Taken::default(), yields: Vec::new(), new_land, mouths: opening.towns.iter().map(|t| t.country_people as f64).collect(), people: opening.towns.iter().map(|t| (t.people + t.country_people) as f64).sum(), broken: 0.0, work: opening.year.iter().map(|y| y.lies).collect() }; }
        // Where the search for what old fields hold sets out: from what the plan has found, if there is one. A
        // field that is sown every year and one that mostly rests both come to a rest of their own, so
        // whoever began the search anew came to another country than the one that was planned.
        let mut found: Vec<Vec<(usize, [f32; 5])>> = vec![Vec::new(); f.towns.len()];
        for (t, holds) in &opening.holds {
            let i = t.index();
            let food = f.soils[i].food;
            let was = [food[0], food[1], food[2], food[0], 1.0];
            if let Some(town) = found.get_mut(f.town_of[i] as usize) { town.push((i, std::array::from_fn(|j| holds[j] / was[j].max(1e-3)))); }
        }
        let worn = look.given(&OLD_FIELDS) as f32;
        // How unlike two tracts are for whoever would plough them.
        let unlike = |a: usize, b: usize| {
            let (p, q) = (&f.lay.place[a], &f.lay.place[b]);
            (p.good - q.good).abs() * 4.0 + (p.slope - q.slope).abs() * 4.0 + (p.wet - q.wet).abs() * 2.0 + (f.farms[a].road.km - f.farms[b].road.km).abs() / 10.0
        };
        let old: Vec<[f32; 5]> = tracts
            .par_iter()
            .map(|i| {
                let was = f.soils[*i].food;
                let like = found[f.town_of[*i] as usize].iter().min_by(|a, b| unlike(*i, a.0).total_cmp(&unlike(*i, b.0)).then(a.0.cmp(&b.0)));
                like.map_or([was[0] * worn, was[1] * worn, was[2] * worn, f.soils[*i].mould, f.soils[*i].sweet], |(_, x)| [was[0] * x[0], was[1] * x[1], was[2] * x[2], was[0] * x[3], if f.lay.place[*i].limy { 1.0 } else { x[4] }])
            })
            .collect();
        for (i, [a, b, c, mould, sweet]) in tracts.iter().zip(old) { (f.soils[*i].food, f.soils[*i].mould, f.soils[*i].sweet) = ([a, b, c], mould, sweet); }
        Country { stand: opening.towns.iter().map(|t| t.at).collect(), f, tracts, cart, ground: Taken::default(), yields: Vec::new(), new_land, mouths: opening.towns.iter().map(|t| t.country_people as f64).collect(), people: opening.towns.iter().map(|t| (t.people + t.country_people) as f64).sum(), broken: 0.0, work: opening.year.iter().map(|y| y.lies).collect() }
    }

    /// One farmer in so many is asked.
    fn every(&self) -> usize { if self.new_land { 1 } else { ASKED } }

    /// What the ground of the tracts that were asked has come to hold ([`Opening::holds`]).
    pub fn holds(&self) -> Vec<(TractId, [f32; 5])> {
        let mut out: Vec<(TractId, [f32; 5])> = self.tracts.iter().step_by(ASKED).map(|i| { let s = &self.f.soils[*i]; (TractId(*i as u32), [s.food[0], s.food[1], s.food[2], s.mould, s.sweet]) }).collect();
        out.sort_unstable_by_key(|h| h.0);
        out
    }

    /// Every town's farms read the board.
    fn look_round(&mut self, look: &Look) {
        let wage = look.given(&cost::given::FIRST_WAGE) as f32;
        for t in 0..self.f.towns.len() {
            let mut tf = std::mem::take(&mut self.f.towns[t]);
            guess(look, &self.f, TownId(t as u32), &mut tf, wage, self.work.get(t));
            self.f.towns[t] = tf;
        }
    }

    /// How every so-manieth tract lies at the prices on the board ([`choose::lies`]).
    fn lies(&self, look: &Look, every: usize) -> Vec<(usize, Lies)> {
        if self.new_land { return self.broken(look, every); }
        let f = &self.f;
        self.tracts.par_iter().step_by(every).map(|i| (*i, choose::lies(f, look, *i))).collect()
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
            (*i, [(PLOUGH, takes * plough), (MEADOW, grass * winter), (PASTURE, grass * (1.0 - winter)), (ORCHARD, 0.0)])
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

    /// The goods of the land of which there is as much as the ground bears for them, and which are as dear as
    /// makes that enough: all that beasts give, living and killed, and what comes beside corn; hay, and
    /// what grows on trees. The more they fetch the more ground goes to them ([`choose::lies`]). Corn is
    /// not among them, for one rent holds for all of it, nor beasts themselves, which cost their keep or what
    /// they are killed for ([`Country::killed_for`]).
    pub fn by_the_ground(&self) -> Vec<GoodId> {
        let lay = &self.f.lay;
        let sown = |k: u16| lay.crops.iter().any(|c| c.cover == PLOUGH && c.gives.first().is_some_and(|g| g.0 == k)) || lay.herds.iter().any(|h| h.good == k);
        let comes = lay.crops.iter().flat_map(|c| &c.gives).chain(lay.herds.iter().flat_map(|h| h.gives.iter().chain(&h.killed).chain(&h.calf))).map(|g| g.0);
        let mut out: Vec<GoodId> = comes.filter(|k| !sown(*k)).map(|k| lay.goods[k as usize]).collect();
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

    /// Tonnes of each crop on a hectare of the ground here, as it is after centuries under the plough:
    /// on the better half of what bears it. Nought for what was not asked about.
    pub fn yields(&self) -> &[(CropId, f64)] { &self.yields }

    /// How many times the ploughland that there is at these prices would be wanted for what the country
    /// sows, when it was last asked.
    pub fn crowded(&self) -> f64 { (self.ground.fields / self.ground.may.max(1e-9)).clamp(0.05, 20.0) }

    /// What a million kilocalories should fetch in each town, in hours, when it has fetched
    /// `worth` and so much was `grown` there, and so much was wanted (`eats`) by all who eat, brew
    /// and feed.
    ///
    /// Where the land round about does not feed the people corn gets dearer, until worse fields
    /// are sown too, but never dearer than what it costs next door and the way from there. Every
    /// town feels what the others lack and have to spare, and the less the more of its price the
    /// way eats up. So corn is cheap in the good land and dear at the edge, as it was before there
    /// were railways, and the edge begins as a buyer whom somebody has reckoned with.
    ///
    /// `pace` says how far to go at once: at 1 not much more than a third more or less.
    pub fn next_worth(&self, worth: &[f64], grown: &[f64], eats: &[f64], pace: f64) -> Vec<f64> {
        const MOST: f64 = 1.2;
        // Corn is sent as far as the way takes a tenth of its price, and little of it farther.
        const SENT: f64 = 0.1;
        let towns = worth.len();
        let way = |a: usize, b: usize| self.stand[a].far(self.stand[b]) / 1000.0 * self.cart;
        // Beside what the whole country lacks or has too much of: that all feel alike.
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
        next
    }

    /// What the land of each town gives in a usual year at the prices on the board, the hours it
    /// takes when the teams have done their part, what those eat and wear out, and its rent.
    /// The farms grow what is `wanted` in the whole country, measures of each good, and not what
    /// each thought best for himself: between farmers and those who buy of them it has long been
    /// found out how much of everything there is a market for ([`as_wanted`]). One farmer in some
    /// answers for the others.
    pub fn year(&mut self, look: &Look, wanted: &[f64]) -> Vec<LandYear> {
        let every = self.every();
        let rules = SoilRules::of(look.givens);
        let live = look.given(&YOUNG_LIVE) as f32;
        let again = look.given(&SAME_AGAIN);
        let farmhand = self.f.lay.ids.farmhand;
        let kill = look.given(&KILL_HOURS);
        let straw = look.facts.good("straw");
        let (sow_days, opens) = (look.given(&SOW_DAYS) as i32, (look.given(&OPENS_AHEAD) as i32 / 30).max(1));
        let draws: Vec<bool> = self.f.lay.goods.iter().map(|g| draws(look.facts, *g)).collect();
        let ha_of = |g: &Ground| crate::held::fields_of(g) as f64;
        // By town: goods in the order of the land's, hours of hands, goods of any kind that are
        // used up, and rent.
        // And the hay that its own beasts eat.
        // Last of all hectares of fields, and those in the hands of families.
        type One = (usize, Vec<f64>, f64, Vec<(GoodId, f64)>, f64, f64, [f64; 2], LiesYear);
        let each: Vec<One> = self.asked(look, every, wanted, |f, v| {
            let (i, lay) = (v.tract, &f.lay);
            let (g, level) = (&f.ground[i], lay.place[i].level);
            let tf = &f.towns[v.town];
            let works = f.farms[i].works(tilled(g));
            let mut gives = vec![0.0f64; lay.goods.len()];
            let mut jobs = [0.0f64; JOBS];
            // When each of them is to be done.
            let mut when = [[0.0f64; 12]; JOBS];
            let month = |day: i32| (day.rem_euclid(DAYS) * 12 / DAYS) as usize;
            let mut lies = LiesYear { plough: g[PLOUGH] as f64, sown: v.plan.iter().filter(|p| p.0 != NONE).map(|p| (p.1 * g[PLOUGH]) as f64).sum(), meadow: g[MEADOW] as f64, grass: (g[PASTURE] + g[COMMON]) as f64, trees: g[ORCHARD] as f64, ..LiesYear::default() };
            // A family with a few strips takes longer over each of them.
            let longer = 1.0 + v.would as f64 * look.given(&SMALL_HOURS);
            let sown = v.plan.iter().filter(|p| p.0 != NONE).map(|(c, share)| (*c, (share * g[PLOUGH]) as f64, 1.0 - again * *share as f64));
            let grass = v.hay.map(|c| (c, g[MEADOW] as f64, 1.0));
            let trees = v.trees.map(|c| (c, g[ORCHARD] as f64, 1.0));
            for (c, ha, less) in sown.chain(grass).chain(trees) {
                let crop = &lay.crops[c as usize];
                let tonnes = soil::bears(&rules, lay, i, works, &f.soils[i], c as usize, tf.yields[c as usize] as f64).tonnes * less * ha;
                for (k, n) in crop.leaves(tonnes, ha) { gives[k as usize] += n; }
                let (_, [sow, reap]) = lay.crop_at(i, c as usize);
                let (sow, reap, grows) = (sow as i32, reap as i32, (days_between(sow, reap) / 30).max(1));
                // A heavy crop takes longer to bring in than a thin one, and to thresh, as in the weeks of life.
                let full = if ha > 0.0 { tonnes / ha / (crop.yields as f64).max(1e-6) } else { 0.0 };
                for job in 0..JOBS {
                    let heavy = match job { THRESHING => full, tools::REAPING | tools::LIFTING | tools::PICKING | tools::HAYING => 0.4 + 0.6 * full, _ => 1.0 };
                    let hours = crop.hours[job] as f64 * ha * heavy * longer;
                    jobs[job] += hours;
                    match job {
                        // Ground is opened in the months before its sowing, as in the weeks of the year.
                        PLOUGHING => (0..opens).for_each(|m| when[job][month(sow - sow_days / 2 - m * 30)] += hours / opens as f64),
                        tools::SOWING => when[job][month(sow)] += hours,
                        THRESHING => (0..4).for_each(|m| when[job][month(reap + 15 + m * 30)] += hours / 4.0),
                        tools::WEEDING | tools::WATERING => (0..grows).for_each(|m| when[job][month(sow + m * 30)] += hours / grows as f64),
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
            let (mut corn, mut hay) = (0.0f64, 0.0f64);
            for (h, heads) in v.herds.iter().filter(|h| h.0 != NONE) {
                let herd = &lay.herds[*h as usize];
                jobs[tools::BEASTS] += (herd.hours * heads) as f64;
                for (k, n) in &herd.gives { gives[*k as usize] += (n * heads) as f64; }
                let grown = (heads * herd.young * live) as f64;
                for (k, n) in &herd.calf { gives[*k as usize] += (heads * (herd.born - herd.young) * live * n) as f64; }
                // What is bred to draw or to be ridden goes to whoever wants it, but for those that take the place of the old mares, whom nobody puts before a cart any more. The
                // others are killed in the yard when they are grown.
                if draws[herd.good as usize] {
                    let old = (heads / herd.life) as f64;
                    gives[herd.good as usize] += (grown - old).max(0.0);
                    for (k, n) in &herd.killed { gives[*k as usize] += old.min(grown) * *n as f64; }
                } else if herd.killed.is_empty() { gives[herd.good as usize] += grown; } else {
                    for (k, n) in &herd.killed { gives[*k as usize] += grown * *n as f64; }
                    jobs[tools::OTHER] += grown * herd.weight as f64 * kill;
                }
                corn += (heads * herd.eats * (1.0 - herd.grass)) as f64;
                hay += (heads * herd.eats * herd.grass * lay.place[i].winter) as f64;
            }
            let (mut hands, mut used) = (0.0, Vec::new());
            // In winter they stand in the straw and eat of it, and hay with it.
            let mut eaten = 0.0;
            if let Some(k) = lay.ids.hay {
                eaten = (hay * (1.0 - look.given(&STRAW_FED))).min(gives[k as usize]);
                gives[k as usize] -= eaten;
                if let Some(s) = straw {
                    let feeds = lay.rough.iter().find(|f| lay.goods[f.0 as usize] == s).map_or(1.0, |f| f.1 as f64);
                    used.push((s, hay * look.given(&STRAW_FED) / feeds));
                }
            }
            // Corn for the beasts, most of what costs least here: no two farmers have the same in the
            // bin.
            if corn > 0.0 {
                let costs: Vec<(u16, f64, f64)> = lay.corn.iter().filter(|c| tf.price(c.0) > 0.0).map(|(k, dry)| (*k, *dry as f64, tf.price(*k) / *dry as f64)).collect();
                let least = costs.iter().map(|c| c.2).fold(f64::INFINITY, f64::min);
                let part = |each: f64| maths::pow(least / each, look.given(&FEEDS_BY_PRICE));
                let all: f64 = costs.iter().map(|c| part(c.2)).sum();
                for (k, dry, each) in costs { used.push((lay.goods[k as usize], corn / dry * part(each) / all)); }
            }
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
                    used.extend(h.burns.iter().map(|(good, n)| (*good, runs * *n as f64)));
                    if let Some((good, n, _)) = tf.turns.filter(|_| h.kwh > 0.0) { used.push((good, runs * (h.kwh * n) as f64)); }
                }
                spread(hands, &mut lies);
            }
            lies.own = v.would as f64 * ha_of(g);
            // And what is bought for the ground out of a sack.
            for (n, good) in [(0, lay.ids.lime), (1, lay.ids.fertiliser)] { if let Some(good) = good.filter(|_| v.feeds[n] > 0.0) { used.push((good, v.feeds[n] as f64 * if n == 0 { 1.0 / look.given(&SOURS_YEARS) } else { 1.0 })); } }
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
            out[town].rent += rent * every as f64;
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
        let yards: Vec<Vec<(RecipeId, f64)>> = (0..out.len()).map(|t| lay.yards.iter().filter(|y| stands_here(&self.f, look, y, t, self.stand[t])).map(|y| (y.recipe, catch[t] / (y.gives[0].1 as f64).max(1e-6))).collect()).collect();
        for (((((year, (gives, used, hands)), yards), own), tf), grows) in out.iter_mut().zip(sums).zip(yards).zip(fields).zip(&self.f.towns).zip(grows) {
            year.gives = gives.into_iter().enumerate().filter(|g| g.1 > 0.0).map(|(k, n)| (lay.goods[k], n)).collect();
            year.takes = Takes {
                goods: used.into_iter().enumerate().filter(|g| g.1 > 0.0).map(|(g, n)| (GoodId::new(g), n)).collect(),
                hours: farmhand.map(|t| (t, hands)).into_iter().collect(),
            };
            year.yards = yards;
            year.grows_m3 = grows;
            year.own = own[1] / own[0].max(1e-9);
            // Laid out as in life: of what families hold so large a part is let to them ([`crate::held`]).
            year.owned = year.rent * year.own * (1.0 - tf.let_share as f64);
            year.lies.leaves = year.rent / year.lies.farmed().max(1e-6);
            year.felled = felled.iter().filter_map(|(k, hours)| Some((lay.goods[(*k)? as usize], *hours))).collect();
            year.wood_m3 = [(lay.ids.timber, 1.0), (lay.ids.firewood, 1.0 / choose::WOOD_T_M3 as f64)].iter().filter_map(|(k, m3)| Some((lay.goods[(*k)? as usize], *m3))).collect();
        }
        self.work = out.iter().map(|y| y.lies).collect();
        out
    }

    /// Lets every so-manieth farmer think at the prices on the board, with his land laid out as
    /// it would then be, and tells what one would know of each. What his ground holds goes half
    /// of the way to what it would hold after centuries of that ([`old_ground`]).
    fn asked<T: Send>(&mut self, look: &Look, every: usize, wanted: &[f64], tells: impl Fn(&Fields, &choose::Verdict) -> T + Sync) -> Vec<T> {
        self.look_round(look);
        let lies = self.lies(look, every);
        let new_land = self.new_land;
        let f = &mut self.f;
        let before: Vec<Ground> = lies.iter().map(|(i, _)| f.ground[*i]).collect();
        for (i, shares) in &lies {
            for (cover, ha) in covers(f, *i, *shares) {
                f.ground[*i][cover] += ha;
                f.ground[*i][WILD] -= ha;
            }
        }
        let rules = SoilRules::of(look.givens);
        let (told, ground, bears): (Vec<(usize, Soil, T)>, Taken, _) = {
            let f = &*f;
            let mut minds: Vec<choose::Verdict> = lies.par_iter().filter_map(|(i, _)| choose::think(f, look, *i)).map(|v| if new_land { choose::Verdict { would: 1.0, own: 1.0, ..v } } else { v }).collect();
            // The tables of the plan buy all that they eat, so nobody has sown bread of his own in it.
            let (ground, bears) = as_wanted(f, look, &rules, &mut minds, (&[], 0.0), wanted, every as f64);
            // Whoever has just broken his ground sows what feeds him, as on every claim, and thinks of tobacco when he has bread.
            if new_land { for v in &mut minds { v.plan = crate::held::eats_first(f, v.tract); } }
            // New ground holds what it has always held.
            let holds = |v: &choose::Verdict| if new_land { f.soils[v.tract].clone() } else { old_ground(f, look, &rules, v) };
            (minds.par_iter().map(|v| (v.tract, holds(v), tells(f, v))).collect(), ground, bears)
        };
        for ((i, _), ground) in lies.iter().zip(before) { f.ground[*i] = ground; }
        self.ground = ground;
        self.yields = bears;
        if new_land { self.broken = self.wants_broken(look) * maths::sqrt(self.crowded().clamp(0.25, 4.0)); }
        let f = &mut self.f;
        told.into_iter()
            .map(|(i, holds, told)| {
                let soil = &mut f.soils[i];
                for (x, old) in soil.food.iter_mut().zip(holds.food) { *x += (old - *x) * 0.5; }
                soil.mould += (holds.mould - soil.mould) * 0.5;
                soil.sweet = holds.sweet;
                told
            })
            .collect()
    }
}

/// So many times as much, or so small a part of it, is thought of at one time when more or less is wanted.
const AT_ONCE: f64 = 4.0;

/// Hectares of a crop, about a square centimetre, that are no field any more. Of two crops that give the same the dearer
/// was once wanted on 5e-320 of a hectare. A part of that is nothing at all, and nothing divided by nothing went
/// through the whole plan: no price was left in a country of 1990.
const A_PATCH: f64 = 1e-8;

/// Million kilocalories that the families of each town eat in a year for each hectare of ploughland that they work.
fn eats_a_hectare(f: &Fields, look: &Look, minds: &[choose::Verdict], mouths: &[f64], each: f64) -> Vec<f64> {
    let mut theirs = vec![0.0f64; f.towns.len()];
    for v in minds { theirs[v.town] += (v.would * f.ground[v.tract][PLOUGH]) as f64 * each; }
    theirs.iter().enumerate().map(|(t, ha)| if *ha > 0.1 { mouths.get(t).map_or(0.0, |n| n * look.given(&cost::EATS) / ha) } else { 0.0 }).collect()
}

/// Million kilocalories that a tonne of a crop comes to in the house of whoever has reaped it and taken off the seed.
fn fills_a_tonne(lay: &Lay, c: u16) -> f64 {
    let crop = &lay.crops[c as usize];
    (lay.feeds[c as usize] * crop.yields) as f64 / crop.leaves_main(crop.yields as f64, 1.0).max(1e-6)
}

/// What families sow before anything else: the bread of their own house until the next harvest, and the seed for it
/// ([`crate::held::bread_first`]). So large parts of all the ploughland of each farm, of the two kinds of corn that feed them best for
/// their work there, by what the ground bears. The old country was once laid out after nothing but what its tables wanted.
/// They wanted oil, bacon and sugar for a year in which every mill and salting house runs, and when those stood still the
/// families had sown no bread.
fn own_bread(f: &Fields, look: &Look, minds: &[choose::Verdict], yields: &[Vec<f64>], mouths: &[f64], each: f64) -> Vec<[(u16, f32); 2]> {
    let eats = eats_a_hectare(f, look, minds, mouths, each);
    minds.iter().zip(yields).map(|(v, y)| {
        let mut out = [(NONE, 0.0); 2];
        let fills = |c: u16| y[c as usize] * fills_a_tonne(&f.lay, c);
        let kinds: Vec<u16> = crate::held::best_food(&f.lay, v.tract).into_iter().map(|c| c.1).filter(|c| fills(*c) > 0.0).take(2).collect();
        for (slot, c) in out.iter_mut().zip(&kinds) { *slot = (*c, v.would * (eats[v.town] / fills(*c)).min(crate::held::FED_FROM as f64) as f32 / kinds.len() as f32); }
        out
    }).collect()
}

/// Turns what each farmer thought best for himself into what the country lives on. What families eat of
/// their own they sow first ([`own_bread`]; `mouths` says how many they are in each town, and how many people there are in all). They
/// buy so much less, and of everything that is eaten so much less is asked of the other fields: the towns want what they
/// want. The other fields go to the crops by how many hectares of each are still wanted, to each farm those that bear best there; if
/// there is not ground enough for all, each has so much less. Of every herd that grazes there are so
/// much more or fewer, on all farms alike and no more than find grass, until as much comes of them as
/// is wanted. Pigs and hens beyond those that live on what falls off a farm make up what the grass
/// cannot.
/// `each` says for how many farms one of these answers. Tells how many times the ground that there
/// is would be wanted for all of it, and what each crop bears here.
///
/// Left to themselves on one morning they would all sow the crop that pays a hundredth more.
fn as_wanted(f: &Fields, look: &Look, rules: &SoilRules, minds: &mut [choose::Verdict], mouths: (&[f64], f64), wanted: &[f64], each: f64) -> (Taken, Vec<(CropId, f64)>) {
    let lay = &f.lay;
    let again = look.given(&SAME_AGAIN);
    let live = look.given(&YOUNG_LIVE);
    let want: Vec<f64> = lay.goods.iter().map(|g| wanted[g.index()] / each).collect();
    let crops = lay.crops.len();
    // Tonnes of each crop on a hectare of each farm.
    let yields: Vec<Vec<f64>> = minds
        .par_iter()
        .map(|v| {
            let works = f.farms[v.tract].works(tilled(&f.ground[v.tract]));
            (0..crops).map(|c| if matches!(lay.crops[c].cover, PLOUGH | ORCHARD) && f.towns[v.town].crops[c] { lay.crops[c].leaves_main(soil::bears(rules, lay, v.tract, works, &f.soils[v.tract], c, f.towns[v.town].yields[c] as f64).tonnes, 1.0) } else { 0.0 }).collect()
        })
        .collect();
    let ha = |v: &choose::Verdict| f.ground[v.tract][PLOUGH] as f64;
    // How many hectares each crop would take, and what of them is still to be found a field. If it
    // is more than there is, each has so much less.
    let mean = |c: usize| {
        let mut list: Vec<f64> = yields.iter().map(|y| y[c]).filter(|t| *t > 0.0).collect();
        list.sort_by(f64::total_cmp);
        let half = &list[list.len() / 2..];
        half.iter().sum::<f64>() / half.len().max(1) as f64
    };
    let usual: Vec<f64> = (0..crops).map(mean).collect();
    let mut to_sow: Vec<f64> = (0..crops).map(|c| if usual[c] > 0.0 { want[lay.crops[c].gives[0].0 as usize] / (usual[c] * lay.crops[c].gives[0].1 as f64) } else { 0.0 }).collect();
    // Of several that give the same the one that bears most for its ground is the one that is sown,
    // more or less.
    for g in 0..want.len() {
        let same: Vec<usize> = (0..crops).filter(|c| to_sow[*c] > 0.0 && lay.crops[*c].gives[0].0 as usize == g).collect();
        let least = same.iter().map(|c| to_sow[*c]).fold(f64::INFINITY, f64::min);
        let part = |c: usize| maths::pow(least / to_sow[c], 4.0);
        let all: f64 = same.iter().map(|c| part(*c)).sum();
        for (c, n) in same.iter().map(|c| (*c, to_sow[*c] * part(*c) / all)).collect::<Vec<_>>() { to_sow[c] = if n > A_PATCH { n } else { 0.0 }; }
    }
    // So much on the best of the land. But where nearly all of it is sown the poor land is too, so each
    // crop takes as many fields as it needs at what those bear on the whole.
    let whole = |c: usize| {
        let (tonnes, ground) = minds.iter().zip(&yields).filter(|(_, y)| y[c] > 0.0).fold((0.0, 0.0), |s, (v, y)| (s.0 + y[c] * ha(v), s.1 + ha(v)));
        if ground > 0.0 && tonnes > 0.0 { usual[c] * ground / tonnes } else { 1.0 }
    };
    let takes = |cover: usize, to_sow: &[f64]| (0..crops).filter(|c| to_sow[*c] > 0.0 && lay.crops[*c].cover == cover).map(|c| to_sow[c] * whole(c)).sum::<f64>();
    let bread = own_bread(f, look, minds, &yields, mouths.0, each);
    // Hectares of the usual kind that so large a part of a farm comes to under one crop. The more of a farm one crop has the
    // less it bears there.
    let bears = |field: f64, y: &[f64], c: usize, share: f64| share * field * y[c] * (1.0 - again * share) / usual[c];
    // Million kilocalories that they sow for themselves, and hectares of the usual kind; and what is asked of all fields that comes on
    // a table at last. Their part of that, by heads, is what their own bread takes the place of.
    let (mut fills, mut theirs) = (0.0f64, vec![0.0f64; crops]);
    for ((v, y), own) in minds.iter().zip(&yields).zip(&bread) {
        for (c, share) in own.iter().filter(|b| b.0 != NONE) {
            let ha = bears(ha(v), y, *c as usize, *share as f64);
            theirs[*c as usize] += ha;
            fills += ha * usual[*c as usize] * fills_a_tonne(lay, *c);
        }
    }
    let on_table = cost::food_in(look.facts);
    let feeds = |c: usize| on_table[lay.goods[lay.crops[c].gives[0].0 as usize].index()];
    let asked: f64 = (0..crops).filter(|c| to_sow[*c] > 0.0 && lay.crops[*c].cover == PLOUGH).map(|c| to_sow[c] * usual[c] * lay.crops[c].gives[0].1 as f64 * feeds(c)).sum();
    let part = (mouths.0.iter().sum::<f64>() / mouths.1.max(1.0)).min(1.0);
    let less_bought = if asked > 0.0 { (fills / asked).min(part) } else { 0.0 };
    for c in (0..crops).filter(|c| lay.crops[*c].cover == PLOUGH && feeds(*c) > 0.0) { to_sow[c] *= 1.0 - less_bought; }
    let fields = takes(PLOUGH, &to_sow) + (0..crops).map(|c| theirs[c] * whole(c)).sum::<f64>();
    let would_take = fields;
    // Of the ploughland so much can be sown as the farmers' own rule lets them: the more is hoed, the
    // less has to rest.
    let ploughed: f64 = minds.iter().map(ha).sum();
    let hoed: f64 = (0..crops).filter(|c| lay.crops[*c].cover == PLOUGH && lay.crops[*c].rests).map(|c| (to_sow[c] + theirs[c]) * whole(c)).sum();
    let hoed = hoed / fields.max(ploughed).max(1e-9);
    let may: f64 = minds.iter().map(|v| ha(v) * (1.0 - choose::lies_fallow(look, &f.towns[v.town], hoed, (fields / ploughed.max(1e-9)).min(1.0)))).sum();
    let mut order: Vec<usize> = (0..minds.len()).collect();
    order.sort_by_key(|n| (look.chance.who(key_of("old fields")).nth(minds[*n].tract as i64).draw(), *n));
    // One kind of tree to a farm, and it stands for a lifetime.
    for n in &order {
        let (v, y) = (&mut minds[*n], &yields[*n]);
        let calls = |c: usize| to_sow[c] * maths::pow(y[c] / usual[c].max(1e-9), 2.0);
        let orchard = f.ground[v.tract][ORCHARD] as f64;
        let tree = (0..crops).filter(|c| orchard > 0.0 && lay.crops[*c].cover == ORCHARD && calls(*c) > 0.0).max_by(|a, b| calls(*a).total_cmp(&calls(*b)).then(b.cmp(a)));
        v.trees = tree.map(|c| c as u16);
        if let Some(c) = tree { to_sow[c] = (to_sow[c] - orchard * y[c] / usual[c]).max(0.0); }
    }
    // The fields, each farm so large a part of its ploughland: the crops that are still wanted most and
    // bear best there. Tells what of each is left unsown.
    type Sown = Vec<[(u16, f32); FIELDS_KEPT]>;
    let share_out = |full: f64, less: f64| -> (Sown, Vec<f64>) {
        let mut left: Vec<f64> = to_sow.iter().map(|n| n * less).collect();
        let mut plans: Sown = vec![[(NONE, 0.0); FIELDS_KEPT]; minds.len()];
        for n in &order {
            let (v, y, own) = (&minds[*n], &yields[*n], &bread[*n]);
            let field = ha(v);
            if field <= 0.0 { continue; }
            let full = (full - own.iter().map(|b| b.1 as f64).sum::<f64>()).max(0.0);
            let has = |c: usize| own.iter().find(|b| b.0 as usize == c).map_or(0.0, |b| b.1 as f64);
            let mut best: Vec<(f64, usize)> = (0..crops).filter(|c| lay.crops[*c].cover == PLOUGH && left[*c] > A_PATCH && y[*c] > 0.0).map(|c| (left[c] * maths::pow(y[c] / usual[c], 2.0), c)).collect();
            best.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            best.truncate(FIELDS_KEPT);
            let all: f64 = best.iter().map(|b| b.0).sum();
            for (slot, (part, c)) in plans[*n].iter_mut().zip(best) {
                // No more than is still wanted of it.
                let more = |share: f64| bears(field, y, c, has(c) + share) - bears(field, y, c, has(c));
                let share = part / all * full;
                let share = share * (left[c] / more(share).max(1e-9)).min(1.0);
                left[c] = (left[c] - more(share)).max(0.0);
                *slot = (c as u16, share as f32);
            }
            // Their bread stands beside what else is sown of the same corn, or takes the place of what least is sown of.
            for (c, share) in own.iter().filter(|b| b.0 != NONE && b.1 > 0.0) {
                let of_bread = |p: &(u16, f32)| own.iter().any(|b| b.0 == p.0 && b.0 != NONE);
                let plan = &mut plans[*n];
                let at = plan.iter().position(|p| p.0 == *c).or_else(|| plan.iter().position(|p| p.0 == NONE)).or_else(|| (0..FIELDS_KEPT).filter(|m| !of_bread(&plan[*m])).min_by(|a, b| plan[*a].1.total_cmp(&plan[*b].1)));
                if let Some(at) = at { plan[at] = (*c, share + plan[at].1); }
            }
        }
        (plans, left)
    };
    // How large a part that has to be is found by trying: each crop goes to the ground where it bears
    // best, so no mean over all fields says beforehand how many hectares it takes. If all that may be sown
    // is sown and does not bear enough, each crop has so much less. What finds no ground that suits it is
    // short by itself, and nobody sows less wheat because there is no rice.
    let most = may / ploughed.max(1e-9);
    let whole: f64 = (0..crops).filter(|c| lay.crops[*c].cover == PLOUGH).map(|c| to_sow[c]).sum();
    let grows = |left: &[f64]| 1.0 - (0..crops).filter(|c| lay.crops[*c].cover == PLOUGH).map(|c| left[c]).sum::<f64>() / whole.max(1e-9);
    let (all_sown, left) = share_out(most, 1.0);
    let part_of_it = grows(&left).clamp(0.01, 1.0);
    let sown: f64 = minds.iter().zip(&all_sown).map(|(v, plan)| plan.iter().map(|p| p.1 as f64).sum::<f64>() * ha(v)).sum();
    let less = if sown > NEARLY_ALL * may { part_of_it } else { 1.0 };
    let far_too_few = sown >= NEARLY_ALL * may && would_take > AT_ONCE * ploughed;
    let (mut lo, mut full) = (0.0, most);
    if less >= 1.0 {
        for _ in 0..8 {
            let middle = 0.5 * (lo + full);
            if grows(&share_out(middle, 1.0).1) >= NEARLY_ALL * part_of_it { full = middle } else { lo = middle }
        }
    }
    let plans = share_out(full, less).0;
    for (v, plan) in minds.iter_mut().zip(plans) { v.plan = plan; }
    // Herds that nobody thought of, on the farms with grass for them.
    let one_gives = |herd: &HerdLay| -> Vec<(usize, f64)> {
        let grown = herd.young as f64 * live;
        // And those that are not brought up are veal.
        let small = (herd.born - herd.young) as f64 * live;
        let alive = herd.gives.iter().map(|g| (g.0 as usize, g.1 as f64)).chain(herd.calf.iter().map(|g| (g.0 as usize, small * g.1 as f64)));
        // Of those that draw some take the place of the old ones, as in [`Country::year`]. As long as all were taken to be for sale the old country had a third
        // too few mares, and lost a tenth of its horses in every year.
        if draws(look.facts, lay.goods[herd.good as usize]) { return alive.chain([(herd.good as usize, (grown - 1.0 / herd.life as f64).max(0.0))]).collect(); }
        if herd.killed.is_empty() { return alive.chain([(herd.good as usize, grown)]).collect(); }
        alive.chain(herd.killed.iter().map(|g| (g.0 as usize, grown * g.1 as f64))).collect()
    };
    // Asked for every herd of every farm in every round, and always the same.
    let of_kinds: Vec<(HerdId, Vec<(usize, f64)>)> = lay.herds.iter().map(|h| (h.id, one_gives(h))).collect();
    let gives = |herd: &HerdLay| -> Vec<(usize, f64)> { of_kinds.iter().find(|k| k.0 == herd.id).map_or_else(Vec::new, |k| k.1.clone()) };
    // A beast has to live through the winter as well: as many as the hay and straw of the farm will
    // carry to the next grass, with what its neighbours have to spare.
    let carries = winter::first(f, look, rules, minds);
    // Grass in summer on the pasture and the common of a farm, and on stubble and mown meadows.
    let grass = |v: &choose::Verdict| {
        let g = &f.ground[v.tract];
        (g[PASTURE] + g[COMMON] + 0.2 * g[PLOUGH] + 0.3 * g[MEADOW]) as f64 * lay.place[v.tract].grass as f64 * look.given(&GRASS_EATEN) * carries[v.tract] as f64
    };
    let grazes = |v: &choose::Verdict, herd: &HerdLay| (herd.eats * herd.grass) as f64 * (1.0 - lay.place[v.tract].winter as f64).max(0.1);
    for (h, herd) in lay.herds.iter().enumerate() {
        // By what most of its worth is in.
        let worth = |g: &(usize, f64)| g.1 * f.towns.first().map_or(0.0, |t| t.price(g.0 as u16));
        let Some((main, each_gives)) = gives(herd).into_iter().max_by(|a, b| worth(a).total_cmp(&worth(b)).then(b.0.cmp(&a.0))) else { continue };
        let kept: f64 = minds.iter().flat_map(|v| &v.herds).filter(|x| x.0 as usize == h).map(|x| x.1 as f64).sum();
        if want[main] <= 0.0 || kept * each_gives > 0.7 * want[main] { continue; }
        for v in minds.iter_mut().filter(|v| f.towns[v.town].herds[h] && choose::suits(&lay.place[v.tract], herd)) {
            if v.herds.iter().any(|x| x.0 as usize == h) { continue; }
            // Where there is room for no more kinds one farmer in some breeds them instead.
            if (v.tract + h) % IN_SOME == 0 && let Some(slot) = v.herds.iter_mut().filter(|s| s.0 != NONE).min_by(|a, b| (a.1 * lay.herds[a.0 as usize].eats).total_cmp(&(b.1 * lay.herds[b.0 as usize].eats))) { slot.0 = NONE; }
            let few = (0.02 * grass(v) / grazes(v, herd).max(0.05)).min(0.05 * farmed(&f.ground[v.tract]) as f64) as f32;
            if let Some(slot) = v.herds.iter_mut().find(|s| s.0 == NONE).filter(|_| few > 0.0) { *slot = (h as u16, few); }
        }
    }
    // What pigs and hens find about a farm by themselves, in heads.
    let scraps = |v: &choose::Verdict, herd: &HerdLay| { let g = &f.ground[v.tract]; look.given(&SCRAPS_T) * (g[PLOUGH] + 0.3 * g[WOOD]) as f64 / ((herd.eats * (1.0 - herd.grass)) as f64).max(1e-3) };
    let sheds: Vec<bool> = lay.herds.iter().map(|h| h.shed).collect();
    // What a beast is kept for is what most can be lived on of it, and not the lard when lard is dear.
    let food = cost::eaten_at_home(look.facts);
    let mains: Vec<Option<(usize, f64)>> = lay.herds.iter().map(|herd| {
        let feeds = |g: &(usize, f64)| g.1 * food[lay.goods[g.0].index()];
        gives(herd).into_iter().max_by(|a, b| feeds(a).total_cmp(&feeds(b)).then(b.0.cmp(&a.0)))
    }).collect();
    let out_of = |k: &(u16, f32), tonnes: f64| (k.0 as usize, tonnes * k.1 as f64);
    let pays: Vec<f64> = (0..lay.herds.len()).map(|h| if sheds[h] { pays_in_sheds(f, look, minds, h) } else { 0.0 }).collect();
    let mut taken = Taken::default();
    // So much of his ploughland each may sow, by what he hoes himself.
    let most = |v: &choose::Verdict| {
        let sown: f32 = v.plan.iter().map(|p| p.1).sum();
        let hoed: f32 = v.plan.iter().filter(|p| p.0 != NONE && lay.crops[p.0 as usize].rests).map(|p| p.1).sum();
        1.0 - choose::lies_fallow(look, &f.towns[v.town], (hoed / sown.max(1.0)) as f64, sown.min(1.0) as f64) as f32
    };
    for round in 0..FITTED {
        // What all of it comes to now.
        let mut has = vec![1e-9f64; want.len()];
        let mut of_sheds = vec![0.0f64; want.len()];
        for (v, y) in minds.iter().zip(&yields) {
            for (c, share) in v.plan.iter().filter(|p| p.0 != NONE) {
                let tonnes = *share as f64 * ha(v) * y[*c as usize] * (1.0 - again * *share as f64);
                for g in &lay.crops[*c as usize].gives { let (k, n) = out_of(g, tonnes); has[k] += n; }
            }
            for (h, heads) in v.herds.iter().filter(|h| h.0 != NONE) {
                for (k, n) in gives(&lay.herds[*h as usize]) {
                    has[k] += n * *heads as f64;
                    if sheds[*h as usize] { of_sheds[k] += n * *heads as f64; }
                }
            }
        }
        // The grass comes first: until the last round what sties give is not counted for the herds.
        let last = round + 1 == FITTED;
        let lacks: Vec<f64> = want.iter().zip(has.iter().zip(&of_sheds)).map(|(w, (h, s))| (w / if last { *h } else { (h - s).max(1e-9) }).clamp(1.0 / AT_ONCE, AT_ONCE)).collect();
        // Of a crop by its main thing, of a herd by all that it gives, each by what it is worth.
        let of_crop: Vec<f64> = lay.crops.iter().map(|c| lacks[c.gives[0].0 as usize]).collect();
        let of_herd: Vec<f64> = lay
            .herds
            .iter()
            .map(|herd| {
                let all = gives(herd);
                let worth = |k: usize| f.towns.first().map_or(0.0, |t| t.price(k as u16));
                let (sum, whole) = all.iter().fold((0.0, 0.0), |s, (k, n)| (s.0 + n * worth(*k) * maths::ln(lacks[*k]), s.1 + n * worth(*k)));
                if whole > 0.0 { maths::exp(sum / whole) } else { 1.0 }
            })
            .collect();
        if round + 1 == FITTED {
            // The fields by those that are sown, each so many times as more is wanted of what it bears. What
            // the best land would take for it would say too little where the poor land is sown as well.
            let sown = |v: &choose::Verdict| -> f64 { v.plan.iter().filter(|p| p.0 != NONE).map(|p| p.1 as f64 * of_crop[p.0 as usize]).sum::<f64>() * ha(v) };
            let fields: f64 = minds.iter().map(sown).sum();
            // Where hardly anything lies under the plough there is nothing to go by, and a country without a
            // field would seem to have as many as it wants: 480,000 people of 1900 once began so, and nine in
            // ten of their crops were not there. Then it is what the crops would take on the best land. But not
            // where fields lie unsown: what is short there is a crop that no ground suits.
            let fields = if far_too_few { would_take } else { fields };
            // Where something is lacking a farm that has nothing sown bears none of what is lacking.
            let lacking = (0..crops).any(|c| to_sow[c] > 0.0 && lay.crops[c].cover == PLOUGH && of_crop[c] > 1.0 / NEARLY_ALL);
            let bears = |v: &&choose::Verdict| !lacking || v.plan.iter().any(|p| p.0 != NONE);
            taken = Taken { may: minds.iter().filter(bears).map(|v| ha(v) * most(v) as f64).sum(), fields };
            break;
        }
        for v in minds.iter_mut() {
            for p in v.plan.iter_mut().filter(|p| p.0 != NONE) { p.1 *= of_crop[p.0 as usize] as f32; }
            let (sown, most) = (v.plan.iter().map(|p| p.1).sum::<f32>(), most(v));
            if sown > most { v.plan.iter_mut().for_each(|p| p.1 *= most / sown); }
            for h in v.herds.iter_mut().filter(|h| h.0 != NONE && !sheds[h.0 as usize]) { h.1 *= of_herd[h.0 as usize] as f32; }
            // No more beasts than find grass.
            let eats: f64 = v.herds.iter().filter(|h| h.0 != NONE && !sheds[h.0 as usize]).map(|h| h.1 as f64 * grazes(v, &lay.herds[h.0 as usize])).sum();
            let less = (grass(v) / eats.max(1e-9)).min(1.0) as f32;
            for h in v.herds.iter_mut().filter(|h| h.0 != NONE && lay.herds[h.0 as usize].grass > 0.0 && !sheds[h.0 as usize]) { h.1 *= less; }
        }
        // And what the grass has not brought is asked of the sties and the hen houses, on farms with
        // corn of their own.
        for (h, herd) in lay.herds.iter().enumerate().filter(|(h, _)| sheds[*h]) {
            let Some((main, each_gives)) = mains[h] else { continue };
            let here = |v: &choose::Verdict| v.herds.iter().any(|x| x.0 as usize == h);
            let (mut there, mut corn, mut few) = (0.0f64, 0.0f64, 0.0f64);
            for v in minds.iter() {
                for (o, heads) in v.herds.iter().filter(|x| x.0 != NONE && x.0 as usize != h) { there += gives(&lay.herds[*o as usize]).iter().filter(|g| g.0 == main).map(|g| g.1).sum::<f64>() * *heads as f64; }
                if here(v) { (corn, few) = (corn + ha(v), few + scraps(v, herd)); }
            }
            let more = ((want[main] - there) / each_gives.max(1e-9) - few).max(0.0) * pays[h];
            for v in minds.iter_mut().filter(|v| here(v)) {
                let heads = scraps(v, herd) + if corn > 0.0 { more * ha(v) / corn } else { 0.0 };
                if let Some(slot) = v.herds.iter_mut().find(|x| x.0 as usize == h) { slot.1 = heads as f32; }
            }
        }
    }
    (taken, usual.iter().enumerate().filter(|u| *u.1 > 0.0).map(|(c, t)| (lay.crops[c].id, t + lay.crops[c].seed_of_main() as f64)).collect())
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

/// As much of all that is wanted from the plough is as good as all of it: the last hundredth of a rare
/// crop finds no field that suits it.
const NEARLY_ALL: f64 = 0.97;
/// Rounds in which the farms of a country come to what is wanted of them.
const FITTED: usize = 12;
/// One farmer in so many keeps a kind of beast that no other thought of.
const IN_SOME: usize = 4;

/// Kilograms of plant food in a hectare of fields that have been sown and dunged like this for
/// centuries: as much as lets every year take out what comes in, from the rock and the air, from
/// clover and from the byre. Fields that began with more would bear well for a year or two and
/// then half as much, and a country that was laid out for the first harvest would starve on the
/// third.
fn old_ground(f: &Fields, look: &Look, rules: &SoilRules, v: &choose::Verdict) -> Soil {
    let (i, lay) = (v.tract, &f.lay);
    let g = &f.ground[i];
    let mut soil = f.soils[i].clone();
    let ha = tilled(g) as f64;
    if ha < 0.5 { return soil; }
    let back = f.towns.get(f.town_of[i] as usize).map_or(1.0, |t| t.back as f64);
    let good = 0.35 + 1.1 * lay.place[i].good as f64;
    let dung: f64 = v.herds.iter().filter(|h| h.0 != NONE).map(|(h, heads)| (heads * lay.herds[*h as usize].dung) as f64).sum::<f64>() * look.given(&DUNG_KEPT) / ha;
    let [_, sack, mut holds] = soil::holds(look);
    let spread = v.feeds[1] as f64 / ha;
    let yields = f.towns.get(f.town_of[i] as usize).map(|t| &t.yields);
    // The mould has long held as much as lets it give back in a year what goes into it.
    soil.mould = (dung * holds[0] * (1.0 - rules.quick) / rules.frees.max(1e-3)) as f32;
    holds[0] *= 1.0 - rules.gone;
    let comes = [0, 1, 2].map(|j| {
        let clover = if j == 0 { look.given(&GRASS_FIXES) * g[MEADOW] as f64 / ha } else { 0.0 };
        rules.back[j] * good * back + clover + dung * holds[j] + spread * sack[j]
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
        let (gets, loses) = ((v.marl + if v.feeds[0] > 0.0 { 1.0 / look.given(&COURSE_YEARS) as f32 } else { 0.0 }), 1.0 / look.given(&SOURS_YEARS) as f32);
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

/// Corn and roots of the plough that feed people through a winter, by what was always known.
fn corn<'a>(f: &'a Fields, look: &'a Look) -> impl Iterator<Item = usize> + 'a {
    let keeps = |c: &crate::lay::CropLay| look.facts.goods[f.lay.goods[c.gives[0].0 as usize]].spoils_a_day < look.given(&SPOILS_SOON);
    let food = cost::eaten_at_home(look.facts);
    (0..f.lay.crops.len()).filter(move |c| {
        let crop = &f.lay.crops[*c];
        crop.cover == PLOUGH && keeps(crop) && food[f.lay.goods[crop.gives[0].0 as usize].index()] > 0.0 && prices::knows(look, TownId(0), &look.facts.crops[crop.id].knows)
    })
}

/// What a town's farms believe before anybody has met at a market: what stands on the board,
/// as everybody else does, and for what has no price there the work in it.
fn guess(look: &Look, f: &Fields, town: TownId, tf: &mut TownFarm, wage: f32, work: Option<&LiesYear>) {
    let lay = &f.lay;
    (tf.wage, tf.harvest_wage) = (wage, wage * 1.3);
    let on_board = |good: GoodId| prices::line(look, town, look.facts.ware(facts::Ware::Good(good))).and_then(|l| l.price.or(l.slow)).map(|p| p.to_f64() as f32);
    tf.prices = lay.goods.iter().zip(&lay.hours_in).map(|(g, h)| on_board(*g).unwrap_or(h * wage)).collect();
    prices::learn(look, lay, town, tf);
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
        tf.tools[*job] = tools::choose(look, lay, town, *job, wage as f64, look.given(&cost::WAITING), tf.turns, &fleet, &|_, _| 0.0, &|_| false, &|_, _| 1.0);
        tf.olds[*job] = tf.tools[*job];
    }
}

/// The work that is done with a team or a machine on the first day.
fn with_teams(look: &Look) -> &'static [usize] {
    const ALL: [usize; JOBS] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    if look.day.year() > calendar::FIRST_YEAR { &ALL } else { &[PLOUGHING, CARTING] }
}

/// The parts of a tract that are ploughed, mown, grazed and planted.
type Lies = [(usize, f64); 4];

/// Hectares of a tract that are something else than wild, when so large parts of it are ploughed, mown, grazed
/// and planted. Half of the grass is common, and of the rest some is wood that the villages cut: settled
/// close by the plough, thinly far out.
fn covers(f: &Fields, i: usize, lies: Lies) -> [(usize, f32); 6] {
    let p = f.lay.place[i];
    let ha = f.ground[i][WILD] as f64;
    let [plough, meadow, grazed, orchard] = lies.map(|l| l.1);
    let rest = (1.0 - plough - meadow - grazed - orchard).max(0.0);
    let wood = rest * p.trees as f64 * close(f, i, plough) * 0.5;
    [(PLOUGH, plough), (MEADOW, meadow), (PASTURE, grazed * 0.5), (ORCHARD, orchard), (COMMON, grazed * 0.5), (WOOD, wood)].map(|(cover, share)| {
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
    f.lives[i].turf = 0.75;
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
    f.lives[i].turf = 0.75;
}

/// Puts a farmer's first plan into the ground as it stands on this day of the year.
fn plant(f: &mut Fields, look: &Look, i: usize, mut v: choose::Verdict) {
    // The plan wants what a year eats that goes as planned, and may want less than the ploughland of the country could bear. Nobody
    // leaves half his field bare for that and has nothing over: on the rest he sows corn, for the barn, the beasts and a worse year.
    crate::held::sows_the_rest(f, i, &mut v.plan);
    if v.plan.iter().all(|p| p.0 == NONE) {
        // No corn does well here. Then whatever does best.
        let mut best: Vec<(u8, u16)> = (0..f.lay.crops.len())
            .filter(|c| f.lay.crops[*c].cover == PLOUGH && f.towns[f.town_of[i] as usize].crops[*c])
            .map(|c| (f.lay.crop_at(i, c).0[0], c as u16))
            .filter(|c| c.0 > 100)
            .collect();
        best.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        for (n, (_, c)) in best.into_iter().take(FIELDS_KEPT).enumerate() { v.plan[n] = (c, 0.17); }
    }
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
            let waits = (sow as i32 - sow_days * 2 / 3 - today).rem_euclid(DAYS);
            let open = ha * if waits >= DAYS - sow_days / 2 { 1.0 } else { (1.0 - waits as f32 / opens_ahead).clamp(0.0, 1.0) };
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
    let live = &mut f.lives[i];
    for (n, (kind, heads)) in v.herds.iter().enumerate() {
        if *kind == NONE || *heads <= 0.05 { continue; }
        live.herds[n] = Beasts { kind: *kind, heads: *heads, want: *heads, bred: [*heads; 3] };
    }
    live.sward = 0.8;
}

/// Of all that the fields of a country bear in a usual year the part that its people eat, drink, sow and give their beasts, and that rots with
/// them. No country reaps more than that for centuries: what is over nobody would have grown. But on the first morning every field is sown
/// for a worse year as well, and counted by all of it the barns of the cool country held bread for fifteen months in January. With that and
/// the harvest after it corn was worth so little for two years that half of the ploughland went over to grass, and then came the dearth.
fn eaten_of_a_harvest(f: &Fields, look: &Look, people: f64) -> f32 {
    let rules = SoilRules::of(look.givens);
    let lay = &f.lay;
    let food = cost::eaten_at_home(look.facts);
    let of = |i: usize| -> f64 {
        f.slots[i].iter().filter(|s| !s.is_free() && f.town_of[i] != NOWHERE).map(|s| gives(f, look, &rules, i, s).map(|(k, n)| if lay.eaten[k as usize] > 0.0 { n * food[lay.goods[k as usize].index()] } else { 0.0 }).sum::<f64>()).sum()
    };
    let all: f64 = (0..f.farms.len()).into_par_iter().map(of).collect::<Vec<_>>().iter().sum();
    (people * look.given(&cost::EATS) / all.max(1e-9)).min(1.0) as f32
}

/// What a crop that stands on a tract has given there every year, as the plan has it.
fn gives<'a>(f: &'a Fields, look: &Look, rules: &SoilRules, i: usize, s: &Slot) -> impl Iterator<Item = (u16, f64)> + 'a {
    let (crop, g) = (&f.lay.crops[s.crop as usize], &f.ground[i]);
    let part = if crop.cover == PLOUGH { s.ha / g[PLOUGH].max(0.1) } else { 0.0 };
    let gave = s.ha * soil::bears(rules, &f.lay, i, f.farms[i].works(tilled(g)), &f.soils[i], s.crop as usize, f.towns[f.town_of[i] as usize].yields[s.crop as usize] as f64).tonnes as f32 * (1.0 - look.given(&SAME_AGAIN) as f32 * part);
    crop.leaves(gave as f64, s.ha as f64)
}

/// Barns as full as they are on this day, tools, and a purse for some months of wages. They
/// serve everybody who buys there, in the town and in its villages.
///
/// What is left of the harvest on this day lies in two places: some weeks of it in the larders,
/// where `people` puts it, and the rest here.
///
/// Whoever landed last summer has mown some hay and reaped nothing yet. What he sows he has brought, as he has his food
/// (`people`, `opening::larder`).
fn store_up(f: &mut Fields, look: &Look, town: usize, first: &board::FirstTown, year: Option<&TownYear>, eaten: Option<f32>) {
    // None where nobody has reaped anything yet.
    let new_land = eaten.is_none();
    let (at, people) = (first.at, first.people + first.country_people);
    let lay = &f.lay;
    let rules = SoilRules::of(look.givens);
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
            small.usual += gives(f, look, &rules, i, s).map(|(k, n)| n * f.towns[town].price(k)).sum::<f64>() as f32 * f.farms[i].own;
            for (k, n) in gives(f, look, &rules, i, s).filter(|_| !new_land || crop.cover == MEADOW) {
                let n = if lay.eaten[k as usize] > 0.0 { n * eaten.unwrap_or(1.0) as f64 } else { n };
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
        let of = |list: &[(GoodId, f64)]| list.iter().find(|x| x.0 == good).map_or(0.0, |x| x.1);
        (of(&y.makes) / of(&y.uses).max(1e-9)).min(1.0)
    });
    for (good, each) in year.into_iter().flat_map(|y| &y.larder) {
        let much = each * people as f64 * ours(*good);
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
    for (k, dry) in lay.corn.iter().filter(|c| c.1 > 0.0) {
        let feeds = lay.eaten[*k as usize];
        let spare = if feeds > 0.0 { small.over.max(0.0) / feeds } else { f32::INFINITY };
        let n = (small.barn[0][*k as usize] * look.given(&TAIL_CORN) as f32).min((mouths * 0.6 - small.bin).max(0.0) / dry).min(spare);
        small.barn[0][*k as usize] -= n;
        small.bin += n * dry;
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

    let tf = &mut f.towns[town];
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
    let rents = if new_land { 0.0 } else { year.map_or(0.0, |y| y.rent) / 4.0 };
    tf.first = Some(First { coin: (wages + rents) as f32, stores: stores.0 });
}
