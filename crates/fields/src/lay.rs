//! What never changes: how each tract lies, what its climate bears, and the facts about
//! crops, herds and trees put in the order this part uses them in.
//!
//! None of it is kept. It is worked out again from the land and the facts whenever a game
//! is opened, and comes out the same. The one thing about a tract that does change with the
//! years, whether it is open water, is kept with the rows ([`crate::Fields`]) and handed in.

use crate::given::*;
use crate::plot::*;
use crate::season;
use crate::sky::Skies;
use crate::tools::*;
use base::*;
use board::Look;
use facts::{BuildKind, Catalogue, FieldWork, Limits, Medium, Recipe, Task, Travels};
use land::Tract;
use rayon::prelude::*;

#[derive(Clone, Debug, Default)]
pub struct Lay {
    /// Every link on which boats go with the tract whose sky lies over it, and how many links have been
    /// looked through for them.
    pub boats_on: Vec<(u32, u32)>,
    /// The same for every stretch of river.
    pub river_sky: Vec<u32>,
    pub waters_to: usize,
    /// How many tracts there were when the waters were told whose sky is over them.
    pub skies_among: usize,
    /// Every good that comes off the land, and the place of a good in that list.
    pub goods: Vec<GoodId>,
    pub at: Vec<u16>,
    /// Kilometres that each makes in a day which goes on its own feet.
    pub walks: Vec<f32>,
    /// Hours of common work in a measure of each, about, for a time before any market.
    pub hours_in: Vec<f32>,
    /// By which recipes each is made out of something else as well, in works and houses: oil, cake, faggots.
    pub made_by: Vec<Vec<RecipeId>>,
    /// And in taking a tonne a kilometre by cart on a track that carts have worn, driver, horse
    /// and all: that is what it costs. Of the driver alone, for the hands it takes: what his
    /// beasts eat is theirs, and counted when they are fed. In putting a tonne on and off; and
    /// which kind of way such a track is.
    pub cart_hours: f64,
    pub cart_crew: f64,
    pub cart_load: f64,
    pub cart_way: Option<WayKindId>,
    pub crops: Vec<CropLay>,
    /// Those who have a luck of their own in a year: some kinds of crops together, and each crop.
    pub lucks: Vec<Key>,
    pub herds: Vec<HerdLay>,
    /// By herd: is it bred for the plough and the cart? And does it thrive anywhere in the region ([`crate::choose::suits`])?
    pub draws: Vec<bool>,
    pub at_home: Vec<bool>,
    /// Timber on a hectare grown up, and years to get there, by plant.
    pub kinds: Vec<Option<(f32, f32)>>,
    pub helpers: Vec<HelperLay>,
    /// Which helpers take which job, by their place in `helpers`.
    pub tools_for: Vec<Vec<u16>>,
    pub tool_goods: Vec<GoodId>,
    pub yards: Vec<YardLay>,
    /// Everything that somebody has thought of for the land and that a farmer takes up or not, and
    /// for each crop the place of the newest it needs.
    pub new: Vec<IdeaId>,
    pub new_crop: Vec<Option<u8>>,
    /// What is made up at the farm because it would not keep.
    pub churns: Vec<crate::dairy::Churn>,
    /// Goods that feed a beast in place of grass, and in place of corn, as places in
    /// `goods`, with the dry tonnes in a measure.
    pub rough: Vec<(u16, f32)>,
    pub corn: Vec<(u16, f32)>,
    /// What the farms bring in that people eat and that spoils within days, and how many dry tonnes of
    /// corn a measure of it saves in the sty: sour milk, wilted cabbages, windfalls.
    pub slops: Vec<(u16, f32)>,
    pub ids: Ids,
    /// The middles of the districts of the sky, its months from last year to the next, and how crops
    /// answer to them.
    pub skies: Vec<Spot>,
    pub sky: Skies,
    pub seasons: season::Rules,
    /// What the player has changed of the givens by which all this was worked out.
    given: Vec<(String, f64)>,

    /// Which river each tract drains to, and how the rivers run into one another.
    pub drains: crate::rivers::Drains,
    /// Cubic metres a second that lakes let down each stretch in the dry months.
    pub kept_m3_s: Vec<f32>,

    // By tract
    pub place: Vec<Place>,
    /// Which of the large lands of the region it is part of ([`crate::over_sea`]).
    pub lands: Vec<Option<TractId>>,
    /// Tracts of open water with fish in them.
    pub waters: Vec<u32>,
    pub warmth: Vec<[f32; 12]>,
    pub rain: Vec<[f32; 12]>,
    /// By tract and then by crop: how well its climate suits, in 255ths, as it is and with
    /// water led to it; and the days of the year it is sown and ripe.
    pub fits: Vec<[u8; 2]>,
    pub days: Vec<[u16; 2]>,
    /// And what rain and warmth make of it in the mean of all years ([`season::means`]).
    pub means: Vec<[f32; 2]>,
    /// Million kilocalories in a tonne of each crop for whoever eats what he grows; and what an
    /// hour of work on the best of them brings, by tract.
    pub feeds: Vec<f32>,
    /// By place in `goods`: million kilocalories that a measure comes to in a kitchen.
    pub eaten: Vec<f32>,
    pub food_hours: Vec<f32>,
}

