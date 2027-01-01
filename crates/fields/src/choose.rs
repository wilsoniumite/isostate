//! What a farmer decides once a year, on a day of the tract's own (design page 14, "From
//! the town to the wild").
//!
//! He looks at the markets he can reach and asks of every use of his ground what a hectare
//! would leave after the road, the work, the soil it wears out and the waiting. Ground goes
//! over to the use that leaves most. That is all there is to it, and the rings round a town
//! come out of it: milk and cabbages spoil and firewood is heavy, so they pay only near;
//! corn bears a longer road; cattle carry themselves.
//!
//! Four things keep a country from rushing from one crop to the next, and each is a cause
//! that farmers know.
//!
//! * A crop that comes again on the same ground bears less, so nobody grows only one, and
//!   a dearer crop gets a little more of the field and not all of it.
//! * No tract is alike all over. The best of it goes to the plough first, and each further
//!   hectare is worse.
//! * Only the fields whose course ends this year are free for something else.
//! * One tract in 365 decides on any day, and by what a crop is likely to fetch when it is sold ([`judging::Ahead`]).
//!   For a wood or an orchard that is what it has always cost, more or less, whatever it goes for this spring.

use crate::Fields;
use crate::breaks::{Break, Whose};
use crate::digs;
use crate::forest::{self, Keeper};
use crate::given::*;
use crate::held;
use crate::lay::*;
use crate::plot::*;
use crate::prices;
use crate::soil::{self, SoilRules};
use crate::taking;
use crate::tools::*;
use crate::town::TownFarm;
use crate::winter;
use base::*;
use board::{Call, LivesOn, Look, Plan, ProjectWhat};
use facts::Travels;
use judging::Ahead;
use market::Habit;
use std::cell::Cell;

/// Pounds a hectare a year. What is sold for is already less the road.
#[derive(Clone, Copy, Debug, Default)]
pub struct Claim {
    pub gross: f64,
    pub cost: f64,
    /// Parts, for the card: work in the cost, and the road that was taken off.
    pub work: f64,
    pub road: f64,
}
impl Claim {
    pub(crate) fn leaves(&self) -> f64 { self.gross - self.cost }
    fn add(&mut self, o: &Claim, n: f64, thinner: f64) {
        self.gross += o.gross * n * thinner;
        self.cost += o.cost * n;
        self.work += o.work * n;
        self.road += o.road * n;
    }
    /// Where only a part of it comes about, as on a pasture that has beasts for half of its grass.
    fn only(&mut self, part: f64) { for x in [&mut self.gross, &mut self.cost, &mut self.work, &mut self.road] { *x *= part; } }
}

/// What one market would make of a tract.
#[derive(Clone, Debug, Default)]
pub struct Reckon {
    pub town: usize,
    pub road: Road,
    pub plan: Vec<(u16, f64)>,
    pub uses: [Claim; COVERS],
    pub hay: Option<u16>,
    pub trees: Option<u16>,
    pub coppice: Option<u16>,
    pub plant: Option<u16>,
    /// Grazing herds, the share of the grass each gets, and heads on a hectare.
    pub herds: Vec<(u16, f64, f64)>,
    /// Which kinds of grazing beast leave something here at all: a bit for each.
    pub pays: u32,
    /// Pounds a year from a hectare of grass by what those herds give living, and by the young that are
    /// sold or killed.
    pub beasts_bring: Vec<(u16, [f64; 2])>,
    /// The best beast for the yard: kind, what one leaves on bought feed and on scraps, and
    /// what it costs.
    pub shed: Option<(u16, f64, f64, f64)>,
    /// What the herds would give for a dry tonne of hay rather than do without it, and dry tonnes
    /// of hay from a hectare of meadow.
    pub hay_bears: f64,
    pub hay_ha: f64,
    /// Pounds that a kilogram of plant food is worth in the ground.
    pub food: [f64; 3],
    /// Pounds for a cubic metre on the stump, as timber and as firewood; and from which age on
    /// whoever holds the wood fells what grew by itself and what he planted.
    pub stump: f64,
    pub cords: f64,
    pub fells: [u8; 2],
    /// Pounds a year from the whole tract as it is used now.
    pub worth: f64,
}

/// What a farmer has made up his mind to do.
#[derive(Clone, Debug, Default)]
pub struct Verdict {
    pub tract: usize,
    pub town: usize,
    pub road: Road,
    /// Out of what and into what, so many hectares, and hours for one of them.
    pub turns: Vec<(usize, usize, f32, f32)>,
    /// New ground that somebody means to break in the year to come, and who ([`crate::breaks`]).
    pub breaks: Vec<Break>,
    pub plan: [(u16, f32); FIELDS_KEPT],
    pub trees: Option<u16>,
    pub coppice: Option<u16>,
    pub hay: Option<u16>,
    /// The kind that is planted in rows, if any of it goes over to `PLANTED` for that.
    pub rows: Option<u16>,
    pub herds: [(u16, f32); BEASTS_KEPT],
    pub pays: u32,
    pub feeds: [Dressing; DRESSINGS_KEPT],
    /// Share of the ground sweetened with marl dug near by.
    pub marl: f32,
    /// Hours to dig it and spread it.
    pub marl_hours: f32,
    pub rent: f32,
    pub parts: [f32; 4],
    pub keeper: Keeper,
    pub fells: [u8; 2],
    /// Hectares of nobody's woods that the state takes into keeping.
    pub kept: f32,
    pub build: Option<Box<Plan>>,
    pub takes_water: f32,
    /// What of the new things it does, and what would not pay.
    pub took: u32,
    pub dear: u32,
    /// The part of it that families hold from now on, and the part they would hold if every lease
    /// ran out today.
    pub own: f32,
    pub would: f32,
    /// Hectares that would be watered if the river had the water, and pounds a year they would bear.
    pub thirsts: Option<(f32, ByYear<f32>)>,
}

/// One farmer, looking.
pub(crate) struct Eye<'a> {
    look: &'a Look<'a>,
    f: &'a Fields,
    rules: SoilRules,
    i: usize,
    p: &'a Place,
    farm: &'a Farm,
    soil: &'a Soil,
    ground: &'a Ground,
    patience: f64,
    habit: Habit,
    /// Quick and well suited trees: kind, cubic metres on a hectare, years.
    woods: Vec<(u16, f64, f64)>,
    /// Which of the new things on the land he reckons with ([`crate::taking`]).
    took: Cell<u32>,
    /// Does he think of what stands for years just now, and not of what he sows this year?
    years: Cell<bool>,
    /// Who holds the wood here.
    keeper: Keeper,
}

/// Prices as one farmer sees them at his own gate.
struct Gate<'a> {
    tf: &'a TownFarm,
    town: TownId,
    /// What a measure leaves after the road, and what the road took.
    sells: Vec<f64>,
    way: Vec<f64>,
    /// Pounds for an hour's worth of each job here.
    hour: [f64; JOBS],
    /// In the order of [`Lay::dressings`]: what the way and the spreading of a tonne cost, and that with the price.
    brought: Vec<Option<(f64, f64)>>,
    hay_t: f64,
    corn_t: f64,
}

/// Somebody who could break new ground on a tract.
struct Breaker {
    whose: Whose,
    /// What an hour of it costs him; and pounds that the work of a year on a hectare costs him less than whoever pays wages for all of it, by use.
    hour: f64,
    saves: [f64; COVERS],
    /// Hours that he has for it within the year, and hectares that he could keep.
    hours: f64,
    ha: f64,
}

/// One grown beast of a kind in the course of a year, in pounds: what it brings with its young, and
/// what it costs. Its keep is counted by itself, as the hay is what there may be too little of.
#[derive(Clone, Copy, Debug, Default)]
pub struct Beast {
    pub all: Claim,
    /// Pounds by what it gives living, and by its young, sold or killed.
    pub brings: [f64; 2],
    pub hay: f64,
    pub corn: f64,
    pub waits: f64,
    /// Dry tonnes it eats with its young, and those of hay among them that come from the barn.
    pub eats: f64,
    pub hay_t: f64,
    /// How well it thrives here.
    pub fit: f64,
}

/// Everything a tract decides, without changing anything. None for water, for what was cut
/// up, and where no market can be reached.
pub(crate) fn think(f: &Fields, look: &Look, i: usize) -> Option<Verdict> {
    let (p, farm) = (&f.lay.place[i], &f.farms[i]);
    if p.water || farm.gone { return None; }
    let now = f.town_of[i];
    let eye = Eye::of(f, look, i);

    // Where he sells is thought about on one evening in the year, by all of a village together (`sells.rs`). Whoever has only just begun here goes where the village next to him goes, or, by
    // himself, where the land would leave him most.
    let stands = |t: &TownId| f.towns.get(t.index()).is_some_and(|t| t.alive);
    let here = Some(TownId(now)).filter(stands).or_else(|| look.board.sells_with(TractId(i as u32)).filter(stands));
    let near = here.map_or_else(|| markets(f, look, i, None), |t| vec![(t.index(), road_to(f, look, i, t))]);
    let seen = near.into_iter().map(|(town, road)| eye.reckon(town, road, farm.works(tilled(&f.ground[i]))));
    let mut r = seen.enumerate().max_by(|a, b| a.1.worth.total_cmp(&b.1.worth).then(b.0.cmp(&a.0)))?.1;
    let (took, dear) = eye.new_things(&r);
    if took != farm.took {
        // From this year on he farms otherwise.
        eye.took.set(took);
        r = eye.reckon(r.town, r.road, farm.works(tilled(&f.ground[i])));
    }
    Some(Verdict { took, dear, ..eye.settle(&r) })
}

/// What all that is farmed of so much ground brings and costs in a year, when it is used as a market would have it: the rent is what that leaves for a farmed hectare. Of woods and the waste nothing is in it.
pub(crate) fn of_the_farmed(r: &Reckon, look: &Look, g: &Ground) -> Claim {
    let (area, spread) = (g.iter().sum::<f32>().max(0.1) as f64, look.given(&GROUND_SPREAD));
    let mut whole = Claim::default();
    for u in 0..COVERS {
        if u == WILD || u == IDLE || u == WOOD { continue; }
        // A common gives what a pasture gives, to everybody and so to nobody.
        let claim = if u == COMMON { &r.uses[PASTURE] } else { &r.uses[u] };
        whole.add(claim, g[u] as f64, 1.0 - spread * g[u] as f64 / area);
    }
    whole
}

