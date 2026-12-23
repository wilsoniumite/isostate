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
use crate::soil::{self, SoilRules};
use crate::tools::{self, CARTING, JOBS, PLOUGHING};
use crate::town::*;
use base::*;
use board::{Look, Opening, Tray};
use books::BookAct;
use rayon::prelude::*;

pub(crate) fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Fields {
    for t in 0..opening.towns.len() {
        let id = TownId(t as u32);
        tray.book(Party::Farms(id), TAG_OPEN, BookAct::Open { owner: Party::Farms(id), town: id });
    }
    let mut c = Country::draw(look, opening);
    for _ in 0..SOILS_ASKED { c.asked(look, 1, |_, _| ()); }
    let ploughs = c.ploughs(look, 1);
    let mut f = c.f;
    for (i, share) in &ploughs { settle(&mut f, look, *i, *share, tray); }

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

/// The old country before anybody has ploughed it: for asking whether what its farmers would
/// grow at the prices on the board feeds its people. Nothing of it is kept.
pub struct Country {
    f: Fields,
    /// The tracts that belong to a town.
    tracts: Vec<usize>,
    /// Million kilocalories in a measure of each good of the land.
    food: Vec<f64>,
    /// And how many the people of each town and its land eat in a year.
    eats: Vec<f64>,
    /// Where the towns stand, and hours of common work to cart a million kilocalories of corn
    /// a kilometre as the crow flies.
    stand: Vec<Spot>,
    cart: f64,
}

/// One tract in so many is asked when a whole country is.
const ASKED: usize = 5;
/// How often every farmer is asked before the country opens, until what he sows and keeps and
/// what his ground holds agree.
const SOILS_ASKED: usize = 5;

impl Country {
    /// Whose land everything is, and how far it lies from its market.
    pub fn draw(look: &Look, opening: &Opening) -> Country {
        let mut f = Fields::default();
        f.wake(look);
        let cart = f.lay.cart_hours * look.given(&cost::given::FIRST_WAGE);
        let (mut tracts, mut eats) = (Vec::new(), Vec::new());
        for (t, first) in opening.towns.iter().enumerate() {
            let key = look.board.towns.get(TownId(t as u32)).map_or_else(|| key_of(&first.name), |l| l.key);
            let mut tf = TownFarm::new(key, &f.lay);
            tf.let_share = look.given(&LET_SHARE) as f32;
            // What the villages eat and burn of theirs never goes to town.
            tf.villagers = (first.country_people as f64 / (first.people + first.country_people).max(1) as f64) as f32;
            f.towns.push(tf);
            eats.push((first.people + first.country_people) as f64 * look.given(&cost::EATS));
            for i in first.tracts.iter().map(|t| t.index()) {
                if i >= f.farms.len() || f.farms[i].gone || f.lay.place[i].water { continue; }
                let km = f.lay.place[i].at.far(first.at) / 1000.0 * look.given(&CROW_BENDS);
                f.town_of[i] = t as u32;
                f.farms[i].took = crate::taking::at_first(look, &f.lay, f.farms[i].key, TownId(t as u32));
                f.farms[i].road = Road { tonne: (km * cart) as f32, km: km as f32 };
                tracts.push(i);
            }
        }
        let on_table = cost::food_in(look.facts);
        let food: Vec<f64> = f.lay.goods.iter().map(|g| on_table[g.index()]).collect();
        // The middle one of all kinds of corn, as for the rent.
        let mut holds: Vec<f64> = corn(&f, look).map(|c| food[f.lay.crops[c].gives[0].0 as usize]).collect();
        holds.sort_by(|a, b| a.total_cmp(b));
        let holds = holds.get(holds.len() / 2).map_or(1.0, |x| x.max(0.1));
        let cart = f.lay.cart_hours * look.given(&CROW_BENDS) / holds;
        // Where the search for what old fields hold sets out.
        let worn = look.given(&OLD_FIELDS) as f32;
        for i in &tracts { for x in &mut f.soils[*i].food { *x *= worn; } }
        Country { stand: opening.towns.iter().map(|t| t.at).collect(), f, tracts, food, eats, cart }
    }

    /// What a hectare of good corn land leaves whoever holds it, in hours of common work,
    /// where a million kilocalories fetch so many: the middle one of all kinds of corn that
    /// keep over a winter. That is its rent, and what everything else has to pay that is to
    /// stand on it.
    pub fn rent(&self, look: &Look, food_hours: f64) -> f64 {
        let team = look.given(&TEAM_LEAVES);
        let mut leaves: Vec<f64> = corn(&self.f, look)
            .map(|c| {
                let crop = &self.f.lay.crops[c];
                let work = crop.hours.iter().sum::<f32>() as f64 - crop.hours[PLOUGHING] as f64 * (1.0 - team);
                crop.yields as f64 * on_table(crop, &self.food) * food_hours - work
            })
            .collect();
        leaves.sort_by(|a, b| a.total_cmp(b));
        leaves.get(leaves.len() / 2).map_or(0.0, |x| x.max(0.0))
    }

    /// Every town's farms read the board.
    fn look_round(&mut self, look: &Look) {
        let wage = look.given(&cost::given::FIRST_WAGE) as f32;
        for t in 0..self.f.towns.len() {
            let mut tf = std::mem::take(&mut self.f.towns[t]);
            guess(look, &self.f, TownId(t as u32), &mut tf, wage);
            self.f.towns[t] = tf;
        }
    }

    /// How much of every so-manieth tract is under the plough.
    fn ploughs(&self, look: &Look, every: usize) -> Vec<(usize, f64)> {
        let f = &self.f;
        self.tracts.par_iter().step_by(every).map(|i| (*i, choose::ploughs(f, look, *i))).collect()
    }

    /// Million kilocalories that the land of each town would grow in a usual year, at the prices
    /// that stand on its board.
    pub fn grows(&mut self, look: &Look) -> Vec<f64> {
        let rules = SoilRules::of(look.givens);
        let food = std::mem::take(&mut self.food);
        let mut grown = vec![0.0; self.eats.len()];
        for (town, much) in self.asked(look, ASKED, |f, v| (f.town_of[v.tract] as usize, table(f, look, &rules, &food, v))) { grown[town] += much * ASKED as f64; }
        self.food = food;
        grown
    }

    /// What a million kilocalories should fetch in each town, in hours, when it has fetched
    /// `worth` and so much was `grown` for it.
    ///
    /// Where the land round about does not feed the people corn gets dearer, until worse fields
    /// are sown too, but never dearer than what it costs next door and the way from there. Every
    /// town feels what the others lack and have to spare, and the less the more of its price the
    /// way eats up. So corn is cheap in the good land and dear at the edge, as it was before there
    /// were railways, and the edge begins as a buyer whom somebody has reckoned with.
    ///
    /// `pace` says how far to go at once: at 1 not much more than a third more or less.
    pub fn next_worth(&self, worth: &[f64], grown: &[f64], pace: f64) -> Vec<f64> {
        const MOST: f64 = 1.2;
        // Corn is sent as far as the way takes a tenth of its price, and little of it farther.
        const SENT: f64 = 0.1;
        let towns = worth.len();
        let way = |a: usize, b: usize| self.stand[a].far(self.stand[b]) / 1000.0 * self.cart;
        // And all of them what the whole country lacks.
        let whole = (1.0 / self.feeds(grown).max(1e-9)).clamp(1.0 / MOST, MOST);
        let mut next: Vec<f64> = (0..towns)
            .map(|t| {
                let (mut eats, mut grows) = (0.0, 0.0);
                for u in 0..towns {
                    let feels = maths::exp(-way(u, t) / (SENT * worth[t]).max(1e-9));
                    eats += feels * self.eats[u];
                    grows += feels * grown[u];
                }
                worth[t] * maths::pow((eats / grows.max(1e-9)).clamp(1.0 / MOST, MOST) * whole, pace)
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

    /// The part of what all its people eat that so much would be.
    pub fn feeds(&self, grown: &[f64]) -> f64 { grown.iter().sum::<f64>() / self.eats.iter().sum::<f64>().max(1e-9) }

    /// Which part of the fields of each town, and so of their work and of what they bear, is in the
    /// hands of families on the first day. For whoever plans the hours and the bread of that day:
    /// they do that part themselves ([`SMALL_HOURS`] more of it than hired hands would take) and
    /// eat from it, and only the rest is hired for and sold.
    pub fn families(&mut self, look: &Look) -> Vec<f64> {
        let mut parts = vec![[0.0f64; 2]; self.eats.len()];
        for (town, own, ha) in self.asked(look, ASKED, |f, v| {
            let ha = crate::held::fields_of(&f.ground[v.tract]) as f64;
            (f.town_of[v.tract] as usize, v.would as f64 * ha, ha)
        }) {
            parts[town] = [parts[town][0] + own, parts[town][1] + ha];
        }
        parts.into_iter().map(|[own, ha]| if ha > 0.0 { own / ha } else { 0.0 }).collect()
    }

    /// Beasts of work: how many of each would be bred in a usual year at the prices that stand
    /// on the board, and how many the teams of the farms would wear out. `roads` says how many
    /// the carriers do.
    ///
    /// A country that is ploughed and carted over every year has the herds for it. If it began
    /// without, its fields would be dug by hand and no corn would leave a town.
    pub fn breeds(&mut self, look: &Look, roads: &[(GoodId, f64)]) -> Vec<(GoodId, f64, f64)> {
        let mut list: Vec<GoodId> = self.f.lay.helpers.iter().flat_map(|h| h.burns.iter().map(|b| b.0)).chain(roads.iter().map(|r| r.0)).collect();
        list.retain(|g| self.f.lay.herds.iter().any(|h| self.f.lay.goods[h.good as usize] == *g));
        list.sort_unstable();
        list.dedup();
        let live = look.given(&YOUNG_LIVE);
        let each = self.asked(look, ASKED, |f, v| {
            let lay = &f.lay;
            let (i, place) = (v.tract, lay.place[v.tract]);
            let mut out = vec![(0.0, 0.0); list.len()];
            for (h, heads) in v.herds.iter().filter(|h| h.0 != NONE) {
                let herd = &lay.herds[*h as usize];
                if let Ok(n) = list.binary_search(&lay.goods[herd.good as usize]) { out[n].0 += (heads * herd.young) as f64 * live; }
            }
            let ha = f.ground[i][PLOUGH] as f64;
            for job in [PLOUGHING, CARTING] {
                let tool = &f.towns[v.town as usize].tools[job];
                let Some(h) = lay.helpers.get(tool.helper as usize) else { continue };
                let by_hand: f64 = v.plan.iter().filter(|p| p.0 != NONE).map(|(c, share)| ha * (share * lay.crops[*c as usize].hours[job]) as f64).sum();
                let hours = by_hand * (h.share * place.level) as f64 / tool.does as f64;
                for (g, n) in &h.burns {
                    if let Ok(n_th) = list.binary_search(g) { out[n_th].1 += hours * *n as f64; }
                }
            }
            out
        });
        list.iter()
            .enumerate()
            .map(|(n, good)| {
                let (born, worn) = each.iter().fold((0.0, 0.0), |sum, e| (sum.0 + e[n].0, sum.1 + e[n].1));
                let road = roads.iter().find(|r| r.0 == *good).map_or(0.0, |r| r.1);
                (*good, born * ASKED as f64, worn * ASKED as f64 + road)
            })
            .collect()
    }

    /// Lets every so-manieth farmer think at the prices on the board, with his land laid out as
    /// it would then be, and tells what one would know of each. What his ground holds goes half
    /// of the way to what it would hold after centuries of that ([`old_ground`]).
    fn asked<T: Send>(&mut self, look: &Look, every: usize, tells: impl Fn(&Fields, &choose::Verdict) -> T + Sync) -> Vec<T> {
        self.look_round(look);
        let ploughs = self.ploughs(look, every);
        let f = &mut self.f;
        let before: Vec<Ground> = ploughs.iter().map(|(i, _)| f.ground[*i]).collect();
        for (i, share) in &ploughs {
            for (cover, ha) in covers(f, *i, *share) {
                f.ground[*i][cover] += ha;
                f.ground[*i][WILD] -= ha;
            }
        }
        let rules = SoilRules::of(look.givens);
        let told: Vec<(usize, [f32; 3], T)> = {
            let f = &*f;
            ploughs.par_iter().filter_map(|(i, _)| choose::think(f, look, *i).map(|v| (*i, old_ground(f, look, &rules, &v), tells(f, &v)))).collect()
        };
        for ((i, _), ground) in ploughs.iter().zip(before) { f.ground[*i] = ground; }
        told.into_iter()
            .map(|(i, holds, told)| {
                for (x, old) in f.soils[i].food.iter_mut().zip(holds) { *x += (old - *x) * 0.5; }
                told
            })
            .collect()
    }
}

/// Kilograms of plant food in a hectare of fields that have been sown and dunged like this for
/// centuries: as much as lets every year take out what comes in, from the rock and the air, from
/// clover and from the byre. Fields that began with more would bear well for a year or two and
/// then half as much, and a country that was laid out for the first harvest would starve on the
/// third.
fn old_ground(f: &Fields, look: &Look, rules: &SoilRules, v: &choose::Verdict) -> [f32; 3] {
    let (i, lay) = (v.tract, &f.lay);
    let g = &f.ground[i];
    let mut soil = f.soils[i].clone();
    let ha = tilled(g) as f64;
    if ha < 0.5 { return soil.food; }
    let back = f.towns.get(f.town_of[i] as usize).map_or(1.0, |t| t.back as f64);
    let good = 0.35 + 1.1 * lay.place[i].good as f64;
    let dung: f64 = v.herds.iter().filter(|h| h.0 != NONE).map(|(h, heads)| (heads * lay.herds[*h as usize].dung) as f64).sum::<f64>() * look.given(&DUNG_KEPT) / ha;
    let holds = soil::holds(look)[2];
    let comes = [0, 1, 2].map(|j| {
        let clover = if j == 0 { look.given(&GRASS_FIXES) * g[MEADOW] as f64 / ha } else { 0.0 };
        rules.back[j] * good * back + clover + dung * holds[j]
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
            let tonnes = soil::bears(rules, lay, i, works, &soil, *c, 1.0).tonnes * less;
            for j in 0..3 { takes[j] += tonnes * lay.crops[*c].npk[j] as f64 * field / ha; }
        }
        for j in 0..3 {
            let pool = (soil.food[j] as f64).max(0.5);
            let rests = comes[j] / (rules.lost[j] + takes[j] / pool).max(0.01);
            soil.food[j] = (0.5 * (pool + rests)) as f32;
        }
    }
    soil.food
}

/// Million kilocalories that come off a tract in a usual year if a farmer does what he thinks.
fn table(f: &Fields, look: &Look, rules: &SoilRules, food: &[f64], v: &choose::Verdict) -> f64 {
    let (i, lay) = (v.tract, &f.lay);
    let works = f.farms[i].works(tilled(&f.ground[i]));
    let again = look.given(&SAME_AGAIN);
    let corn: f64 = v
        .plan
        .iter()
        .filter(|p| p.0 != NONE)
        .map(|(c, share)| {
            let share = *share as f64;
            let bears = soil::bears(rules, lay, i, works, &f.soils[i], *c as usize, 1.0).tonnes * (1.0 - again * share);
            bears * share * f.ground[i][PLOUGH] as f64 * on_table(&lay.crops[*c as usize], food)
        })
        .sum();
    let of = |list: &[(u16, f32)]| list.iter().map(|(k, n)| food[*k as usize] * *n as f64).sum::<f64>();
    let beasts: f64 = v
        .herds
        .iter()
        .filter(|h| h.0 != NONE)
        .map(|(h, heads)| {
            let herd = &lay.herds[*h as usize];
            let killed = of(&herd.killed).max(food[herd.good as usize]);
            *heads as f64 * (of(&herd.gives) + herd.young as f64 * look.given(&YOUNG_LIVE) * killed)
        })
        .sum();
    corn + beasts
}

/// Corn and roots of the plough that feed people through a winter, by what was always known.
fn corn<'a>(f: &'a Fields, look: &'a Look) -> impl Iterator<Item = usize> + 'a {
    let keeps = |c: &crate::lay::CropLay| look.facts.goods[f.lay.goods[c.gives[0].0 as usize]].spoils_a_day < look.given(&SPOILS_SOON);
    let food = cost::food_in(look.facts);
    (0..f.lay.crops.len()).filter(move |c| {
        let crop = &f.lay.crops[*c];
        crop.cover == PLOUGH && keeps(crop) && food[f.lay.goods[crop.gives[0].0 as usize].index()] > 0.0 && look.facts.crops[crop.id].knows.is_empty()
    })
}

/// Food in a tonne of a crop as it is reaped, seed taken off.
fn on_table(crop: &crate::lay::CropLay, food: &[f64]) -> f64 {
    crop.gives.iter().map(|(k, n)| food[*k as usize] * *n as f64).sum::<f64>() * (1.0 - crop.seed as f64)
}

/// What a town's farms believe before anybody has met at a market: what stands on the board,
/// as everybody else does, and for what has no price there the work in it.
fn guess(look: &Look, f: &Fields, town: TownId, tf: &mut TownFarm, wage: f32) {
    let lay = &f.lay;
    (tf.wage, tf.harvest_wage) = (wage, wage * 1.3);
    let on_board = |good: GoodId| prices::line(look, town, look.facts.ware(facts::Ware::Good(good))).and_then(|l| l.price.or(l.slow)).map(|p| p.to_f64() as f32);
    tf.prices = lay.goods.iter().zip(&lay.hours_in).map(|(g, h)| on_board(*g).unwrap_or(h * wage)).collect();
    for (c, crop) in lay.crops.iter().enumerate() { tf.crops[c] = look.facts.crops[crop.id].knows.is_empty(); }
    for (h, herd) in lay.herds.iter().enumerate() { tf.herds[h] = look.facts.herds[herd.id].knows.is_empty(); }
    // Nobody in an old country digs his fields with a spade or carries his corn home. The teams
    // are there already, so only their feed and their wear count.
    let fleet = vec![1.0; lay.tool_goods.len()];
    for job in [PLOUGHING, CARTING] { tf.tools[job] = tools::choose(look, lay, town, job, wage as f64, look.given(&cost::WAITING), None, &fleet, &|_, _| 0.0, &|_| false); tf.olds[job] = tf.tools[job]; }
}

/// Hectares of a tract that are something else than wild, when so large a share of it is
/// ploughed. Settled close by the plough, thinly far out.
fn covers(f: &Fields, i: usize, plough: f64) -> [(usize, f32); 5] {
    let p = f.lay.place[i];
    let ha = f.ground[i][WILD] as f64;
    let rest = 1.0 - plough;
    let near = close(f, i, plough);
    let grass = (p.grass as f64 / 3.0).min(1.0);
    let meadow = rest * near * grass * maths::ease(0.15, 0.6, p.wet as f64) * 0.45;
    let common = rest * near * 0.30;
    let pasture = rest * near * grass * 0.30;
    let wood = (rest - meadow - common - pasture).max(0.0) * p.trees as f64 * near * 0.5;
    [(PLOUGH, plough), (MEADOW, meadow), (PASTURE, pasture), (COMMON, common), (WOOD, wood)].map(|(cover, share)| {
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

/// Lays a tract out as it has come to lie in the course of centuries.
fn settle(f: &mut Fields, look: &Look, i: usize, plough: f64, tray: &mut Tray) {
    let id = TownId(f.town_of[i]);
    // Fields are cleared ground: woods stay on what is wood or wild.
    let before = f.ground[i][WILD];
    for (cover, part) in covers(&*f, i, plough) {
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
    // Leases have run out often enough since anybody can remember.
    f.farms[i].own = v.would;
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
    // What families have reaped lies in their own houses and stacks.
    let mut small = crate::held::Small::new(lay);
    let on_common = crate::held::on_common(look, &f.towns[town]);
    let (mut theirs, mut mouths) = (0.0f32, 0.0f32);
    let (mut ha, mut plough) = (0.0f32, 0.0f32);
    let mut yearly = [0.0f32; JOBS];
    for i in (0..f.farms.len()).filter(|i| f.town_of[*i] == town as u32) {
        let g = &f.ground[i];
        ha += farmed(g);
        plough += g[PLOUGH];
        for s in f.slots[i].iter().filter(|s| !s.is_free()) {
            let crop = &lay.crops[s.crop as usize];
            // The share of the last harvest that has not been eaten yet.
            let left = days_between(look.day.of_year() as u16, s.reap) as f32 / DAYS as f32;
            for job in [PLOUGHING, CARTING] { yearly[job] += s.ha * crop.hours[job] * lay.place[i].level; }
            for (k, n) in &crop.gives {
                let there = s.ha * crop.yields * (1.0 - crop.seed) * n * left * 0.8;
                let own = there * f.farms[i].own;
                stores.add(lay.goods[*k as usize], there - own);
                match lay.rough.iter().find(|r| r.0 == *k) {
                    Some((_, dry)) => small.rough += own * dry,
                    None => small.barn[0][*k as usize] += own,
                }
            }
        }
        let cows = crate::held::part_of_beasts(f.farms[i].own, g, on_common);
        for h in f.lives[i].herds.iter().filter(|h| h.kind != NONE) {
            heads[h.kind as usize] += h.heads * (1.0 - cows);
            let k = &lay.herds[h.kind as usize];
            theirs += h.heads * cows * k.eats * k.grass;
            mouths += h.heads * cows * k.eats * (1.0 - k.grass);
        }
    }
    // Hay beyond what the meadows gave: aftermath, and what was cut by the roadside.
    let hungry: f32 = lay.herds.iter().enumerate().map(|(h, k)| heads[h] * k.eats * k.grass).sum();
    if let Some(k) = lay.ids.hay { stores.add(lay.goods[k as usize], hungry * 0.12); }
    small.rough += theirs * 0.12;
    // And of their corn some is put by for the pig, for as long as there is no new.
    for (k, dry) in lay.corn.iter().filter(|c| c.1 > 0.0) {
        let n = (small.barn[0][*k as usize] * look.given(&TAIL_CORN) as f32).min((mouths * 0.6 - small.bin).max(0.0) / dry);
        small.barn[0][*k as usize] -= n;
        small.bin += n * dry;
    }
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
            // The team that is in use: feed for a third of a year, and the beasts themselves.
            if *k != f.towns[town].tools[job].helper { continue; }
            let hours = yearly[job] * h.share / h.does / 3.0;
            for (g, n) in h.burns.iter().filter(|b| cost::works_years(look, b.0).is_none()) { stores.add(*g, hours * n); }
            for (g, n) in tools::stands(look, h, h.does, yearly[job]) { stores.add(g, n); }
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
    tf.yearly = yearly;
    tf.heads = heads;
    tf.small = small;
    tf.farmed_ha = ha;
    tf.barns = ha / look.given(&BARN_HA) as f32;
    tf.yards = yards;
    tf.first = Some(First { coin: ha * look.given(&FIRST_COIN) as f32, stores: stores.0 });
}