/// Things the design pages name, looked up once. Any of them may be missing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ids {
    pub farmhand: Option<TradeId>,
    /// Whoever hauls in a town, and what an hour of theirs is worth at field work beside a
    /// farm hand's: they come out for the harvest.
    pub harvesters: Option<(TradeId, f32)>,
    pub timber: Option<u16>,
    pub firewood: Option<u16>,
    pub bark: Option<u16>,
    pub manure: Option<u16>,
    pub meat: Option<u16>,
    pub hides: Option<u16>,
    pub hay: Option<u16>,
    pub lime: Option<GoodId>,
    pub fertiliser: Option<GoodId>,
    pub electricity: Option<GoodId>,
    pub drains: Option<BuildId>,
    pub ditch: Option<BuildId>,
    pub terrace: Option<BuildId>,
    /// Open ditches; a bank with a mill, or with a pump house; and a metre of a ditch that leads water far.
    pub open_ditch: Option<BuildId>,
    pub mill: Option<BuildId>,
    pub pumps: Option<BuildId>,
    pub main_ditch: Option<BuildId>,
    pub farmyard: Option<BuildId>,
}

#[derive(Clone, Debug)]
pub struct CropLay {
    pub id: CropId,
    /// Goods by their place in `Lay::goods`, the main one first.
    pub gives: Vec<(u16, f32)>,
    pub yields: f32,
    /// What is sown on a hectare: a place in `Lay::goods`, and tonnes.
    pub seed: (u16, f32),
    /// How many times as much has to be put by at the reaping, because some of it goes bad before the
    /// sowing.
    pub seed_rots: f32,
    pub fears: Vec<facts::Fear>,
    /// With which other crops it shares half of its luck.
    pub kin: u16,
    /// Hand hours for a hectare, by job.
    pub hours: [f32; JOBS],
    /// Which cover it stands on.
    pub cover: usize,
    pub npk: [f32; 3],
    pub waits: f32,
    pub limits: Limits,
    /// Leaves the ground cleaner or richer than it found it, and so stands in for a year
    /// of rest.
    pub rests: bool,
}

#[derive(Clone, Debug)]
pub struct HerdLay {
    pub id: HerdId,
    pub good: u16,
    /// What a grown one gives in a year beside dung, and its dung.
    pub gives: Vec<(u16, f32)>,
    pub dung: f32,
    pub killed: Vec<(u16, f32)>,
    /// What one of its young gives that is killed in its first weeks. Empty: all are brought up.
    pub calf: Vec<(u16, f32)>,
    /// Dry tonnes a year with the young that are usually brought up, and the share that can be
    /// grass. What it eats by itself, and as a share of that what all its young would eat.
    pub eats: f32,
    pub own: f32,
    pub brood: f32,
    pub grass: f32,
    /// Young that are usually brought up in a year; all that are born, and which part of those that
    /// is.
    pub young: f32,
    pub born: f32,
    pub reared: f32,
    pub life: f32,
    /// Years until one of the young is grown.
    pub grows: f32,
    pub hours: f32,
    pub weight: f32,
    pub walks_km: f32,
    pub limits: Limits,
    /// The good of the beasts that can be broken to the same work: steers for oxen.
    pub broken: u16,
    /// Gives something by the pail, so a milking machine can help with it.
    pub milked: bool,
    /// Lives mostly on what is brought to it, so it asks for no pasture.
    pub shed: bool,
}

impl CropLay {
    /// What comes of so many tonnes of the main good, off so many hectares, when the seed for as many
    /// is taken off.
    pub fn leaves(&self, tonnes: f64, ha: f64) -> impl Iterator<Item = (u16, f64)> + '_ {
        self.gives.iter().map(move |(k, n)| (*k, if *k == self.seed.0 { (tonnes * *n as f64 - self.seed.1 as f64 * ha).max(0.0) } else { tonnes * *n as f64 }))
    }
    /// The same of the main good alone.
    pub fn leaves_main(&self, tonnes: f64, ha: f64) -> f64 { self.leaves(tonnes, ha).next().map_or(0.0, |g| g.1) }
    /// Tonnes of the main good that give the seed for a hectare.
    pub fn seed_of_main(&self) -> f32 { self.gives.iter().find(|g| g.0 == self.seed.0).map_or(0.0, |g| self.seed.1 / g.1.max(1e-6)) }
}

impl HerdLay {
    /// Dry tonnes a year for one grown beast when so large a part of the young is brought up.
    pub fn eats_with(&self, rears: f32) -> f32 { self.own * (1.0 + self.brood * rears) }
    /// The part that has to be brought up to take the place of the old ones, when so many live.
    pub fn least_reared(&self, live: f32) -> f32 { (1.0 / (self.life * self.born * live).max(1e-6)).min(1.0) }
}

#[derive(Clone, Debug)]
pub struct YardLay {
    pub recipe: RecipeId,
    pub build: BuildId,
    pub lends: Lends,
    pub gives: Vec<(u16, f32)>,
}

/// What nature has to lend a farm's yard before it can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lends { Nothing, Fish, Frost }