/// Pounds a year for all that is sold off a tract in a market, before what it costs.
pub(crate) fn sells(r: &Reckon, ground: &Ground) -> f64 { r.uses.iter().zip(ground.iter()).map(|(u, ha)| u.gross.max(0.0) * *ha as f64).sum() }

/// Pounds a year that those who live on a tract, people of this `town` until now, spend on the way to a market so far off, with their
/// hours: for salt and cloth, and to see who is there.
pub(crate) fn errands(f: &Fields, look: &Look, i: usize, town: TownId, km: f64) -> f64 {
    let heads = look.board.live.get(TractId(i as u32)).map_or(0.0, |l| (l[0] + l[1]) as f64);
    let (Some(line), Some(tf)) = (look.board.towns.get(town), f.towns.get(town.index())) else { return 0.0 };
    if heads <= 0.0 || tf.wage <= 0.0 || line.country == 0 { return 0.0; }
    // Journeys a year for each of them, there and back, by what an hour is worth to them now.
    let goes = (line.journeys / line.country as f32).to_f64().0;
    heads * goes * 2.0 * km * cost::about_km(look, town, tf.wage as f64)
}

/// Who holds the wood on a tract. In the old country the timber on a let farm is the landlord's,
/// and so is the wood beside it; where nobody takes a rent it is the farmers'.
fn keeper(f: &Fields, look: &Look, i: usize) -> Keeper {
    match f.woods[i].keeper {
        Keeper::Unasked => {
            let let_share = f.towns.get(f.town_of[i] as usize).map_or(0.0, |t| t.let_share as f64);
            if look.chance.who(f.farms[i].key).why("whose wood").happens(let_share) { Keeper::Estate } else { Keeper::Farmers }
        }
        k => k,
    }
}

/// What one beast of each kind that lives here would bring and cost on a tract, at the market where
/// it sells now: the sum behind [`Verdict::herds`], for whoever wants to see it.
pub(crate) fn beasts(f: &Fields, look: &Look, i: usize) -> Vec<(usize, Beast)> {
    let (p, farm, town) = (&f.lay.place[i], &f.farms[i], f.town_of[i]);
    if p.water || farm.gone || !f.towns.get(town as usize).is_some_and(|t| t.alive) { return Vec::new(); }
    let patience = prices::patience(look, farm.key);
    let eye = Eye { look, f, rules: SoilRules::of(look.givens), i, p, farm, soil: &f.soils[i], ground: &f.ground[i], patience, habit: prices::habit(look, farm.key, patience), woods: Vec::new(), took: Cell::new(farm.took), years: Cell::new(false), keeper: f.woods[i].keeper };
    let gate = eye.gate(town as usize, farm.road);
    (0..f.lay.herds.len()).filter_map(|h| Some((h, eye.beast(&gate, h, 0.0)?))).collect()
}

/// The uses between which the ground of an old country was parted, in the order of [`board::OldField::lies`].
pub(crate) const USES: [usize; 5] = [PLOUGH, MEADOW, PASTURE, ORCHARD, PLANTED];

/// How a tract has come to lie in the course of centuries: which parts of it are ploughed, mown, grazed,
/// planted with trees that bear and kept as coppice. Each use goes as far into it as a further hectare of it leaves more than any other
/// use would, and more than the breaking of the waste costs a year, each being worse than the last
/// ([`GROUND_SPREAD`]). It is the weighing by which a farmer turns a field over to something else
/// ([`Eye::move_ground`]), so nobody finds much to turn over in the first years: if the country opened
/// with less under the plough than pays at its own prices, all would run to clear the waste in the first
/// week.
pub(crate) fn lies(f: &Fields, look: &Look, i: usize) -> [(usize, f64); 5] {
    let (p, farm) = (&f.lay.place[i], &f.farms[i]);
    let town = f.town_of[i];
    if p.water || farm.gone || town == NOWHERE { return USES.map(|u| (u, 0.0)); }
    let patience = prices::patience(look, farm.key);
    let eye = Eye { look, f, rules: SoilRules::of(look.givens), i, p, farm, soil: &f.soils[i], ground: &f.ground[i], patience, habit: prices::habit(look, farm.key, patience), woods: Vec::new(), took: Cell::new(farm.took), years: Cell::new(false), keeper: f.woods[i].keeper };
    let r = eye.reckon(town as usize, farm.road, farm.works(0.0));
    let gate = eye.gate(town as usize, farm.road);
    let area = f.ground[i].iter().sum::<f32>().max(0.1);
    let could = f.ground[i][WILD] + f.ground[i][IDLE] + f.ground[i][WOOD];
    let thick = (f.woods[i].ages.iter().sum::<f32>() / could.max(0.1)).min(1.0) as f64;
    let mut out = USES.map(|u| (u, 0.0));
    let mut uses = r.uses;
    // Grass is worth what the beasts bring that live through the winter, and hay what it keeps alive of them. The more hay the less another load of it is worth, so
    // they come towards each other by halves: by whole steps there was too much of it in one round and none in the next.
    for round in 0..SEASONS {
        let claims = USES.map(|u| (uses[u].gross, uses[u].cost + eye.breaks(gate.hour[OTHER], u, thick, 0.0)));
        let shares = fill(&claims, look.given(&GROUND_SPREAD), 1.0);
        for (o, x) in out.iter_mut().zip(shares) {
            let x = if o.0 == PLOUGH { x.min(look.given(&PLOUGH_MOST)) } else { x };
            o.1 = if round == 0 { x } else { 0.5 * (o.1 + x) };
        }
        if round + 1 == SEASONS || r.herds.is_empty() { break; }
        let mut g = [0.0f32; COVERS];
        for (u, x) in out { g[u] = x as f32 * area; }
        uses = eye.wintered(&gate, &r, &g).uses;
    }
    out
}

/// Rounds in which hay and grass come to an agreement ([`lies`]).
const SEASONS: usize = 6;

/// The two nearest markets of a tract. One that was cut from another since the ways were last
/// looked at goes by that one.
pub(crate) fn reach(look: &Look, tract: TractId) -> ways::Reaching {
    let mut id = tract;
    loop {
        if let Some(r) = look.board.reach.get(id) { return *r; }
        let Some(parent) = look.land.tracts.get(id).and_then(|t| t.from) else { return ways::Reaching::default() };
        id = parent;
    }
}

/// The markets within reach: the one it goes to (or `with`, if somebody else goes there for it), the nearest and the next.
pub(crate) fn markets(f: &Fields, look: &Look, i: usize, with: Option<TownId>) -> Vec<(usize, Road)> {
    let mut out: Vec<(usize, Road)> = Vec::new();
    let alive = |t: usize| f.towns.get(t).is_some_and(|t| t.alive);
    let r = reach(look, TractId(i as u32));
    for (market, km) in [(r.near, r.km), (r.next, r.next_km)] {
        let Some((t, tonne)) = market else { continue };
        if alive(t.index()) && !out.iter().any(|o| o.0 == t.index()) { out.push((t.index(), Road { tonne, km })); }
    }
    let now = with.map_or(f.town_of[i] as usize, |t| t.index());
    if alive(now) && !out.iter().any(|o| o.0 == now) {
        // Nobody has looked at the ways here lately: as the crow flies, with a pack horse.
        out.push((now, crow(f, look, i, TownId(now as u32))));
    }
    // A ship may take corn two hundred kilometres for less than a cart takes it forty. But that is for
    // merchants to see. Whoever sells there himself, and buys his salt there, has to be home again.
    let far = look.given(&cost::given::FAR_KM) as f32;
    if out.iter().any(|m| m.1.km <= far) { out.retain(|m| m.1.km <= far); }
    out
}

/// The way to one town, by what is known of the ways there, and else as the crow flies.
pub(crate) fn road_to(f: &Fields, look: &Look, i: usize, town: TownId) -> Road {
    let r = reach(look, TractId(i as u32));
    [(r.near, r.km), (r.next, r.next_km)].into_iter().find_map(|(m, km)| m.filter(|m| m.0 == town).map(|m| Road { tonne: m.1, km })).unwrap_or_else(|| crow(f, look, i, town))
}

/// The way to a town for somebody who has only the open country to go by. Over the sea there is none, and he keeps to the way that he knows:
/// reckoned as the crow flies a sea of a million kilometres was two hundred and fifty for the pack horse.
pub(crate) fn crow(f: &Fields, look: &Look, i: usize, town: TownId) -> Road {
    let Some(t) = look.board.towns.get(town).filter(|_| !crate::over_sea::parted(f, look, i, town)) else { return f.farms[i].road };
    let km = f.lay.place[i].at.far(t.middle) / 1000.0 * look.given(&CROW_BENDS);
    let open = look.board.rates.open;
    let wage = f.towns.get(town.index()).map(|t| t.wage as f64).filter(|w| *w > 0.0).unwrap_or(look.given(&cost::given::FIRST_WAGE));
    let rate = if open.tonne_km > 0.0 { open.tonne_km } else { f.lay.cart_hours * wage };
    Road { tonne: (km * rate + open.tonne_load * 2.0) as f32, km: km as f32 }
}

/// Tonnes in a cubic metre of wood, dry enough to burn.
pub(crate) const WOOD_T_M3: f32 = 0.6;

/// Where this part of the beasts would not live through the winter, hay is worth all that they would
/// leave.
const HAY_PRESSES: f64 = 0.3;

/// How often crops and the worth of plant food are weighed against each other, and how much of
/// the way the worth goes each time.
const ROUNDS: usize = 12;
const TOWARDS: f64 = 0.3;