/// How a tract lies.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub water: bool,
    pub south: bool,
    /// Its rock is limestone or chalk, so it never turns sour.
    pub limy: bool,
    pub slope: f32,
    pub wet: f32,
    /// Share of field work a machine can take here: all on the plain, none on the steep.
    pub level: f32,
    /// Goodness of the ground on the first day.
    pub good: f32,
    pub rain_year: f32,
    pub coldest: f32,
    pub warmest: f32,
    pub warm_months: f32,
    pub dry_months: f32,
    /// How far a month's rain strays here, as a share of the usual, and degrees by which each month's
    /// warmth does; and which month is the warmest.
    pub swing: f32,
    pub strays: [f32; 12],
    pub hot: u8,
    pub under: [u16; 2],
    pub mix: f32,
    /// Dry tonnes of grass on a hectare in a usual year, the part of what sun and rain alone would
    /// let grow there that this is, and the share of the year in which none grows.
    pub grass: f32,
    pub grass_fed: f32,
    pub winter: f32,
    /// The tree that does best here, how much of the ground trees would take, and how well
    /// they do.
    pub kind: u16,
    pub trees: f32,
    /// Tonnes of fish its water could hold.
    pub fish: f32,
    pub river: Option<ReachId>,
    /// So low beside its water that no ditch empties into it ([`crate::digs`]).
    pub low: bool,
    pub at: Spot,
}

/// What is worked out for one tract: how it lies, its warmth and rain by month, and for each
/// crop how well it suits, when it is sown and reaped, and what the sky makes of it in the mean.
type Row = (Place, [f32; 12], [f32; 12], Vec<[u8; 2]>, Vec<[u16; 2]>, Vec<[f32; 2]>);

/// What a farmer has done to a field, and the yard itself: named by design pages 5 and 14.
const DRAINS: &str = "field_drains";
const DITCH: &str = "irrigation_ditch";
const TERRACE: &str = "terrace_wall";
const OPEN_DITCH: &str = "field_ditch";
const MILL: &str = "fen_windmill";
const PUMPS: &str = "fen_pumps";
const MAIN: &str = "field_canal_metre";
const FARMYARD: &str = "farmyard";
pub(crate) const ON_THE_GROUND: [&str; 8] = [DRAINS, DITCH, TERRACE, OPEN_DITCH, MILL, PUMPS, MAIN, FARMYARD];

/// The yard in which the farms of a town would do this, if it is theirs to do at all.
pub(crate) fn yard_of(all: &Catalogue, r: &Recipe) -> Option<BuildId> {
    if r.runs_a_year <= 0.0 || r.makes.is_empty() { return None; }
    r.plant.filter(|b| all.builds[*b].kind == BuildKind::Farm)
}

impl Lay {
    /// Brings it up to date: everything the first time, new tracts later. `water` says which of
    /// the tracts that have a row already are open water.
    pub fn wake(&mut self, look: &Look, water: &[bool]) {
        // A player can change what is given in the middle of a game. What followed from it is
        // worked out again then, as it will be when the game is read back.
        let given: Vec<(String, f64)> = look.givens.changed().filter(|(key, _)| key.starts_with("fields::")).map(|(key, x)| (key.to_string(), x)).collect();
        if given != self.given { *self = Lay { given, ..Lay::default() }; }
        if self.crops.is_empty() && self.skies.is_empty() {
            self.seasons = season::Rules::of(look.givens);
            self.learn(look);
            let food = cost::eaten_at_home(look.facts);
            self.eaten = self.goods.iter().map(|g| food[g.index()] as f32).collect();
            self.feeds = crate::held::feeds(look, self);
        }
        if self.place.len() < look.land.tracts.len() { self.survey(look, water); }
        let [from, to] = season::asked(look.day);
        self.sky.reach(look.chance, look.givens, self.skies.len(), &self.lucks, from, to);
    }

    /// A valley that a reservoir has filled from side to side is a lake from now on.
    pub fn drown(&mut self, look: &Look, tract: usize) {
        let Some(t) = look.land.tracts.rows().get(tract).filter(|_| tract < self.place.len()) else { return };
        let (place, warmth, rain, fits, days, means) = self.row_of(look, t, true);
        if place.fish > 0.0
            && let Err(at) = self.waters.binary_search(&(tract as u32))
        {
            self.waters.insert(at, tract as u32);
        }
        (self.place[tract], self.warmth[tract], self.rain[tract]) = (place, warmth, rain);
        let crops = tract * self.crops.len()..(tract + 1) * self.crops.len();
        self.fits[crops.clone()].copy_from_slice(&fits);
        self.days[crops.clone()].copy_from_slice(&days);
        self.means[crops].copy_from_slice(&means);
        self.food_hours[tract] = crate::held::food_hour(self, tract);
        // What lies behind a lake drains into it now.
        self.drains = Default::default();
    }

    pub fn crop_at(&self, tract: usize, crop: usize) -> ([u8; 2], [u16; 2]) {
        let k = tract * self.crops.len() + crop;
        (self.fits[k], self.days[k])
    }
    pub fn means_at(&self, tract: usize, crop: usize) -> [f32; 2] { self.means[tract * self.crops.len() + crop] }
    /// Are there beasts of this kind in a country that has always lived by itself: does some of its land rear them, or those of which they are broken in?
    pub fn rears(&self, good: GoodId) -> bool {
        let at_home = |k: u16| self.herds.iter().zip(&self.at_home).any(|(h, home)| *home && h.good == k);
        self.good(good).is_some_and(|k| at_home(k) || self.herds.iter().any(|h| h.good == k && h.broken != NONE && at_home(h.broken)))
    }
    pub fn good(&self, id: GoodId) -> Option<u16> { self.at.get(id.index()).copied().filter(|k| *k != NONE) }

    // ------------------------------------------------------------ facts