impl<'a> Eye<'a> {
    /// He goes by what he has done so far, and by who holds the wood today.
    pub fn of(f: &'a Fields, look: &'a Look<'a>, i: usize) -> Eye<'a> {
        let (p, farm) = (&f.lay.place[i], &f.farms[i]);
        let patience = prices::patience(look, farm.key);
        let mut eye = Eye {
            look, f, rules: SoilRules::of(look.givens), i, p, farm, soil: &f.soils[i], ground: &f.ground[i], patience, habit: prices::habit(look, farm.key, patience), woods: Vec::new(),
            took: Cell::new(farm.took), years: Cell::new(false), keeper: keeper(f, look, i),
        };
        eye.woods = eye.good_trees();
        eye
    }

    /// What a market would make of the tract as it is used now, at the prices of ordinary years.
    pub fn in_ordinary_years(&self, town: usize, road: Road) -> Reckon {
        self.years.set(true);
        let r = self.reckon(town, road, self.farm.works(tilled(self.ground)));
        self.years.set(false);
        r
    }
}

impl Eye<'_> {
    fn good_trees(&self) -> Vec<(u16, f64, f64)> {
        let all = self.look.facts;
        let old = self.look.land.tracts[TractId(self.i as u32)].old_land;
        let mut out: Vec<(u16, f64, f64)> = Vec::new();
        for (id, plant) in all.plants.iter() {
            let Some((m3, years)) = self.f.lay.kinds[id.index()] else { continue };
            if !plant.home.is_empty() && !plant.home.contains(&old) { continue; }
            let fit = climate_fit(&plant.limits, self.p, self.p.rain_year as f64, self.p.dry_months as f64)
                * wet_fit(&plant.limits, self.p.wet as f64)
                * steep_fit(&plant.limits, self.p.slope as f64);
            if fit > 0.3 { out.push((id.index() as u16, m3 as f64 * fit, years as f64)); }
        }
        out.sort_by(|a, b| (b.1 / b.2).total_cmp(&(a.1 / a.2)).then(a.0.cmp(&b.0)));
        out.truncate(6);
        out
    }