    fn learn(&mut self, look: &Look) {
        let all = look.facts;
        self.at = vec![NONE; all.goods.len()];
        let put = |lay: &mut Lay, g: GoodId| -> u16 {
            if lay.at[g.index()] == NONE {
                lay.at[g.index()] = lay.goods.len() as u16;
                lay.goods.push(g);
            }
            lay.at[g.index()]
        };
        let straw = all.good("straw");
        let manure = all.good("manure");

        let heavy = look.given(&HEAVY_T_HA);
        for (id, c) in all.crops.iter() {
            let gives: Vec<(u16, f32)> = c.gives.iter().map(|(g, n)| (put(self, *g), *n as f32)).collect();
            let Some((main, _)) = c.gives.first().copied() else { continue };
            // Whatever leaves straw is cut as corn is; what weighs many tonnes is lifted; the
            // rest is picked.
            let corn = c.gives.iter().any(|(g, _)| Some(*g) == straw);
            let reap = if corn { REAPING } else if c.yields_t_ha > heavy && c.waits_years <= 0.0 { LIFTING } else { PICKING };
            let mut hours = [0.0f32; JOBS];
            let mut hoed = 0.0;
            for (work, h) in &c.hours {
                let job = match work {
                    FieldWork::Plough => PLOUGHING,
                    FieldWork::Sow => SOWING,
                    FieldWork::Weed => { hoed = *h; WEEDING }
                    FieldWork::Water => WATERING,
                    FieldWork::Reap => reap,
                    FieldWork::Thresh => THRESHING,
                    FieldWork::Hay => HAYING,
                };
                hours[job] += *h as f32;
            }
            let only_hay = c.hours.iter().all(|(w, _)| *w == FieldWork::Hay);
            let cover = if all.goods[main].family == "wood" {
                PLANTED
            } else if only_hay {
                MEADOW
            } else if c.waits_years > 0.0 {
                ORCHARD
            } else {
                PLOUGH
            };
            let seed = c.seed_t_ha.first().map_or((NONE, 0.0), |(g, t)| (put(self, *g), *t as f32));
            self.crops.push(CropLay {
                id,
                gives,
                yields: c.yields_t_ha as f32,
                seed,
                seed_rots: c.seed_t_ha.first().map_or(1.0, |(g, _)| maths::exp(all.goods[*g].spoils_a_day * (c.sown.0 as i32 - c.reaped.0 as i32).rem_euclid(12) as f64 * 30.4).min(2.0) as f32),
                fears: c.fears.clone(),
                kin: season::kin(c),
                hours,
                cover,
                npk: c.takes_npk.map(|x| x as f32),
                waits: c.waits_years as f32,
                limits: c.limits,
                rests: c.takes_npk[0] < 0.0 || hoed >= look.given(&CLEANS_FROM_H),
            });
        }
        self.lucks = season::kinds(self.crops.iter().map(|c| all.crops[c.id].key));
        for (id, h) in all.herds.iter() {
            let good = put(self, h.good);
            let mut dung = 0.0;
            let mut gives = Vec::new();
            for (g, n) in &h.gives {
                if Some(*g) == manure { dung = *n as f32; } else { gives.push((put(self, *g), *n as f32)); }
            }
            let broken = h.broken_from.map_or(NONE, |g| put(self, g));
            let killed = h.killed.iter().map(|(g, n)| (put(self, *g), *n as f32)).collect();
            let calf = h.calf.iter().map(|(g, n)| (put(self, *g), *n as f32)).collect();
            let young_eat = look.given(&YOUNG_EAT);
            self.herds.push(HerdLay {
                id,
                good,
                gives,
                dung,
                killed,
                calf,
                broken,
                eats: (h.eats_t * h.mouths(h.reared, young_eat)) as f32,
                own: h.eats_t as f32,
                brood: (h.mouths(1.0, young_eat) - 1.0) as f32,
                grass: h.grass as f32,
                young: (h.young_a_year * h.reared) as f32,
                born: h.young_a_year as f32,
                reared: h.reared as f32,
                life: (h.grown_years * look.given(&LIVES_TIMES) + look.given(&LIVES_YEARS)) as f32,
                grows: h.grown_years.max(0.1) as f32,
                hours: h.hours_a_year as f32,
                weight: all.goods[h.good].weight_t as f32,
                walks_km: h.walks_km as f32,
                limits: h.limits,
                milked: h.gives.iter().any(|(g, _)| all.goods[*g].travels == Travels::Tank),
                shed: h.grass < 0.5,
            });
        }
        self.kinds = all.plants.rows().iter().map(|p| (p.timber_m3_ha > 0.0).then_some((p.timber_m3_ha as f32, p.grown_years.max(5.0) as f32))).collect();

        let mut named = |key: &str| all.good(key).map(|g| put(self, g));
        let (timber, firewood, bark, dung) = (named("timber"), named("firewood"), named("bark"), named("manure"));
        let (meat, hides, hay) = (named("meat"), named("hides"), named("hay"));
        for (id, r) in all.recipes.iter() {
            let Some(build) = yard_of(all, r) else { continue };
            let lends = match all.builds[build].name.as_str() {
                "fish_landing" => Lends::Fish,
                "ice_house" => Lends::Frost,
                _ => Lends::Nothing,
            };
            let gives = r.makes.iter().map(|(g, n)| (put(self, *g), *n as f32)).collect();
            self.yards.push(YardLay { recipe: id, build, lends, gives });
        }

        crate::dairy::learn(self, look, put);

        let farmhand = all.trade("farmhand").or_else(|| all.trade("labourer"));
        self.ids = Ids {
            farmhand,
            harvesters: all.trades.iter().find(|(id, t)| t.usual_for.contains(&Task::Hauling) && Some(*id) != farmhand).map(|(id, t)| {
                let skill = t.does.iter().find(|d| d.0 == Task::Tending).map_or(0.0, |d| d.1);
                (id, skill as f32)
            }).filter(|h| h.1 > 0.0),
            timber,
            firewood,
            bark,
            manure: dung,
            meat,
            hides,
            hay,
            lime: all.good("lime"),
            fertiliser: all.good("fertiliser"),
            electricity: all.good("electricity"),
            drains: all.build(DRAINS),
            ditch: all.build(DITCH),
            terrace: all.build(TERRACE),
            open_ditch: all.build(OPEN_DITCH),
            mill: all.build(MILL),
            pumps: all.build(PUMPS),
            main_ditch: all.build(MAIN),
            farmyard: all.build(FARMYARD),
        };
        self.walks = (0..self.goods.len()).map(|k| self.herds.iter().find(|h| h.good as usize == k).map_or(15.0, |h| h.walks_km).max(5.0)).collect();
        self.fodder(look);
        self.first_hours(look);
        self.first_cart(all);
        let (helpers, tools_for, tool_goods) = crate::tools::learn(all, farmhand, &|g| cost::works_years(look, g).unwrap_or(1.0).max(0.1));
        self.helpers = helpers;
        self.tools_for = tools_for;
        self.tool_goods = tool_goods;
        self.draws = self.herds.iter().map(|h| self.helpers.iter().any(|t| t.burns.iter().any(|b| b.0 == self.goods[h.good as usize]))).collect();
        self.strew_skies(look);
        crate::taking::learn(self, all);
    }

    /// What a beast eats beside standing grass, by the one list that everybody has ([`cost::feed`]).
    fn fodder(&mut self, look: &Look) {
        let all = look.facts;
        let soon = look.given(&SPOILS_SOON);
        let feed = cost::feed(all, look.givens);
        let ours = |list: &[(GoodId, f64)]| list.iter().filter_map(|(g, dry)| Some((self.good(*g)?, *dry as f32))).collect::<Vec<_>>();
        (self.rough, self.corn) = (ours(&feed.rough), ours(&feed.corn));
        // By what there is to live on in it, beside the corn that they are fed: the middle one of all kinds, for a
        // groundnut is half fat, and beside that milk would count for little.
        let food = cost::food_in(all);
        let of = |k: u16| food[self.goods[k as usize].index()];
        let mut kinds: Vec<f64> = self.corn.iter().map(|(k, dry)| of(*k) / *dry as f64).filter(|n| *n > 0.0).collect();
        kinds.sort_by(f64::total_cmp);
        let corn = kinds.get(kinds.len() / 2).copied().unwrap_or(0.0);
        let comes = self.crops.iter().filter_map(|c| c.gives.first()).chain(self.herds.iter().flat_map(|h| &h.gives)).map(|g| g.0);
        let mut slops: Vec<u16> = comes.filter(|k| corn > 0.0 && of(*k) > 0.0 && all.goods[self.goods[*k as usize]].spoils_a_day >= soon).collect();
        slops.sort_unstable();
        slops.dedup();
        self.slops = slops.into_iter().map(|k| (k, (of(k) / corn) as f32)).collect();
    }

    /// The hours in a measure of each good, by the easiest way the land gives it. Only for
    /// a time when nobody has ever paid a price for it.
    fn first_hours(&mut self, look: &Look) {
        let all = look.facts;
        self.hours_in = vec![f32::INFINITY; self.goods.len()];
        self.made_by = self.goods.iter().map(|g| {
            let farms = |r: &facts::Recipe| r.plant.is_some_and(|b| all.builds[b].kind == BuildKind::Farm);
            all.recipes.iter().filter(|(_, r)| !farms(r) && r.makes.iter().any(|m| m.0 == *g)).map(|(id, _)| id).collect()
        }).collect();
        let (land, team) = (look.given(&facts::GROUND_HOURS) as f32, look.given(&TEAM_LEAVES) as f32);
        let least = |list: &mut Vec<f32>, k: u16, h: f32| list[k as usize] = list[k as usize].min(h);
        for c in &self.crops {
            let work: f32 = c.hours.iter().sum::<f32>() - c.hours[PLOUGHING] * (1.0 - team);
            least(&mut self.hours_in, c.gives[0].0, (work + land) / (c.leaves_main(c.yields as f64, 1.0) as f32).max(1e-6));
            for (k, n) in c.gives.iter().skip(1) {
                // What comes beside it costs the carrying.
                least(&mut self.hours_in, *k, 10.0 + 2.0 / n.max(0.05));
            }
        }
        // Where nobody grows any fodder a beast lives on what a hectare bears by itself, and
        // that is worth the ground.
        let feed = |all: &[(u16, f32)], list: &[f32]| {
            let least = all.iter().map(|(k, dry)| list[*k as usize] / dry).fold(f32::INFINITY, f32::min);
            if least.is_finite() { least } else { land }
        };
        let (hay, corn) = (feed(&self.rough, &self.hours_in), feed(&self.corn, &self.hours_in));
        for h in &self.herds {
            // The keep of one, shared evenly among what it gives.
            let keep = h.hours + h.eats * (h.grass * hay * 0.6 + (1.0 - h.grass) * corn);
            let young = (h.young - 1.0 / h.life).max(0.1);
            let each = keep / (h.gives.len() + 1) as f32;
            for (k, n) in &h.gives { least(&mut self.hours_in, *k, each / n.max(1e-6)); }
            least(&mut self.hours_in, h.good, each / young);
            let parts = h.killed.len().max(1) as f32;
            for (k, n) in &h.killed { least(&mut self.hours_in, *k, each / young / parts / n.max(1e-6)); }
        }
        for c in &self.churns {
            let work = c.each * self.hours_in[c.from as usize] + c.hours;
            least(&mut self.hours_in, c.gives[0].0, work / c.gives[0].1.max(1e-6));
        }
        for y in &self.yards {
            let r = &all.recipes[y.recipe];
            let work: f64 = r.hours.iter().map(|h| h.hours).sum();
            least(&mut self.hours_in, y.gives[0].0, (work as f32 + 1.0) / y.gives[0].1.max(1e-6));
        }
        if let Some(k) = self.ids.timber { least(&mut self.hours_in, k, look.given(&FELL_HOURS) as f32 * 1.5); }
        for h in &mut self.hours_in {
            if !h.is_finite() { *h = 100.0; }
        }
    }