    fn gate(&self, town: usize, road: Road) -> Gate<'_> {
        let lay = &self.f.lay;
        let tf = &self.f.towns[town];
        let all = self.look.facts;
        let id = TownId(town as u32);
        let wage = tf.wage.max(1e-5) as f64;
        let tonne = road.tonne as f64;
        let day_hours = cost::day_hours(self.look, id);
        let (mut sells, mut way) = (Vec::with_capacity(lay.goods.len()), Vec::with_capacity(lay.goods.len()));
        for (k, good) in lay.goods.iter().enumerate() {
            let g = &all.goods[*good];
            let ware = all.ware(facts::Ware::Good(*good));
            // Half what the town says, half what he makes of the prices himself, by ratio, so
            // that one wild market does not turn a field over. Of a town where he does not sell he knows what is told.
            let home = self.f.town_of[self.i] == id.0;
            let line = if home { prices::line(self.look, id, ware).copied().unwrap_or_default() } else { self.look.board.ware_heard(TownId(self.f.town_of[self.i]), LivesOn::Land, id, ware) };
            let town_says = tf.price(k as u16);
            let own = Ahead::of(&self.habit, &line.seen(), None);
            let now = maths::sqrt(town_says.max(0.0) * own.map_or(town_says, |a| a.now));
            // But he sells none of it this week. What he sows now is reaped and sold in a year or so, and an orchard bears when his
            // children are grown. So he asks himself whether it will still fetch that then ([`judging::Ahead`]).
            let ahead = Ahead { now, usual: own.map_or(now, |a| a.usual) };
            let price = if self.years.get() { ahead.from_then_on(self.look.givens, 0.0, self.patience) } else { ahead.in_years(self.look.givens, prices::sold_in(self.look, tf, k)) };
            // And a town does not pay more for all that its fields bear than it does now.
            let price = price * tf.fetches.get(k).copied().unwrap_or(1.0) as f64;
            let (net, off) = match g.travels {
                Travels::OnFoot => {
                    let days = (road.km / lay.walks[k]) as f64;
                    let drover = days * day_hours * wage * g.weight_t / self.look.given(&DROVE_T);
                    // Each day takes its part of what the day before has left.
                    let thin = price * (1.0 - maths::exp(-days * self.look.given(&WALK_THINS)));
                    (price - drover - thin, drover + thin)
                }
                Travels::Never => (0.0, 0.0),
                _ => {
                    // A day of gathering and waiting for the cart, and the way itself.
                    // Both only for what goes to town; the village buys at the barn.
                    let share = 1.0 - tf.stays(k);
                    let days = (1.0 + road.km as f64 / self.look.given(&CART_KM_DAY)) * share;
                    let kept = maths::exp(-g.spoils_a_day * days);
                    (price * kept - tonne * g.weight_t * share, tonne * g.weight_t * share + price * (1.0 - kept))
                }
            };
            sells.push(net.max(0.0));
            way.push(off.min(price).max(0.0));
        }
        // What would not keep until it is in town is made up at the farm, if it leaves more so.
        for c in &lay.churns {
            let made = crate::dairy::worth(self.look, id, c, &|k| sells[k as usize], wage);
            let from = c.from as usize;
            if let Some(made) = made.filter(|w| *w > sells[from]) {
                sells[from] = made;
                way[from] = c.gives.iter().map(|(k, n)| way[*k as usize] * *n as f64).sum::<f64>() / c.each.max(1e-6) as f64;
            }
        }
        let busy = tf.harvest_wage.max(1e-5) as f64;
        let mut hour = [0.0; JOBS];
        for (job, h) in hour.iter_mut().enumerate() {
            let pay = if matches!(job, REAPING | LIFTING | PICKING | HAYING) { busy } else { wage };
            *h = tf.hour(lay, job, pay, if matches!(job, THRESHING | BEASTS) { 1.0 } else { self.p.level as f64 });
        }
        // What fodder costs whoever has beasts, by the dry tonne: what it would leave him if he sold
        // it, for he is a cart's way from the town and hay is all bulk. Where that is next to
        // nothing it costs him the work of making it, as long as nobody in town has it for less.
        let costs = |k: u16| sells[k as usize].max(tf.price(k).min(lay.hours_in[k as usize] as f64 * wage));
        let least = |list: &[(u16, f32)]| list.iter().map(|(k, dry)| costs(*k) / *dry as f64).filter(|p| *p > 0.0).fold(f64::INFINITY, f64::min);
        let or = |p: f64, hours: f64| if p.is_finite() { p } else { hours * wage };
        let (hay_t, corn_t) = (or(least(&lay.rough), 40.0), or(crate::feed::last_of_it(lay, tf, costs), 200.0));
        // Only what is really sold there. A price somebody might ask one day feeds no field.
        let brought = lay.dressings.iter().map(|d| {
            let price = prices::line(self.look, id, self.look.facts.ware(facts::Ware::Good(d.good)))?.price?.to_f64();
            let way = (road.tonne as f64 + self.look.given(&SPREAD_HOURS) * hour[OTHER]) * self.look.facts.goods[d.good].weight_t;
            Some((way, price + way))
        });
        let brought = brought.collect();
        Gate { tf, town: id, sells, way, hour, brought, hay_t, corn_t }
    }

    /// What a hectare under a crop brings and costs, before the food it takes.
    fn crop(&self, gate: &Gate, c: usize, works: [f64; 3]) -> Option<(Claim, soil::Bears)> {
        let crop = &self.f.lay.crops[c];
        if !gate.tf.crops[c] || self.f.lay.new_crop[c].is_some_and(|n| self.took.get() & (1 << n) == 0) { return None; }
        let b = soil::bears(&self.rules, &self.f.lay, self.i, works, self.soil, c, gate.tf.yields[c] as f64);
        if b.tonnes <= crop.yields as f64 * 0.02 { return None; }
        let mut claim = Claim::default();
        // The seed of the next year is so much for a hectare, however little stands on this one.
        for (k, n) in crop.leaves(b.tonnes, 1.0) {
            claim.gross += n * gate.sells[k as usize];
            claim.road += n * gate.way[k as usize];
        }
        let more = b.tonnes / (crop.yields as f64).max(1e-6);
        for job in 0..JOBS {
            let by = match job { REAPING | LIFTING | PICKING | HAYING => 0.4 + 0.6 * more, THRESHING => more, _ => 1.0 };
            claim.work += crop.hours[job] as f64 * by * gate.hour[job];
        }
        // Wages are paid through the year and the corn is sold after it.
        claim.cost = claim.work * (1.0 + self.patience * 0.5);
        // What stands for years gives nothing at first.
        if crop.waits > 0.0 { claim.gross *= maths::discount(self.patience, crop.waits as f64); }
        Some((claim, b))
    }

    /// Fills the ploughland: which crops, on how much of it.
    fn plough(&self, gate: &Gate, works: [f64; 3]) -> (Vec<(u16, f64)>, Claim, [f64; 3]) {
        let lay = &self.f.lay;
        let again = self.look.given(&SAME_AGAIN);
        let list: Vec<(u16, Claim, soil::Bears)> =
            (0..lay.crops.len()).filter(|c| lay.crops[*c].cover == PLOUGH).filter_map(|c| self.crop(gate, c, works).map(|(a, b)| (c as u16, a, b))).collect();
        if list.is_empty() { return (Vec::new(), Claim::default(), [0.0; 3]); }
        let pool = self.soil.food.map(|x| (x as f64).max(1.0));
        let mut food = [0.0; 3];
        let mut shares = vec![0.0; list.len()];
        let mut picked: Vec<usize> = (0..list.len()).collect();
        // Crops decide what the soil's food is worth, and the worth of the food decides the
        // crops. On poor ground nearly all of a crop is owed to the food in it: with food for
        // nothing every crop pays, and at what they would all give for it none does. So the two
        // come towards each other in small steps, or they would swing for ever, and a field would
        // lie bare on which oats bring twenty times their cost.
        for round in 0..ROUNDS {
            let rests: f64 = picked.iter().filter(|n| lay.crops[list[**n].0 as usize].rests).map(|n| shares[*n]).sum();
            let sown: f64 = shares.iter().sum::<f64>().max(1e-9);
            let rest = soil::lies_fallow(&self.rules, gate.tf.rest as f64, rests, sown);
            let claims: Vec<(f64, f64)> = picked.iter().map(|n| (list[*n].1.gross, list[*n].1.cost + self.eats(&list[*n], food))).collect();
            let got = fill(&claims, again, 1.0 - rest);
            shares = vec![0.0; list.len()];
            for (n, s) in picked.iter().zip(got) { shares[*n] = s; }
            if round + 1 == ROUNDS { break; }
            let worth = self.worth_of_food(gate, &list, &shares, pool);
            for j in 0..3 { food[j] += (worth[j] - food[j]) * TOWARDS; }
            if round == ROUNDS / 2 {
                picked.sort_by(|a, b| shares[*b].total_cmp(&shares[*a]).then(a.cmp(b)));
                picked.truncate(FIELDS_KEPT);
            }
        }
        let mut whole = Claim::default();
        let mut plan = Vec::new();
        for n in &picked {
            let s = shares[*n];
            if s <= 0.02 { continue; }
            let mut claim = list[*n].1;
            claim.cost += self.eats(&list[*n], food);
            whole.add(&claim, s, 1.0 - again * s);
            plan.push((list[*n].0, s));
        }
        // Ground at rest is ploughed too, once or twice, to kill the weeds.
        let sown: f64 = plan.iter().map(|p| p.1).sum();
        let fallow = (1.0 - sown).max(0.0) * self.look.given(&FALLOW_HOURS) * gate.hour[PLOUGHING];
        whole.cost += fallow;
        whole.work += fallow;
        (plan, whole, food)
    }

    /// Pounds of plant food that a hectare of a crop takes out. Below nought for what leaves
    /// more than it found.
    fn eats(&self, (c, _, b): &(u16, Claim, soil::Bears), food: [f64; 3]) -> f64 {
        let npk = self.f.lay.crops[*c as usize].npk;
        (0..3).map(|j| food[j] * npk[j] as f64 * b.tonnes).sum()
    }

    /// What one kilogram more in the ground is worth: the corn it adds each year, for as many
    /// years as it stays. No more than the same food costs out of a sack.
    fn worth_of_food(&self, gate: &Gate, list: &[(u16, Claim, soil::Bears)], shares: &[f64], pool: [f64; 3]) -> [f64; 3] {
        let mut worth = [0.0; 3];
        for j in 0..3 {
            let (mut adds, mut taken) = (0.0, 0.0);
            for ((c, claim, b), s) in list.iter().zip(shares) {
                if *s <= 0.0 { continue; }
                adds += s * b.more[j] * claim.gross / b.tonnes.max(1e-9);
                taken += s * (self.f.lay.crops[*c as usize].npk[j] as f64).max(0.0) * b.tonnes;
            }
            worth[j] = adds / (self.patience + self.rules.lost[j] + taken / pool[j]);
        }
        for (d, brought) in self.f.lay.dressings.iter().zip(&gate.brought).filter(|(d, _)| d.does == Dresses::Feeds) {
            let Some((_, pounds)) = brought else { continue };
            let of_sack: f64 = (0..3).map(|j| worth[j] * d.holds[j] as f64).sum();
            // A sack of phosphate makes no nitrogen cheaper.
            if of_sack > *pounds { for j in (0..3).filter(|j| d.holds[*j] > 0.0) { worth[j] *= pounds / of_sack; } }
        }
        worth
    }

    /// Everything this market would make of the tract.
    fn reckon(&self, town: usize, road: Road, works: [f64; 3]) -> Reckon {
        let lay = &self.f.lay;
        let gate = self.gate(town, road);
        let mut r = Reckon { town, road, ..Reckon::default() };
        let (plan, plough, food) = self.plough(&gate, works);
        (r.plan, r.uses[PLOUGH], r.food) = (plan, plough, food);

        // Hay, trees that bear, coppice: the best of each kind.
        for c in 0..lay.crops.len() {
            let cover = lay.crops[c].cover;
            if cover == PLOUGH { continue; }
            let Some((mut claim, b)) = self.crop(&gate, c, works) else { continue };
            if cover != PLANTED { claim.cost += self.eats(&(c as u16, claim, b), food).max(0.0); }
            let place = match cover { MEADOW => &mut r.hay, ORCHARD => &mut r.trees, _ => &mut r.coppice };
            if place.is_none() || claim.leaves() > r.uses[cover].leaves() {
                *place = Some(c as u16);
                r.uses[cover] = claim;
                if cover == MEADOW { r.hay_ha = b.tonnes * lay.rough.iter().filter(|k| k.0 == lay.crops[c].gives[0].0).map(|k| k.1 as f64).sum::<f64>(); }
            }
        }

        // Timber. What a stem is worth where it stands, and what a wood leaves that is felled
        // a piece at a time so that it lasts.
        let at = |k: Option<u16>| k.map_or(0.0, |k| gate.sells[k as usize]);
        r.stump = at(lay.ids.timber) + self.look.given(&BRANCHES_T) * at(lay.ids.firewood) - self.look.given(&FELL_HOURS) * gate.hour[FELLING];
        let weight = lay.ids.timber.map_or(0.0, |k| self.look.facts.goods[lay.goods[k as usize]].weight_t);
        r.cords = (at(lay.ids.firewood) - self.look.given(&CORD_HOURS) * gate.hour[FELLING]) * weight;
        let asks = forest::asks(self.look.givens, self.keeper, self.patience);
        let thins = self.look.given(&THINNED);
        let grows = gate.tf.grows.max(0.1) as f64;
        // What comes up again by itself, felled at the age that whoever holds it can wait for.
        if let Some(Some((m3, years))) = lay.kinds.get(self.p.kind as usize) {
            let stand = forest::Stand { m3: *m3 as f64 * self.p.trees as f64, years: *years as f64 / grows, timber: r.stump, cords: r.cords, planting: 0.0 };
            if let Some(w) = forest::woodman(&stand, asks, thins) {
                r.uses[WOOD].gross = w.leaves;
                r.fells[0] = w.fells;
            }
        }
        // Planting: paid now, and felled when somebody else is old.
        let planting = self.look.given(&PLANT_HOURS) * gate.hour[OTHER];
        for (kind, m3, years) in &self.woods {
            let stand = forest::Stand { m3: *m3, years: years / grows, timber: r.stump, cords: r.cords, planting };
            let Some(w) = forest::woodman(&stand, asks, thins) else { continue };
            let claim = Claim { gross: w.leaves, ..Claim::default() };
            if r.coppice.is_none() && r.plant.is_none() || claim.leaves() > r.uses[PLANTED].leaves() {
                r.plant = Some(*kind);
                r.uses[PLANTED] = claim;
                r.fells[1] = w.fells;
            }
        }
        if r.plant.is_some() { r.coppice = None; }

        self.graze(&gate, &mut r);

        // The whole tract as it is used now. Wild ground counts by what it could be made.
        let area = self.ground.iter().sum::<f32>().max(0.1) as f64;
        let spread = self.look.given(&GROUND_SPREAD);
        r.worth = (0..COVERS).map(|u| { let ha = self.ground[u] as f64; ha * (r.uses[u].gross * (1.0 - spread * ha / area) - r.uses[u].cost) }).sum();
        if farmed(self.ground) < 1.0 { r.worth = r.uses.iter().map(Claim::leaves).fold(0.0, f64::max) * area; }
        r
    }

    /// One grown beast of a kind in the course of a year on this tract, with the young it has.
    /// `dung_t` is what a tonne of its dung is worth on the fields. None where nobody knows how to
    /// keep it or it would not live.
    fn beast(&self, gate: &Gate, h: usize, dung_t: f64) -> Option<Beast> {
        let lay = &self.f.lay;
        let (p, herd) = (self.p, &lay.herds[h]);
        if !gate.tf.herds[h] { return None; }
        let fit = thrives(p, herd);
        // A shed keeps out some of the weather.
        let fit = if herd.shed { fit.max(0.5) } else { fit };
        if fit < 0.1 { return None; }
        let gives = gate.tf.gives[h] as f64 * fit;
        let mut one = Claim::default();
        for (k, n) in &herd.gives {
            one.gross += *n as f64 * gives * gate.sells[*k as usize];
            one.road += *n as f64 * gives * gate.way[*k as usize];
        }
        let living = one.gross;
        let weight = |list: &[(u16, f32)]| list.iter().map(|(k, n)| *n as f64 * self.look.facts.goods[lay.goods[*k as usize]].weight_t).sum::<f64>();
        let dead = |list: &[(u16, f32)]| list.iter().map(|(k, n)| *n as f64 * gate.sells[*k as usize]).sum::<f64>();
        let kill = self.look.given(&KILL_HOURS) * gate.hour[OTHER];
        let killed = dead(&herd.killed) - herd.weight as f64 * kill;
        // Of the young that live some are brought up, to take the place of the old ones or to be
        // sold, and the others go to the butcher in their first weeks.
        let rears = gate.tf.rears.get(h).copied().unwrap_or(herd.reared);
        // Each of them counts for more than one of 1750 where it is better bred.
        let better = gate.tf.meat[h] as f64;
        let born = herd.born as f64 * self.look.given(&YOUNG_LIVE) * fit * better;
        // What a beast will bring that is born this year, and not what one brings today.
        let (now, breed) = (gate.tf.price(herd.good), gate.tf.breed.get(h).copied().unwrap_or_default());
        let later = if breed.hopes > 0.0 && now > 0.0 { breed.hopes as f64 / now } else { 1.0 };
        let sold = (gate.sells[herd.good as usize] * later).max(killed);
        one.gross += born * rears as f64 * sold;
        one.road += born * rears as f64 * gate.way[herd.good as usize];
        one.gross += born * (1.0 - rears as f64) * (dead(&herd.calf) - weight(&herd.calf) * DEAD_WEIGHT * kill).max(0.0);
        let young = one.gross - living;
        one.gross += herd.dung as f64 * dung_t;
        // Machines help with the milking and with nothing else in a byre.
        let hour = gate.tf.hour(lay, BEASTS, gate.tf.wage.max(1e-5) as f64, if herd.milked { 1.0 } else { 0.0 });
        one.work = herd.hours as f64 * hour;
        let (eats, grass) = (herd.eats_with(rears) as f64, herd.grass as f64);
        let hay_t = eats * grass * p.winter as f64 * (1.0 - self.look.given(&FOGGAGE)) * (1.0 - gate.tf.winters.moves());
        // On grass alone it would leave him less. He gives it corn where that costs less than he would lose, and else he goes without.
        let corn = if herd.shed { eats * (1.0 - grass) * gate.corn_t } else {
            let [loses, pays] = crate::feed::without_corn(self.look, herd, eats, gate.corn_t, sold.max(0.0) * better, living, young.max(0.0));
            pays.min(loses)
        };
        let hay = hay_t * gate.hay_t;
        let waits = self.patience * gate.tf.price(herd.good) * better * (1.0 + 0.5 * herd.born as f64 * rears as f64);
        one.cost = one.work + hay + corn + waits;
        Some(Beast { all: one, brings: [living, young], hay, corn, waits, eats, hay_t, fit })
    }

    fn graze(&self, gate: &Gate, r: &mut Reckon) {
        let lay = &self.f.lay;
        let p = self.p;
        let mut dung = soil::dung(self.look);
        dung[0] *= soil::dung_counts(&self.rules, self.patience);
        let on_fields = tilled(self.ground) > 0.5;
        let dung_t: f64 = if on_fields { (0..3).map(|j| r.food[j] * dung[j]).sum::<f64>() * self.look.given(&DUNG_KEPT) } else { 0.0 };
        let mut list: Vec<(u16, Claim, f64)> = Vec::new();
        // For a hectare: what they would give for hay, and dry tonnes of it.
        let mut hay: Vec<[f64; 2]> = Vec::new();
        let mut brings: Vec<[f64; 2]> = Vec::new();
        for (h, herd) in lay.herds.iter().enumerate() {
            let Some(beast) = self.beast(gate, h, dung_t) else { continue };
            let one = beast.all;
            if herd.shed {
                let paid = one.gross - one.cost;
                let free = paid + beast.corn;
                if r.shed.is_none_or(|s| paid.max(free * 0.2) > s.1.max(s.2 * 0.2)) { r.shed = Some((h as u16, paid, free, one.cost)); }
                continue;
            }
            let (eats, grass) = (beast.eats, herd.grass as f64);
            let summer = (1.0 - p.winter as f64).max(0.1);
            let heads = p.grass as f64 * self.look.given(&GRASS_EATEN) / (eats * grass * summer).max(1e-6);
            let mut claim = Claim::default();
            claim.add(&one, heads, 1.0);
            // Fences, once in some years. Where a hectare feeds next to nothing nobody fences it, and
            // the herder keeps them together: that is a range, and farther in "the fences get
            // tighter" (Stella, 22 Dec).
            let feeds = heads * eats * grass / self.look.given(&FENCED_FROM_T);
            let fence = self.look.given(&FENCE_HOURS) * feeds.min(1.0) * gate.hour[OTHER];
            claim.cost += fence;
            claim.work += fence;
            if claim.leaves() > 0.0 { r.pays |= 1 << h; }
            if claim.leaves() > 0.0 || self.f.lives[self.i].herds.iter().any(|b| b.kind == h as u16) {
                list.push((h as u16, claim, heads));
                hay.push([heads * (one.gross - one.cost + beast.hay), heads * beast.hay_t]);
                brings.push(beast.brings.map(|x| heads * x));
            }
        }
        let bend = self.look.given(&SAME_BEASTS);
        let claims: Vec<(f64, f64)> = list.iter().map(|l| (l.1.gross, l.1.cost)).collect();
        let mut shares = fill(&claims, bend, 1.0);
        // Two kinds at the most graze together.
        let mut order: Vec<usize> = (0..list.len()).collect();
        order.sort_by(|a, b| shares[*b].total_cmp(&shares[*a]).then(a.cmp(b)));
        for n in order.iter().skip(BEASTS_KEPT - 1) { shares[*n] = 0.0; }
        let sum: f64 = shares.iter().sum();
        if sum <= 1e-6 {
            // Nothing pays. Show the least bad, so that the ground goes over to something else.
            if let Some(best) = list.iter().max_by(|a, b| a.1.leaves().total_cmp(&b.1.leaves()).then(b.0.cmp(&a.0))) { r.uses[PASTURE] = best.1; }
            return;
        }
        let mut whole = Claim::default();
        for (n, s) in shares.iter().enumerate().filter(|s| *s.1 > 0.0) {
            let s = s / sum;
            whole.add(&list[n].1, s, 1.0 - bend * s);
            r.herds.push((list[n].0, s, list[n].2));
            r.beasts_bring.push((list[n].0, brings[n].map(|x| x * s * (1.0 - bend * s))));
        }
        let (gives, eaten) = shares.iter().zip(&hay).fold((0.0, 0.0), |a, (s, h)| (a.0 + s * h[0], a.1 + s * h[1]));
        r.hay_bears = if eaten > 1e-9 { (gives / eaten).max(0.0) } else { 0.0 };
        r.uses[PASTURE] = whole;
    }

    /// What of everything new he takes to this year. A crop he puts into his plan and reckons the whole
    /// tract again; better seed and better beasts he counts by what he sells.
    fn new_things(&self, r: &Reckon) -> (u32, u32) {
        let lay = &self.f.lay;
        let ha = |u: usize| self.ground[u] as f64;
        let whole: f64 = (0..COVERS).map(|u| ha(u) * r.uses[u].cost).sum();
        let brings = [ha(PLOUGH) * r.uses[PLOUGH].gross, (ha(WOOD) + ha(PLANTED)) * r.uses[WOOD].gross.max(r.uses[PLANTED].gross)];
        let grass = ha(PASTURE) + ha(COMMON);
        let herds: Vec<(&str, [f64; 2])> = r
            .beasts_bring
            .iter()
            .map(|(h, [living, young])| {
                // Whoever breeds for the plough does not breed for meat (`prices::learn`).
                let young = if lay.draws[*h as usize] { 0.0 } else { *young };
                (self.look.facts.herds[lay.herds[*h as usize].id].name.as_str(), [living * grass, young * grass])
            })
            .collect();
        let crops: Vec<(&str, f64)> = r.plan.iter().map(|(c, s)| (self.look.facts.crops[lay.crops[*c as usize].id].name.as_str(), *s)).collect();
        let town = TownId(r.town as u32);
        taking::goes_over(self.look, lay, self.farm, town, whole, |n, took| {
            let id = lay.new[n];
            let more = taking::would_bring(self.look, &self.look.facts.ideas[id], self.look.board.known[(town, id)].skill as f64, brings, &crops, &herds);
            if !lay.new_crop.contains(&Some(n as u8)) { return Some(more); }
            self.took.set(took | (1 << n));
            let with = self.reckon(r.town, r.road, self.farm.works(tilled(self.ground)));
            self.took.set(took);
            let without = if took == self.farm.took { r.worth } else { self.reckon(r.town, r.road, self.farm.works(tilled(self.ground))).worth };
            Some(more + with.worth - without)
        })
    }

    // ------------------------------------------------------------ making up his mind

    fn settle(&self, r: &Reckon) -> Verdict {
        let gate = self.gate(r.town, r.road);
        let mut v = Verdict { tract: self.i, town: r.town, road: r.road, trees: r.trees, coppice: r.coppice, hay: r.hay, pays: r.pays, plan: [(NONE, 0.0); FIELDS_KEPT], herds: [(NONE, 0.0); BEASTS_KEPT], ..Verdict::default() };
        for (n, (c, s)) in r.plan.iter().take(FIELDS_KEPT).enumerate() { v.plan[n] = (*c, *s as f32); }
        let mut g = *self.ground;
        held::bread_first(self.f, self.i, self.farm.own, gate.tf.small.eats, &mut v.plan);
        // What is sown is chosen by what it will fetch in a year. But who grubs up a wood or lays down a field to grass does it
        // for ten years, and neither one dear summer nor two pay for that. By the prices of the month a country broke up half
        // as much ground again as it had under the plough, within eight months of its first dear bread, and had
        // no hands left to weed what stood there.
        self.years.set(true);
        let far = self.reckon(r.town, r.road, self.farm.works(tilled(self.ground)));
        let long = self.gate(r.town, r.road);
        self.years.set(false);
        self.move_ground(&long, &self.with_hay(&long, &far), &mut v, &mut g);
        self.stock(&gate, r, &mut v, &g);
        self.feed(&gate, r, &mut v, &g);
        self.dig(&gate, r, &mut v, &g);
        (v.keeper, v.fells) = (self.keeper, r.fells);
        self.keeps_a_wood(&gate, &mut v, &g);

        let used = farmed(&g) as f64;
        let whole = of_the_farmed(r, self.look, &g);
        if used > 0.05 {
            let n = 1.0 / used;
            v.rent = (whole.leaves() * n) as f32;
            v.parts = [(whole.gross + whole.road) * n, -whole.work * n, -whole.road * n, -(whole.cost - whole.work) * n].map(|x| x as f32);
            let wage = gate.tf.wage.max(1e-6) as f64;
            let hour = if gate.tf.small.hour > 0.0 { gate.tf.small.hour as f64 } else { wage * self.look.given(&FIRST_PLACE) };
            v.would = held::would_hold(self.look, whole.work * n, self.machines(&gate, &v, &g) * n, wage, hour) as f32;
            v.own = held::drifts(self.look, gate.tf, self.farm.own, v.would as f64);
        }
        v
    }

    /// The part of the beasts that the grass of so much ground would feed in summer which its own hay
    /// and what the neighbours can spare feed in winter.
    fn carries(&self, gate: &Gate, r: &Reckon, g: &Ground, crowd: f64) -> f64 {
        let grazing = winter::grazing(g, self.f.lives[self.i].turf, crowd);
        let wants = winter::wants(self.look, self.p, gate.tf, grazing);
        if wants <= 0.0 { return 1.0; }
        let has = winter::brings(self.look, &self.rules, &self.f.lay, gate.tf, self.i, self.farm.works(tilled(self.ground)), self.soil, g, r.plan.iter().copied(), r.hay);
        winter::carried(wants, has, gate.tf.winters.lent as f64)
    }

    /// The part of the grass here that there will be beasts for in a year: those of its own if every one
    /// of their young were brought up, and beyond them as many as others part with. Farmers used to
    /// turn field after field to grass because a full pasture would have paid, and it stood empty for
    /// ten years while the herds bred.
    fn stocked(&self, gate: &Gate) -> f64 {
        let (lay, tf) = (&self.f.lay, gate.tf);
        let live = &self.f.lives[self.i];
        let feeds = winter::grazing(self.ground, live.turf, 1.0) * self.p.grass as f64 * self.look.given(&GRASS_EATEN);
        if feeds <= 0.0 { return 1.0; }
        let summer = (1.0 - self.p.winter as f64).max(0.1);
        let grass = |h: usize| { let k = &lay.herds[h]; if k.shed { 0.0 } else { (k.eats * k.grass) as f64 } };
        let own: f64 = live.herds.iter().filter(|b| b.kind != NONE).map(|b| {
            let k = &lay.herds[b.kind as usize];
            let grows = 1.0 + (k.born as f64 * self.look.given(&YOUNG_LIVE) - 1.0 / k.life as f64).max(0.0);
            b.heads as f64 * grows * grass(b.kind as usize) * summer
        }).sum();
        let all = |list: &[f32]| list.iter().enumerate().map(|(h, n)| *n as f64 * grass(h)).sum::<f64>();
        let (short, spare) = (all(&tf.short), all(&tf.pens));
        let bought = if short > 1.0 { (spare / short).min(1.0) } else { 1.0 };
        let own = (own / feeds).min(1.0);
        own + (1.0 - own) * bought
    }

    /// The same uses of the ground as this farmer weighs them who has beasts to bring through a
    /// winter. Where the barn does not carry all that the pasture would feed, some of the pasture is
    /// wasted on him, and a hectare more of hay is worth what those beasts would leave that it keeps
    /// alive. So meadow and pasture come to stand in the proportion that the winter asks for.
    ///
    /// And grass is worth what the beasts on it bring, so an empty pasture is worth nothing
    /// ([`Eye::stocked`]).
    fn with_hay(&self, gate: &Gate, r: &Reckon) -> Reckon {
        let mut r = self.wintered(gate, r, self.ground);
        let stocked = self.stocked(gate);
        r.uses[PASTURE].only(stocked);
        r
    }

    /// The same where so much of each ground is there, and as many beasts on the grass as it feeds.
    fn wintered(&self, gate: &Gate, r: &Reckon, g: &Ground) -> Reckon {
        let mut r = r.clone();
        let carries = self.carries(gate, &r, g, 1.0);
        if carries >= 1.0 || r.herds.is_empty() { return r; }
        r.uses[PASTURE].only(carries);
        let lacks = ((1.0 - carries) / HAY_PRESSES).min(1.0);
        r.uses[MEADOW].gross = r.uses[MEADOW].gross.max(r.hay_ha * r.hay_bears * lacks);
        r
    }

    /// Pounds a year that teams and machines cost on the fields of a tract, of all that is paid for
    /// work there. Whoever minds them is paid like other hands and is not in it.
    fn machines(&self, gate: &Gate, v: &Verdict, g: &Ground) -> f64 {
        let lay = &self.f.lay;
        let wage = gate.tf.wage as f64;
        let of = |c: u16, ha: f64| -> f64 {
            let crop = &lay.crops[c as usize];
            (0..JOBS)
                .flat_map(|job| gate.tf.using(job).map(move |(tool, part)| (job, tool, part as f64)))
                .filter_map(|(job, tool, part)| {
                    let h = lay.helpers.get(tool.helper as usize)?;
                    let level = if job == THRESHING { 1.0 } else { self.p.level as f64 };
                    Some(crop.hours[job] as f64 * h.share as f64 * level * part * without_hands(h, &tool, wage) * ha)
                })
                .sum()
        };
        let sown: f64 = v.plan.iter().filter(|p| p.0 != NONE).map(|(c, share)| of(*c, (share * g[PLOUGH]) as f64)).sum();
        sown + v.hay.map_or(0.0, |c| of(c, g[MEADOW] as f64)) + v.trees.map_or(0.0, |c| of(c, g[ORCHARD] as f64))
    }

    /// Who could break new ground here. The farm that hires reckons by the wage, and has as many hours as it has coin for. Families who have
    /// ground here break it in hours that they have over, and reckon one of those at what it is worth to them. For the work on it afterwards they need half as
    /// many hours again as a great farm, each at what it would bring them elsewhere: it is the sum by which they hold a
    /// field at all ([`held::would_hold`]), and the days of a team they pay for dearer than that farm. They take no more than the hours that they are idle in a year would keep.
    fn breakers(&self, gate: &Gate, r: &Reckon, v: &Verdict) -> Vec<Breaker> {
        let (tf, s) = (gate.tf, &gate.tf.small);
        let farm = Breaker { whose: Whose::Farm, hour: gate.hour[OTHER], saves: [0.0; COVERS], hours: tf.could[0] as f64, ha: f64::INFINITY };
        let theirs = self.farm.own as f64 * held::fields_of(self.ground) as f64;
        if theirs < 0.1 || !s.shared { return vec![farm]; }
        let wage = (tf.wage as f64).max(1e-9);
        let hour = if s.hour > 0.0 { s.hour as f64 } else { wage * self.look.given(&FIRST_PLACE) };
        let over = if s.over_at > 0.0 { s.over_at as f64 } else { hour };
        let ha = (s.keeps - s.open[0] - s.takes[0] - s.fresh) as f64;
        let part = 1.0 - hour * (1.0 + self.look.given(&SMALL_HOURS)) / wage;
        let saves = std::array::from_fn(|u| {
            let mut one = [0.0; COVERS];
            one[u] = 1.0;
            let machines = self.machines(gate, v, &one);
            (r.uses[u].work - machines).max(0.0) * part - machines * self.look.given(&SMALL_DEARER)
        });
        vec![farm, Breaker { whose: Whose::Families, hour: over, saves, hours: tf.could[1] as f64, ha }]
    }

    /// Hands ground over from the use that leaves least to the one that leaves most, as far
    /// as a farmer gets in a year. What is a field already is turned over at once. New ground has to be broken first, and whoever would break it
    /// looks at the hours that he has himself.
    fn move_ground(&self, gate: &Gate, r: &Reckon, v: &mut Verdict, g: &mut Ground) {
        let area = g.iter().sum::<f32>() as f64;
        if area < 0.5 { return; }
        let spread = self.look.given(&GROUND_SPREAD);
        let pace = 1.0 / self.look.given(&COURSE_YEARS);
        let leaves = |u: usize, ha: f32| r.uses[u].gross * (1.0 - 2.0 * spread * ha as f64 / area) - r.uses[u].cost;
        // The common is grass as well, and the best of it went to that as much as to his own. The plan of an old country parts all grass in two halves, one
        // of them common: for as long as each farmer saw only his own, the whole country ran to clear as much again in its first year, and its woods went with it.
        let margin = |g: &Ground, u: usize| leaves(u, if u == PASTURE { g[PASTURE] + g[COMMON] } else { g[u] });
        let woods = &self.f.woods[self.i];
        let stand: f64 = woods.ages.iter().sum::<f32>() as f64;
        let could = (g[WILD] + g[IDLE] + g[WOOD]) as f64;
        // Trees on a hectare of ground nobody ploughs, and the timber in them.
        let thick = if could > 0.0 { (stand / could).min(1.0) } else { 0.0 };
        let m3 = self.f.lay.kinds.get(woods.kind as usize).copied().flatten().map_or(0.0, |k| k.0 as f64);
        let timber = if could > 0.0 { woods.ages.iter().zip(GROWN).map(|(a, s)| (a * s) as f64).sum::<f64>() * m3 / could } else { 0.0 };
        let common_open = gate.tf.common_open;
        let mut breakers = self.breakers(gate, r, v);
        // Over the sea nobody can be hired to clear: whoever goes there clears for himself.
        if crate::over_sea::parted(self.f, self.look, self.i, gate.town) { breakers.retain(|b| b.whose != Whose::Farm); }
        // As it will lie when all that is meant is done. What somebody has staked out is his.
        let mut p = *g;
        for u in [PLOUGH, PASTURE] {
            let ha = crate::breaks::staked(self.f, self.i, Some(u)).min(p[WILD]);
            (p[WILD], p[u]) = (p[WILD] - ha, p[u] + ha);
        }

        // Families keep the fields that they have their bread from, whatever tea would bring.
        let bread = g[PLOUGH] as f64 * (1.0 - held::to_spare(self.f, self.i, self.farm.own, gate.tf.small.eats));

        // What of each use is free this year, whatever it is turned to. Counted anew for each of five uses, a quarter at a time, an orchard of
        // thirty hectares was down to seven in one night.
        let mut frees: [f64; COVERS] = std::array::from_fn(|u| (g[u] as f64 * pace).min(if u == PLOUGH { g[u] as f64 - bread } else { f64::MAX }));
        let settled = |u: usize| !matches!(u, WILD | IDLE | COMMON | WOOD);
        let mut done: Vec<(usize, usize, usize)> = Vec::new();
        for _ in 0..6 {
            // Which of the breakers, where it is new ground.
            let mut best: Option<(f64, usize, usize, f64, usize)> = None;
            for to in [PLOUGH, MEADOW, PASTURE, ORCHARD, PLANTED, IDLE] {
                let gets = if to == IDLE { 0.0 } else { margin(&p, to) };
                if to != IDLE && r.uses[to].gross <= 0.0 { continue; }
                for from in 0..COVERS {
                    // Where nothing more is free this year nobody asks again, or all his rounds would go by over one bad orchard.
                    if from == to || p[from] < 0.05 || settled(from) && frees[from] < 0.1 || done.contains(&(from, to, 0)) { continue; }
                    let wild = matches!(from, WILD | IDLE | WOOD);
                    if to == IDLE && wild { continue; }
                    // Nobody clears what the state's foresters keep.
                    if matches!(from, WOOD | PLANTED) && self.keeper == Keeper::State { continue; }
                    // The law keeps a common open.
                    if from == COMMON && (common_open || to == IDLE) { continue; }
                    let gives = match from { WILD | IDLE | COMMON => 0.0, _ => margin(&p, from) };
                    // What he hedges in is grass already, as good as his own, and there is no more grass for it than before.
                    let gets = if (from, to) == (COMMON, PASTURE) { leaves(PASTURE, p[PASTURE]) } else { gets };
                    let hours = self.work_to_turn(from, to, thick);
                    if !wild {
                        let gain = gets - gives - hours * gate.hour[OTHER] * self.patience;
                        if gain > 0.0 && best.is_none_or(|b| gain > b.0) { best = Some((gain, from, to, hours, 0)); }
                        continue;
                    }
                    // What the logs bring is reckoned after the felling, and only some of them are
                    // worth the cart. The stumps come later.
                    let logs = timber * r.stump.max(0.0);
                    for (n, b) in breakers.iter().enumerate() {
                        // Woods and what is planted for wood belong to the farm that hires.
                        let theirs = b.whose == Whose::Farm || from != WOOD && to != PLANTED;
                        if !theirs || b.hours < hours * 0.1 || b.ha < 0.1 || done.contains(&(from, to, n + 1)) { continue; }
                        let gain = gets + b.saves[to] - gives - self.breaks(b.hour, to, thick, logs);
                        if gain > 0.0 && best.is_none_or(|b| gain > b.0) { best = Some((gain, from, to, hours, n + 1)); }
                    }
                }
            }
            let Some((gain, from, to, hours, by)) = best else { break };
            done.push((from, to, by));
            let bend = 2.0 * spread * (r.uses[from].gross.max(0.0) + r.uses[to].gross).max(1e-6);
            // Only what is a field today is laid out for something else, and not what somebody has yet to break.
            let there = if settled(from) { g[from] } else { p[from] } as f64;
            let ha = (gain / bend * area * pace).min(if settled(from) { frees[from] } else { there });
            if ha < 0.1 { continue; }
            // The last corner goes with the rest.
            let ha = if there - ha < 0.3 && (from != PLOUGH || bread <= 0.0) { there } else { ha };
            let what = match to { MEADOW => r.hay, ORCHARD => r.trees, PLANTED => r.coppice, _ => None };
            let piece = |whose: Whose, ha: f64| Break { from: from as u8, to: to as u8, whose, what: what.unwrap_or(NONE), ha: ha as f32, left: (ha * hours) as f32, each: hours as f32 };
            if by > 0 {
                let b = &mut breakers[by - 1];
                let ha = ha.min(b.hours / hours.max(1.0)).min(b.ha);
                (b.hours, b.ha) = (b.hours - ha * hours, b.ha - ha);
                (p[from], p[to]) = (p[from] - ha as f32, p[to] + ha as f32);
                v.breaks.push(piece(b.whose, ha));
                if to == PLANTED && r.plant.is_some() { v.rows = r.plant; }
                continue;
            }
            (p[from], p[to]) = (p[from] - ha as f32, p[to] + ha as f32);
            if from == COMMON {
                // Hedges round it, by whoever has it then.
                let own = self.farm.own as f64;
                v.breaks.extend([(Whose::Farm, 1.0 - own), (Whose::Families, own)].map(|(whose, part)| piece(whose, ha * part)));
                if to == PLANTED && r.plant.is_some() { v.rows = r.plant; }
                continue;
            }
            (g[from], g[to]) = (g[from] - ha as f32, g[to] + ha as f32);
            frees[from] -= ha;
            if to == PLANTED && r.plant.is_some() { v.rows = r.plant; }
            v.turns.push((from, to, ha as f32, hours as f32));
        }
        // What has lain idle for years is a wood by then, or nobody's.
        let left = g[IDLE] * 0.08;
        if left > 0.05 {
            let to = if self.p.trees > 0.3 && r.stump > 0.0 { WOOD } else { WILD };
            g[IDLE] -= left;
            g[to] += left;
            v.turns.push((IDLE, to, left, 0.0));
        }
    }

    /// Pounds a year for which a hectare of the waste is worth breaking up to somebody whom an hour costs so much, when the logs on it bring so much:
    /// what the clearing costs, and the grubbing of the stumps some years later, at the interest he asks.
    fn breaks(&self, hour: f64, to: usize, thick: f64, logs: f64) -> f64 {
        let stumps = thick * self.look.given(&cost::given::CLEAR_STUMPS) * maths::discount(self.patience, self.look.given(&cost::given::STUMPS_ROT));
        ((self.work_to_turn(WILD, to, thick) + stumps) * hour - logs).max(0.0) * self.patience
    }

    /// Hours to make a hectare ready for another use, beyond a year's ordinary work.
    fn work_to_turn(&self, from: usize, to: usize, thick: f64) -> f64 {
        let g = |x: &Given| self.look.given(x);
        let open = match from {
            // Beasts are driven onto wild grass as it is, once the trees are down. Only the plough has to
            // turn the sod.
            WILD | IDLE if to == PASTURE => (held::clears(self.look, thick as f32)[0] - held::clears(self.look, 0.0)[0]).max(0.0) as f64,
            WILD | IDLE | WOOD if to != IDLE => held::clears(self.look, thick as f32)[0] as f64,
            // Hedges and ditches round what was open to all.
            COMMON => g(&HEDGE_HOURS),
            _ => 0.0,
        };
        let sets = match to { PLANTED => g(&PLANT_HOURS), ORCHARD => g(&BREAK_HOURS), IDLE => 0.0, _ => 15.0 };
        open + sets
    }

    /// How many beasts of which kinds.
    fn stock(&self, gate: &Gate, r: &Reckon, v: &mut Verdict, g: &Ground) {
        let live = &self.f.lives[self.i];
        // Where everybody may send his beasts nobody sends fewer to spare the grass. They go
        // on until a beast more brings no more than it costs, which is twice as many as one
        // owner would keep who has the whole of it to himself (Gordon 1954). So it is on the waste.
        // On the rest of a common the beasts are counted, and each belongs to a holding.
        let claim = &r.uses[PASTURE];
        let crowd = if gate.tf.common_open { 1.0 + self.look.given(&WASTE) * ((2.0 * (1.0 - claim.cost / claim.gross.max(1e-6))).clamp(1.0, 2.0) - 1.0) } else { 1.0 };
        // And as many as the hay will carry, for a beast has to live through the winter as well.
        let ha = winter::grazing(g, live.turf, crowd) * self.carries(gate, r, g, crowd);
        let mut n = 0;
        for (kind, share, heads) in &r.herds {
            v.herds[n] = (*kind, (ha * share * heads) as f32);
            n += 1;
        }
        let Some((kind, paid, free, cost)) = r.shed else { return };
        let herd = &self.f.lay.herds[kind as usize];
        let has = live.herds.iter().find(|b| b.kind == kind).map_or(0.0, |b| b.heads as f64);
        // A few live on what falls off a farm. Beyond those each asks for bought feed.
        let scraps = self.look.given(&SCRAPS_T) * (g[PLOUGH] + 0.3 * g[WOOD]) as f64 / (herd.eats * (1.0 - herd.grass)).max(1e-3) as f64;
        let few = if free > 0.0 { scraps } else { 0.0 };
        let eager = (paid / cost.max(1e-6)).clamp(-1.0, 1.0);
        let more = (has.max(few * 0.5) - few).max(0.0) * (1.0 + self.look.given(&SHED_PACE) * eager);
        let begins = if paid > 0.0 && farmed(g) > 5.0 { farmed(g) as f64 * 0.02 / herd.weight.max(0.01) as f64 * eager } else { 0.0 };
        v.herds[BEASTS_KEPT - 1] = (kind, (few + more.max(begins)) as f32);
    }

    /// Should the state's foresters take a wood of nobody's into keeping? Where they know how, and a
    /// year's timber out of it is worth more than the forester who walks it. That is where people
    /// come to fell already, for farther out the stem is worth nothing. And only until as much grows
    /// in their forests as the town fells: the rest is there for whoever wants to clear a farm. What somebody has staked out is his.
    fn keeps_a_wood(&self, gate: &Gate, v: &mut Verdict, g: &Ground) {
        let wild = (g[WILD] - crate::breaks::staked(self.f, self.i, None)).max(0.0) as f64;
        let forestry = gate.tf.grows > 1.0;
        if !forestry || self.p.trees < 0.3 || wild < self.look.given(&FOREST_HA) || g[WOOD] + g[PLANTED] > 1.0 { return; }
        if self.look.books.purses_of(Party::State).is_empty() { return; }
        let Some(Some((m3, years))) = self.f.lay.kinds.get(self.p.kind as usize) else { return };
        let at = |k: Option<u16>| k.map_or(0.0, |k| gate.sells[k as usize]);
        let ids = &self.f.lay.ids;
        let timber = at(ids.timber) + self.look.given(&BRANCHES_T) * at(ids.firewood) - self.look.given(&FELL_HOURS) * gate.hour[FELLING];
        let stand = forest::Stand { m3: *m3 as f64 * self.p.trees as f64, years: *years as f64 / gate.tf.grows as f64, timber, cords: 0.0, planting: 0.0 };
        let Some(w) = forest::woodman(&stand, 0.0, 0.0) else { return };
        if w.leaves <= self.look.given(&FORESTER_HOURS) * gate.hour[OTHER] { return; }
        let a_year = (gate.tf.felling + gate.tf.cords / WOOD_T_M3) as f64 * DAYS as f64;
        if (gate.tf.forest_ha as f64) * stand.m3 / stand.years.max(1.0) >= a_year { return; }
        // Not what a farmer would clear next year.
        v.kept = (wild * 0.8) as f32;
        v.keeper = Keeper::State;
        v.fells = [w.fells, 0];
    }

    /// Lime, dung and fertiliser, as far as each pays.
    fn feed(&self, gate: &Gate, r: &Reckon, v: &mut Verdict, g: &Ground) {
        let fields = tilled(g) as f64;
        if fields < 0.5 || r.plan.is_empty() { return; }
        let g_ = |x: &Given| self.look.given(x);
        let lay = &self.f.lay;

        // Sour ground. Lime from a kiln if it can be had, marl from a pit near by if that is
        // less trouble. Either lasts some twenty years.
        let sour = 1.0 - self.soil.sweet as f64;
        let gains = r.uses[PLOUGH].gross * g_(&SOUR_COSTS) * sour * sour;
        let lasts = maths::annuity(self.patience, g_(&SOURS_YEARS)) * 0.7;
        let kiln_at = lay.dressings.iter().position(|d| d.does == Dresses::Sweetens);
        let kiln = kiln_at.and_then(|n| gate.brought[n]);
        let lime = kiln.map_or(f64::INFINITY, |(_, pounds)| pounds * g_(&LIME_T) * sour);
        let marl = g_(&MARL_HOURS) * sour * gate.hour[OTHER];
        if gains * lasts > lime.min(marl) {
            if lime <= marl {
                v.feeds[0] = Dressing {
                    what: kiln_at.map_or(NONE, |n| n as u16),
                    tonnes: (g_(&LIME_T) * sour * fields) as f32,
                    // Before he gives more than the marl costs he digs marl.
                    worth: ((gains * lasts).min(marl) / (g_(&LIME_T) * sour) - kiln.map_or(0.0, |k| k.0)).max(0.0) as f32,
                };
            } else {
                v.marl = 1.0 / g_(&COURSE_YEARS) as f32;
                v.marl_hours = (g_(&MARL_HOURS) * sour * fields) as f32 * v.marl;
            }
        }

        // Food out of sacks or from the town's stables, a little at a time of whatever brings most for its
        // price, until nothing brings back what it costs. Of a sack that holds only what the field has enough of he buys none.
        struct Source { what: usize, holds: [f64; 3], way: f64, pounds: f64, held: f64, spread: f64, gained: f64 }
        let mut sources: Vec<Source> = Vec::new();
        for (what, (d, brought)) in lay.dressings.iter().zip(&gate.brought).enumerate().filter(|(_, (d, _))| d.does != Dresses::Sweetens) {
            let Some((way, pounds)) = *brought else { continue };
            let mut holds = d.holds.map(|x| x as f64);
            // Dung out of the town's stables is as slow as his own.
            if d.does == Dresses::Dungs { holds[0] *= soil::dung_counts(&self.rules, self.patience); }
            let held: f64 = holds.iter().sum();
            if held > 0.0 && pounds > 0.0 { sources.push(Source { what, holds, way, pounds, held, spread: 0.0, gained: 0.0 }); }
        }
        if sources.is_empty() { return; }
        let works = self.farm.works(tilled(self.ground));
        let mut pool = self.soil.food.map(|x| x as f64);
        // It ends by itself, for each dose is worth less than the one before. Whoever has laid on much already weighs by the
        // load and no more by the sack, or a field beside a town whose dung is nearly free would be weighed two hundred times.
        let mut laid = 0.0;
        loop {
            let soil = Soil { food: pool.map(|x| x as f32), ..*self.soil };
            let (mut adds, mut taken) = ([0.0; 3], [0.0; 3]);
            for (c, s) in &r.plan {
                let c = *c as usize;
                let b = soil::bears(&self.rules, lay, self.i, works, &soil, c, gate.tf.yields[c] as f64);
                let tonne: f64 = lay.crops[c].gives.iter().map(|(k, a)| gate.sells[*k as usize] * *a as f64).sum();
                for j in 0..3 {
                    adds[j] += s * b.more[j] * tonne;
                    taken[j] += s * (lay.crops[c].npk[j] as f64).max(0.0) * b.tonnes;
                }
            }
            // What one kilogram more of each is worth to him, over the years in which it is there.
            let worth: [f64; 3] = std::array::from_fn(|j| adds[j] / (self.patience + self.rules.lost[j] + taken[j] / pool[j].max(1.0)));
            let gain = |s: &Source| (0..3).map(|j| worth[j] * s.holds[j]).sum::<f64>();
            let sacks = sources.iter().filter(|s| s.spread > 0.0 && lay.dressings[s.what].does == Dresses::Feeds).count();
            let room = |s: &Source| s.spread > 0.0 || lay.dressings[s.what].does == Dresses::Dungs || sacks < DRESSINGS_KEPT - 2;
            let best = (0..sources.len()).filter(|n| room(&sources[*n])).map(|n| (gain(&sources[n]) / sources[n].pounds, n)).filter(|b| b.0 > 1.0).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
            let Some((times, n)) = best else { break };
            let kg = g_(&DOSE_KG).max(laid * g_(&DOSE_GROWS));
            // Both are given, and somebody may set them to nothing.
            if kg <= 0.0 { break; }
            let s = &mut sources[n];
            let dose = kg / s.held;
            laid += kg;
            s.spread += dose;
            s.gained += times * s.pounds * dose;
            for j in 0..3 { pool[j] += dose * s.holds[j]; }
        }
        let mut next = 2;
        for s in sources.iter().filter(|s| s.spread > 0.0) {
            let slot = if lay.dressings[s.what].does == Dresses::Dungs { 1 } else { next += 1; next - 1 };
            v.feeds[slot] = Dressing { what: s.what as u16, tonnes: (s.spread * fields) as f32, worth: (s.gained / s.spread - s.way).max(0.0) as f32 };
        }
    }

    /// Drains, ditches, banks and terraces ([`digs`]): would the ground leave more for them than they cost?
    fn dig(&self, gate: &Gate, r: &Reckon, v: &mut Verdict, g: &Ground) {
        if self.farm.digging { return; }
        let Some(purse) = gate.tf.purse else { return };
        let (look, ids, p) = (self.look, &self.f.lay.ids, self.p);
        let has = self.farm.works(tilled(self.ground));
        let knows = |b: BuildId| prices::knows(look, gate.town, &look.facts.builds[b].knows);
        let (litres, keeps) = (look.given(&WATER_L_S_HA) / 1000.0, digs::Keeps::of(look.givens));
        // Ground that could be tilled if it were drained or stepped, a fifth at a time.
        let area = g.iter().sum::<f32>() as f64;
        let base = r.uses[PLOUGH].leaves().max(r.uses[PASTURE].leaves()).max(0.0);
        /// What he would order: pounds over the cost, the build, hectares or metres of it, the bill and what it
        /// brings in a year, and the water it takes.
        struct Order { over: f64, build: BuildId, m2: f64, says: f64, coin: f64, a_year: ByYear<f64>, why: &'static str, takes: f64 }
        let mut best: Option<Order> = None;
        let mut gained = [None; 3];
        for (n, build) in digs::ways(&self.f.lay, p) {
            if !knows(build) || has[n] > 0.9 && tilled(g) > 1.0 { continue; }
            let steepest = look.facts.builds[build].steepest;
            if n != digs::STEPS && steepest > 0.0 && p.slope as f64 > steepest { continue; }
            let gains = *gained[n].get_or_insert_with(|| {
                let mut works = has;
                works[n] = 1.0;
                self.plough(gate, works).1.leaves() - base
            });
            if gains <= 0.0 { continue; }
            // Every year a mill is minded and pumps lift. That ditches silt up the bill knows: it digs them anew
            // when they are worn out.
            let [_, minds, lifted] = keeps.a_hectare(ids, build);
            let gains = gains - minds * gate.hour[OTHER] - lifted * gate.hour[WATERING];
            let open = (tilled(g) as f64 * (1.0 - has[n])).max(area * 0.1);
            let mut ha = (open / look.given(&COURSE_YEARS)).max(2.0).min(area * 0.25);
            let mut main = 0.0;
            if n == digs::WET {
                let Some((river, metres)) = digs::source(self.f, look, self.i) else { continue };
                main = metres;
                let there = digs::spare(self.f, look, river) / litres;
                if there < ha {
                    // What the river cannot give is told to whoever might build a dam.
                    let whole = open.min(area * 0.5);
                    let a_year = cost::build(look, gate.town, build, whole).map_or(ByYear::NONE, |b| ByYear::of((gains - (b.coin / maths::annuity(self.patience, 40.0) + b.upkeep.0) / whole) * whole));
                    if a_year.is_some() && main <= 0.0 { v.thirsts = Some((whole as f32, a_year.kept())); }
                    ha = there;
                }
                // Whoever has to dig a mile first digs it for all of his fields.
                if main > 0.0 { ha = there.min(open.max(area * 0.5)); }
            }
            if ha < 0.5 { continue; }
            let Some(bill) = cost::build(look, gate.town, build, ha) else { continue };
            let mut order = Order { over: 0.0, build, m2: ha * 10_000.0, says: ha, coin: bill.coin, a_year: ByYear::of(gains * ha) - bill.upkeep, why: match n { digs::DRY if p.low => "fields.digs.low", digs::DRY => "fields.digs.drains", digs::WET => "fields.digs.water", _ => "fields.digs.terraces" }, takes: if n == digs::WET { ha * litres } else { 0.0 } };
            let mut coin = bill.coin;
            if main > 0.0 {
                let Some((ditch, costs)) = ids.main_ditch.filter(|b| knows(*b)).and_then(|b| Some((b, cost::build(look, gate.town, b, main)?))) else { continue };
                coin += costs.coin;
                order.a_year -= costs.upkeep;
                // First the ditch that brings the water here. Next year he leads it over his fields.
                let wide = look.facts.builds[ditch].floor_m2.max(1.0);
                (order.build, order.m2, order.coin, order.why, order.takes) = (ditch, main * wide, costs.coin, "fields.digs.main", 0.0);
            }
            // It has to be stood upon that what is dug lasts about a lifetime.
            let hope = cost::Hope { a_year: order.a_year, grows: 0.0, years: 40.0, wait: 1.0, scrap: 0.0, patience: self.patience };
            order.over = hope.worth() - coin;
            if order.over > 0.0 && best.as_ref().is_none_or(|b| order.over > b.over) { best = Some(order); }
        }
        let Some(b) = best else { return };
        let own = look.books.can_pay(purse).to_f64() * 0.05;
        v.takes_water = b.takes as f32;
        v.build = Some(Box::new(Plan {
            for_whom: Party::Farms(gate.town),
            purse,
            town: gate.town,
            what: ProjectWhat::Ground { build: b.build, tract: TractId(self.i as u32), m2: (b.m2 + 0.5) as i64 },
            plot: None,
            cost: Coin::from_f64(b.coin),
            a_year: b.a_year.kept(),
            own: Coin::from_f64(own.min(b.coin)),
            why: Said::new(b.why).with(Arg::Tract(TractId(self.i as u32))).with(Arg::Number(b.says, Unit::Hectares)),
        }));
    }
}