    /// The same for a tonne taken a kilometre on a road that wheels have worn for themselves:
    /// the man with the cart, and what his horse eats, by the cheapest carrier that nobody has
    /// to find out first. As `trade` reckons it once there are prices.
    fn first_cart(&mut self, all: &Catalogue) {
        let hours = |g: GoodId| self.good(g).map_or(0.0, |k| self.hours_in[k as usize] as f64);
        let least = all
            .way_kinds
            .iter()
            .filter(|(_, kind)| kind.worn && kind.medium == Medium::Road)
            .flat_map(|(id, kind)| kind.carriers.iter().map(move |c| (id, c)))
            .filter(|(_, c)| c.carries_t > 0.0 && c.knows.is_empty())
            .map(|(id, c)| {
                let crew: f64 = c.crew.iter().map(|(_, n)| n).sum();
                let feed: f64 = c.burns.iter().map(|(g, n)| n * hours(*g)).sum();
                let drives = crew / c.km_an_hour.max(0.01);
                ((drives + feed) / c.carries_t, drives / c.carries_t, 2.0 * c.load_hours_t, id)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.3.cmp(&b.3)));
        // Facts without a single cart: then an hour is as good a guess as any.
        (self.cart_hours, self.cart_crew, self.cart_load, self.cart_way) = least.map_or((1.0, 1.0, 0.0, None), |(km, crew, load, id)| (km, crew, load, Some(id)));
    }

    // ------------------------------------------------------------ the sky's districts

    fn strew_skies(&mut self, look: &Look) {
        let around = look.land.region.outline.bounds();
        let step = (look.given(&SKY_KM).max(1.0) * geo::CM_IN_KM) as i64;
        let (x0, y0) = (around.lo.x as i64 - step, around.lo.y as i64 - step);
        let wide = (around.hi.x as i64 - x0) / step + 2;
        let tall = (around.hi.y as i64 - y0) / step + 2;
        let luck = look.chance.why("districts of the sky");
        for y in 0..tall.max(1) {
            for x in 0..wide.max(1) {
                let own = luck.nth(y * 4096 + x);
                let at = |from: i64, n: i64, u: f64| (from + n * step + (u * step as f64) as i64).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
                self.skies.push(Spot::new(at(x0, x, own.nth(1).unit()), at(y0, y, own.nth(2).unit())));
            }
        }
    }

    fn sky_of(&self, at: Spot) -> ([u16; 2], f32) {
        let mut near = [(f64::INFINITY, 0u16); 2];
        for (i, s) in self.skies.iter().enumerate() {
            let far = s.far(at);
            if far < near[0].0 {
                near[1] = near[0];
                near[0] = (far, i as u16);
            } else if far < near[1].0 {
                near[1] = (far, i as u16);
            }
        }
        if !near[1].0.is_finite() { return ([near[0].1; 2], 0.0); }
        // Half and half on the line between them, all of the nearer one at its middle.
        let mix = near[0].0 / (near[0].0 + near[1].0).max(1.0);
        ([near[0].1, near[1].1], mix as f32)
    }

    // ------------------------------------------------------------ tracts

    fn survey(&mut self, look: &Look, water: &[bool]) {
        let from = self.place.len();
        let tracts = &look.land.tracts.rows()[from..];
        let lay = &*self;
        // A tract that has a row stays what it was when the row was made, whatever quay or
        // bridge has taken a corner of it since. Only of a new one is the land asked.
        let rows: Vec<Row> = tracts.par_iter().enumerate().map(|(n, t)| lay.row_of(look, t, water.get(from + n).copied().unwrap_or_else(|| t.is_water()))).collect();
        for (place, warmth, rain, fits, days, means) in rows {
            if place.water && place.fish > 0.0 { self.waters.push(self.place.len() as u32); }
            self.place.push(place);
            self.warmth.push(warmth);
            self.rain.push(rain);
            self.fits.extend(fits);
            self.days.extend(days);
            self.means.extend(means);
        }
        let lay = &*self;
        let hours: Vec<f32> = (from..lay.place.len()).into_par_iter().map(|i| crate::held::food_hour(lay, i)).collect();
        let at_home = |(h, herd): (usize, &HerdLay)| lay.at_home.get(h).copied().unwrap_or(false) || lay.place[from..].iter().any(|p| !p.water && crate::choose::suits(p, herd));
        let at_home = lay.herds.iter().enumerate().map(at_home).collect();
        self.food_hours.extend(hours);
        self.at_home = at_home;
    }

    fn row_of(&self, look: &Look, t: &Tract, water: bool) -> Row {
        let place = self.place_of(look, t, water);
        let (mut fits, mut days, mut means) = (Vec::with_capacity(self.crops.len()), Vec::with_capacity(self.crops.len()), Vec::with_capacity(self.crops.len()));
        for c in &self.crops {
            let crop = &look.facts.crops[c.id];
            let bears = |rain: f64, dry: f64| (climate_fit(&c.limits, &place, rain, dry) * 255.0) as u8;
            let led = (place.rain_year as f64).max(c.limits.rain_mm[0] * 1.6);
            fits.push(if place.water { [0; 2] } else { [bears(place.rain_year as f64, place.dry_months as f64), bears(led, 0.0)] });
            days.push(calendar_of(look.givens, &place, &t.warmth_c, &t.rain_mm, crop.sown, crop.reaped));
            let grows = fits.last().is_some_and(|f| f.iter().any(|x| *x > 0));
            means.push(if grows { season::means(&self.seasons, &place, c, days[days.len() - 1]) } else { [1.0; 2] });
        }
        (place, t.warmth_c, t.rain_mm, fits, days, means)
    }

    fn place_of(&self, look: &Look, t: &Tract, water: bool) -> Place {
        let all = look.facts;
        let mean = |list: &[f32; 12], months: [usize; 3]| months.iter().map(|m| list[*m]).sum::<f32>() / 3.0;
        let south = mean(&t.warmth_c, [11, 0, 1]) > mean(&t.warmth_c, [5, 6, 7]);
        let coldest = t.warmth_c.iter().copied().fold(f32::INFINITY, f32::min);
        let warmest = t.warmth_c.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let rain_year: f32 = t.rain_mm.iter().sum();
        let (under, mix) = self.sky_of(t.middle);
        let limestone = all.good("limestone");
        let area_km2 = t.area_m2 as f64 / 1e6;
        let reach = t.river.and_then(|r| look.land.reaches.get(r));
        let fish = if water {
            // Salt water lies at the level of the sea.
            let salt = t.by_sea || t.height_m < 1.0;
            area_km2 * look.given(if salt { &FISH_SEA_T } else { &FISH_LAKE_T })
        } else {
            // A large river, by the length of it that runs past.
            reach.filter(|r| r.wide_m as f64 >= look.given(&FISH_RIVER_M) && !r.salt).map_or(0.0, |r| {
                let long_km = maths::sqrt(area_km2.max(0.0));
                long_km * r.wide_m as f64 / 1000.0 * look.given(&FISH_LAKE_T) * 4.0
            })
        };
        let mut place = Place {
            water,
            south,
            limy: limestone.is_some() && all.rocks.get(t.rock).is_some_and(|r| r.good == limestone),
            slope: t.slope,
            wet: t.wet,
            level: (1.0 - maths::ease(look.given(&LEVEL_TO), look.given(&STEEP_FROM), t.slope as f64)) as f32,
            good: t.soil,
            rain_year,
            coldest,
            warmest,
            warm_months: t.warmth_c.iter().filter(|c| **c >= 10.0).count() as f32,
            dry_months: (0..12).filter(|m| t.rain_mm[*m] < 2.0 * t.warmth_c[*m]).count() as f32,
            // A region strays less than a place in it, by what its districts do not have together.
            swing: (look.given(&SKY_SWING) / maths::sqrt(look.given(&SKY_SHARED).clamp(0.1, 1.0)) * maths::sqrt(950.0 / (rain_year as f64 + 50.0))) as f32,
            strays: t.warmth_c.map(|c| maths::lerp(look.given(&SKY_SUMMER), look.given(&SKY_WINTER), ((warmest - c) as f64 / look.given(&SKY_COLDER).max(1.0)).min(1.0)) as f32),
            hot: (0..12u8).max_by(|a, b| t.warmth_c[*a as usize].total_cmp(&t.warmth_c[*b as usize]).then(b.cmp(a))).unwrap_or(6),
            under,
            mix,
            fish: fish as f32,
            river: t.river,
            low: !water && crate::digs::lies_low(look, t),
            at: t.middle,
            kind: NONE,
            ..Place::default()
        };
        if water { return place; }
        let mut grass = 0.0;
        let mut idle = 0;
        for m in 0..12 {
            // In the mean of all the Mays there could be: a wet one does not make good what a dry one
            // has left brown.
            let g = season::mean(|x| season::mean(|y| grass_grows(t.warmth_c[m] + place.strays[m] * y as f32, t.rain_mm[m] * crate::sky::share(x as f32, place.swing), t.wet) as f64));
            if g < look.given(&GRASS_STOPS) { idle += 1; }
            grass += g * Month(m as u8).days() as f64;
        }
        // Grass eats too. Where it could grow all the year round it is soon through with what the
        // ground gives back in a year, and stands short and yellow in the sun: a pasture without
        // winter that nobody feeds bears half as much again as an English one, and not three times.
        // The law of the minimum, as for a crop (`soil::feeds`).
        let could = grass * look.given(&GRASS_BEST);
        let fed = look.given(&GRASS_GROUND_FEEDS);
        let x = maths::pow(could / fed.max(0.1), 4.0);
        place.grass_fed = maths::pow(1.0 + x, -0.25) as f32;
        place.grass = (could * place.grass_fed as f64 * (0.5 + 0.7 * t.soil as f64) * (1.0 - maths::ease(0.4, 1.6, t.slope as f64))) as f32;
        place.winter = idle as f32 / 12.0;

        // The tree that makes most timber in a year here; and how much of the ground trees
        // would take if they were left alone.
        let mut best = 0.0;
        let mut takes = 0.0f64;
        for (id, p) in all.plants.iter() {
            let Some((m3, years)) = self.kinds[id.index()] else { continue };
            if !p.home.is_empty() && !p.home.contains(&t.old_land) { continue; }
            let climate = climate_fit(&p.limits, &place, place.rain_year as f64, place.dry_months as f64);
            if climate <= 0.0 { continue; }
            let liked = p.likes.is_empty() || p.likes.contains(&t.rock);
            let fit = climate * wet_fit(&p.limits, t.wet as f64) * steep_fit(&p.limits, t.slope as f64) * if liked { 1.0 } else { look.given(&UNLIKED) };
            takes = takes.max(fit);
            let worth = fit * (m3 / years) as f64;
            if worth > best {
                best = worth;
                place.kind = id.index() as u16;
            }
        }
        place.trees = takes as f32;
        place
    }
}