/// How well a herd thrives in this weather and on this ground: 0 not at all, 1 as well as anywhere.
pub fn thrives(p: &Place, herd: &HerdLay) -> f64 {
    climate_fit(&herd.limits, p, p.rain_year as f64, p.dry_months as f64) * wet_fit(&herd.limits, p.wet as f64) * steep_fit(&herd.limits, p.slope as f64)
}

/// Would it be kept here?
pub fn suits(p: &Place, herd: &HerdLay) -> bool { thrives(p, herd) > 0.4 }

/// Shares out a piece of ground among claims so that the last hectare of each leaves the
/// same. Each claim is what a hectare brings and costs; it brings less the more there is
/// of it (`bend`). Nobody gets ground on which he would lose.
pub fn fill(claims: &[(f64, f64)], bend: f64, room: f64) -> Vec<f64> {
    let share = |(gross, cost): (f64, f64), floor: f64| if gross <= 0.0 { 0.0 } else { ((gross - cost - floor) / (2.0 * bend * gross)).clamp(0.0, 1.0) };
    let whole = |floor: f64| claims.iter().map(|c| share(*c, floor)).sum::<f64>();
    let (mut lo, mut hi) = (0.0, claims.iter().map(|c| c.0 - c.1).fold(0.0, f64::max));
    if whole(lo) > room {
        // The rent at which all of it is just taken.
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if whole(mid) > room { lo = mid; } else { hi = mid; }
        }
        lo = hi;
    }
    claims.iter().map(|c| share(*c, lo)).collect()
}

/// The call that tells everybody that a tract sells somewhere else now.
pub fn moved(tract: usize, from: Option<TownId>, to: TownId) -> Call { Call::District { tract: TractId(tract as u32), from, to } }