// ---------------------------------------------------------------- how climate suits

pub use land::{rain_fit, steep_fit, warm_fit, wet_fit};

/// How well the warmth of a place and so much rain suit something that lives, 0 to 1.
pub fn climate_fit(l: &Limits, p: &Place, rain_mm: f64, dry_months: f64) -> f64 {
    land::climate_fit(l, &land::Sky { coldest: p.coldest as f64, warmest: p.warmest as f64, warm_months: p.warm_months as f64, rain_mm, dry_months })
}

/// How well a crop does on a tract as it lies: by its sky, its wetness and its slope, 0 to 1.
pub fn thrives_here(lay: &Lay, tract: usize, crop: usize) -> f64 {
    let (p, l) = (&lay.place[tract], &lay.crops[crop].limits);
    if p.water { return 0.0; }
    lay.crop_at(tract, crop).0[0] as f64 / 255.0 * wet_fit(l, p.wet as f64) * steep_fit(l, p.slope as f64)
}

/// How grass grows in a month beside its best, 0 to 1. Water in the ground helps it
/// through dry weeks.
#[inline]
pub fn grass_grows(warmth: f32, rain_mm: f32, wet: f32) -> f32 {
    let warm = ((warmth - 4.0) / 11.0).clamp(0.0, 1.0) * ((42.0 - warmth) / 12.0).clamp(0.0, 1.0);
    let thirst = (2.2 * warmth).max(12.0);
    warm * ((rain_mm + 45.0 * wet) / thirst).clamp(0.0, 1.0)
}

/// When a crop is sown and ripe in this place, as days of the year.
///
/// The facts say it for the north of a mild country. Where there is a winter, spring comes
/// earlier or later: what is sown in spring moves with it, and what is sown in autumn moves
/// the other way, since the cold comes sooner where it leaves later. Where there is no
/// winter the rains decide.
fn calendar_of(given: &Givens, p: &Place, warmth: &[f32; 12], rain: &[f32; 12], sown: Month, reaped: Month) -> [u16; 2] {
    let turn = if p.south { 6 } else { 0 };
    let (sow, reap) = ((sown.0 as i32 + turn).rem_euclid(12), (reaped.0 as i32 + turn).rem_euclid(12));
    let long = match (reap - sow).rem_euclid(12) { 0 => 12, n => n };
    let (sow, reap) = if (p.coldest as f64) < given.get(&NO_WINTER_C) {
        let cold = (0..12).min_by(|a, b| warmth[*a].total_cmp(&warmth[*b])).unwrap_or(0) as i32;
        let spring = (0..12).find(|k| warmth[((cold + k) % 12) as usize] as f64 >= given.get(&SPRING_C)).unwrap_or(6);
        let late = (spring - 3).clamp(-2, 2);
        let in_spring = (1..=6).contains(&(sow - cold).rem_euclid(12));
        let sow = if in_spring { sow + late } else { sow - late };
        (sow, reap + late.min(1))
    } else {
        // The months that hold most rain for the warmth they have.
        let good = |from: i32| -> f64 {
            let water: f64 = (0..long).map(|k| {
                let m = ((from + k).rem_euclid(12)) as usize;
                (rain[m] as f64 / (2.0 * warmth[m] as f64).max(10.0)).min(1.0)
            }).sum();
            let off = (from - sow).rem_euclid(12);
            water - 0.03 * off.min(12 - off) as f64
        };
        let from = (0..12).max_by(|a, b| good(*a).total_cmp(&good(*b)).then(b.cmp(a))).unwrap_or(sow);
        (from, from + long)
    };
    let day = |m: i32| Day::of(calendar::FIRST_YEAR, Month(m.rem_euclid(12) as u8), 15).of_year() as u16;
    // Six weeks is the least anything grows in.
    let (a, b) = (day(sow), day(reap));
    if long < 12 && days_between(a, b) < 42 { [a, ((a as i32 + 60) % DAYS) as u16] } else { [a, b] }
}
